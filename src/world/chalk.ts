import * as T from 'three'
import { clamp, dist, type Point } from '../state'
import type { Land } from './land'
import { actorLayer } from './visibility'

const tint = new T.Color()
/** Numbers of one corner: its place, colour with strength, and [across, along, dash, gap]. */
const wide = { position: 3, tint: 4, edge: 4 }
type Part = keyof typeof wide
const parts = Object.keys(wide) as Part[]

/** Rings and paths that lie on the ground like chalk: they follow every
 * slope and vanish behind houses and hills, because they are part of the
 * picture and not a drawing on the glass in front of it. */
export class Chalk {
  readonly mesh: T.Mesh<T.BufferGeometry, T.ShaderMaterial>
  /** Draws all marks anew, called with the final camera of every picture. */
  sketch?: () => void
  private room = 4096
  private data = Object.fromEntries(parts.map(n => [n, new Float32Array(wide[n] * this.room)])) as Record<
    Part,
    Float32Array
  >
  private index = new Uint32Array(3 * 8192)
  private corners = 0
  private faces = 0
  private pixel = 0.01
  private readonly light = { value: 1 }
  constructor(private land: Land) {
    const paint = new T.ShaderMaterial({
      transparent: true,
      depthWrite: false,
      side: T.DoubleSide,
      polygonOffset: true,
      polygonOffsetFactor: -3,
      polygonOffsetUnits: -6,
      uniforms: { uLight: this.light },
      vertexShader: `
        attribute vec4 tint;
        attribute vec4 edge;
        varying vec4 vTint;
        varying vec4 vEdge;
        void main(){
          vTint=tint;vEdge=edge;
          gl_Position=projectionMatrix*viewMatrix*vec4(position,1.);
        }`,
      fragmentShader: `
        uniform float uLight;
        varying vec4 vTint;
        varying vec4 vEdge;
        void main(){
          float a=vTint.a*smoothstep(1.,.55,abs(vEdge.x));
          if(vEdge.w>0.){
            float t=mod(vEdge.y,vEdge.z+vEdge.w);
            float soft=.12*vEdge.z;
            a*=smoothstep(0.,soft,t)*(1.-smoothstep(vEdge.z-soft,vEdge.z,t));
          }
          gl_FragColor=vec4(vTint.rgb*uLight,a);
        }`,
    })
    this.mesh = new T.Mesh(new T.BufferGeometry(), paint)
    this.mesh.frustumCulled = false
    this.mesh.layers.set(actorLayer)
    this.mesh.renderOrder = 2
    this.store()
    this.mesh.geometry.setDrawRange(0, 0)
  }
  /** `pixel` is the size of one pixel in metres at the middle of the view. */
  begin(pixel: number, night: number) {
    this.pixel = pixel
    // Chalk by day, a faint glow by night: marks must stay readable.
    this.light.value = 1 - 0.2 * night
    this.corners = this.faces = 0
  }
  private corner(x: number, y: number, z: number, alpha: number, across: number, along: number, dash = 0, gap = 0) {
    if (this.corners === this.room) {
      this.room *= 2
      for (const n of parts) {
        const more = new Float32Array(wide[n] * this.room)
        more.set(this.data[n])
        this.data[n] = more
      }
    }
    const { position, tint: colour, edge } = this.data
    position.set([x, y, z], this.corners * 3)
    colour.set([tint.r, tint.g, tint.b, alpha], this.corners * 4)
    edge.set([across, along, dash, gap], this.corners * 4)
    return this.corners++
  }
  private quad(a: number, b: number, c: number, d: number) {
    if ((this.faces + 2) * 3 > this.index.length) {
      const more = new Uint32Array(this.index.length * 2)
      more.set(this.index)
      this.index = more
    }
    this.index.set([a, b, c, c, b, d], this.faces * 3)
    this.faces += 2
  }
  /** `#rrggbb` or `#rrggbbaa`. */
  private dip(colour: string) {
    tint.set(colour.slice(0, 7))
    return colour.length > 7 ? parseInt(colour.slice(7, 9), 16) / 255 : 1
  }
  private height(x: number, z: number, level?: number) {
    return (level ?? Math.max(0.055, this.land.walk(x, z))) + 0.07
  }
  /** Width, dash and gap in pixels. Long stretches are cut to follow the ground. */
  line(path: readonly Point[], colour: string, width = 2, dashes: number[] = [], strength = 1, level?: number) {
    const alpha = this.dip(colour) * strength,
      half = Math.max(0.045, width * this.pixel * 0.8),
      [dash, gap] = dashes.map(n => Math.max(0.16, n * this.pixel * 1.3))
    const points: Point[] = []
    for (const [i, p] of path.entries()) {
      const last = path[i - 1]
      if (last) {
        const steps = Math.min(400, Math.ceil(dist(last, p) / 0.6))
        if (!steps) continue
        for (let k = 1; k < steps; k++)
          points.push([last[0] + ((p[0] - last[0]) * k) / steps, last[1] + ((p[1] - last[1]) * k) / steps])
      }
      points.push(p)
    }
    let along = 0,
      left = -1,
      right = -1
    for (const [i, p] of points.entries()) {
      const a = points[i - 1] ?? p,
        b = points[i + 1] ?? p
      const d = dist(a, b) || 1,
        nx = ((b[1] - a[1]) / d) * half,
        nz = (-(b[0] - a[0]) / d) * half
      if (i) along += dist(a, p)
      const l = this.corner(
        p[0] + nx,
        this.height(p[0] + nx, p[1] + nz, level),
        p[1] + nz,
        alpha,
        -1,
        along,
        dash,
        gap
      )
      const r = this.corner(
        p[0] - nx,
        this.height(p[0] - nx, p[1] - nz, level),
        p[1] - nz,
        alpha,
        1,
        along,
        dash,
        gap
      )
      if (i) this.quad(left, right, l, r)
      left = l
      right = r
    }
  }
  /** A small ring is filled, a wide one only shines inwards from its edge. */
  ring(at: Point, r: number, colour: string, fill: string, width = 2, level?: number, strength = 1) {
    const n = clamp(Math.ceil((r * 2 * Math.PI) / 0.5), 28, 160)
    const place = (i: number, s: number): Point => {
      const t = (i * 2 * Math.PI) / n
      return [at[0] + Math.cos(t) * s, at[1] + Math.sin(t) * s]
    }
    const inner = Math.max(0, r - 2.2),
      wash = this.dip(fill) * strength,
      bands = r > 2.2 ? 3 : Math.max(1, Math.ceil(r / 0.7))
    for (let k = 0; k < bands; k++) {
      let a = -1,
        b = -1
      for (let i = 0; i <= n; i++) {
        const [near, far] = [k, k + 1].map(j => {
          const share = j / bands,
            p = place(i, inner + (r - inner) * share)
          return this.corner(p[0], this.height(...p, level), p[1], wash * (inner ? share * 2 : 1), 0, 0)
        })
        if (i) this.quad(a, b, near, far)
        a = near
        b = far
      }
    }
    this.line(
      Array.from({ length: n + 1 }, (_, i) => place(i, r)),
      colour,
      width,
      [],
      strength,
      level
    )
  }
  private store() {
    const old = this.mesh.geometry,
      geo = new T.BufferGeometry()
    for (const n of parts)
      geo.setAttribute(n, new T.BufferAttribute(this.data[n], wide[n]).setUsage(T.DynamicDrawUsage))
    geo.setIndex(new T.BufferAttribute(this.index, 1).setUsage(T.DynamicDrawUsage))
    this.mesh.geometry = geo
    old.dispose()
  }
  /** Hand the marks to the card. */
  end() {
    if (!this.faces) return this.clear()
    const held = this.mesh.geometry
    if (held.attributes.position.array !== this.data.position || held.index!.array !== this.index) this.store()
    const geo = this.mesh.geometry
    const send = (a: T.BufferAttribute, count: number) => {
      a.addUpdateRange(0, count)
      a.needsUpdate = true
    }
    for (const n of parts) send(geo.attributes[n] as T.BufferAttribute, this.corners * wide[n])
    send(geo.index!, this.faces * 3)
    geo.setDrawRange(0, this.faces * 3)
  }
  clear() {
    this.corners = this.faces = 0
    this.mesh.geometry.setDrawRange(0, 0)
  }
  dispose() {
    this.mesh.geometry.dispose()
    this.mesh.material.dispose()
  }
}
