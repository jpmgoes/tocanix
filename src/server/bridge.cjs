// An isolated Playwright process per Chrome or Firefox profile. Same local
// JSON-line protocol as the CLI, deliberately limited to viewer operations.
const net = require('node:net');
const fs = require('node:fs');
const { chromium, firefox } = require('playwright-core');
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
    env: engine === firefox ? {...process.env, HOME:cfg.dir, CFFIXED_USER_HOME:cfg.dir} : undefined,
    channel: engine === chromium ? 'chrome' : undefined,
    headless: cfg.mode !== 'Window',
    viewport: cfg.mode === 'Window' ? null : {width: 1280, height: 800},
    proxy: cfg.proxy ? {server: cfg.proxy} : undefined,
    timeout: 25000
  });
  let page = ctx.pages()[0] || await ctx.newPage();
  const nav = {waitUntil:'domcontentloaded',timeout:18000};
  ctx.on('page', p => { page = p; });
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
    if (page.isClosed()) page = ctx.pages().at(-1) || await ctx.newPage();
    const pages = ctx.pages();
    switch (action) {
      case 'tabs': return {tabs:await Promise.all(pages.map(async(q,index) => ({
        index,tab:id(q),active:q===page,url:q.url(),title:await q.title().catch(()=>'')
      })))};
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
      if (buf.length>65536) return conn.destroy();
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
