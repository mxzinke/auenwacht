'use strict';
const base=self.registration.scope;
const prefix='auenwacht:'+new URL(base).pathname+':';
const key=prefix+'bc207d4f7a88b7a71c8d';
const files=["apple-touch-icon.png","assets/alegreya-latin-500-normal-C25lLdV_.woff2","assets/alegreya-latin-700-normal-Vpz_43wJ.woff2","assets/atlas-DNx3to_Z.png","assets/aue-CJE282V5.webp","assets/cinzel-latin-600-normal-Dd5YO2UX.woff2","assets/engine-BFnT4Sb1.js","assets/engine_bg-CK1WaC-0.wasm","assets/forst-oP37oJj-.webp","assets/index-CKpQ1x_N.js","assets/index-SZHcS9i8.css","assets/portraits-iTR5ZRfH.webp","assets/source-sans-3-latin-wght-normal-Bo_j9asI.woff2","crest.svg","icon-192.png","icon-512.png","index.html","licenses/Alegreya.txt","licenses/Cinzel.txt","licenses/SourceSans3.txt","licenses/Tauri.txt","licenses/Three.txt","manifest.webmanifest","maskable.png"].map(path=>new URL(path,base).href);
const entry=new URL('index.html',base).href;
self.addEventListener('install',e=>e.waitUntil(
  caches.open(key).then(c=>c.addAll(files.map(f=>new Request(f,{cache:'reload'}))))
));
self.addEventListener('activate',e=>e.waitUntil((async()=>{
  for(const name of await caches.keys())if(name.startsWith(prefix)&&name!==key)await caches.delete(name);
  await self.clients.claim();
})()));
self.addEventListener('fetch',e=>{
  if(e.request.method!=='GET')return;
  const url=new URL(e.request.url);
  url.search='';
  const path=url.href===base?entry:url.href;
  if(!files.includes(path))return;
  e.respondWith(caches.open(key).then(c=>c.match(path)).then(hit=>hit||fetch(e.request)));
});
