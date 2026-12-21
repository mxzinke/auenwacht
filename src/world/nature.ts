import * as T from 'three'
import {Kit,type Vec} from './kit'
import {Random,noise,tau,hash} from './random'
import {Bark,Wood,Straw,Gold,Stone,Leaf,tint} from './palette'
import {dist,mirror,radius,segment,type State,type Point} from '../state'
import {fence,cart} from './details'
import {Land} from './land'
import {Skin} from './materials'

type Instance={x:number,y:number,z:number,yaw:number,scale:number,sy:number,color:number}
export class Instances {
  items:Instance[]=[]
  constructor(readonly geometry:T.BufferGeometry,readonly material:T.Material,readonly casts=true){}
  add(x:number,y:number,z:number,yaw:number,scale:number,sy=scale,color=0xffffff){
    this.items.push({x,y,z,yaw,scale,sy,color})
  }
  // A single forest-sized bounding sphere would make the driver process
  // every leaf in the valley for every camera. Cull compact districts.
  finish(parent:T.Group) {
    const groups=new Map<number,Instance[]>()
    for(const entry of this.items){
      const key=this.items.length<200?0:Math.floor(entry.x/17)*100+Math.floor(entry.z/17)
      if(!groups.has(key))groups.set(key,[])
      groups.get(key)!.push(entry)
    }
    for(const batch of groups.values())parent.add(this.mesh(batch))
  }
  private mesh(items:Instance[]){
    const obj=new T.InstancedMesh(this.geometry,this.material,items.length)
    const tmp=new T.Object3D()
    const c=new T.Color()
    items.forEach((v,i)=>{
      tmp.position.set(v.x,v.y,v.z)
      tmp.rotation.y=v.yaw
      tmp.scale.set(v.scale,v.sy,v.scale)
      tmp.updateMatrix()
      obj.setMatrixAt(i,tmp.matrix)
      obj.setColorAt(i,c.setHex(v.color))
    })
    obj.receiveShadow=true;obj.castShadow=this.casts;obj.computeBoundingSphere()
    return obj
  }
}

/** Every crown is made from the same few reusable tufts. The dark lower
 * canopy, trunks and highlighted tips read as separate layers in the sun. */
function oak(seed:number,detail:boolean){
  const k=new Kit(),r=new Random(seed)
  k.cylinder(0,-.17,0,.186,.084,2.4,Bark,7,Skin.Wood,.59,false)
  const n=detail?13:6
  for(let i=0;i<n;i++){
    const t=i/n,a=t*2.39*tau,s=Math.sqrt(1-t)*1.14
    const x=Math.sin(a)*s,z=Math.cos(a)*s,h=1.73+t*1.41+r.n(-.16,.19)
    const size=r.n(.62,.95)*(detail?1:1.19)
    const col=tint(0x88af45,r.n(.77,1.14)*(.86+.31*t))
    if(detail&&i<6)k.beam([0,.824+r.n(0,.63),0],[x,h,z],.111,Bark)
    k.blob(x,h,z,size*.88,size*r.n(.69,.93),size*.88,col,.54,.24,Skin.Leaves)
    for(let l=0;l<(detail?6:3);l++){
      const b=l*tau/(detail?6:3)+i,dx=Math.sin(b),dz=Math.cos(b)
      const off=r.n(-.4,.48)
      const qx=x+dx*size*.684,qz=z+dz*size*.684,y=h+off*size
      const w=r.n(.52,.92)*size,v=r.n(.63,1.15)*size
      const u=size*r.n(.29,.661)
      k.quad([qx-w*dz-u*dx,y-v*.68,qz+w*dx-u*dz],
        [qx+w*dz-u*dx,y-v*.68,qz-w*dx-u*dz],
        [qx+w*dz+u*dx,y+v*.93,qz-w*dx+u*dz],
        [qx-w*dz+u*dx,y+v*.93,qz+w*dx+u*dz],
        tint(col,r.n(.97,1.25)),Skin.Spray,[.46,.52,1.23,1.44])
    }
  }
  return k.geometry()
}
function pine(seed:number,detail:boolean){
  const k=new Kit(),r=new Random(seed)
  k.cylinder(0,-.12,0,.156,.044,3.8,Bark,7,Skin.Wood,.53,false)
  const n=detail?7:4
  for(let i=0;i<n;i++){
    const t=i/n,h=.516+t*3.59
    const width=1.12*(1-t*.785)*r.n(.91,1.105)
    const col=tint(0x4a8047,.73+r.n(-.06,.08)+t*.396)
    const count=detail?8:6,offset=r.n(0,.66)
    const pt=(j:number,w:number,y:number):Vec=>[Math.sin(j/count*tau+offset)*w,y,Math.cos(j/count*tau+offset)*w]
    for(let j=0;j<count;j++){
      const a=pt(j,width*.64,h+.213),b=pt(j+1,width*.64,h+.213)
      const top:Vec=[0,h+(1.286-.22*t),0]
      k.tri(a,b,top,tint(col,.71),Skin.Leaves,[.46,.65,.95])
      k.quad(pt(j-.28,width*1.23,h-.23),pt(j+1.28,width*1.23,h-.23),
        pt(j+1.1,width*.33,h+1.116),pt(j-.1,width*.33,h+1.116),tint(col,r.n(1.09,1.32)),Skin.Fir,[.95,.85,1.12,1.22])
    }
  }
  return k.geometry()
}
function bush(seed:number){
  const k=new Kit(),r=new Random(seed)
  for(let i=0;i<5;i++){
    const x=r.n(-.373,.43),z=r.n(-.35,.35),d=r.n(.23,.443)
    k.blob(x,d*.58,z,d,d*r.n(.77,1.12),d,tint(Leaf,r.n(.94,1.48)),.39,.22,Skin.Leaves)
  }
  return k.geometry()
}
function rock(seed:number,col=Stone){
  const k=new Kit(),r=new Random(seed)
  k.blob(0,0,0,1.046,.925,.81,col,.51,.28,Skin.Rock)
  k.blob(-.68,.016,.41,.615,.54,.631,tint(col,r.n(.72,1.14)),.56,.14,Skin.Rock)
  k.blob(.57,-.06,.5,.456,.37,.627,tint(col,r.n(.74,1.12)),.48,.21,Skin.Rock)
  return k.geometry()
}

function grass(seed:number,flower=false){
  const k=new Kit(),r=new Random(seed)
  for(let i=0;i<9;i++){
    const x=r.n(-.19,.19),z=r.n(-.18,.18),h=r.n(.115,.27)
    const a=r.n(0,tau),s=Math.sin(a),c=Math.cos(a)
    k.tri([x-.037*c,-.035,z+.037*s],[x+.037*c,-.035,z-.037*s],[x+s*.131,h,z+c*.131],tint(0x9ab749,r.n(.85,1.21)),Skin.Plain,[.36,.41,1.28])
    if(flower&&i%3===0)k.blob(x+s*.131,h,z+c*.131,.046,.032,.048,[0xffd642,0xfff9d1,0xf06133][seed%3])
  }
  return k.geometry()
}
function reeds(){
  const k=new Kit(),r=new Random(859)
  for(let i=0;i<13;i++){
    const a=r.n(0,tau),dx=Math.sin(a),dz=Math.cos(a)
    const x=dx*r.n(.03,.24),z=dz*r.n(.04,.23),h=r.n(.34,.71)
    const c=tint(0x9ba543,r.n(.71,1.14))
    k.tri([x-.056*dz,-.14,z+.056*dx],[x+.056*dz,-.14,z-.056*dx],[x+dx*.27,h,z+dz*.27],c)
    if(i%5===0){
      k.cylinder(x,-.1,z,.018,.014,h+.29,c,4,Skin.Plain,.6,false)
      k.cylinder(x,h+.064,z,.033,.026,.173,0x874325,5)
    }
  }
  return k.geometry()
}
function wheat(seed:number){
  const k=new Kit(),r=new Random(seed)
  for(let i=0;i<8;i++){
    const x=r.n(-.162,.172),z=r.n(-.14,.135),h=r.n(.381,.574)
    const c=tint(Straw,r.n(.83,1.19))
    const lean=r.n(.075,.17)
    k.tri([x-.036,-.052,z-.034],[x+.036,-.052,z+.035],[x+lean,h+.086,z],c,Skin.Plain,[.365,.355,1])
    k.tri([x+lean*.68,h-.14,z+.02],[x+lean+.027,h+.026,z+.012],[x+lean+.088,h+.19,z-.022],0xffda73)
    k.tri([x+lean*.68,h-.14,z],[x+lean-.038,h+.012,z-.02],[x+lean+.088,h+.19,z],0xf7c757)
  }
  return k.geometry()
}

// Reuse a low-poly canopy for the shadow pass and for navigation when
// graphics are software-rendered. Every trunk keeps its exact position.
function silhouette(pine:boolean){
  const b=new Kit()
  b.cylinder(0,-.08,0,.146,.11,1.9,Bark,4,Skin.Plain,.8,false)
  if(pine){
    for(let i=0;i<3;i++)b.cylinder(0,.41+i*1.14,0,1.18-i*.269,.01,2.13,[0x315832,0x3c723b,0x4e8e44][i],6,Skin.Plain,.54,false)
  }else{
    b.blob(0,2.17,0,1.81,1.45,1.72,0x87a538,.44,.17)
    b.blob(.08,3.01,.07,1.14,1.05,1.08,0x99b144,.62,.18)
  }
  return b.geometry()
}
// These paints live as long as the valley. Disposing them after every new
// road forces drivers to compile the entire foliage pipeline again.
export class FloraPaint {
  readonly leaves:T.Material
  readonly simple=new T.MeshLambertMaterial({vertexColors:true,side:T.DoubleSide})
  constructor(mat:T.Material){this.leaves=mat.clone();this.leaves.alphaTest=.389}
  dispose(){this.leaves.dispose();this.simple.dispose()}
}
export class Flora extends T.Group {
  readonly detail=new T.Group()
  readonly distant=new T.Group()
  proxy?:T.Material
  constructor(){
    super()
    this.add(this.detail,this.distant)
  }
  coarse(on:boolean){
    this.detail.visible=!on
    if(this.proxy)this.proxy.colorWrite=this.proxy.depthWrite=on
  }
}

export function vegetation(land:Land,state:State,mat:T.Material,paint:FloraPaint,low=false,software=false){
  const group=new Flora()
  const rnd=new Random(1451),g=land.g
  const bundles:Instances[]=[]
  const {leaves:trees,simple}=paint
  function make(geo:T.BufferGeometry,casts=true,material=mat){
    const b=new Instances(geo,material,casts);bundles.push(b);return b
  }
  const pines=[make(pine(32,!low),!software,trees),make(pine(37,false),!software,trees)]
  const oaks=[make(oak(127,!low),!software,trees),make(oak(31,false),!software,trees)]
  const clump=make(bush(113),!software),stones=make(rock(38,0x928e7e)),ore=make(rock(31,0x746663))
  const tuft=make(grass(48),false),daisy=make(grass(49,true),false),poppy=make(grass(50,true),false)
  const corn=make(wheat(43),false),rushes=make(reeds(),false)
  const extras=new Kit()
  if(software)group.proxy=simple
  const silhouettes=software?[new Instances(silhouette(true),simple,true),new Instances(silhouette(false),simple,true)]:null
  const areas=state.towns.flatMap(t=>t.buildings.flatMap(b=>b?[{p:b.at,r:radius(b.kind)}]:[]))
  if(state.banners)for(const p of land.posts)areas.push({p,r:3.85})
  const walls=state.towns.flatMap(t=>t.walls)
  const clear=(x:number,z:number,d:number)=>{
    // Keep the entire bridge deck and both parapets clear, including the
    // inside of the stone arches where vegetation can grow on the bank.
    if(land.river && Math.abs(z-2.5)<2.06+d && Math.abs(x-16)<5.9+d)return false
    const p:Point=[x,z]
    return !areas.some(a=>Math.abs(a.p[0]-x)<d+a.r && Math.abs(a.p[1]-z)<d+a.r&&dist(p,a.p)<a.r+d)
      && !walls.some(w=>segment(p,w.a,w.b)<d+.4)
  }
  const sides=state.mode==='duel'||state.mode==='skirmish'?[0,1]:[0]
  const crops:Point[]=[]
  for(const s of sides) {
    for(const f of state.towns[s].buildings){
      if(f?.kind!=='farm')continue
      rnd.seed=hash(Math.round(f.at[0]*2),Math.round(f.at[1]*2))*0xffffffff
      const center=mirror(f.at,s)
      const p=mirror([center[0]+1.15,center[1]+4.43],s)
      crops.push(p)
      const [x,z]=p
      const fw=2.868,fd=1.996
      const start=(a:number,b:number):Vec=>[x+a,land.y(x+a,z+b),z+b]
      const end=(a:number,b:number):Vec=>[x+a,land.y(x+a,z+b)+.026,z+b]
      for(let j=-fd;j<fd;j+=.289){
        for(let i=-fw;i<fw;i+=.29){
          const a=x+i,b=z+j,y=land.y(a,b)
          if(y<.45||!clear(a,b,.12)||land.pathDistance([a,b],1)<.23)continue
          extras.quad(end(i,j),end(i+.29,j),end(i+.29,j+.29),end(i,j+.29),0xbd922e)
          corn.add(a+rnd.n(-.055,.052),y,b+rnd.n(-.043,.044),rnd.n(-.21,.23),1.04,rnd.n(.86,1.32),rnd.pick([0xfffec3,0xffeff2,0xffffef]))
        }
      }
      for(const q of [-1,1]){
        if(clear(x+fw*q,z,.38))fence(extras,start(q*fw,-fd),start(q*fw,fd))
        if(clear(x,z+q*fd,.38))fence(extras,start(-fw,q*fd),start(fw-.84,q*fd))
      }
      for(const a of [-1,1]) {
        const px=x-.62*a,pz=z+1.26,y=land.y(px,pz)
        if(!clear(px,pz,.5))continue
        extras.cylinder(px,y,pz,.47,.36,.778,Gold,9,Skin.Straw)
        extras.cylinder(px,y+.765,pz,.384,.041,.38,0xffcf56,8,Skin.Straw)
        extras.cylinder(px,y+.396,pz,.454,.434,.059,Wood,9)
      }
    }
    const [x,z]=mirror([-4.78,2.06],s)
    if(clear(x,z,.13))cart(extras,x,land.y(x,z),z,-.178+s*Math.PI)
  }
  const field=(x:number,z:number)=>crops.some(([cx,cz])=>Math.abs(cx-x)<3.15&&Math.abs(cz-z)<2.33)
  // Leave the foreground of the cornfields and the approach to the mill
  // open on both sides, so the sails and sheaves stay legible.
  const nearCrops=(x:number,z:number)=>crops.some(([cx,cz])=>Math.abs(cx-x)<5.2&&Math.abs(cz-z)<5.75)
  const shadow=(x:number,z:number,r:number)=>land.crown(x,z,r)
  function tree(x:number,z:number,scale:number,evergreen:boolean,near:boolean){
    const y=land.y(x,z),angle=rnd.n(0,tau)
    const variant=near?0:1
    const color=evergreen?rnd.pick([0xc8e4ed,0xc0dfee,0xe6f3ff,0xdbe7ba,0xffffdb]):rnd.pick([0xe6f4bf,0xe3f4aa,0xe9ffc1,0xffce84,0xebffd1,0xc8eea0,0xb8e6d9])
    const sy=scale*rnd.n(.92,1.24)
    ;(evergreen?pines:oaks)[variant].add(x,y-.05,z,angle,scale,sy,color)
    silhouettes?.[evergreen?0:1].add(x,y-.05,z,angle,scale,sy,color)
    if(y<3.12)land.crown(x,z,scale*(evergreen?1.31:1.75),y+sy*(evergreen?4.7:3.88))
    shadow(x,z,scale*(evergreen?2.36:2.91))
    if(near&&rnd.chance(.41))clump.add(x+.55,y,z-.3,angle,.93)
  }
  // Poisson-like jitter. A tree's roots always respect roads, houses and walls.
  const span=low?1.95:1.61
  for(let iz=g.z0+.4;iz<g.z0+g.h-1;iz+=span){
    for(let ix=g.x0+.5;ix<g.x0+g.w-1;ix+=span) {
      // A building removes overlapping plants only. Later candidates
      // retain their shape and position, including after loading a save.
      rnd.seed=hash(Math.round(ix*10)+87,Math.round(iz*10))*0xffffffff
      const x=ix+rnd.n(-.67,.67),z=iz+rnd.n(-.693,.693)
      const zone=land.zone(x,z),y=land.y(x,z)
      const close=sides.some(s=>dist(mirror([x,z],s),[0,0])<25)
      const wild=zone===1||zone===6
      const road=land.pathDistance([x,z],3)
      if(y<.32||road<.22||field(x,z)||!clear(x,z,.26))continue
      const rocky=zone===2||zone===3
      if(rocky||rnd.chance(.106)||y>5.47||zone===6&&rnd.chance(.43)){
        const size=rocky?rnd.n(.49,1.21):zone===6?rnd.n(1.13,3.11):rnd.n(.16,.494)
        if(clear(x,z,size*.5)&&road>size*.6) {
          const large=zone===6||y>6
          ;(zone===3?ore:stones).add(x,y-.092,z,rnd.next()*tau,size,size*rnd.n(.64,large?1.83:1.19),rnd.pick([0xfff5e1,0xe6e1d5,0xf9f3ee]))
          shadow(x,z,size*1.68)
          if(zone===3)for(let i=0;i<3;i++)extras.blob(x+rnd.n(-.4,.42),y+size*.625,z+.47,.232,.26,.23,0xa96e47,.58)
        }
        if(rocky)continue
      }
      if(wild||rnd.chance(.145+noise(x*.11,z*.13)*.053)){
        const scale=rnd.n(.62,wild?1.32:.961)
        if(clear(x,z,scale*1.14)&&road>scale*.86&&y<9.3&&!nearCrops(x,z)) {
          const pine=(wild&&rnd.chance(.57))||(zone===6&&rnd.chance(.88))
          tree(x,z,scale,pine,close)
        }
      } else if(rnd.chance(.22)) {
        const s=rnd.n(.349,1.13)
        clump.add(x,y,z,rnd.n(-3,3),s,s,rnd.pick([0xd8f48f,0xe9f7bb,0xffce73,0xcdffd1]))
        shadow(x,z,s*1.25)
      }
    }
  }
  // Lots of scale cues in the playable part of the valley.
  for(let i=0;i<(low?6500:16500);i++){
    rnd.seed=hash(i,1703)*0xffffffff
    const x=rnd.n(-32,64),z=rnd.n(-31,36),zone=land.zone(x,z)
    const y=land.y(x,z)
    if(y<-.19||zone===7||field(x,z)||!clear(x,z,.021))continue
    const road=land.pathDistance([x,z],1.3)
    const a=rnd.n(0,tau),s=rnd.n(.45,1.13)
    if(y<.37&&road>.18){
      if(y<.24&&noise(x*.51,z*.57)>.416&&rnd.chance(.79)){
        rushes.add(x,y,z,a,s*1.12,1.13*s+.18)
      } else if(rnd.chance(.42)){
        stones.add(x,y-.062,z,a,s*.39,s*.33)
        shadow(x,z,s*.6)
      } else tuft.add(x,y,z,a,s,s*2.31)
      continue
    }
    if(road<.036||zone===6)continue
    if(road<.26&&rnd.chance(.36))stones.add(x,y-.003,z,a,s*.13,s*.066)
    else if(rnd.chance(.19)&&zone===0) (rnd.chance(.7)?daisy:poppy).add(x,y,z,a,s,s*.86)
    else if(zone!==1&&rnd.chance(.71))tuft.add(x,y,z,a,s,s)
  }
  for(const b of bundles)if(b.items.length){
    const fixed=b===stones||b===ore||b===corn
    b.finish(fixed?group:group.detail)
  }
  if(silhouettes)for(const b of silhouettes)b.finish(group.distant)
  group.add(extras.mesh(mat))
  return group
}
