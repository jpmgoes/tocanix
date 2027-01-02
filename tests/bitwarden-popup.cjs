// Run with node --test tests/bitwarden-popup.cjs. This uses only synthetic
// WebDriver handles and never opens a vault or calls a WebAuthn API.
const test=require('node:test');
const assert=require('node:assert/strict');
const path=require('node:path');
const fs=require('node:fs');
const vm=require('node:vm');
const net=require('node:net');
const os=require('node:os');
const crypto=require('node:crypto');
const {EventEmitter}=require('node:events');
const source=fs.readFileSync(path.join(__dirname,'../src/server/addon-panel.cjs'),'utf8');
const root='moz-extension://00000000-0000-4000-8000-000000000001/popup/index.html';
const popout=root+'?uilocation=popout&singleActionPopout=example#/fido2?sessionId=test&senderTabId=1';
const match=vm.runInNewContext(source+'\nbitwardenPopout',{URL});

test('recognizes a Bitwarden request without accepting normal tabs or foreign origins',()=>{
  const expected=new URL(root);
  assert.equal(match(popout,expected),true);
  for(const url of [root+'?uilocation=tab',popout.replace('moz-extension','https'),
        popout.replace('00000001','00000002'),popout.replace('index.html','other.html'),
        'about:blank','https://example.com/?uilocation=popout','']){
    assert.equal(match(url,expected),false);
  }
});

test('only the detected popup can be displayed and it disappears when its window closes',async t=>{
  const windows=new Map([['site','https://example.test']]);
  let current='site';
  const driver=async(method,params)=>{
    switch(method){
      case 'GetWindowHandles':return [...windows.keys()];
      case 'GetWindowHandle':return current;
      case 'SwitchToWindow':
        if(!windows.has(params.handle))throw Error('closed');
        current=params.handle;return;
      case 'GetCurrentURL':return windows.get(current);
      case 'TakeScreenshot':
        assert.equal(current,'popup');return 'fixture';
      default:throw Error('Unexpected '+method);
    }
  };
  const dir=fs.mkdtempSync(path.join(os.tmpdir(),'tn.'));
  const panel=path.join(dir,'p');
  const ctx=new EventEmitter();
  ctx.pages=()=>[{url:()=>windows.get('site')}];
  const start=vm.runInNewContext(source+`
    connectGecko=async()=>driver;
    destinations=()=>new Map([['{446900e4-71c2-419f-a6a7-df9c091e268b}',{url:root}]]);
    addonPanel`,{driver,root,require,URL,net,setTimeout,clearTimeout});
  await start({panel,engine:'Camoufox'},ctx);
  t.after(()=>{ctx.emit('close');fs.rmdirSync(dir)});
  const token=crypto.randomUUID();
  const call=(op,extra={})=>new Promise((resolve,reject)=>{
    const sock=net.connect(panel);
    let data='';
    sock.on('error',reject);
    sock.on('data',b=>data+=b);
    sock.on('end',()=>resolve(JSON.parse(data)));
    sock.write(JSON.stringify({op,token,...extra})+'\n');
  });
  assert.deepEqual((await call('probe')).data,{});
  windows.set('popup',popout);
  const {ticket}=(await call('probe')).data;
  assert.equal(current,'site');
  assert.match(ticket,/^[a-f0-9-]{36}$/);
  assert.deepEqual((await call('probe')).data,{ticket});
  assert.deepEqual((await call('attach',{ticket:crypto.randomUUID()})).data,{finished:true});
  assert.deepEqual((await call('attach',{ticket})).data,{});
  assert.equal((await call('frame',{token:crypto.randomUUID()})).success,false);
  assert.deepEqual((await call('frame')).data,{base64:'fixture'});
  windows.delete('popup');
  assert.deepEqual((await call('frame')).data,{finished:true});
  assert.equal(current,'site');
  assert.equal(windows.size,1);
});
