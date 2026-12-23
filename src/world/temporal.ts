import * as T from 'three'
import { finite } from './finite'

/** Many cheap pictures make one fine one. The scene is drawn small, each
 * time shifted by a fraction of a pixel, and gathered at the size of the
 * screen. Edges, leaves and soft shadows settle within a few frames. */

/** Low discrepancy: every stretch of the sequence covers the pixel evenly. */
export function halton(i: number, base: number) {
  let f = 1,
    r = 0
  while (i > 0) {
    f /= base
    r += f * (i % base)
    i = Math.floor(i / base)
  }
  return r
}

/** Brightness and two tints instead of red, green and blue, with highlights
 * compressed, or one glittering wave would outweigh the whole pixel. The
 * small picture is packed once, and the gathering never has to unpack it. */
export const packing = `
vec3 pack(vec3 c){
  c/=1.+max(c.r,max(c.g,c.b));
  return vec3(dot(c,vec3(.25,.5,.25)),dot(c,vec3(.5,0.,-.5)),dot(c,vec3(-.25,.5,-.25)));
}
vec3 unpack(vec3 y){
  float t=y.x-y.z;
  vec3 c=max(vec3(t+y.y,y.x+y.z,t-y.y),vec3(0.));
  return c/max(1e-3,1.-max(c.r,max(c.g,c.b)));
}`

/** Per pixel of the small picture: which colours its surroundings allow, how
 * alive it is and how far whatever stands in front has moved since the last
 * picture. Several pixels of the screen share each answer. */
export const gauge = `
precision highp float;
uniform mediump sampler2D plate;
uniform highp sampler2D zMap;
uniform vec4 uGrid;
uniform vec2 uShift;
uniform mat4 uPast;
layout(location=0) out highp vec4 middle;
layout(location=1) out highp vec4 spread;
void main(){
  ivec2 here=ivec2(gl_FragCoord.xy),edge=ivec2(uGrid.xy)-1;
  // Half precision would drown the variance of a calm wall in noise.
  highp vec3 mean=vec3(0.),square=vec3(0.);
  mediump vec3 low=vec3(9.),high=vec3(-9.);
  mediump float still=1.;
  ivec2 front=here;
  float z=1.;
  for(int j=-1;j<=1;j++)for(int i=-1;i<=1;i++){
    ivec2 cell=clamp(here+ivec2(i,j),ivec2(0),edge);
    mediump vec4 s=texelFetch(plate,cell,0);
    highp vec3 c=s.rgb;
    mean+=c;square+=c*c;
    low=min(low,s.rgb);high=max(high,s.rgb);
    still=min(still,s.a);
    // The corners and the middle find every edge as well as all nine.
    if(((i+j)&1)==0){
      float depth=texelFetch(zMap,cell,0).r;
      if(depth<z){z=depth;front=cell;}
    }
  }
  mean/=9.;
  mediump vec3 wide=1.35*sqrt(max(square/9.-mean*mean,vec3(0.)));
  mediump vec3 lo=max(low,mean-wide),hi=min(high,mean+wide),reach=.5*(hi-lo)+.0015;
  // An outline moves with whatever stands in front.
  vec2 at=vec2(front)+.5,uv=at*uGrid.zw;
  vec4 q=uPast*vec4(uv*2.-1.,z*2.-1.,1.);
  vec2 way=q.xy/q.w*.5+.5-(at-uShift)*uGrid.zw;
  still*=still;
  middle=vec4(.5*(lo+hi),still*still*still);
  spread=vec4(reach.x,max(reach.y,reach.z),way);
}`

export const gather = `
${finite}
varying vec2 vUV;
uniform mediump sampler2D plate,uHistory;
uniform highp sampler2D uMiddle,uSpread;
uniform vec4 uGrid;
uniform vec4 uScreen;
uniform vec2 uShift;
uniform float uFresh,uKeep;
// Five fetches of a sharp bicubic filter: a moving picture stays crisp.
mediump vec4 past(vec2 uv){
  vec2 at=uv*uScreen.xy,mid=floor(at-.5)+.5,f=at-mid;
  vec2 a=f*(-.5+f*(1.-.5*f)),b=1.+f*f*(-2.5+1.5*f),c=f*(.5+f*(2.-1.5*f)),d=f*f*(-.5+.5*f);
  vec2 bc=b+c,p0=(mid-1.)*uScreen.zw,p1=(mid+c/bc)*uScreen.zw,p3=(mid+2.)*uScreen.zw;
  mediump float n=bc.x*a.y,s=bc.x*d.y,w=a.x*bc.y,e=d.x*bc.y,m=bc.x*bc.y;
  mediump vec4 own=texture2D(uHistory,p1);
  mediump vec3 sum=texture2D(uHistory,vec2(p1.x,p0.y)).rgb*n+texture2D(uHistory,vec2(p1.x,p3.y)).rgb*s
    +texture2D(uHistory,vec2(p0.x,p1.y)).rgb*w+texture2D(uHistory,vec2(p3.x,p1.y)).rgb*e+own.rgb*m;
  return vec4(sum/(n+s+w+e+m),own.a);
}
void main(){
  // Where this pixel of the screen lies in the shifted small picture.
  vec2 at=vUV*uGrid.xy+uShift;
  ivec2 edge=ivec2(uGrid.xy)-1,cell=clamp(ivec2(at),ivec2(0),edge);
  mediump vec4 middle=texelFetch(uMiddle,cell,0);
  highp vec4 spread=texelFetch(uSpread,cell,0);
  // The four nearest samples, each by a soft bump, close to exp(-2.4 dd).
  vec2 base=floor(at-.5),f=at-.5-base;
  mediump vec4 dx=vec4(f.x,1.-f.x,f.x,1.-f.x),dy=vec4(f.y,f.y,1.-f.y,1.-f.y);
  mediump vec4 w=max(vec4(0.),1.-.3*(dx*dx+dy*dy));
  w*=w;w*=w;w*=w;
  ivec2 a=clamp(ivec2(base),ivec2(0),edge),b=min(a+1,edge);
  mediump vec3 now=(texelFetch(plate,a,0).rgb*w.x+texelFetch(plate,ivec2(b.x,a.y),0).rgb*w.y
    +texelFetch(plate,ivec2(a.x,b.y),0).rgb*w.z+texelFetch(plate,b,0).rgb*w.w)/(w.x+w.y+w.z+w.w);
  mediump float near=max(max(w.x,w.y),max(w.z,w.w));
  vec2 back=vUV+spread.zw;
  float known=uFresh>.5||any(lessThan(back,vec2(0.)))||any(greaterThan(back,vec2(1.)))?0.:1.;
  mediump vec4 old=past(back);
  // A broken past would never heal by itself.
  if(broken(old)){old=middle;known=0.;}
  mediump float count=old.a*known;
  mediump vec3 off=old.rgb-middle.rgb,unit=abs(off/spread.xyy);
  mediump float over=max(1.,max(unit.x,max(unit.y,unit.z)));
  // What had to be corrected this much was something else.
  count*=1.-.45*min(over-1.,1.);
  // Where nothing is known yet, soft beats jagged.
  now=mix(middle.rgb,now,.55+.45*min(1.,count*.4));
  mediump float limit=mix(1.5,uKeep,middle.a);
  count=min(count,limit);
  gl_FragColor=vec4(mix(middle.rgb+off/over,now,known>.5?near/(near+count):1.),min(count+near,limit));
}`

/** Rain, smoke and sparks are gone in the next picture: they leave a mark in
 * the alpha channel, and the gathering forgets such pixels quickly. */
export function fleeting<M extends T.Material>(m: M) {
  const add = m.blending === T.AdditiveBlending
  m.blending = T.CustomBlending
  m.blendSrc = m.premultipliedAlpha ? T.OneFactor : T.SrcAlphaFactor
  m.blendDst = add ? T.OneFactor : T.OneMinusSrcAlphaFactor
  m.blendSrcAlpha = T.ZeroFactor
  m.blendDstAlpha = T.OneMinusSrcAlphaFactor
  return m
}
