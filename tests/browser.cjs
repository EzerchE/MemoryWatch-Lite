// Windows + Node 22+. No connection to a user's running browser.
const fs=require('node:fs'), path=require('node:path'), http=require('node:http');
const {spawn,execFileSync}=require('node:child_process'), assert=require('node:assert/strict');
const root=fs.mkdtempSync(path.resolve('dist/isolated-')), ext=path.join(root,'extension');
fs.cpSync(path.resolve('chrome'),ext,{recursive:true});
const m=require(path.join(ext,'manifest.json'));
assert.deepEqual(m.permissions,['activeTab','scripting','storage']);
assert(!m.host_permissions && !m.background);
m.host_permissions=['http://127.0.0.1/*'];
m.background={service_worker:'test.js'};
fs.writeFileSync(path.join(ext,'manifest.json'),JSON.stringify(m));
fs.writeFileSync(path.join(ext,'test.js'),"chrome.runtime.onInstalled.addListener(()=>chrome.tabs.create({url:'popup.html'}));");
let loads=0, browser, watchdog, socket;
function finish(ok){
 clearTimeout(watchdog);
 process.exitCode=ok?0:1;
 if(socket?.readyState===1) socket.send(JSON.stringify({id:1,method:'Browser.close'}));
 else if(browser && browser.exitCode===null) browser.kill();
 server.close();
}
const server=http.createServer((req,res)=>{
 res.writeHead(200,{'Content-Type':'text/html','Cache-Control':'no-store'});
 if(req.url==='/fixture') loads++;
 if(req.url.startsWith('/report/')){
   const label=decodeURIComponent(req.url.slice(8));
   let out;
   try {out=execFileSync('pwsh.exe',['-NoProfile','-File','tests/measure.ps1',String(browser.pid)],{windowsHide:true});}catch(e){console.error(e.message);res.end();finish(false);return;}
   console.log(label,out.toString().trim(),'loads',loads);
   res.end('ok');
   if(label.startsWith('ERROR')||label==='reloaded') finish(label==='reloaded'&&loads===(process.env.CONTROL?1:2));
   return;
 }
 res.end(req.url==='/fixture'?'<title>Fixture</title><script>window.data=new Uint8Array(32*1024*1024);for(let i=0;i<data.length;i+=4096)new DataView(data.buffer).setUint32(i,i+23)</script>':'<input>');
});
async function fixture(url,long,control){
 const sleep=ms=>new Promise(r=>setTimeout(r,ms));
 const report=s=>fetch(url+'/report/'+encodeURIComponent(s));
 try{
 const me=await chrome.tabs.getCurrent();
 const create=async route=>(await chrome.tabs.create({url:url+route})).id;
 const select=async id=>arm(await chrome.tabs.get(id));
 const release=async()=>unload((await chrome.storage.session.get('selection')).selection);
 const bad=await create('/input');
 await sleep(1200);
 let blocked=false;
 try{await select(bad);}catch(e){blocked=e.message.includes('interactive');}
 if(!blocked)throw Error('Form check failed');
 let id=await create('/fixture');
 await sleep(2000);
 await select(id);
 blocked=false;
 try{await release();}catch(e){blocked=e.message.includes('ungrouped');}
 if(!blocked)throw Error('Active tab check failed');
 await chrome.tabs.update(me.id,{active:true});
 await sleep(500);
 await report('before');
 if(!control) id=await release();
 const start=Date.now();
 for(const sec of (long ? [3,60,300] : [3])){
    await sleep(Math.max(0,start+sec*1000-Date.now()));
    if(!!(await chrome.tabs.get(id)).discarded===control)throw Error('Not discarded');
    await report(sec+'s');
 }
 await chrome.tabs.update(id,{active:true});
 await sleep(2200);
 await report('reloaded');
 }catch(e){await report('ERROR '+e.message);}
}
server.listen(0,'127.0.0.1',()=>{
 const url='http://127.0.0.1:'+server.address().port;
 fs.appendFileSync(path.join(ext,'popup.js'),'\n('+fixture.toString()+')("'+url+'",'+!!process.env.LONG+','+!!process.env.CONTROL+');');
 browser=spawn(process.env.TEST_BROWSER,['--user-data-dir='+path.join(root,'profile'),'--remote-debugging-port=0','--headless=new','--no-first-run','--no-default-browser-check','--disable-background-networking','--disable-sync','--disable-extensions-except='+ext,'--load-extension='+ext,'about:blank'],{windowsHide:true});
 browser.stderr.on('data',b=>{
   const address=b.toString().match(/DevTools listening on (ws:\/\/127\.0\.0\.1:\d+\/devtools\/browser\/[\w-]+)/);
   if(address) socket=new WebSocket(address[1]);
 });
 watchdog=setTimeout(()=>{console.error('Harness timed out');finish(false);},process.env.LONG?360000:25000);
});
