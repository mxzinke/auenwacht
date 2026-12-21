// The Marstall: a half-timbered stable where the lancers keep and train their
// horses. Local +Z faces the road. The walls stay well inside a 2.45 m pad,
// only the eaves reach a little further.
import { Kit, type Vec } from './kit'
import { HouseKit, barrel, crate, flowers, lantern, wheel, windowBox } from './details'
import { Cream, Dark, Gold, Ink, Metal, Oak, Wood, banner, tint } from './palette'
import { Skin } from './materials'
import { Random } from './random'

type P2 = [number, number]
/** Rectangle in a wall's local XY plane: x0, x1, y0, y1. */
type Rect = [number, number, number, number]

const half = 1.65,
  back = -1.35,
  front = 0.45,
  jetty = 0.59,
  mid = (back + jetty) / 2
const plinth = 0.2,
  floor = 1.62,
  loft = 1.7,
  eave = 2.38,
  ridge = 3.5,
  thick = 0.12
const pitch = (ridge - eave) / (jetty - mid),
  over = 0.22,
  wide = half + 0.18,
  /** Height of the drip edge, shared by the main roof and the hayloft gable. */
  lip = eave - over * pitch,
  ez = jetty + over
// The cross gable over the hayloft door, its hood and the valley it makes.
const dw = 0.62,
  dpitch = 1.4,
  dtop = eave + dw * dpitch,
  deave = dw + (over * pitch) / dpitch,
  nose = 0.95,
  knot = jetty - (dtop - eave) / pitch,
  fk = (ez - knot) / (ez - mid)

const lime = 0xf1ddb5,
  frame = 0x5b3721,
  gloom = 0x271d17,
  shingle = 0xb4442a,
  stoneCol = 0xaaa293,
  hay = 0xe2b75a,
  leather = 0x3d2418,
  water = 0x4c7e93

let rng = new Random(1)
const vary = (c: number, k = 0.06) => tint(c, 1 + rng.n(-k, k))

const add = (a: Vec, b: Vec): Vec => [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
const sub = (a: Vec, b: Vec): Vec => [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
const mul = (a: Vec, k: number): Vec => [a[0] * k, a[1] * k, a[2] * k]
const lerp = (a: Vec, b: Vec, t: number) => add(a, mul(sub(b, a), t))
const unit = (a: Vec) => mul(a, 1 / (Math.hypot(...a) || 1))
const cross = (a: Vec, b: Vec): Vec => [
  a[1] * b[2] - a[2] * b[1],
  a[2] * b[0] - a[0] * b[2],
  a[0] * b[1] - a[1] * b[0],
]

/** Splits a rectangle minus its openings into as few solid rectangles as the
 * vertical strips between the opening edges allow. */
function solid(x0: number, x1: number, y0: number, y1: number, holes: Rect[]): Rect[] {
  const xs = [...new Set([x0, x1, ...holes.flatMap(h => [h[0], h[1]])])]
    .filter(x => x >= x0 && x <= x1)
    .sort((a, b) => a - b)
  const out: Rect[] = []
  const open = new Map<string, Rect>()
  for (let i = 0; i + 1 < xs.length; i++) {
    const a = xs[i],
      b = xs[i + 1],
      c = (a + b) / 2
    const cuts = holes
      .filter(h => h[0] < c && h[1] > c)
      .map(h => [Math.max(h[2], y0), Math.min(h[3], y1)])
      .sort((p, q) => p[0] - q[0])
    const spans: P2[] = []
    let y = y0
    for (const [lo, hi] of cuts) {
      if (lo > y + 1e-4) spans.push([y, lo])
      y = Math.max(y, hi)
    }
    if (y1 > y + 1e-4) spans.push([y, y1])
    for (const [lo, hi] of spans) {
      const key = lo.toFixed(4) + ':' + hi.toFixed(4)
      const last = open.get(key)
      if (last && Math.abs(last[1] - a) < 1e-6) last[1] = b
      else {
        const r: Rect = [a, b, lo, hi]
        out.push(r)
        open.set(key, r)
      }
    }
  }
  return out
}
/** Keeps the part of a convex polygon where a x + b y <= c. */
function clip(poly: P2[], a: number, b: number, c: number): P2[] {
  const out: P2[] = []
  const inside = (p: P2) => a * p[0] + b * p[1] <= c + 1e-9
  for (let i = 0; i < poly.length; i++) {
    const p = poly[i],
      q = poly[(i + 1) % poly.length]
    if (inside(p)) out.push(p)
    if (inside(p) !== inside(q)) {
      const t = (c - a * p[0] - b * p[1]) / (a * (q[0] - p[0]) + b * (q[1] - p[1]))
      out.push([p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t])
    }
  }
  const near = (p: P2, q: P2) => Math.abs(p[0] - q[0]) + Math.abs(p[1] - q[1]) < 1e-6
  const uniq = out.filter((p, i) => !near(p, out[(i + 1) % out.length]))
  return uniq.filter((p, i) => {
    const q = uniq[(i + uniq.length - 1) % uniq.length],
      r = uniq[(i + 1) % uniq.length]
    return Math.abs((p[0] - q[0]) * (r[1] - q[1]) - (p[1] - q[1]) * (r[0] - q[0])) > 1e-8
  })
}

/** A slab in the local XY plane with its outer face at z = proud and real
 * openings. The outer texture runs across the whole wall without seams, the
 * reveals are a shade darker and the inner face is the gloom of the stable. */
function wall(
  m: Kit,
  x0: number,
  x1: number,
  y0: number,
  y1: number,
  holes: Rect[],
  col = lime,
  skin = Skin.Plaster,
  depth = thick,
  proud = 0
) {
  const uv = (p: Vec): P2 => [(p[0] - x0) / (x1 - x0), 1 - (p[1] - y0) / (y1 - y0)]
  const ao = (p: Vec) => 0.8 + 0.2 * Math.min(1, (p[1] - y0) / 0.55)
  const reveal = tint(col, 0.8),
    z0 = proud - depth,
    z1 = proud
  for (const [a, b, c, d] of solid(x0, x1, y0, y1, holes)) {
    const face: Vec[] = [
      [a, c, z1],
      [b, c, z1],
      [b, d, z1],
      [a, d, z1],
    ]
    m.face(face, col, skin, face.map(uv), face.map(ao))
    m.quad([b, c, z0], [a, c, z0], [a, d, z0], [b, d, z0], gloom)
    m.quad([a, d, z1], [b, d, z1], [b, d, z0], [a, d, z0], reveal)
    m.quad([a, c, z0], [b, c, z0], [b, c, z1], [a, c, z1], reveal)
    m.quad([a, c, z0], [a, c, z1], [a, d, z1], [a, d, z0], reveal, skin)
    m.quad([b, c, z1], [b, c, z0], [b, d, z0], [b, d, z1], reveal, skin)
  }
}
/** Mortar backing with two courses of rough, staggered blocks in front. */
function footing(m: Kit, x0: number, x1: number, holes: Rect[], bx0: number, bx1: number, depth = 0.06) {
  wall(m, x0, x1, -0.22, plinth, holes, 0x766d62, Skin.Plain, thick, 0.02)
  for (const [a, b, c, d] of solid(bx0, bx1, -0.22, plinth, holes))
    for (let row = 0; row < 2; row++) {
      const lo = -0.22 + row * 0.21,
        hi = lo + 0.21
      if (hi <= c + 1e-4 || lo >= d - 1e-4) continue
      let x = a,
        first = true
      while (x < b - 0.01) {
        let e = Math.min(b, x + (first && row ? rng.n(0.13, 0.22) : rng.n(0.26, 0.43)))
        if (b - e < 0.11) e = b
        first = false
        m.box(
          (x + e) / 2,
          (lo + hi) / 2,
          depth / 2 - 0.002,
          e - x - 0.017,
          hi - lo - 0.017,
          depth,
          tint(stoneCol, rng.n(0.85, 1.07)),
          Skin.Rock,
          0.82
        )
        x = e
      }
    }
}
/** Plastered gable triangle in the local XY plane at z = 0, with openings. */
function gable(m: Kit, hw: number, y0: number, top: number, holes: Rect[], col = lime) {
  const k = (top - y0) / hw
  for (const [a, b, c, d] of solid(-hw, hw, y0, top, holes)) {
    const poly = clip(
      clip(
        [
          [a, c],
          [b, c],
          [b, d],
          [a, d],
        ],
        k,
        1,
        top
      ),
      -k,
      1,
      top
    )
    if (poly.length < 3) continue
    m.face(
      poly.map(([x, y]): Vec => [x, y, 0]),
      col,
      Skin.Plaster,
      poly.map(([x, y]): P2 => [(x + hw) / (2 * hw), 1 - (y - y0) / (top - y0)]),
      poly.map(([, y]) => 0.86 + 0.14 * Math.min(1, (y - y0) / 0.4))
    )
  }
}

// Half timbering on a wall whose outer face is local z = 0. Posts stand
// proudest, rails and braces a little less, so no two faces share a plane.
function post(m: Kit, x: number, y0: number, y1: number, w = 0.11) {
  m.box(x, (y0 + y1) / 2, 0.02, w, y1 - y0, 0.07, vary(frame), Skin.Wood, 0.82)
}
function rail(m: Kit, x0: number, x1: number, y: number, h = 0.085) {
  m.box((x0 + x1) / 2, y, 0.015, x1 - x0, h, 0.06, vary(frame), Skin.Wood)
}
function brace(m: Kit, x0: number, y0: number, x1: number, y1: number, depth = 0.05) {
  m.beam([x0, y0, 0.01], [x1, y1, 0.01], depth, vary(frame), 0.08)
}
function saltire(m: Kit, x0: number, x1: number, y0: number, y1: number) {
  brace(m, x0, y0, x1, y1, 0.048)
  brace(m, x1, y0, x0, y1, 0.058)
}

interface Slope {
  /** Eave at u = 0, unit direction along the eave, eave to ridge. */
  e: Vec
  a: Vec
  s: Vec
}
/** A roof plane laid in overlapping courses of shingles. Each course rises
 * from a raised butt at its foot to the plane at its head, so the rows cast
 * fine shadow lines. The left and right edges may slant and kink. */
function shingles(
  m: Kit,
  sl: Slope,
  left: (f: number) => number,
  right: (f: number) => number,
  kinks: number[],
  rows: number,
  u0: number,
  seed: number
) {
  const len = Math.hypot(...sl.s)
  let n = unit(cross(sl.a, sl.s))
  if (n[1] < 0) n = mul(n, -1)
  const butt = 0.03
  const at = (u: number, f: number, lift: number) => add(add(add(sl.e, mul(sl.a, u)), mul(sl.s, f)), mul(n, lift))
  const uv = (u: number, f: number): P2 => [Math.min(1, Math.max(0, (u - u0) / 3.7)), 1 - (f * len) / 1.86]
  for (let k = 0; k < rows; k++) {
    const c0 = k / rows,
      c1 = (k + 1) / rows
    const col = tint(shingle, 0.95 + 0.07 * Math.sin(k * 2.71 + seed))
    const lift = (f: number) => (butt * (c1 - f)) / (c1 - c0)
    const shade = (f: number) => 1.04 - (0.22 * (f - c0)) / (c1 - c0)
    const cuts = [c0, ...kinks.filter(f => f > c0 + 1e-6 && f < c1 - 1e-6), c1]
    for (let i = 0; i + 1 < cuts.length; i++) {
      const f0 = cuts[i],
        f1 = cuts[i + 1]
      m.face(
        [
          at(left(f0), f0, lift(f0)),
          at(right(f0), f0, lift(f0)),
          at(right(f1), f1, lift(f1)),
          at(left(f1), f1, lift(f1)),
        ],
        col,
        Skin.Tile,
        [uv(left(f0), f0), uv(right(f0), f0), uv(right(f1), f1), uv(left(f1), f1)],
        [shade(f0), shade(f0), shade(f1), shade(f1)]
      )
    }
    m.quad(
      at(left(c0), c0, 0),
      at(right(c0), c0, 0),
      at(right(c0), c0, butt),
      at(left(c0), c0, butt),
      tint(col, 0.55)
    )
  }
}
/** Rounded ridge tiles from a to b, resting on both slopes. */
function cap(m: Kit, a: Vec, b: Vec, w: number, drop: number) {
  const d = unit(sub(b, a)),
    c = unit(cross(d, [0, 1, 0])),
    col = tint(shingle, 0.8)
  const top = (p: Vec, k = 0): Vec => [p[0], p[1] + 0.065 + k, p[2]]
  const edge = (p: Vec, s: number, k = 0): Vec => add(p, add(mul(c, s * (w + k)), [0, -drop, 0]))
  const len = Math.hypot(...sub(b, a))
  const uv = (t: number, v: number): P2 => [t / 3.7, v]
  const tiles = (p: Vec, q: Vec, k: number, color: number, t0: number, t1: number) => {
    m.face([edge(p, 1, k), edge(q, 1, k), top(q, k), top(p, k)], color, Skin.Tile, [
      uv(t0, 0.3),
      uv(t1, 0.3),
      uv(t1, 0.2),
      uv(t0, 0.2),
    ])
    m.face([top(p, k), top(q, k), edge(q, -1, k), edge(p, -1, k)], color, Skin.Tile, [
      uv(t0, 0.2),
      uv(t1, 0.2),
      uv(t1, 0.3),
      uv(t0, 0.3),
    ])
  }
  tiles(a, b, 0, col, 0, len)
  for (const p of [a, b]) m.tri(edge(p, 1), top(p), edge(p, -1), tint(col, 0.7))
  // Each ridge tile laps the next one with a slightly fatter collar.
  const n = Math.max(1, Math.round(len / 0.31))
  for (let i = 0; i <= n; i++) {
    const p = lerp(a, b, Math.min(1, i / n)),
      q = add(p, mul(d, i === n ? -0.035 : 0.035))
    tiles(p, q, 0.012, tint(col, 0.88), 0, 0.03)
  }
}

/** A boarded door leaf from its hinge along local +x (s = 1) or -x (s = -1).
 * Battens and a diagonal brace sit on the inner face, strap hinges outside. */
function leaf(m: Kit, w: number, h: number, s: number, col = Oak) {
  const n = Math.max(2, Math.round(w / 0.11))
  for (let i = 0; i < n; i++)
    m.box((s * (w * (i + 0.5))) / n, h / 2, 0, w / n - 0.008, h, 0.04, vary(col, 0.1), Skin.Wood, 0.7)
  for (const y of [0.16, h - 0.16]) m.box((s * w) / 2, y, -0.032, w * 0.92, 0.075, 0.026, vary(Wood))
  m.beam([s * w * 0.1, 0.2, -0.032], [s * w * 0.9, h - 0.2, -0.032], 0.026, vary(Wood), 0.07)
  for (const y of [0.2, h - 0.2]) {
    m.box(s * w * 0.36, y, 0.026, w * 0.72, 0.035, 0.012, 0x3d3a39)
    m.blob(s * w * 0.72, y, 0.032, 0.022, 0.022, 0.01, 0x3d3a39)
  }
}

/** Heater shield outline, centred on the origin. */
function shield(w: number, h: number): P2[] {
  const r = w / 2,
    t = h / 2
  return [
    [-r, t],
    [r, t],
    [r, t * 0.08],
    [r * 0.86, -t * 0.38],
    [r * 0.5, -t * 0.77],
    [0, -t],
    [-r * 0.5, -t * 0.77],
    [-r * 0.86, -t * 0.38],
    [-r, t * 0.08],
  ]
}
/** A horseshoe opening upwards for luck, with its nail holes. */
function horseshoe(m: Kit, x: number, y: number, z: number, r: number, col: number) {
  const pt = (t: number, k = 1): Vec => [x + Math.cos(t) * r * k, y + Math.sin(t) * r * k, z]
  const a0 = Math.PI * 0.78,
    a1 = Math.PI * 2.22,
    n = 9
  for (let i = 0; i < n; i++) {
    const t0 = a0 + ((a1 - a0) * i) / n,
      t1 = a0 + ((a1 - a0) * (i + 1)) / n
    m.beam(pt(t0), pt(t1), r * 0.3, col, r * 0.42)
  }
  for (const t of [a0, a1]) m.box(pt(t)[0], pt(t)[1] + r * 0.08, z, r * 0.42, r * 0.3, r * 0.34, tint(col, 0.9))
  for (let i = 1; i < 7; i++) {
    const t = a0 + ((a1 - a0) * (i + (i > 3 ? 0.6 : -0.6))) / 7
    const p = pt(t)
    m.box(p[0], p[1], z + r * 0.16, r * 0.09, r * 0.09, r * 0.04, Ink)
  }
}
/** A tournament lance painted in spiral bands, with an iron tip and a
 * swallow-tailed pennon that flies along `fly`. */
function lance(m: Kit, a: Vec, b: Vec, r: number, side: number, fly: Vec, guard = true) {
  const n = 8,
    dir = unit(sub(b, a)),
    col = banner(side)
  for (let i = 0; i < n; i++) {
    const t = r * (1 - 0.35 * (i / n))
    m.beam(lerp(a, b, i / n), lerp(a, b, (i + 1) / n), t, i % 2 ? Cream : col, t)
  }
  m.beam(b, add(b, mul(dir, 0.1)), r * 0.7, Metal, r * 0.7)
  m.blob(...add(b, mul(dir, 0.11)), r * 0.45, r * 0.45, r * 0.45, 0xb9bdc0)
  if (guard) {
    const g = lerp(a, b, 0.2)
    m.blob(g[0], g[1], g[2], r * 2.3, r * 1.1, r * 2.3, Metal, 0.7)
  }
  const p1 = sub(b, mul(dir, 0.03)),
    p2 = sub(b, mul(dir, 0.15))
  const f = mul(unit(fly), 0.16),
    b1 = add(p1, f),
    b2 = add(p2, mul(f, 0.92)),
    bm = lerp(b1, b2, 0.5)
  m.quad(p2, b2, b1, p1, col, Skin.Fabric)
  m.tri(b1, bm, add(b1, add(mul(f, 0.62), mul(dir, -0.015))), col, Skin.Fabric)
  m.tri(bm, b2, add(b2, add(mul(f, 0.55), mul(dir, -0.03))), Gold, Skin.Fabric)
  m.beam(p1, p2, r * 0.6, Gold)
}

/** Head and neck of a horse leaning out of its stall. The origin is the door
 * plane at ground level, +Z is outside. Proportions follow the caravan horse. */
/** A smooth tube through stations along the YZ plane. Each station is an
 * ellipse, rx wide along x and ry deep across the axis. The ends are domed. */
function tube(m: Kit, pts: Vec[], rx: number[], ry: number[], col: number, n = 10) {
  const last = pts.length - 1
  const axis = (i: number) => unit(sub(pts[Math.min(i + 1, last)], pts[Math.max(i - 1, 0)]))
  const rings = pts.map((p, i) => {
    const v = unit(cross(axis(i), [1, 0, 0]))
    return Array.from({ length: n }, (_, j) => {
      const c = Math.cos((j / n) * Math.PI * 2),
        s = Math.sin((j / n) * Math.PI * 2)
      return {
        p: add(p, add([c * rx[i], 0, 0], mul(v, s * ry[i]))),
        n: unit(add([c / rx[i], 0, 0], mul(v, s / ry[i]))),
      }
    })
  })
  type Pt = { p: Vec; n: Vec }
  const skin = (q: Pt[]) => {
    const g = cross(sub(q[1].p, q[0].p), sub(q[2].p, q[0].p)),
      r = q.reduce((acc, x) => add(acc, x.n), [0, 0, 0] as Vec)
    if (g[0] * r[0] + g[1] * r[1] + g[2] * r[2] < 0) q.reverse()
    const uv: P2[] =
      q.length === 4
        ? [
            [0, 1],
            [1, 1],
            [1, 0],
            [0, 0],
          ]
        : [
            [0, 1],
            [1, 1],
            [0.5, 0],
          ]
    m.face(
      q.map(x => x.p),
      col,
      Skin.Plain,
      uv,
      q.map(x => 0.8 + 0.2 * Math.max(0, x.n[1])),
      q.map(x => x.n)
    )
  }
  for (let i = 0; i < last; i++)
    for (let j = 0; j < n; j++) skin([rings[i][j], rings[i][(j + 1) % n], rings[i + 1][(j + 1) % n], rings[i + 1][j]])
  for (const [i, sgn] of [
    [0, -1],
    [last, 1],
  ]) {
    const d = mul(axis(i), sgn),
      tip = { p: add(pts[i], mul(d, Math.min(rx[i], ry[i]) * 0.7)), n: d }
    for (let j = 0; j < n; j++) skin([rings[i][j], rings[i][(j + 1) % n], tip])
  }
}
function horse(m: Kit, coat: number, mane: number, muzzle: number, side: number, ornate: boolean, body: boolean) {
  const under = tint(coat, 0.86),
    strap = leather,
    band = banner(side)
  if (body) {
    m.blob(0, 0.8, -0.66, 0.24, 0.3, 0.46, coat, 0.55, 0.02)
    m.blob(0, 0.9, -0.3, 0.21, 0.28, 0.24, coat, 0.65, 0.015)
  }
  // Neck and face are smooth tubes, tapering from the crest to the muzzle.
  tube(
    m,
    [
      [0, 0.88, -0.42],
      [0, 1.0, -0.2],
      [0, 1.12, -0.02],
      [0, 1.24, 0.1],
    ],
    [0.13, 0.12, 0.105, 0.095],
    [0.2, 0.18, 0.15, 0.11],
    coat
  )
  m.blob(0, 1.0, -0.04, 0.1, 0.15, 0.13, under, 0.75, 0.01, Skin.Plain, true)
  // The mane falls to the right, a forelock spills between the ears.
  m.beam([0.03, 1.1, -0.44], [0.03, 1.36, 0.06], 0.07, mane, 0.08)
  for (let i = 0; i < 6; i++) {
    const t = i / 5,
      top: Vec = [0.055, 1.1 + 0.25 * t, -0.42 + 0.46 * t]
    m.beam(top, add(top, [0.05, -0.15 + 0.03 * t, -0.025]), 0.026, tint(mane, 0.9 + 0.12 * (i % 2)), 0.05)
  }
  m.beam([0, 1.42, 0.12], [0, 1.31, 0.24], 0.06, mane, 0.035)
  // Poll, cheek and the long face down to a soft muzzle with a white blaze.
  const face: Vec[] = [
    [0, 1.35, 0.1],
    [0, 1.28, 0.18],
    [0, 1.2, 0.28],
    [0, 1.12, 0.38],
    [0, 1.065, 0.455],
  ]
  const fx = [0.095, 0.118, 0.108, 0.096, 0.088],
    fy = [0.085, 0.112, 0.1, 0.09, 0.083]
  tube(m, face, fx, fy, coat)
  m.blob(0, 1.15, 0.1, 0.105, 0.115, 0.115, under, 0.78, 0.01, Skin.Plain, true)
  m.blob(0, 1.045, 0.465, 0.09, 0.083, 0.088, muzzle, 0.85, 0.01, Skin.Plain, true)
  m.blob(0, 0.99, 0.42, 0.06, 0.04, 0.06, tint(muzzle, 0.9), 0.85, 0, Skin.Plain, true)
  m.beam([-0.055, 0.998, 0.515], [0.055, 0.998, 0.515], 0.006, Ink, 0.008)
  const front = (i: number, k = 0.004) => {
    const d = unit(sub(face[Math.min(i + 1, 4)], face[Math.max(i - 1, 0)]))
    return add(face[i], mul(unit(cross(d, [1, 0, 0])), fy[i] + k))
  }
  m.beam(front(1), front(4, -0.004), 0.04, 0xfbf6ec, 0.012)
  m.blob(...front(1, -0.008), 0.05, 0.04, 0.03, 0xfbf6ec, 0.95)
  for (const s of [-1, 1]) {
    m.blob(s * 0.04, 1.062, 0.545, 0.018, 0.022, 0.012, Ink)
    m.blob(s * 0.114, 1.285, 0.205, 0.024, 0.026, 0.022, Ink)
    m.blob(s * 0.126, 1.295, 0.217, 0.008, 0.008, 0.007, 0xfdf6e6)
    m.beam([s * 0.103, 1.318, 0.18], [s * 0.13, 1.31, 0.235], 0.012, tint(coat, 0.7), 0.012)
    // Pricked ears, cupped towards the road.
    const base: Vec[] = [
      [s * 0.035, 1.39, 0.105],
      [s * 0.09, 1.385, 0.13],
      [s * 0.07, 1.39, 0.07],
    ]
    const tip: Vec = [s * 0.08, 1.51, 0.115]
    m.tri(base[0], base[1], tip, coat)
    m.tri(base[1], base[2], tip, under)
    m.tri(base[2], base[0], tip, coat)
    m.tri(lerp(base[0], tip, 0.12), lerp(base[1], tip, 0.12), lerp(tip, base[2], 0.25), tint(coat, 0.55))
  }
  // Halter in leather with the team colour on browband and noseband.
  m.beam([-0.122, 1.37, 0.14], [0.122, 1.37, 0.14], 0.028, band, 0.026)
  const ring = lerp(face[2], face[3], 0.5),
    d = unit(sub(face[3], face[2])),
    v = unit(cross(d, [1, 0, 0])),
    rw = (fx[2] + fx[3]) / 2 + 0.012,
    rh = (fy[2] + fy[3]) / 2 + 0.012
  const loop = (a: number) => add(ring, add([Math.cos(a) * rw, 0, 0], mul(v, Math.sin(a) * rh)))
  for (let i = 0; i < 10; i++) {
    const a0 = (i / 10) * Math.PI * 2,
      a1 = ((i + 1) / 10) * Math.PI * 2
    m.beam(loop(a0), loop(a1), 0.026, Math.sin((a0 + a1) / 2) > 0.2 ? band : strap, 0.03)
  }
  for (const s of [-1, 1]) {
    const cheek = loop(s > 0 ? 0 : Math.PI)
    m.beam(cheek, [s * 0.12, 1.36, 0.12], 0.026, strap, 0.022)
    m.beam([s * 0.12, 1.36, 0.12], [s * 0.1, 1.11, 0.02], 0.024, strap, 0.02)
    m.blob(...cheek, 0.02, 0.02, 0.02, Gold)
  }
  m.blob(...loop(-Math.PI / 2), 0.022, 0.022, 0.022, Gold)
  if (ornate)
    for (let i = 0; i < 7; i++)
      for (const s of [-1, 1])
        m.blob(
          s * (0.098 + 0.012 * (i % 2)),
          1.0 + 0.032 * i + 0.02 * (i % 3),
          -0.26 + 0.05 * i,
          0.026,
          0.026,
          0.026,
          tint(coat, 0.87)
        )
}

function bale(m: Kit, x: number, y: number, z: number, yaw: number, s = 1) {
  m.at(x, y, z, yaw, () => {
    m.box(0, 0.15 * s, 0, 0.5 * s, 0.3 * s, 0.32 * s, vary(hay), Skin.Straw, 0.72)
    for (const i of [-1, 1]) m.box(i * 0.13 * s, 0.15 * s, 0, 0.025 * s, 0.308 * s, 0.33 * s, 0xa2805a)
    for (let i = 0; i < 4; i++)
      m.beam(
        [rng.n(-0.2, 0.2) * s, 0.3 * s, rng.n(-0.13, 0.13) * s],
        [rng.n(-0.24, 0.24) * s, rng.n(0.3, 0.33) * s, rng.n(-0.16, 0.16) * s],
        0.012,
        tint(hay, 1.1)
      )
  })
}
function heap(m: Kit, x: number, z: number, n = 10, r = 0.27) {
  for (let i = 0; i < n; i++) {
    const a = i * 2.39,
      d = r * Math.sqrt((i + 0.5) / n)
    m.blob(
      x + Math.sin(a) * d,
      0.08 + (r - d) * 0.9 + rng.n(0, 0.06),
      z + Math.cos(a) * d,
      rng.n(0.16, 0.22),
      rng.n(0.12, 0.17),
      rng.n(0.16, 0.22),
      tint(hay, rng.n(0.84, 1.08)),
      0.6,
      0.2,
      Skin.Straw,
      true
    )
  }
  for (let i = 0; i < 14; i++) {
    const a = rng.n(0, 6.28),
      d = rng.n(0.1, r + 0.12),
      p: Vec = [x + Math.sin(a) * d, 0.05 + Math.max(0, r - d) * 1.1, z + Math.cos(a) * d]
    m.beam(p, add(p, [rng.n(-0.13, 0.13), rng.n(-0.02, 0.07), rng.n(-0.13, 0.13)]), 0.011, tint(hay, 1.12))
  }
}
function trough(m: Kit, x: number, z: number) {
  const w = 0.84,
    d = 0.32
  m.at(x, 0, z, 0, () => {
    for (const s of [-1, 1]) {
      m.box(0, 0.19, s * (d / 2 - 0.022), w, 0.23, 0.044, vary(Oak), Skin.Board, 0.78)
      m.box(s * (w / 2 - 0.022), 0.19, 0, 0.044, 0.23, d - 0.088, vary(Oak), Skin.Board, 0.78)
      m.box(s * (w / 2 - 0.11), 0.045, 0, 0.075, 0.09, d + 0.1, Wood)
      for (const t of [-1, 1]) m.box(s * (w / 2 - 0.15), 0.19, t * (d / 2 + 0.006), 0.032, 0.235, 0.012, Metal)
    }
    m.box(0, 0.09, 0, w - 0.06, 0.03, d - 0.06, Wood)
    m.box(0, 0.262, 0, w - 0.088, 0.012, d - 0.088, water)
    m.quad([-0.22, 0.27, 0.02], [0.12, 0.27, 0.05], [0.13, 0.27, 0.03], [-0.21, 0.27, 0.0], 0x9fc6d2)
  })
}

/** The lancers' practice target: a turning arm with a shield on one end and a
 * swinging sandbag on the other, on a post with splayed feet. */
function quintain(m: Kit, x: number, z: number, yaw: number, side: number) {
  m.at(x, 0, z, yaw, () => {
    for (const a of [0, Math.PI / 2]) {
      const c = Math.cos(a) * 0.3,
        s = Math.sin(a) * 0.3
      m.beam([-c, 0.04, -s], [c, 0.04, s], 0.07, Wood, 0.06)
    }
    for (const a of [0.4, 2.0, 3.6, 5.2])
      m.beam([Math.cos(a) * 0.22, 0.05, Math.sin(a) * 0.22], [0, 0.42, 0], 0.04, Wood)
    m.cylinder(0, 0, 0, 0.06, 0.05, 1.36, vary(Oak), 8, Skin.Wood, 0.75)
    m.cylinder(0, 1.3, 0, 0.075, 0.075, 0.06, Metal, 8)
    m.blob(0, 1.4, 0, 0.05, 0.04, 0.05, Gold)
    m.box(0, 1.33, 0, 0.78, 0.07, 0.075, vary(Oak), Skin.Wood)
    // Shield on the lance side, its face turned to the charging rider.
    m.at(0.36, 1.21, 0.06, 0, () => {
      const outline = shield(0.27, 0.33)
      m.face(
        outline.map(([u, v]): Vec => [u * 1.12, v * 1.1 - 0.004, 0]),
        Gold
      )
      m.face(
        outline.map(([u, v]): Vec => [u, v, 0.012]),
        banner(side)
      )
      m.box(0, 0.0, 0.021, 0.03, 0.26, 0.008, Cream)
      m.box(0, 0.07, 0.021, 0.2, 0.03, 0.008, Cream)
      m.blob(0, 0.07, 0.022, 0.022, 0.022, 0.01, Gold)
      m.box(0, 0.08, -0.03, 0.04, 0.12, 0.05, Metal)
    })
    // Sandbag on a short chain on the other side.
    m.box(-0.35, 1.25, 0, 0.012, 0.13, 0.012, Metal)
    m.blob(-0.35, 1.07, 0, 0.09, 0.12, 0.09, 0xcdb894, 0.62, 0.06, Skin.Fabric, true)
    m.cylinder(-0.35, 1.16, 0, 0.03, 0.045, 0.04, 0xa2805a, 6)
  })
}

/** Crossed lances behind the team shield with a golden horseshoe, painted
 * and nailed to the stable front. Local z = 0 is the wall face. */
function emblem(m: Kit, side: number) {
  lance(m, [-0.34, -0.43, 0.075], [0.29, 0.38, 0.075], 0.032, side, [0.12, -1, 0], false)
  lance(m, [0.34, -0.43, 0.105], [-0.29, 0.38, 0.105], 0.032, side, [-0.12, -1, 0], false)
  const outline = shield(0.42, 0.5)
  m.box(0, 0.03, 0.115, 0.36, 0.44, 0.03, Dark)
  m.face(
    outline.map(([u, v]): Vec => [u * 1.1, v * 1.08 - 0.005, 0.132]),
    Gold
  )
  m.face(
    outline.map(([u, v]): Vec => [u, v, 0.142]),
    banner(side),
    Skin.Board
  )
  // A cream chief across the top, the horseshoe below it.
  m.face(
    [
      [-0.21, 0.165, 0.147],
      [0.21, 0.165, 0.147],
      [0.21, 0.25, 0.147],
      [-0.21, 0.25, 0.147],
    ],
    Cream
  )
  for (const x of [-0.11, 0, 0.11]) m.blob(x, 0.207, 0.152, 0.022, 0.022, 0.006, banner(side))
  horseshoe(m, 0, -0.04, 0.16, 0.12, 0xf3cf6e)
}

/** One of the gable ends, framed in its own frame with local z = 0 on the
 * wall face. s = 1 is the paddock side. */
function end(m: HouseKit, s: number, side: number, ornate: boolean) {
  // Local x for a world z on this wall.
  const lx = (z: number) => -s * (z - mid)
  const span = (a: number, b: number): P2 => [Math.min(lx(a), lx(b)), Math.max(lx(a), lx(b))]
  const [g0, g1] = span(back + thick, front - thick),
    [u0, u1] = span(back + thick, jetty - thick),
    [o0, o1] = span(back, front),
    hatch = lx(-0.5)
  const holes: Rect[] = s > 0 ? [[hatch - 0.25, hatch + 0.25, 0.82, 1.36]] : []
  footing(m, g0, g1, [], o0, o1, 0.057)
  wall(m, g0, g1, plinth, floor, holes)
  for (const z of [front - 0.055, back + 0.055]) post(m, lx(z), plinth, floor)
  rail(m, o0, o1, 0.25)
  rail(m, o0, o1, floor - 0.045)
  if (s > 0) {
    // Stall hatch towards the paddock, its shutter propped open on a stick.
    for (const x of [hatch - 0.31, hatch + 0.31]) post(m, x, plinth, floor)
    rail(m, hatch - 0.31, hatch + 0.31, 0.79)
    rail(m, hatch - 0.31, hatch + 0.31, 1.4)
    brace(m, lx(back + 0.055) + 0.06 * s, 0.3, hatch + 0.36, 1.32)
    brace(m, lx(front - 0.055) - 0.06 * s, 0.3, hatch - 0.36, 1.32)
    const hinge = 1.44,
      ang = 1.05,
      l = 0.52
    const lo: Vec = [0, hinge - Math.cos(ang) * l, 0.04 + Math.sin(ang) * l]
    for (let i = 0; i < 5; i++) {
      const a = hatch - 0.27 + i * 0.108,
        b = a + 0.1
      m.face(
        [
          [a, lo[1], lo[2]],
          [b, lo[1], lo[2]],
          [b, hinge, 0.04],
          [a, hinge, 0.04],
        ],
        vary(Oak, 0.1),
        Skin.Wood,
        undefined,
        [0.75, 0.75, 1, 1]
      )
    }
    for (const t of [0.25, 0.8])
      m.beam(
        [hatch - 0.27, hinge - Math.cos(ang) * l * t, 0.02 + Math.sin(ang) * l * t],
        [hatch + 0.27, hinge - Math.cos(ang) * l * t, 0.02 + Math.sin(ang) * l * t],
        0.024,
        Wood,
        0.06
      )
    m.beam([hatch + 0.2, 0.83, 0.04], [hatch + 0.2, lo[1] + 0.02, lo[2] - 0.02], 0.025, Oak)
    m.box(hatch, 0.8, 0.04, 0.62, 0.05, 0.12, vary(Oak), Skin.Wood)
    if (ornate) m.at(hatch, 0, 0, -0.42 * s, () => horse(m, 0x7a4426, Ink, 0x3a2a22, side, ornate, false))
  } else {
    post(m, lx(-0.38), plinth, floor)
    brace(m, lx(-0.38) + 0.07, 0.3, lx(back + 0.055) - 0.06, 1.32)
    windowBox(m, lx(0.06), 0.98, 0, 0.32, 0.38)
    if (ornate) {
      m.box(lx(0.06), 0.71, 0.11, 0.46, 0.11, 0.17, 0x9b4424, Skin.Board, 0.65)
      flowers(m, lx(0.06), 0.77, 0.11, 6, 9)
    }
    // Rack of tournament lances against the wall.
    const r0 = lx(-1.18),
      r1 = lx(-0.4)
    for (const y of [0.32, 1.32]) {
      m.box((r0 + r1) / 2, y, 0.1, Math.abs(r1 - r0) + 0.1, 0.07, 0.05, vary(Oak), Skin.Wood)
      for (const x of [r0, r1]) m.box(x, y, 0.06, 0.05, 0.05, 0.07, Metal)
    }
    for (let i = 0; i < 4; i++) {
      const x = r0 + ((r1 - r0) * (i + 0.5)) / 4
      m.box(x, 1.36, 0.1, 0.022, 0.08, 0.07, Dark)
      lance(m, [x, 0.04, 0.17], [x + 0.03 * (i - 1.5), 2.12 + 0.05 * (i % 2), 0.1], 0.032, side, [0.35, -0.12, 0.94])
    }
  }
  // Upper storey: a shuttered loft window between two short braces.
  const sh = s > 0 ? 0x4a6a58 : 0x48677a
  wall(m, u0, u1, loft, eave, [])
  for (const x of [lx(jetty - 0.055), lx(back + 0.055), -0.55, 0.55]) post(m, x, loft, eave - 0.08)
  rail(m, lx(back), lx(jetty - 0.1), loft + 0.045)
  rail(m, lx(back), lx(jetty - 0.1), eave - 0.05, 0.07)
  for (const t of [-1, 1]) brace(m, t * 0.61, loft + 0.08, t * 0.86, eave - 0.1)
  windowBox(m, 0, 2.03, 0, 0.36, 0.42, sh)
  // Gable with king post, collar, raking struts and an owl hole.
  const owl: Rect = [-0.075, 0.075, 3.06, 3.21]
  gable(m, jetty - mid, eave, ridge, [owl])
  m.face(
    [
      [-0.1, 3.0, -0.12],
      [0.1, 3.0, -0.12],
      [0.1, 3.3, -0.12],
      [-0.1, 3.3, -0.12],
    ],
    gloom
  )
  post(m, 0, eave, 3.04, 0.1)
  m.box(0, 3.3, 0.02, 0.1, 0.12, 0.07, vary(frame), Skin.Wood)
  rail(m, -0.42, 0.42, 2.95)
  rail(m, -0.92, 0.92, eave + 0.03, 0.07)
  for (const t of [-1, 1]) {
    brace(m, t * 0.82, eave + 0.07, t * 0.1, 2.9)
    m.beam([t * 0.92, eave + 0.04, 0.018], [0, ridge - 0.05, 0.018], 0.06, vary(frame), 0.09)
  }
  m.box(0, 3.035, 0.06, 0.2, 0.035, 0.08, Oak)
}

export function stable(side: number, ornate: boolean): HouseKit {
  const m = new HouseKit()
  rng = new Random(443 + side * 71 + (ornate ? 5 : 0))

  // ---- Ground storey, front: broad stall gate and a horse's stable door.
  const gate: Rect = [-1.35, -0.35, -0.3, 1.36],
    stall: Rect = [0.55, 1.15, -0.3, 1.4]
  m.at(0, 0, front, 0, () => {
    footing(m, -half, half, [gate, stall], -half - 0.058, half + 0.058)
    wall(m, -half, half, plinth, floor, [gate, stall])
    for (const x of [-half + 0.055, -1.41, -0.29, 0.49, 1.21, half - 0.055]) post(m, x, plinth, floor)
    for (const [a, b] of [
      [-half, -1.35],
      [-0.35, 0.55],
      [1.15, half],
    ])
      rail(m, a, b, 0.25)
    rail(m, -half, half, floor - 0.045)
    rail(m, -0.35, 0.55, 0.62)
    brace(m, -0.23, 0.31, 0.05, 0.57)
    brace(m, 0.43, 0.31, 0.15, 0.57)
    brace(m, 1.27, 0.32, 1.54, 1.52)
    m.box(-0.85, 1.405, 0.025, 1.24, 0.1, 0.08, vary(frame), Skin.Wood)
    m.box(0.85, 1.445, 0.025, 0.84, 0.1, 0.08, vary(frame), Skin.Wood)
    horseshoe(m, -0.85, 1.4, 0.075, 0.05, 0x8b8e90)
    // Threshold and a cobbled apron trodden by the horses.
    m.box(-0.85, 0.02, -0.06, 1.0, 0.06, 0.14, vary(Oak), Skin.Wood)
    for (let i = 0; i < 14; i++) {
      const x = -1.27 + (i % 5) * 0.21 + (Math.floor(i / 5) % 2) * 0.1,
        z = 0.08 + Math.floor(i / 5) * 0.15
      if (x > -0.4) continue
      m.blob(x, 0.0, z, 0.1, 0.045, 0.07, tint(stoneCol, rng.n(0.82, 1.02)), 0.8, 0.1, Skin.Rock)
    }
    // The open gate leaves.
    m.at(-1.35, 0.06, 0.035, -2.6, () => leaf(m, 0.5, 1.24, 1))
    m.at(-0.35, 0.06, -thick - 0.03, -1.74, () => leaf(m, 0.5, 1.24, -1))
    // Stable door: the lower half shut, the upper half swung inwards.
    m.at(0.55, 0.02, -0.035, 0, () => leaf(m, 0.6, 0.78, 1))
    m.box(0.85, 0.82, -0.02, 0.66, 0.05, 0.09, vary(Oak), Skin.Wood)
    m.box(1.03, 0.6, 0.0, 0.1, 0.03, 0.02, Metal)
    m.at(0.55, 0.84, -0.13, 1.4, () => leaf(m, 0.58, 0.54, 1))
    m.at(0.85, 0, 0, -0.32, () => horse(m, 0xdbd5cb, 0x6c645c, 0x6e635d, side, ornate, true))
    m.at(0.1, 1.07, 0, 0, () => emblem(m, side))
    if (ornate) {
      m.box(-1.5, 1.6, 0.12, 0.012, 0.09, 0.012, Metal)
      lantern(m, -1.5, 1.42, 0.12)
    }
  })

  // ---- Jetty: the floor joists of the hayloft carry it over the yard.
  m.box(
    0,
    (floor + loft) / 2,
    (back + front) / 2,
    2 * half + 0.04,
    loft - floor,
    front - back + 0.04,
    vary(Dark),
    Skin.Wood
  )
  for (let i = 0; i < 11; i++) {
    const x = -1.55 + i * 0.31
    m.box(x, floor + 0.039, front + 0.08, 0.075, 0.071, 0.18, vary(frame), Skin.Wood)
  }
  for (const x of [-1.41, -0.29, 0.49, 1.21])
    m.beam([x, 1.3, front + 0.035], [x, floor - 0.005, jetty - 0.02], 0.07, vary(frame), 0.07)

  // ---- Hayloft storey, front.
  const door: Rect = [-0.28, 0.28, 1.76, 2.52],
    hatch: Rect = [-0.13, 0.13, 2.64, 2.88]
  m.at(0, 0, jetty, 0, () => {
    wall(m, -half, half, loft, eave, [door])
    for (const x of [-half + 0.055, -0.94, 0.94, half - 0.055]) post(m, x, loft, 2.26)
    for (const x of [-0.34, 0.34]) post(m, x, loft, 2.6)
    rail(m, -half, half, loft + 0.035, 0.07)
    for (const s of [-1, 1]) {
      m.box(s * 0.95, 2.25, 0.015, 1.4, 0.07, 0.06, vary(frame), Skin.Wood)
      saltire(m, s * 1.54, s * 0.995, loft + 0.07, 2.215)
      saltire(m, s * 0.885, s * 0.395, loft + 0.07, 2.215)
    }
    // Cross gable over the hayloft door, with a hatch for the upper loft.
    gable(m, dw, eave, dtop, [door, hatch])
    m.box(0, 2.56, 0.025, 0.86, 0.08, 0.075, vary(frame), Skin.Wood)
    for (const x of [-0.18, 0.18]) post(m, x, 2.6, 2.92, 0.07)
    m.box(0, 2.9, 0.02, 0.44, 0.06, 0.07, vary(frame), Skin.Wood)
    post(m, 0, 2.93, dtop - 0.08, 0.08)
    for (const s of [-1, 1]) {
      m.beam([s * (dw - 0.02), eave + 0.02, 0.018], [0, dtop - 0.04, 0.018], 0.062, vary(frame), 0.08)
      brace(m, s * 0.4, 2.6, s * 0.2, 2.85)
    }
    // Loft door leaves folded back, loose hay spilling over the sill.
    m.at(-0.4, door[2], 0.075, -2.85, () => leaf(m, 0.32, 0.76, 1))
    m.at(0.4, door[2], 0.075, 2.85, () => leaf(m, 0.32, 0.76, -1))
    m.box(0, door[2] - 0.02, 0.05, 0.7, 0.05, 0.17, vary(Oak), Skin.Wood)
    m.at(-0.15, hatch[2], 0.04, -2.55, () => leaf(m, 0.26, 0.24, 1))
    m.box(0, hatch[2] - 0.015, 0.035, 0.32, 0.04, 0.1, vary(Oak), Skin.Wood)
    for (let i = 0; i < 5; i++)
      m.blob(
        -0.18 + i * 0.09,
        door[2] + 0.05 + (i % 2) * 0.03,
        0.04 + (i % 3) * 0.04,
        0.09,
        0.07,
        0.09,
        tint(hay, rng.n(0.9, 1.06)),
        0.65,
        0.22,
        Skin.Straw,
        true
      )
    for (let i = 0; i < 8; i++) {
      const x = rng.n(-0.25, 0.25)
      m.beam(
        [x, door[2] + 0.04, 0.08],
        [x + rng.n(-0.06, 0.06), door[2] - rng.n(0.04, 0.16), rng.n(0.12, 0.2)],
        0.012,
        tint(hay, 1.1)
      )
    }
    m.blob(0, hatch[2] + 0.04, 0.0, 0.1, 0.06, 0.08, hay, 0.65, 0.25, Skin.Straw, true)
    m.beam([0.04, hatch[2] + 0.03, 0.04], [0.09, hatch[2] - 0.08, 0.1], 0.012, tint(hay, 1.1))
    // Hoist beam with its pulley, rope and a bale on the way up.
    m.box(0, 3.02, (nose - jetty - 0.07) / 2, 0.09, 0.09, nose - jetty + 0.23, vary(frame), Skin.Wood)
    m.box(0, 2.96, nose - jetty - 0.04, 0.05, 0.05, 0.05, Metal)
    m.at(0, 2.88, nose - jetty - 0.04, Math.PI / 2, () => wheel(m, 0, 0, 0, 0.07))
    const rope = 0xc4ab7c
    m.beam([0, 2.88, nose - jetty + 0.03], [0, 1.95, nose - jetty + 0.03], 0.016, rope)
    m.beam([0, 2.88, nose - jetty - 0.11], [0.42, 1.95, 0.05], 0.014, rope)
    m.box(0.42, 1.92, 0.035, 0.1, 0.03, 0.04, Metal)
    bale(m, 0, 1.64, nose - jetty + 0.03, 0.3, 0.72)
    for (const s of [-1, 1])
      m.beam([s * 0.12, 1.89, nose - jetty + 0.03], [0, 1.96, nose - jetty + 0.03], 0.012, rope)
  })
  // Struts carry the hood of the cross gable.
  for (const s of [-1, 1])
    m.beam([s * 0.7, 1.88, jetty + 0.02], [s * 0.79, lip - 0.09, nose - 0.06], 0.06, vary(frame), 0.06)

  // ---- Back wall with barred vents below and shuttered loft windows above.
  m.at(0, 0, back, Math.PI, () => {
    const vents: Rect[] = [
      [-1.0, -0.6, 1.0, 1.3],
      [0.6, 1.0, 1.0, 1.3],
    ]
    footing(m, -half, half, [], -half - 0.058, half + 0.058)
    wall(m, -half, half, plinth, floor, vents)
    for (const x of [-half + 0.055, -1.06, -0.54, 0.54, 1.06, half - 0.055]) post(m, x, plinth, floor)
    rail(m, -half, half, 0.25)
    rail(m, -half, half, floor - 0.045)
    for (const [a, b] of [
      [-1.06, -0.54],
      [0.54, 1.06],
    ]) {
      rail(m, a, b, 0.96)
      rail(m, a, b, 1.34)
      for (let i = 1; i < 4; i++) m.box(a + 0.06 + (i * 0.4) / 4, 1.15, -0.05, 0.022, 0.3, 0.022, Dark)
    }
    saltire(m, -0.48, 0.48, 0.3, 1.52)
    brace(m, -1.54, 0.3, -1.12, 1.52)
    brace(m, 1.54, 0.3, 1.12, 1.52)
    wall(m, -half, half, loft, eave, [])
    for (const x of [-half + 0.055, -0.3, 0.3, half - 0.055]) post(m, x, loft, 2.26)
    rail(m, -half, half, loft + 0.035, 0.07)
    rail(m, -half, half, 2.25, 0.07)
    saltire(m, -0.245, 0.245, loft + 0.07, 2.215)
    for (const s of [-1, 1]) windowBox(m, s * 0.9, 2.0, 0, 0.36, 0.4, 0x4a6a58)
  })

  // ---- Gable ends.
  for (const s of [-1, 1]) m.at(s * half, 0, mid, (s * Math.PI) / 2, () => end(m, s, side, ornate))

  // ---- Inside: straw floor, dark ceilings, a stall partition and a manger.
  const ix = half - thick - 0.02,
    iz0 = back + thick + 0.02,
    iz1 = front - thick - 0.02,
    uz1 = jetty - thick - 0.02
  m.quad([-ix, 0.045, iz1], [ix, 0.045, iz1], [ix, 0.045, iz0], [-ix, 0.045, iz0], 0x5c4a31, Skin.Straw)
  m.quad([-ix, floor - 0.02, iz0], [ix, floor - 0.02, iz0], [ix, floor - 0.02, iz1], [-ix, floor - 0.02, iz1], gloom)
  m.quad(
    [-ix, loft + 0.01, uz1],
    [ix, loft + 0.01, uz1],
    [ix, loft + 0.01, iz0],
    [-ix, loft + 0.01, iz0],
    0x5e4b31,
    Skin.Straw
  )
  m.quad([-ix, eave - 0.01, iz0], [ix, eave - 0.01, iz0], [ix, eave - 0.01, uz1], [-ix, eave - 0.01, uz1], gloom)
  m.box(0.4, 0.58, (iz0 + 0.06) / 2, 0.05, 1.06, 0.06 - iz0, 0x3b2a1e, Skin.Board, 0.6)
  m.box(0.4, 0.78, 0.06, 0.08, 1.46, 0.08, 0x46301f, Skin.Wood)
  m.box(-0.85, 0.55, iz0 + 0.14, 0.9, 0.3, 0.26, 0x3e2b1e, Skin.Board, 0.7)
  for (let i = 0; i < 7; i++)
    m.beam([-1.22 + i * 0.12, 0.95, iz0 + 0.04], [-1.22 + i * 0.12, 1.35, iz0 + 0.26], 0.02, 0x4a3524)
  m.blob(-0.85, 1.05, iz0 + 0.12, 0.38, 0.12, 0.09, tint(hay, 0.55), 0.7, 0.2, Skin.Straw)
  for (let i = 0; i < 6; i++)
    m.blob(-1.2 + i * 0.14, 0.07, rng.n(-0.6, 0.1), 0.12, 0.04, 0.1, tint(hay, 0.5), 0.8, 0.2, Skin.Straw)
  if (ornate) {
    m.blob(-1.25, 1.0, iz0 + 0.1, 0.13, 0.07, 0.1, 0x6a3a22, 0.7)
    m.box(-1.25, 0.93, iz0 + 0.12, 0.2, 0.18, 0.02, banner(side))
  }
  // Bales stacked in the hayloft behind the door.
  for (let i = 0; i < 5; i++)
    bale(m, -0.42 + (i % 3) * 0.4, loft + 0.01 + Math.floor(i / 3) * 0.3, 0.16, 0.08 * (i % 2), 0.9)
  // Lining under the cross gable, seen through the hayloft door.
  {
    const z = 0.25,
      e = 0.05
    const y = (x: number) => dtop - e - Math.abs(x) * dpitch
    m.face(
      [
        [-0.58, eave - 0.01, z],
        [0.58, eave - 0.01, z],
        [0.58, y(0.58), z],
        [0, y(0), z],
        [-0.58, y(0.58), z],
      ],
      gloom
    )
    for (const s of [-1, 1])
      m.quad([0, y(0), z], [0, y(0), jetty - 0.02], [s * 0.58, y(0.58), jetty - 0.02], [s * 0.58, y(0.58), z], gloom)
  }

  // ---- Roof of red shingles with a cross gable over the hayloft door.
  const rows = 8,
    cut = (f: number) => (f < fk ? (deave - 0.06) * (1 - f / fk) : 0)
  const fore: Slope = { e: [0, lip, ez], a: [1, 0, 0], s: [0, ridge - lip, mid - ez] },
    rear: Slope = { e: [0, lip, back - over], a: [1, 0, 0], s: [0, ridge - lip, mid - back + over] }
  shingles(
    m,
    fore,
    () => -wide,
    f => -cut(f),
    [fk],
    rows,
    -wide,
    1
  )
  shingles(m, fore, cut, () => wide, [fk], rows, -wide, 1)
  shingles(
    m,
    rear,
    () => -wide,
    () => wide,
    [],
    rows,
    -wide,
    2
  )
  for (const s of [-1, 1]) {
    const sl: Slope = { e: [s * deave, lip, nose], a: [0, 0, -1], s: [-s * deave, dtop - lip, 0] }
    shingles(
      m,
      sl,
      () => 0,
      // Run on under the main roof, so the valley closes without a seam.
      f => nose - ez - f * (knot - ez) + 0.08,
      [],
      6,
      0,
      3
    )
  }
  cap(m, [-wide - 0.04, ridge, mid], [wide + 0.04, ridge, mid], 0.125, 0.125 * pitch - 0.03)
  cap(m, [0, dtop, nose + 0.03], [0, dtop, knot - 0.04], 0.11, 0.11 * dpitch - 0.03)
  // Barge boards, fascias and rafter feet.
  for (const s of [-1, 1]) {
    const x = s * (wide - 0.026)
    m.beam([x, lip - 0.075, ez + 0.01], [x, ridge - 0.07, mid], 0.05, vary(frame), 0.16)
    m.beam(
      [x + s * 0.006, lip - 0.075, back - over - 0.01],
      [x + s * 0.006, ridge - 0.07, mid],
      0.05,
      vary(frame),
      0.16
    )
    m.beam([s * wide, lip - 0.05, ez - 0.005], [s * deave, lip - 0.05, ez - 0.005], 0.045, vary(frame), 0.1)
    m.beam([s * deave, lip - 0.056, nose - 0.01], [s * deave, lip - 0.056, ez - 0.01], 0.045, vary(frame), 0.1)
    for (const x0 of [0.98, 1.3, 1.62]) {
      m.beam([s * x0, eave - 0.1, jetty], [s * x0, lip - 0.07, ez - 0.03], 0.055, vary(frame), 0.07)
      m.beam([s * x0, eave - 0.1, back], [s * x0, lip - 0.07, back - over + 0.03], 0.055, vary(frame), 0.07)
    }
    for (const x0 of [-0.6, 0, 0.6])
      m.beam([s * x0, eave - 0.1, back], [s * x0, lip - 0.07, back - over + 0.03], 0.055, vary(frame), 0.07)
    m.box(s * 0.42, 2.6, (jetty + nose) / 2 - 0.01, 0.06, 0.07, nose - jetty + 0.02, vary(frame), Skin.Wood)
  }
  m.beam([wide, lip - 0.05, back - over - 0.005], [-wide, lip - 0.05, back - over - 0.005], 0.045, vary(frame), 0.1)
  // Barge boards of the cross gable end in two crossed horse heads.
  for (const s of [-1, 1]) {
    const z = nose - 0.02 - (s > 0 ? 0.03 : 0)
    const a: Vec = [s * deave, lip - 0.07, z],
      b: Vec = [0, dtop - 0.07, z]
    const dir = unit(sub(b, a)),
      neck = add(b, mul(dir, 0.25))
    m.beam(a, add(b, mul(dir, 0.02)), 0.045, vary(frame), 0.15)
    m.beam(sub(b, mul(dir, 0.03)), neck, 0.04, vary(frame), 0.11)
    const out = unit([-s, -0.55, 0]),
      muzzle = add(neck, mul(out, 0.13))
    m.beam(neck, muzzle, 0.04, vary(frame), 0.075)
    m.tri(add(neck, [0, 0.03, 0.022]), add(neck, [s * 0.05, 0.03, 0.022]), add(neck, [s * 0.04, 0.12, 0.022]), frame)
    m.tri(
      add(neck, [0, 0.03, -0.022]),
      add(neck, [s * 0.04, 0.12, -0.022]),
      add(neck, [s * 0.05, 0.03, -0.022]),
      frame
    )
    m.blob(neck[0] - s * 0.035, neck[1] - 0.005, z + 0.024, 0.011, 0.011, 0.006, Gold)
    m.blob(neck[0] - s * 0.035, neck[1] - 0.005, z - 0.024, 0.011, 0.011, 0.006, Gold)
  }

  // ---- Yard: trough, hay, the lancers' paddock with its quintain.
  trough(m, 0.12, front + 0.42)
  heap(m, -1.6, 1.15)
  m.beam([-1.5, 0.22, 1.2], [-1.24, 1.02, 1.42], 0.03, Oak)
  for (const t of [-1, 0, 1])
    m.beam([-1.5 + t * 0.035, 0.22, 1.2 - t * 0.02], [-1.53 + t * 0.045, 0.05, 1.17 - t * 0.03], 0.013, Metal)
  bale(m, -1.96, 0, 0.3, Math.PI / 2)
  bale(m, -1.93, 0.3, 0.27, Math.PI / 2 + 0.12, 0.92)
  if (ornate) {
    // A saddle with a team-coloured cloth, left to air on the bales.
    m.at(-1.93, 0.6, 0.27, Math.PI / 2, () => {
      m.box(0, 0.0, 0, 0.36, 0.02, 0.34, banner(side), Skin.Fabric)
      m.box(0, -0.004, 0, 0.38, 0.012, 0.36, Gold)
      m.blob(0, 0.05, 0, 0.16, 0.05, 0.14, leather, 0.7)
      m.blob(-0.13, 0.09, 0, 0.04, 0.06, 0.12, leather, 0.7)
      m.blob(0.14, 0.1, 0, 0.04, 0.07, 0.07, tint(leather, 1.2), 0.7)
      for (const s of [-1, 1]) {
        m.box(0, -0.12, s * 0.17, 0.024, 0.22, 0.012, leather)
        m.box(0, -0.25, s * 0.18, 0.07, 0.025, 0.04, Metal)
      }
    })
    m.cylinder(0.72, 0, front + 0.36, 0.08, 0.095, 0.16, Oak, 8, Skin.Wood, 0.75)
    m.cylinder(0.72, 0.155, front + 0.36, 0.08, 0.08, 0.008, water, 8)
    m.beam([0.64, 0.17, front + 0.36], [0.8, 0.17, front + 0.36], 0.008, Metal)
    // A gilded horse turns with the wind above the ridge.
    m.cylinder(1.15, ridge + 0.03, mid, 0.02, 0.014, 0.36, Metal, 6)
    m.blob(1.15, ridge + 0.1, mid, 0.04, 0.03, 0.04, Gold)
    for (const [dx, dz] of [
      [0.12, 0],
      [0, 0.12],
    ])
      m.beam([1.15 - dx, ridge + 0.22, mid - dz], [1.15 + dx, ridge + 0.22, mid + dz], 0.012, Metal)
    m.at(1.15, ridge + 0.42, mid, 0.5, () => {
      m.blob(0, 0, 0, 0.1, 0.045, 0.025, Gold)
      m.beam([0.07, 0.01, 0], [0.12, 0.08, 0], 0.03, Gold, 0.04)
      m.beam([0.12, 0.08, 0], [0.17, 0.05, 0], 0.025, Gold, 0.03)
      m.beam([-0.08, 0.0, 0], [-0.15, -0.05, 0], 0.02, Gold)
      for (const [x, k] of [
        [-0.07, 1],
        [0.06, -1],
      ])
        m.beam([x, -0.02, 0], [x + 0.05 * k, -0.08, 0], 0.015, Gold)
    })
  }
  // Paddock rails and posts around the practice ground.
  const pad: P2[] = [
    [1.66, -1.08],
    [2.22, -0.74],
    [2.3, 0.48],
    [1.84, 1.42],
    [1.06, 1.97],
  ]
  for (let i = 0; i < pad.length; i++) {
    const [x, z] = pad[i]
    if (i !== 3) m.beam([x, -0.08, z], [x, 0.66 + 0.04 * Math.sin(i * 7), z], 0.09, vary(Wood, 0.1))
    if (i + 1 < pad.length) {
      const [x1, z1] = pad[i + 1]
      const n = Math.max(1, Math.round(Math.hypot(x1 - x, z1 - z) / 0.62))
      for (let j = 1; j < n; j++) {
        const t = j / n
        m.beam(
          [x + (x1 - x) * t, -0.08, z + (z1 - z) * t],
          [x + (x1 - x) * t, 0.6, z + (z1 - z) * t],
          0.075,
          vary(Wood, 0.1)
        )
      }
      for (const y of [0.27, 0.53]) m.beam([x, y, z], [x1, y + 0.02, z1], 0.06, vary(Oak), 0.07)
    }
  }
  m.flag(pad[3][0], 0, pad[3][1], 0.9, side)
  quintain(m, 1.56, 1.24, 0.6, side)
  barrel(m, -1.88, 0, -1.16)
  crate(m, -1.12, 0, -1.76, 0.95)
  return m
}
