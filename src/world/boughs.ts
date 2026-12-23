import { Kit, type Vec } from './kit'
import { Skin } from './materials'
import { Bark, tint } from './palette'
import { Random, tau } from './random'
import { trunk } from './bark'
import type { Level } from './quality'

export type Broadleaf = 'oak' | 'beech' | 'birch'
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
const fleeting = corners.map(([u, v]): [number, number] => [u + 4 / 0.982, v])

/** A tapered, angled bole. Paired rings can overlap at knots, avoiding the
 * abrupt square section of a roof timber at each fork. */
export function shoot(k: Kit, a: Vec, b: Vec, r: number, s: number, c: number, n = 5) {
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

/** When the buds of a kind break in spring, 0 first (canopy.ts). */
export const lead: Record<Broadleaf, number> = { birch: 0, beech: 0.35, oak: 0.7 }
const toward = (p: Vec, q: Vec, f: number): Vec => [
  p[0] + (q[0] - p[0]) * f,
  p[1] + (q[1] - p[1]) * f,
  p[2] + (q[2] - p[2]) * f,
]

/** A rounded clump with a single continuous wrap, shared lighting between
 * the centre and outer sprays and darker, cooler lower twigs. Small gaps
 * between clumps let the sky through and expose branches from below.
 * With `timing` (0 early to 0.9 late) every spray grows from its stalk in
 * spring and goes again in autumn (canopy.ts); `twigs` then adds the bare
 * sprays that show while the leaves are out of the way. `kind` 7 makes a
 * climber's leaves, which come out up the string over the spring. */
export function tuft(
  k: Kit,
  r: Random,
  p: Vec,
  width: number,
  h: number,
  color: number,
  detail: Level,
  species: Broadleaf,
  arched = detail === 0,
  timing = -1,
  twigs = false,
  kind = 2
) {
  const droop = species === 'birch'
  const spray = droop ? Skin.Birch : species === 'beech' ? Skin.Beech : Skin.Spray
  const n = [5, 5, 6, 7][detail]
  const sections = 3
  const inner = detail > 0 ? 0.311 : 0.527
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
      const light = 0.86 + 0.62 * t + r.n(-0.07, 0.08)
      return { v, normal: lighting(v), light }
    })
  })
  const seasonal = timing >= 0
  if (seasonal) k.anchor = { at: p, kind: kind + timing }
  if (detail === 0 && !arched)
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
  // At the lowest flora setting spend the 20 opaque core triangles and
  // 16 flat card triangles on nine curved sprays instead. Keep higher
  // settings' distant meshes unchanged.
  const sprays = arched ? 9 : [8, 14, 20, 26][detail]
  for (let j = 0; j < sprays; j++) {
    // The stalk runs outward along the branch. Blades curl over in a
    // loose arch and end below the ridge. Birch tips trail in long garlands.
    const a = spin + j * 2.39996 + r.n(-0.42, 0.42)
    const v = ((j + 0.37) / sprays) * 2 - 1
    const latitude = Math.sqrt(1 - v * v * 0.814)
    const offset = r.n(-0.18, 0.32) * width
    const roll = r.n(-0.38, 0.38)
    const side = width * r.n(0.316, 0.584) * (arched ? 1.38 : [1.65, 1.26, 1.05, 0.95][detail])
    const len = width * latitude * r.n(1.039, 1.488)
    const slope = h * (r.n(-0.47, 0.278) + v * 0.42 - (droop ? 0.675 : 0.047))
    const y = h * v * 0.71
    const edge = (x: number, t: number): Vec => {
      const sideShift = side * (x * (0.79 + 0.31 * t) + 0.18 * Math.sin(t * 2.6 + a))
      const q = polar(
        p,
        a,
        y + t * slope + Math.sin(t * 3.14) * h * 0.321 + roll * sideShift - r.n(0, 0.122) * h,
        offset + t * len
      )
      return polar(q, a + 1.57, -Math.abs(x) * h * 0.16, sideShift)
    }
    const points = [edge(-0.79, 0), edge(0.79, 0), edge(1, 1), edge(-1, 1)]
    const lit = 0.907 + 0.243 * v
    const paint = tint(color, r.n(1.014, 1.174))
    // One sheet further right: this spray is gone without its leaves.
    // Every third keeps its twigs; with `twigs` they are a card of their
    // own, a little inside, so the young leaves lie in front of them.
    const bare = j % 3 === 0
    const at = bare ? corners : fleeting
    const middle = (at[0][0] + at[1][0]) / 2
    const shades = [lit * 0.7, lit * 0.754, lit * 1.17, lit * 1.1]
    const stalk = toward(points[0], points[1], 0.5)
    const hub = detail > 0 || arched ? edge(0, 0.486) : undefined
    const card = (corner: Vec[], centre: Vec | undefined) => {
      if (centre)
        for (let i = 0; i < 4; i++) {
          const next = (i + 1) % 4
          const part = [corner[i], corner[next], centre]
          k.face(
            part,
            paint,
            spray,
            [at[i], at[next], [middle, 0.51]],
            [shades[i], shades[next], lit],
            part.map(lighting)
          )
        }
      else k.face(corner, paint, spray, at, shades, corner.map(lighting))
    }
    if (seasonal) k.anchor = { at: stalk, kind: kind + timing }
    card(points, hub)
    if (seasonal && twigs && bare) {
      k.anchor = { at: stalk, kind: kind + 1 + timing }
      card(
        points.map(q => toward(p, q, 0.97)),
        hub && toward(p, hub, 0.97)
      )
    }
  }
  k.anchor = undefined
}

const foliage: Record<Broadleaf, number[]> = {
  oak: [0x709644, 0x63814b, 0xad6a34],
  beech: [0x88aa56, 0x69954c, 0xc88837],
  birch: [0x8eab63, 0x7b9d51, 0xe3b64b],
}

// A fruit spur shares the branch's geometry, material and wind displacement.
// Anchoring the stalk to a real fork keeps the apple with the tree as it bends.
// Blossom in spring and the fruit after it come and go with the year.
function spur(k: Kit, tip: Vec, a: number) {
  const end = polar(tip, a, -0.126, 0.048)
  shoot(k, tip, end, 0.019, 0.012, Bark, 4)
  k.anchor = { at: end, kind: 4.25 }
  {
    for (let i = 0; i < 5; i++) {
      const phi = a + (i * tau) / 5
      k.quad(
        end,
        polar(end, phi - 0.56, 0.018, 0.105),
        polar(end, phi, 0.045, 0.147),
        polar(end, phi + 0.56, 0.013, 0.105),
        0xffeee7,
        Skin.Plain,
        [0.58, 1, 1.08, 1]
      )
    }
    k.blob(...end, 0.035, 0.038, 0.033, 0xf4cd5d)
  }
  const apple = polar(end, a, -0.071, 0.002)
  k.anchor = { at: apple, kind: 5 }
  k.blob(...apple, 0.097, 0.104, 0.096, Math.sin(a * 7) > 0 ? 0xd33c22 : 0xd85f30, 0.58, 0.021, Skin.Plain, true)
  k.anchor = undefined
}

/** A broadleaf tree for every season: its leaves, twigs and fruit follow
 * the calendar in the shader, so the model never changes with the year. */
export function leafy(seed: number, detail: Level, kind: Broadleaf, orchard = false, arched = false) {
  const k = new Kit(),
    r = new Random(seed)
  const birch = kind === 'birch',
    oak = kind === 'oak'
  const wood = birch ? 0xe2dbca : oak ? 0x806046 : 0x836953
  const canopy = orchard ? 0x709445 : foliage[kind][1]
  const timing = orchard ? 0.25 : lead[kind]
  const track = r.n(-2, 2)
  const girth = birch ? 0.122 : oak ? 0.214 : 0.166
  const count = oak ? 7 : birch ? 10 : 8
  const start: Vec = [0, -0.498, 0]
  const stem: Vec[] = [
    start,
    [0.012, 0.03, -0.01],
    [0.053, 0.218, -0.024],
    polar([0, 0.631, 0], track, 0, girth * 0.479),
  ]
  const fork = polar(stem[3], track + 1.77, birch ? 0.871 : oak ? 0.408 : 0.71, girth * 0.554)
  stem.push(fork)
  const h = birch ? 5.074 : oak ? 4.085 : 4.419
  for (let i = 0; i < count; i++) {
    const t = (i + 1) / count
    const a = track + 1.1 * i
    const lean = birch ? 0.077 : oak ? 0.13 : 0.116
    const next = polar(stem[stem.length - 1], a, 0, r.n(0.46, 1.17) * lean)
    next[1] = fork[1] + (h - fork[1]) * t
    stem.push(next)
  }
  trunk(
    k,
    detail === 0
      ? stem.filter((_, i) => i === 0 || i === 2 || i === 4 || i % 2 === 1 || i === stem.length - 1)
      : stem,
    girth,
    wood,
    [5, 9, 14, 19][detail],
    kind
  )
  for (let i = 0; i < count; i++) {
    const t = i / (count - 1),
      a = 2.39996 * i + track + r.n(-0.32, 0.37)
    const root = stem[4 + i]
    const radial = (1 - 0.764 * t ** 1.87) * (oak ? 1.612 : birch ? 1.025 : 1.324) * r.n(0.776, 1.17)
    const lift = (1 - 0.72 * t) * (oak ? 1.111 : birch ? 0.718 : 0.939) * r.n(0.78, 1.144)
    const bend = r.n(-0.52, 0.62)
    const elbow = polar(root, a + bend, lift * 0.612, radial * 0.447)
    const knuckle = polar(elbow, a - bend * 0.86, lift * 0.214, radial * 0.301)
    const twig = polar(knuckle, a + 0.129, lift * 0.33, radial * 0.279)
    const room = (oak ? 0.827 : birch ? 0.698 : 0.813) * r.n(0.838, 1.25)
    const c = tint(canopy, (0.827 + 0.231 * t) * r.n(0.927, 1.096))
    const size = girth * (0.59 - 0.414 * t)
    const wr = new Random(seed + i * 38939)
    const shootSide = polar(knuckle, a + (i % 2 === 0 ? -1.27 : 1.157), wr.n(0.134, 0.614), room * 0.784)
    const base = polar(root, a + bend, -0.03, -0.061)
    if (detail > 0) {
      shoot(k, base, elbow, size, size * 0.71, wood, detail > 1 ? 7 : 5)
      shoot(k, elbow, knuckle, size * 0.779, size * 0.413, wood)
      shoot(k, knuckle, twig, size * 0.519, 0.019, wood, 4)
      shoot(k, knuckle, shootSide, size * 0.38, 0.015, wood, 4)
    } else shoot(k, root, twig, size, 0.033, wood, 3)
    if (orchard && detail === 1) spur(k, twig, a)
    const crownScale = detail === 0 ? 1.19 : 1
    tuft(
      k,
      wr,
      twig,
      room * crownScale,
      room * (birch ? 0.82 : oak ? 0.676 : 0.796),
      c,
      detail,
      kind,
      arched,
      timing,
      true
    )
    if (detail > 0)
      tuft(
        k,
        wr,
        shootSide,
        room * 0.671,
        room * (birch ? 0.694 : 0.476),
        tint(c, 0.927),
        detail >= 2 ? 1 : 0,
        kind,
        arched,
        timing,
        true
      )
    if (detail >= 2) {
      // Fine side forks break the outline and stay as a fine skeleton in
      // winter, with the bare sprays around them.
      const offset = polar(elbow, a - (i % 2 === 0 ? -1.013 : 1.174), wr.n(0.338, 0.656), room * 0.819)
      shoot(k, elbow, offset, size * 0.417, 0.018, wood, 4)
      for (const end of [twig, shootSide, offset]) {
        for (const m of [-1, 1]) {
          const tip = polar(end, a + m * wr.n(0.296, 1.08), wr.n(-0.062, 0.279), room * wr.n(0.34, 0.713))
          shoot(k, end, tip, 0.023, 0.0068, wood, 3)
          if (orchard && (m > 0 || end === shootSide)) spur(k, tip, a + m)
          const ch = polar(tip, a - m * 0.57, birch ? -0.232 : 0.121, 0.21)
          shoot(k, tip, ch, 0.013, 0.0039, wood, 3)
        }
      }
      if (detail >= 2)
        tuft(
          k,
          wr,
          offset,
          room * 0.673,
          room * 0.464,
          tint(c, 0.925),
          detail === 3 ? 1 : 0,
          kind,
          arched,
          timing,
          true
        )
    }
  }
  return k.geometry()
}

/** Early to leaf, with berries from late summer (canopy.ts). */
export function hedgerow(seed: number, detail: Level) {
  const k = new Kit(),
    r = new Random(seed)
  for (let i = 0; i < 4; i++) {
    const a = 2.4 * i,
      radius = r.n(0.19, 0.43)
    const p = polar([0, 0, 0], a, r.n(0.237, 0.526), r.n(0.15, 0.43))
    shoot(k, [p[0] * 0.37, -0.225, p[2] * 0.37], p, 0.036, 0.012, 0x765633, 3)
    tuft(
      k,
      r,
      p,
      radius,
      radius * 0.795,
      tint(0x739547, r.n(0.83, 1.14)),
      detail === 3 ? 1 : 0,
      'beech',
      detail === 0,
      0.1,
      true
    )
    if (detail > 1 && i === 1)
      for (let j = 0; j < 7; j++) {
        const leaf = polar(p, j * 0.663, 0.121, radius * 0.824)
        k.anchor = { at: leaf, kind: 5 }
        k.blob(...leaf, 0.031, 0.029, 0.03, 0x9b3836)
        k.anchor = undefined
      }
  }
  return k.geometry()
}

/** Curved, individually staggered boughs. Each spray follows the same
 * ridge from upright leader over an elbow to the hanging needles. The
 * snow on them settles and goes with the snow on the ground (canopy.ts). */
export function fir(seed: number, detail: Level) {
  const k = new Kit(),
    r = new Random(seed)
  const height = seed % 2 === 0 ? 5.27 : 4.71
  const width = seed % 2 === 0 ? 1.19 : 1.48
  trunk(
    k,
    [
      [0, -0.45, 0],
      [0.01, 0.024, -0.002],
      [0.02, 0.198, 0.022],
      [0, 0.611, 0],
      [0.034, 1.9, -0.016],
      [0, height - 0.14, 0],
    ],
    0.174,
    tint(Bark, 1.32),
    [5, 8, 12, 16][detail],
    'fir'
  )
  const count = [37, 57, 79, 98][detail]
  for (let j = 0; j < count; j++) {
    const t = (j + 0.6) / count
    const a = 2.39996 * j + r.n(-0.22, 0.22)
    const y = 1.16 + t * (height - 1.304) + r.n(-0.086, 0.092)
    const reach = width * (1 - 0.883 * t) ** 0.821 * r.n(0.83, 1.24)
    const drop = r.n(0.56, 0.958) * (1 - t * 0.69)
    const up = t ** 3 * 0.086
    const c = tint(seed % 2 === 0 ? 0x4a6c55 : 0x577349, 0.76 + 0.42 * t + r.n(-0.085, 0.087))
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
      const side = 0.518
      const yoff = flake ? 0.041 : 0
      const vs = [
        v(f1, m - side * 0.71, yoff + e),
        v(f1, m + side * 0.71, yoff + e),
        v(f0, m + side * 0.82, yoff),
        v(f0, m - side * 0.82, yoff),
      ]
      const normals = [ring(f1, m - 0.35), ring(f1, m + 0.35), ring(f0, m + 0.3, 0.31), ring(f0, m - 0.3, 0.31)]
      if (flake) k.anchor = { at: toward(vs[0], vs[2], 0.5), kind: 6 }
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
      k.anchor = undefined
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
    if (j % 3 !== 0) facet(0.133, 0.907, 0.042, 0.98, 0, 0.024, 1.1, true)
  }
  for (let j = 0; j < 4; j++) {
    const a = j * 0.785
    const pt = (h: number, r: number) => polar([0, height, 0], a, h, r)
    k.quad(pt(0.124, -0.23), pt(0.124, 0.23), pt(-0.683, 0.29), pt(-0.683, -0.29), 0x6e9a5d, Skin.Fir)
  }
  return k.geometry()
}
