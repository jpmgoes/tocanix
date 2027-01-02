// An isolated Playwright process per Chrome or Firefox profile. Same local
// JSON-line protocol as the CLI, deliberately limited to viewer operations.
const net = require('node:net');
const fs = require('node:fs');
let chromium, firefox;
const {spawn} = require('node:child_process');
const path = require('node:path');
let worker;
async function obscura(cfg) {
  const ready=path.join(cfg.dir, 'ready-'+process.pid+'.json');
  const args=['serve','--host','127.0.0.1','--port','0','--ready-file',ready,
    '--storage-dir',cfg.dir,'--max-connections',String(cfg.options['max-connections']||8)];
  if(cfg.options.quiet) args.push('--quiet');
  if(cfg.proxy) args.push('--proxy',cfg.proxy);
  worker=spawn(path.join(cfg.install,'obscura'),args,{stdio:'ignore'});
  worker.on('exit',()=>process.exit(0));
  worker.on('error',()=>process.exit(1));
  for (let n=0;n<200&&!fs.existsSync(ready);n++) await new Promise(r=>setTimeout(r,50));
  const info=JSON.parse(fs.readFileSync(ready,'utf8'));
  fs.unlinkSync(ready);
  if(info.pid!==worker.pid||info.host!=='127.0.0.1'||!Number.isInteger(info.port)) throw Error();
  const b=await chromium.connectOverCDP('http://127.0.0.1:'+info.port,{timeout:10000});
  b.on('disconnected',()=>worker.kill());
  return b.contexts()[0];
}
process.on('exit',()=>worker?.kill());
process.on('SIGTERM',()=>process.exit(0));
process.umask(0o077);

async function main() {
  const cfg = JSON.parse(fs.readFileSync(0, 'utf8'));
  const geckoPanel=cfg.panel && cfg.engine!=='Chrome';
  if(geckoPanel) {
    const port=path.join(cfg.dir,'MarionetteActivePort');
    if(fs.existsSync(port))fs.unlinkSync(port);
  }
  if(cfg.engine==='Camoufox'){
    // Reuse the provider's persistent identity, CLI daemon, tab ownership and
    // proxy parser. The local extension interface is separate from its CLI.
    const {createRequire}=require('node:module');
    const fromCli=createRequire(path.join(cfg.cli,'cli.js'));
    const {DaemonServer}=await import(path.join(cfg.cli,'server.js'));
    const {loadOrCreate,toLaunchOptions}=await import(path.join(cfg.cli,'identity.js'));
    const {parseProxySettings}=await import(path.join(cfg.cli,'proxy.js'));
    const {launchOptions}=await import(fromCli.resolve('camoufox-js'));
    const pw=fromCli('playwright-core');
    const persistent=cfg.dir, proxy=cfg.proxy||null, locale=cfg.options.locale||null;
    const daemon=new DaemonServer({session:cfg.id,headless:true,timeout:cfg.options.timeout||86400,persistent,proxy,locale,geoip:false});
    const identity=await loadOrCreate(persistent,locale,proxy,false);
    const opts=await launchOptions({...toLaunchOptions(identity),headless:true,
      proxy:proxy?parseProxySettings(proxy).proxy:undefined,
      args:['--marionette','--remote-allow-system-access'],firefox_user_prefs:{'marionette.port':0}});
    opts.env.MOZ_REMOTE_ALLOW_SYSTEM_ACCESS='1';
    cfg.ubo=path.resolve(path.dirname(opts.executablePath),'../Resources/addons/UBO/manifest.json');
    const ctx=await pw.firefox.launchPersistentContext(cfg.dir,opts);
    try{
      await addonPanel(cfg,ctx);
      daemon.manager.context=ctx;
      const first=ctx.pages()[0]||await ctx.newPage();
      daemon.manager.tabState('default').page=first;
      await first.waitForLoadState('domcontentloaded',{timeout:5000});
      await daemon.start();
    }finally{await ctx.close().catch(()=>{});}
    process.exit(0);
  }
  ({ chromium, firefox } = require('playwright-core'));
  const engine = cfg.engine === 'Chrome' ? chromium : firefox;
  const opts = cfg.options;
  let ctx;
  if (cfg.engine==='Obscura') ctx=await obscura(cfg);
  else if (cfg.engine==='CloakBrowser') {
    const cloak=await import('cloakbrowser');
    ctx=await cloak.launchPersistentContext({userDataDir:cfg.dir, headless:cfg.mode!=='Window',
      proxy:cfg.proxy||undefined, locale:opts.locale, launchOptions:{slowMo:opts['slow-mo']||0}});
  } else ctx = await engine.launchPersistentContext(cfg.dir, {
    locale:opts.locale,colorScheme:opts['color-scheme'],slowMo:opts['slow-mo']||0,
    args:geckoPanel?['--marionette','--remote-allow-system-access']:undefined,
    env: engine === firefox ? {...process.env, HOME:cfg.dir, CFFIXED_USER_HOME:cfg.dir,
      ...(geckoPanel?{MOZ_REMOTE_ALLOW_SYSTEM_ACCESS:'1'}:{})} : undefined,
    channel: engine === chromium ? 'chrome' : undefined,
    // Keep store-installed extensions active on every launch of this profile.
    ignoreDefaultArgs: engine === chromium ? ['--disable-extensions'] : undefined,
    firefoxUserPrefs: engine === firefox ? {'extensions.update.enabled':true,'extensions.blocklist.enabled':true,...(geckoPanel?{'marionette.port':0}:{})} : undefined,
    headless: cfg.mode !== 'Window',
    viewport: cfg.mode === 'Window' ? null : {width: 1280, height: 800},
    proxy: cfg.proxy ? {server: cfg.proxy} : undefined,
    timeout: 25000
  });
  let page = ctx.pages()[0] || await ctx.newPage();
  const nav = {waitUntil:'domcontentloaded',timeout:18000};
  const privatePage=cfg.panel?await addonPanel(cfg,ctx).catch(async e=>{await ctx.close();throw e}):()=>false;
  ctx.on('page', p => { if(!privatePage(p))page = p; });
  const ids = new WeakMap();
  let sequence = 0;
  function id(q) {
    if (!ids.has(q)) ids.set(q, String(++sequence));
    return ids.get(q);
  }
  // Chromium streams frames while a viewer is attached. Keep only the latest.
  let cast, expiry;
  async function stopCast() {
    const old = cast;
    cast = undefined;
    if (old) await old.session.detach().catch(()=>{});
  }
  async function capture(target) {
    if (['Chrome','CloakBrowser'].includes(cfg.engine)) {
      clearTimeout(expiry);
      if (cast?.target !== target) {
        await stopCast();
        try {
          const session = await ctx.newCDPSession(target);
          const state = cast = {session,target};
          session.on('Page.screencastFrame', ({data,sessionId}) => {
            state.frame = data;
            session.send('Page.screencastFrameAck',{sessionId}).catch(()=>{});
          });
          await session.send('Page.startScreencast',{format:'jpeg',quality:85});
        } catch { await stopCast(); }
      }
      expiry=setTimeout(stopCast,1800);
      if (cast?.frame) return cast.frame;
    }
    return (await target.screenshot({type:'jpeg',quality:86,scale:'css',timeout:4000})).toString('base64');
  }
  async function handle({action, params:p}) {
    if (page.isClosed() || !ctx.pages().includes(page)) page = ctx.pages().at(-1) || await ctx.newPage();
    const pages = ctx.pages();
    switch (action) {
      case 'tabs': return {tabs:await Promise.all(pages.map(async(q,index) => ({
        index,tab:id(q),active:q===page,url:q.url(),title:await q.title().catch(()=>'')
      })))};
      case 'favicons':
        return {icons:await Promise.all(p.urls.map(async url=>{
          const q=pages.find(q=>q.url()===url);
          if(!q)return null;
          const png=await q.evaluate('('+cfg.pageIcon+')('+JSON.stringify(url)+')').catch(()=>null);
          return typeof png==='string' && png.length<=16384 ? png : null;
        }))};
      case 'agent_new': return {tab:id(await ctx.newPage())};
      case 'agent': {
        const q=pages.find(q=>id(q)===p.tab);
        if(!q) throw Error('tab_closed');
        const a=p.args;
        switch(p.op) {
          case 'inspect': return await q.evaluate(cfg.inspect);
          case 'move': await q.mouse.move(a.x,a.y,{steps:7});break;
          case 'click': await q.mouse.click(a.x,a.y);break;
          case 'press': await q.keyboard.press(a.key);break;
          case 'type': await q.keyboard.type(a.text,{delay:35});break;
          case 'scroll': await q.mouse.wheel(0,a.direction==='up'?-a.amount:a.amount);break;
          case 'open': await q.goto(a.url,nav);break;
          default: throw Error('unknown_action');
        }
        return {tab:id(q)};
      }
      case 'new_tab': {
        page=await ctx.newPage();
        if (cfg.engine !== 'Obscura') await page.bringToFront();
        break;
      }
      case 'close_tab':
      case 'switch': {
        const target = p.tab ? pages.find(q=>id(q)===p.tab) : pages[p.index];
        if (!target) throw Error('tab_closed');
        if(action==='close_tab'){
          if(pages.length===1) await ctx.newPage();
          if(page===target) {
            const index=pages.indexOf(target);
            page=pages[index+1] || pages[index-1] || ctx.pages().at(-1);
          }
          await target.close();
        } else page=target;
        if (cfg.engine !== 'Obscura') await page.bringToFront();
        break;
      }
      case 'mouse_move': {
        await page.mouse.move(p.x,p.y);
        const cursor = await page.evaluate(([x,y])=>{
          const el=document.elementFromPoint(x,y);
          if(!el)return 'default';
          const cur=getComputedStyle(el).cursor;
          return cur==='auto' && (el.isContentEditable || el.matches('input, textarea'))?'text':cur;
        },[p.x,p.y]);
        return {cursor};
      }
      case 'mouse_down':
      case 'mouse_up':
        await page.mouse.move(p.x,p.y);
        if(action==='mouse_down') await page.mouse.down({clickCount:p.count});
        else await page.mouse.up({clickCount:p.count});
        break;
      case 'open': await page.goto(p.url,nav); break;
      case 'back': await page.goBack(nav); break;
      case 'forward': await page.goForward(nav); break;
      case 'reload': await page.reload(nav); break;
      case 'mouse_click': await page.mouse.click(p.x,p.y); break;
      case 'clipboard':
        if (p.tab && id(page) !== p.tab) return {result:null};
        return {result:await page.evaluate('('+cfg.clipboard+')('+JSON.stringify(p)+')')};
      case 'press': await page.keyboard.press(p.key); break;
      case 'scroll': await page.mouse.wheel(0,p.direction==='up'?-p.amount:p.amount); break;
      case 'screenshot': {
        if (!p.preview) return {base64:await capture(page)};
        const target=pages.find(q=>id(q)===p.tab);
        if(!target) throw Error('tab_closed');
        const shot=await target.screenshot({type:'jpeg',quality:82,scale:'css',timeout:2500});
        return {base64:shot.toString('base64'),tab:id(target)};
      }
      case 'close': return {closed:true};
      default: throw Error('unknown_action');
    }
    return {url:page.url()};
  }
  const server = net.createServer(conn => {
    let buf = '';
    conn.on('error',()=>{});
    conn.setEncoding('utf8');
    conn.on('data',async chunk=>{
      buf+=chunk;
      if (buf.length>8*1024*1024) return conn.destroy();
      if (!buf.includes('\n')) return;
      conn.pause();
      try {
        const req = JSON.parse(buf);
        const data = await handle(req);
        conn.end(JSON.stringify({success:true,data})+'\n');
        if (req.action==='close') { if(worker) worker.kill(); else await ctx.close(); }
      } catch {
        conn.end(JSON.stringify({success:false,error:'operation_unavailable'})+'\n');
      }
    });
  });
  ctx.on('close',()=>server.close(()=>process.exit(0)));
  server.on('error',()=>ctx.close());
  server.listen(cfg.socket);
}
main().catch(()=>process.exit(1));
