import * as T from 'three'
import { type Ground, type Catalog, type Point, type State, clamp, mix, mirror, dist, radius, segment, between } from '../state'
import {Random, noise, smooth, tau} from './random'
import {bridgeY} from './castle'

export interface Road {a:Point,b:Point,width:number,paved:boolean,path:boolean}
const sizeX=2048,sizeY=1720
const sq=(a:number)=>a*a
export class Land {
  readonly g:Ground
  readonly roads:Road[]=[]
  readonly terrain:T.Mesh<T.PlaneGeometry,T.MeshLambertMaterial>
  private canvas=document.createElement('canvas')
  private base=document.createElement('canvas')
  private readonly field:Float32Array
  readonly c:CanvasRenderingContext2D
  private readonly baseRoads:Road[]=[]
  readonly river:boolean
  constructor(cat:Catalog,state:State){
    const g=this.g=cat.ground
    this.river=state.land==='aue'
    this.field=Float32Array.from(g.cm,h=>h*.01)
    // Natural flat terraces under the original houses. The walking surface
    // and the rendered terrain both read from this smoothed field.
    for(const town of state.towns) for(const b of town.buildings.slice(0,10)) {
      if(!b)continue
      const [x,z]=b.at, r=radius(b.kind), y=this.y(x,z)
      for(let j=Math.floor(z-r-2);j<z+r+2;j++)for(let i=Math.floor(x-r-2);i<x+r+2;i++){
        const d=Math.hypot(i-x,j-z)
        const n=(j-g.z0)*g.w+i-g.x0
        this.field[n]=mix(this.field[n],y,smooth(clamp((r+1.25-d)/1.48)))
      }
    }
    const {lanes,nodes}=cat.net
    for(let i=0;i<lanes.length;i++){
      const e=lanes[i]
      for(let s=0;s<2;s++){
        if(s && state.mode!=='duel' && i>=8)continue
        const a=mirror(nodes[e.a],s),b=mirror(nodes[e.b],s)
        this.baseRoads.push({a,b,width:i<8?1.42:i<15||i>=23&&i<28?1.12:.84,paved:false,path:false})
      }
    }
    this.canvas.width=this.base.width=sizeX
    this.canvas.height=this.base.height=sizeY
    this.c=this.canvas.getContext('2d',{willReadFrequently:true})!
    this.grass()
    const texture=new T.CanvasTexture(this.canvas)
    texture.colorSpace=T.SRGBColorSpace
    texture.flipY=false
    texture.anisotropy=4
    const geo=new T.PlaneGeometry(g.w-1,g.h-1,(g.w-1)*2,(g.h-1)*2)
    geo.rotateX(-Math.PI/2)
    geo.translate(g.x0+(g.w-1)*.5,0,g.z0+(g.h-1)*.5)
    const p=geo.getAttribute('position'),uv=geo.getAttribute('uv')
    for(let i=0;i<p.count;i++){
      p.setY(i,this.y(p.getX(i),p.getZ(i)))
      uv.setY(i,1-uv.getY(i))
    }
    geo.computeVertexNormals()
    const mat=new T.MeshLambertMaterial({map:texture})
    this.terrain=new T.Mesh(geo,mat)
    this.terrain.receiveShadow=true
  }
  zone(x:number,z:number){
    const g=this.g
    const a=Math.round(x)-g.x0,b=Math.round(z)-g.z0
    return a<0||b<0||a>=g.w||b>=g.h?6:g.biome[b*g.w+a]
  }
  y(x:number,z:number) {
    const g=this.g
    const p=clamp(x-g.x0,0,g.w-1.00001),q=clamp(z-g.z0,0,g.h-1.00001)
    const i=p|0,j=q|0,f=this.field,n=j*g.w+i
    const a=p-i,b=q-j
    return mix(mix(f[n],f[n+1],a),mix(f[n+g.w],f[n+g.w+1],a),b)
  }
  walk(x:number,z:number){
    const y=this.y(x,z)
    return this.river&&x>10.9&&x<21.1&&Math.abs(z-2.5)<1.29?Math.max(y,bridgeY(x)):y
  }
  pathDistance(p:Point,limit=20){
    let d=limit
    for(const {a,b,width} of this.roads){
      if(Math.min(a[0],b[0])-d-1>p[0]||Math.max(a[0],b[0])+d+1<p[0]||Math.min(a[1],b[1])-d-1>p[1]||Math.max(a[1],b[1])+d+1<p[1])continue
      d=Math.min(d,segment(p,a,b)-width*.5)
    }
    return d
  }
  private grass(){
    const g=this.g
    const tmp=document.createElement('canvas')
    tmp.width=sizeX/2;tmp.height=sizeY/2
    const ctx=tmp.getContext('2d')!
    const out=ctx.createImageData(tmp.width,tmp.height),data=out.data
    const r=new Random(492)
    for(let j=0,k=0;j<tmp.height;j++)for(let i=0;i<tmp.width;i++,k+=4){
      const x=g.x0+i/tmp.width*(g.w-1),z=g.z0+j/tmp.height*(g.h-1)
      const y=this.y(x,z),zone=this.zone(x,z)
      const steep=Math.hypot(this.y(x+.45,z)-this.y(x-.45,z),this.y(x,z+.45)-this.y(x,z-.45))
      const q=noise(x*.31,z*.31),patch=noise(x*.136-2,z*.149+17)
      const local=noise(x*1.1,z*1.21),sprig=noise(x*3.1,z*3.2)
      const d=(q-.5)*25+(patch-.42)*32+(local-.5)*19+(sprig-.5)*19+r.n(-7,7)
      const autumn=clamp((patch-.55)*3.1+.36*q)
      const mountain=clamp((steep-.32)*2.56+(y-4.9)*.35+local*.39)
      const gravel=clamp(.24+(steep-.26)*2.62+local*.43+(zone===2||zone===3?.34:0))
      const coast=1-smooth(clamp((y-.14+.24*(q-.5)+.2*(local-.5))/.52))
      const forest=zone===1?.93:1
      const gold=zone===5?6:0
      const rr=mix(94+autumn*39+gold,143,gravel*.48)
      const gg=mix(153+autumn*14,140,gravel*.48)
      const bb=mix(74-autumn*6,80,gravel*.48)
      const wet=clamp((y+.24)*2)
      data[k]  =mix(mix(rr*forest,126,mountain),153+wet*50,coast)+d
      data[k+1]=mix(mix(gg*forest,126,mountain),150+wet*25,coast)+d*.86
      data[k+2]=mix(mix(bb*forest,112,mountain),105+wet*19,coast)+d*.63
      data[k+3]=255
    }
    ctx.putImageData(out,0,0)
    const base=this.base.getContext('2d',{willReadFrequently:true})!
    base.drawImage(tmp,0,0,sizeX,sizeY)
    // Short paint marks break up the grass without a repeating texture.
    for(let k=0;k<117000;k++){
      const x=r.n(0,sizeX),y=r.n(0,sizeY),l=r.n(.5,2.4)
      base.fillStyle=r.chance(.5)?'rgba(72,81,35,.18)':'rgba(252,237,157,.19)'
      base.fillRect(x,y,l,l*.59)
    }
  }
  patch(x:number,z:number,r:number,color:string,power=.46,aspect=1){
    const c=this.c
    c.save()
    c.translate(x,z);c.scale(1,aspect)
    const grad=c.createRadialGradient(0,0,0,0,0,r)
    grad.addColorStop(0,color);grad.addColorStop(power,color);grad.addColorStop(1,'transparent')
    c.fillStyle=grad;c.fillRect(-r,-r,r*2,r*2)
    c.restore()
  }

  private paintRoad(road:Road,part:number,layer:number) {
    const c=this.c,{a,b,width:w,paved}=road,rng=new Random(part*83+127)
    const d=dist(a,b),ux=-(a[1]-b[1])/d,uz=(a[0]-b[0])/d
    if(d<.002)return
    if(layer<3){
      c.strokeStyle=(paved?['#55402c6c','#9e8d73','#857964']:['#bc9e626e','#b59a6bcb','#ceb077'])[layer]
      c.lineWidth=w*[1.47,1.14,.91][layer]
      c.beginPath();c.moveTo(...a);c.lineTo(...b);c.stroke()
      return
    }
    if(!paved) {
      for(let i=0;i<d*17;i++){
        const [x,z]=between(a,b,rng.next()),s=rng.n(-.53,.53)*w
        c.fillStyle=rng.chance(.34)?'#d8b5768a':'#bd9c653b'
        c.beginPath();c.arc(x+ux*s,z+uz*s,rng.n(.056,.241)*w,0,tau);c.fill()
      }
      if(w>1.01){
        c.strokeStyle='#89623c3b';c.lineWidth=.066
        for(const s of [-1,1]){
          c.beginPath();c.moveTo(a[0]+ux*.305*s,a[1]+uz*.305*s);c.lineTo(b[0]+ux*.305*s,b[1]+uz*.305*s);c.stroke()
        }
      }
      for(let i=0;i<d*53;i++){
        const [x,z]=between(a,b,rng.next()),s=rng.n(-.66,.66)*w
        c.fillStyle=rng.pick(['#63432859','#ffe1a36a','#ffe0a048','#82714975','#76653b50'])
        const r=rng.n(.025,.112)
        c.fillRect(x+ux*s,z+uz*s,r,r*.75)
      }
    } else {
      c.save();c.translate(...a);c.rotate(Math.atan2(b[1]-a[1],b[0]-a[0]))
      for(let j=0;j<6;j++){
        for(let x=j%2*-.12;x<d;x+=.252){
          c.fillStyle=rng.pick(['#b9ae98','#afa490','#cec2a7','#a39983','#c6b59b'])
          c.beginPath();c.roundRect(x,(j-3)*w/6,.229,w/6-.022,.033);c.fill()
        }
      }
      c.restore()
    }
  }
  paint(state:State){
    const c=this.c,g=this.g
    c.resetTransform();c.drawImage(this.base,0,0)
    const sx=sizeX/(g.w-1),sz=sizeY/(g.h-1)
    c.setTransform(sx,0,0,sz,-g.x0*sx,-g.z0*sz)
    c.lineCap=c.lineJoin='round'
    this.roads.length=0;this.roads.push(...this.baseRoads)
    const add=(path:Point[],paved:boolean,pathOnly=false)=>{
      for(let i=1;i<path.length;i++){
        const a=path[i-1],b=path[i]
        if(!paved&&this.roads.some(e=>dist(e.a,a)<.01&&dist(e.b,b)<.01||dist(e.a,b)<.01&&dist(e.b,a)<.01))continue
        this.roads.push({a,b,width:paved?1.26:.78,paved,path:pathOnly})
      }
    }
    for(const town of state.towns) {
      for(const b of town.buildings) {
        if(!b)continue
        const r=radius(b.kind),[x,z]=b.at
        this.patch(x,z,r*1.43,b.kind==='castle'?'#847963ce':'#c6a674c4',.66)
        if(b.kind!=='castle') add(b.path,false,true)
      }
    }
    for(const t of state.towns)for(const path of t.paving)add(path,true)
    for(const paved of [false,true])for(let n=0;n<4;n++)this.roads.forEach((road,i)=>{
      if(paved===road.paved)this.paintRoad(road,i,n)
    })
    for(const town of state.towns){
      for(const b of town.buildings) {
        if(!b)continue
        const [x,z]=b.at,r=radius(b.kind)
        if(b.kind==='market'){
          this.patch(x,z,3.54,'#cfb37f',.78)
          const rng=new Random(32)
          for(let j=1;j<12;j++){
            const l=j*.235,amount=Math.floor(l*21)
            for(let i=0;i<amount;i++){
              const a=i/amount*tau
              c.fillStyle=rng.pick(['#a8926b','#b89c75','#d5bd8d','#bba888','#c6b288'])
              c.beginPath();c.ellipse(x+Math.cos(a)*l,z+Math.sin(a)*l,.106,.133,a,0,tau);c.fill()
            }
          }
        }
        this.patch(x,z,r*1.51,'#36281457',.51,.91)
        this.patch(x,z,r*1.21,'#2c22175a',.55,.91)
      }
      for(const w of town.walls) {
        c.strokeStyle='#38271854';c.lineWidth=.98;c.beginPath();c.moveTo(...w.a);c.lineTo(...w.b);c.stroke()
      }
    }
    this.terrain.material.map!.needsUpdate=true
  }
  /** Low-frequency hills beyond the playable area keep the horizon continuous. */
  horizon() {
    const geo=new T.PlaneGeometry(340,310,89,85)
    geo.rotateX(-Math.PI/2);geo.translate(16,0,2.5)
    const p=geo.attributes.position,cols=new Float32Array(p.count*3)
    const col=new T.Color()
    for(let i=0;i<p.count;i++){
      const x=p.getX(i),z=p.getZ(i)
      const dx=Math.abs(x-16)-57,dz=Math.abs(z-2.5)-47
      const d=Math.max(dx,dz)
      const n=noise(x*.071,z*.055),k=noise(x*.24,z*.193)
      const h=d<=-1?-3:mix(this.y(x,z)-.63,3+sq(n)*26+k*5,clamp(d/11))
      p.setY(i,h)
      col.setHex(h>16?0x938f86:0x50723f).multiplyScalar(.64+.46*k)
      col.toArray(cols,i*3)
    }
    geo.setAttribute('color',new T.BufferAttribute(cols,3));geo.computeVertexNormals()
    return new T.Mesh(geo,new T.MeshLambertMaterial({vertexColors:true,flatShading:true}))
  }
}

export function water(land:Land) {
  const geo=new T.PlaneGeometry(116,98,232,196)
  geo.rotateX(-Math.PI/2);geo.translate(16,.05,2.5)
  const p=geo.getAttribute('position'),depth=new Float32Array(p.count)
  for(let i=0;i<p.count;i++)depth[i]=.05-land.y(p.getX(i),p.getZ(i))
  geo.setAttribute('depth',new T.BufferAttribute(depth,1))
  const indices:number[]=[], idx=geo.index!.array
  for(let i=0;i<idx.length;i+=3) {
    if(Math.max(depth[idx[i]],depth[idx[i+1]],depth[idx[i+2]])>-.18)indices.push(idx[i],idx[i+1],idx[i+2])
  }
  geo.setIndex(indices)
  const mat=new T.ShaderMaterial({
    uniforms:{uTime:{value:0},uLight:{value:1}},
    vertexShader:`
    attribute float depth;
    varying float vDepth;
    varying vec3 worldPos;
    void main() {
      vDepth=depth;
      worldPos=position;
      gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1.);
    }`,
    fragmentShader:`
    uniform float uTime;
    uniform float uLight;
    varying float vDepth;
    varying vec3 worldPos;
    float hash(vec2 p){
      vec3 p3=fract(vec3(p.xyx)*.1031);
      p3+=dot(p3,p3.yzx+33.33);
      return fract((p3.x+p3.y)*p3.z);
    }
    float n(vec2 p) {
      vec2 i=floor(p),f=fract(p); f=f*f*(3.-2.*f);
      return mix(mix(hash(i),hash(i+vec2(1.,0.)),f.x),mix(hash(i+vec2(0.,1.)),hash(i+1.),f.x),f.y);
    }
    void main(){
      vec2 p=worldPos.xz;
      float t=uTime;
      vec3 eye=normalize(cameraPosition-worldPos);
      float rip=n(p*vec2(3.,16.)+vec2(t*.54,-t*1.8))*.57+n(p*vec2(4.,8.)-vec2(t*.37,t*1.13))*.43;
      float d=max(0.,vDepth+rip*.105-.065);
      vec3 deep=vec3(.018,.144,.204),shoal=vec3(.069,.348,.361);
      vec3 col=mix(vec3(.29,.43,.328),shoal,smoothstep(.0,.32,d));
      col=mix(col,deep,smoothstep(.22,1.14,d));
      float fresnel=pow(1.-eye.y,2.);
      float trail=n(p*vec2(1.13,4.91)-vec2(.5,.8)*t);
      float shimmer=smoothstep(.787,.934,rip+.19*trail-.046);
      col+=vec3(.1,.19,.218)*(rip-.37)+vec3(.3,.48,.665)*fresnel;
      col+=vec3(.08,.176,.162)*smoothstep(.76,.87,trail);
      col+=vec3(.28,.34,.38)*shimmer;
      col+=vec3(.19,.24,.211)*(1.-smoothstep(.02,.075,abs(d-.078-.06*trail)));
      col*=uLight;
      gl_FragColor=vec4(col,1.);
      #include <tonemapping_fragment>
      #include <colorspace_fragment>
    }`
  })
  return new T.Mesh(geo,mat)
}
