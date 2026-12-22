import * as T from 'three'
import { clamp, mix } from '../state'
import { Random, smooth } from './random'
import type { Air } from './air'
import { gustField, type Climate } from './climate'
import type { Roofline } from './roofline'

/** What drifts through the valley: rain with its splashes, snow, leaves,
 * petals and straw, and on warm nights fireflies. Each is one batch of
 * quads that wraps around the point the camera looks at. Nothing is
 * allocated per frame; the wind moves all of them alike. */
const common = `
attribute vec4 seed;
uniform vec3 uCentre,uRoom,uDrift;
uniform float uTime,uSize;
uniform sampler2D uTop;
uniform mat4 uTopMatrix;
uniform vec3 uTopRange;
varying vec2 vCorner;
varying vec4 vTint;
${gustField}
#include <packing>
/** Height of the first roof, wall or ground below. */
float surface(vec2 xz){
  if(uTopRange.z<.5)return -99.;
  vec4 c=uTopMatrix*vec4(xz.x,0.,xz.y,1.);
  vec2 uv=c.xy*.5+.5;
  if(any(lessThan(uv,vec2(.002)))||any(greaterThan(uv,vec2(.998))))return -99.;
  return uTopRange.x-unpackRGBAToDepth(texture2D(uTop,uv))*uTopRange.y;
}
vec3 wrap(vec3 p){
  vec3 low=uCentre-uRoom*.5;
  return mod(p-low,uRoom)+low;
}
float rim(vec3 p){
  vec2 edge=smoothstep(vec2(0.),vec2(.1),.5-abs((p.xz-uCentre.xz)/uRoom.xz));
  return edge.x*edge.y;
}
mat3 spin(float a,float b){
  float c=cos(a),s=sin(a),d=cos(b),e=sin(b);
  return mat3(c,0.,-s,0.,1.,0.,s,0.,c)*mat3(1.,0.,0.,0.,d,e,0.,-e,d);
}
`
const vertex = {
  /** Streaks along their fall, long for heavy drops and short for drizzle. */
  rain: `
uniform vec3 uFall;
uniform float uHeavy;
void main(){
  vCorner=position.xy*2.;
  float pace=.8+.4*seed.w;
  vec3 p=wrap(seed.xyz*uRoom+uDrift*pace);
  p.xz+=uWind.xy*gustAt(p.xz)*uWind.z*1.6;
  vec4 eye=viewMatrix*vec4(p,1.);
  float big=mix(.55,1.25,seed.w*seed.w)*mix(.7,1.3,uHeavy);
  vTint=vec4(vec3(.85+.3*seed.w),rim(p)*smoothstep(.9,3.2,-eye.z)*step(surface(p.xz),p.y));
  vec3 v=mat3(viewMatrix)*normalize(uFall);
  vec2 fall=normalize(v.xy+vec2(0.,-1e-4));
  float stretch=length(v.xy);
  // Width in pixels rather than metres: near drops stay fine lines.
  float depth=-eye.z;
  eye.xy+=vec2(-fall.y,fall.x)*position.x*mix(.0011,.0021,uHeavy)*big*depth
         +fall*position.y*mix(.16,.62,uHeavy)*big*min(uSize,.25+depth*.05)*(.35+.65*stretch);
  gl_Position=projectionMatrix*eye;
}`,
  /** A crown of spray and a widening ring on whatever the drop hits. */
  splash: `
uniform float uHeavy,uRate;
void main(){
  float t=uTime*uRate+seed.w*9.;
  float k=floor(t),age=fract(t);
  vec2 h=fract(sin(vec2(dot(seed.xy+k*.0137,vec2(12.9898,78.233)),dot(seed.yz-k*.0291,vec2(39.346,11.135))))*43758.5453);
  vec3 p=vec3(uCentre.x+(h.x-.5)*uRoom.x*.8,0.,uCentre.z+(h.y-.5)*uRoom.z*.8);
  p.y=surface(p.xz)+.012;
  float crown=step(.5,seed.z);
  vec4 eye;
  float size=mix(.45,.9,uHeavy)*(.7+.5*seed.x)*clamp(uSize,.6,1.3);
  vCorner=position.xy*2.;
  if(crown>.5){
    eye=viewMatrix*vec4(p,1.);
    eye.xy+=vec2(position.x*.11,(position.y+.5)*.09*(1.-age*.4))*size;
  }else{
    eye=viewMatrix*vec4(p+vec3(position.x,0.,position.y)*.27*size*(.25+.75*age),1.);
  }
  vTint=vec4(age,crown,0.,step(-90.,p.y)*rim(p)*smoothstep(1.,3.,-eye.z));
  gl_Position=projectionMatrix*eye;
}`,
  /** Flakes tumble on their own small eddies and smear in a driving wind. */
  snow: `
uniform vec3 uFall;
uniform float uHeavy;
void main(){
  vCorner=position.xy*2.;
  float pace=.75+.5*seed.w,phase=seed.w*61.;
  vec3 p=wrap(seed.xyz*uRoom+uDrift*pace);
  float swing=.55*(1.-.6*uWind.z);
  p.x+=sin(uTime*(.7+seed.w)+phase)*swing;
  p.z+=cos(uTime*(.9+.6*seed.x)+phase*1.7)*swing;
  p.xz+=uWind.xy*gustAt(p.xz)*uWind.z*2.2;
  vec4 eye=viewMatrix*vec4(p,1.);
  vTint=vec4(1.,1.,1.,rim(p)*smoothstep(.8,2.6,-eye.z)*step(surface(p.xz),p.y));
  float r=(.022+.06*seed.w*seed.w*(.5+uHeavy))*min(uSize,.3+-eye.z*.045);
  vec3 v=mat3(viewMatrix)*uFall;
  vec2 along=normalize(v.xy+vec2(0.,-1e-4));
  float smear=1.+min(5.,length(v.xy)*.35);
  eye.xy+=vec2(-along.y,along.x)*position.x*r*2.+along*position.y*r*2.*smear;
  gl_Position=projectionMatrix*eye;
}`,
  /** Leaves, petals and straw spin as they ride the gusts. */
  leaf: `
uniform vec3 uColours[3];
uniform float uShape,uScale;
void main(){
  vCorner=position.xy*2.;
  float pace=.75+.5*seed.w,phase=seed.w*61.;
  vec3 p=wrap(seed.xyz*uRoom+uDrift*pace);
  float g=gustAt(p.xz);
  p.x+=sin(uTime*(.7+seed.w)+phase)*.62;
  p.z+=cos(uTime*(.9+.6*seed.x)+phase*1.7)*.62;
  p.xz+=uWind.xy*g*uWind.z*3.;
  p.y+=g*uWind.z*.8*sin(phase+uTime*.6);
  float straw=step(uShape,seed.z);
  vec2 size=mix(vec2(.1,.155),vec2(.03,.2),straw)*(.7+.6*seed.w)*uScale;
  vec3 q=spin(uTime*(1.1+seed.x)*(1.+2.*uWind.z)+phase,uTime*(1.6+seed.z*1.4)+phase*2.)*vec3(position.xy*size,0.);
  vec4 eye=viewMatrix*vec4(p+q*sqrt(uSize),1.);
  float pick=fract(seed.x*7.31+seed.z*3.7);
  vec3 c=pick<.4?uColours[0]:pick<.75?uColours[1]:uColours[2];
  vTint=vec4(c*(.82+.36*seed.y),rim(p)*smoothstep(.6+1.6*uSize,1.6+3.*uSize,-eye.z)*step(surface(p.xz)-.05,p.y));
  vCorner=vec2(position.x*2.,straw>.5?9.+position.y:position.y*2.);
  gl_Position=projectionMatrix*eye;
}`,
  /** Veils of dust or powder snow, torn off the ground in the gusts and
   * streaming low along the wind. Big and faint, so they read from afar. */
  dust: `
uniform float uLow;
void main(){
  vCorner=position.xy*2.;
  float pace=.7+.6*seed.w;
  vec3 p=wrap(seed.xyz*uRoom+uDrift*pace);
  float ground=surface(p.xz);
  if(ground<-90.)ground=uLow;
  float g=gustAt(p.xz);
  p.y=ground+(.12+1.9*seed.y*seed.y)*(.7+.3*uSize)+.6*g*seed.y;
  vec4 eye=viewMatrix*vec4(p,1.);
  vec3 v=mat3(viewMatrix)*vec3(uWind.x,0.,uWind.y);
  vec2 along=normalize(v.xy+vec2(1e-3,0.));
  float stretch=.35+.65*length(v.xy);
  float grow=sqrt(uSize);
  float len=(1.6+3.4*seed.x)*(.6+.6*g)*grow*stretch,tall=(.3+.45*seed.z)*grow;
  // Rise slightly towards the leading edge, like a blown veil.
  eye.xy+=along*position.x*len+vec2(-along.y,along.x)*(position.y+.25*position.x)*tall;
  float rise=smoothstep(.0,.3,seed.y)*.5+.5;
  vTint=vec4(seed.w,0.,0.,rim(p)*smoothstep(2.,7.,-eye.z)*smoothstep(.15,.8,g)*rise*step(ground-.5,p.y));
  gl_Position=projectionMatrix*eye;
}`,
  fireflies: `
uniform float uLow;
void main(){
  vCorner=position.xy*2.;
  float phase=seed.w*61.;
  vec3 p=wrap(seed.xyz*uRoom);
  p+=vec3(sin(uTime*.31+phase),.4*sin(uTime*.47+phase*2.),cos(uTime*.27+phase*3.))*1.3;
  vec4 eye=viewMatrix*vec4(p,1.);
  float beat=pow(max(0.,sin(uTime*(.8+seed.x)+phase)),3.);
  vTint=vec4(1.,1.,1.,rim(p)*smoothstep(1.2,3.5,-eye.z)*beat*step(p.y,uLow));
  eye.xy+=position.xy*.13*sqrt(uSize);
  gl_Position=projectionMatrix*eye;
}`,
}
const fragment = {
  rain: `
uniform vec3 uShine;
uniform float uStrength;
void main(){
  float a=vTint.a*uStrength*(1.-abs(vCorner.x))*(1.-vCorner.y*vCorner.y)*.62;
  if(a<.004)discard;
  gl_FragColor=vec4(uShine*vTint.rgb,a);
}`,
  splash: `
uniform vec3 uShine;
uniform float uStrength;
void main(){
  float age=vTint.x,a;
  if(vTint.y>.5){
    // Three droplets thrown up and out, falling back.
    vec2 c=vCorner;
    float d=1e3;
    for(int i=-1;i<=1;i++){
      float x=float(i)*.55*(.4+age);
      float y=-1.+2.2*age*(1.-age)*(1.+.5*abs(float(i)))*1.6;
      d=min(d,length((c-vec2(x,y))*vec2(1.,.8)));
    }
    a=(1.-smoothstep(.12,.3,d))*(1.-age)*step(age,.7);
  }else{
    float r=length(vCorner);
    a=(1.-smoothstep(.0,.16,abs(r-.8)))*(1.-age)*(1.-age);
  }
  a*=vTint.a*uStrength;
  if(a<.01)discard;
  gl_FragColor=vec4(uShine*1.1,a*.45);
}`,
  snow: `
uniform vec3 uShine;
uniform float uStrength;
void main(){
  float r=length(vCorner);
  float a=vTint.a*uStrength*.95*(1.-smoothstep(.35,1.,r));
  if(a<.004)discard;
  gl_FragColor=vec4(uShine,a);
}`,
  leaf: `
uniform vec3 uShine;
uniform float uStrength;
void main(){
  vec2 c=vCorner;
  vec3 col=vTint.rgb*uShine;
  if(c.y>7.){
    if(abs(c.x)>.9)discard;
  }else{
    if(abs(c.x)>1.-c.y*c.y)discard;
    col*=.8+.4*step(0.,c.x);
  }
  if(vTint.a*uStrength<.4)discard;
  gl_FragColor=vec4(col,1.);
}`,
  dust: `
uniform vec3 uShine;
uniform float uStrength;
void main(){
  vec2 c=vCorner;
  float body=(1.-c.x*c.x)*(1.-c.y*c.y);
  // Fine streaks along the wind.
  float streak=.55+.45*sin(c.y*7.+vTint.x*40.+c.x*1.3);
  float a=vTint.a*uStrength*body*body*streak;
  if(a<.004)discard;
  gl_FragColor=vec4(uShine,a);
}`,
  fireflies: `
uniform float uStrength;
void main(){
  float r=length(vCorner);
  float a=vTint.a*uStrength*(exp(-r*r*9.)+.22*max(0.,1.-r));
  if(a<.004)discard;
  gl_FragColor=vec4(3.4,2.7,.7,a);
}`,
}
type Kind = keyof typeof vertex

class Layer extends T.Mesh<T.InstancedBufferGeometry, T.ShaderMaterial> {
  /** Integrated movement, so a change of wind never makes anything jump. */
  readonly drift = new T.Vector3()
  constructor(
    readonly kind: Kind,
    readonly most: number,
    shared: Record<string, T.IUniform>,
    extra: Record<string, T.IUniform>,
    seed: number
  ) {
    const geometry = new T.InstancedBufferGeometry()
    const plane = new T.PlaneGeometry(1, 1)
    geometry.setIndex(plane.index)
    geometry.setAttribute('position', plane.attributes.position)
    const seeds = new Float32Array(most * 4),
      r = new Random(seed)
    for (let i = 0; i < seeds.length; i++) seeds[i] = r.n(0, 1)
    geometry.setAttribute('seed', new T.InstancedBufferAttribute(seeds, 4))
    geometry.instanceCount = 0
    const opaque = kind === 'leaf'
    super(
      geometry,
      new T.ShaderMaterial({
        vertexShader: common + vertex[kind],
        fragmentShader: 'varying vec2 vCorner;\nvarying vec4 vTint;\n' + fragment[kind],
        transparent: !opaque,
        depthWrite: opaque,
        side: T.DoubleSide,
        blending: kind === 'fireflies' ? T.AdditiveBlending : T.NormalBlending,
        uniforms: {
          ...shared,
          uDrift: { value: new T.Vector3() },
          uShine: { value: new T.Color() },
          uStrength: { value: 1 },
          ...extra,
        },
      })
    )
    this.material.uniforms.uDrift.value = this.drift
    this.frustumCulled = false
    this.renderOrder = 4
    this.layers.set(1)
    this.visible = false
  }
  show(count: number) {
    const n = Math.min(this.most, Math.floor(count))
    this.visible = n > 0
    this.geometry.instanceCount = n
    return this.visible
  }
  move(dt: number, x: number, y: number, z: number) {
    this.drift.x += x * dt
    this.drift.y += y * dt
    this.drift.z += z * dt
    // Keep float precision over a long evening.
    if (Math.abs(this.drift.x) + Math.abs(this.drift.y) + Math.abs(this.drift.z) > 6e4) this.drift.set(0, 0, 0)
  }
  get u() {
    return this.material.uniforms
  }
  dispose() {
    this.geometry.dispose()
    this.material.dispose()
  }
}

const autumn = [new T.Color(0xb8451c), new T.Color(0xd98a22), new T.Color(0xc9a83a)]
const blossom = [new T.Color(0xfff1f4), new T.Color(0xf6c9d6), new T.Color(0xfffbe8)]
const chaff = [new T.Color(0xa8925e), new T.Color(0x6e5638), new T.Color(0x8a7e4e)]
const torn = [new T.Color(0x5f7f2c), new T.Color(0xb09a5c), new T.Color(0x7c8a36)]
const dusty = new T.Color(0.7, 0.62, 0.5),
  powder = new T.Color(0.93, 0.96, 1)

export class Weather extends T.Group {
  private readonly shared = {
    uCentre: { value: new T.Vector3() },
    uRoom: { value: new T.Vector3(40, 18, 40) },
    uTime: { value: 0 },
    uSize: { value: 1 },
    uWind: { value: new T.Vector4() },
    uTop: { value: null as T.Texture | null },
    uTopMatrix: { value: new T.Matrix4() },
    uTopRange: { value: new T.Vector3() },
  }
  private readonly rain = new Layer(
    'rain',
    3400,
    this.shared,
    { uFall: { value: new T.Vector3(0, -1, 0) }, uHeavy: { value: 0 } },
    8121
  )
  private readonly splash = new Layer('splash', 900, this.shared, { uHeavy: { value: 0 }, uRate: { value: 2 } }, 5521)
  private readonly snow = new Layer(
    'snow',
    3200,
    this.shared,
    { uFall: { value: new T.Vector3(0, -1, 0) }, uHeavy: { value: 0 } },
    7741
  )
  private readonly leaves = new Layer(
    'leaf',
    420,
    this.shared,
    { uColours: { value: autumn }, uShape: { value: 1.1 }, uScale: { value: 1 } },
    3317
  )
  private readonly dust = new Layer('dust', 160, this.shared, { uLow: { value: 0 } }, 4421)
  private readonly fireflies = new Layer('fireflies', 260, this.shared, { uLow: { value: 0 } }, 9133)
  private last = -1
  constructor() {
    super()
    this.add(this.rain, this.splash, this.snow, this.leaves, this.dust, this.fireflies)
    this.layers.set(1)
  }
  /** Read the roofs and the ground below every drop. */
  roofs(top: Roofline) {
    const u = this.shared
    u.uTop.value = top.texture
    u.uTopMatrix.value = top.matrix
    u.uTopRange.value = top.range
  }
  /** Choose what falls from the climate, the season and the hour. */
  follow(at: T.Vector3, distance: number, t: number, night: number, level: number, air: Air, sky: Climate) {
    const dt = this.last < 0 ? 0 : clamp(t - this.last, 0, 0.25)
    this.last = t
    const u = this.shared
    const size = clamp(distance / 17, 0.55, 2.3)
    u.uTime.value = t
    u.uSize.value = size
    u.uRoom.value.set(27 * size, 13 * size, 27 * size)
    u.uCentre.value.copy(at).setY(at.y + 4.2 * size)
    u.uWind.value.copy(sky.breeze)
    const wx = sky.breeze.x,
      wz = sky.breeze.y,
      wind = sky.wind
    const share = [0, 0.35, 0.7, 1][level] ?? 1
    const shine = (c: T.Color, k: number) =>
      c
        .copy(air.sky)
        .multiplyScalar(air.ambient * k)
        .addScalar(sky.flash * 0.9)
    // Rain. Drizzle is fine, slow and dense, a cloudburst long and loud.
    const rain = sky.rain
    if (level > 0 && this.rain.show(this.rain.most * share * smooth(clamp(rain / 0.9)) * (1 - 0.3 * sky.heavy))) {
      const heavy = sky.heavy
      const fall = mix(7, 19, heavy),
        across = wind * mix(6, 13, heavy)
      this.rain.move(dt, wx * across, -fall, wz * across)
      this.rain.u.uFall.value.set(wx * across, -fall, wz * across)
      this.rain.u.uHeavy.value = heavy
      this.rain.u.uStrength.value = (0.5 + 0.5 * Math.min(1, rain)) * (1 - 0.2 * heavy)
      shine(this.rain.u.uShine.value, 0.62 + 0.08 * heavy)
    }
    if (level > 1 && this.splash.show(this.splash.most * share * rain * (0.35 + 0.65 * sky.heavy))) {
      this.splash.u.uHeavy.value = sky.heavy
      this.splash.u.uRate.value = 2.4
      this.splash.u.uStrength.value = 0.5 + 0.5 * rain
      shine(this.splash.u.uShine.value, 0.42)
    }
    this.splash.visible &&= !!u.uTop.value
    // Snow: big soft flakes in still air, a white smear in a blizzard.
    const snow = sky.snow
    if (level > 0 && this.snow.show(this.snow.most * share * smooth(clamp(snow / 0.8)))) {
      const fall = mix(0.9, 1.4, sky.heavy),
        across = wind * wind * 11 + wind * 1.5
      this.snow.move(dt, wx * across, -fall, wz * across)
      this.snow.u.uFall.value.set(wx * across, -fall, wz * across)
      this.snow.u.uHeavy.value = sky.heavy
      this.snow.u.uStrength.value = 0.55 + 0.45 * Math.min(1, snow)
      shine(this.snow.u.uShine.value, 0.5).multiplyScalar(mix(1.15, 0.6, night))
    }
    // Leaves let go in autumn and in every gust; a gale tears up green
    // leaves and straw, and lifts dust or powder snow off the ground.
    const gale = smooth(clamp((wind - 0.55) / 0.35))
    const leafy = sky.leafFall * (0.35 + 0.65 * wind)
    const dry = (1 - smooth(clamp(rain * 3))) * (1 - smooth(clamp(snow * 3)))
    const petals = sky.petals * dry
    const count = Math.max(leafy * 380, petals * 140, gale * 380 * (1 - 0.6 * smooth(clamp(sky.depth / 0.3))))
    if (level > 1 && this.leaves.show(count * (level > 2 ? 1 : 0.6))) {
      const l = this.leaves.u
      const blooming = petals * 140 > leafy * 380 && petals > gale
      l.uColours.value = blooming ? blossom : leafy > gale * 0.5 ? autumn : sky.season === 1 ? torn : chaff
      l.uShape.value = leafy > 0.01 && gale < 0.3 ? 1.1 : blooming ? 1.1 : 0.55
      l.uScale.value = blooming ? 0.55 : 1 + 0.35 * gale
      const across = 0.4 + wind * 4 + wind * wind * 6
      this.leaves.move(dt, wx * across, -mix(0.75, 0.3, wind), wz * across)
      shine(l.uShine.value, 0.42)
        .lerp(air.uniforms.uSunlight.value, 0.5)
        .multiplyScalar(mix(1.6, 0.5, night))
      l.uStrength.value = 1
    }
    const snowy = smooth(clamp((sky.depth - 0.15) / 0.3))
    const raised = gale * Math.max(snowy, (1 - smooth(clamp(sky.wet * 3))) * (1 - snowy))
    if (level > 0 && this.dust.show(this.dust.most * share * raised)) {
      const across = 3 + wind * 9
      this.dust.move(dt, wx * across, 0, wz * across)
      this.dust.u.uLow.value = at.y
      this.dust.u.uStrength.value = (0.3 + 0.1 * snowy) * Math.min(1, raised * 1.5)
      shine(this.dust.u.uShine.value, 0.75)
        .multiply(snowy > 0.5 ? powder : dusty)
        .lerp(air.uniforms.uSunlight.value, 0.2)
    }
    const warm = smooth(clamp((night - 0.35) / 0.3)) * (1 - smooth(clamp(rain * 4))) * (1 - wind)
    if (level > 1 && this.fireflies.show(sky.season === 1 && warm > 0.01 ? 260 : 0)) {
      this.fireflies.u.uStrength.value = warm
      this.fireflies.u.uLow.value = at.y + 1.5
    }
  }
  dispose() {
    for (const layer of [this.rain, this.splash, this.snow, this.leaves, this.dust, this.fireflies]) layer.dispose()
  }
}
