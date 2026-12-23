import * as T from 'three'
import { fleeting } from './temporal'
import { clamp } from '../state'
import { Random, smooth } from './random'
import type { Air } from './air'
import type { Climate } from './climate'

/** Dust, pollen and seed fluff hanging in the warm air of a dry day. They
 * light up against the sun and vanish in rain, snow and darkness. Only
 * shown close to the ground, where the eye can tell a mote from a pixel:
 * one batch of tiny quads around the point the camera looks at. */
const vertex = `
attribute vec4 seed;
uniform vec3 uCentre,uRoom,uDrift,uSun;
uniform float uTime;
varying vec2 vCorner;
varying float vLight;
void main(){
  vCorner=position.xy*2.;
  float phase=seed.w*61.;
  vec3 p=seed.xyz*uRoom+uDrift;
  p+=vec3(sin(uTime*.23+phase),.6*sin(uTime*.31+phase*1.7),cos(uTime*.19+phase*2.3))*.35;
  p=uCentre+mod(p-uCentre+uRoom*.5,uRoom)-uRoom*.5;
  vec4 eye=viewMatrix*vec4(p,1.);
  // Forward scattering: motes between the eye and the sun shine most.
  vec3 view=normalize(p-cameraPosition);
  float ahead=max(dot(view,uSun),0.);
  float edge=1.-smoothstep(.3,.5,max(abs(p.x-uCentre.x)/uRoom.x,abs(p.z-uCentre.z)/uRoom.z));
  vLight=(.25+2.2*pow(ahead,6.))*edge*smoothstep(.6,2.,-eye.z)*(.5+.5*sin(uTime*(.7+seed.x)+phase));
  float size=.012+.014*seed.y;
  gl_Position=projectionMatrix*(eye+vec4(position.xy*size,0.,0.));
}`
const fragment = `
uniform vec3 uSunlight;
uniform float uStrength;
varying vec2 vCorner;
varying float vLight;
void main(){
  float r=length(vCorner);
  float a=vLight*uStrength*exp(-r*r*5.);
  if(a<.003)discard;
  gl_FragColor=vec4(uSunlight*vec3(1.,.93,.8),a);
}`

export class Motes extends T.Mesh<T.InstancedBufferGeometry, T.ShaderMaterial> {
  private readonly drift = new T.Vector3()
  private last = -1
  constructor(private readonly most = 220) {
    const geometry = new T.InstancedBufferGeometry()
    const plane = new T.PlaneGeometry(1, 1)
    geometry.setIndex(plane.index)
    geometry.setAttribute('position', plane.attributes.position)
    const seeds = new Float32Array(most * 4),
      r = new Random(6133)
    for (let i = 0; i < seeds.length; i++) seeds[i] = r.n(0, 1)
    geometry.setAttribute('seed', new T.InstancedBufferAttribute(seeds, 4))
    geometry.instanceCount = 0
    super(
      geometry,
      new T.ShaderMaterial({
        vertexShader: vertex,
        fragmentShader: fragment,
        transparent: true,
        depthWrite: false,
        blending: T.AdditiveBlending,
        uniforms: {
          uCentre: { value: new T.Vector3() },
          uRoom: { value: new T.Vector3(8, 4, 8) },
          uDrift: { value: new T.Vector3() },
          uSun: { value: new T.Vector3(0, 1, 0) },
          uSunlight: { value: new T.Color() },
          uTime: { value: 0 },
          uStrength: { value: 0 },
        },
      })
    )
    fleeting(this.material)
    this.material.uniforms.uDrift.value = this.drift
    this.frustumCulled = false
    this.renderOrder = 4
    this.layers.set(1)
    this.visible = false
  }
  follow(at: T.Vector3, distance: number, t: number, night: number, level: number, air: Air, sky: Climate) {
    const dt = this.last < 0 ? 0 : clamp(t - this.last, 0, 0.25)
    this.last = t
    const dry = (1 - smooth(clamp(sky.rain * 4))) * (1 - smooth(clamp(sky.snow * 4))) * (1 - 0.7 * sky.cloud)
    const near = 1 - smooth(clamp((distance - 7) / 9))
    const day = 1 - smooth(clamp(night * 2.5))
    const strength = dry * near * day * (1 - 0.6 * sky.wind)
    this.visible = level > 1 && strength > 0.02
    if (!this.visible) return
    const u = this.material.uniforms
    const room = Math.max(5, distance * 0.9)
    this.geometry.instanceCount = Math.floor(this.most * (level > 2 ? 1 : 0.6))
    u.uTime.value = t
    u.uStrength.value = strength * 0.7
    u.uRoom.value.set(room, room * 0.45, room)
    u.uCentre.value.copy(at).setY(at.y + room * 0.2)
    u.uSun.value.copy(air.uniforms.uSun.value)
    u.uSunlight.value.copy(air.uniforms.uSunlight.value)
    const across = 0.15 + sky.wind * 1.2
    this.drift.x += sky.breeze.x * across * dt
    this.drift.y += 0.03 * dt
    this.drift.z += sky.breeze.y * across * dt
    if (Math.abs(this.drift.x) + Math.abs(this.drift.z) > 1e4) this.drift.set(0, 0, 0)
  }
  dispose() {
    this.geometry.dispose()
    this.material.dispose()
  }
}
