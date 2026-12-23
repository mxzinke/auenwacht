import type { Recipe } from '../gpu/kernel'

/** The passes every pixel goes through after the light, in WGSL. `h` is a
 * number of half the bits where the chip has them. */

const metres = `
fn metres(z:f32)->f32{return u.range.x*u.range.y/(u.range.y-z*(u.range.y-u.range.x));}
`
/** Brightness and two tints instead of red, green and blue, in steps the eye
 * takes for equal, so ten bits each are enough. Highlights are compressed, or
 * one glittering wave would outweigh the whole pixel. The small picture is
 * packed once, and the gathering never has to unpack it. */
const pack = `
fn pack(c:h3)->h3{
  let p=sqrt(c/(1.+max(c.r,max(c.g,c.b))));
  return h3(dot(p,h3(.25,.5,.25)),dot(p,h3(.5,0.,-.5)),dot(p,h3(-.25,.5,-.25)));
}
// Tints go below nothing, the picture that holds them does not.
const lift=vec3f(0.,.5,.5);
`
const unpack = `
const sink=h3(0.,.5,.5);
fn unpack(y:h3)->h3{
  let t=y.x-y.z;
  let p=max(h3(t+y.y,y.x+y.z,t-y.y),h3(0.));
  let c=p*p;
  return c/max(h(.001),1.-max(c.r,max(c.g,c.b)));
}
`

/** Four overlapping dabs of 2 × 2 pixels around each one. The calmest wins,
 * so leaves and shingles merge into strokes while outlines stay crisp.
 *
 * From the same nine pixels comes what the gathering has to know: which
 * colours the surroundings allow, how alive they are, and how far whatever
 * stands in front has moved since the last picture. Several pixels of the
 * screen share each answer. */
export const strokes: Recipe = {
  name: 'strokes',
  values: { uPast: 'mat4x4f', uGrid: 'vec4f', range: 'vec2f', uShift: 'vec2f', uBrush: 'f32' },
  reads: { plate: 'exact', zMap: 'exact' },
  code: `
${metres}${pack}
struct Out{@location(0) brushed:vec4f,@location(1) middle:vec4f,@location(2) spread:vec4f}
@fragment fn paint(in:Corner)->Out{
  let here=vec2i(in.at.xy);let edge=vec2i(u.uGrid.xy)-1;
  let own=h4(textureLoad(plate,here,0));
  // Differences keep the digits that the squares of nearly equal colours
  // would lose.
  let mid=min(own.rgb,h3(4.));
  var near:array<h3,9>;
  var low=pack(own.rgb);var high=low;let base=low;
  var mean=h3(0.);var square=h3(0.);
  var still=own.a;
  for(var i=0;i<9;i++){
    if(i==4){continue;}
    let s=h4(textureLoad(plate,clamp(here+vec2i(i%3,i/3)-1,vec2i(0),edge),0));
    near[i]=min(s.rgb,h3(4.))-mid;
    still=min(still,s.a);
    let p=pack(s.rgb);
    low=min(low,p);high=max(high,p);
    let off=p-base;
    mean+=off;square+=off*off;
  }
  var sum=h3(0.);var total=h(0.);
  for(var k=0;k<4;k++){
    let q=(k&1)+(k>>1u)*3;
    // The pixel itself is one of the four and differs by nothing.
    let a=near[q];let b=near[q+1];let c=near[q+3];let d=near[q+4];
    let off=(a+b+c+d)*.25;let v=(a*a+b*b+c*c+d*d)*.25-off*off;let all=mid+off;
    let noise=min(h(4.),abs(v.x+v.y+v.z)/(.02+dot(all,all)));
    let w=1./(.00128+noise*noise*896.);
    sum+=all*w;total+=w;
  }
  // The brush steps back near the eye, where grain, cracks and straw must
  // stay legible, and paints freely over the distant roofs.
  var z=textureLoad(zMap,here,0).r;
  let strength=h(u.uBrush*mix(.12,1.,smoothstep(4.5,26.,metres(z))));
  var out:Out;
  out.brushed=vec4f(vec3f(pack(mix(own.rgb,sum/total,strength)))+lift,1.);

  mean/=9.;
  // Strokes are calmer than what they are made from.
  let wide=(1.35-.45*strength)*sqrt(max(square/9.-mean*mean,h3(0.)));
  mean+=base;
  let lo=max(low,mean-wide);let hi=min(high,mean+wide);let reach=.5*(hi-lo)+.0015;
  still*=still;
  out.middle=vec4f(vec3f(.5*(lo+hi))+lift,f32(still*still*still));
  // An outline moves with whatever stands in front. The corners and the
  // middle find every edge as well as all nine.
  var front=here;
  for(var k=0;k<4;k++){
    let cell=clamp(here+vec2i(k&1,k>>1u)*2-1,vec2i(0),edge);
    let depth=textureLoad(zMap,cell,0).r;
    if(depth<z){z=depth;front=cell;}
  }
  let spot=vec2f(front)+.5;let uv=spot*u.uGrid.zw;
  let q=u.uPast*vec4f(uv*2.-1.,z*2.-1.,1.);
  out.spread=vec4f(f32(reach.x),f32(max(reach.y,reach.z)),q.xy/q.w*.5+.5-(spot-u.uShift)*u.uGrid.zw);
  return out;
}`,
}

export interface Finish {
  /** Many small pictures make this one, see temporal.ts. */
  gather: boolean
  /** Glow of windows and water, and the soft picture out of focus. */
  glow: boolean
  /** The eye gets used to the light. */
  adapt: boolean
}
const gathering = `
fn broken(c:vec4f)->bool{return any((bitcast<vec4u>(c)&vec4u(0x7f800000u))==vec4u(0x7f800000u));}
// The gathered picture has its first row on top, like the screen.
fn old(uv:vec2f)->vec4f{return textureSampleLevel(uHistory,uHistory_s,vec2f(uv.x,1.-uv.y),0.);}
fn small(p:vec2i)->h3{return h3(textureLoad(plate,p,0).rgb)-sink;}
@fragment fn paint(in:Corner)->Out{
  // Where this pixel of the screen lies in the shifted small picture.
  let at=in.uv*u.uGrid.xy+u.uShift;
  let edge=vec2i(u.uGrid.xy)-1;let cell=clamp(vec2i(at),vec2i(0),edge);
  let about=h4(textureLoad(uMiddle,cell,0));let middle=about.rgb-sink;
  let spread=textureLoad(uSpread,cell,0);
  // The four nearest samples, each by a soft bump, close to exp(-2.4 dd).
  let base=floor(at-.5);let f=h2(at-.5-base);
  let dx=h4(f.x,1.-f.x,f.x,1.-f.x);let dy=h4(f.y,f.y,1.-f.y,1.-f.y);
  var w=max(h4(0.),1.-.3*(dx*dx+dy*dy));
  w*=w;w*=w;w*=w;
  let a=clamp(vec2i(base),vec2i(0),edge);let b=min(a+1,edge);
  var now=(small(a)*w.x+small(vec2i(b.x,a.y))*w.y+small(vec2i(a.x,b.y))*w.z+small(b)*w.w)/(w.x+w.y+w.z+w.w);
  let near=max(max(w.x,w.y),max(w.z,w.w));
  // Five fetches of a sharp bicubic filter: a moving picture stays crisp.
  let back=in.uv+spread.zw;
  let spot=back*u.uScreen.xy;let mid=floor(spot-.5)+.5;let g=spot-mid;
  let k0=g*(-.5+g*(1.-.5*g));let k1=1.+g*g*(-2.5+1.5*g);let k2=g*(.5+g*(2.-1.5*g));let k3=g*g*(-.5+.5*g);
  let k=k1+k2;
  let p0=(mid-1.)*u.uScreen.zw;let p1=(mid+k2/k)*u.uScreen.zw;let p3=(mid+2.)*u.uScreen.zw;
  let own=old(p1);
  let n=old(vec2f(p1.x,p0.y)).rgb;let s=old(vec2f(p1.x,p3.y)).rgb;
  let l=old(vec2f(p0.x,p1.y)).rgb;let r=old(vec2f(p3.x,p1.y)).rgb;
  let round=vec4f(k.x*k0.y,k.x*k3.y,k0.x*k.y,k3.x*k.y);let whole=k.x*k.y;
  let found=(n*round.x+s*round.y+l*round.z+r*round.w+own.rgb*whole)/(dot(round,vec4f(1.))+whole);
  // A broken past would never heal by itself.
  let known=u.uFresh<=.5&&all(back>=vec2f(0.))&&all(back<=vec2f(1.))&&!broken(vec4f(found,own.a));
  let last=select(middle,h3(found),known);
  let off=last-middle;let unit=abs(off/h3(spread.xyy));
  let over=max(h(1.),max(unit.x,max(unit.y,unit.z)));
  // What had to be corrected this much was something else.
  var count=select(h(0.),h(own.a),known)*(1.-.45*min(over-1.,h(1.)));
  // Where nothing is known yet, soft beats jagged.
  now=mix(middle,now,.55+.45*min(h(1.),count*.4));
  let limit=mix(h(1.5),h(u.uKeep),about.a);
  count=min(count,limit);
  var c=mix(middle+off/over,now,select(h(1.),near/(near+count),known));
  let kept=vec4f(vec3f(c),f32(min(count+near,limit)));
  // Gathering softens a little. Give the edges back, but no halos.
  if(known){
    let hn=h3(n);let hs=h3(s);let hl=h3(l);let hr=h3(r);
    c=clamp(c+(last*4.-hn-hs-hl-hr)*.11/over,min(c,min(min(hn,hs),min(hl,hr))),max(c,max(max(hn,hs),max(hl,hr))));
  }
  return Out(screen(unpack(c),in),kept);
}`
const finishes = new Map<string, Recipe>()
/** The last pass: from many small pictures to the one on the screen, with
 * lens, tone and grain. */
export function finish({ gather, glow, adapt }: Finish): Recipe {
  const key = [gather, glow, adapt].join()
  let r = finishes.get(key)
  if (r) return r
  r = {
    name: 'finish',
    values: {
      uGrid: 'vec4f',
      uScreen: 'vec4f',
      uShadows: 'vec3f',
      uExposure: 'f32',
      uLights: 'vec3f',
      uNight: 'f32',
      uShift: 'vec2f',
      range: 'vec2f',
      uFresh: 'f32',
      uKeep: 'f32',
      lens: 'f32',
      uTime: 'f32',
    },
    reads: {
      plate: 'exact',
      ...(gather ? ({ uMiddle: 'exact', uSpread: 'exact', uHistory: 'smooth' } as const) : {}),
      ...(glow ? ({ zMap: 'exact', uGlow: 'smooth', uSoft: 'smooth' } as const) : {}),
      ...(adapt ? ({ uAdapt: 'exact' } as const) : {}),
    },
    code: `
${metres}${unpack}
// A filmic curve with a straight middle. Colours of the paint stay true,
// the sun on limewash rolls off gently and dark corners keep their depth.
fn film(x:h3)->h3{
  const a=1.02;const m=.24;const l=.36;const c=1.09;
  const l0=(1.-m)*l/a;
  const S0=m+l0;const S1=m+a*l0;const C2=a/(1.-S1);
  let w0=1.-smoothstep(h3(0.),h3(m),x);let w2=step(h3(S0),x);let w1=1.-w0-w2;
  return m*pow(x/m,h3(c))*w0+(m+a*(x-m))*w1+(1.-(1.-S1)*exp(-C2*(x-S0)))*w2;
}
fn curve(c:h3)->h3{return select(1.055*pow(c,h3(.41666))-.055,c*12.92,c<=h3(.0031308));}
fn grain(p:vec2f)->f32{return fract(52.9829189*fract(dot(p,vec2f(.06711056,.00583715))));}
fn screen(own:h3,in:Corner)->vec4f{
  var c=own;
  ${
    glow
      ? `let d=metres(textureLoad(zMap,vec2i(in.uv*u.uGrid.xy),0).r);
  let blur=h(clamp(smoothstep(u.lens*1.25,u.lens*2.5,d)*.72+smoothstep(u.lens*.3,u.lens*.7,u.lens-d)*.9,0.,.85));
  c=mix(c,h3(textureSampleLevel(uSoft,uSoft_s,in.uv,0.).rgb),blur*blur);
  c+=h3(textureSampleLevel(uGlow,uGlow_s,in.uv,0.).rgb)*h(.052+.062*u.uNight);`
      : ''
  }
  c*=h(u.uExposure);
  ${adapt ? 'c*=h(textureLoad(uAdapt,vec2i(0),0).r);' : ''}
  var luma=dot(c,h3(.21,.72,.07));
  c=mix(h3(luma),c,h(1.09));
  // One palette for the whole picture: acid greens settle towards sage and
  // olive, so the warm clay and oak carry the colour of the town.
  let acid=clamp((c.g-max(c.r,c.b))/(c.g+.02)*2.4,h(0.),h(1.));
  c=mix(c,mix(luma*h3(1.07,1.,.78),c,h(.74)),acid*.55)*(1.-.05*acid*smoothstep(h(.3),h(.8),luma));
  c=mix(c*h3(u.uShadows),c*h3(u.uLights),smoothstep(h(.02),h(.55),luma));
  c=film(max(c,h3(0.)));
  let far=h2(in.uv-.5);
  c*=1.045-.33*dot(far,far);
  // The faint tooth of primed canvas also hides banding in the night sky.
  let tooth=grain(vec2f(in.at.x,u.uScreen.y-in.at.y)+fract(u.uTime)*61.)-.5;
  return vec4f(vec3f(curve(max(c,h3(0.))))+tooth*.011,1.);
}
${
  gather
    ? `struct Out{@location(0) seen:vec4f,@location(1) kept:vec4f}` + gathering
    : `@fragment fn paint(in:Corner)->@location(0) vec4f{
  return screen(unpack(h3(textureLoad(plate,vec2i(in.uv*u.uGrid.xy),0).rgb)-sink),in);
}`
}`,
  }
  finishes.set(key, r)
  return r
}
