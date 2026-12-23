import { roofPlane } from './shingles'
import { Kit, type Vec } from './kit'
import { HouseKit, flowers, lantern, timber } from './details'
import { Bark, Dark, Gold, Ink, Metal, Oak, Stone, Wood, banner, tint } from './palette'
import { Skin } from './materials'
import { Random, tau } from './random'
import { creeper, shrub, tussock } from './props'
import { STEPS, scaffold, yard as stores } from './rising'
import { hoist } from './minster'

/* Small Romanesque parish church, about 1200. Local layout, entrance to +Z:
 *
 *   west tower  x -1.98 .. -0.98   rhenish helm, apex 5.53, cross to ~6.0
 *   nave        x -0.98 ..  1.10   walls to 1.95, slate ridge 3.50
 *   choir       x  1.10 ..  1.55   walls to 1.50, ridge 2.38
 *   apse        centre x 1.55, radius 0.48, half cone to 2.0
 *
 * The south door sits under the eave of the long wall and looks along +Z.
 * A round churchyard wall closes everything within 2.42m of the origin.
 * All masonry is founded at -0.5, so the model forgives gently uneven ground. */

type P = [number, number]
export interface Stage {
  /** Stages finished. */
  done: number
  /** Progress in the stage under way, 0 to 3. */
  step: number
  idle: boolean
}
type Look = { skin?: Skin; ao?: number; base?: number; back?: boolean }

const wall = 0xefe5ce,
  dressed = 0xf6edd8,
  ashlar = 0xe4d6b8,
  footing = 0xa29886,
  sandstone = 0xc88a64,
  slate = 0x506277,
  lead = 0x5f676f,
  bronze = 0xcf9a4a,
  sink = -0.5,
  yard = 0.06,
  floor = 0.24
/** Metres per atlas cell, so that a stone course is 16cm on every face. */
const span = 1.3
const glass = [0x3a5cb0, 0xb3323d, 0xe3b04a, 0x3f8752, 0x74489c]

const clamp = (v: number, a: number, b: number) => Math.min(b, Math.max(a, v))
const lerp = (a: Vec, b: Vec, t: number): Vec => [
  a[0] + (b[0] - a[0]) * t,
  a[1] + (b[1] - a[1]) * t,
  a[2] + (b[2] - a[2]) * t,
]
const dist = (a: Vec, b: Vec) => Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2])

// ------------------------------------------------------------ masonry

function cut(poly: P[], axis: 0 | 1, v: number, above: boolean): P[] {
  const out: P[] = []
  for (let i = 0; i < poly.length; i++) {
    const a = poly[i],
      b = poly[(i + 1) % poly.length]
    const ia = above ? a[axis] >= v - 1e-7 : a[axis] <= v + 1e-7,
      ib = above ? b[axis] >= v - 1e-7 : b[axis] <= v + 1e-7
    if (ia) out.push(a)
    if (ia !== ib) {
      const t = (v - a[axis]) / (b[axis] - a[axis])
      out.push([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t])
    }
  }
  return out.filter((p, i) => {
    const q = out[(i + 1) % out.length]
    return Math.abs(p[0] - q[0]) + Math.abs(p[1] - q[1]) > 1e-5
  })
}

/** Convex wall patch in the local XY plane at depth z. It is cut along a
 * fixed grid, so courses line up across every patch of the same frame. */
function plate(m: Kit, poly: P[], z: number, col: number, o: Look = {}) {
  const xs = poly.map(p => p[0]),
    ys = poly.map(p => p[1])
  const i0 = Math.floor(Math.min(...xs) / span + 1e-6),
    i1 = Math.ceil(Math.max(...xs) / span - 1e-6)
  const j0 = Math.floor(Math.min(...ys) / span + 1e-6),
    j1 = Math.ceil(Math.max(...ys) / span - 1e-6)
  const n: Vec = [0, 0, o.back ? -1 : 1]
  for (let i = i0; i < i1; i++)
    for (let j = j0; j < j1; j++) {
      let q = cut(poly, 0, i * span, true)
      q = cut(q, 0, (i + 1) * span, false)
      q = cut(q, 1, j * span, true)
      q = cut(q, 1, (j + 1) * span, false)
      if (q.length < 3) continue
      if (o.back) q.reverse()
      const pts = q.map(([x, y]): Vec => [x, y, z])
      const ao = o.ao
      m.face(
        pts,
        col,
        o.skin ?? Skin.Stone,
        q.map(([x, y]): P => [x / span - i, 1 - (y / span - j)]),
        ao === undefined ? undefined : q.map(([, y]) => ao + (1 - ao) * clamp((y - (o.base ?? 0)) / 0.9, 0, 1)),
        pts.map(() => n)
      )
    }
}
const rect = (x0: number, y0: number, x1: number, y1: number): P[] => [
  [x0, y0],
  [x1, y0],
  [x1, y1],
  [x0, y1],
]

/** Coursed block standing on y0. Joints keep their size on every block. */
function block(
  m: Kit,
  x: number,
  y0: number,
  z: number,
  w: number,
  h: number,
  d: number,
  col: number,
  ao = 0.74,
  top: number | null = null
) {
  for (let j = 0; j < 4; j++) {
    const l = j % 2 ? d : w,
      f = (j % 2 ? w : d) / 2
    m.at(x, 0, z, (j * tau) / 4, () =>
      plate(m, rect(-l / 2, y0, l / 2, y0 + h), f, col, { ao, base: Math.max(y0, 0) })
    )
  }
  if (top !== null) {
    const y = y0 + h
    m.quad(
      [x - w / 2, y, z + d / 2],
      [x + w / 2, y, z + d / 2],
      [x + w / 2, y, z - d / 2],
      [x - w / 2, y, z - d / 2],
      top,
      Skin.Rock
    )
  }
}

/** Slate or tile courses of constant size over a sloping quad. */
function clad(m: Kit, a: Vec, b: Vec, c: Vec, d: Vec, col: number, skin: Skin, cell: number, ao = 1) {
  const wide = Math.max(dist(a, b), dist(d, c)) / cell,
    high = Math.max(dist(a, d), dist(b, c)) / cell
  const nx = Math.max(1, Math.round(wide)),
    ny = Math.max(1, Math.round(high))
  const du = Math.min(1, wide / nx),
    dv = Math.min(1, high / ny)
  const at = (i: number, j: number) => lerp(lerp(a, b, i / nx), lerp(d, c, i / nx), j / ny)
  for (let j = 0; j < ny; j++) {
    const lo = ao + ((1 - ao) * j) / ny,
      hi = ao + ((1 - ao) * (j + 1)) / ny
    for (let i = 0; i < nx; i++) {
      const [l, r] = (i + j) % 2 ? [du, 0] : [0, du]
      m.face(
        [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)],
        tint(col, (i * 3 + j * 5) % 4 === 1 ? 0.955 : 1),
        skin,
        [
          [l, 1],
          [r, 1],
          [r, 1 - dv],
          [l, 1 - dv],
        ],
        [lo, lo, hi, hi]
      )
    }
  }
}

/** Arc of dressed stones in the local XY plane, proud of the wall at z. */
function ring(
  m: Kit,
  cx: number,
  cy: number,
  z: number,
  r: number,
  thick: number,
  depth: number,
  paint: (i: number) => number,
  n = 12,
  a0 = 0,
  a1 = tau
) {
  const d = depth / 2
  for (let i = 0; i < n; i++) {
    const a = a0 + ((a1 - a0) * i) / n + 0.004,
      b = a0 + ((a1 - a0) * (i + 1)) / n - 0.004
    const p = (t: number, s: number, dz: number): Vec => [
      cx + Math.cos(t) * (r + s),
      cy + Math.sin(t) * (r + s),
      z + dz,
    ]
    const c = paint(i)
    m.quad(p(a, thick, d), p(a, 0, d), p(b, 0, d), p(b, thick, d), c, Skin.Plaster)
    m.quad(p(a, thick, d), p(a, thick, -d), p(b, thick, -d), p(b, thick, d), tint(c, 0.9))
    m.quad(p(b, 0, d), p(b, 0, -d), p(a, 0, -d), p(a, 0, d), tint(c, 0.74))
  }
}
const stones = (a: number, b: number) => (i: number) => tint(i % 2 ? a : b, 0.97 + 0.05 * Math.sin(i * 41))

/** Flat disc facing +Z: a convex polygon with a rim. */
function disc(m: Kit, cx: number, cy: number, z: number, r: number, depth: number, col: number, n = 12) {
  const p = (i: number, dz: number): Vec => [
    cx + Math.cos((i * tau) / n) * r,
    cy + Math.sin((i * tau) / n) * r,
    z + dz,
  ]
  const front = Array.from({ length: n }, (_, i) => p(i, depth / 2))
  m.face(
    front,
    col,
    Skin.Plaster,
    front.map(([x, y]): P => [0.5 + (x - cx) / (2.2 * r), 0.5 - (y - cy) / (2.2 * r)])
  )
  m.face(
    Array.from({ length: n }, (_, i) => p(n - i, -depth / 2)),
    tint(col, 0.9),
    Skin.Plaster,
    Array.from({ length: n }, (): P => [0.5, 0.5])
  )
  for (let i = 0; i < n; i++)
    m.quad(p(i, depth / 2), p(i, -depth / 2), p(i + 1, -depth / 2), p(i + 1, depth / 2), tint(col, 0.86))
}

type Hole = { c: number; r: number; sill: number; spring: number }
/** Wall slab in local XY from z = -t to z = 0 with round-headed openings
 * that are genuinely open, their jambs, sills and soffits cut through. */
function pierced(
  m: Kit,
  x0: number,
  x1: number,
  y0: number,
  y1: number,
  t: number,
  holes: Hole[],
  col: number,
  inner: number,
  ao = 0.9
) {
  const parts: P[][] = []
  let at = x0
  const seg = 8
  for (const h of [...holes].sort((a, b) => a.c - b.c)) {
    const l = h.c - h.r,
      r = h.c + h.r
    if (l - at > 1e-4) parts.push(rect(at, y0, l, y1))
    if (h.sill - y0 > 1e-4) parts.push(rect(l, y0, r, h.sill))
    for (let k = 0; k < seg; k++) {
      const a = Math.PI - (k * Math.PI) / seg,
        b = Math.PI - ((k + 1) * Math.PI) / seg
      const pa: P = [h.c + Math.cos(a) * h.r, h.spring + Math.sin(a) * h.r],
        pb: P = [h.c + Math.cos(b) * h.r, h.spring + Math.sin(b) * h.r]
      parts.push([pa, pb, [pb[0], y1], [pa[0], y1]])
    }
    at = r
    // Reveals.
    const reveal = tint(col, 0.8)
    m.quad([l, h.sill, 0], [l, h.sill, -t], [l, h.spring, -t], [l, h.spring, 0], reveal, Skin.Stone)
    m.quad([r, h.spring, 0], [r, h.spring, -t], [r, h.sill, -t], [r, h.sill, 0], reveal, Skin.Stone)
    if (h.sill > y0 + 1e-4) m.quad([l, h.sill, 0], [r, h.sill, 0], [r, h.sill, -t], [l, h.sill, -t], dressed)
    for (let k = 0; k < seg; k++) {
      const a = Math.PI - (k * Math.PI) / seg,
        b = Math.PI - ((k + 1) * Math.PI) / seg
      const p = (q: number, dz: number): Vec => [h.c + Math.cos(q) * h.r, h.spring + Math.sin(q) * h.r, dz]
      m.quad(p(b, 0), p(b, -t), p(a, -t), p(a, 0), tint(reveal, 0.92))
    }
  }
  if (x1 - at > 1e-4) parts.push(rect(at, y0, x1, y1))
  for (const q of parts) {
    plate(m, q, 0, col, { ao, base: y0 })
    plate(m, q, -t, inner, { back: true })
  }
}

/** Lesenes and a round-arched corbel table under a cornice, the signature
 * ornament of the period. The wall face lies on z, its run on [x0, x1]. */
function frieze(m: Kit, x0: number, x1: number, y: number, z: number, lesenes: number[]) {
  const n = Math.max(2, Math.round((x1 - x0) / 0.17)),
    w = (x1 - x0) / n,
    r = w * 0.38
  for (let i = 0; i < n; i++) {
    const cx = x0 + (i + 0.5) * w
    ring(m, cx, y - 0.075, z + 0.012, r, 0.024, 0.024, () => dressed, 4, 0, Math.PI)
    if (i > 0) m.box(x0 + i * w, y - 0.08, z + 0.014, 0.034, 0.05, 0.028, ashlar)
  }
  m.box((x0 + x1) / 2, y - 0.03, z + 0.012, x1 - x0, 0.03, 0.026, dressed)
  for (const x of lesenes) m.box(x, (y - 0.06 + floor) / 2, z + 0.011, 0.085, y - 0.06 - floor, 0.024, dressed)
}

/** Long and short dressed stones bonded round an outer corner at (x, z).
 * The walls run back from it towards -sx and -sz. */
function quoins(m: Kit, x: number, z: number, sx: number, sz: number, y0: number, y1: number, seed: number) {
  const rng = new Random(seed),
    n = Math.max(2, Math.round((y1 - y0) / 0.19)),
    h = (y1 - y0) / n
  for (let i = 0; i < n; i++) {
    const a = i % 2 ? 0.14 : 0.25,
      b = i % 2 ? 0.25 : 0.14
    m.box(
      x - sx * (a / 2 - 0.02),
      y0 + (i + 0.5) * h,
      z - sz * (b / 2 - 0.02),
      a,
      h - 0.016,
      b,
      tint(dressed, rng.n(0.93, 1.02)),
      Skin.Plaster
    )
  }
}

// --------------------------------------------------------------- glass

/** Round window of coloured glass in lead, set in a stone wheel. */
function oculus(m: HouseKit, x: number, y: number, z: number, r: number, centre: number, rich: boolean) {
  const n = rich ? 12 : 8
  m.at(x, y, z, 0, () => {
    disc(m, 0, 0, 0.004, r + 0.01, 0.008, Ink, n * 2)
    const sector = (a: number, b: number, r0: number, r1: number, c: number) => {
      const p = (t: number, s: number): Vec => [Math.cos(t) * s, Math.sin(t) * s, 0.011]
      m.face(
        r0 > 0 ? [p(a, r0), p(b, r0), p(b, r1), p(a, r1)] : [p(a, 0.001), p(b, 0.001), p(b, r1), p(a, r1)],
        c,
        Skin.Glass,
        [
          [0.4, 0.35],
          [0.6, 0.35],
          [0.6, 0.8],
          [0.4, 0.8],
        ]
      )
    }
    const g = 0.035 / r
    for (let i = 0; i < n; i++) {
      const a = (i * tau) / n + g * 0.5,
        b = ((i + 1) * tau) / n - g * 0.5
      sector(a, b, r * 0.34, r * 0.93, glass[(i * 2 + (rich ? 1 : 0)) % (rich ? 5 : 3)])
      if (rich) sector(a, b, r * 0.18, r * 0.31, glass[(i + 3) % 5])
    }
    for (let i = 0; i < 6; i++)
      sector((i * tau) / 6 + 0.05, ((i + 1) * tau) / 6 - 0.05, 0, r * 0.29, tint(centre, i % 2 ? 1.25 : 1.05))
    ring(m, 0, 0, 0.02, r * 0.3, 0.018, 0.014, () => lead, n)
    ring(m, 0, 0, 0.025, r * 0.93, r * 0.16 + 0.03, 0.05, stones(dressed, ashlar), rich ? 16 : 12)
    if (rich) {
      ring(m, 0, 0, 0.03, r * 0.93 + r * 0.16 + 0.03, 0.022, 0.028, stones(sandstone, dressed), 16)
      for (let i = 0; i < n; i++) {
        const a = (i * tau) / n
        m.beam(
          [Math.cos(a) * r * 0.31, Math.sin(a) * r * 0.31, 0.022],
          [Math.cos(a) * r * 0.94, Math.sin(a) * r * 0.94, 0.022],
          0.022,
          dressed,
          0.02,
          Skin.Plaster
        )
      }
      m.blob(0, 0, 0.03, 0.028, 0.028, 0.016, dressed)
    } else
      for (let i = 0; i < n; i++) {
        const a = (i * tau) / n
        m.beam([0, 0, 0.018], [Math.cos(a) * r * 0.94, Math.sin(a) * r * 0.94, 0.018], 0.014, lead, 0.012, Skin.Plain)
      }
  })
}

/** Slender round-headed light with leaded panes in a splayed stone frame. */
function lancet(m: HouseKit, x: number, y: number, z: number, w: number, h: number, seed: number, rich: boolean) {
  const r = w / 2,
    rng = new Random(seed)
  m.at(x, y, z, 0, () => {
    m.box(0, h / 2, 0.006, w + 0.04, h, 0.012, Ink)
    disc(m, 0, h, 0.006, r + 0.02, 0.012, Ink, 12)
    const rows = Math.max(2, Math.round(h / 0.09))
    for (let j = 0; j < rows; j++)
      for (let i = 0; i < 2; i++) {
        const a = -r + i * r + 0.01,
          b = a + r - 0.02,
          lo = (j * h) / rows + 0.008,
          hi = ((j + 1) * h) / rows - 0.008
        m.face(
          [
            [a, lo, 0.014],
            [b, lo, 0.014],
            [b, hi, 0.014],
            [a, hi, 0.014],
          ],
          rng.pick(glass),
          Skin.Glass,
          [
            [0.3, 0.75],
            [0.7, 0.75],
            [0.7, 0.35],
            [0.3, 0.35],
          ]
        )
      }
    for (let k = 0; k < 4; k++) {
      const p = (q: number, s: number): Vec => [Math.cos(q) * s, h + Math.sin(q) * s, 0.014]
      const a = (k * Math.PI) / 4 + 0.03,
        b = ((k + 1) * Math.PI) / 4 - 0.03
      m.face(
        [p(a, 0.012), p(a, r - 0.01), p(b, r - 0.01), p(b, 0.012)].reverse(),
        glass[(seed + k) % 5],
        Skin.Glass,
        [
          [0.4, 0.3],
          [0.6, 0.3],
          [0.6, 0.6],
          [0.4, 0.6],
        ]
      )
    }
    // Splay and dressed surround.
    for (const s of [-1, 1]) m.box(s * (r + 0.045), h / 2, 0.02, 0.07, h + 0.02, 0.05, tint(dressed, 0.96))
    ring(m, 0, h, 0.02, r + 0.01, 0.075, 0.05, stones(dressed, rich ? sandstone : ashlar), rich ? 7 : 5, 0, Math.PI)
    m.box(0, -0.025, 0.035, w + 0.2, 0.05, 0.08, dressed)
  })
}

// ----------------------------------------------------------------- roof

/** Steep saddle roof over local X with stone-coped gable at east (x1). */
function saddle(
  m: Kit,
  x0: number,
  x1: number,
  half: number,
  eave: number,
  ridge: number,
  over: number,
  rich: boolean,
  cope = true
) {
  const k = (ridge - eave) / half,
    e = eave - over * k,
    z = half + over,
    end = x1 + (cope ? 0.02 : 0.08)
  for (const s of [-1, 1]) {
    const a: Vec = [x0, e, s * z],
      b: Vec = [end, e, s * z],
      c: Vec = [end, ridge, 0],
      d: Vec = [x0, ridge, 0]
    roofPlane(m, a, b, c, d, slate, Skin.Slate, s)
    if (s > 0) clad(m, a, b, c, d, slate, Skin.Slate, 0.56, 0.8)
    else clad(m, b, a, d, c, slate, Skin.Slate, 0.56, 0.8)
    // Eave board and the shadow line of the rafter feet.
    m.beam([x0, e - 0.03, s * (z + 0.005)], [end, e - 0.03, s * (z + 0.005)], 0.065, Dark, 0.075)
    m.beam([x0, e - 0.05, s * (half + 0.03)], [end, e - 0.05, s * (half + 0.03)], 0.04, Dark, 0.03)
  }
  m.beam([x0, ridge + 0.02, 0], [end + 0.02, ridge + 0.02, 0], 0.09, lead, 0.07, Skin.Plain)
  if (rich) {
    // Lead roll with its laps.
    const n = Math.round((end - x0) / 0.3)
    for (let i = 0; i <= n; i++) m.box(x0 + ((end - x0) * i) / n, ridge + 0.03, 0, 0.03, 0.09, 0.11, tint(lead, 0.85))
  }
  // West verge dies into the tower: coping to the tower, lead above it.
  for (const s of [-1, 1]) {
    const lo: Vec = [x0 + 0.01, e + 0.04, s * (z - 0.01)],
      knee: Vec = [x0 + 0.01, ridge - (tower.half + 0.04) * k, s * (tower.half + 0.04)],
      hi: Vec = [x0 + 0.01, ridge + 0.04, 0]
    m.beam(lo, knee, 0.13, dressed, 0.12, Skin.Plaster)
    m.beam(knee, hi, 0.05, lead, 0.05, Skin.Plain)
  }
  if (cope) {
    // Coped gable: the wall rises a hand over the slates.
    for (const s of [-1, 1]) {
      const lo: Vec = [x1 - 0.01, e + 0.04, s * (z - 0.01)],
        hi: Vec = [x1 - 0.01, ridge + 0.06, 0]
      m.beam(lo, hi, 0.13, dressed, 0.12, Skin.Plaster)
    }
    m.box(x1 - 0.01, e + 0.01, half + 0.07, 0.14, 0.1, 0.18, dressed)
    m.box(x1 - 0.01, e + 0.01, -half - 0.07, 0.14, 0.1, 0.18, dressed)
  }
}

/** Gable wall above the eave, in local XY facing +Z. */
function gable(m: Kit, half: number, eave: number, ridge: number, z: number, col = wall) {
  plate(
    m,
    [
      [-half, eave],
      [half, eave],
      [0, ridge],
    ],
    z,
    col,
    { ao: 0.92, base: eave }
  )
}

/** Stone cross with a ring, or a gilt one, standing on y. */
function cross(m: Kit, x: number, y: number, z: number, s: number, col: number, wheel: boolean) {
  m.box(x, y + 0.26 * s, z, 0.06 * s, 0.52 * s, 0.06 * s, col)
  m.box(x, y + 0.36 * s, z, 0.3 * s, 0.06 * s, 0.06 * s, col)
  if (wheel) ring(m, x, y + 0.36 * s, z, 0.085 * s, 0.022 * s, 0.035 * s, () => col, 10)
  for (const p of [
    [x, y + 0.52 * s],
    [x - 0.15 * s, y + 0.36 * s],
    [x + 0.15 * s, y + 0.36 * s],
  ])
    m.blob(p[0], p[1], z, 0.04 * s, 0.04 * s, 0.04 * s, col)
}

// ------------------------------------------------------------------ bell

/** Cast bronze bell hanging from its crown at (x, y, z), mouth down. */
export function bell(m: Kit, x: number, y: number, z: number, r: number) {
  const h = r * 1.7
  const profile: P[] = [
    [1, 0],
    [0.97, 0.05],
    [0.84, 0.13],
    [0.7, 0.3],
    [0.63, 0.55],
    [0.61, 0.78],
    [0.54, 0.92],
    [0.32, 0.995],
    [0.02, 1],
  ]
  const base = y - h
  for (let i = 0; i + 1 < profile.length; i++) {
    const [r0, y0] = profile[i],
      [r1, y1] = profile[i + 1]
    const col = i === 0 ? tint(bronze, 1.22) : i < 2 ? tint(bronze, 1.08) : tint(bronze, 0.97 - i * 0.02)
    m.cylinder(x, base + y0 * h, z, r0 * r, r1 * r, (y1 - y0) * h, col, 14, Skin.Plain, i ? 1 : 0.82, false)
  }
  // Raised mouldings and the dark mouth with its clapper.
  for (const [t, s] of [
    [0.16, 0.8],
    [0.7, 0.62],
  ])
    m.cylinder(x, base + t * h, z, s * r + 0.007, s * r + 0.007, 0.012, tint(bronze, 1.15), 14, Skin.Plain, 1, false)
  m.cylinder(x, base + 0.012, z, r * 0.95, r * 0.05, h * 0.75, 0x22190f, 14, Skin.Plain, 0.5, false)
  m.blob(x, base + 0.03, z, r * 0.2, r * 0.22, r * 0.2, 0x3a2c1e)
  m.box(x, y + 0.02, z, r * 0.36, 0.05, 0.035, tint(bronze, 0.8))
}

// ---------------------------------------------------------------- church

const nave = { x0: -0.98, x1: 1.1, half: 0.8, eave: 1.95, ridge: 3.5 },
  tower = { x: -1.48, half: 0.5, shaft: 3.5, belfry: 4.25, cornice: 4.33, gable: 0.6, apex: 5.53 },
  choir = { x0: 1.1, x1: 1.55, half: 0.58, eave: 1.5, ridge: 2.38 },
  apse = { x: 1.55, r: 0.48, eave: 1.3, apex: 2.0 },
  portal = { x: 0.06, half: 0.52, depth: 0.24, top: 1.85, peak: 2.27, door: 0.27, lintel: 1.3 },
  close = 2.25

function plinth(m: Kit, x: number, z: number, w: number, d: number) {
  block(m, x, sink, z, w + 0.08, floor - sink, d + 0.08, footing, 0.6, null)
  m.box(x, floor - 0.02, z, w + 0.11, 0.045, d + 0.11, ashlar, Skin.Plaster)
}

/** Extra for a ringing bell: the pivots of both bells in house space. */
class ChurchKit extends HouseKit {
  bells: Vec[] = []
}

function churchTower(m: ChurchKit, side: number, rich: boolean) {
  const { half, shaft, belfry, cornice, gable: g, apex } = tower,
    w = half * 2
  m.at(tower.x, 0, 0, 0, () => {
    plinth(m, 0, 0, w, w)
    block(m, 0, floor, 0, w, shaft - floor, w, wall, 0.78)
    // String courses keep the slender shaft legible from far away.
    for (const y of [nave.eave, shaft]) block(m, 0, y - 0.06, 0, w + 0.06, 0.08, w + 0.06, dressed, 1, dressed)
    for (const sx of [-1, 1])
      for (const sz of [-1, 1]) {
        const seed = 10 + sx * 3 + sz
        if (sx < 0) quoins(m, sx * half, sz * half, sx, sz, floor, nave.eave - 0.06, seed)
        quoins(m, sx * half, sz * half, sx, sz, sx < 0 ? nave.eave + 0.02 : 2.6, shaft - 0.06, seed + 20)
        quoins(m, sx * half, sz * half, sx, sz, shaft + 0.04, belfry - 0.02, seed + 40)
      }
    for (let j = 0; j < 4; j++)
      m.at(0, 0, 0, (j * tau) / 4, () => {
        if (rich) {
          frieze(m, -half + 0.12, half - 0.12, nave.eave - 0.06, half, [])
          frieze(m, -half + 0.12, half - 0.12, shaft - 0.06, half, [])
        }
        if (j === 3) {
          // West face: a small oculus below and a slit above.
          oculus(m, 0, 1.25, half, 0.13, banner(side), rich)
          lancet(m, 0, 2.55, half, 0.1, 0.32, 3, rich)
        } else if (j === 0) lancet(m, 0, 2.6, half, 0.1, 0.3, 7, rich)
        else if (j === 2) lancet(m, 0, 2.6, half, 0.1, 0.3, 11, rich)
        else if (rich) m.box(0, 2.75, half + 0.012, 0.08, 0.22, 0.02, Ink)
      })
    // Open belfry with paired sound arches on every face.
    const holes: Hole[] = rich
      ? [
          { c: -0.17, r: 0.14, sill: shaft + 0.12, spring: shaft + 0.44 },
          { c: 0.17, r: 0.14, sill: shaft + 0.12, spring: shaft + 0.44 },
        ]
      : [
          { c: -0.19, r: 0.12, sill: shaft + 0.12, spring: shaft + 0.44 },
          { c: 0.19, r: 0.12, sill: shaft + 0.12, spring: shaft + 0.44 },
        ]
    for (let j = 0; j < 4; j++)
      m.at(0, 0, 0, (j * tau) / 4, () => {
        m.at(0, 0, half, 0, () => pierced(m, -half, half, shaft + 0.02, belfry, 0.1, holes, wall, 0x6b6153, 0.95))
        for (const h of holes)
          ring(
            m,
            h.c,
            h.spring,
            half + 0.012,
            h.r,
            0.055,
            0.03,
            stones(dressed, rich ? sandstone : ashlar),
            7,
            0,
            Math.PI
          )
        if (rich) {
          // Colonette with a cushion capital and a wide impost.
          m.cylinder(0, shaft + 0.12, half - 0.04, 0.032, 0.03, 0.29, dressed, 8)
          m.box(0, shaft + 0.42, half - 0.04, 0.07, 0.04, 0.07, dressed)
          m.box(0, shaft + 0.455, half - 0.05, 0.1, 0.03, 0.15, ashlar)
          m.box(0, shaft + 0.13, half - 0.04, 0.08, 0.025, 0.08, ashlar)
          ring(m, 0, shaft + 0.44, half + 0.006, 0.34, 0.028, 0.016, () => ashlar, 9, 0, Math.PI)
        }
        if (rich) frieze(m, -half + 0.05, half - 0.05, belfry, half, [])
      })
    // Floor, soffit and the oak bell frame inside.
    m.quad(
      [-half + 0.1, shaft + 0.021, half - 0.1],
      [half - 0.1, shaft + 0.021, half - 0.1],
      [half - 0.1, shaft + 0.021, -half + 0.1],
      [-half + 0.1, shaft + 0.021, -half + 0.1],
      0x4d443a
    )
    m.quad(
      [-half, belfry - 0.002, -half],
      [half, belfry - 0.002, -half],
      [half, belfry - 0.002, half],
      [-half, belfry - 0.002, half],
      0x3b342c
    )
    for (const s of [-1, 1]) {
      m.box(s * 0.33, (shaft + 4.15) / 2, 0, 0.06, 4.15 - shaft, 0.06, Dark, Skin.Wood)
      m.beam([s * 0.33, shaft + 0.08, 0.3], [s * 0.33, 4.0, 0], 0.04, Wood)
      m.beam([s * 0.33, shaft + 0.08, -0.3], [s * 0.33, 4.0, 0], 0.04, Wood)
    }
    m.box(0, 4.14, 0, 0.74, 0.07, 0.08, Oak, Skin.Wood)
    bell(m, -0.165, 4.1, 0, rich ? 0.15 : 0.14)
    bell(m, 0.175, 4.1, 0, 0.105)
    block(m, 0, belfry, 0, w + 0.08, cornice - belfry, w + 0.08, dressed, 1, dressed)
    // Rhenish helm: four gables, the slate faces are rhombs meeting the spire.
    const b = cornice,
      a = half + 0.06,
      top: Vec = [0, apex, 0]
    for (let j = 0; j < 4; j++)
      m.at(0, 0, 0, (j * tau) / 4, () => {
        m.at(0, 0, 0, 0, () => gable(m, half, b, b + g, half, wall))
        const corner: Vec = [a, b - 0.03, a],
          front: Vec = [0, b + g + 0.035, a],
          right: Vec = [a, b + g + 0.035, 0]
        clad(m, corner, right, top, front, tint(slate, 1.04), Skin.Slate, 0.42, 0.85)
        m.beam(front, top, 0.05, lead, 0.05, Skin.Plain)
        for (const s of [-1, 1])
          m.beam([s * (a + 0.01), b - 0.02, a + 0.02], [0, b + g + 0.05, a + 0.02], 0.07, dressed, 0.07, Skin.Plaster)
        m.blob(0, b + g + 0.08, a + 0.02, 0.04, 0.05, 0.04, dressed)
        if (rich) {
          disc(m, 0, b + g * 0.42, half + 0.006, 0.07, 0.012, Ink, 10)
          ring(m, 0, b + g * 0.42, half + 0.012, 0.07, 0.03, 0.026, () => dressed, 10)
        } else m.box(0, b + g * 0.4, half + 0.008, 0.07, 0.16, 0.016, Ink)
      })
    // Gilt orb, cross and the weathercock that tells the wind.
    m.cylinder(0, apex - 0.06, 0, 0.035, 0.02, 0.14, lead, 6)
    m.blob(0, apex + 0.1, 0, 0.062, 0.062, 0.062, Gold, 0.85, 0.02, Skin.Plain, true)
    m.box(0, apex + 0.34, 0, 0.028, 0.44, 0.028, Gold)
    m.box(0, apex + 0.42, 0, 0.22, 0.028, 0.028, Gold)
    if (rich) {
      m.at(0, apex + 0.6, 0, 0.6, () => {
        m.blob(0, 0, 0, 0.07, 0.045, 0.025, Gold)
        m.blob(0.05, 0.05, 0, 0.025, 0.03, 0.02, Gold)
        m.tri([0.075, 0.07, 0], [0.105, 0.05, 0], [0.07, 0.035, 0], 0xc0392b)
        m.tri([-0.05, 0, 0], [-0.13, 0.08, 0], [-0.1, -0.03, 0], Gold)
        m.tri([-0.05, 0.01, 0], [-0.12, 0.12, 0], [-0.08, 0.04, 0], tint(Gold, 0.9))
      })
      m.box(0, apex + 0.6, 0, 0.012, 0.08, 0.012, Gold)
    }
    m.bells.push(m.world([-0.165, 4.1, 0]), m.world([0.175, 4.1, 0]))
  })
}

function churchPortal(m: HouseKit, side: number, rich: boolean) {
  const { half, depth, top, peak, door: r, lintel } = portal,
    z0 = nave.half
  m.at(portal.x, 0, z0, 0, () => {
    const orders = [r, r + 0.06, r + 0.12]
    const step = depth / 2
    // Two receding orders in front of the wall, each its own pierced slab.
    for (let i = 0; i < 2; i++) {
      const zf = step * (i + 1),
        h: Hole = { c: 0, r: orders[i + 1], sill: floor, spring: lintel }
      m.at(0, 0, zf, 0, () => pierced(m, -half, half, floor, top, step, [h], wall, wall, 0.8))
    }
    for (const s of [-1, 1]) {
      m.at(s * half, 0, depth / 2, (s * tau) / 4, () =>
        plate(m, rect(-depth / 2, floor, depth / 2, top), 0, wall, { ao: 0.8, base: floor })
      )
      // Jamb shafts in the re-entrant corners.
      if (rich)
        for (let i = 0; i < 2; i++) {
          const x = s * orders[i + 1],
            z = step * (i + 1) - 0.005
          m.cylinder(x, floor + 0.05, z, 0.03, 0.027, lintel - floor - 0.1, i ? dressed : sandstone, 8)
          m.box(x, floor + 0.03, z, 0.075, 0.06, 0.075, ashlar)
          m.box(x, lintel - 0.035, z, 0.08, 0.07, 0.08, dressed)
          m.box(x + s * 0.02, lintel + 0.01, z - 0.01, 0.12, 0.03, 0.1, ashlar)
        }
    }
    // Archivolts in alternating light and red stone.
    ring(
      m,
      0,
      lintel,
      depth + 0.012,
      orders[2],
      0.09,
      0.03,
      stones(rich ? sandstone : ashlar, dressed),
      11,
      0,
      Math.PI
    )
    ring(m, 0, lintel, step + 0.008, orders[1], 0.055, 0.02, stones(dressed, ashlar), 9, 0, Math.PI)
    if (rich) ring(m, 0, lintel, depth + 0.026, orders[2] + 0.095, 0.022, 0.022, () => dressed, 13, 0, Math.PI)
    // Little gable with its own slate roof, breaking through the eave.
    gable(m, half, top, peak, depth, wall)
    m.box(0, top - 0.02, depth + 0.012, half * 2 + 0.02, 0.05, 0.03, dressed)
    const over = 0.08,
      back = -0.32,
      k = (peak - top) / half
    for (const s of [-1, 1]) {
      const a: Vec = [s * (half + over), top - over * k, depth + 0.06],
        b: Vec = [s * (half + over), top - over * k, back],
        c: Vec = [0, peak + 0.03, back],
        d: Vec = [0, peak + 0.03, depth + 0.06]
      if (s > 0) clad(m, b, c, d, a, slate, Skin.Slate, 0.5, 0.85)
      else clad(m, a, d, c, b, slate, Skin.Slate, 0.5, 0.85)
      m.beam(a, d, 0.05, dressed, 0.06, Skin.Plaster)
    }
    m.beam([0, peak + 0.045, depth + 0.07], [0, peak + 0.045, back], 0.06, lead, 0.05, Skin.Plain)
    cross(m, 0, peak + 0.04, depth + 0.04, 0.5, dressed, rich)
    if (rich) {
      disc(m, 0, top + 0.17, depth + 0.006, 0.075, 0.012, ashlar, 12)
      m.box(0, top + 0.17, depth + 0.016, 0.022, 0.1, 0.01, sandstone)
      m.box(0, top + 0.19, depth + 0.016, 0.07, 0.022, 0.01, sandstone)
    }
  })
  // The door itself is set in the nave wall, deep in the shadow of the orders.
  m.at(portal.x, 0, z0 - 0.12, 0, () => {
    // Tympanum with a carved cross, and the lintel below it.
    const n = 10
    const p = (k: number, s: number): Vec => [
      Math.cos((k * Math.PI) / n) * s,
      lintel + Math.sin((k * Math.PI) / n) * s,
      0.06,
    ]
    for (let k = 0; k < n; k++)
      m.tri([0, lintel, 0.06], p(k, r), p(k + 1, r), tint(dressed, 0.95 - (k % 2) * 0.03), Skin.Plaster)
    m.box(0, lintel - 0.03, 0.065, r * 2 + 0.02, 0.07, 0.05, ashlar)
    m.box(0, lintel + 0.12, 0.068, 0.025, 0.14, 0.01, rich ? Gold : sandstone)
    m.box(0, lintel + 0.15, 0.068, 0.11, 0.025, 0.01, rich ? Gold : sandstone)
    if (rich)
      for (const s of [-1, 1]) {
        ring(m, s * 0.15, lintel + 0.06, 0.068, 0.025, 0.012, 0.008, () => sandstone, 8)
        m.blob(s * 0.15, lintel + 0.06, 0.068, 0.012, 0.012, 0.006, sandstone)
      }
    // Dim nave beyond the open leaf.
    m.quad(
      [-r, floor, -0.3],
      [r, floor, -0.3],
      [r, lintel - 0.06, -0.3],
      [-r, lintel - 0.06, -0.3],
      0x3a2614,
      Skin.Glass
    )
    for (const s of [-1, 1])
      m.quad([s * r, floor, 0.06], [s * r, floor, -0.3], [s * r, lintel, -0.3], [s * r, lintel, 0.06], 0x2a2018)
    m.quad(
      [-r, floor + 0.002, 0.06],
      [r, floor + 0.002, 0.06],
      [r, floor + 0.002, -0.3],
      [-r, floor + 0.002, -0.3],
      0x4a3a2a
    )
    m.quad(
      [-r, lintel - 0.06, -0.3],
      [r, lintel - 0.06, -0.3],
      [r, lintel - 0.06, 0.06],
      [-r, lintel - 0.06, 0.06],
      0x1e1610
    )
    m.lamp(0, floor + 0.45, -0.1)
    // Two oak leaves on iron straps, the right one ajar.
    const paint = tint(side ? 0x7a3a2a : 0x3f5f78, 1)
    const leaf = (x: number, a: number, s: number) =>
      m.at(x, 0, 0.02, a, () => {
        const l = r - 0.01
        for (let i = 0; i < 4; i++)
          m.box(
            (-s * (l * (i + 0.5))) / 4,
            (floor + lintel - 0.06) / 2,
            0,
            l / 4 - 0.006,
            lintel - 0.06 - floor,
            0.04,
            tint(i % 2 ? Oak : paint, 1 + Math.sin(i * 5) * 0.06),
            Skin.Wood,
            0.6
          )
        for (const y of [floor + 0.18, lintel - 0.25]) {
          m.box((-s * l) / 2, y, 0.024, l, 0.03, 0.01, Ink)
          m.blob(-s * l * 0.98, y + 0.03, 0.026, 0.025, 0.025, 0.006, Ink)
          m.blob(-s * l * 0.98, y - 0.03, 0.026, 0.025, 0.025, 0.006, Ink)
        }
        m.cylinder(-s * l * 0.86, floor + 0.47, 0.03, 0.03, 0.03, 0.012, Metal, 8)
      })
    leaf(-r + 0.005, 0, -1)
    leaf(r - 0.005, -0.9, 1)
  })
  // Two steps up from the yard, the threshold below the orders.
  m.box(portal.x, (sink + floor) / 2, z0 + 0.15, half * 2 - 0.02, floor - sink, 0.3, ashlar, Skin.Rock, 0.7)
  m.box(
    portal.x,
    (sink + floor - 0.09) / 2,
    z0 + 0.42,
    half * 2 + 0.12,
    floor - 0.09 - sink,
    0.24,
    tint(ashlar, 0.95),
    Skin.Rock,
    0.7
  )
  m.box(
    portal.x,
    (sink + yard + 0.005) / 2,
    z0 + 0.62,
    half * 2 + 0.28,
    yard + 0.005 - sink,
    0.2,
    tint(ashlar, 0.9),
    Skin.Rock,
    0.7
  )
  // Wrought lantern beside the door.
  m.at(portal.x + half + 0.16, 0, z0, 0, () => {
    m.box(0, 1.47, 0.09, 0.025, 0.025, 0.19, Metal)
    m.beam([0, 1.3, 0.005], [0, 1.45, 0.14], 0.02, Metal)
    m.at(0, 1.3, 0.17, 0, () => lantern(m, 0, 0, 0), 0.72)
  })
}

function churchBody(m: HouseKit, side: number, rich: boolean) {
  const { x0, x1, half, eave, ridge } = nave,
    len = x1 - x0,
    mid = (x0 + x1) / 2
  plinth(m, mid, 0, len, half * 2)
  // South wall, pierced for the door; the other faces are plain masonry.
  m.at(mid, 0, half, 0, () =>
    pierced(
      m,
      x0 - mid,
      x1 - mid,
      floor,
      eave,
      0.12,
      [{ c: portal.x - mid, r: portal.door, sill: floor, spring: portal.lintel }],
      wall,
      0x3a3027,
      0.76
    )
  )
  m.at(mid, 0, -half, Math.PI, () =>
    plate(m, rect(-len / 2, floor, len / 2, eave), 0, wall, { ao: 0.76, base: floor })
  )
  m.at(x1, 0, 0, tau / 4, () => {
    plate(m, rect(-half, floor, half, eave), 0, wall, { ao: 0.76, base: floor })
    gable(m, half, eave, ridge, 0, wall)
    if (rich) frieze(m, -half + 0.04, half - 0.04, eave + 0.02, 0, [])
    oculus(m, 0, 2.7, 0.005, rich ? 0.21 : 0.17, banner(side), rich)
  })
  // Cornice under the eaves, lesenes and corbel tables.
  for (const s of [-1, 1]) {
    m.box(mid, eave - 0.03, s * (half + 0.025), len, 0.07, 0.05, dressed)
    m.at(mid, 0, 0, s > 0 ? 0 : Math.PI, () => {
      if (rich) frieze(m, -len / 2 + 0.06, len / 2 - 0.06, eave - 0.06, half, [-len / 2 + 0.1, len / 2 - 0.1])
    })
  }
  for (const s of [-1, 1]) {
    quoins(m, x1, s * half, 1, s, floor, eave - 0.06, 50 + s)
    quoins(m, x0, s * half, -1, s, floor, eave - 0.06, 60 + s)
  }
  // West wall and gable beside the tower.
  m.at(x0, 0, 0, -tau / 4, () => {
    plate(m, rect(-half, floor, half, eave), 0, wall, { ao: 0.76, base: floor })
    gable(m, half, eave, ridge, 0, wall)
  })
  // Round coloured windows to the street, slender lights to the north.
  for (const x of [-0.68, 0.8]) oculus(m, x, 1.46, half, 0.15, banner(side), rich)
  m.at(mid, 0, -half, Math.PI, () => {
    for (const x of [-0.5, 0.45]) lancet(m, x, 1.0, 0, 0.16, 0.5, Math.round(x * 10 + 20), rich)
  })
  saddle(m, x0, x1, half, eave, ridge, 0.13, rich)
  m.at(x1, 0, 0, 0, () => cross(m, 0, ridge + 0.05, 0, 0.72, rich ? Gold : dressed, rich))
}

function churchChoir(m: HouseKit, rich: boolean) {
  const { x0, x1, half, eave, ridge } = choir,
    len = x1 - x0,
    mid = (x0 + x1) / 2
  plinth(m, mid, 0, len, half * 2)
  for (const s of [-1, 1])
    m.at(mid, 0, s * half, s > 0 ? 0 : Math.PI, () => {
      plate(m, rect(-len / 2, floor, len / 2, eave), 0, wall, { ao: 0.76, base: floor })
      lancet(m, 0, 0.78, 0, 0.13, 0.42, s > 0 ? 31 : 37, rich)
      m.box(0, eave - 0.03, 0.025, len, 0.07, 0.05, dressed)
      if (rich) frieze(m, -len / 2, len / 2, eave - 0.06, 0, [])
    })
  m.at(x1, 0, 0, tau / 4, () => {
    plate(m, rect(-half, floor, half, eave), 0, wall, { ao: 0.76, base: floor })
    gable(m, half, eave, ridge, 0, wall)
  })
  saddle(m, x0, x1, half, eave, ridge, 0.1, rich)
  m.at(x1, 0, 0, 0, () => cross(m, 0, ridge + 0.05, 0, 0.5, dressed, false))
}

function churchApse(m: HouseKit, rich: boolean) {
  const { x, r, eave, apex } = apse,
    n = 7,
    ap = r * Math.cos(Math.PI / (2 * n)),
    hw = r * Math.sin(Math.PI / (2 * n))
  for (let i = 0; i < n; i++) {
    const t = -Math.PI / 2 + ((i + 0.5) * Math.PI) / n
    m.at(x, 0, 0, Math.PI / 2 - t, () => {
      block(m, 0, sink, ap - 0.04 + 0.04, hw * 2 + 0.06, floor - sink, 0.08, footing, 0.6)
      m.box(0, floor - 0.02, ap + 0.035, hw * 2 + 0.07, 0.045, 0.07, ashlar, Skin.Plaster)
      plate(m, rect(-hw, floor, hw, eave), ap, wall, { ao: 0.76, base: floor })
      m.box(0, eave - 0.03, ap + 0.03, hw * 2 + 0.04, 0.07, 0.06, dressed)
      if (rich) {
        ring(m, 0, eave - 0.12, ap + 0.012, hw * 0.62, 0.024, 0.024, () => dressed, 4, 0, Math.PI)
        m.box(hw, (floor + eave - 0.08) / 2, ap + 0.01, 0.06, eave - 0.08 - floor, 0.03, dressed)
      }
      if (i % 2 === 1) lancet(m, 0, 0.7, ap, 0.11, 0.36, 50 + i, rich)
    })
  }
  // Half cone of slate meeting the choir gable.
  const top: Vec = [x, apex, 0],
    out = r + 0.1,
    drop = 0.1 * ((apex - eave) / r)
  for (let i = 0; i < n; i++) {
    const a = -Math.PI / 2 + (i * Math.PI) / n,
      b = -Math.PI / 2 + ((i + 1) * Math.PI) / n
    const p = (t: number): Vec => [
      x + (Math.cos(t) * out) / Math.cos(Math.PI / (2 * n)),
      eave - drop,
      (Math.sin(t) * out) / Math.cos(Math.PI / (2 * n)),
    ]
    clad(m, p(b), p(a), top, top, slate, Skin.Slate, 0.5, 0.82)
    m.beam(p(a), p(b), 0.05, Dark, 0.06)
  }
}

function churchyard(m: HouseKit, rich: boolean) {
  const rng = new Random(rich ? 1201 : 1199),
    gate = 0.34,
    n = 40
  // Low round wall with a rounded coping, open to the south.
  m.cylinder(0, sink, 0, close - 0.02, close - 0.02, yard - sink, 0xb7a988, n, Skin.Stone, 0.7, false)
  m.cylinder(0, yard - 0.012, 0, close - 0.02, close - 0.04, 0.012, 0x8fa250, n, Skin.Rock, 1, false)
  const ga = gate / close
  for (let i = 0; i < n; i++) {
    const a = ga + ((tau - 2 * ga) * i) / n,
      b = ga + ((tau - 2 * ga) * (i + 1)) / n
    const mid = (a + b) / 2,
      l = (b - a) * close
    m.at(Math.sin(mid) * close, 0, Math.cos(mid) * close, mid, () => {
      plate(m, rect(-l / 2 - 0.005, sink, l / 2 + 0.005, 0.38), 0.07, footing, { ao: 0.6, base: 0 })
      plate(m, rect(-l / 2 - 0.005, yard, l / 2 + 0.005, 0.38), -0.07, tint(footing, 1.05), {
        back: true,
        ao: 0.75,
        base: yard,
      })
      m.box(0, 0.41, 0, l + 0.01, 0.07, 0.17, tint(ashlar, 0.93 + 0.06 * Math.sin(i * 13)), Skin.Rock)
      m.box(0, 0.455, 0, l + 0.01, 0.03, 0.1, tint(ashlar, 1.02), Skin.Rock)
      if (rich && i % 5 === 2)
        m.blob(0.05, 0.47, 0.03, 0.12, 0.05, 0.09, tint(0x6f8a3a, rng.n(0.8, 1.1)), 0.6, 0.2, Skin.Leaves)
    })
  }
  for (const s of [-1, 1]) {
    const x = s * (gate + 0.08)
    block(m, x, sink, close - 0.01, 0.2, 0.62 - sink, 0.2, ashlar, 0.66, dressed)
    m.cylinder(x, 0.62, close - 0.01, 0.12, 0.002, 0.12, ashlar, 4, Skin.Plaster)
    if (rich) m.blob(x, 0.75, close - 0.01, 0.045, 0.045, 0.045, dressed, 0.8, 0.02, Skin.Plain, true)
  }
  m.box(0, (sink + yard + 0.015) / 2, close, gate * 2, yard + 0.015 - sink, 0.2, ashlar, Skin.Rock, 0.7)
  m.box(0, (sink - 0.04) / 2, close + 0.1, gate * 2 + 0.06, -0.04 - sink, 0.12, tint(ashlar, 0.94), Skin.Rock, 0.7)
  // Flagged path from the gate to the steps.
  for (let z = close - 0.08; z > nave.half + 0.78; z -= 0.21)
    for (const s of [-1, 0, 1]) {
      const w = rng.n(0.11, 0.14)
      const x = (portal.x * (close - z)) / (close - nave.half - 0.78) + s * 0.2 + rng.n(-0.02, 0.02)
      m.cylinder(
        x,
        yard - 0.005,
        z + (s ? 0.08 : 0),
        w,
        w * 0.94,
        0.022,
        tint(0xbcb197, rng.n(0.85, 1.02)),
        7,
        Skin.Rock,
        0.8
      )
    }
  // Graves on the quiet north side: wheel-head crosses and wooden ones.
  const graves: [number, number, number, number][] = [
    [-0.85, -1.35, 0.1, 0],
    [-0.25, -1.45, -0.06, 1],
    [0.35, -1.42, 0.08, 0],
    [0.95, -1.3, -0.12, 2],
    [-0.55, -1.95, 0.15, 2],
    [0.1, -2.0, -0.04, 1],
    [0.7, -1.9, 0.1, 0],
  ]
  for (const [x, z, a, kind] of rich ? graves : graves.filter((_, i) => i % 2 === 0))
    m.at(x, yard, z, a, () => {
      m.blob(0, 0, 0.2, 0.15, 0.06, 0.24, tint(0x6c8a3c, rng.n(0.85, 1.1)), 0.7, 0.15, Skin.Leaves)
      if (kind === 0) {
        m.box(0, 0.14, 0, 0.06, 0.3, 0.05, Stone, Skin.Rock)
        disc(m, 0, 0.33, 0, 0.085, 0.05, tint(Stone, 1.05), 10)
        m.box(0, 0.33, 0.028, 0.025, 0.12, 0.01, tint(Stone, 0.8))
        m.box(0, 0.33, 0.028, 0.12, 0.025, 0.01, tint(Stone, 0.8))
      } else if (kind === 1) {
        m.beam([0, -0.05, 0], [0, 0.42, 0], 0.04, Wood)
        m.beam([-0.1, 0.3, 0], [0.1, 0.3, 0], 0.035, Wood)
      } else {
        m.box(0, 0.12, 0, 0.2, 0.26, 0.06, tint(Stone, 0.95), Skin.Rock, 0.7)
        disc(m, 0, 0.25, 0, 0.1, 0.06, tint(Stone, 0.95), 10)
        m.box(0, 0.2, 0.033, 0.12, 0.012, 0.004, tint(Stone, 0.7))
      }
      if (rich && rng.chance(0.6)) flowers(m, 0, -0.03, 0.22, 3, Math.round(x * 10 + 40))
    })
  // A churchyard lime behind the tower, its crown within the wall.
  const lime = rich ? 0.68 : 0.6
  m.at(-1.12, yard, -1.45, 0, () => {
    m.cylinder(0, -0.1, 0, 0.11, 0.08, 1.05, Bark, 7, Skin.Wood, 0.6, false)
    for (const [dx, dz, y] of [
      [0.3, 0.12, 1.4],
      [-0.26, 0.18, 1.45],
      [0.06, -0.3, 1.5],
      [0.02, 0.05, 1.7],
    ])
      m.beam([0, 0.85, 0], [dx, y, dz], 0.055, Bark)
    for (let i = 0; i < 6; i++) {
      const a = i * 2.4,
        q = i ? lime * 0.5 : 0,
        w = lime * 0.56
      // Keep every cushion of leaves inside the churchyard wall.
      let bx = -1.02 + Math.sin(a) * q,
        bz = -1.37 + Math.cos(a) * q
      const fit = Math.min(1, (2.38 - w) / Math.hypot(bx, bz))
      bx = bx * fit + 1.12
      bz = bz * fit + 1.45
      shrub(m, bx, 1.0 + lime * 0.24 * (i % 4), bz, w, lime * 1.2, {
        tone: tint(0x5f8636, 0.86 + 0.05 * i),
        seed: i + 11,
        leaves: 0.7,
      })
    }
  })
  // Yews by the gate and green along the foot of the walls.
  for (const s of [-1, 1]) {
    const x = s * 0.85,
      z = 1.95
    shrub(m, x, yard, z, 0.17, 0.62, { tone: tint(0x3a5c33, 1 + s * 0.05), seed: 5 + s, leaves: 1.3 })
  }
  const green = rich ? 34 : 16
  for (let i = 0; i < green; i++) {
    const a = 0.3 + ((tau - 0.6) * i) / green,
      k = close - rng.n(0.16, 0.26)
    tussock(
      m,
      Math.sin(a) * k,
      yard,
      Math.cos(a) * k,
      rng.n(0.13, 0.2),
      i,
      tint(0x68863a, rng.n(0.8, 1.15)),
      rich && i % 3 === 0 ? rng.pick([0xfcf1c1, 0xf5c445, 0xd95a40, 0xb48fd6]) : undefined
    )
  }
  for (const [x, z] of [
    [-0.6, 1.25],
    [0.75, 1.3],
    [-1.55, 0.75],
    [1.45, 0.85],
    [-1.75, -0.6],
    [1.75, -0.7],
  ])
    shrub(m, x, yard - 0.02, z, 0.14, 0.17, { tone: tint(0x5f7f36, rng.n(0.9, 1.15)) })
  if (rich) {
    flowers(m, -0.75, yard, 1.08, 6, 7)
    flowers(m, 0.88, yard, 1.08, 6, 9)
    // Ivy climbing the tower corner and a bench in the sun.
    creeper(m, tower.x - tower.half + 0.14, 0.05, tower.half + 0.005, 2.5, 0.2, 4)
    m.at(-1.3, yard, 1.05, 0.05, () => {
      m.box(0, 0.2, 0, 0.62, 0.05, 0.18, Oak, Skin.Wood)
      for (const s of [-1, 1]) m.box(s * 0.25, 0.09, 0, 0.06, 0.18, 0.15, Stone, Skin.Rock)
    })
  }
}

export function church(side: number, ornate: boolean, stage?: Stage): HouseKit {
  const m = new ChurchKit()
  churchyard(m, ornate)
  churchTower(m, side, ornate)
  churchBody(m, side, ornate)
  churchPortal(m, side, ornate)
  churchChoir(m, ornate)
  churchApse(m, ornate)
  if (stage) raise(m, stage)
  return m
}
/** Foundations, walls, then roof and tower: what the master builder has done. */
function raise(m: ChurchKit, { done, step, idle }: Stage) {
  const row = [
    [0.02, 0.08, 0.16, 0.24],
    [0.26, 0.75, 1.35, 1.96],
    [1.97, 2.75, 3.6, 4.3],
  ][Math.min(2, done)]
  // Six steps per stage, so the walls climb half a row at a time.
  const at = (Math.min(STEPS, step) / STEPS) * 3,
    k = Math.min(2, Math.floor(at))
  const level = row[k] + (row[k + 1] - row[k]) * (at - k)
  m.clip(() => level)
  const work = m.work.splice(0)
  for (const w of work)
    m.work.push((k, royal) => {
      const from = k.mark()
      w(k, royal)
      k.clip(() => level, from)
    })
  m.smoke.length = m.lights.length = m.flags.length = 0
  m.bells.length = 0
  const top = level + 0.1
  if (level > 0.6) {
    m.at(0, 0, 0, 0, () => scaffold(m, nave.x0 + 0.1, choir.x1, nave.half, Math.min(top, nave.eave + 0.1), 0.14, 5))
    m.at(tower.x, 0, 0, Math.PI / 2, () => scaffold(m, -0.45, 0.45, tower.half, top, 0.12, 9))
  }
  if (level > 1.2) hoist(m, 0.4, -1.45, Math.min(5, level + 1.2), idle, 0.8)
  stores(m, 1.1, 1.75, idle, 3)
  m.at(-0.5, 0, -1.75, 0, () => timber(m, 0, 0, 0, 3))
}
