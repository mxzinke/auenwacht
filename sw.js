'use strict';
const base=self.registration.scope;
const prefix='auenwacht:'+new URL(base).pathname+':';
const key=prefix+'31d8448d2fe56c4c0a05';
const files=["apple-touch-icon.png","assets/alegreya-latin-500-normal-C25lLdV_.woff2","assets/alegreya-latin-700-normal-Vpz_43wJ.woff2","assets/atlas-DNx3to_Z.png","assets/aue-uM0TfsX5.webp","assets/cinzel-latin-600-normal-Dd5YO2UX.woff2","assets/engine-C9JjMUwH.js","assets/engine_bg-BTQSAOft.wasm","assets/forst-DaapNl2h.webp","assets/index-BPI-u2gY.css","assets/index-CWlhx5CD.js","assets/portraits-iTR5ZRfH.webp","assets/source-sans-3-latin-wght-normal-Bo_j9asI.woff2","assets/three-BxgHERFJ.js","crest.svg","icon-192.png","icon-512.png","index.html","licenses/Alegreya.txt","licenses/Auenwacht.txt","licenses/Cinzel.txt","licenses/QRCodeGenerator.txt","licenses/Rust.txt","licenses/SourceSans3.txt","licenses/Tauri.txt","licenses/Three.txt","manifest.webmanifest","maskable.png"].map(path=>new URL(path,base).href);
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
