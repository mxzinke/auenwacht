import { Kit, type Vec } from './kit'
import { Skin } from './materials'
import { Random } from './random'
import { tint } from './palette'
import { clamp } from '../state'
import { blend, noise3, paint, scaled } from './sculpt'

/** Moss creeps over clay and slate alike. */
const lichen = (c: number, t: number) => {
  const [r, g, b] = blend(paint(c), paint(0x6f7440), clamp(t)).map(v => Math.round(Math.min(1, v) * 255))
  return (r << 16) | (g << 8) | b
}
type Surface = (x: number, y: number, lift: number) => Vec
const edge = (p: Vec, q: Vec) => Math.hypot(p[0] - q[0], p[1] - q[1], p[2] - q[2])
const mix = (x: number, y: number, t: number) => x + (y - x) * t

/** How worn the roofs built next are: 0 for a master's fresh roof, 1 for
 * an ordinary house, more for an empty one. Read when a roof is laid. */
export const wear = { value: 1 }

/** A blanket of snow for one slope. It lies flat under the shingles until
 * the winter lifts it, see the vertices of paintKit: the first number of
 * the sheet, one sheet further right, says how far. */
function snowCap(m: Kit, point: Surface, width: number, pitch: number) {
  // Thin at the verge and the eaves, full within a hand's breadth.
  const stops = (length: number, both: boolean) => {
    const rim = Math.min(0.2, 0.11 / length),
      n = Math.max(2, Math.round(length / 0.5))
    const inner = Array.from({ length: n }, (_, i) => rim + ((i + 1) / n) * (1 - (both ? 2 : 1) * rim))
    return [0.004, rim * 0.35, rim, ...inner, ...(both ? [1 - rim * 0.35, 0.996] : [])]
  }
  const us = stops(width, true),
    vs = stops(pitch, false)
  const spot = (i: number, j: number) => {
    const u = us[i],
      v = vs[j]
    const p = point(u, v, 0)
    const [x, y, z] = m.world(p)
    const side = Math.min(i, us.length - 1 - i)
    const lift = [0, 0.72, 1][Math.min(2, side)] * [0, 0.72, 1][Math.min(2, j)]
    const lumps = 0.84 + 0.4 * noise3([x, y, z], 1.3, 5)
    return { p: [p[0], p[1] - 0.025, p[2]] as Vec, lift: lift * lumps }
  }
  const normal = (i: number, j: number): Vec => {
    const p = point(us[i], vs[j], 0),
      q = point(us[i], vs[j], 1)
    const n: Vec = [q[0] - p[0], q[1] - p[1] + 0.35, q[2] - p[2]]
    // Lean outwards over the rounded edge.
    const [l, r, foot] = [point(0, vs[j], 0), point(1, vs[j], 0), point(us[i], 1, 0)]
    const out = i < 2 ? -0.7 / (i + 1) : i > us.length - 3 ? 0.7 / (us.length - i) : 0
    const down = j < 2 ? 0.8 / (j + 1) : 0
    for (let k = 0; k < 3; k++)
      n[k] += ((r[k] - l[k]) / width) * out + ((p[k] - foot[k]) / Math.max(0.1, pitch * (1 - vs[j]))) * down
    const d = Math.hypot(...n)
    return [n[0] / d, n[1] / d, n[2] / d]
  }
  for (let i = 0; i + 1 < us.length; i++)
    for (let j = 0; j + 1 < vs.length; j++) {
      const ids = [
        [i, j],
        [i + 1, j],
        [i + 1, j + 1],
        [i, j + 1],
      ]
      const spots = ids.map(([a, b]) => spot(a, b))
      m.face(
        spots.map(s => s.p),
        0xffffff,
        Skin.Plain,
        spots.map((s, k) => [(4 + 0.8 * s.lift - 0.009) / 0.982, 1.4 + 0.01 * k]),
        undefined,
        ids.map(([a, b]) => normal(a, b))
      )
    }
}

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
  snowCap(m, point, width, pitch)
  const worn = wear.value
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
        let v = (i + random.n(-0.114, -0.019)) / rows
        // Hand-made pieces: each lies at its own pitch and roll, a little
        // twisted in its course, with a lip that is never quite straight.
        const rise = random.n(0.027, 0.049),
          skew = random.n(-0.011, 0.011),
          twist = random.n(-0.035, 0.035),
          lip = [random.n(-0.04, 0.04), random.n(-0.04, 0.04), random.n(-0.03, 0.03)]
        const w = r - l
        const uv: [number, number][] = [],
          face: Vec[] = [],
          base: Vec[] = []
        const [px, py, pz] = k.world(point((l + r) / 2, (i + 0.5) / rows, 0))
        const damp = noise3([px, py * 0.7, pz], 1.15, seed + 2) + 0.07 * (1 - i / rows)
        // An odd tile: on a kept roof a newer, paler one or one slipped a
        // little down its course; on an empty house the battens show.
        const odd =
          worn > 0 &&
          i > 0 &&
          i < rows - 1 &&
          random.chance((0.006 + 0.03 * clamp((damp - 0.62) * 4)) * (worn > 1 ? worn : 0.55))
        if (odd && worn > 1 && random.chance(0.7)) {
          k.quad(
            point(l, (i - 0.1) / rows, 0.006),
            point(r, (i - 0.1) / rows, 0.006),
            point(r, (i + 0.95) / rows, 0.006),
            point(l, (i + 0.95) / rows, 0.006),
            0x3a2a20,
            Skin.Wood
          )
          continue
        }
        if (odd && random.chance(0.5)) v -= 0.3 / rows
        const old = tint(colour, odd ? random.n(1.22, 1.36) : random.n(0.9, 1.17) * (i === 0 ? 0.955 : 1))
        const hue = odd ? old : lichen(old, clamp((damp - 0.55) * 3.4) * random.n(0.35, 0.8))
        const cols = slate ? 13 : 15,
          bands = slate ? 15 : 13
        const band = Math.floor(random.n(1, bands - 1)),
          tile = Math.floor(random.n(1, cols - 2)) + 0.5 * (band % 2)
        // Sample an individual tile in the painted sheet. Its wear, colour
        // and grain stay with the same piece as the viewer moves closer.
        const add = (x: number, y: number) => {
          const low = y < 0.3 ? 1 - y / 0.3 : 0
          const u = l + (x + twist * (1 - y)) * w
          const height = mix(v, Math.min(1, (i + 1.12) / rows), y) + (low * lip[x < 0.3 ? 0 : x > 0.7 ? 1 : 2]) / rows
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
        const edgeTint = tint(hue, slate ? 0.572 : 0.626),
          last = face.length - 2
        // The near edge is bent like the tile, one dark lip carries the rest.
        if (royal) {
          const mid = 3
          k.quad(face[2], base[2], base[mid], face[mid], edgeTint, Skin.Plain, [1, 0.59, 0.56, 1])
          k.quad(face[mid], base[mid], base[mid + 1], face[mid + 1], edgeTint, Skin.Plain, [1, 0.59, 0.56, 1])
        } else k.quad(face[1], base[1], base[last], face[last], edgeTint, Skin.Plain, [1, 0.59, 0.56, 1])
        if (royal && random.chance(0.02 + 0.3 * clamp((damp - 0.62) * 3))) {
          const bud = point(l + w * 0.58, v + 0.08 / rows, rise + 0.004)
          k.blob(
            ...bud,
            random.n(0.03, 0.055),
            0.014,
            0.03,
            random.pick([0x716735, 0x69763e, 0x5f7038]),
            0.74,
            0.23,
            Skin.Rock
          )
        }
      }
    }
  })
}

/** Combed reed: one shaggy coat, thick at the eave, bleached on the crown
 * of every bundle, brown in the hollows and green where the rain runs. */
function reedRoof(k: Kit, r: Random, p: Surface, c: number, width: number, depth: number, rich: boolean) {
  const cols = Math.ceil(width / (rich ? 0.105 : 0.19)),
    rows = Math.ceil(depth / (rich ? 0.115 : 0.2))
  const seed = r.n(0, 40)
  const base = paint(c),
    pale = paint(0xd2bd8c),
    brown = paint(0x6f5233),
    moss = paint(0x767a3e)
  const points: Vec[] = [],
    tones: Vec[] = [],
    uvs: [number, number][] = [],
    index: number[] = []
  const fold = (n: number) => 0.5 + 0.46 * Math.sin(n)
  // Row 0 and 1 are the cut face under the eave.
  for (let j = 0; j <= rows + 1; j++)
    for (let i = 0; i <= cols; i++) {
      const u = i / cols,
        v = Math.max(0, (j - 1) / rows)
      const long = noise3([u * width * 7, v * depth * 1.1, 0], 1, seed),
        fine = noise3([u * width * 17, v * depth * 2.7, 4], 1, seed)
      const course = (v * depth) / 0.52,
        step = course - Math.floor(course)
      const lift = 0.05 + 0.045 * long + 0.024 * fine + 0.022 * (1 - step) + 0.02 * (1 - v)
      const ragged = -0.045 - 0.05 * fine
      points.push(j === 0 ? p(u, ragged * 0.4, 0) : p(u, j === 1 ? ragged : v, j === 1 ? lift * 0.8 : lift))
      let t = blend(brown, base, clamp(0.12 + long * 1.25))
      t = blend(t, pale, clamp(fine * 1.5 - 0.62))
      const damp = noise3([u * width, v * depth, 9], 1.3, seed)
      t = blend(t, moss, clamp((damp - 0.6) * 3.2) * 0.62)
      tones.push(scaled(t, (j === 0 ? 0.42 : j === 1 ? 0.8 : 0.84 + 0.2 * fine) * (step > 0.86 ? 0.78 : 1)))
      uvs.push([fold(u * width * 2.4 + 0.3), fold(v * depth * 1.5)])
    }
  const n = cols + 1
  for (let j = 0; j <= rows; j++)
    for (let i = 0; i < cols; i++) {
      const a = j * n + i
      index.push(a, a + 1, a + n + 1, a, a + n + 1, a + n)
    }
  k.patch(points, index, tones, Skin.Straw, 0.1, uvs)
  if (!rich) return
  // Loose stalks at the eave and a few that the wind has pulled out.
  for (let i = 0; i < width * 46; i++) {
    const u = r.n(0.004, 0.99),
      eave = i % 3 !== 0,
      v = eave ? r.n(-0.02, 0.01) : r.n(0.05, 0.9)
    const l = r.n(0.05, 0.11) / depth
    k.tri(
      p(u, v + 0.05, eave ? 0.07 : 0.1),
      p(u + 0.012 / width, v + 0.05, eave ? 0.075 : 0.1),
      p(u + r.n(-0.02, 0.02), v - l, eave ? r.n(0.02, 0.07) : r.n(0.12, 0.16)),
      tint(0xb8975a, r.n(0.62, 1.2))
    )
  }
  // Hazel rods pin the crown, crossed like stitches.
  for (const v of [0.86, 0.965])
    k.tube(p(0.01, v, 0.125), p(0.99, v, 0.125), 0.012, 0.012, 0x6d4d30, Skin.Wood, 4, false)
  const stitches = Math.round(width / 0.3)
  for (let i = 0; i < stitches; i++)
    for (const d of [0, 1])
      k.tube(
        p((i + 0.1 + 0.8 * d) / stitches, 0.86, 0.13),
        p((i + 0.9 - 0.8 * d) / stitches, 0.965, 0.13),
        0.009,
        0.009,
        0x7d5a38,
        Skin.Wood,
        4,
        false
      )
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
    const random = new Random(Math.round(start[0] * 311 + start[2] * 577 + end[0] * 131))
    for (let i = 0; i < count; i++) {
      const u = i / count,
        v = (i + 1.05) / count
      // Fired ridge tiles: each its own shade, set a little crooked, all
      // grained like the tiles of the slopes.
      const tile = tint(colour, random.n(0.84, 1.02))
      const roll = random.n(-0.12, 0.12),
        lift = random.n(-0.006, 0.006)
      const band = Math.floor(random.n(1, 12)),
        col = Math.floor(random.n(1, 13))
      const sheet = (x: number, y: number): [number, number] => [
        ((col + 0.125 + 0.75 * x) / 15 - 0.009) / 0.982,
        ((band + 0.824 - 0.82 * y) / 13 - 0.009) / 0.982,
      ]
      for (let j = 0; j < slices; j++) {
        const a = (j * 3.48) / slices - 1.74 + roll,
          b = a + 3.48 / slices
        m.face(
          [p(u, a, 0.113 + lift), p(v, a, 0.093 + lift), p(v, b, 0.093 + lift), p(u, b, 0.113 + lift)],
          tile,
          Skin.Tile,
          [sheet(j / slices, 0), sheet(j / slices, 1), sheet((j + 1) / slices, 1), sheet((j + 1) / slices, 0)],
          [1, 0.72, 0.72, 1]
        )
        m.quad(p(u, a, 0.112 + lift), p(u, b, 0.112 + lift), p(u, b, 0.091), p(u, a, 0.091), tint(tile, 0.6))
      }
    }
  })
}
