import { Kit, type Vec } from './kit'
import { Skin } from './materials'
import { Random } from './random'
import { tint, Wood, Straw } from './palette'

type Surface = (x: number, y: number, lift: number) => Vec
const edge = (p: Vec, q: Vec) => Math.hypot(p[0] - q[0], p[1] - q[1], p[2] - q[2])
const mix = (x: number, y: number, t: number) => x + (y - x) * t

/** Fit the same overlapping courses to a half-hip, an eave or a whole
 * roof slope. Width follows the taper from the eaves (a,b) to (d,c). */
export function roofPlane(m: Kit, a: Vec, b: Vec, c: Vec, d: Vec, colour: number, skin: Skin, seed = 1) {
  const pitch = 0.5 * (edge(a, d) + edge(b, c)),
    width = 0.5 * (edge(a, b) + edge(d, c))
  if (pitch < 0.225 || width < 0.32) return
  const dx = (c[0] + d[0] - a[0] - b[0]) * 0.5,
    dz = (c[2] + d[2] - a[2] - b[2]) * 0.5
  const dy = (c[1] + d[1] - a[1] - b[1]) * 0.5
  const span = Math.hypot(dx, dz) || 0.001
  const nx = (-dx * dy) / (pitch * span),
    ny = span / pitch,
    nz = (-dz * dy) / (pitch * span)
  const point: Surface = (u, v, h) => [
    mix(mix(a[0], b[0], u), mix(d[0], c[0], u), v) + nx * h,
    mix(mix(a[1], b[1], u), mix(d[1], c[1], u), v) + ny * h,
    mix(mix(a[2], b[2], u), mix(d[2], c[2], u), v) + nz * h,
  ]
  m.finish((k, royal) => {
    const random = new Random(Math.round(width * 511 + pitch * 379 + seed * 939 + b[2] * 383))
    if (skin === Skin.Straw) {
      reedRoof(k, random, point, colour, width, pitch, royal)
      return
    }
    const slate = skin === Skin.Slate
    if (!slate && skin !== Skin.Tile) return
    const columns = Math.max(2, Math.round(width / (slate ? 0.161 : 0.189)))
    const rows = Math.max(1, Math.round(pitch / (slate ? 0.139 : 0.162)))
    for (let i = 0; i < rows; i++) {
      const offset = (i % 2) * 0.5
      for (let j = 0; j < columns + offset; j++) {
        const l = Math.max(0.006, (j - offset + 0.012) / columns)
        const r = Math.min(0.994, (j - offset + 0.989) / columns)
        const v = (i + random.n(-0.114, -0.019)) / rows
        const rise = random.n(0.03, 0.043),
          skew = random.n(-0.004, 0.004)
        const w = r - l
        const uv: [number, number][] = [],
          face: Vec[] = [],
          base: Vec[] = []
        const hue = tint(colour, random.n(0.915, 1.187) * (i === 0 ? 0.955 : 1))
        const cols = slate ? 13 : 15,
          bands = slate ? 15 : 13
        const band = Math.floor(random.n(1, bands - 1)),
          tile = Math.floor(random.n(1, cols - 2)) + 0.5 * (band % 2)
        // Sample an individual tile in the painted sheet. Its wear, colour
        // and grain stay with the same piece as the viewer moves closer.
        const add = (x: number, y: number) => {
          const u = l + x * w
          const height = mix(v, Math.min(1, (i + 1.12) / rows), y)
          const crown = slate ? 0 : 0.007 * (1 - 4 * (x - 0.5) ** 2)
          const h = mix(rise, 0.009, y) + skew * x + crown
          face.push(point(u, height, h))
          base.push(point(u, height, h - 0.018))
          uv.push([
            ((tile + 0.125 + 0.75 * x) / cols - 0.009) / 0.982,
            ((band + 0.824 - 0.82 * y) / bands - 0.009) / 0.982,
          ])
        }
        add(0, 1)
        add(0, slate ? 0.27 : random.chance(0.09) ? 0.238 : 0.101)
        add(slate ? 0.21 : 0.12, slate && random.chance(0.087) ? 0.16 : slate ? 0.045 : 0.008)
        if (royal) add(0.5, random.n(-0.093, -0.012))
        add(slate ? 0.79 : 0.88, slate ? 0.044 : 0.01)
        add(1, slate ? 0.27 : 0.095)
        add(1, 1)
        k.face(
          face,
          hue,
          skin,
          uv,
          face.map((_, j) => (j === 0 || j === face.length - 1 ? 0.69 : 1.04))
        )
        const edgeTint = tint(hue, slate ? 0.572 : 0.626)
        for (let q = 1; q < face.length - 2; q++)
          k.quad(face[q], base[q], base[q + 1], face[q + 1], edgeTint, Skin.Plain, [1, 0.59, 0.56, 1])
        if (royal && random.chance(0.038)) {
          const bud = point(l + w * 0.58, v + 0.08 / rows, rise + 0.004)
          k.blob(...bud, 0.034, 0.01, 0.021, random.pick([0x716735, 0x69763e, 0x96864c]), 0.74, 0.23)
        }
      }
    }
  })
}

function reedRoof(k: Kit, r: Random, p: Surface, c: number, width: number, depth: number, rich: boolean) {
  const courses = Math.max(2, Math.round(depth / 0.34))
  const n = Math.ceil(width / 0.119)
  for (let i = 0; i < courses; i++) {
    const v = i / courses,
      u = (i + 1) / courses
    for (let j = 0; j < n; j++) {
      const lo = j / n,
        hi = (j + 1) / n,
        thick = r.n(0.041, 0.085)
      const straw = tint(c, r.n(0.897, 1.139))
      const a = p(lo, v - 0.019, thick),
        b = p(hi, v - 0.017, thick)
      k.quad(a, b, p(hi, u, 0.015), p(lo, u, 0.015), straw, Skin.Straw, [0.95, 0.99, 0.67, 0.67])
      k.quad(a, b, p(hi, v, 0.004), p(lo, v, 0.004), tint(straw, 0.61), Skin.Straw)
      if (!rich) continue
      for (let q = 0; q < 5; q++) {
        const s = r.n(lo, hi),
          end = v - r.n(0.015, 0.047)
        k.tri(
          p(s, end, thick - 0.005),
          p(s + 0.004, v + 0.01, thick + 0.003),
          p(s, u, 0),
          tint(Straw, r.n(0.67, 1.14))
        )
      }
    }
  }
  for (const x of [0.046, 0.956]) k.tube(p(x, 0.89, 0.032), p(x, 0.99, 0.084), 0.022, 0.028, Wood)
}
export function ridge(k: Kit, start: Vec, end: Vec, colour: number) {
  const count = Math.max(1, Math.ceil(edge(start, end) / 0.25))
  const yaw = Math.atan2(end[0] - start[0], end[2] - start[2])
  const p = (u: number, a: number, r: number): Vec => [
    mix(start[0], end[0], u) + Math.sin(a) * r * Math.cos(yaw),
    mix(start[1], end[1], u) + Math.cos(a) * r,
    mix(start[2], end[2], u) - Math.sin(a) * r * Math.sin(yaw),
  ]
  k.finish((m, royal) => {
    const slices = royal ? 7 : 4
    for (let i = 0; i < count; i++) {
      const u = i / count,
        v = (i + 1.05) / count
      const tile = tint(colour, 1.02 + 0.075 * Math.cos(i * 65.52 + 1))
      for (let j = 0; j < slices; j++) {
        const a = (j * 3.48) / slices - 1.74,
          b = a + 3.48 / slices
        m.quad(p(u, a, 0.113), p(v, a, 0.093), p(v, b, 0.093), p(u, b, 0.113), tile, Skin.Plain, [1, 0.72, 0.72, 1])
        m.quad(p(u, a, 0.112), p(u, b, 0.112), p(u, b, 0.091), p(u, a, 0.091), tint(tile, 0.66))
      }
    }
  })
}
