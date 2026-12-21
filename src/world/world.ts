import * as T from 'three'
import {type Catalog, type Point, type State, type Building, type Wall, built, clamp, between, dist, mix} from '../state'
import {paintKit} from './materials'
import {castle,bridge,watchtower,fort} from './castle'
import {Land,water} from './land'
import {house,construction,sails} from './houses'
import {vegetation} from './nature'
import {HouseKit} from './details'
import {banner} from './palette'
import {tau} from './random'
import {Composite} from './composite'
import {People} from './people'

export type Quality='low'|'normal'|'high'
export type Hit={type:'building',side:number,index:number}|{type:'wall',side:number,id:number}|{type:'squad',side:number,id:number}
export interface View { x:number,z:number,yaw:number,tilt:number,distance:number }
export const opening=(side=0):View=>({x:side?33.0:-1.0,z:side?12.4:-7.4,yaw:side?Math.PI+.145:.145,tilt:.655,distance:54.3})
const ahead=new T.Vector3(),clip=new T.Vector3()
const ndc=new T.Vector2()
const ray=new T.Raycaster()

function plumeTexture(){
  const c=document.createElement('canvas');c.width=c.height=64
  const p=c.getContext('2d')!
  const a=p.createRadialGradient(32,32,1,32,32,32)
  a.addColorStop(0,'rgba(255,255,255,1)');a.addColorStop(.493,'rgba(255,255,255,.55)');a.addColorStop(1,'rgba(255,255,255,0)')
  p.fillStyle=a;p.fillRect(0,0,64,64)
  return new T.CanvasTexture(c)
}
function release(obj:T.Object3D) {
  obj.traverse(node=>{
    if(node instanceof T.Mesh)node.geometry.dispose()
    if(node instanceof T.InstancedMesh)node.dispose()
    if(node instanceof T.Sprite)node.material.dispose()
  })
  obj.removeFromParent()
}
const angles=[.153,0,.235,.44,.407,-.281,.446,1.065,-1.741,.16]

export class World {
  readonly scene=new T.Scene()
  readonly camera=new T.PerspectiveCamera(36,1,.21,310)
  readonly renderer:T.WebGLRenderer
  readonly canvas:HTMLCanvasElement
  readonly landscape:Land
  private readonly sky=new T.HemisphereLight(0xe1ecff,0x939397,1.69)
  private readonly sun=new T.DirectionalLight(0xffebca,2.38)
  private readonly mist=new T.Fog(0xc3dce3,44,106)
  private readonly terrainWater:ReturnType<typeof water>
  readonly material=paintKit()
  readonly puffs=plumeTexture()
  readonly pass:Composite
  private readonly people:People
  private readonly pickables:T.Mesh[]=[]
  private structures=new T.Group()
  private flora?:T.Group
  private geometryKey=''
  private readonly flags:{geo:T.PlaneGeometry,size:number}[]=[]
  private readonly chimneys:T.Sprite[]=[]
  private readonly lights:T.Sprite[]=[]
  private readonly windmills:T.Mesh[]=[]
  private readonly flagPaint=[0,1].map(i=>new T.MeshLambertMaterial({color:banner(i),side:T.DoubleSide}))
  private shadowCenter:Point=[999,999]
  private day=0
  private lastNight=-1
  private width=0
  private height=0
  private pitchBias=0
  quality:Quality
  view:View
  goal:View
  side=0
  constructor(canvas:HTMLCanvasElement,catalog:Catalog,state:State,side:number,quality:Quality) {
    this.canvas=canvas;this.quality=quality;this.side=side
    this.renderer=new T.WebGLRenderer({canvas,antialias:false,alpha:false,powerPreference:'high-performance'})
    this.pass=new Composite(this.renderer)
    this.renderer.shadowMap.enabled=true
    this.renderer.shadowMap.type=T.PCFShadowMap
    this.renderer.shadowMap.autoUpdate=false
    this.sun.castShadow=true
    this.sun.shadow.normalBias=.027
    this.sun.shadow.bias=-.00019
    this.sun.shadow.radius=1.42
    this.sun.shadow.intensity=1
    this.sun.shadow.camera.near=.1;this.sun.shadow.camera.far=185
    this.scene.background=new T.Color(0xc3dce3);this.scene.fog=this.mist
    this.sky.layers.enable(1);this.sun.layers.enable(1)
    this.scene.add(this.sky,this.sun,this.sun.target)
    this.view=opening(side);this.goal={...this.view}
    this.landscape=new Land(catalog,state)
    this.people=new People(this.landscape,this.material,this.puffs)
    this.scene.add(this.people.group)
    this.people.update(state,state.tick,.016)
    this.terrainWater=water(this.landscape)
    this.terrainWater.layers.set(1)
    this.scene.add(this.landscape.terrain,this.landscape.horizon(),this.terrainWater)
    this.refresh(state)
    this.resize()
  }
  private structure(m:HouseKit,at:Point,y:number,rotation:number,hit?:Hit){
    const group=new T.Group()
    group.position.set(at[0],y,at[1]);group.rotation.y=rotation
    const model=m.mesh(this.material)
    if(hit){model.userData.hit=hit;this.pickables.push(model)}
    group.add(model)
    if(m.sails){
      const o=sails().mesh(this.material,false)
      o.position.set(...m.sails)
      if(hit){o.userData.hit=hit;this.pickables.push(o)}
      o.layers.set(1);group.add(o);this.windmills.push(o)
    }
    for(const f of m.flags) {
      const geo=new T.PlaneGeometry(1.38*f.size,.711*f.size,12,2)
      geo.translate(.69*f.size,-.356*f.size,0)
      const cloth=new T.Mesh(geo,this.flagPaint[f.side])
      cloth.position.set(...f.p)
      cloth.rotation.y=.183-rotation+f.yaw
      cloth.layers.set(1);group.add(cloth);this.flags.push({geo,size:f.size})
    }
    for(const [x,py,z] of m.smoke){
      for(let j=0;j<6;j++){
        const s=new T.Sprite(new T.SpriteMaterial({map:this.puffs,color:0xfaf0d7,transparent:true,opacity:.26,depthWrite:false}))
        s.position.set(x,py,z)
        s.userData.base=[x,py,z,j]
        s.layers.set(1);this.chimneys.push(s)
        group.add(s)
      }
    }
    for(const p of m.lights){
      const o=new T.Sprite(new T.SpriteMaterial({color:0xff9a32,blending:T.AdditiveBlending,map:this.puffs,depthWrite:false}))
      o.position.set(...p);o.scale.setScalar(.996);o.visible=false
      o.layers.set(1);this.lights.push(o);group.add(o)
    }
    this.structures.add(group)
  }
  building(b:Building,i:number,side:number,state:State){
    const [x,z]=b.at
    const t=state.towns[side]
    const m=!built(b)?construction():b.kind==='castle'?castle(side,t.keep,t.infirmary)
      :b.kind==='tower'?watchtower(side):house(b.kind,i,side)
    let yaw=(angles[i]??.184)+side*Math.PI
    if(i>9&&b.path.length>1){
      const v=b.path[b.path.length-2]
      yaw=Math.atan2(v[0]-x,v[1]-z)
      if(b.kind==='mill')yaw=.194+side*Math.PI
    }
    this.structure(m,b.at,this.landscape.y(x,z)+.035,yaw,{type:'building',side,index:i})
    if(b.kind==='castle')this.structures.children.at(-1)!.scale.y=.902
  }
  private wall(w:Wall,side:number){
    const p=between(w.a,w.b,.5),yaw=Math.atan2(w.a[1]-w.b[1],w.b[0]-w.a[0])
    this.structure(fort(w,side),p,this.landscape.y(...p),yaw,{type:'wall',side,id:w.id})
  }
  refresh(state:State){
    const key=this.quality+state.towns.map(t=>t.buildings.map(b=>b?[b.kind,b.at,built(b)].join(':'):'').join('/')+'-'+t.keep+t.infirmary+JSON.stringify(t.paving)+t.walls.map(w=>w.id+':'+w.open).join('|')).join('#')
    if(key===this.geometryKey)return
    this.pass.invalidate()
    this.geometryKey=key
    release(this.structures)
    this.structures=new T.Group()
    this.pickables.length=this.flags.length=this.chimneys.length=this.lights.length=this.windmills.length=0
    if(this.flora)release(this.flora)
    this.landscape.paint(state)
    this.flora=vegetation(this.landscape,state,this.material,this.quality==='low')
    this.scene.add(this.flora,this.structures)
    state.towns.forEach((t,s)=>{
      t.buildings.forEach((b,i)=>{if(b)this.building(b,i,s,state)})
      t.walls.forEach(w=>this.wall(w,s))
    })
    if(this.landscape.river)this.structure(bridge(),[16,2.5],0,0)
    this.lastNight=-1
    this.shadowCenter=[999,999]
  }
  resize(force=false){
    const w=this.canvas.clientWidth,h=this.canvas.clientHeight
    if(!w||!h||!force&&(w===this.width&&h===this.height))return
    this.width=w;this.height=h
    const max=this.quality==='high'?2:this.quality==='normal'?1.45:.86
    this.renderer.setPixelRatio(Math.min(window.devicePixelRatio || 1,max))
    this.renderer.setSize(w,h,false)
    this.camera.aspect=w/h
    this.camera.fov=36+clamp(1.37-w/h,0,.8)*14
    this.camera.updateProjectionMatrix()
    this.pitchBias=clamp(1.13-w/h)*.111
    const size=this.quality==='low'?1024:this.quality==='high'?4096:2048
    if(this.sun.shadow.mapSize.x!==size){
      this.sun.shadow.mapSize.set(size,size)
      this.sun.shadow.map?.dispose();this.sun.shadow.map=null
    }
    this.renderer.shadowMap.needsUpdate=true
  }
  setQuality(q:Quality,state:State){this.quality=q;this.refresh(state);this.resize(true)}
  setNight(night:number){
    this.day=clamp(night)
    if(this.lastNight===this.day)return
    this.pass.invalidate()
    const n=this.day;this.lastNight=n
    this.sun.color.setHex(0xffebca).lerp(new T.Color(0x9ac4ff),n)
    this.sky.color.setHex(0xe1ecff).lerp(new T.Color(0x7493ca),n)
    this.sky.groundColor.setHex(0x99928a).lerp(new T.Color(0x464863),n)
    this.sky.intensity=mix(1.82,.88,n)
    this.sun.intensity=mix(2.95,.65,n)
    this.mist.color.setHex(0xc3dce3).lerp(new T.Color(0x233555),n)
    ;(this.scene.background as T.Color).copy(this.mist.color)
    this.terrainWater.material.uniforms.uLight.value=mix(1,.24,n)
    for(const s of this.lights){s.visible=n>.12;s.material.opacity=clamp(n*1.52)}
  }
  updateCamera(dt:number,snap=false){
    const dest=this.goal,v=this.view
    dest.x=clamp(dest.x,-34,66);dest.z=clamp(dest.z,-37,42)
    dest.distance=clamp(dest.distance,8.5,91);dest.tilt=clamp(dest.tilt,.35,1.34)
    for(const k of ['x','z','yaw','tilt','distance'] as const) {
      const d=dest[k]-v[k]
      v[k]=snap||Math.abs(d)<.0008?dest[k]:mix(v[k],dest[k],1-Math.exp(-dt*12.7))
    }
    this.resize()
    const {x,z,yaw,distance}=v,tilt=v.tilt+this.pitchBias
    const y=mix(this.landscape.walk(x,z),1.5,clamp((distance-12)/32))+.54
    ahead.set(x,y,z)
    const r=distance*Math.cos(tilt)
    this.camera.position.set(x+Math.sin(yaw)*r,y+Math.sin(tilt)*distance,z+Math.cos(yaw)*r)
    this.camera.lookAt(ahead)
    this.camera.updateMatrixWorld()
    this.mist.near=distance*.908
    this.mist.far=distance+Math.min(68,31+distance*.276)
    if(dist(this.shadowCenter,[x,z])>7){
      this.shadowCenter=[x,z]
      const extent=clamp(distance*.89,31,61)
      const shadow=this.sun.shadow.camera
      shadow.left=shadow.bottom=-extent
      shadow.right=shadow.top=extent
      shadow.updateProjectionMatrix()
      this.sun.position.set(x-41,52,z+32);this.sun.target.position.set(x,0,z)
      this.renderer.shadowMap.needsUpdate=true
    }
  }
  lookAt(p:Point,zoom?:number){
    this.goal.x=p[0];this.goal.z=p[1]
    if(zoom!==undefined)this.goal.distance=zoom
  }
  reset(){this.goal=opening(this.side)}
  pan(x:number,y:number) {
    const yaw=this.goal.yaw
    this.goal.x+=x*Math.cos(yaw)+y*Math.sin(yaw)
    this.goal.z+=y*Math.cos(yaw)-x*Math.sin(yaw)
  }
  private pointRay(x:number,y:number) {
    ndc.set(x/this.width*2-1,1-y/this.height*2)
    ray.setFromCamera(ndc,this.camera)
    return ray
  }
  pick(x:number,y:number):Hit|undefined{
    return this.pointRay(x,y).intersectObjects(this.pickables,false)[0]?.object.userData.hit
  }
  groundAt(x:number,y:number):Point|undefined{
    const r=this.pointRay(x,y).ray
    if(r.direction.y>=-.025)return
    let d=-r.origin.y/r.direction.y
    for(let i=0;i<6;i++){
      r.at(d,clip)
      const h=this.landscape.walk(clip.x,clip.z)
      d=(h-r.origin.y)/r.direction.y
    }
    r.at(d,clip)
    return [clip.x,clip.z]
  }
  screen(at:Point,dy=0):Point {
    clip.set(at[0],this.landscape.walk(...at)+dy,at[1]).project(this.camera)
    return [(clip.x+1)*this.width*.5,(1-clip.y)*this.height*.5]
  }
  actors(state:State,tick:number,dt:number){this.people.update(state,tick,dt)}
  render(t:number,dt:number,night=0){
    this.updateCamera(dt)
    this.setNight(night)
    for(let i=0;i<this.windmills.length;i++)this.windmills[i].rotation.z=.528+t*.439+i
    this.terrainWater.material.uniforms.uTime.value=t
    for(let j=0;j<this.flags.length;j++){
      const {geo,size}=this.flags[j]
      const p=geo.attributes.position
      for(let i=0;i<p.count;i++){
        const u=(i%13)/12,v=Math.floor(i/13)/2
        const wave= Math.sin(-t*3.1+u*5.84+j*.7+v*.54)*.17+Math.sin(-t*6.37+u*12.6+j)*.045
        p.setXYZ(i,u*1.26*size,(-v*.69-u*u*.077+wave*u*.47)*size,wave*(.3+u)*size)
      }
      p.needsUpdate=true
      geo.computeVertexNormals()
    }
    this.chimneys.forEach((s,i)=>{
      const [x,y,z,j]=s.userData.base as number[]
      const v=(t*.219+j/6+(i-j)*.1687)%1
      s.position.set(x+v*v*1.39+Math.sin(t*1.8+i)*v*.134,y+v*2.33,z+.2*Math.sin(i+v*tau))
      s.scale.setScalar(.371+v*1.02)
      s.material.opacity=.53*(1-v)
    })
    this.pass.render(this.scene,this.camera,this.view.distance,this.quality,(Object.keys(this.goal) as (keyof View)[]).some(k=>this.view[k]!==this.goal[k]))
  }
  dispose(){
    release(this.scene)
    this.material.map?.dispose();this.material.dispose()
    this.landscape.terrain.material.map?.dispose()
    this.terrainWater.material.dispose();this.landscape.terrain.material.dispose()
    this.people.dispose();this.pass.dispose();this.sun.shadow.dispose();this.puffs.dispose()
    for(const m of this.flagPaint)m.dispose()
    this.renderer.dispose()
  }
}
