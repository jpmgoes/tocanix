// Local viewer for browser-owned UI. Only an explicitly enabled Gecko profile
// starts Marionette. Claim the one local connection and stop listening before
// opening any website. No script evaluation or raw WebDriver passthrough.
const waitPanel = ms => new Promise(resolve=>setTimeout(resolve,ms));
async function connectGecko(dir) {
  const file=path.join(dir,'MarionetteActivePort');
  for(let i=0;i<240&&!fs.existsSync(file);i++) await waitPanel(50);
  const port=Number(fs.readFileSync(file,'utf8'));
  if(!Number.isInteger(port)||port<1024||port>65535) throw Error();
  const socket=net.connect(port,'127.0.0.1');
  const queue=new Map();
  let data=Buffer.alloc(0), seq=0;
  function expect(id){
    return new Promise((resolve,reject)=>{
      const timer=setTimeout(()=>{queue.delete(id);reject(Error())},5500);
      queue.set(id,(err,result)=>{
        clearTimeout(timer);
        queue.delete(id);
        if(err) reject(Error());
        else resolve(result && Object.hasOwn(result,'value')?result.value:result);
      });
    });
  }
  socket.on('error',()=>socket.destroy());
  socket.on('close',()=>{ for(const cb of queue.values())cb(true); });
  socket.on('data',bytes=>{
    data=Buffer.concat([data,bytes]);
    try {
      for(;;){
        const i=data.indexOf(58);
        if(i<0){if(data.length>12)throw Error();return;}
        const n=Number(data.subarray(0,i));
        if(!Number.isSafeInteger(n)||n<=0||n>32000000) throw Error();
        if(data.length<i+1+n)return;
        const m=JSON.parse(data.subarray(i+1,i+1+n));
        data=data.subarray(i+1+n);
        if(Array.isArray(m)) queue.get(m[1])?.(m[2],m[3]);
        else queue.get(0)?.(m.marionetteProtocol!==3);
      }
    }catch{socket.destroy()}
  });
  await expect(0);
  async function send(method,params={}){
    const packet=JSON.stringify([0,++seq,method.includes(':')?method:'WebDriver:'+method,params]);
    const result=expect(seq);
    socket.write(Buffer.byteLength(packet)+':'+packet);
    return result;
  }
  await send('NewSession',{capabilities:{alwaysMatch:{pageLoadStrategy:'none'}}});
  await send('Marionette:AcceptConnections',{value:false});
  return send;
}

function destinations(cfg){
  const items=new Map(), gecko=cfg.engine!=='Chrome';
  function add(id,name,origin,manifest){
    const popup=manifest.action?.default_popup||manifest.browser_action?.default_popup||
      manifest.options_ui?.page||manifest.options_page||manifest.sidebar_action?.default_panel;
    if(!popup || typeof popup!=='string')return;
    const url=new URL(popup,origin);
    if(!url.href.startsWith(origin)||url.username||url.password)return;
    if(id==='{446900e4-71c2-419f-a6a7-df9c091e268b}'||id==='nngceckbapebfimnlniiiahkandclblb'){
      url.searchParams.set('uilocation','tab');
      name='Bitwarden';
    }
    items.set(id,{id,name:String(name).slice(0,80),url:url.href});
  }
  const read=file=>JSON.parse(fs.readFileSync(file,'utf8'));
  if(gecko){
    if(!fs.existsSync(path.join(cfg.dir,'prefs.js'))||!fs.existsSync(path.join(cfg.dir,'extensions.json')))return items;
    const prefs=fs.readFileSync(path.join(cfg.dir,'prefs.js'),'utf8');
    const line=prefs.split('\n').find(l=>l.startsWith('user_pref("extensions.webextensions.uuids", '));
    if(!line)return items;
    const ids=JSON.parse(JSON.parse(line.slice(line.indexOf(',')+1,-2)));
    for(const entry of read(path.join(cfg.dir,'extensions.json')).addons){
      if(entry.location!=='app-profile'||entry.type!=='extension'||!entry.active||entry.userDisabled||entry.appDisabled)continue;
      const id=entry.id;
      if(!/^[a-f0-9-]{36}$/.test(ids[id])||!/^[-a-zA-Z0-9_@.{}]+$/.test(id))continue;
      try{
        const file=path.join(cfg.dir,'extensions',id+'.xpi');
        if(!fs.lstatSync(file).isFile())continue;
        const raw=require('node:child_process').execFileSync('/usr/bin/unzip',['-p',file,'manifest.json'],{timeout:1400,maxBuffer:1024*1024,stdio:['ignore','pipe','ignore']});
        add(id,entry.defaultLocale.name,'moz-extension://'+ids[id]+'/',JSON.parse(raw.toString().replace(/^\uFEFF/,'')));
      }catch{}
    }
    const ubo='uBlock0@raymondhill.net';
    if(cfg.ubo&&/^[a-f0-9-]{36}$/.test(ids[ubo])){
      try{add(ubo,'uBlock Origin','moz-extension://'+ids[ubo]+'/',read(cfg.ubo));}catch{}
    }
  }else{
    const base=path.join(cfg.dir,'Default','Extensions');
    if(fs.existsSync(base))for(const id of fs.readdirSync(base)){
      if(!/^[a-p]{32}$/.test(id))continue;
      try{
        let version=fs.readdirSync(path.join(base,id)).filter(v=>/^[0-9._]+$/.test(v)&&v[0]!=='.').sort((a,b)=>a.localeCompare(b,'en',{numeric:true})).at(-1);
        const dir=path.join(base,id,version);
        const manifest=read(path.join(dir,'manifest.json'));
        let name=manifest.name;
        if(name?.startsWith('__MSG_')){
          const lang=manifest.default_locale;
          if(!/^[a-zA-Z_-]+$/.test(lang))continue;
          const msgs=read(path.join(dir,'_locales',lang,'messages.json'));
          name=msgs[name.slice(6,-2)]?.message||name;
        }
        add(id,name,'chrome-extension://'+id+'/',manifest);
      }catch{}
    }
  }
  return items;
}

// Only adopt windows that the installed Bitwarden extension has itself
// opened. Never navigate to a reconstructed authentication URL or forward
// session identifiers, account metadata, or the RP URL to the desktop.
function bitwardenPopout(raw,expected) {
  try {
    const u=new URL(raw);
    return u.protocol===expected.protocol && u.host===expected.host &&
      !u.username && !u.password && u.pathname==='/popup/index.html' &&
      u.searchParams.get('uilocation')==='popout';
  }catch{return false}
}

async function addonPanel(cfg,ctx) {
  const gecko=cfg.engine!=='Chrome';
  const send=gecko?await connectGecko(cfg.dir):null;
  const allPages=ctx.pages.bind(ctx), privatePages=new WeakSet();
  // Keep the panel out of tabs, the agent API and all monitor thumbnails.
  let page,handle,back,owner,current,expire,opening=false;
  const isPrivate=p=>privatePages.has(p)||opening||panelURL(p);
  const panelURL=p=>/^(?:moz-extension:|chrome-extension:|about:addons|chrome:\/\/extensions\/)/.test(p.url());
  ctx.pages=()=>allPages().filter(p=>!privatePages.has(p)&&!panelURL(p));
  const bitwardenId=gecko?'{446900e4-71c2-419f-a6a7-df9c091e268b}':'nngceckbapebfimnlniiiahkandclblb';
  let pending=null;
  function expectedPopup(){
    const bw=destinations(cfg).get(bitwardenId);
    return bw && new URL(bw.url);
  }
  // In Gecko an extension-created window has a Marionette handle but is
  // absent from Playwright's page list. Probe without bringing tabs forward.
  async function probe(){
    if(owner)return {};
    const handles=gecko?await send('GetWindowHandles'):null;
    const candidates=gecko?handles.slice().reverse():allPages().filter(panelURL);
    if(gecko?handles.length<=allPages().length:!candidates.length){
      pending=null;
      return {};
    }
    const expected=expectedPopup();
    if(!expected)return {};
    const previous=gecko?await send('GetWindowHandle').catch(()=>null):null;
    try{
      for(const target of candidates){
        try{
          if(gecko)await send('SwitchToWindow',{handle:target,focus:false});
          const raw=gecko?await send('GetCurrentURL'):target.url();
          if(!bitwardenPopout(raw,expected))continue;
          if(!gecko)privatePages.add(target);
          if(pending?.target!==target)pending={target,ticket:require('node:crypto').randomUUID()};
          return {ticket:pending.ticket};
        } catch { /* A short-lived popup may close during discovery. */ }
      }
      pending=null;
      return {};
    } finally{
      if(previous)await send('SwitchToWindow',{handle:previous,focus:false}).catch(()=>{});
    }
  }
  async function validPopup(){
    if(!current?.popup)return false;
    try{
      if(gecko)await send('SwitchToWindow',{handle,focus:false});
      return bitwardenPopout(await url(),current.popup);
    }catch{return false}
  }
  const keyNames={Enter:'\ue007',Backspace:'\ue003',Tab:'\ue004',Space:' ',Escape:'\ue00c',ArrowDown:'\ue015',ArrowUp:'\ue013',ArrowLeft:'\ue012',ArrowRight:'\ue014',Delete:'\ue017',Home:'\ue011',End:'\ue010'};
  async function close(){
    clearTimeout(expire);
    owner=null;
    const owned=!current?.popup||await validPopup();
    if(gecko && handle){
      if(owned)try{await send('SwitchToWindow',{handle});await send('CloseWindow');}catch{}
      if(back)await send('SwitchToWindow',{handle:back,focus:!current?.popup}).catch(()=>{});
    } else if(owned && page) await page.close().catch(()=>{});
    handle=page=current=null;
  }
  async function open(){
    opening=true;
    try{
      if(gecko){
        back=(await send('GetWindowHandles'))[0];
        await send('SwitchToWindow',{handle:back});
        const before=new Set(allPages());
        handle=(await send('NewWindow',{type:'tab',focus:true})).handle;
        await send('SwitchToWindow',{handle});
        for(let i=0;i<80&&!page;i++){
          page=allPages().find(p=>!before.has(p));
          if(!page)await waitPanel(15);
        }
        if(!page)throw Error();
      }else page=await ctx.newPage();
      privatePages.add(page);
    }finally{opening=false}
  }
  const url=()=>gecko?send('GetCurrentURL'):page.url();
  async function allowed(){
    const u=await url();
    return current && (current.manager?u.split(/[?#]/)[0]===current.url:u.startsWith(new URL('.',current.url).protocol+'//'+new URL(current.url).host+'/'));
  }
  const actions=async a=>send('PerformActions',{actions:[a]});
  async function operation({op,token,id,x,y,key,text,amount,ticket}){
    if(op==='probe')return probe();
    if(typeof token!=='string'||!/^[-a-f0-9]{32,36}$/.test(token))throw Error();
    if(op==='attach'){
      if(owner || !pending || pending.ticket!==ticket)return {finished:true};
      const expected=expectedPopup();
      if(!expected)return {finished:true};
      if(gecko){
        back=await send('GetWindowHandle').catch(()=>null);
        handle=pending.target;
      }else page=pending.target;
      pending=null;
      current={popup:expected};
      if(!await validPopup()){await close();return {finished:true}}
      owner=token;
    }
    if(op==='open'){
      if(owner&&owner!==token)await close();
      owner=token;
    }
    if(owner!==token)throw Error();
    clearTimeout(expire);
    expire=setTimeout(()=>enqueue({op:'close',token}).catch(()=>{}),45000);
    if(op==='close'){await close();return {}}
    if(op==='attach')return {};
    if(current?.popup && !await validPopup()){
      await close();
      return {finished:true};
    }
    if(op==='open'){
      const items=destinations(cfg);
      const to=id?items.get(id):{manager:true,url:gecko?'about:addons':'chrome://extensions/'};
      if(!to)throw Error();
      try{
        if(!page||page.isClosed())await open();
        current=to;
        if(gecko)await send('Navigate',{url:to.url});
        else await page.goto(to.url,{waitUntil:'domcontentloaded',timeout:5000});
        for(let i=0;i<45&&!await allowed();i++)await waitPanel(60);
        if(!await allowed())throw Error();
        return {items:[...items.values()].map(({id,name})=>({id,name}))};
      }catch(e){await close();throw e;}
    }
    if(!current?.popup && (!page||page.isClosed()||!await allowed()))throw Error();
    if(op==='frame'){
      const base64=gecko?await send('TakeScreenshot',{full:false}):(await page.screenshot({scale:'css',timeout:3500})).toString('base64');
      if(current?.popup && !await validPopup()){await close();return {finished:true}}
      return {base64};
    }
    if(op==='click'&&Number.isInteger(x)&&Number.isInteger(y)){
      if(gecko)await actions({type:'pointer',id:'mouse',parameters:{pointerType:'mouse'},actions:[
        {type:'pointerMove',x,y,duration:0,origin:'viewport'},{type:'pointerDown',button:0},{type:'pointerUp',button:0}]});
      else await page.mouse.click(x,y);
    }else if(op==='wheel'&&Number.isInteger(amount)){
      if(gecko)await actions({type:'wheel',id:'wheel',actions:[{type:'scroll',origin:'viewport',x:400,y:240,deltaX:0,deltaY:amount,duration:0}]});
      else await page.mouse.wheel(0,amount);
    }else if(op==='key'&&typeof key==='string'&&(Object.hasOwn(keyNames,key)||[...key].length===1)){
      if(gecko){
        const value=keyNames[key]||key;
        await actions({type:'key',id:'keyboard',actions:[{type:'keyDown',value},{type:'keyUp',value}]});
      }else if([...key].length===1)await page.keyboard.insertText(key);
      else await page.keyboard.press(key);
    }else if(op==='select'){
      if(gecko) {
        const meta=process.platform==='darwin'?'\ue03d':'\ue009';
        await actions({type:'key',id:'keyboard',actions:[{type:'keyDown',value:meta},{type:'keyDown',value:'a'},{type:'keyUp',value:'a'},{type:'keyUp',value:meta}]});
      }else await page.keyboard.press('ControlOrMeta+a');
    }else if(op==='paste'&&typeof text==='string'&&text.length<=8192&&!/[\uE000-\uF8FF]/.test(text)){
      if(gecko){
        const el=await send('GetActiveElement');
        await send('ElementSendKeys',{id:el['element-6066-11e4-a52e-4f735466cecf'],text});
      }else await page.keyboard.insertText(text);
    }else throw Error();
    return {};
  }
  let tail=Promise.resolve();
  function enqueue(data){
    const next=tail.then(async()=>{
      try{return await operation(data);}
      catch(error){
        if(current?.popup && owner===data.token && !await validPopup()){
          await close();
          return {finished:true};
        }
        throw error;
      }
    });
    tail=next.catch(()=>{});
    return next;
  }
  const server=net.createServer(conn=>{
    conn.setEncoding('utf8');conn.on('error',()=>{});
    let raw='';
    conn.on('data',chunk=>{
      raw+=chunk;
      if(raw.length>65536)return conn.destroy();
      if(!raw.includes('\n'))return;
      conn.pause();
      Promise.resolve().then(()=>enqueue(JSON.parse(raw))).then(data=>conn.end(JSON.stringify({success:true,data})+'\n')).catch(()=>conn.end('{"success":false}\n'));
    });
  });
  await new Promise((resolve,reject)=>{server.once('error',reject);server.listen(cfg.panel,resolve)});
  ctx.on('close',()=>{clearTimeout(expire);server.close()});
  return isPrivate;
}
