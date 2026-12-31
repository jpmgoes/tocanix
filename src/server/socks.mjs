// One loopback HTTP endpoint per browser. Every connection must use upstream.
// The Rust launcher sends the socket inode only after the browser is ready.
import {Server} from 'proxy-chain';
import {statSync} from 'node:fs';
import {createInterface} from 'node:readline';
const input = createInterface({input:process.stdin})[Symbol.asyncIterator]();
const {upstream,socket}=JSON.parse((await input.next()).value);
const url=new URL(upstream);
if (url.protocol!=='socks5h:' || !url.hostname || !url.port) process.exit(1);
const relay=new Server({
  host:'127.0.0.1', port:0,
  prepareRequestFunction:()=>({upstreamProxyUrl:upstream})
});
await relay.listen();
process.stdout.write(relay.port+'\n');
const line=await input.next();
if (line.done) process.exit(1);
const inode=BigInt(line.value);
function watch(){
  try {
    const info=statSync(socket,{bigint:true});
    if(info.isSocket() && info.ino===inode) return;
  } catch {}
  process.exit(0);
}
watch();
setInterval(watch,1000);
