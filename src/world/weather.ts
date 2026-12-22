import * as T from 'three'
import { clamp, mix } from '../state'
import { Random, smooth } from './random'
import type { Air } from './air'

/** What drifts through the valley: rain, snow, falling leaves and, on warm
 * nights, fireflies. One batch of quads wraps around the camera's target. */
const vertexShader = `
attribute vec4 seed;
uniform vec3 uCentre,uRoom,uWind;
uniform float uTime,uKind,uSize;
varying vec2 vCorner;
varying vec4 vTint;
mat3 spin(float a,float b){
  float c=cos(a),s=sin(a),d=cos(b),e=sin(b);
  return mat3(c,0.,-s,0.,1.,0.,s,0.,c)*mat3(1.,0.,0.,0.,d,e,0.,-e,d);
}
void main(){
  vCorner=position.xy*2.;
  float pace=.75+.5*seed.w;
  vec3 p=seed.xyz*uRoom+uWind*uTime*pace;
  float phase=seed.w*61.;
  if(uKind>1.5&&uKind<3.5){
    float swing=uKind>2.5?.62:.23;
    p.x+=sin(uTime*(.7+seed.w)+phase)*swing;
    p.z+=cos(uTime*(.9+.6*seed.x)+phase*1.7)*swing;
  }
  if(uKind>3.5)p+=vec3(sin(uTime*.31+phase),.4*sin(uTime*.47+phase*2.),cos(uTime*.27+phase*3.))*1.3;
  vec3 low=uCentre-uRoom*.5;
  p=mod(p-low,uRoom)+low;
  vec3 edge=smoothstep(vec3(0.),vec3(.1),.5-abs((p-uCentre)/uRoom));
  float fade=edge.x*edge.z;
  vec4 eye=viewMatrix*vec4(p,1.);
  vTint=vec4(1.,1.,1.,fade*smoothstep(1.2,3.5,-eye.z));
  // Right before the eye a leaf would cover a whole house.
  float reach=clamp(-eye.z/11.,.2,1.);
  if(uKind<1.5){
    vec2 fall=normalize((mat3(viewMatrix)*normalize(uWind)).xy+vec2(0.,-1e-4));
    eye.xy+=vec2(-fall.y,fall.x)*position.x*.021*uSize+fall*position.y*(.5+.5*seed.w)*uSize;
  }else if(uKind<2.5){
    eye.xy+=position.xy*(.035+.045*seed.w*seed.w)*uSize*reach;
  }else if(uKind<3.5){
    vec3 q=spin(uTime*(1.1+seed.x)+phase,uTime*(1.6+seed.z*1.4)+phase*2.)*vec3(position.x*.1,position.y*.155,0.);
    eye=viewMatrix*vec4(p+q*(.7+.6*seed.w)*sqrt(uSize)*reach,1.);
    vTint.rgb=mix(mix(vec3(.62,.17,.03),vec3(.83,.42,.05),seed.w),vec3(.75,.6,.12),step(.66,seed.x));
  }else{
    float beat=pow(max(0.,sin(uTime*(.8+seed.x)+phase)),3.);
    vTint.a*=beat*step(p.y,uCentre.y+1.5);
    eye.xy+=position.xy*.13*sqrt(uSize);
  }
  gl_Position=projectionMatrix*eye;
}`
const fragmentShader = `
uniform float uKind,uStrength;
uniform vec3 uShine;
varying vec2 vCorner;
varying vec4 vTint;
void main(){
  float r=length(vCorner);
  float a=vTint.a*uStrength;
  vec3 c=vTint.rgb*uShine;
  if(uKind<1.5)a*=.3*(1.-abs(vCorner.x))*(1.-vCorner.y*vCorner.y);
  else if(uKind<2.5)a*=.92*(1.-smoothstep(.45,1.,r));
  else if(uKind<3.5){
    if(abs(vCorner.x)>1.-vCorner.y*vCorner.y||a<.4)discard;
    a=1.;
    c*=.8+.4*step(0.,vCorner.x);
  }else{
    a*=exp(-r*r*9.)+.22*max(0.,1.-r);
    c=vec3(3.4,2.7,.7);
  }
  if(a<.004)discard;
  gl_FragColor=vec4(c,a);
}`
const most = 2600

export class Weather extends T.Mesh<T.InstancedBufferGeometry, T.ShaderMaterial> {
  constructor() {
    const geometry = new T.InstancedBufferGeometry()
    const plane = new T.PlaneGeometry(1, 1)
    geometry.setIndex(plane.index)
    geometry.setAttribute('position', plane.attributes.position)
    const seeds = new Float32Array(most * 4),
      r = new Random(8121)
    for (let i = 0; i < seeds.length; i++) seeds[i] = r.n(0, 1)
    geometry.setAttribute('seed', new T.InstancedBufferAttribute(seeds, 4))
    super(
      geometry,
      new T.ShaderMaterial({
        vertexShader,
        fragmentShader,
        transparent: true,
        depthWrite: false,
        side: T.DoubleSide,
        uniforms: {
          uCentre: { value: new T.Vector3() },
          uRoom: { value: new T.Vector3(40, 18, 40) },
          uWind: { value: new T.Vector3() },
          uShine: { value: new T.Color() },
          uTime: { value: 0 },
          uKind: { value: 0 },
          uSize: { value: 1 },
          uStrength: { value: 1 },
        },
      })
    )
    this.frustumCulled = false
    this.renderOrder = 4
    this.layers.set(1)
  }
  /** Choose what falls from the season, the sky and the hour. */
  follow(at: T.Vector3, distance: number, t: number, season: number, night: number, level: number, air: Air) {
    const u = this.material.uniforms
    let kind = 0,
      count = 0,
      strength = 1
    if (level > 0 && air.rain > 0.02) {
      kind = season === 3 ? 2 : 1
      count = most * air.rain * [0, 0.35, 0.7, 1][level]
      strength = 0.35 + 0.65 * air.rain
    } else if (level > 1 && season === 2) {
      kind = 3
      count = 95 * (1 + air.cloud)
    } else if (level > 1 && season === 1 && night > 0.35) {
      kind = 4
      count = 260
      strength = smooth(clamp((night - 0.35) / 0.3))
    }
    this.visible = count >= 1
    if (!this.visible) return
    const size = clamp(distance / 17, 0.55, 2.3)
    this.geometry.instanceCount = Math.floor(count)
    u.uKind.value = kind
    u.uStrength.value = strength
    u.uTime.value = t
    u.uSize.value = size
    u.uRoom.value.set(27 * size, 13 * size, 27 * size)
    u.uCentre.value.copy(at).setY(at.y + 4.2 * size)
    const wind = [
      [0, 0, 0],
      [3.1, -17, 1.1],
      [0.85, -1.35, 0.3],
      [0.95, -0.72, 0.35],
      [0, 0, 0],
    ][kind]
    u.uWind.value.set(wind[0], wind[1], wind[2])
    const c = u.uShine.value as T.Color
    c.copy(air.sky).multiplyScalar(air.ambient * 0.42)
    if (kind === 3) c.lerp(air.uniforms.uSunlight.value, 0.5).multiplyScalar(mix(1.6, 0.5, night))
  }
  dispose() {
    this.geometry.dispose()
    this.material.dispose()
  }
}
