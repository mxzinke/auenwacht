import * as T from 'three'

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

export const gather = `
varying vec2 vUV;
uniform sampler2D plate,zMap,uHistory;
uniform vec4 uGrid;
uniform vec4 uScreen;
uniform vec2 uShift;
uniform mat4 uPast;
uniform float uFresh,uKeep;
// Compress highlights, or one glittering wave outweighs the whole pixel.
vec3 squeeze(vec3 c){return c/(1.+max(c.r,max(c.g,c.b)));}
vec3 release(vec3 c){return c/max(1e-3,1.-max(c.r,max(c.g,c.b)));}
vec3 toY(vec3 c){return vec3(dot(c,vec3(.25,.5,.25)),dot(c,vec3(.5,0.,-.5)),dot(c,vec3(-.25,.5,-.25)));}
vec3 toRGB(vec3 y){float t=y.x-y.z;return vec3(t+y.y,y.x+y.z,t-y.y);}
// Five fetches of a sharp bicubic filter: a moving picture stays crisp.
vec4 past(vec2 uv){
  vec2 at=uv*uScreen.xy,mid=floor(at-.5)+.5,f=at-mid;
  vec2 a=f*(-.5+f*(1.-.5*f)),b=1.+f*f*(-2.5+1.5*f),c=f*(.5+f*(2.-1.5*f)),d=f*f*(-.5+.5*f);
  vec2 bc=b+c,p0=(mid-1.)*uScreen.zw,p1=(mid+c/bc)*uScreen.zw,p3=(mid+2.)*uScreen.zw;
  float n=bc.x*a.y,s=bc.x*d.y,w=a.x*bc.y,e=d.x*bc.y,m=bc.x*bc.y;
  vec4 own=texture2D(uHistory,p1);
  vec3 sum=texture2D(uHistory,vec2(p1.x,p0.y)).rgb*n+texture2D(uHistory,vec2(p1.x,p3.y)).rgb*s
    +texture2D(uHistory,vec2(p0.x,p1.y)).rgb*w+texture2D(uHistory,vec2(p3.x,p1.y)).rgb*e+own.rgb*m;
  return vec4(max(sum/(n+s+w+e+m),vec3(0.)),own.a);
}
void main(){
  // Where this pixel of the screen lies in the shifted small picture.
  vec2 at=vUV*uGrid.xy+uShift;
  vec2 mid=floor(at)+.5;
  vec3 sum=vec3(0.),mean=vec3(0.),square=vec3(0.),low=vec3(9.),high=vec3(-9.);
  float total=0.,near=0.,still=1.;
  vec2 front=mid*uGrid.zw;
  float z=1.;
  for(int j=-1;j<=1;j++)for(int i=-1;i<=1;i++){
    vec2 p=mid+vec2(float(i),float(j)),uv=p*uGrid.zw,d=p-at;
    vec4 s=texture2D(plate,uv);
    vec3 c=toY(squeeze(s.rgb));
    float w=exp(-2.4*dot(d,d));
    sum+=c*w;total+=w;near=max(near,w);
    mean+=c;square+=c*c;
    low=min(low,c);high=max(high,c);
    still=min(still,s.a);
    #ifdef FINE
    float depth=texture2D(zMap,uv).r;
    #else
    float depth=(i+j)*(i+j)==1?1.:texture2D(zMap,uv).r;
    #endif
    if(depth<z){z=depth;front=uv;}
  }
  vec3 now=sum/total;
  mean/=9.;
  vec3 spread=sqrt(max(square/9.-mean*mean,vec3(0.)));
  // An outline moves with whatever stands in front.
  vec4 q=uPast*vec4(front*2.-1.,z*2.-1.,1.);
  vec2 back=vUV+(q.xy/q.w*.5+.5)-(front-uShift*uGrid.zw);
  float known=uFresh>.5||any(lessThan(back,vec2(0.)))||any(greaterThan(back,vec2(1.)))?0.:1.;
  vec4 old=past(back);
  float count=old.a*known;
  vec3 kept=toY(squeeze(old.rgb));
  vec3 lo=max(low,mean-spread*1.35),hi=min(high,mean+spread*1.35);
  vec3 centre=.5*(lo+hi),reach=.5*(hi-lo)+.0015;
  vec3 off=kept-centre,unit=abs(off/reach);
  float over=max(unit.x,max(unit.y,unit.z));
  if(over>1.){
    kept=centre+off/over;
    // What had to be corrected this much was something else.
    count*=mix(1.,.55,clamp(over-1.,0.,1.));
  }
  float limit=mix(1.5,uKeep,pow(still,8.));
  count=min(count,limit);
  float weight=near/(near+count);
  vec3 c=release(toRGB(mix(kept,now,known>.5?weight:1.)));
  gl_FragColor=vec4(max(c,vec3(0.)),min(count+near,limit));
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
