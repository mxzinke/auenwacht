import type {App} from '../app'
import type {Tool} from './settings'
import {type Point, type Ground, clamp, dist, segment, mirror, radius, between, built, type Kind, type Fort} from '../state'
import {hash,tau} from '../world/random'
import {time} from '../state'

export const fortType=(t:Tool):t is Fort=>t==='timber'||t==='stone'||t==='gate'
export const lineTool=(t:Tool)=>t==='road'||fortType(t)
export const snap=(p:Point):Point=>[Math.round(p[0]*2)/2,Math.round(p[1]*2)/2]
export const onGrid=([x,z]:Point,g:Ground)=>x>=g.x0&&x<g.x0+g.w&&z>=g.z0&&z<g.z0+g.h
export function placement(a:App,p:Point,tool:Tool):string {
  const land=a.world.landscape,r=lineTool(tool)?.12:radius(tool as Kind)
  const g=a.catalog.ground
  if(!onGrid(p,g)||mirror(p,a.side)[0]+r>15.9)return 'Außerhalb des eigenen Gebiets'
  if([4,6,7].includes(land.zone(...p)))return 'Hier ist kein Baugrund'
  if(!lineTool(tool)){
    const h=land.y(...p)
    let ore=false
    for(let i=-7;i<=7;i++)for(let j=-7;j<=7;j++){
      const d=Math.hypot(i,j),x=Math.round(p[0])+i,z=Math.round(p[1])+j
      if(d<=7&&land.zone(x,z)===3)ore=true
      if(Math.hypot(x-p[0],z-p[1])>r)continue
      if([4,6,7].includes(land.zone(x,z))||Math.abs(land.y(x,z)-h)>1.05)return 'Zu steil oder zu nah am Ufer'
    }
    if(tool==='mine'&&!ore)return 'Eine Erzader muss höchstens 7 m entfernt sein'
    if(land.roads.some(e=>!e.path&&segment(p,e.a,e.b)<r+.49))return 'Halte die Straße frei'
  }
  for(const t of a.state.towns) {
    for(const b of t.buildings)if(b&&dist(b.at,p)<r+radius(b.kind))return 'Zu nah an einem Gebäude'
    for(const w of t.walls)if(segment(p,w.a,w.b)<r+.2&&!lineTool(tool))return 'Hier steht schon eine Mauer'
  }
  if(a.from&&lineTool(tool)){
    const d=dist(p,a.from)
    if(d<(tool==='road'?1:1.4))return 'Abschnitt zu kurz'
    if(d>(tool==='gate'?4.5:tool==='road'?32:24))return 'Abschnitt zu lang'
  }
  return ''
}

function circle(ctx:CanvasRenderingContext2D,x:number,y:number,r:number,c:string) {
  ctx.fillStyle=c;ctx.beginPath();ctx.arc(x,y,r,0,tau);ctx.fill()
}
export class Minimap {
  private bg=document.createElement('canvas')
  private n=400
  private last=''
  constructor(readonly node:HTMLCanvasElement,private a:App) {
    this.bg.width=this.bg.height=node.width=node.height=this.n
    this.paintBase()
    let down=false
    const focus=(e:PointerEvent)=>{
      const r=node.getBoundingClientRect()
      const x=clamp((e.clientX-r.left)/r.width),y=clamp((e.clientY-r.top)/r.height)
      const p:Point=[16+(x-.5)*140,2.5+(y-.5)*124]
      a.world.lookAt(mirror(p,a.side))
    }
    node.onpointerdown=e=>{down=true;node.setPointerCapture(e.pointerId);focus(e)}
    node.onpointermove=e=>{if(down)focus(e)}
    node.onlostpointercapture=()=>{down=false}
    node.onpointerup=()=>{down=false}
  }
  private xy(p:Point):Point{
    const [x,z]=mirror(p,this.a.side)
    return [this.n*(.5+(x-16)/140),this.n*(.5+(z-2.5)/124)]
  }
  private paintBase(){
    const b=this.bg.getContext('2d')!,n=this.n
    const img=b.createImageData(n,n),pix=img.data,g=this.a.catalog.ground
    const land=this.a.world.landscape
    for(let y=0,i=0;y<n;y++)for(let x=0;x<n;x++,i+=4){
      const p=mirror([16+(x/n-.5)*140,2.5+(y/n-.5)*124],this.a.side)
      const z=land.zone(...p),l=land.y(...p)
      const height=(l-land.y(p[0]-1,p[1]-1))*36
      const palette=[[158,172,87],[67,114,58],[139,138,103],[185,117,63],[76,159,165],[206,178,77],[124,130,111],[171,147,101]]
      const c=palette[z]
      const tint=12*hash(x,y)+height+(z===1?hash(x>>2,y>>2)*23:1)
      for(let j=0;j<3;j++)pix[i+j]=onGrid(p,g)?c[j]+tint:124+12*hash(x,y)+j*-12
      pix[i+3]=255
    }
    b.putImageData(img,0,0)
    b.strokeStyle='#c2a764';b.lineCap='round';b.lineWidth=2.6
    for(const e of land.roads){
      b.beginPath();b.moveTo(...this.xy(e.a));b.lineTo(...this.xy(e.b));b.stroke()
    }
    for(let i=0;i<g.biome.length;i+=3)if(g.biome[i]===1){
      const [x,y]=this.xy([i%g.w+g.x0,Math.floor(i/g.w)+g.z0])
      b.fillStyle='#284d2c99'
      b.beginPath();b.moveTo(x,y-5);b.lineTo(x-3,y+1);b.lineTo(x+3,y+1);b.fill()
    }
  }
  draw(){
    const a=this.a,s=a.state,n=this.n,v=a.world.view
    const key=[s.tick>>1,v.x,v.z,v.yaw,v.tilt,v.distance].join('_')
    if(this.last===key)return
    this.last=key
    const b=this.node.getContext('2d')!
    b.drawImage(this.bg,0,0)
    const col=['#48bcff','#ff4b3b']
    s.towns.forEach((town,i)=>{
      for(const site of town.buildings) {
        if(!site)continue
        const [x,y]=this.xy(site.at)
        const r=site.kind==='castle'?11:4
        b.fillStyle='#162720';b.fillRect(x-r-1,y-r-1,r*2+2,r*2+2)
        b.fillStyle=col[i];b.fillRect(x-r,y-r,r*2,r*2)
        if(site.kind==='castle'){
          b.fillStyle='#fff0c8';b.fillRect(x-2,y-8,4,16);b.fillRect(x-8,y-2,16,4)
        }
      }
      b.strokeStyle=col[i];b.lineWidth=3
      for(const w of town.walls){b.beginPath();b.moveTo(...this.xy(w.a));b.lineTo(...this.xy(w.b));b.stroke()}
    })
    for(const u of s.squads)if(u.hp){
      const [x,y]=this.xy(u.at);circle(b,x,y,6,'#3b241b');circle(b,x,y,4.2,col[u.side])
    }
    const w=innerWidth,h=innerHeight
    const corners=[[0,0],[w,0],[w,h],[0,h]]
    b.beginPath()
    for(const [x,y] of corners){
      const p=a.world.groundAt(x,y)
      if(p)b.lineTo(...this.xy(p))
    }
    b.closePath()
    b.fillStyle='rgba(255,244,198,.095)';b.fill();b.lineWidth=3;b.strokeStyle='#fff8ce';b.stroke()
    const shade=b.createRadialGradient(n/2,n/2,n*.35,n/2,n/2,n*.5)
    shade.addColorStop(0,'#00000000');shade.addColorStop(1,'#0e201069')
    b.fillStyle=shade;b.fillRect(0,0,n,n)
  }
}

const zoneNames=['Wiese','Wald','Steinvorkommen','Erzader','Wasser','Ackerboden','Fels','Brücke']
export function labelAt(a:App,at:Point){
  return zoneNames[a.world.landscape.zone(...at)]
}

export class Overlay {
  private ctx:CanvasRenderingContext2D
  private scale=1
  constructor(private canvas:HTMLCanvasElement,private a:App){
    this.ctx=canvas.getContext('2d')!
  }
  private line(path:Point[],color:string,width=2,dashes:number[]=[]){
    const c=this.ctx
    c.strokeStyle=color;c.lineWidth=width;c.setLineDash(dashes)
    c.beginPath()
    for(const p of path)c.lineTo(...this.a.world.screen(p,.08))
    c.stroke();c.setLineDash([])
  }
  private ring(at:Point,r:number,color:string,fill:string,stroke=2){
    const c=this.ctx
    c.beginPath()
    for(let i=0;i<=40;i++) {
      const t=i*tau/40
      c.lineTo(...this.a.world.screen([at[0]+Math.cos(t)*r,at[1]+Math.sin(t)*r],.068))
    }
    c.closePath()
    c.strokeStyle=color;c.fillStyle=fill;c.lineWidth=stroke;c.fill();c.stroke()
  }
  private label(p:Point,text:string,color:string,dy=0){
    const c=this.ctx
    const [x,y]=this.a.world.screen(p,dy)
    const w=c.measureText(text).width+18
    c.beginPath();c.roundRect(x-w/2,y-11,w,22,4)
    c.fillStyle='#121e23f5';c.fill()
    c.strokeStyle=color;c.lineWidth=1;c.stroke()
    c.fillStyle='#fff1d0';c.fillText(text,x,y+.5)
  }
  draw(){
    const c=this.ctx,a=this.a,s=a.state,w=innerWidth,h=innerHeight
    const scale=Math.min(2,devicePixelRatio)
    if(this.canvas.width!==w*scale||this.canvas.height!==h*scale||this.scale!==scale){
      this.scale=scale;this.canvas.width=w*scale;this.canvas.height=h*scale
      c.setTransform(scale,0,0,scale,0,0)
    }
    c.clearRect(0,0,w,h)
    c.font='600 13px "Source Sans 3", sans-serif';c.textAlign='center';c.textBaseline='middle'
    c.lineJoin=c.lineCap='round'
    if(a.tool||a.panel==='build'){
      const border:Point[]=[]
      for(let z=-38;z<=43;z++)border.push([16,z])
      this.line(border,'#f5d477bc',1.8,[7,6])
    }
    if(a.tool&&['mine','quarry','woodcutter','farm'].includes(a.tool)){
      const zone=({mine:3,quarry:2,woodcutter:1,farm:5} as Record<string,number>)[a.tool]
      const n=a.catalog.ground
      const placed:Point[]=[]
      for(let i=0;i<n.biome.length;i++) if(n.biome[i]===zone){
        const p:Point=[i%n.w+n.x0,Math.floor(i/n.w)+n.z0]
        if(mirror(p,a.side)[0]>16||placed.some(q=>dist(p,q)<(zone===1?11:7)))continue
        placed.push(p)
        this.ring(p,zone===3||zone===2?7:zone===1?5:4,'#ffe07ba9','#e8c9521f',1.3)
        this.label(p,zoneNames[zone],'#d6b45e',.7)
      }
    }
    if(a.panel==='paths'||a.tool==='road'){
      for(const b of a.town.buildings)if(b?.travel&&b.path.length>1)this.line(b.path,'#f7d070bd',2,[5,6])
      for(const path of a.town.paving)this.line(path,'#cdffbcdb',3.3)
    }
    if(a.selected?.type==='building'){
      const b=s.towns[a.selected.side].buildings[a.selected.index]
      if(b) {
        this.ring(b.at,radius(b.kind)+.24,'#fee09a','#ffe97c16')
        if(b.kind==='tower')this.ring(b.at,9.5,'#ffc460cc','#ffc0560a',1)
        if(b.kind==='castle')this.ring(b.at,s.towns[a.selected.side].keep?14:10,'#edc85c8c','#ffc05607',1)
        if(b.path.length>1)this.line(b.path,b.travel?'#ffe5a0de':'#f67750',2,[6,5])
      }
    }else if(a.selected?.type==='wall'){
      const id=a.selected.id
      const wall=s.towns[a.selected.side].walls.find(t=>t.id===id)
      if(wall)this.line([wall.a,wall.b],'#ffe19acc',6)
    }
    for(const b of a.town.buildings)if(b){
      if(!built(b)){
        const seconds=time(b.left+(b.phase==='arriving'?(a.catalog.plans.find(p=>p.kind===b.kind)?.build||0):0))
        this.label(b.at,seconds,'#ebc668',2.4)
      } else if(!b.travel)this.label(b.at,'Kein Weg','#ed8c69',3)
    }
    const ids=a.ids
    const showArmy=a.panel==='army'||a.panel==='squads'||s.raid||s.mode==='duel'
    for(const u of s.squads)if(u.hp){
      const selected=ids.includes(u.id)
      const col=u.side===a.side?'#9bddff':'#ff875a'
      if(selected){
        this.ring(u.at,1.1,'#ffe076','#f8df7357')
        if(u.path.length)this.line([u.at,...u.path],'#ffe076',2,[6,6])
        if(u.kind==='bow')this.ring(u.at,8,'#fce5a499','#ffdc7f10',1.2)
      }
      if(showArmy||selected||u.side!==a.side){
        const [x,y]=a.world.screen(u.at,1.54)
        c.fillStyle='#11212c';c.fillRect(x-17,y-5,34,6)
        c.fillStyle=selected?'#ffe38b':col;c.fillRect(x-16,y-4,32*u.hp/(u.kind==='ram'?150:120),3.7)
        if(u.side!==a.side) {
          c.beginPath();c.moveTo(x-4,y-13);c.lineTo(x,y-7);c.lineTo(x+4,y-13);c.fill()
        }
      }
    }
    if(a.tool&&a.pointer) {
      const p=snap(a.pointer),reason=placement(a,p,a.tool)
      const color=reason?'#ff8b67':'#edffad'
      if(!lineTool(a.tool)){
        this.ring(p,radius(a.tool as Kind),color,reason?'#ff3e1a47':'#79e0684f')
      } else {
        this.ring(p,.36,color,color)
        if(a.from){
          this.line([a.from,p],reason?'#ff76569e':'#f5c66da8',9)
          this.line([a.from,p],color,2,[4,5])
        }
      }
      this.label(p,reason||a.toolText(p),color,lineTool(a.tool)?1.21:3.34)
    }
    if(a.box){
      const {x,y,u,v}=a.box
      c.fillStyle='#ffde981f';c.strokeStyle='#ffeaad';c.lineWidth=1.5;c.fillRect(x,y,u-x,v-y);c.strokeRect(x,y,u-x,v-y)
    }
    if(a.ping){
      const d=(performance.now()-a.ping.ts)/691
      if(d>=1)a.ping=null
      else {c.globalAlpha=1-d;this.ring(a.ping.at,.54+d*.9,'#ffec92','#ffe35d49',3);c.globalAlpha=1}
    }
    if(a.from&&a.tool&&a.pointer&&lineTool(a.tool))this.ring(between(a.from,snap(a.pointer),.5),.09,'#f5d78e','#ffdfa0')
  }
}
