// Run with node tests/clipboard.cjs. Uses only a temporary offline Firefox page.
const {firefox}=require('playwright-core');
const fs=require('node:fs'), path=require('node:path'), os=require('node:os');
const assert=require('node:assert/strict');
const script=fs.readFileSync(path.join(__dirname,'../src/server/clipboard.js'),'utf8');
(async()=>{
 const home=fs.mkdtempSync(path.join(os.tmpdir(),'tocanix-edit-'));
 const browser=await firefox.launch({headless:true,env:{...process.env,HOME:home,CFFIXED_USER_HOME:home}});
 try {
   const page=await browser.newPage({offline:true});
   await page.setContent(`<input id="plain"><input id="password" type="password">
     <input id="email" type="email"><textarea id="multi"></textarea>
     <div contenteditable id="rich"></div><input readonly id="fixed" value="old">
     <input id="custom"><div id="shadow"></div><iframe srcdoc="<input>"></iframe>`);
   const edit=(op,text,expected='about:blank')=>page.evaluate('('+script+')('+JSON.stringify({op,text,expected})+')');
   const demo='Tocanix — teste ã 🚀 " < &';
   for (const id of ['plain','multi','password','email','rich']) {
     const el=page.locator('#'+id);
     const sample=id==='email'?'teste@example.org':id==='multi'?demo+'\nlinha 2':demo;
     await el.focus();
     await edit('paste',sample);
     assert.equal(await el.evaluate(e=>e.value??e.innerText),sample,id+' paste');
     await edit('select');
     assert.equal(await edit('copy'),id==='password'?null:sample,id+' copy');
     await edit('paste','novo');
     assert.equal(await el.evaluate(e=>e.value??e.innerText),'novo',id+' replace');
     await edit('select');
     assert.equal(await edit('cut'),id==='password'?null:'novo',id+' cut');
     assert.equal(await el.evaluate(e=>e.value??e.textContent),id==='password'?'novo':'',id+' after cut');
     console.log(id,'OK');
   }
   await page.focus('#fixed');
   await edit('paste','new');
   assert.equal(await page.inputValue('#fixed'),'old');
   await page.focus('#custom');
   await edit('paste','stale','https://example.org/');
   assert.equal(await page.inputValue('#custom'),'');
   await page.evaluate(()=>document.querySelector('#custom').addEventListener('paste',e=>{
     e.preventDefault(); e.target.value=e.clipboardData.getData('text/plain').toUpperCase();
   }));
   await edit('paste','paste');
   assert.equal(await page.inputValue('#custom'),'PASTE');
   await page.evaluate(()=>document.querySelector('#shadow').attachShadow({mode:'open'}).innerHTML='<input>');
   for(const el of [page.locator('#shadow input'),page.frameLocator('iframe').locator('input')]) {
     await el.focus();
     await edit('paste',demo);
     assert.equal(await el.inputValue(),demo);
   }
   console.log('read-only, changed URL, custom paste, shadow DOM, iframe OK');
   await page.setContent('<p style="font:24px monospace">Copy this sentence</p>');
   const coords=await page.evaluate(()=>{
     const [r]=document.querySelector('p').getClientRects();
     const y=r.y+r.height/2;
     return {from:[r.x+1,y],to:[r.x+58,y]};
   });
   await page.evaluate('('+script+')('+JSON.stringify({op:'range',count:1,...coords})+')');
   assert.equal(await edit('copy'),'Copy');
   console.log('drag selection OK');
 } finally {await browser.close();try {fs.rmSync(home,{recursive:true,force:true,maxRetries:4});} catch {console.warn('Firefox retained an empty temporary cache folder');}}
})().catch(e=>{console.error(e);process.exitCode=1});
