import * as T from 'three'
import type { Point } from '../state'
import { Random } from './random'
import type { Stroke } from './climate'

const slots = 3,
  most = 120

/** A forked stroke from the cloud base to where the rules let it strike.
 * Each segment is a ribbon facing the lens: a white core in a violet glow.
 * The channel is built once per stroke into preallocated buffers. */
export class Lightning extends T.Mesh<T.InstancedBufferGeometry, T.ShaderMaterial> {
  private readonly from: T.InstancedBufferAttribute
  private readonly to: T.InstancedBufferAttribute
  private readonly shape: T.InstancedBufferAttribute
  private readonly seeds = new Float32Array(slots).fill(-1)
  private readonly light: number[] = Array(slots).fill(0)
  private readonly path: T.Vector3[] = Array.from({ length: 64 }, () => new T.Vector3())
  private readonly a = new T.Vector3()
  private readonly b = new T.Vector3()
  constructor() {
    const geometry = new T.InstancedBufferGeometry()
    const plane = new T.PlaneGeometry(1, 1)
    geometry.setIndex(plane.index)
    geometry.setAttribute('position', plane.attributes.position)
    const from = new T.InstancedBufferAttribute(new Float32Array(slots * most * 3), 3)
    const to = new T.InstancedBufferAttribute(new Float32Array(slots * most * 3), 3)
    // Width, brightness, and the slot of the stroke.
    const shape = new T.InstancedBufferAttribute(new Float32Array(slots * most * 3), 3)
    geometry.setAttribute('from', from)
    geometry.setAttribute('to', to)
    geometry.setAttribute('shape', shape)
    geometry.instanceCount = slots * most
    super(
      geometry,
      new T.ShaderMaterial({
        uniforms: { uLight: { value: [0, 0, 0] } },
        vertexShader: `
        attribute vec3 from,to,shape;
        uniform float uLight[${slots}];
        varying vec2 vCorner;
        varying float vLight;
        void main(){
          int slot=int(shape.z+.5);
          float light=slot==0?uLight[0]:slot==1?uLight[1]:uLight[2];
          vLight=light*shape.y;
          vCorner=position.xy*2.;
          vec4 a=viewMatrix*vec4(from,1.),b=viewMatrix*vec4(to,1.);
          vec4 eye;
          if(distance(from,to)<.001){
            eye=a;
            eye.xy+=position.xy*shape.x;
            vCorner*=3.;
          }else{
            vec2 d=normalize(b.xy-a.xy+vec2(1e-5,0.));
            eye=mix(a,b,position.y+.5);
            eye.xy+=vec2(-d.y,d.x)*position.x*shape.x*(1.+.004*-eye.z);
            vCorner.y=0.;
          }
          gl_Position=vLight<.003?vec4(2.,2.,2.,1.):projectionMatrix*eye;
        }`,
        fragmentShader: `
        varying vec2 vCorner;
        varying float vLight;
        void main(){
          float r=length(vCorner);
          float core=exp(-r*r*14.),glow=exp(-r*r*2.5);
          if(r>2.5)glow=exp(-r*r*.5)*.6;
          vec3 c=vec3(2.6,2.6,3.2)*core+vec3(.55,.5,1.15)*glow*.45;
          float a=(core+glow*.4)*vLight;
          if(a<.003)discard;
          gl_FragColor=vec4(c*vLight,1.);
        }`,
        transparent: true,
        depthWrite: false,
        blending: T.AdditiveBlending,
        side: T.DoubleSide,
      })
    )
    this.from = from
    this.to = to
    this.shape = shape
    this.frustumCulled = false
    this.renderOrder = 5
    this.layers.set(1)
    this.visible = false
  }
  /** Show the strokes the climate reports. `ground` gives the height at a point. */
  update(strokes: Stroke[], ground: (p: Point) => number, level: number) {
    let any = false
    for (let s = 0; s < slots; s++) this.light[s] = 0
    for (const stroke of strokes) {
      let slot = this.seeds.indexOf(stroke.seed)
      if (slot < 0) {
        slot = this.seeds.indexOf(-1)
        if (slot < 0) slot = strokes.indexOf(stroke) % slots
        this.seeds[slot] = stroke.seed
        this.build(slot, stroke, ground(stroke.at), level)
      }
      this.light[slot] = Math.max(this.light[slot], Math.pow(stroke.light, 0.75))
      any ||= stroke.light > 0.003
    }
    // Free the slots of strokes that have faded.
    for (let s = 0; s < slots; s++) if (!strokes.some(k => k.seed === this.seeds[s])) this.seeds[s] = -1
    const u = this.material.uniforms.uLight.value as number[]
    for (let s = 0; s < slots; s++) u[s] = this.light[s]
    this.visible = any
  }
  private build(slot: number, stroke: Stroke, y: number, level: number) {
    const r = new Random(Math.floor(stroke.seed * 1000) + 7)
    const base = slot * most
    let n = 0
    const put = (a: T.Vector3, b: T.Vector3, width: number, bright: number) => {
      if (n >= most) return
      const i = base + n++
      this.from.setXYZ(i, a.x, a.y, a.z)
      this.to.setXYZ(i, b.x, b.y, b.z)
      this.shape.setXYZ(i, width, bright, slot)
    }
    const [x, z] = stroke.at
    const height = 46
    // The main channel: a jagged walk whose drift is pulled back onto the
    // strike point, so it lands exactly where the rules said.
    const steps = level > 1 ? 40 : 22
    const top = this.a.set(x + r.n(-9, 9), y + height, z + r.n(-7, 7))
    let dx = 0,
      dz = 0
    const walk: number[] = []
    for (let i = 0; i <= steps; i++) {
      walk.push(dx, dz)
      dx += r.n(-1.6, 1.6)
      dz += r.n(-1.6, 1.6)
    }
    for (let i = 0; i <= steps; i++) {
      const f = i / steps
      const ex = walk[i * 2] - walk[steps * 2] * f,
        ez = walk[i * 2 + 1] - walk[steps * 2 + 1] * f
      this.path[i].set(
        top.x + (x - top.x) * f + ex,
        top.y + (y - top.y) * f + r.n(-0.3, 0.3),
        top.z + (z - top.z) * f + ez
      )
    }
    this.path[steps].set(x, y, z)
    for (let i = 0; i < steps; i++) put(this.path[i], this.path[i + 1], 0.95, 1)
    // Forks branch off the upper part and die away before the ground.
    const forks = level > 1 ? 6 : 3
    for (let k = 0; k < forks; k++) {
      const at = Math.floor(r.n(0.12, 0.78) * steps)
      const p = this.b.copy(this.path[at])
      const length = Math.floor(r.n(5, 13))
      const ax = r.n(-1, 1),
        az = r.n(-1, 1)
      const bright = r.n(0.3, 0.65)
      for (let j = 0; j < length && n < most - 2; j++) {
        const q = this.path[63].set(
          p.x + ax * 1.3 + r.n(-1.1, 1.1),
          p.y - r.n(0.6, 1.6),
          p.z + az * 1.3 + r.n(-1.1, 1.1)
        )
        const fade = 1 - j / length
        put(p, q, 0.6 * (0.45 + 0.55 * fade), bright * (0.4 + 0.6 * fade))
        p.copy(q)
      }
    }
    // The strike point glows for a moment.
    put(this.path[steps], this.path[steps], 1.5, 0.9)
    while (n < most) put(this.path[0], this.path[0], 0, 0)
    for (const a of [this.from, this.to, this.shape]) {
      a.addUpdateRange(base * 3, most * 3)
      a.needsUpdate = true
    }
  }
  dispose() {
    this.geometry.dispose()
    this.material.dispose()
  }
}
