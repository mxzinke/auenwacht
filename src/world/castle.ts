import {Kit,type Vec} from './kit'
import {HouseKit,arch,barrel,crate,lantern,door,windowBox} from './details'
import {Wood,Dark,Oak,Stone,Cream,Gold,Metal,Shale,Ink,tint,banner} from './palette'
import {Skin} from './materials'
import {Random,tau} from './random'
import {roof} from './houses'
import {dist, type Wall} from '../state'

const pale=0xd2c7af,trim=0xe5d6b7,base=0x9f9787
const slate=(side:number)=>side?0x934135:0x425e7b
function standard(m:Kit,x:number,y:number,z:number,w:number,h:number,side:number){
  m.at(x,y,z,0,()=>{
    const c=banner(side)
    m.box(0,0,0,w*1.38,.037,.039,Gold)
    m.quad([-w/2,-h,0],[w/2,-h,0],[w/2,0,0],[-w/2,0,0],c,Skin.Fabric)
    m.tri([-w/2,-h,0],[0,-h-w*.4,0],[w/2,-h,0],c)
    for(const s of [-1,1]) {
      m.box((w*.5-.045)*s,-h*.5,.014,.026,h,.018,Gold)
      m.beam([0,-h*.52,.028],[s*w*.235,-h*.3,.028],.049,Gold)
      m.beam([0,-h*.52,.028],[s*w*.235,-h*.47,.028],.044,Gold)
    }
    m.tri([0,-h*.76,.03],[w*.105,-h*.45,.03],[-w*.105,-h*.45,.03],Cream)
  })
}
function crenels(m:Kit,w:number,y:number,n:number){
  m.box(0,y-.015,0,w,.17,.58,trim,Skin.Stone)
  const pitch=w/n
  for(let i=0;i<n;i++){
    const x=-w*.5+(i+.5)*pitch
    m.box(x,y+.22,0,pitch*.57,.39,.48,pale,Skin.Stone,.74)
    m.box(x,y+.425,0,pitch*.67,.073,.53,trim)
    m.box(x,y-.22,.211,pitch*.28,.36,.176,tint(Stone,1.08))
  }
}

function turret(m:HouseKit,x:number,z:number,r:number,h:number,cap:number,side:number,flag=false){
  m.at(x,0,z,0,()=>{
    const n=r>.8?16:12
    m.cylinder(0,-1.62,0,r*1.245,r*1.07,2.4,base,n,Skin.Stone,.48,false)
    m.cylinder(0,.61,0,r*1.095,r*1.073,.18,trim,n,Skin.Stone,.85,false)
    m.cylinder(0,.75,0,r,r*.973,h-.75,pale,n,Skin.Stone,.77)
    m.cylinder(0,h-1.42,0,r*1.035,r*1.02,.107,trim,n,Skin.Plaster,.7,false)
    m.cylinder(0,h-.51,0,r*.98,r*1.149,.38,Stone,n,Skin.Stone,.67,false)
    m.cylinder(0,h-.155,0,r*1.16,r*1.16,.19,trim,n,Skin.Plaster,.79)
    for(let i=0;i<8;i++){
      m.at(0,0,0,i*tau/8,()=>{
        if(i%2===0 && r>.78)windowBox(m,0,h-.93,r*.961,.197,.395,0,true)
        else m.box(0,h-.975,.97*r,.087,.398,.041,Ink)
        if(h>3.7&&i%2===0)m.box(0,1.87,r*.998,.085,.524,.043,Ink)
        m.box(0,h-.34,r*1.04,.141,.32,.172,pale)
        if(!cap) {
          m.box(0,h+.192,r*.958,r*.45,.496,.289,pale,Skin.Stone,.82)
          m.box(0,h+.437,r*.958,r*.49,.067,.312,trim)
        }
      })
    }
    if(cap>0){
      const c=slate(side)
      m.cylinder(0,h+.036,0,r*1.31,r*.91,cap*.186,c,n,Skin.Slate,.79,false)
      m.cylinder(0,h+.032,0,r*1.33,r*1.321,.096,Dark,n,Skin.Wood,.63,false)
      m.cylinder(0,h+cap*.184,0,r*.92,r*.115,cap*.769,tint(c,1.15),n,Skin.Slate,.88,false)
      m.cylinder(0,h+cap*.843,0,r*.233,.02,cap*.231,Gold,n,Skin.Plain,.85)
      m.blob(0,h+cap*1.045,0,.088,.126,.088,Gold)
    }
    if(flag)m.flag(0,h+cap,0,r>.8?.93:.72,side)
  })
}

/** Put a genuine through-passage under the gatehouse. */
function gatehouse(m:HouseKit,w:number,h:number,side:number,raised=false,port=false){
  const r=Math.min(w*.293,.94), lintel=h*.445,post=w/2-r
  for(const s of [-1,1]){
    m.box((r+post*.5)*s,(h-1.3)*.5,0,post,h+1.3,1.21,pale,Skin.Stone,.62)
    for(let k=0;k<4;k++)m.box((r+.096)*s,(k+.5)*lintel*.25,.609,.195,lintel*.237,.144,trim,Skin.Plaster)
  }
  const upper=h-lintel-r
  m.box(0,h-upper*.5,0,r*2,upper,1.19,pale,Skin.Stone,.86)
  arch(m,0,lintel,0,r,.212,1.363,13,trim)
  for(const s of [-1,1]){
    const cap=(u:number,y:number):Vec=>[s*u,y,.592]
    for(let j=0;j<7;j++){
      const a=j*r/7,b=(j+1)*r/7
      m.quad(cap(a,lintel+Math.sqrt(Math.max(0,r*r-a*a))),cap(b,lintel+Math.sqrt(Math.max(0,r*r-b*b))),cap(b,lintel+r),cap(a,lintel+r),pale,Skin.Stone)
    }
  }
  if(!raised) {
    for(let i=0;i<12;i++){
      const x=r*((i+.5)/6-1),y=lintel+Math.sqrt(r*r-x*x)
      m.box(x,y/2-.078,.264,r/6-.015,y+.18,.135,tint(Oak,1+(i%3)*.043),Skin.Wood,.53)
    }
    for(const s of [-1,1]){
      for(const h2 of [.29,.86,1.34])m.box(.55*r*s,h2,.348,.86*r,.071,.047,Metal)
      m.blob(s*.147,.693,.405,.064,.068,.025,Gold)
    }
  }
  for(const s of [-1,1])lantern(m,s*(r+.27),lintel+.086,.746)
  if(port){
    m.box(0,-.043,.834,r*2.39,.118,1.21,Wood,Skin.Board,.79)
    for(const s of [-1,1])m.beam([s*(r+.073),lintel+.48,.695],[s*r,.023,1.34],.043,Metal)
  }
  if(h>2.91){
    for(const i of [-1,1])m.box(i*.513,h-.425,.618,.134,.359,.05,Ink)
    standard(m,0,h+.094,.771,.486,.615,side)
  }
}

export function castle(side:number,keep:boolean,infirmary:boolean){
  const m=new HouseKit()
  // Low retaining ring, curtain wall and narrow timber fighting platform.
  m.cylinder(0,-1.87,0,5.55,4.78,1.9,0x958a77,24,Skin.Stone,.58)
  m.cylinder(0,-.04,0,4.73,4.69,.122,0xbca888,24,Skin.Stone)
  const towers=[[-1.81,3.83],[-3.92,1.85],[-4.08,-1.85],[-1.84,-3.78],[2.07,-3.66],[4.06,-1.71],[3.92,1.85],[1.81,3.83]]
  for(let i=0;i<towers.length-1;i++){
    const [x,z]=towers[i],[u,v]=towers[i+1],w=Math.hypot(u-x,v-z)
    m.at((x+u)/2,0,(z+v)/2,Math.atan2(z-v,u-x),()=>{
      const h=keep?3.09:2.48
      m.box(0,h/2-.52,0,w,h+1.04,.51,pale,Skin.Stone,.6)
      m.box(0,.156,0,w,.58,.68,base,Skin.Stone,.6)
      m.box(0,h-.65,-.383,w,.17,.61,Oak,Skin.Board)
      crenels(m,w,h,Math.round(w/.68))
      for(let j=0;j<3;j++)m.box((j-1)*.612,h-.86,.26,.071,.51,.024,0x443d32)
      if(i===1||i===5)standard(m,0,h-.11,.382,.612,1.352,side)
    })
  }
  m.at(0,0,3.82,0,()=>{
    gatehouse(m,3.51,3.06,side,false,true)
    crenels(m,3.61,3.105,5)
  })
  for(let i=0;i<towers.length;i++){
    const [x,z]=towers[i]
    const pair=i===0||i===7, rear=i===2||i===5
    if(i===3||i===4)continue
    turret(m,x,z,pair?.944:1.027,(pair?3.86:rear?4.75:3.26)+(keep?.54:0),pair?2.16:rear?2.48:0,side,rear||i===7)
    if(pair)standard(m,x,2.99+(keep?.54:0),z+1.03,.674,1.337,side)
  }
  // Palas on a square stone plinth with steep slate roof.
  m.at(-.34,.04,-1.16,-.058,()=>{
    m.box(0,2.68,0,3.78,5.36,3.12,0xded0b5,Skin.Stone,.63)
    for(const h of [.72,3.32,5.27])m.box(0,h,0,3.93,.185,3.29,trim,Skin.Plaster)
    for(let i=0;i<4;i++){
      m.at(0,0,0,i*tau/4,()=>{
        const z=i%2?1.91:1.58
        for(const x of [-.86,0,.86])windowBox(m,x,4.26,z,.345,.739,0,true)
        for(const x of [-.8,.8])windowBox(m,x,2.53,z,.37,.693)
        if(i===0)door(m,0,0,z,.87,1.51)
      })
    }
    roof(m,0,5.41,0,4.06,3.48,2.12,tint(slate(side),1.16),Skin.Slate,pale)
    for(let i=-1;i<=1;i++)m.at(i*1.053,6.12,1.21,Math.PI*.5,()=>{
      m.box(0,0,0,.83,.814,.649,pale,Skin.Stone)
      roof(m,0,.34,0,.831,.638,.53,Shale,Skin.Slate,pale)
      m.box(-.425,.051,0,.034,.428,.25,Ink)
    })
    for(const s of [-1,1])turret(m,s*1.781,1.47,.49,5.96,1.99,side)
    standard(m,0,3.16,1.735,.716,1.36,side)
  })
  // Bergfried visible over the gables.
  m.at(-1.37,0,-2.36,0,()=>turret(m,0,0,1.244,7.66+(keep?.71:0),3.29,side,true))
  turret(m,1.94,-2.609,.828,6.85,2.68,side)
  if(infirmary){
    m.at(2.33,.16,.51,Math.PI*.5,()=>{
      m.box(0,1.29,0,2.91,2.56,1.46,Cream,Skin.Plaster)
      roof(m,0,2.61,0,2.98,1.61,1.12,0xab4430)
      for(const s of [-1,1])windowBox(m,.63*s,1.87,.76,.32,.56)
    })
  }
  if(keep){
    m.at(0,3.12,3.85,0,()=>{
      for(const i of [-1,1])m.box(i, .53,0,.129,1.1,.129,Wood)
      roof(m,0,1.02,0,2.9,1.18,.88,slate(side),Skin.Slate)
    })
  }
  barrel(m,-1,.094,2.37,1.29);crate(m,1.308,.094,2.63,1.22)
  return m
}

export function watchtower(side:number,manned=false){
  const m=new HouseKit()
  turret(m,0,0,1.027,3.72,manned?0:2.33,side,!manned)
  if(manned)m.flag(-.46,3.85,-.713,.916,side)
  standard(m,0,2.43,1.07,.59,1.14,side)
  door(m,0,.046,1.066,.52,.946)
  return m
}
export function fort(w:Wall,side:number){
  const m=new HouseKit(), d=dist(w.a,w.b)
  if(w.kind==='gate'){
    gatehouse(m,d,2.42,side,w.open)
    if(w.iron){
      const r=Math.min(d*.293,.94),y=w.open?1.42:0
      for(const face of [-1,1]){
        for(let i=-3;i<=3;i++){
          const x=r*i/3.5
          const length=Math.max(.24,1.08+Math.sqrt(r*r-x*x)-y)
          m.box(x,y+length/2,.447*face,.073,length,.082,Metal)
          m.cylinder(x,y-.11,.447*face,.004,.065,.185,Metal,5)
        }
        for(const h of [.31,.84])m.box(0,Math.min(1.62,y+h),.48*face,r*2,.087,.088,Dark)
        for(const dx of [-1,1])m.box(dx*(r+.062),1.142,.738*face,.109,2.32,.104,Metal)
      }
    }
    roof(m,0,2.43,0,d+.1,1.28,.825,slate(side),Skin.Slate,pale)
    m.flag(0,3.11,0,.712,side)
  }else if(w.kind==='stone'){
    m.box(0,.712,0,d+.05,2.8,.538,Stone,Skin.Stone,.55)
    m.box(0,.181,0,d+.03,.786,.699,base,Skin.Stone,.68)
    crenels(m,d,2.12,Math.ceil(d/.77))
    m.box(0,1.175,.28,.085,.42,.04,Ink)
  }else{
    const rng=new Random(w.id),n=Math.ceil(d/.194)
    for(let i=0;i<n;i++){
      const x=(i+.5)*d/n-d/2,y=rng.n(1.34,1.64),c=tint(Oak,rng.n(.7,1.05))
      m.cylinder(x,-.51,0,.116,.107,y+.512,c,6,Skin.Wood,.44,false)
      m.cylinder(x,y,0,.109,.006,.243,0xd2a165,6)
    }
    for(const y of [.42,1.16])m.box(0,y,0,d+.06,.106,.277,Wood,Skin.Wood)
  }
  return m
}

export const bridgeY=(x:number)=>1.11+.53*Math.cos((x-16)*Math.PI/10)
export function bridge(){
  const m=new HouseKit()
  for(let j=0;j<3;j++) {
    const x=(j-1)*3.29
    arch(m,x,-.195,0,1.418,.251,2.27,13,0xd4c4a4,1.054)
    for(const s of [-1,1]){
      for(let i=0;i<7;i++){
        const a=i/7*1.456,b=(i+1)/7*1.456
        const base=(u:number)=>Math.sqrt(Math.max(0,1-(u/1.524)**2))*1.205-.215
        const q=(u:number,dy:number):Vec=>[x+s*u,dy,1.08]
        for(const side of [-1,1])m.at(0,0,0,side>0?0:Math.PI,()=>{
          m.quad(q(a,base(a)),q(b,base(b)),q(b,bridgeY(x+s*b+16)),q(a,bridgeY(x+s*a+16)),Stone,Skin.Stone)
        })
      }
    }
  }
  for(let i=0;i<4;i++){
    const x=(i-1.5)*3.29
    m.box(x,.103,0,.535,2.165,2.31,Stone,Skin.Stone,.63)
    for(const s of [-1,1]){
      m.cylinder(x,-1.29,1.02*s,.42,.26,bridgeY(x+16)+1.62,base,8,Skin.Stone,.42)
      m.box(x,bridgeY(x+16)+.376,1.02*s,.52,.155,.48,trim,Skin.Stone)
      if(i===0||i===3) {
        m.box(x,bridgeY(x+16)+.248,1.02*s,.571,1.065,.599,pale,Skin.Stone)
        m.box(x,bridgeY(x+16)+.783,1.02*s,.65,.155,.68,trim)
        m.flag(x,bridgeY(x+16)+.82,1.02*s,.879,i===3?1:0)
      }
    }
  }
  for(let i=0;i<20;i++){
    const x=i*.5-5,h=bridgeY(x+16),u=bridgeY(x+16.5)
    m.quad([x,h,1.134],[x+.5,u,1.134],[x+.5,u,-1.134],[x,h,-1.134],0xc7b394,Skin.Plaster)
    for(const s of [-1,1]){
      m.beam([x,h+.051,s*1.051],[x+.513,u+.051,s*1.051],.512,Stone,.253,Skin.Stone)
      m.beam([x,h+.338,s*1.051],[x+.51,u+.338,s*1.051],.134,trim,.305,Skin.Plaster)
    }
  }
  return m
}

/** One free-standing standard on each neutral crossing. */
export function boundary(index:number, bridge:boolean) {
  const m=new HouseKit()
  const plinth=bridge?.32:.53
  m.cylinder(0,-.31,0,plinth,plinth*.91,.72,Stone,8,Skin.Stone,.51)
  m.cylinder(0,.41,0,plinth,plinth*.95,.106,pale,8)
  m.cylinder(0,.51,0,.172,.12,1,Oak,8,Skin.Wood)
  for(const y of [.65,1.3,1.44])m.cylinder(0,y,0,.173,.173,.045,Gold,8)
  m.flag(0,1.46,0,1.8,index+2)
  lantern(m,-.18,1.16,.19)
  return m
}
