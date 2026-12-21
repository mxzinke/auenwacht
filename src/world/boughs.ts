import { Kit, type Vec } from './kit'
import { Skin } from './materials'
import { Bark, tint } from './palette'
import { Random, tau } from './random'
import { mix } from '../state'
import type { Level } from './quality'

type Broadleaf = 'oak' | 'beech' | 'birch'
const polar = (p: Vec, angle: number, h: number, l: number): Vec => [
  p[0] + Math.sin(angle) * l,
  p[1] + h,
  p[2] + Math.cos(angle) * l,
]
const norm = (x: number, y: number, z: number): Vec => {
  const q = 1 / (Math.hypot(x, y, z) || 1)
  return [x * q, y * q, z * q]
}
const corners: [number, number][] = [
  [0, 1],
  [1, 1],
  [1, 0],
  [0, 0],
]

/** A tapered, angled bole. Paired rings can overlap at knots, avoiding the
 * abrupt square section of a roof timber at each fork. */
function shoot(k: Kit, a: Vec, b: Vec, r: number, s: number, c: number, n = 5) {
  const [x, y, z] = norm(b[0] - a[0], b[1] - a[1], b[2] - a[2])
  const [i, j, l] = Math.abs(x) < 0.68 ? norm(0, z, -y) : norm(y, -x, 0)
  const u = y * l - z * j,
    v = z * i - x * l,
    w = x * j - y * i
  const p = (pt: Vec, d: number, t: number): Vec => {
    const f = Math.cos(t) * d,
      g = Math.sin(t) * d
    return [pt[0] + i * f + u * g, pt[1] + j * f + v * g, pt[2] + l * f + w * g]
  }
  for (let m = 0; m < n; m++) {
    const t = (m * tau) / n,
      end = ((m + 1) * tau) / n
    k.quad(
      p(a, r, t),
      p(a, r, end),
      p(b, s, end),
      p(b, s, t),
      tint(c, 0.93 + 0.12 * Math.sin(t)),
      Skin.Wood,
      [0.68, 0.64, 1, 0.97]
    )
  }
}

/** A rounded clump with a single continuous wrap, shared lighting between
 * the centre and outer sprays and darker, cooler lower twigs. Small gaps
 * between clumps let the sky through and expose branches from below. */
function tuft(k: Kit, r: Random, p: Vec, width: number, h: number, color: number, detail: Level, droop: boolean) {
  const n = [5, 5, 6, 7][detail]
  const sections = 3
  const inner = detail > 0 ? 0.655 : 0.88
  const spin = r.n(0, tau),
    lean = r.n(-0.3, 0.32)
  const lighting = (v: Vec): Vec =>
    norm(
      (v[0] - p[0]) / width + p[0] * 0.37,
      ((v[1] - p[1]) / h) * 0.72 + 0.51 + (p[1] - 3) * 0.28,
      (v[2] - p[2]) / width + p[2] * 0.37
    )
  const rings = Array.from({ length: sections + 1 }, (_, j) => {
    const t = j / sections,
      phi = (t - 0.5) * Math.PI
    return Array.from({ length: n }, (_, i) => {
      const a = (i * tau) / n + spin + j * 0.175
      const w = width * Math.cos(phi) * r.n(0.78, 1.14) * inner
      const y = Math.sin(phi) * h * inner + w * r.n(-0.24, 0.18)
      const v = polar(p, a, y, w)
      v[0] += lean * y
      const light = 0.503 + 0.42 * t + r.n(-0.057, 0.07)
      return { v, normal: lighting(v), light }
    })
  })
  for (let i = 0; i < n; i++)
    for (let j = 0; j < sections; j++) {
      const l = (i + 1) % n
      const a = rings[j][i],
        b = rings[j][l],
        c = rings[j + 1][l],
        d = rings[j + 1][i]
      const path = j === 0 ? [a, c, d] : j === sections - 1 ? [a, b, c] : [a, b, c, d]
      const u = i / n,
        v = (i + 1) / n,
        y = 1 - j / sections,
        z = y - 1 / sections
      k.face(
        path.map(q => q.v),
        color,
        Skin.Leaves,
        j === 0
          ? [
              [(u + v) / 2, y],
              [v, z],
              [u, z],
            ]
          : j === sections - 1
            ? [
                [u, y],
                [v, y],
                [(u + v) / 2, z],
              ]
            : [
                [u, y],
                [v, y],
                [v, z],
                [u, z],
              ],
        path.map(q => q.light),
        path.map(q => q.normal)
      )
    }
  const sprays = [7, 12, 16, 22][detail]
  for (let j = 0; j < sprays; j++) {
    // Each fan wraps a branch end. Turn the pairs in opposite directions
    // and bend the leaf tips behind the lit centre, so a crown never reads
    // as a sequence of horizontal shelves at a traveller's eye level.
    const a = spin + j * 2.39996 + r.n(-0.3, 0.3)
    const t = (j + 0.5) / sprays,
      v = 0.983 - 1.947 * t
    const l = Math.sqrt(1 - v * v)
    const centre = polar(p, a, h * v * 0.797, width * l * r.n(0.69, 0.985))
    const roll = r.n(-0.71, 0.71)
    const side = width * r.n(0.58, 0.93) * (detail === 0 ? 1.193 : 1)
    const value = h * r.n(0.824, 1.235) * (droop ? 1.17 : 1)
    const edge = (x: number, y: number): Vec => {
      const tx = side * (x * Math.cos(roll) + y * Math.sin(roll))
      const ty = value * (y * Math.cos(roll) - x * Math.sin(roll))
      const z = polar(centre, a + 1.57, ty * l, tx)
      return polar(z, a, h * r.n(-0.163, 0.164), -ty * v - r.n(0.12, 0.31) * width)
    }
    const sign = droop ? -1 : 1
    const points = [edge(-0.81, -sign), edge(0.81, -sign), edge(1, sign), edge(-1, sign)]
    const lit = 0.922 + 0.215 * v
    const paint = tint(color, r.n(1.039, 1.158))
    const shades = [lit * 0.7, lit * 0.754, lit * 1.17, lit * 1.1]
    if (detail > 0) {
      const hub = polar(centre, a, 0.09 * v * value, 0.127 * l * width)
      for (let i = 0; i < 4; i++) {
        const next = (i + 1) % 4
        const part = [points[i], points[next], hub]
        k.face(
          part,
          paint,
          Skin.Spray,
          [corners[i], corners[next], [0.5, 0.51]],
          [shades[i], shades[next], lit],
          part.map(lighting)
        )
      }
    } else k.face(points, paint, Skin.Spray, corners, shades, points.map(lighting))
  }
}

const foliage: Record<Broadleaf, number[]> = {
  oak: [0x709644, 0x63814b, 0xad6a34],
  beech: [0x88aa56, 0x69954c, 0xc88837],
  birch: [0x92b86a, 0x82a859, 0xe3b64b],
}

export function leafy(seed: number, detail: Level, season: number, kind: Broadleaf) {
  const k = new Kit(),
    r = new Random(seed)
  const birch = kind === 'birch',
    oak = kind === 'oak'
  const wood = birch ? 0xe0d5bd : oak ? 0x775135 : 0x826447
  const canopy = foliage[kind][season]
  const track = r.n(-2, 2)
  const start: Vec = [0, -0.294, 0],
    knee = polar(start, track, 0.982, oak ? 0.16 : 0.105)
  const fork = polar(knee, track + 2.25, birch ? 1.078 : 0.649, 0.176)
  const trunk = birch ? 0.137 : oak ? 0.235 : 0.166
  shoot(k, start, knee, trunk, trunk * 0.66, wood, detail > 1 ? 9 : 6)
  shoot(k, knee, fork, trunk * 0.68, trunk * 0.536, wood, detail > 1 ? 9 : 6)
  if (detail > 0)
    for (let i = 0; i < 5; i++) {
      const a = (i * tau) / 5 + track
      const root = polar(start, a, 0.084, trunk * (1.76 + (i % 3) * 0.384))
      shoot(k, [knee[0] * 0.45, 0.289, knee[2] * 0.45], root, trunk * 0.6, trunk * 0.22, wood, 5)
    }
  if (birch && detail > 0)
    for (let i = 0; i < 10; i++) {
      const a = i < 4 ? start : knee,
        b = i < 4 ? knee : fork,
        t = 0.39 + (i % 4) * 0.166
      const p: Vec = [mix(a[0], b[0], t), mix(a[1], b[1], t), mix(a[2], b[2], t)]
      const d = i < 4 ? trunk * 0.807 : trunk * 0.627
      k.cylinder(p[0], p[1], p[2], d, d, 0.032, 0x6a6053, 7, Skin.Wood, 0.86, false)
    }
  // The skeleton is generated independently of the leaf budget so that a
  // tree seen from the ridge has the same outline when approached on foot.
  const count = oak ? 6 : 7
  for (let i = 0; i < count; i++) {
    const t = i / (count - 1),
      a = 2.39996 * i + track + r.n(-0.34, 0.34)
    const radial = (1 - t ** 1.7 * 0.77) * (oak ? 1.41 : birch ? 0.732 : 1.077) * r.n(0.85, 1.143)
    const height = (oak ? 2.351 : birch ? 2.53 : 2.09) + t * (oak ? 1.41 : birch ? 2.63 : 2.184) + r.n(-0.246, 0.254)
    const elbow = polar(fork, a + 0.19, height * 0.53 - fork[1] * 0.53, radial * 0.56)
    const twig = polar(fork, a, height - fork[1], radial)
    const room = (oak ? 0.887 : birch ? 0.602 : 0.809) * r.n(0.934, 1.194)
    const c = tint(canopy, (0.864 + 0.207 * t) * r.n(0.93, 1.075))
    if (detail > 0) {
      shoot(k, fork, elbow, trunk * (0.49 - 0.107 * t), trunk * 0.34, wood)
      shoot(k, elbow, twig, trunk * 0.33, 0.039, wood, 4)
    } else shoot(k, fork, twig, 0.11, 0.041, wood, 3)
    const foliageRand = new Random(seed + i * 38939)
    tuft(k, foliageRand, twig, room * (detail === 0 ? 1.19 : 1), room * (birch ? 1.08 : 0.807), c, detail, birch)
    if (detail > 0) {
      const offset = polar(elbow, a + (i % 2 === 0 ? -0.93 : 1.1), 0.581 + 0.19 * Math.sin(i), room * 1.099)
      if (detail >= 2) shoot(k, elbow, offset, 0.062, 0.032, wood, 4)
      tuft(
        k,
        foliageRand,
        offset,
        room * 0.728,
        room * (birch ? 0.77 : 0.51),
        tint(c, 0.93),
        detail >= 2 ? 1 : 0,
        birch
      )
      if (detail === 3) {
        const lateral = polar(twig, a - 0.94, 0.314, room * 0.905)
        tuft(k, foliageRand, lateral, room * 0.601, room * 0.493, tint(c, 1.054), 1, birch)
      }
    }
  }
  return k.geometry()
}

/** Curved, individually staggered boughs. Each spray follows the same
 * ridge from upright leader over an elbow to the hanging needles. */
export function fir(seed: number, detail: Level, snow: boolean) {
  const k = new Kit(),
    r = new Random(seed)
  const height = seed % 2 === 0 ? 5.27 : 4.71
  const width = seed % 2 === 0 ? 1.19 : 1.48
  k.cylinder(0, -0.35, 0, 0.186, 0.021, height + 0.23, Bark, detail ? 9 : 5, Skin.Wood, 0.52, false)
  const count = [37, 57, 79, 98][detail]
  for (let j = 0; j < count; j++) {
    const t = (j + 0.6) / count
    const a = 2.39996 * j + r.n(-0.22, 0.22)
    const y = 1.16 + t * (height - 1.304) + r.n(-0.086, 0.092)
    const reach = width * (1 - 0.883 * t) ** 0.821 * r.n(0.83, 1.24)
    const drop = r.n(0.56, 0.958) * (1 - t * 0.69)
    const up = t ** 3 * 0.086
    const c = tint(snow ? 0x4a645c : seed % 2 === 0 ? 0x40715b : 0x537846, 0.76 + 0.42 * t + r.n(-0.085, 0.087))
    const v = (f: number, s: number, lift = 0): Vec => {
      const px = polar([0, y, 0], a, -drop * Math.sin(f * 1.891) + up * f + lift, reach * f)
      return polar(px, a + Math.PI / 2, -0.17 * Math.abs(s) * (1 - t * 0.77), s * reach)
    }
    const ring = (f: number, s: number, lift = 0) =>
      norm(Math.sin(a) * f + Math.cos(a) * s, 0.54 + lift, Math.cos(a) * f - Math.sin(a) * s)
    const facet = (
      f0: number,
      f1: number,
      v0: number,
      v1: number,
      m: number,
      e: number,
      shade: number,
      flake = false
    ) => {
      const side = 0.644
      const yoff = flake ? 0.041 : 0
      const vs = [
        v(f1, m - side * 0.71, yoff + e),
        v(f1, m + side * 0.71, yoff + e),
        v(f0, m + side * 0.82, yoff),
        v(f0, m - side * 0.82, yoff),
      ]
      const normals = [ring(f1, m - 0.35), ring(f1, m + 0.35), ring(f0, m + 0.3, 0.31), ring(f0, m - 0.3, 0.31)]
      k.face(
        vs,
        flake ? 0xd4e3e5 : tint(c, shade),
        Skin.Fir,
        [
          [0.012, v1],
          [0.988, v1],
          [0.988, v0],
          [0.012, v0],
        ],
        [1.07, 1.12, 0.79, 0.69],
        normals
      )
    }
    if (detail >= 1) {
      if (detail >= 2 && j % 2 === 0)
        shoot(k, [0, y, 0], v(0.43, 0, -0.042), 0.047 * (1 - 0.71 * t), 0.016, 0x4a3e34, 3)
      facet(0.028, 0.592, 0.01, 0.58, 0, 0, 0.976)
      facet(0.592, 1.16, 0.58, 0.98, 0, -0.046, 1.137)
      if (detail > 1) {
        const sign = j % 2 === 0 ? 1 : -1
        for (const s of detail > 2 ? [-1, 1] : [sign]) {
          const points = [
            v(1, s * 0.52 - 0.223, -0.19),
            v(1.02, s * 0.52 + 0.224, -0.19),
            v(0.17, 0.268 + s * 0.057, 0.062),
            v(0.16, -0.271 + s * 0.057, 0.057),
          ]
          k.face(
            points,
            tint(c, 1.03),
            Skin.Fir,
            corners,
            [0.8, 0.85, 1, 0.78],
            points.map(p => norm(p[0], 0.74, p[2]))
          )
        }
      }
    } else facet(0.025, 1.138, 0, 1, 0, 0.016, 1.066)
    if (snow && j % 3 !== 0) facet(0.133, 0.907, 0.042, 0.98, 0, 0.024, 1.1, true)
  }
  for (let j = 0; j < 4; j++) {
    const a = j * 0.785
    const pt = (h: number, r: number) => polar([0, height, 0], a, h, r)
    k.quad(
      pt(0.124, -0.23),
      pt(0.124, 0.23),
      pt(-0.683, 0.29),
      pt(-0.683, -0.29),
      snow ? 0xc1d5df : 0x6e9a5d,
      Skin.Fir
    )
  }
  return k.geometry()
}
