import * as T from 'three'
import type { Renderer } from '../gpu/renderer'
import { actorLayer, bodyLayer, crownLayer, eyeLayer, occluderLayer } from './visibility'
import { InkWindow } from './inkWindow'
import { line, shared as inkShared } from './outline'
import { skyDome, type Air } from './air'
import type { Detail } from './quality'
import { halton, packing } from './temporal'
import { finish, strokes } from './passes'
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
const target = (depth = false, type: T.TextureDataType | null = T.HalfFloatType) => {
  const t = new T.RenderTarget(1, 1, {
    ...(type === null ? { count: 0 } : { type }),
    depthBuffer: depth,
    ...(depth ? { depthTexture: new T.DepthTexture(1, 1) } : {}),
  })
  for (const own of t.textures) own.generateMipmaps = false
  return t
}

export class Composite {
  private readonly base = target(true)
  private readonly stage = target(true)
  private readonly haze = [target(false, T.UnsignedByteType), target(false, T.UnsignedByteType)]
  private readonly shallow = target(true, null)
  private readonly lit = target()
  /** The painted picture, and what the gathering has to know about it. */
  private readonly brushed = new T.RenderTarget(1, 1, {
    count: 3,
    type: T.HalfFloatType,
    depthBuffer: false,
    minFilter: T.NearestFilter,
    magFilter: T.NearestFilter,
  })
  private readonly gathered = [target(), target()]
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
  private readonly solid = target(true, null)
  private readonly mask = new T.RenderTarget(1, 1, {
    type: T.HalfFloatType,
    depthBuffer: true,
    // Exact distances: a blend with the empty background would bring a
    // figure right up to the eye.
    minFilter: T.NearestFilter,
    magFilter: T.NearestFilter,
  })
  // Leaves are cards, seen from both sides.
  private readonly blank = new T.MeshBasicMaterial({ colorWrite: false, side: T.DoubleSide })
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
    private r: Renderer,
    private air: Air
  ) {
    this.software = r.card.software
    this.temporal = !this.software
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
    this.shell.matrixWorldAutoUpdate = false
    for (const t of this.brushed.textures) t.generateMipmaps = false
    // Two of the three need ten bits a colour and no more. Fewer bytes
    // on the way to memory are what fast chips are waiting for.
    for (const t of this.brushed.textures.slice(0, 2)) t.userData.format = 'rgb10a2unorm'
  }
  private pass(name: string, fragmentShader: string, defines: Record<string, number | string>, uniforms: Uniforms) {
    const key = name + JSON.stringify(defines)
    let m = this.passes.get(key)
    if (!m) {
      const copy = name === 'copy' || name === 'sink'
      m = new T.ShaderMaterial({
        name,
        vertexShader,
        fragmentShader,
        defines,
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
  private paint(material: T.ShaderMaterial, into: T.RenderTarget | null) {
    this.quad.material = material
    const r = this.r
    r.label = material.name
    r.setRenderTarget(into)
    // Every pixel is new. Chips that work in tiles need not read the old ones.
    r.clear()
    r.render(this.scene, this.lens)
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
    const override = scene.overrideMaterial
    scene.overrideMaterial = this.blank
    camera.layers.set(occluderLayer)
    this.r.label = 'solid'
    this.r.setRenderTarget(this.solid)
    this.r.clear()
    this.ink.narrow(scene, camera)
    try {
      this.r.render(scene, camera)
    } finally {
      this.ink.restore()
    }
    scene.overrideMaterial = override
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
    // Chips that work in tiles find out by themselves what is hidden.
    if (!this.r.card.tiles) {
      this.shell.children = this.bodies && scene.children.includes(this.bodies) ? [this.bodies] : scene.children
      this.shell.overrideMaterial = this.first!
      camera.layers.set(bodyLayer)
      this.r.render(this.shell, camera)
    }
    if (this.crowns && this.leaves) {
      this.shell.children = [this.crowns]
      this.shell.overrideMaterial = this.leaves
      camera.layers.set(crownLayer)
      this.r.render(this.shell, camera)
    }
    camera.layers.mask = mask
  }
  /** The marked soldiers alone, before the picture itself, so that nothing
   * has to interrupt that. */
  private mark(scene: T.Scene, camera: T.PerspectiveCamera, width: number, height: number) {
    const { r, fineMask: fine } = this
    this.mask.setSize(fine ? width : half(width), fine ? height : half(height))
    r.label = 'mask'
    r.setRenderTarget(this.mask)
    r.clear()
    camera.layers.set(2)
    r.render(scene, camera)
    camera.layers.enableAll()
  }
  private actors(scene: T.Scene, camera: T.PerspectiveCamera) {
    camera.layers.set(1)
    camera.layers.enable(actorLayer)
    this.r.render(scene, camera)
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
    const { r } = this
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
      this.mark(scene, camera, width, height)
    }
    if (live || this.key !== key) {
      this.key = key
      this.base.setSize(width, height)
      camera.layers.set(0)
      camera.layers.enable(eyeLayer)
      r.setRenderTarget(this.base)
      r.label = 'scene'
      r.clear(scene.background as T.Color, 1)
      if (this.first && !this.software) this.prime(scene, camera)
      r.render(scene, camera)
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
    plate: T.RenderTarget,
    camera: T.PerspectiveCamera,
    zoom: number,
    look: Detail,
    moving: boolean,
    sun: T.DirectionalLight
  ) {
    const { r } = this,
      { width, height } = plate
    const u = this.shared
    const zMap = { value: plate.depthTexture }
    u.range.value.set(camera.near, camera.far)
    u.uUnproject.value.multiplyMatrices(camera.matrixWorld, camera.projectionMatrixInverse)
    u.uEye.value.copy(camera.position)
    this.grid.set(width, height, 1 / width, 1 / height)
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
      const beams = level > 1 && !!map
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
    const glowing = !quick && look.clarity > 0
    this.lit.setSize(width, height)
    this.paint(
      this.pass(
        'light',
        lighten,
        {
          ...(hazy ? { HAZE: 1 } : {}),
          // Without strokes the light itself goes on packed.
          ...(quick ? { PACKED: 1 } : {}),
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
    if (!quick) picture = this.brush(plate.depthTexture!)
    if (glowing) {
      let source = this.lit as T.RenderTarget,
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
    const { gathered, turn } = this,
      { x, y } = this.resolution,
      from = gathered[turn],
      into = gathered[1 - turn]
    let fresh = this.fresh
    if (this.temporal) {
      fresh ||= from.width !== x || from.height !== y
      into.setSize(x, y)
      this.turn = 1 - turn
      this.fresh = false
    }
    const grade = this.air.uniforms
    r.sweep(
      finish({ gather: this.temporal, glow: glowing, adapt }),
      null,
      [
        picture.texture,
        ...(this.temporal ? [this.brushed.textures[1], this.brushed.textures[2], from.texture] : []),
        ...(glowing ? [plate.depthTexture!, this.up[1].texture, this.down[0].texture] : []),
        ...(adapt ? [this.eye[this.flip].texture] : []),
      ],
      {
        uGrid: this.grid,
        uScreen: this.screen.set(x, y, 1 / x, 1 / y),
        uShadows: grade.uShadows.value,
        uLights: grade.uLights.value,
        uExposure: grade.uExposure.value,
        uNight: grade.uNight.value,
        uTime: grade.uTime.value,
        uShift: this.shift,
        uFresh: Number(fresh),
        uKeep: 18,
        range: u.range.value as T.Vector2,
        lens: zoom,
      },
      this.temporal ? into : undefined
    )
  }
  private readonly grid = new T.Vector4()
  private readonly screen = new T.Vector4()
  /** Paint the picture and measure it for the gathering. */
  private brush(depth: T.Texture) {
    const { width, height } = this.lit
    this.brushed.setSize(width, height)
    this.past.multiplyMatrices(this.before, this.shared.uUnproject.value as T.Matrix4)
    this.before.copy(this.current)
    this.r.sweep(strokes, this.brushed, [this.lit.texture, depth], {
      uPast: this.past,
      uGrid: this.grid,
      range: this.shared.range.value as T.Vector2,
      uShift: this.shift,
      uBrush: this.air.uniforms.uBrush.value,
    })
    return this.brushed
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
