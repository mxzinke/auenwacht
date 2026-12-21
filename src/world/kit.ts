import * as T from 'three'
import { Skin, cells } from './materials'
import { tint } from './palette'
import { tau } from './random'

export type Vec = [number, number, number]
type UV = [number, number]
export type FineWork = (target: Kit, royal: boolean) => void
export const plus = (a: Vec, b: Vec): Vec => [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
const delta = (a: Vec, b: Vec): Vec => [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
const times = (a: Vec, k: number): Vec => [a[0] * k, a[1] * k, a[2] * k]
const cross = (a: Vec, b: Vec): Vec => [
  a[1] * b[2] - a[2] * b[1],
  a[2] * b[0] - a[0] * b[2],
  a[0] * b[1] - a[1] * b[0],
]
const unit = (a: Vec) => times(a, 1 / (Math.hypot(...a) || 1))
export function radial(x: number, y: number, z: number, r: number, a: number): Vec {
  return [x + Math.sin(a) * r, y, z + Math.cos(a) * r]
}
const linear = Array.from({ length: 256 }, (_, i) => new T.Color((i << 16) | (i << 8) | i).r)
const uv: UV[] = [
  [0, 1],
  [1, 1],
  [1, 0],
  [0, 0],
]
const up: Vec = [0, 1, 0]
const ball = new T.IcosahedronGeometry(1, 0).getAttribute('position')
const defaultUv: UV[] = [
  [0, 1],
  [1, 1],
  [0.5, 0],
]

/** Small construction kit. Geometry is written straight into a single draw
 * buffer, including windows, beams, roof tiles, arches and their local frames. */
export class Kit {
  private coords: number[] = []
  private normal: number[] = []
  private colors: number[] = []
  private tex: number[] = []
  private indices: number[] = []
  private origin: Vec = [0, 0, 0]
  private sin = 0
  private cos = 1
  private scale = 1
  readonly work: FineWork[] = []
  /** Defer expensive joinery until the viewer is within a few houses.
   * Capture only this coordinate frame, never the source vertex arrays. */
  finish(work: FineWork) {
    const origin = this.origin,
      angle = Math.atan2(this.sin, this.cos),
      scale = this.scale
    this.work.push((k, royal) => k.at(...origin, angle, () => work(k, royal), scale))
  }
  get empty() {
    return this.coords.length === 0
  }

  world([x, y, z]: Vec): Vec {
    const o = this.origin,
      s = this.scale
    return [o[0] + (x * this.cos + z * this.sin) * s, o[1] + y * s, o[2] + (z * this.cos - x * this.sin) * s]
  }
  at(x: number, y: number, z: number, yaw: number, build: () => void, scale = 1) {
    const old = this.origin,
      c = this.cos,
      s = this.sin
    this.origin = this.world([x, y, z])
    this.cos = c * Math.cos(yaw) - s * Math.sin(yaw)
    this.sin = s * Math.cos(yaw) + c * Math.sin(yaw)
    this.scale *= scale
    build()
    this.scale /= scale
    this.origin = old
    this.cos = c
    this.sin = s
  }
  face(points: Vec[], color: number, skin = Skin.Plain, uvs = uv, grad?: number[], normals?: Vec[]) {
    // Heraldic shields, gables and signs are convex polygons as well as
    // triangles and quads. Give an untextured outline a complete UV ring.
    if (uvs === uv && points.length > 4)
      uvs = points.map((_, i) => {
        const a = (i * tau) / points.length
        return [0.5 + 0.46 * Math.cos(a), 0.5 + 0.46 * Math.sin(a)]
      })
    const fi = this.coords.length / 3
    const n = unit(cross(delta(points[1], points[0]), delta(points[2], points[0])))
    const tx = skin % cells,
      ty = Math.floor(skin / cells)
    const r = linear[(color >> 16) & 255],
      g = linear[(color >> 8) & 255],
      b = linear[color & 255]
    for (let i = 0; i < points.length; i++) {
      const [x, y, z] = this.world(points[i])
      this.coords.push(x, y, z)
      const normal = normals?.[i] ?? n
      this.normal.push(
        normal[0] * this.cos + normal[2] * this.sin,
        normal[1],
        normal[2] * this.cos - normal[0] * this.sin
      )
      const k = grad?.[i] ?? 1
      this.colors.push(r * k, g * k, b * k)
      this.tex.push((tx + 0.009 + 0.982 * uvs[i][0]) / cells, (ty + 0.009 + 0.982 * uvs[i][1]) / cells)
      if (i >= 2) this.indices.push(fi, fi + i - 1, fi + i)
    }
  }
  tri(a: Vec, b: Vec, c: Vec, col: number, skin = Skin.Plain, grad?: number[]) {
    this.face([a, b, c], col, skin, defaultUv, grad)
  }
  quad(a: Vec, b: Vec, c: Vec, d: Vec, col: number, skin = Skin.Plain, grad?: number[]) {
    this.face([a, b, c, d], col, skin, uv, grad)
  }
  box(x: number, y: number, z: number, w: number, h: number, d: number, col: number, skin = Skin.Plain, ao = 1) {
    const l = x - w * 0.5,
      r = x + w * 0.5,
      b = y - h * 0.5,
      t = y + h * 0.5,
      f = z + d * 0.5,
      k = z - d * 0.5
    const a = ao === 1 ? undefined : [ao, ao, 1, 1]
    this.quad([l, b, f], [r, b, f], [r, t, f], [l, t, f], col, skin, a)
    this.quad([r, b, k], [l, b, k], [l, t, k], [r, t, k], col, skin, a)
    this.quad([r, b, f], [r, b, k], [r, t, k], [r, t, f], col, skin, a)
    this.quad([l, b, k], [l, b, f], [l, t, f], [l, t, k], col, skin, a)
    this.quad([l, t, f], [r, t, f], [r, t, k], [l, t, k], col, skin)
    this.quad([l, b, k], [r, b, k], [r, b, f], [l, b, f], col, skin)
  }
  beam(a: Vec, b: Vec, w: number, col: number, d = w, skin = Skin.Wood) {
    const dir = unit(delta(b, a))
    const u = unit(cross(dir, Math.abs(dir[1]) > 0.98 ? [0, 0, 1] : up)),
      v = cross(dir, u)
    const s = times(u, w * 0.5),
      t = times(v, d * 0.5)
    const ring = [plus(s, t), delta(t, s), times(plus(s, t), -1), delta(s, t)]
    const start = ring.map(p => plus(p, a)),
      end = ring.map(p => plus(p, b))
    for (let i = 0; i < 4; i++) this.quad(start[i], end[i], end[(i + 1) % 4], start[(i + 1) % 4], col, skin)
    this.quad(start[3], start[2], start[1], start[0], tint(col, 0.9))
    this.quad(end[0], end[1], end[2], end[3], col)
  }
  /** A smooth tapered shaft along an arbitrary segment. The two circles
   * share their normals, but keep the cap edges sharp. */
  tube(a: Vec, b: Vec, r: number, t: number, colour: number, skin = Skin.Plain, sides = 8, caps = true) {
    const vector = delta(b, a)
    const length = Math.hypot(...vector)
    if (length < 0.00001) return
    const axis = times(vector, 1 / length)
    const u = unit(cross(axis, Math.abs(axis[1]) > 0.96 ? [0, 0, 1] : up)),
      v = cross(axis, u)
    const perp = (j: number) => plus(times(u, Math.cos((j * tau) / sides)), times(v, Math.sin((j * tau) / sides)))
    const tilt = times(axis, (r - t) / length)
    for (let i = 0; i < sides; i++) {
      const n = perp(i),
        m = perp(i + 1)
      const l = plus(a, times(n, r)),
        p = plus(a, times(m, r))
      const q = plus(b, times(m, t)),
        h = plus(b, times(n, t))
      const nn = unit(plus(n, tilt)),
        nm = unit(plus(m, tilt))
      this.face(
        [l, p, q, h],
        colour,
        skin,
        [
          [0, i / sides],
          [0, (i + 1) / sides],
          [1, (i + 1) / sides],
          [1, i / sides],
        ],
        undefined,
        [nn, nm, nm, nn]
      )
      if (caps && r > 0.0001) this.tri(a, p, l, colour)
      if (caps && t > 0.0001) this.tri(b, h, q, colour)
    }
  }
  cylinder(
    x: number,
    y: number,
    z: number,
    r0: number,
    r1: number,
    h: number,
    col: number,
    n = 10,
    skin = Skin.Plain,
    ao = 0.84,
    cap = true
  ) {
    for (let i = 0; i < n; i++) {
      const t = (i * tau) / n,
        t2 = ((i + 1) * tau) / n
      const a = radial(x, y, z, r0, t),
        b = radial(x, y, z, r0, t2)
      const c = radial(x, y + h, z, r1, t2),
        d = radial(x, y + h, z, r1, t)
      const repeat = skin === Skin.Stone || skin === Skin.Slate ? Math.max(1, Math.floor(n / 3)) : 1
      const l = (i % repeat) / repeat,
        r = l + 1 / repeat
      this.face(
        [a, b, c, d],
        col,
        skin,
        [
          [l, 1],
          [r, 1],
          [r, 0],
          [l, 0],
        ],
        [ao, ao, 1, 1]
      )
      if (cap && r1 > 0.001) this.tri([x, y + h, z], d, c, col, skin)
    }
  }
  blob(
    x: number,
    y: number,
    z: number,
    w: number,
    h: number,
    d: number,
    col: number,
    ao = 0.72,
    roughness = 0.08,
    skin = Skin.Plain,
    round = false
  ) {
    const pt = (i: number): Vec => {
      const a = ball.getX(i),
        b = ball.getY(i),
        c = ball.getZ(i)
      const k = 1 + roughness * Math.sin(a * 4 + b * 9 + c * 14 + x * 7 + z * 9)
      return [x + a * w * k, y + b * h * k, z + c * d * k]
    }
    for (let i = 0; i < ball.count; i += 3) {
      const f = (j: number) => ao + (1 - ao) * (0.5 + 0.5 * ball.getY(j))
      if (round) {
        const ns = (j: number): Vec => [ball.getX(j), ball.getY(j), ball.getZ(j)]
        this.face(
          [pt(i), pt(i + 1), pt(i + 2)],
          col,
          skin,
          defaultUv,
          [f(i), f(i + 1), f(i + 2)],
          [ns(i), ns(i + 1), ns(i + 2)]
        )
      } else this.tri(pt(i), pt(i + 1), pt(i + 2), col, skin, [f(i), f(i + 1), f(i + 2)])
    }
  }
  geometry() {
    const g = new T.BufferGeometry()
    g.setAttribute('position', new T.Float32BufferAttribute(this.coords, 3))
    g.setAttribute('normal', new T.Float32BufferAttribute(this.normal, 3))
    g.setAttribute('color', new T.Float32BufferAttribute(this.colors, 3))
    g.setAttribute('uv', new T.Float32BufferAttribute(this.tex, 2))
    g.setIndex(this.indices)
    g.computeBoundingSphere()
    return g
  }
  mesh(mat: T.Material, cast = true, receive = true) {
    const mesh = new T.Mesh(this.geometry(), mat)
    mesh.castShadow = cast
    mesh.receiveShadow = receive
    return mesh
  }
}
