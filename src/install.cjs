// Runs in a new, private staging directory. Rust switches the active version
// only after this process has verified the package and its launch interface.
const {execFileSync} = require('node:child_process');
const fs = require('node:fs');
const path = require('node:path');
const crypto = require('node:crypto');
const [pkg, version, digest] = process.argv.slice(1);
const dir = process.cwd();
const env = {...process.env, PLAYWRIGHT_BROWSERS_PATH:path.join(dir,'browsers'),
  ANONYMIZED_TELEMETRY:'false', DO_NOT_TRACK:'1', UV_NO_PROGRESS:'1', PYTHONNOUSERSITE:'1'};
const run = (cmd,args, opts={}) => execFileSync(cmd,args,{
    env, timeout: 900000, stdio:['ignore','pipe','pipe'],maxBuffer:12*1024*1024,...opts
});
function stage(s){ console.log(s); }
function npm(...specs) {
  fs.writeFileSync('package.json','{"private":true,"allowScripts":{"better-sqlite3":true,"camoufox-cli":false}}');
  run('npm',['install','--prefix',dir,'--ignore-scripts','--no-audit','--no-fund',
    '--registry=https://registry.npmjs.org',...specs]);
  if (JSON.parse(fs.readFileSync('node_modules/'+pkg+'/package.json')).version !== version) throw Error();
}
try {
  stage('Baixando '+pkg+' '+version);
  if (pkg === 'obscura') {
    const name='obscura-'+(process.arch==='arm64'?'aarch64':'x86_64')+'-macos.tar.gz';
    run('/usr/bin/curl',['-q','--proto','=https','--proto-redir','=https','-fsSL','--max-time','600','--retry','2',
      'https://github.com/h4ckf0r0day/obscura/releases/download/v'+version+'/'+name,'-o','dist.tar.gz']);
    stage('Verificando SHA-256');
    if('sha256:'+crypto.createHash('sha256').update(fs.readFileSync('dist.tar.gz')).digest('hex')!==digest) throw Error();
    run('/usr/bin/tar',['-xzf','dist.tar.gz','obscura','obscura-worker']);
    fs.unlinkSync('dist.tar.gz');
    if(!run('./obscura',['serve','--help']).toString().includes('--ready-file')) throw Error();
  } else if (pkg === 'camoufox-cli') {
    npm(pkg+'@'+version);
    if(fs.existsSync('node_modules/better-sqlite3')) {
      stage('Preparando o banco de dados local');
      run('npm',['rebuild','better-sqlite3','--prefix',dir,'--ignore-scripts=false','--no-audit','--no-fund']);
      run(process.execPath,['-e',"require('better-sqlite3')(':memory:').close()"]);
    }
    stage('Instalando o Firefox do Camoufox');
    const systemHome=env.HOME;
    env.HOME=path.join(dir,'home');
    const cache='Library/Caches/camoufox';
    const from=path.join(systemHome,cache), to=path.join(env.HOME,cache);
    const bin='Camoufox.app/Contents/MacOS/camoufox';
    fs.mkdirSync(to,{recursive:true});
    // Only copy the browser application and its metadata, never user profiles.
    // A different CLI version must provision its own compatible browser.
    const original=path.resolve(path.dirname(process.execPath),'../lib/node_modules/camoufox-cli/package.json');
    if(fs.existsSync(original) && JSON.parse(fs.readFileSync(original)).version===version &&
       fs.existsSync(path.join(from,bin)) && fs.existsSync(path.join(from,'version.json'))) {
      stage('Copiando o motor local compatível');
      if(!fs.existsSync(path.join(to,bin))) run('/bin/cp',['-cR',path.join(from,'Camoufox.app'),to]);
      fs.copyFileSync(path.join(from,'version.json'),path.join(to,'version.json'));
    } else {
      run(process.execPath,['node_modules/camoufox-cli/dist/cli.js','install'],{timeout:3600000});
    }
    fs.accessSync(path.join(to,bin),fs.constants.X_OK);
  } else if (pkg === 'playwright-core') {
    npm(pkg+'@'+version);
    stage('Instalando o Firefox do Playwright');
    run(process.execPath,['node_modules/playwright-core/cli.js','install','firefox']);
  } else if (pkg === 'cloakbrowser') {
    npm(pkg+'@'+version,'playwright-core@1.65.2');
    stage('Verificando o SDK do CloakBrowser');
    run(process.execPath,['--input-type=module','-e',"import {launchPersistentContext} from 'cloakbrowser'; if(!launchPersistentContext) process.exit(1)"]);
  } else {
    const modules = {
      'browser-use':'from browser_use.browser.local import LocalBrowser; assert LocalBrowser.start',
      'skyvern':'from skyvern.cli.core.browser_launcher import launch_chrome_with_cdp',
      'crawl4ai':'from crawl4ai.browser_manager import BrowserManager; from crawl4ai import BrowserConfig'
    };
    if(!Object.hasOwn(modules,pkg)) throw Error();
    stage('Criando ambiente Python 3.12');
    run('uv',['venv','--no-config','--python','3.12','venv']);
    const python=path.join(dir,'venv/bin/python');
    stage('Instalando dependências via uv');
    run('uv',['pip','install','--no-config','--python',python,pkg+'=='+version,'playwright',...(pkg==='skyvern'?['psutil','httpx']:[])]);
    if(pkg==='crawl4ai'){
      stage('Baixando o Chromium do Crawl4AI');
      run(python,['-m','playwright','install','chromium']);
    }
    stage('Validando o inicializador local');
    run(python,['-I','-c',modules[pkg]]);
  }
  stage('Pacote validado');
} catch(e) {
  if(e.code==='ENOENT') stage('Dependência ausente. Confira Node.js, npm e uv');
  if(e.code==='ETIMEDOUT') stage('Tempo de download esgotado');
  process.exit(1);
}
