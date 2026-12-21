import {Kit,type Vec} from './kit'
import {Stone,Wood,Oak,Metal,Dark,Ink,Gold,Cream,Leaf,tint,Straw,Clay} from './palette'
import {Skin} from './materials'
import {Random,tau} from './random'

export interface Marker {p:Vec, size:number,side:number,yaw:number}
export class HouseKit extends Kit {
  flags:Marker[]=[]
  smoke:Vec[]=[]
  lights:Vec[]=[]
  sails?:Vec
  wheel?:Vec
  flag(x:number,y:number,z:number,size:number,side:number,yaw=0) {
    this.cylinder(x,y,z,.041*size,.029*size,1.66*size,Dark,7)
    this.blob(x,y+size*1.67,z,.072*size,.111*size,.072*size,Gold)
    this.flags.push({p:this.world([x,y+size*1.58,z]),size,side,yaw})
  }
  lamp(x:number,y:number,z:number) {this.lights.push(this.world([x,y,z]))}
}

/** Vertical arch in local XY, facing +Z. Leaves the middle genuinely open.
 * Segmented stone blocks are cut radially at the springing line. */
export function arch(m:Kit,x:number,y:number,z:number,r:number,thick:number,depth:number,n=11,color=Stone,rise=r) {
  const block=(t:number,s:number,d:number):Vec=>[x+Math.cos(t)*(r+s),y+Math.sin(t)*(rise+s),z+d]
  for(let i=0;i<n;i++){
    const a=i*Math.PI/n+.003,b=(i+1)*Math.PI/n-.003,k=i===(n-1)/2
    const h=thick*(k?1.26:1),d=depth*.5+(k?.035:0)
    const col=tint(color,.93+.08*Math.sin(i*76))
    const v=[block(a,0,d),block(a,h,d),block(b,h,d),block(b,0,d)]
    const u=v.map(([px,py]):Vec=>[px,py,z-d])
    m.face(v,col,Skin.Plaster)
    m.face([...u].reverse(),col,Skin.Plaster)
    for(const j of [1,3]){
      const next=(j+1)%4
      m.quad(v[j],u[j],u[next],v[next],j===3?tint(col,.72):col)
    }
  }
}

export function windowBox(m:HouseKit,x:number,y:number,z:number,w=.42,h=.55,shutters=0,arched=false){
  const half=w*.5,bot=y-h/2,top=y+h/2
  m.box(x,y,z,w+.095,h+.09,.07,Dark)
  m.box(x,y,z+.04,w,h,.03,0x30414d,Skin.Glass)
  if(arched){
    for(let i=0;i<8;i++){
      const arcs=(n:number):Vec=>[x+Math.cos(n*Math.PI/8)*half,top+Math.sin(n*Math.PI/8)*half,z+.056]
      m.tri([x,top,z+.056],arcs(i),arcs(i+1),0x293d44,Skin.Glass)
    }
    arch(m,x,top,z+.025,half,.058,.092,7,0xe2d1af)
  }
  m.box(x,bot-.045,z+.055,w+.19,.08,.19,0xcfbfa1)
  m.box(x,y,z+.065,.04,h,.038,0xbf9662)
  m.box(x,y+.07,z+.066,w,.04,.039,0xb38a5d)
  if(shutters) for(const sign of [-1,1]){
    m.box(x+(half+w*.24+.05)*sign,y,z+.023,w*.45,h+.035,.075,shutters,Skin.Board,.7)
    for(const a of [-1,1])m.box(x+(half+w*.24+.05)*sign,y+h*.32*a,z+.065,w*.45,.036,.027,Metal)
  }
  m.lamp(x,y,z+.124)
}

export function door(m:HouseKit,x:number,y:number,z:number,w=.65,h=1.02,color=Oak) {
  m.box(x,y+h/2,z,w+.18,h+.08,.094,Dark)
  for(let i=0;i<6;i++)m.box(x-w*.5+w*(i+.5)/6,y+h/2,z+.055,w/6-.009,h,.045,tint(color,1+Math.sin(i*7)*.09),Skin.Wood,.55)
  for(const a of [.2,.82])m.box(x,y+a*h,z+.085,w*.9,.05,.028,0x393336)
  m.blob(x+w*.29,y+.48*h,z+.109,.047,.05,.058,Gold)
  m.box(x,y+.018,z+.17,w+.33,.09,.43,Stone,Skin.Stone)
}

export function barrel(m:Kit,x:number,y:number,z:number,s=1){
  m.cylinder(x,y,z,.164*s,.195*s,.234*s,Oak,9,Skin.Wood,.72,false)
  m.cylinder(x,y+.23*s,z,.195*s,.16*s,.228*s,Oak,9,Skin.Wood,.92)
  for(const h of [.075,.375])m.cylinder(x,y+h*s,z,.187*s,.185*s,.026*s,Metal,9,Skin.Plain,1,false)
}
export function crate(m:Kit,x:number,y:number,z:number,s=1){
  m.box(x,y+s*.183,z,.47*s,.365*s,.42*s,Oak,Skin.Board,.7)
  for(const i of [-1,1])m.box(x+.19*i*s,y+.18*s,z,.038*s,.388*s,.447*s,Wood)
}
export function flowers(m:Kit,x:number,y:number,z:number,n:number,seed=5){
  const rng=new Random(seed)
  for(let i=0;i<n;i++){
    const a=x+rng.n(-.3,.3),b=y+rng.n(.04,.12),c=z+rng.n(-.055,.055)
    m.blob(a,b,c,.089,.092,.084,tint(Leaf,rng.n(.83,1.34)),.45)
    if(i%2===0)m.blob(a,b+.067,c+.028,.056,.055,.06,rng.pick([0xde4929,0xf5c445,0xfcf1c1,0xc1343f]))
  }
}
export function planter(m:Kit,x:number,y:number,z:number){
  m.box(x,y,z,.74,.15,.22,0x9b4424,Skin.Board,.65)
  flowers(m,x,y+.08,z,10)
}
export function chimney(m:HouseKit,x:number,y:number,z:number,h:number,smoke=true){
  m.box(x,y+h*.5,z,.38,h,.39,0xc29d79,Skin.Stone,.74)
  m.box(x,y+h-.07,z,.47,.14,.48,0xb66940,Skin.Stone)
  m.box(x,y+h+.008,z,.26,.025,.27,Ink)
  if(smoke)m.smoke.push(m.world([x,y+h,z]))
}
export function fence(m:Kit,a:Vec,b:Vec,h=.58){
  const n=Math.max(1,Math.round(Math.hypot(a[0]-b[0],a[2]-b[2])/1.18))
  const p=(t:number,dh:number):Vec=>[a[0]+(b[0]-a[0])*t,a[1]+(b[1]-a[1])*t+dh,a[2]+(b[2]-a[2])*t]
  for(let i=0;i<=n;i++)m.beam(p(i/n,-.09),p(i/n,h*(1+Math.sin(22*i)*.085)),.084,Wood)
  for(const v of [.37,.83])m.beam(p(0,h*v),p(1,h*v),.065,Oak,.074)
}
export function wheel(m:Kit,x:number,y:number,z:number,r:number){
  for(let i=0;i<10;i++){
    const pt=(t:number):Vec=>[x+r*Math.cos(t),y+r*Math.sin(t),z]
    m.beam(pt(i*tau/10),pt((i+1)*tau/10),.047,Dark,.054)
    if(i%2===0)m.beam([x,y,z],pt(i*tau/10),.035,Oak)
  }
  m.blob(x,y,z,.081,.081,.079,Metal)
}
export function cart(m:Kit,x:number,y:number,z:number,a:number,load=true){
  m.at(x,y,z,a,()=>{
    m.box(0,.35,0,1.2,.1,.76,Wood,Skin.Board)
    for(const s of [-1,1]){
      m.box(0,.53,.36*s,1.2,.32,.06,Oak,Skin.Board)
      m.box(.95,.33,.23*s,1.15,.075,.075,Wood)
      wheel(m,-.1,.287,s*.46,.27)
    }
    m.box(-.57,.5,0,.06,.37,.73,Oak,Skin.Board)
    if(load)for(const i of [-.25,.25])m.blob(i,.61,.03,.35,.29,.327,Cream,.6)
  })
}

export function timber(m:Kit,x:number,y:number,z:number,num=3){
  for(let j=0;j<num;j++)for(let i=0;i<num-j;i++){
    const h=y+.117+j*.19,px=x+i*.231+j*.116
    m.beam([px,h,z-.67],[px,h,z+.67],.218,Wood)
    m.blob(px,h,z+.67,.103,.108,.019,Straw)
  }
}
export function lantern(m:HouseKit,x:number,y:number,z:number){
  m.box(x,y,z,.125,.203,.125,0xffc15a,Skin.Glass)
  m.cylinder(x,y+.092,z,.136,.03,.09,Dark,4)
  m.cylinder(x,y-.15,z,.052,.11,.07,Metal,4)
  m.lamp(x,y,z)
}
export function well(m:Kit){
  m.cylinder(0,-.05,0,.66,.6,.46,Stone,12,Skin.Stone)
  m.cylinder(0,.41,0,.48,.48,.015,0x223033,12)
  for(const i of [-1,1]){
    m.box(i*.52,.8,0,.107,1.45,.104,Wood)
    m.quad([-.84,1.27,.64*i],[.84,1.27,.64*i],[.84,1.66,0],[-.84,1.66,0],Clay,Skin.Tile)
  }
  m.box(0,1.04,0,1.28,.083,.086,Oak)
  m.box(.09,.82,0,.022,.49,.022,Wood)
  barrel(m,.08,.43,0,.54)
}
