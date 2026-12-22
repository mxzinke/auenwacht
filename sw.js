'use strict';
const base=self.registration.scope;
const prefix='auenwacht:'+new URL(base).pathname+':';
const key=prefix+'9c4985798bc568c9c4fd';
const tunes='auenwacht-klang:'+new URL(base).pathname+':';
const sounds=tunes+'303146bef7f9a14b208c';
const heard=/^(voice|music|sound)\/[\w-]+\.mp3$/;
const files=["apple-touch-icon.png","assets/alegreya-latin-500-italic-CLRFusCx.woff2","assets/alegreya-latin-500-normal-C25lLdV_.woff2","assets/alegreya-latin-700-normal-Vpz_43wJ.woff2","assets/atlas-DNx3to_Z.png","assets/aue-B1RC8IpQ.webp","assets/boughs-BSll0sfv.png","assets/cinzel-latin-600-normal-Dd5YO2UX.woff2","assets/engine-l9o8ohCA.js","assets/engine_bg-DpXfi40S.wasm","assets/forst-Ba0iAxM6.webp","assets/index-CTgE7F-w.css","assets/index-DiWxH-8n.js","assets/portraits-C3eiQOlk.webp","assets/source-sans-3-latin-wght-normal-Bo_j9asI.woff2","assets/three-DKhjK129.js","crest.svg","icon-192.png","icon-512.png","index.html","licenses/Alegreya.txt","licenses/Auenwacht.txt","licenses/Cinzel.txt","licenses/Klang.txt","licenses/QRCodeGenerator.txt","licenses/Rust.txt","licenses/SourceSans3.txt","licenses/Tauri.txt","licenses/Three.txt","manifest.webmanifest","maskable.png"].map(path=>new URL(path,base).href);
const entry=new URL('index.html',base).href;
self.addEventListener('install',e=>e.waitUntil(
  caches.open(key).then(c=>c.addAll(files.map(f=>new Request(f,{cache:'reload'}))))
));
// The player may opt into an earlier handover from a saved solo game.
// Never evict the cache under another open match on the same origin.
self.addEventListener('message',e=>{
  if(e.data!=='auenwacht:adopt'||!e.source?.id)return;
  e.waitUntil((async()=>{
    const pages=await self.clients.matchAll({type:'window',includeUncontrolled:true});
    const here=pages.filter(c=>c.url.startsWith(base));
    if(here.length!==1||here[0].id!==e.source.id){
      e.ports[0]?.postMessage('others');
      return;
    }
    await self.skipWaiting();
  })());
});
self.addEventListener('activate',e=>e.waitUntil((async()=>{
  for(const name of await caches.keys())if((name.startsWith(prefix)&&name!==key)||(name.startsWith(tunes)&&name!==sounds))await caches.delete(name);
  await self.clients.claim();
})()));
self.addEventListener('fetch',e=>{
  if(e.request.method!=='GET')return;
  const url=new URL(e.request.url);
  url.search='';
  const path=url.href===base?entry:url.href;
  if(url.href.startsWith(base)&&heard.test(url.href.slice(base.length))&&!e.request.headers.has('range')){
    e.respondWith(caches.open(sounds).then(async c=>{
      const hit=await c.match(url.href);
      if(hit)return hit;
      const reply=await fetch(e.request);
      if(reply.status===200)e.waitUntil(c.put(url.href,reply.clone()).catch(()=>{}));
      return reply;
    }));
    return;
  }
  if(!files.includes(path))return;
  e.respondWith(caches.open(key).then(c=>c.match(path)).then(hit=>hit||fetch(e.request)));
});
