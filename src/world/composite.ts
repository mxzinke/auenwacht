import * as T from 'three'
import { actorLayer, bodyLayer, crownLayer, eyeLayer, occluderLayer } from './visibility'
import { InkWindow } from './inkWindow'
import { line, shared as inkShared } from './outline'
import { skyDome, type Air } from './air'
import type { Detail } from './quality'
import { gather, gauge, halton, packing } from './temporal'
import { finite } from './finite'

/** From the bare scene to the finished picture. Everything is measured in
 * linear light until the last pass:
 *   plate  scene colour and depth, multisampled
 *   haze   half size: contact shade (r) and sunbeams through the mist (g)
 *   lit    shade, drifting clouds, mist, sky
 *   brush  strokes of paint
 *   gather many small pictures to a large one, see temporal.ts
 *   glow   four shrinking copies, for windows, water and the evening sun
 *   screen brushwork, lens, tone and grain */
const vertexShader = `
varying vec2 vUV;
void main(){
  vUV=uv;
  gl_Position=vec4(position.xy,0.,1.);
}`

const depthTools = `
uniform sampler2D zMap;
uniform vec2 range;
uniform mat4 uUnproject;
varying vec2 vUV;
float metres(float z){return range.x*range.y/(range.y-z*(range.y-range.x));}
vec3 place(vec2 uv,float z){
  vec4 p=uUnproject*vec4(uv*2.-1.,z*2.-1.,1.);
  return p.xyz/p.w;
}
float grainAt(vec2 p){return fract(52.9829189*fract(dot(p,vec2(.06711056,.00583715))));}
`

/** Depth at half size, so that the wide reach of the contact shade reads
 * neighbours from the cache instead of the whole picture. */
const sink = `
varying vec2 vUV;
uniform sampler2D zMap;
void main(){
  gl_FragColor=vec4(0.);
  gl_FragDepth=texelFetch(zMap,ivec2(gl_FragCoord.xy)*2,0).r;
}`
const haze = `
precision highp sampler2DShadow;
uniform sampler2D zMap;
uniform vec2 range;
varying vec2 vUV;
uniform vec2 px,uSlope;
uniform vec3 uEye;
uniform mat4 uView;
uniform float uFocal,uPhase;
#ifdef BEAMS
uniform sampler2DShadow uShadow;
uniform mat4 uShadowMatrix;
#endif
float metres(float z){return range.x*range.y/(range.y-z*(range.y-range.x));}
/** Position before the eye, x to the right, y up, z into the picture. */
vec3 ahead(vec2 uv){return vec3((uv*2.-1.)*uSlope,1.)*metres(texture2D(zMap,uv).r);}
void main(){
  float z=texture2D(zMap,vUV).r;
  if(z>=.99999){gl_FragColor=vec4(1.,1.,0.,1.);return;}
  float d=metres(z);
  vec3 p=vec3((vUV*2.-1.)*uSlope,1.)*d;
  // The flattest pair of neighbours gives the surface, also along an edge.
  vec2 dx=vec2(px.x,0.),dy=vec2(0.,px.y);
  vec3 r=ahead(vUV+dx)-p,l=p-ahead(vUV-dx),u=ahead(vUV+dy)-p,b=p-ahead(vUV-dy);
  vec3 n=cross(abs(u.z)<abs(b.z)?u:b,abs(r.z)<abs(l.z)?r:l);
  // Neighbours can share a point: then the surface faces the eye.
  float area=dot(n,n);
  n=area>1e-20?n*inversesqrt(area):vec3(0.,0.,-1.);
  float turn=fract(52.9829189*fract(dot(gl_FragCoord.xy+uPhase,vec2(.06711056,.00583715))));
  float shade=0.;
  float reach=mix(.62,1.9,clamp((d-9.)/45.,0.,1.));
  float radius=min(.13,reach*uFocal/d),near=1./(reach*reach);
  vec2 arm=vec2(cos(turn*6.2831853),sin(turn*6.2831853));
  // The golden angle, as a rotation.
  const mat2 onward=mat2(-.7373688,.6754903,-.6754903,-.7373688);
  for(int i=0;i<TAPS;i++){
    float t=(float(i)+turn)/float(TAPS);
    arm=onward*arm;
    vec3 v=ahead(vUV+arm*vec2(px.x/px.y,1.)*radius*(.06+.94*t))-p;
    float vv=dot(v,v),f=max(0.,1.-vv*near);
    shade+=f*f*max(0.,dot(v,n)-.0012*d-.018)/(sqrt(vv)+.05);
  }
  float ao=clamp(1.-shade*2.35/float(TAPS),0.,1.);
  float beam=1.;
  #ifdef BEAMS
  vec3 way=mat3(uView)*vec3(p.xy,-p.z);
  float len=length(way);
  vec3 ray=-way/len,ground=uEye+way;
  len=min(len,46.);
  // Mist lies low. Spend the samples where a crown can still break a beam.
  if(ray.y>.02)len=min(len,max(1.,(10.5-ground.y)/ray.y));
  vec3 from=(uShadowMatrix*vec4(ground,1.)).xyz-vec3(0.,0.,.0011),along=mat3(uShadowMatrix)*ray*len/float(BEAMS);
  beam=0.;
  for(int i=0;i<BEAMS;i++){
    vec3 s=from+along*(float(i)+turn);
    vec2 e=abs(s.xy-.5);
    beam+=max(e.x,e.y)>.497?1.:textureLod(uShadow,s,0.);
  }
  beam/=float(BEAMS);
  #endif
  gl_FragColor=vec4(ao,beam,0.,1.);
}`

// A cross-shaped filter that never crosses the outline of a roof.
const soften = `
${depthTools}
uniform sampler2D plate;
uniform vec2 px,uAxis;
void main(){
  float d=metres(texture2D(zMap,vUV).r);
  vec2 sum=texture2D(plate,vUV).rg;
  float total=1.;
  for(int i=-3;i<=3;i++){
    if(i==0)continue;
    vec2 uv=vUV+uAxis*px*float(i)*1.35;
    float w=exp(-float(i*i)*.17)*max(0.,1.-abs(metres(texture2D(zMap,uv).r)-d)/(.05*d+.12));
    sum+=texture2D(plate,uv).rg*w;
    total+=w;
  }
  gl_FragColor=vec4(sum/total,0.,1.);
}`

const lighten = `
${depthTools}
${finite}
uniform sampler2D plate,uHaze,uClouds;
uniform vec3 uEye,uSun,uSunlight,uMist;
uniform vec4 uCover;
uniform vec2 uValley,uFogRange;
uniform vec3 uGate;
uniform float uTime,uNight,uRain;
${skyDome}
${line}
#ifdef PACKED
${packing}
#define SHOW(c) pack(c)
#else
#define SHOW(c) (c)
#endif
void main(){
  float z=texture2D(zMap,vUV).r;
  vec4 own=texture2D(plate,vUV);
  vec3 c=own.rgb;
  // One broken pixel would spread through the glow and leave the whole
  // picture black.
  if(broken(own)){own.a=1.;c=uMist*.6;}
  vec3 p=place(vUV,z);
  vec3 ray=p-uEye;
  float len=length(ray);
  ray/=len;
  if(z>=.99999){
    gl_FragColor=vec4(SHOW(heaven(ray,uTime)),own.a);
    return;
  }
  float clearing=0.;
  if(uGate.z>0.){
    vec2 delta=p.xz-uGate.xy;
    clearing=uGate.z*(1.-smoothstep(36.,400.,dot(delta,delta)));
    // Restore some contrast lost to distance fog before lighting the valley.
    // Limit the gain where very little of the original colour survives.
    float veil=smoothstep(uFogRange.x,uFogRange.y,metres(z));
    c=max(vec3(0.),c+(c-uMist)*clearing*.82*veil/max(.28,1.-veil));
  }
  vec2 air=vec2(1.);
  #ifdef HAZE
  air=texture2D(uHaze,vUV).rg;
  float bright=dot(c,vec3(.3,.6,.1));
  // Shade the crevices most and sunlit faces least, tinted by the sky.
  float ao=mix(air.r,1.,.36*smoothstep(.12,.7,bright));
  c*=mix(vec3(.17,.155,.21),vec3(1.),ao*ao*.55+ao*.45);
  #endif
  #ifdef SKYLARK
  // Fair-weather clouds pass over the whole valley.
  vec2 g=p.xz-uSun.xz/max(.25,uSun.y)*p.y;
  vec2 wind=vec2(.92,.39)*uTime;
  float cover=texture2D(uClouds,(g-wind*1.1)*.0061).r*.66+texture2D(uClouds,(g-wind*1.5)*.0173).g*.34;
  float shadow=smoothstep(uCover.x,uCover.x+.17,cover)*uCover.y;
  c*=mix(vec3(1.),vec3(.53,.59,.72),shadow);
  #endif
  // Mist settles in the hollows and thins out quickly above the roofs.
  float h=uValley.y;
  float dy=abs(ray.y)<.002?.002:ray.y;
  float column=h/dy*(exp(-max(0.,uEye.y)/h)-exp(-max(0.,p.y)/h));
  #ifdef SKYLARK
  float wisps=.42+1.16*texture2D(uClouds,p.xz*.0131+uTime*vec2(.0021,.0011)).g;
  #else
  float wisps=1.;
  #endif
  float mist=1.-exp(-uValley.x*max(0.,column)*wisps);
  mist*=1.-.94*clearing;
  float facing=max(0.,dot(ray,uSun));
  float glare=.055+.42*pow(facing,3.)+.9*pow(facing,24.);
  vec3 veil=uMist*(.72+.28*air.g)+uSunlight*glare*air.g;
  veil+=vec3(.9,.82,.6)*uCover.w*.3*stripe(vec3(ray.x,.02,ray.z))*smoothstep(40.,160.,len);
  c=mix(c,veil,mist);
  #ifdef HAZE
  // A low sun finds dust in the driest air. Crowns and gables cut it into
  // shafts, clearest when looking towards the light.
  float slant=smoothstep(.66,.26,uSun.y)*smoothstep(.0,.08,uSun.y)*(1.-uNight)*(1.-.75*uCover.y);
  float dust=(1.-exp(-min(len,70.)*.012))*slant*(1.-.8*clearing);
  c=c*(1.-.16*dust)+uSunlight*dust*air.g*(.028+.3*pow(facing,3.)+.35*pow(facing,16.));
  #endif
  #ifdef OUTLINE
  vec4 o=outline(z);
  c=mix(c,o.rgb,o.a*(1.-.55*mist));
  own.a*=1.-.7*o.a;
  #endif
  c=broken(vec4(c,1.))?uMist*.6:max(c,vec3(0.));
  gl_FragColor=vec4(SHOW(c),own.a);
}`

const shrink = `
varying vec2 vUV;
uniform sampler2D plate;
uniform vec2 px;
uniform float uThreshold;
void main(){
  vec3 s=vec3(0.);
  float total=0.;
  for(int i=-1;i<=1;i+=2)for(int j=-1;j<=1;j+=2){
    vec3 c=texture2D(plate,vUV+vec2(float(i),float(j))*px).rgb;
    // One glittering wave must not flare up the whole lake.
    float peak=max(c.r,max(c.g,c.b));
    float w=1./(1.+peak);
    if(uThreshold>0.)c*=smoothstep(uThreshold,uThreshold*2.1,peak);
    s+=min(c,vec3(9.))*w;
    total+=w;
  }
  gl_FragColor=vec4(s/total,1.);
}`
const grow = `
varying vec2 vUV;
uniform sampler2D plate,uFine;
uniform vec2 px;
void main(){
  vec3 s=texture2D(plate,vUV).rgb*4.;
  for(int i=-1;i<=1;i+=2){
    s+=texture2D(plate,vUV+vec2(float(i),0.)*px).rgb*2.+texture2D(plate,vUV+vec2(0.,float(i))*px).rgb*2.;
    s+=texture2D(plate,vUV+vec2(float(i),float(i))*px).rgb+texture2D(plate,vUV+vec2(float(i),-float(i))*px).rgb;
  }
  gl_FragColor=vec4(texture2D(uFine,vUV).rgb+s/16.*.92,1.);
}`

// The eye settles slowly: a quiet measure of the light of the picture,
// weighted to the middle, eases the exposure by at most half a stop.
const meter = `
${finite}
varying vec2 vUV;
uniform sampler2D plate,uLast;
uniform float uRate,uNight;
void main(){
  float sum=0.,total=0.;
  for(int j=0;j<5;j++)for(int i=0;i<7;i++){
    vec2 uv=vec2((float(i)+.5)/7.,(float(j)+.5)/5.);
    float w=1.2-length(uv-.5);
    float l=dot(texture2D(plate,uv).rgb,vec3(.21,.72,.07));
    sum+=log(max(l,.002))*w;
    total+=w;
  }
  float key=exp(sum/total);
  float want=mix(clamp(pow(.3/max(key,.01),.4),.72,1.36),1.,uNight*.7);
  float last=texture2D(uLast,vec2(.5)).r;
  float now=mix(last>.5?last:want,want,uRate);
  // It remembers itself for ever, so it must never remember nonsense.
  gl_FragColor=vec4(broken(vec4(now))?1.:clamp(now,.6,1.5),0.,0.,1.);
}`

const dabs = `
#ifdef BRUSH
// Four overlapping dabs. The calmest one wins, so leaves and shingles
// merge into strokes while every outline stays crisp.
vec3 paint(vec2 uv,vec3 own){
  vec3 result=vec3(0.);
  float total=0.;
  for(int k=0;k<4;k++){
    vec2 s=vec2(k<2?-1.:1.,(k==0||k==2)?-1.:1.);
    vec3 mean=vec3(0.),square=vec3(0.);
    for(int i=0;i<=BRUSH;i++)for(int j=0;j<=BRUSH;j++){
      vec3 c=min(texture2D(plate,uv+s*vec2(float(i),float(j))*px).rgb,vec3(4.));
      mean+=c;square+=c*c;
    }
    const float n=1./float((BRUSH+1)*(BRUSH+1));
    mean*=n;
    vec3 v=abs(square*n-mean*mean);
    float w=1./(.00004+pow(dot(v,vec3(1.))/(.02+dot(mean,mean)),2.)*28.);
    result+=mean*w;total+=w;
  }
  return result/total;
}
#endif`
const strokes = `
${depthTools}
uniform sampler2D plate;
uniform vec2 px;
uniform float uBrush;
${packing}
${dabs}
void main(){
  float d=metres(texture2D(zMap,vUV).r);
  vec4 c=texture2D(plate,vUV);
  float strength=uBrush*mix(.12,1.,smoothstep(4.5,26.,d));
  gl_FragColor=vec4(pack(mix(c.rgb,paint(vUV,c.rgb),strength)),c.a);
}`

const finish = `
${depthTools}
uniform sampler2D plate,uGlow,uSoft,uAdapt;
uniform vec2 px;
uniform float lens,uExposure,uBrush,uNight,uTime;
uniform vec3 uShadows,uLights;
// A filmic curve with a straight middle. Colours of the paint stay true,
// the sun on limewash rolls off gently and dark corners keep their depth.
vec3 film(vec3 x){
  const float a=1.02,m=.24,l=.36,c=1.09;
  float l0=(1.-m)*l/a;
  float S0=m+l0,S1=m+a*l0,C2=a/(1.-S1);
  vec3 w0=1.-smoothstep(vec3(0.),vec3(m),x),w2=step(vec3(S0),x),w1=1.-w0-w2;
  vec3 toe=m*pow(max(x,vec3(0.))/m,vec3(c)),mid=m+a*(x-m),shoulder=1.-(1.-S1)*exp(-C2*(x-S0));
  return toe*w0+mid*w1+shoulder*w2;
}
${dabs}
${packing}
void main(){
  float d=metres(texture2D(zMap,vUV).r);
  vec3 c=texture2D(plate,vUV).rgb;
  #ifdef BRUSH
  // The brush steps back near the eye, where grain, cracks and straw must
  // stay legible, and paints freely over the distant roofs.
  c=mix(c,paint(vUV,c),uBrush*mix(.12,1.,smoothstep(4.5,26.,d)));
  #endif
  #ifdef CRISP
  // Gathering softens a little. Give the edges back, but no halos.
  vec3 n=texture2D(plate,vUV+vec2(0.,px.y)).rgb,s=texture2D(plate,vUV-vec2(0.,px.y)).rgb,
    e=texture2D(plate,vUV+vec2(px.x,0.)).rgb,w=texture2D(plate,vUV-vec2(px.x,0.)).rgb;
  vec3 low=min(c,min(min(n,s),min(e,w))),high=max(c,max(max(n,s),max(e,w)));
  c=unpack(clamp(c+(c*4.-n-s-e-w)*CRISP,low,high));
  #endif
  #ifdef GLOW
  float blur=clamp(smoothstep(lens*1.25,lens*2.5,d)*.72+smoothstep(lens*.3,lens*.7,lens-d)*.9,0.,.85);
  c=mix(c,texture2D(uSoft,vUV).rgb,blur*blur);
  vec3 glow=texture2D(uGlow,vUV).rgb;
  c+=glow*(.052+.062*uNight);
  #endif
  c*=uExposure;
  #ifdef ADAPT
  c*=texture2D(uAdapt,vec2(.5)).r;
  #endif
  float luma=dot(c,vec3(.21,.72,.07));
  c=mix(vec3(luma),c,1.09);
  // One palette for the whole picture: acid greens settle towards sage and
  // olive, so the warm clay and oak carry the colour of the town.
  float acid=clamp((c.g-max(c.r,c.b))/(c.g+.02)*2.4,0.,1.);
  c=mix(c,mix(vec3(luma)*vec3(1.07,1.,.78),c,.74),acid*.55)*(1.-.05*acid*smoothstep(.3,.8,luma));
  c=mix(c*uShadows,c*uLights,smoothstep(.02,.55,luma));
  c=film(max(c,vec3(0.)));
  c*=1.045-.33*dot(vUV-.5,vUV-.5);
  // The faint tooth of primed canvas also hides banding in the night sky.
  float tooth=grainAt(gl_FragCoord.xy+fract(uTime)*61.)-.5;
  c=sRGBTransferOETF(vec4(max(c,vec3(0.)),1.)).rgb;
  gl_FragColor=vec4(c+tooth*.011,1.);
}`
const blit = `
varying vec2 vUV;
uniform sampler2D plate;
uniform sampler2D zMap;
void main(){
  gl_FragColor=texture2D(plate,vUV);
  gl_FragDepth=texture2D(zMap,vUV).r;
}`

type Uniforms = Record<string, T.IUniform>
const half = (n: number) => Math.max(1, Math.ceil(n / 2))
const target = (depth = false, type: T.TextureDataType = T.HalfFloatType) => {
  const t = new T.WebGLRenderTarget(1, 1, {
    type,
    depthBuffer: depth,
    ...(depth ? { depthTexture: new T.DepthTexture(1, 1, T.UnsignedIntType) } : {}),
  })
  t.texture.generateMipmaps = false
  return t
}

export class Composite {
  private readonly base = target(true)
  private readonly stage = target(true)
  private readonly haze = [target(false, T.UnsignedByteType), target(false, T.UnsignedByteType)]
  private readonly shallow = target(true, T.UnsignedByteType)
  private readonly lit = target()
  private readonly brushed = target()
  private readonly gathered = [target(), target()]
  private readonly gauged = new T.WebGLRenderTarget(1, 1, {
    count: 2,
    type: T.HalfFloatType,
    depthBuffer: false,
    minFilter: T.NearestFilter,
    magFilter: T.NearestFilter,
  })
  private turn = 0
  private phase = 0
  private fresh = true
  private readonly before = new T.Matrix4()
  private readonly current = new T.Matrix4()
  private readonly past = new T.Matrix4()
  private readonly shift = new T.Vector2()
  /** Side of the drawn picture as a part of the screen's. */
  scale = 1
  private readonly down = Array.from({ length: 5 }, () => target())
  private readonly up = Array.from({ length: 4 }, () => target())
  private readonly eye = [target(), target()]
  private flip = 0
  private settled = 0
  private readonly last = new T.Vector3(Infinity, 0, 0)
  /** Depth of the occluders alone, and the marked soldiers. See outline.ts. */
  private readonly solid = target(true, T.UnsignedByteType)
  private readonly mask = new T.WebGLRenderTarget(1, 1, {
    type: T.HalfFloatType,
    depthBuffer: true,
    // Exact distances: a blend with the empty background would bring a
    // figure right up to the eye.
    minFilter: T.NearestFilter,
    magFilter: T.NearestFilter,
  })
  // Leaves are cards, seen from both sides.
  private readonly blank = new T.MeshBasicMaterial({ colorWrite: false, side: T.DoubleSide })
  private readonly clearing = new T.Color()
  private readonly inks = [new T.Color(0x8ccaff), new T.Color(0xff9c84)]
  private readonly reach = [new T.Vector2(1, 0), new T.Vector2(0.5, 0)]
  private solidKey = ''
  private readonly ink = new InkWindow()
  private masked = false
  private fineMask = true
  /** Marked soldiers in this frame, counted by the people. None: no extra pass. */
  marks = 0
  private readonly quad: T.Mesh<T.PlaneGeometry, T.ShaderMaterial>
  private readonly lens = new T.Camera()
  private readonly passes = new Map<string, T.ShaderMaterial>()
  private readonly scene = new T.Scene()
  private readonly shared: Uniforms
  private key = ''
  private readonly resolution = new T.Vector2()
  readonly software: boolean
  /** Gather over time. Off for software rendering, whose land stands still. */
  readonly temporal: boolean
  /** Of the picture before it is gathered. */
  get height() {
    return this.base.height
  }
  constructor(
    private r: T.WebGLRenderer,
    private air: Air
  ) {
    const gl = r.getContext()
    let device = gl.getParameter(gl.RENDERER) as string
    if (/^(WebKit WebGL|WebGL)$/i.test(device)) {
      const extension = gl.getExtension('WEBGL_debug_renderer_info')
      if (extension) device = gl.getParameter(extension.UNMASKED_RENDERER_WEBGL)
    }
    this.software = /swiftshader|llvmpipe|softpipe|software/i.test(device)
    this.temporal = !this.software
    gl.getExtension('EXT_color_buffer_float')
    gl.getExtension('EXT_color_buffer_half_float')
    this.shared = {
      zMap: { value: null },
      range: { value: new T.Vector2() },
      uUnproject: { value: new T.Matrix4() },
      uEye: { value: new T.Vector3() },
      ...air.uniforms,
    }
    this.quad = new T.Mesh(new T.PlaneGeometry(2, 2))
    this.quad.frustumCulled = false
    this.scene.add(this.quad)
    r.autoClear = false
    this.shell.matrixWorldAutoUpdate = false
  }
  private pass(name: string, fragmentShader: string, defines: Record<string, number | string>, uniforms: Uniforms) {
    const key = name + JSON.stringify(defines)
    let m = this.passes.get(key)
    if (!m) {
      const copy = name === 'copy' || name === 'sink'
      m = new T.ShaderMaterial({
        vertexShader,
        fragmentShader,
        defines,
        glslVersion: name === 'gauge' ? T.GLSL3 : null,
        depthTest: copy,
        depthWrite: copy,
        depthFunc: copy ? T.AlwaysDepth : T.LessEqualDepth,
        uniforms: { ...this.shared, ...Object.fromEntries(Object.keys(uniforms).map(k => [k, { value: null }])) },
      })
      this.passes.set(key, m)
    }
    for (const k in uniforms) m.uniforms[k].value = uniforms[k].value
    return m
  }
  private paint(material: T.ShaderMaterial, into: T.WebGLRenderTarget | null) {
    this.quad.material = material
    this.r.setRenderTarget(into)
    // Every pixel is new. Chips that work in tiles need not read the old ones.
    if (into) {
      const gl = this.r.getContext() as WebGL2RenderingContext
      const all: number[] = into.textures.map((_, i) => gl.COLOR_ATTACHMENT0 + i)
      if (material.depthWrite) all.push(gl.DEPTH_ATTACHMENT)
      gl.invalidateFramebuffer(gl.FRAMEBUFFER, all)
    }
    this.r.render(this.scene, this.lens)
  }
  invalidate() {
    this.key = ''
    this.solidKey = ''
  }
  /** Forget the past: another place, another size, a new context. */
  forget() {
    this.fresh = true
  }
  animated(look: Detail) {
    return !this.software || look.flora === 3 || look.shade === 3
  }
  /** Only houses, walls, rocks and trees, at half size, whenever the view
   * changes. Grass, bushes and fences hide nobody. */
  private occluders(scene: T.Scene, camera: T.PerspectiveCamera, key: string, width: number, height: number) {
    if (this.solidKey === key) return
    this.solidKey = key
    this.solid.setSize(half(width), half(height))
    const sky = scene.background,
      override = scene.overrideMaterial
    scene.background = null
    scene.overrideMaterial = this.blank
    camera.layers.set(occluderLayer)
    this.r.setRenderTarget(this.solid)
    this.r.clear()
    this.ink.narrow(scene, camera)
    try {
      this.r.render(scene, camera)
    } finally {
      this.ink.restore()
    }
    scene.overrideMaterial = override
    scene.background = sky
    camera.layers.enableAll()
    inkShared.uSolid.value = this.solid.depthTexture
  }
  /** Paint for the depth of the houses, drawn before anything else. */
  first?: T.Material
  /** The group of everything built, the only one with such houses. */
  bodies?: T.Object3D
  /** The woods, and the paint for the depth of their leaves. */
  crowns?: T.Object3D
  leaves?: T.Material
  private readonly shell = new T.Scene()
  private prime(scene: T.Scene, camera: T.PerspectiveCamera) {
    const { mask } = camera.layers
    // A stage of its own that borrows the houses, so that nothing else is visited.
    this.shell.children = this.bodies && scene.children.includes(this.bodies) ? [this.bodies] : scene.children
    this.shell.overrideMaterial = this.first!
    camera.layers.set(bodyLayer)
    this.r.render(this.shell, camera)
    if (this.crowns && this.leaves) {
      this.shell.children = [this.crowns]
      this.shell.overrideMaterial = this.leaves
      camera.layers.set(crownLayer)
      this.r.render(this.shell, camera)
    }
    camera.layers.mask = mask
  }
  private actors(scene: T.Scene, camera: T.PerspectiveCamera) {
    const sky = scene.background
    scene.background = null
    if (this.masked) {
      const r = this.r,
        into = r.getRenderTarget(),
        size = into ?? this.resolution,
        fine = this.fineMask
      this.mask.setSize(fine ? size.width : half(size.width), fine ? size.height : half(size.height))
      r.getClearColor(this.clearing)
      const alpha = r.getClearAlpha()
      r.setClearColor(0x000000, 0)
      r.setRenderTarget(this.mask)
      r.clear()
      camera.layers.set(2)
      r.render(scene, camera)
      r.setClearColor(this.clearing, alpha)
      r.setRenderTarget(into)
    }
    camera.layers.set(1)
    camera.layers.enable(actorLayer)
    this.r.render(scene, camera)
    scene.background = sky
    camera.layers.enableAll()
  }
  render(
    scene: T.Scene,
    camera: T.PerspectiveCamera,
    zoom: number,
    look: Detail,
    moving: boolean,
    sun: T.DirectionalLight
  ) {
    const r = this.r
    r.getDrawingBufferSize(this.resolution)
    const live = this.animated(look)
    const factor = moving && this.software ? 0.49 : this.temporal ? this.scale : 1
    const width = Math.round(this.resolution.x * factor),
      height = Math.round(this.resolution.y * factor)
    const key = [
      camera.matrixWorld.elements.join(),
      width,
      height,
      look.shade,
      look.clarity,
      camera.fov,
      camera.aspect,
    ].join(':')
    if (this.temporal) this.nudge(camera, width, height, zoom)
    this.masked = this.marks > 0 && this.ink.fit(scene, camera, width, height)
    this.fineMask = look.clarity > 0 && !(moving && this.software)
    if (this.masked) {
      inkShared.range.value.set(camera.near, camera.far)
      this.occluders(scene, camera, key + this.ink.key, width, height)
    }
    if (live || this.key !== key) {
      this.key = key
      const count = width * height
      const allow = !this.temporal && look.clarity >= 2 && count <= 2200000
      const samples = !moving && allow ? Math.min(r.capabilities.maxSamples, 4) : 0
      if (this.base.samples !== samples) {
        this.base.dispose()
        this.base.samples = samples
      }
      this.base.setSize(width, height)
      camera.layers.set(0)
      camera.layers.enable(eyeLayer)
      r.setRenderTarget(this.base)
      // Three clears once more for a background, and with it the first depth.
      const sky = scene.background as T.Color
      r.getClearColor(this.clearing)
      const alpha = r.getClearAlpha()
      r.setClearColor(sky, 1)
      r.clear()
      r.setClearColor(this.clearing, alpha)
      scene.background = null
      if (this.first && !this.software) this.prime(scene, camera)
      r.render(scene, camera)
      scene.background = sky
      if (live) this.actors(scene, camera)
    }
    let plate = this.base
    if (!live) {
      // The land rests. Moving people still pass behind towers and in
      // front of trees, on a copy of its colour and depth.
      this.stage.setSize(width, height)
      this.paint(
        this.pass('copy', blit, {}, { plate: { value: this.base.texture }, zMap: { value: this.base.depthTexture } }),
        this.stage
      )
      this.actors(scene, camera)
      plate = this.stage
    }
    this.develop(plate, camera, zoom, look, moving, sun)
    if (this.temporal) {
      camera.projectionMatrix.copy(this.steady)
      camera.projectionMatrixInverse.copy(this.steady).invert()
    }
  }
  private readonly steady = new T.Matrix4()
  private readonly stand = new T.Vector3()
  /** Move the picture by a part of a pixel and remember where it was. */
  private nudge(camera: T.PerspectiveCamera, width: number, height: number, zoom: number) {
    if (this.stand.distanceTo(camera.position) > 0.3 * Math.max(4, zoom)) this.fresh = true
    this.stand.copy(camera.position)
    const steps = Math.ceil(Math.min(32, 8 / this.scale ** 2))
    const i = (this.phase = (this.phase + 1) % (steps * 64))
    this.shift.set(halton((i % steps) + 1, 2) - 0.5, halton((i % steps) + 1, 3) - 0.5)
    this.steady.copy(camera.projectionMatrix)
    this.current.multiplyMatrices(camera.projectionMatrix, camera.matrixWorldInverse)
    const e = camera.projectionMatrix.elements
    // Sample k of the small picture then shows the scene at k - shift.
    e[8] -= (2 * this.shift.x) / width
    e[9] -= (2 * this.shift.y) / height
    camera.projectionMatrixInverse.copy(camera.projectionMatrix).invert()
  }
  private develop(
    plate: T.WebGLRenderTarget,
    camera: T.PerspectiveCamera,
    zoom: number,
    look: Detail,
    moving: boolean,
    sun: T.DirectionalLight
  ) {
    const { width, height } = plate
    const u = this.shared
    const zMap = { value: plate.depthTexture }
    u.range.value.set(camera.near, camera.far)
    u.uUnproject.value.multiplyMatrices(camera.matrixWorld, camera.projectionMatrixInverse)
    u.uEye.value.copy(camera.position)
    const texel = (t: { width: number; height: number }) => ({ value: new T.Vector2(1 / t.width, 1 / t.height) })
    const quick = this.software && moving
    const level = quick ? 0 : look.shade
    const hazy = level > 0
    if (hazy) {
      this.shallow.setSize(half(width), half(height))
      this.paint(this.pass('sink', sink, {}, { zMap }), this.shallow)
      const zMap2 = { value: this.shallow.depthTexture }
      for (const t of this.haze) t.setSize(half(width), half(height))
      const defines: Record<string, number> = { TAPS: (this.temporal ? [0, 5, 6, 8] : [0, 7, 11, 16])[level] }
      const map = sun.shadow?.map?.depthTexture
      const beams = level > 1 && map?.compareFunction === T.LessEqualCompare
      if (beams) defines.BEAMS = this.temporal ? (level > 2 ? 7 : 5) : level > 2 ? 18 : 10
      this.paint(
        this.pass('haze', haze, defines, {
          zMap: zMap2,
          px: texel(this.haze[0]),
          uFocal: { value: camera.projectionMatrix.elements[5] * 0.5 },
          uSlope: {
            value: new T.Vector2(1 / camera.projectionMatrix.elements[0], 1 / camera.projectionMatrix.elements[5]),
          },
          uView: { value: camera.matrixWorld },
          uPhase: { value: this.temporal ? (this.phase % 32) * 5.588238 : 0 },
          ...(beams ? { uShadow: { value: map }, uShadowMatrix: { value: sun.shadow!.matrix } } : {}),
        }),
        this.haze[0]
      )
      for (const i of [0, 1])
        this.paint(
          this.pass(
            'soften',
            soften,
            {},
            {
              zMap: zMap2,
              plate: { value: this.haze[i].texture },
              px: texel(this.haze[0]),
              uAxis: { value: new T.Vector2(1 - i, i) },
            }
          ),
          this.haze[1 - i]
        )
    }
    // Strokes follow the size of the picture, not that of the pixels.
    const wide = height > 1500 && look.clarity === 3 ? 3 : 2
    // Without strokes and without glow the light itself goes on packed.
    const glowing = !quick && look.clarity > 0
    const brush = quick ? 0 : this.temporal ? (glowing || look.shade ? 1 : 0) : look.shade < 2 ? 0 : wide
    this.lit.setSize(width, height)
    this.paint(
      this.pass(
        'light',
        lighten,
        {
          ...(hazy ? { HAZE: 1 } : {}),
          ...(this.temporal && !brush ? { PACKED: 1 } : {}),
          ...(quick ? {} : { SKYLARK: 1 }),
          ...(this.masked ? { OUTLINE: 1 } : {}),
        },
        {
          zMap,
          plate: { value: plate.texture },
          uHaze: { value: this.haze[0].texture },
          ...(this.masked
            ? {
                uMask: { value: this.mask.texture },
                uSolid: { value: this.solid.depthTexture },
                uInkBounds: { value: this.ink.uv },
                uMaskPx: texel(this.mask),
                uReach: { value: this.reach[this.fineMask ? 0 : 1] },
                uInkA: { value: this.inks[0] },
                uInkB: { value: this.inks[1] },
                uInkFade: { value: 1 - 0.35 * Math.min(1, Math.max(0, (zoom - 30) / 60)) },
              }
            : {}),
        }
      ),
      this.lit
    )
    let picture = this.lit
    if (this.temporal) picture = this.collect(zMap, brush)
    if (glowing) {
      let source = this.lit as T.WebGLRenderTarget,
        w = width,
        h = height
      for (let i = 0; i < 5; i++) {
        this.down[i].setSize((w = half(w)), (h = half(h)))
        this.paint(
          this.pass(
            'shrink' + (i === 1),
            shrink,
            {},
            {
              plate: { value: source.texture },
              px: texel(source),
              uThreshold: { value: i === 1 ? this.air.threshold : 0 },
            }
          ),
          this.down[i]
        )
        source = this.down[i]
      }
      for (let i = 3; i > 0; i--) {
        this.up[i].setSize(this.down[i].width, this.down[i].height)
        this.paint(
          this.pass(
            'grow',
            grow,
            {},
            {
              plate: { value: source.texture },
              uFine: { value: this.down[i].texture },
              px: texel(source),
            }
          ),
          this.up[i]
        )
        source = this.up[i]
      }
    }
    // Measure the light of the picture and let the eye follow, calmly. A
    // jump of the camera to another place settles at once.
    const adapt = glowing && look.shade >= 2
    if (adapt) {
      const now = performance.now()
      const leap = this.last.distanceTo(camera.position) > 0.3 * Math.max(4, zoom)
      const dt = Math.min(0.25, (now - this.settled) / 1000)
      this.settled = now
      this.last.copy(camera.position)
      const from = this.eye[this.flip]
      this.flip = 1 - this.flip
      for (const t of this.eye) t.setSize(1, 1)
      this.paint(
        this.pass(
          'meter',
          meter,
          {},
          {
            plate: { value: this.down[0].texture },
            uLast: { value: from.texture },
            uRate: { value: leap ? 1 : 1 - Math.exp(-Math.max(0, dt) * 0.9) },
          }
        ),
        this.eye[this.flip]
      )
    }
    this.paint(
      this.pass(
        'finish',
        finish,
        {
          ...(this.temporal ? { CRISP: '.11' } : brush ? { BRUSH: brush } : {}),
          ...(glowing ? { GLOW: 1 } : {}),
          ...(adapt ? { ADAPT: 1 } : {}),
        },
        {
          zMap,
          plate: { value: picture.texture },
          uGlow: { value: this.up[1].texture },
          uAdapt: { value: this.eye[this.flip].texture },
          uSoft: { value: this.down[0].texture },
          px: texel(picture),
          lens: { value: zoom },
        }
      ),
      null
    )
  }
  /** Brush the small picture and add it to the large one. */
  private collect(zMap: T.IUniform, brush: number) {
    let plate = this.lit
    const { width, height } = plate
    const texel = { value: new T.Vector2(1 / width, 1 / height) }
    if (brush) {
      this.brushed.setSize(width, height)
      const source = { zMap, plate: { value: plate.texture }, px: texel }
      this.paint(this.pass('brush', strokes, { BRUSH: 1 }, source), this.brushed)
      plate = this.brushed
    }
    const { x, y } = this.resolution
    const from = this.gathered[this.turn]
    this.turn = 1 - this.turn
    const into = this.gathered[this.turn]
    if (into.width !== x || into.height !== y) into.setSize(x, y)
    const fresh = this.fresh || from.width !== x || from.height !== y
    this.fresh = false
    this.past.multiplyMatrices(this.before, this.shared.uUnproject.value as T.Matrix4)
    this.before.copy(this.current)
    const grid = { value: new T.Vector4(width, height, 1 / width, 1 / height) },
      shift = { value: this.shift },
      source = { value: plate.texture }
    this.gauged.setSize(width, height)
    this.paint(
      this.pass('gauge', gauge, {}, { zMap, plate: source, uGrid: grid, uShift: shift, uPast: { value: this.past } }),
      this.gauged
    )
    this.paint(
      this.pass(
        'gather',
        gather,
        {},
        {
          plate: source,
          uMiddle: { value: this.gauged.textures[0] },
          uSpread: { value: this.gauged.textures[1] },
          uHistory: { value: from.texture },
          uGrid: grid,
          uScreen: { value: new T.Vector4(x, y, 1 / x, 1 / y) },
          uShift: shift,
          uFresh: { value: Number(fresh) },
          uKeep: { value: 18 },
        }
      ),
      into
    )
    return into
  }
  dispose() {
    this.quad.geometry.dispose()
    for (const m of this.passes.values()) m.dispose()
    for (const t of [
      this.base,
      this.stage,
      this.lit,
      this.shallow,
      this.brushed,
      ...this.gathered,
      this.gauged,
      this.solid,
      this.mask,
      ...this.haze,
      ...this.down,
      ...this.up,
      ...this.eye,
    ]) {
      t.depthTexture?.dispose()
      t.dispose()
    }
    this.blank.dispose()
    this.first?.dispose()
  }
}
