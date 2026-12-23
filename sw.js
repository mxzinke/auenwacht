'use strict';
const base=self.registration.scope;
const prefix='auenwacht:'+new URL(base).pathname+':';
const key=prefix+'af3ae04e89d12963b427';
const tunes='auenwacht-klang:'+new URL(base).pathname+':';
const sounds=tunes+'939ba6f55f01bc02a1da';
const heard=/^(voice|music|sound)\/[\w-]+\.mp3$/;
const files=["apple-touch-icon.png","assets/Die-fuenf-Siegel-SpKwSb7F.js","assets/Die-letzte-Saat-C0GwPiiH.js","assets/alegreya-latin-500-italic-CLRFusCx.woff2","assets/alegreya-latin-500-normal-C25lLdV_.woff2","assets/alegreya-latin-700-normal-Vpz_43wJ.woff2","assets/app-CJeDd4kE.js","assets/app-Ya_zjDnY.css","assets/atlas-Cd5NCVyy.webp","assets/aue-B1RC8IpQ.webp","assets/boughs-DeIjHrrS.webp","assets/cinzel-latin-600-normal-Dd5YO2UX.woff2","assets/device-DlbDn82O.js","assets/dialogs-DB94D33s.js","assets/engine-CTFtH78U.js","assets/engine_bg-C1rmDZeA.wasm","assets/forst-Ba0iAxM6.webp","assets/groundskeeper-BHrG7_EF.js","assets/index-BGQYHPC3.js","assets/index-BR4mk2yN.css","assets/letters-DSGm4tl7.js","assets/portraits-B3DDfBRQ.webp","assets/probe-Cf_GuAkP.js","assets/relief-DusByOTo.webp","assets/shader-CaUxLKeN.wasm","assets/source-sans-3-latin-wght-normal-Bo_j9asI.woff2","assets/surfaces-B9tCe7rG.webp","assets/three-DoHkHg8i.js","assets/world-C9kkHqyf.js","beasts/hof.bin.gz","beasts/hof.webp","beasts/hof_n.webp","beasts/klein.bin.gz","beasts/klein.webp","beasts/klein_n.webp","beasts/wild.bin.gz","beasts/wild.webp","beasts/wild_n.webp","crest.svg","icon-192.png","icon-512.png","index.html","licenses/Alegreya.txt","licenses/Auenwacht.txt","licenses/Cinzel.txt","licenses/Electron.txt","licenses/Klang.txt","licenses/QRCodeGenerator.txt","licenses/Rust.txt","licenses/SourceSans3.txt","licenses/Three.txt","linden/bud.webp","linden/gold.webp","linden/open.webp","linden/sealed.webp","linden/spring.webp","linden/summer.webp","linden/twig.webp","linden/wax.webp","linden/withered.webp","manifest.webmanifest","maskable.png","people/frau.bin","people/frau.webp","people/frau_n.webp","people/mann.bin","people/mann.webp","people/mann_n.webp","portraits/adelgund_droht.webp","portraits/adelgund_verliert.webp","portraits/anselm.webp","portraits/fass.webp","portraits/gerlind.webp","portraits/kunz_droht.webp","portraits/kunz_verliert.webp","portraits/ottokar_droht.webp","portraits/ottokar_verliert.webp","portraits/pankraz_droht.webp","portraits/pankraz_verliert.webp","portraits/ulrich.webp","portraits/vogt.webp","portraits/vogt_ernst.webp","portraits/vogt_froh.webp","portraits/vogt_still.webp","portraits/wulf_droht.webp","portraits/wulf_verliert.webp"].map(path=>new URL(path,base).href);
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
