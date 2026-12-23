import * as T from 'three'
import { fleeting } from './temporal'
import type { Point } from '../state'
import { Random } from './random'
import type { Stroke } from './climate'

const slots = 3,
  most = 170

/** A forked stroke from the cloud base down to the roof or ground where the
 * rules let it strike. Each segment is a ribbon facing the lens with a thin
 * white core; the bloom of the last pass spreads the glow. Ribbons never
 * get thinner than a pixel, they fade instead. The channel is built once
 * per stroke into preallocated buffers. */
export class Lightning extends T.Mesh<T.InstancedBufferGeometry, T.ShaderMaterial> {
  private readonly from: T.InstancedBufferAttribute
  private readonly to: T.InstancedBufferAttribute
  private readonly shape: T.InstancedBufferAttribute
  private readonly seeds = new Float32Array(slots).fill(-1)
  private readonly light: number[] = Array(slots).fill(0)
  private readonly path: T.Vector3[] = Array.from({ length: 72 }, () => new T.Vector3())
  private readonly a = new T.Vector3()
  private readonly b = new T.Vector3()
  private readonly c = new T.Vector3()
  constructor() {
    const geometry = new T.InstancedBufferGeometry()
    const plane = new T.PlaneGeometry(1, 1)
    geometry.setIndex(plane.index)
    geometry.setAttribute('position', plane.attributes.position)
    const from = new T.InstancedBufferAttribute(new Float32Array(slots * most * 3), 3)
    const to = new T.InstancedBufferAttribute(new Float32Array(slots * most * 3), 3)
    // Half width of the core in metres, brightness, and the slot of the stroke.
    const shape = new T.InstancedBufferAttribute(new Float32Array(slots * most * 3), 3)
    geometry.setAttribute('from', from)
    geometry.setAttribute('to', to)
    geometry.setAttribute('shape', shape)
    geometry.instanceCount = slots * most
    super(
      geometry,
      new T.ShaderMaterial({
        uniforms: { uLight: { value: [0, 0, 0] }, uPixel: { value: 0.001 } },
        vertexShader: `
        attribute vec3 from,to,shape;
        uniform float uLight[${slots}];
        uniform float uPixel;
        varying vec2 vCorner;
        varying float vLight;
        void main(){
          int slot=int(shape.z+.5);
          float light=slot==0?uLight[0]:slot==1?uLight[1]:uLight[2];
          vCorner=position.xy*2.;
          vec4 a=viewMatrix*vec4(from,1.),b=viewMatrix*vec4(to,1.);
          vec4 eye;
          if(distance(from,to)<.001){
            eye=a;
            float r=max(shape.x,uPixel*-a.z*3.);
            eye.xy+=position.xy*r*2.;
          }else{
            vec2 d=normalize(b.xy-a.xy+vec2(1e-5,0.));
            eye=mix(a,b,position.y+.5);
            // At least a pixel wide; thinner strokes lose brightness instead.
            float px=uPixel*-eye.z*.75;
            float wide=max(shape.x,px);
            light*=shape.x/wide;
            eye.xy+=vec2(-d.y,d.x)*position.x*wide*3.;
            vCorner.y=0.;
          }
          vLight=light*shape.y;
          gl_Position=vLight<.003?vec4(2.,2.,2.,1.):projectionMatrix*eye;
        }`,
        fragmentShader: `
        varying vec2 vCorner;
        varying float vLight;
        void main(){
          float r=length(vCorner);
          float core=exp(-r*r*9.),glow=exp(-r*r*2.2);
          float a=(core+.18*glow)*vLight;
          // Only the bright channel writes depth, so the valley mist veils
          // it at its own distance and not at that of the far hills.
          if(a<.06)discard;
          gl_FragColor=vec4((vec3(2.9,2.95,3.4)*core+vec3(.5,.48,1.)*glow*.22)*vLight,1.);
        }`,
        transparent: true,
        depthWrite: true,
        blending: T.AdditiveBlending,
        side: T.DoubleSide,
      })
    )
    fleeting(this.material)
    this.from = from
    this.to = to
    this.shape = shape
    this.frustumCulled = false
    this.renderOrder = 5
    this.layers.set(1)
    this.visible = false
  }
  /** Show the strokes the climate reports. `land` gives the point and
   * height of the top surface struck near a point; `pixel` is the size of a
   * pixel one metre from the lens. */
  update(strokes: Stroke[], land: (p: Point, into: T.Vector3) => T.Vector3, level: number, pixel: number) {
    this.material.uniforms.uPixel.value = pixel
    let any = false
    for (let s = 0; s < slots; s++) this.light[s] = 0
    for (const stroke of strokes) {
      let slot = this.seeds.indexOf(stroke.seed)
      if (slot < 0) {
        slot = this.seeds.indexOf(-1)
        if (slot < 0) slot = strokes.indexOf(stroke) % slots
        this.seeds[slot] = stroke.seed
        this.build(slot, stroke, land(stroke.at, this.c), level)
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
  private build(slot: number, stroke: Stroke, end: T.Vector3, level: number) {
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
    const { x, y, z } = end
    // The cloud base hangs low over a thunderstorm.
    const height = 36 + r.n(0, 6)
    // The main channel: a jagged walk whose drift is pulled back onto the
    // strike point, so it lands exactly where the rules said. Kinks come at
    // two scales, a broad meander and sharp elbows every few metres.
    const fine = level > 1
    const steps = fine ? 60 : 30
    const top = this.a.set(x + r.n(-8, 8), y + height, z + r.n(-6, 6))
    let dx = 0,
      dz = 0,
      vx = 0,
      vz = 0
    const walk: number[] = []
    for (let i = 0; i <= steps; i++) {
      walk.push(dx, dz)
      vx = vx * 0.55 + r.n(-1, 1) * (fine ? 0.8 : 1.3)
      vz = vz * 0.55 + r.n(-1, 1) * (fine ? 0.8 : 1.3)
      dx += vx
      dz += vz
    }
    for (let i = 0; i <= steps; i++) {
      const f = i / steps
      const ex = walk[i * 2] - walk[steps * 2] * f,
        ez = walk[i * 2 + 1] - walk[steps * 2 + 1] * f
      this.path[i].set(
        top.x + (x - top.x) * f + ex,
        top.y + (y - top.y) * f + r.n(-0.25, 0.25),
        top.z + (z - top.z) * f + ez
      )
    }
    this.path[steps].set(x, y, z)
    for (let i = 0; i < steps; i++) put(this.path[i], this.path[i + 1], 0.06, 1)
    // Branches leave the upper two thirds, run down and outwards, thin out
    // and die in the air. The larger ones split once more.
    const branch = (from: T.Vector3, length: number, width: number, bright: number, depth: number) => {
      const p = this.b.copy(from)
      const ax = r.n(-1, 1),
        az = r.n(-1, 1)
      let kx = 0,
        kz = 0
      for (let j = 0; j < length && n < most - 2; j++) {
        kx = kx * 0.5 + r.n(-0.7, 0.7)
        kz = kz * 0.5 + r.n(-0.7, 0.7)
        const q = this.path[71].set(p.x + ax * 0.9 + kx, p.y - r.n(0.45, 1.25), p.z + az * 0.9 + kz)
        const fade = 1 - j / length
        put(p, q, width * (0.35 + 0.65 * fade), bright * (0.3 + 0.7 * fade))
        p.copy(q)
        if (depth > 0 && j > 1 && j < length - 3 && r.next() < 0.22) {
          const keep = this.c.copy(p)
          branch(keep, Math.floor((length - j) * r.n(0.4, 0.8)), width * 0.55, bright * 0.7, depth - 1)
          p.copy(keep)
        }
      }
    }
    const forks = fine ? 7 : 3
    for (let k = 0; k < forks; k++) {
      const at = Math.floor(r.n(0.06, 0.7) * steps)
      branch(this.path[at], Math.floor(r.n(6, 17)), 0.032, r.n(0.35, 0.7), fine ? 1 : 0)
    }
    // The strike point flares for a moment.
    put(this.path[steps], this.path[steps], 0.5, 0.9)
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
