/** Precache the exact Vite build, including the WASM chunk and local fonts.
 * Scope the namespace to the app path since several Pages apps share an origin.
 * A new worker activates once the last tab with the preceding build closes.
 * Voices, music and sounds are too heavy for a first visit. They enter their own
 * cache when they are first heard, and stay there until one of them changes.
 */
import { readdir, readFile, writeFile } from 'node:fs/promises'
import { createHash } from 'node:crypto'
const files = (await readdir('dist', { recursive: true, withFileTypes: true }))
  .filter(e => e.isFile() && e.name !== 'sw.js')
  .map(e => (e.parentPath + '/' + e.name).replaceAll('\\', '/').replace(/^dist\//, ''))
  .sort()
const heard = files.filter(path => /^(voice|music|sound)\//.test(path))
const digest = createHash('sha256'),
  tune = createHash('sha256')
let bytes = 0
for (const path of files) {
  const contents = await readFile('dist/' + path)
  if (heard.includes(path)) {
    tune.update(path).update(contents)
    continue
  }
  digest.update(path).update(contents)
  bytes += contents.byteLength
}
const ready = files.filter(path => !heard.includes(path))
const version = digest.digest('hex').slice(0, 20)
await writeFile(
  'dist/sw.js',
  `'use strict';
const base=self.registration.scope;
const prefix='auenwacht:'+new URL(base).pathname+':';
const key=prefix+'${version}';
const tunes='auenwacht-klang:'+new URL(base).pathname+':';
const sounds=tunes+'${tune.digest('hex').slice(0, 20)}';
const heard=/^(voice|music|sound)\\/[\\w-]+\\.mp3$/;
const files=${JSON.stringify(ready)}.map(path=>new URL(path,base).href);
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
`
)
console.log('Offline cache', version, ready.length, 'files,', (bytes / 1048576).toFixed(2), 'MiB')
