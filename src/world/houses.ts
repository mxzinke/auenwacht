import {Kit,type Vec} from './kit'
import {HouseKit,barrel,crate,planter,chimney,cart,windowBox,door,timber,well,lantern,wheel} from './details'
import {Wood,Dark,Oak,Stone,Cream,Gold,Metal,Plaster,Ink,tint,banner} from './palette'
import {Skin} from './materials'
import {Random,tau} from './random'
import type {Kind} from '../state'

/** Pitched roof with kicked eaves. Separate verge, ridge tiles, plaster end
 * gables and timbers give each silhouette detail at every camera angle. */
export function roof(m:Kit,x:number,y:number,z:number,w:number,d:number,h:number,color:number,style=Skin.Tile,walls=Plaster) {
  m.at(x,y,z,0,()=>{
    const r=w*.5,t=d*.5
    for(const s of [-1,1]) {
      const v=1.09
      const a:Vec=[-r*v,-.095,s*(t+.2)],b:Vec=[r*v,-.095,s*(t+.2)]
      const c:Vec=[r*v*.97,h,0],u:Vec=[-r*v*.97,h,0]
      m.quad(a,b,c,u,color,style,[.77,.85,1.1,1.04])
      m.beam(a,b,.12,Dark,.176)
      m.beam(a,u,.114,Wood,.14)
      m.beam(b,c,.114,Wood,.14)
      m.tri([s*r,0,t],[s*r,0,-t],[s*r,h,0],walls,Skin.Plaster,[.98,.93,.6])
      m.box(s*r,h*.49,0,.105,h,.089,Wood)
      m.box(s*r,h*.37,0,.107,.081,d*.62,Wood)
      for(const q of [-1,1])m.beam([s*r,.035,t*.82*q],[s*r,h*.45,0],.075,Wood)
    }
    m.box(0,h+.025,0,w*1.103,.115,.15,tint(color,.98),style)
  })
}
function cottage(m:HouseKit,k:Kind,id:number,side:number) {
  const rng=new Random(67*id+121)
  const farm=k==='farm', smith=k==='smithy', baker=k==='bakery',house=k==='house', wood=k==='woodcutter'
  const high=house&&id%2===1, w=farm?3.15:smith?3.03:2.66,d=farm?2.45:2.13,h=high?2.22:farm?1.87:1.55
  const shade=wood?0x84522f:smith?0xaba69b:baker?0xffdfad:rng.pick([0xf5e2c4,0xeecf94,0xf2dab0,0xf8e2c5])
  const color=smith?0x555966:farm?0xdfa33c:wood?0x8b542c:baker?0xdb642e:id%4===0?0xb24221:0xca5a2c
  const shutter=rng.pick([0x456655,0x48677a,0x874737,0x6a7951])
  m.box(0,.04,0,w+.14,.71,d+.13,0x92867a,Skin.Stone,.52)
  m.box(0,(h+.32)*.5,0,w,h-.31,d,shade,wood?Skin.Board:Skin.Plaster,.78)
  if(high){
    m.box(0,1.73,0,w+.2,1.04,d+.16,shade,Skin.Plaster,.82)
    m.box(0,1.25,0,w+.26,.12,d+.19,Dark,Skin.Wood)
  }
  const ridge=farm?1.62:high?1.39:1.26
  roof(m,0,h,0,w+(high?.25:.12),d+(high?.18:.09),ridge,color,farm?Skin.Straw:smith?Skin.Slate:Skin.Tile,shade)
  for(let j=0;j<4;j++){
    const width=j%2===0?w:d
    const front=(j%2===0?d:w)*.5
    m.at(0,0,0,j*Math.PI/2,()=>{
      m.box(0,h-.065,front+.04,width+.11,.124,.133,Dark,Skin.Wood)
      m.box(0,.424,front+.035,width,.093,.092,Wood,Skin.Wood)
      for(const s of [-1,1]) {
        m.box(s*(width*.5-.025),h*.53,front+.013,.129,h*.96,.117,Wood,Skin.Wood)
        if(high) {
          m.box(s*(width*.5+.036),1.75,front+.092,.114,.99,.114,Wood,Skin.Wood)
          m.beam([s*(width*.49),2.13,front+.108],[s*(width*.19),1.3,front+.108],.08,Wood)
          m.box(s*width*.286,1.743,front+.072,.079,.99,.11,Dark,Skin.Wood)
        } else if(j!==0||s===1){
          m.beam([s*(width*.48),h-.05,front+.025],[s*(width*.21),.46,front+.025],.075,Wood)
        }
      }
      if(high){
        windowBox(m,0,1.74,front+.1,.44,.55,shutter)
        if(j===0||j===3)planter(m,0,1.41,front+.239)
      }
      if(j===0){
        door(m,-width*.212,0,front,.63,1.09,wood?Oak:shutter)
        windowBox(m,.43,.85,front+.031,.45,.53,shutter)
        if(!baker)planter(m,.44,.55,front+.17)
        if(!high){
          m.box(0,(h+.39)*.5,front+.043,.098,h-.36,.098,Wood)
        }
        lantern(m,-.12,1.06,front+.19)
      } else {
        windowBox(m,0,.81,front+.034,.43,.55,j===1||j===3?shutter:0)
        if(j%2===1)windowBox(m,0,h+.39,front+(high?.14:.067),.31,.38)
      }
    })
  }
  if(house||baker) {
    // Dormer facing the street, lead flashing under the window.
    const x=-.4,z=d*.31
    m.at(x,h+ridge*.54,z,Math.PI/2,()=>{
      m.box(0,0,0,.84,.62,.75,shade,Skin.Plaster)
      roof(m,0,.26,0,.9,.81,.44,color)
      m.at(0,0,0,-Math.PI/2,()=>windowBox(m,0,-.002,.43,.26,.32))
    })
    chimney(m,w*.33,h+.22,-.32,ridge+.32,id%3!==1 || baker)
  }
  if(baker||smith){
    const c=baker?0x9e3b24:banner(side)
    awning(m,-.24,1.43,d*.5,1.92,.93,c)
    barrel(m,1.14,0,1.43)
    if(smith){
      chimney(m,-.86,1.36,-.16,2.4)
      m.box(.03,.41,1.56,1.32,.81,.62,0x645c57,Skin.Stone)
      m.box(.02,.84,1.56,1,.04,.35,0xe9792e,Skin.Glass)
      m.lamp(0,1,1.71)
      m.cylinder(-1.28,0,1.54,.21,.17,.48,Oak,8,Skin.Wood)
      m.box(-1.28,.55,1.54,.47,.14,.16,0x393b3e)
    }else{
      m.box(.13,.5,1.57,1.28,.54,.56,Oak,Skin.Board,.55)
      for(let i=0;i<7;i++)m.blob(-.26+(i%4)*.24,.84,1.45+(i%2)*.22,.13,.083,.089,Gold)
    }
  }
  if(farm||wood){
    timber(m,-1.69,0,-.16,wood?5:3)
    if(farm)cart(m,1.01,0,1.84,.16)
    else wheel(m,.5,.38,1.32,.37)
  } else {
    crate(m,-1.46,0,.77,.94)
    barrel(m,-1.64,.01,.25,1.22)
    if(house)barrel(m,1.23,.02,1.31)
  }
}
function awning(m:Kit,x:number,y:number,z:number,w:number,d:number,c:number){
  const bands=7, drop=.28
  m.at(x,y,z,0,()=>{
    for(const s of [-1,1]) {
      m.box(s*w*.47,-y*.54,d*.96,.058,y*.85,.058,Wood)
      m.beam([s*w*.49,-.07,0],[s*w*.49,-drop-.021,d],.07,Wood)
    }
    m.box(0,-drop-.008,d,w,.072,.054,Wood)
    for(let i=0;i<bands;i++){
      const a=i/bands*w-w*.5,b=a+w/bands,col=i%2===0?c:Cream
      m.quad([a,-drop,d],[b,-drop,d],[b,0,0],[a,0,0],col,Skin.Fabric)
      m.quad([a,-drop-.12,d+.02],[b,-drop-.12,d+.02],[b,-drop,d+.02],[a,-drop,d+.02],col)
      m.tri([a,-drop-.12,d+.02],[b,-drop-.12,d+.02],[(a+b)/2,-drop-.18,d+.02],col)
    }
  })
}
function market(m:HouseKit,side:number){
  well(m)
  for(let i=0;i<3;i++){
    const a=i*tau/3-.54
    m.at(Math.sin(a)*1.69,0,Math.cos(a)*1.69,a+Math.PI,()=>{
      for(const sign of [-1,1])m.box(sign*.66,.74,-.39,.065,1.52,.063,Wood)
      awning(m,0,1.56,-.52,1.71,1.07,[0xb83922,banner(side),0xdf9a2c][i])
      m.box(0,.4,.19,1.48,.57,.67,Oak,Skin.Board,.67)
      for(let k=0;k<4;k++){
        m.box(k*.341-.512,.73,.226,.312,.095,.46,Wood)
        for(let l=0;l<8;l++)m.blob(k*.341-.57+l%2*.122,.805+(l%3)*.008,.047+Math.floor(l/2)*.1,.067,.071,.074,[0xc43821,0x829e24,0xf6bd3b,0x9b4026][(i+k)%4])
      }
      barrel(m,-.98,0,0)
      crate(m,.85,.01,-.4)
    })
  }
  m.flag(-.71,0,-.37,.91,side)
}
function mill(m:HouseKit){
  m.cylinder(0,-.46,0,1.25,1.04,2.67,0xd3c2a8,14,Skin.Stone,.45)
  m.cylinder(0,2.1,0,1.08,.87,2.24,0xffe6c6,14,Skin.Plaster,.76)
  for(const h of [.23,2.03,2.33,4.14])m.cylinder(0,h,0,h>4?.97:1.174,h>4?.97:1.166,.126,Dark,14,Skin.Wood)
  m.cylinder(0,4.25,0,1.25,.74,.55,0xb74322,16,Skin.Tile)
  m.cylinder(0,4.78,0,.75,.084,.88,0xcd5427,16,Skin.Tile)
  m.blob(0,5.69,0,.11,.17,.11,Gold)
  for(let i=0;i<14;i++){
    const t=tau*i/14
    m.at(0,0,0,t,()=>{
      m.box(0,2.12,1.36,.74,.105,.71,Oak,Skin.Board)
      m.beam([0,1.4,1.12],[0,2.09,1.64],.082,Wood)
      m.box(0,2.43,1.65,.055,.59,.056,Wood)
      m.box(0,2.71,1.642,.77,.066,.059,Oak)
      if(i%2===0){
        m.beam([0,2.13,1.08],[0,4.22,.86],.077,Wood)
        if(i!==0)windowBox(m,0,1.075,1.107,.306,.54,0x547668)
      } else if(i%3===0)windowBox(m,0,3.54,.93,.32,.56,0,true)
    })
  }
  door(m,0,0,1.239,.7,1.19,0x54745b)
  m.box(0,3.85,1.35,.203,.21,1.18,Wood)
  m.sails=m.world([0,3.85,1.98])
  barrel(m,-.96,0,1.16,1.38);crate(m,-1.31,0,.66)
  for(let i=0;i<5;i++)m.blob(.77+i*.168,.211,1.3-(i%3)*.16,.19,.28,.19,Cream,.55)
}
export function sails(){
  const m=new Kit()
  for(let i=0;i<4;i++){
    const a=i*tau/4
    const pt=(u:number,v:number,z=0):Vec=>[u*Math.cos(a)-v*Math.sin(a),v*Math.cos(a)+u*Math.sin(a),z]
    m.beam(pt(.04,0,.04),pt(3.12,0,.04),.115,Dark)
    m.beam(pt(.81,-.44,-.045),pt(3.02,-.64,-.045),.055,Oak)
    for(let j=0;j<=9;j++){
      const t=j/9,r=.81+t*2.15,k=.442+.199*t
      m.beam(pt(r,-k-.057,-.02),pt(r,.1,-.02),.033,Wood)
      if(j<9)m.quad(pt(r,-k),pt(r+.238,-k-.022),pt(r+.238,-.04),pt(r,-.04),j%3===0?0xffedc4:0xf5dfb2,Skin.Fabric)
    }
  }
  m.blob(0,0,.094,.234,.235,.18,0x744024)
  m.blob(0,0,.253,.099,.098,.06,Metal)
  return m
}
function works(m:HouseKit,mine:boolean){
  const rng=new Random(mine?24:67)
  for(let i=0;i<18;i++){
    const x=rng.n(-1.6,1.6),z=rng.n(-1.23,.31)
    m.blob(x,.34,z,rng.n(.51,.91),rng.n(.59,1.93),.87,tint(Stone,rng.n(.71,1.1)),.6,.19)
  }
  if(mine){
    m.box(0,.68,.94,1.24,1.42,.34,Ink)
    for(const s of [-1,1]) {
      m.box(.62*s,.73,1.17,.146,1.51,.157,Wood)
      m.box(.281*s,.059,1.63,.045,.064,1.5,Metal)
      lantern(m,.79*s,1.21,1.26)
    }
    m.box(0,1.43,1.21,1.76,.18,.194,Oak)
    m.box(.04,.283,1.64,.71,.35,.64,Metal,Skin.Board)
  }else{
    m.box(-.8,1.59,1.33,.16,3.21,.16,Oak)
    m.beam([-.85,1.86,1.35],[.36,2.95,1.35],.114,Wood)
    m.box(0,2.97,1.33,2.6,.165,.161,Wood)
    m.box(1,2.211,1.33,.026,1.46,.026,Dark)
    m.box(1,1.35,1.33,.59,.43,.44,Stone)
    crate(m,.24,0,1.74)
  }
}
export function house(kind:Kind,id:number,side:number){
  const m=new HouseKit()
  if(kind==='market')market(m,side)
  else if(kind==='mill')mill(m)
  else if(kind==='quarry'||kind==='mine')works(m,kind==='mine')
  else cottage(m,kind,id,side)
  return m
}
export function construction(){
  const m=new HouseKit()
  m.box(0,-.04,0,2.9,.45,2.25,Stone,Skin.Stone,.7)
  for(const s of [-1,1]){
    for(const x of [-1.4,0,1.4])m.box(x,.91,s*1.11,.115,1.9,.105,Wood)
    for(const y of [.37,1.46])m.box(0,y,s*1.11,3.1,.085,.104,Oak)
    m.beam([-1.4,.15,1.15*s],[0,1.37,1.15*s],.074,Oak)
    m.box(s*1.4,1.72,0,.11,.17,2.36,Wood)
  }
  timber(m,-1,0,1.46);crate(m,.91,.05,1.21)
  return m
}
