import { Kit, plus, type Vec } from './kit'
import { Skin } from './materials'
import { smooth, tau } from './random'
import { ball, blend, limb, noise3, paint, relief, scaled, unit, weave } from './sculpt'
import { clamp, mix } from '../state'

// Beasts of the yard, the pasture and the wild. Every animal looks along
// +Z and stands on y = 0. 0.6 units are one metre, like the people. Parts
// that move hang from their own pivot, the far shape is one single mesh.
// Each part paints its coat in the frame of the whole animal at rest, so
// the markings run on across the joints of neck, legs and tail.

type Tone = (p: Vec, up: number, t: number) => Vec
const sub = (a: Vec, b: Vec): Vec => [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
const dot = (a: Vec, b: Vec) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
const cross = (a: Vec, b: Vec): Vec => [
  a[1] * b[2] - a[2] * b[1],
  a[2] * b[0] - a[0] * b[2],
  a[0] * b[1] - a[1] * b[0],
]
const turn = (p: Vec): Vec => [
  0.8 * p[0] + 0.36 * p[1] - 0.48 * p[2],
  -0.6 * p[0] + 0.48 * p[1] - 0.64 * p[2],
  0.8 * p[1] + 0.6 * p[2],
]
/** Markings 0 to 1 that drift freely: value noise on its own lattice paints
 * soft squares, three turned octaves do not. */
export function grain(p: Vec, f: number, seed: number) {
  const q = turn(p)
  return 0.56 * noise3(q, f, seed) + 0.3 * noise3(turn(q), f * 2.3, seed + 1) + 0.14 * noise3(p, f * 5.1, seed + 2)
}

/** The atlas sheet of combed fibres reads as hair once it runs along the body. */
const hair = Skin.Straw
/** Gain on the paint, so a coat keeps the brightness and warmth it had on limewash. */
const lift = (skin: Skin): Vec =>
  skin === Skin.Straw ? [1.12, 1.095, 1.046] : skin === Skin.Fabric ? [1.04, 1.02, 0.975] : [1, 1, 1]
/** Units of hide one sheet of the atlas covers across. */
const sheet = 0.75

/** Rings of points become one closed, furred surface. The hair of the atlas
 * runs from ring to ring; it parts along the top and the bottom. */
function pelt(k: Kit, rings: Vec[][], coat: Tone, fine: boolean, skin: Skin, at: Vec = [0, 0, 0], tips?: Vec[]) {
  const n = rings[0].length,
    last = rings.length - 1,
    gain = lift(skin)
  const centre = rings.map(r =>
    scaled(
      r.reduce((a, p) => plus(a, p), [0, 0, 0] as Vec),
      1 / n
    )
  )
  const arc = [0]
  for (let i = 1; i <= last; i++) arc.push(arc[i - 1] + Math.hypot(...sub(centre[i], centre[i - 1])))
  const length = arc[last] || 1
  const girth = Math.max(...rings.map(r => r.reduce((s, p, j) => s + Math.hypot(...sub(p, r[(j + 1) % n])), 0)))
  const su = Math.min(1, girth / 2 / sheet),
    sv = Math.min(1, length / sheet / 2)
  const { points, index } = weave(rings)
  const uvs = points.map((_, i): [number, number] => [
    (1 - Math.abs(1 - (2 * (i % n)) / n)) * su,
    (arc[Math.floor(i / n)] / length) * sv,
  ])
  for (const row of [0, last]) {
    const id = points.length
    points.push(tips?.[row ? 1 : 0] ?? centre[row])
    uvs.push([su / 2, (arc[row] / length) * sv])
    for (let j = 0; j < n; j++) {
      const a = row * n + j,
        b = row * n + ((j + 1) % n)
      index.push(...(row ? [a, b, id] : [b, a, id]))
    }
  }
  const form = relief(points, index)
  // Callers wind their rings either way round. Face outwards.
  let out = 0
  for (let i = 0; i < n * rings.length; i++) out += dot(form.normals[i], sub(points[i], centre[Math.floor(i / n)]))
  const flip = out < 0 ? -1 : 1
  if (flip < 0) for (let i = 0; i < index.length; i += 3) [index[i + 1], index[i + 2]] = [index[i + 2], index[i + 1]]
  const tones = points.map((p, i): Vec => {
    const up = form.normals[i][1] * flip
    const t = i < n * rings.length ? Math.floor(i / n) / last : i === n * rings.length ? 0 : 1
    const c = coat(plus(p, at), up, t)
    // Hollows such as the armpit and the flank stay in shade.
    const shade =
      (0.74 + 0.26 * smooth(up * 0.5 + 0.5)) *
      (1 + clamp(form.curve[i] * flip * 0.7, -0.28, 0.06)) *
      (fine ? 0.94 + 0.12 * noise3(p, 70, 3) : 1)
    return [c[0] * gain[0] * shade, c[1] * gain[1] * shade, c[2] * gain[2] * shade]
  })
  k.patch(points, index, tones, skin, -1, uvs)
}

interface Rib {
  z: number
  y: number
  w: number
  /** Radius above and below the spine. */
  h: number
  lo?: number
  /** Width of the top relative to the middle: hips and withers. */
  top?: number
  /** 2 is an ellipse, more is boxier. */
  sq?: number
}
/** A bone under the hide or a hollow: x (mirrored), y, z, reach, height. */
type Bump = [number, number, number, number, number]
const keys = ['z', 'y', 'w', 'h', 'lo', 'top', 'sq'] as const
/** Ribs along a spine with a smooth hide stretched over them. */
function hide(
  k: Kit,
  ribs: Rib[],
  fine: boolean,
  coat: Tone,
  sides: number | [number, number] = 12,
  skin = Skin.Plaster,
  shag = 0,
  at?: Vec,
  bumps: Bump[] = []
) {
  const [near, far] = typeof sides === 'number' ? [sides, Math.max(5, Math.round(sides / 2))] : sides
  const steps = fine ? 3 : 1,
    n = fine ? near : far
  const full = ribs.map(r => ({ lo: r.h, top: 1, sq: 2, ...r }))
  // The distant statue keeps the triangles of the old, plainer beasts.
  const thin = typeof sides === 'number' ? full.length >= 8 : full.length >= 4
  const use = fine || !thin ? full : full.filter((_, i) => i % 2 === 0 || i === full.length - 1)
  const list: typeof full = []
  const pick = (i: number) => use[Math.max(0, Math.min(use.length - 1, i))]
  for (let i = 0; i < use.length - 1; i++)
    for (let j = 0; j < steps; j++) {
      const t = j / steps,
        [a, b, c, d] = [pick(i - 1), pick(i), pick(i + 1), pick(i + 2)]
      const f = (key: (typeof keys)[number]) =>
        b[key] +
        0.5 *
          t *
          (c[key] -
            a[key] +
            t * (2 * a[key] - 5 * b[key] + 4 * c[key] - d[key] + t * (3 * (b[key] - c[key]) + d[key] - a[key])))
      const r = Object.fromEntries(keys.map(key => [key, f(key)])) as typeof b
      list.push({
        ...r,
        w: Math.max(0.003, r.w),
        h: Math.max(0.003, r.h),
        lo: Math.max(0.003, r.lo),
        sq: Math.max(1.2, r.sq),
      })
    }
  list.push(use[use.length - 1])
  const along = list.map((_, i) => {
    const a = list[Math.max(0, i - 1)],
      b = list[Math.min(list.length - 1, i + 1)]
    return unit([0, b.y - a.y, b.z - a.z])
  })
  const rings = list.map((r, i) => {
    const [, dy, dz] = along[i]
    return Array.from({ length: n }, (_, j): Vec => {
      const q = Math.PI / 2 - (j * tau) / n,
        c = Math.cos(q),
        s = Math.sin(q),
        e = 2 / r.sq
      const fx = Math.sign(c) * Math.abs(c) ** e,
        fy = Math.sign(s) * Math.abs(s) ** e
      const ruff = shag ? 1 + shag * (noise3([c * 2, s * 2, i * 0.6], 2.1, 5) - 0.5) : 1
      const w = r.w * (fy > 0 ? mix(1, r.top, fy) : 1) * ruff,
        l = fy * (fy > 0 ? r.h : r.lo) * ruff
      const p: Vec = [fx * w, r.y + dz * l, r.z - dy * l]
      if (!bumps.length) return p
      // Bones under the hide push it out radially, hollows pull it in.
      let push = 0
      const o = at ?? [0, 0, 0]
      for (const [bx, by, bz, br, bh] of bumps)
        push +=
          bh * Math.exp(-((Math.abs(p[0]) - bx) ** 2 + (p[1] + o[1] - by) ** 2 + (p[2] + o[2] - bz) ** 2) / (br * br))
      const out = unit([p[0], p[1] - r.y, p[2] - r.z])
      return plus(p, scaled(out, push))
    })
  })
  const tips = [0, list.length - 1].map((i): Vec => {
    const r = list[i],
      d = (i ? 0.3 : -0.3) * Math.min(r.w, r.h)
    return [0, r.y + along[i][1] * d, r.z + along[i][2] * d]
  })
  pelt(k, rings, coat, fine, skin, at, tips)
}
/** Ribs along a straight line from the poll to the nose, given as
 * [t, w, h, lo, top, sq], t running from 0 at the poll to 1 at the nose. */
const skull = (from: [number, number], to: [number, number], list: number[][]): Rib[] =>
  list.map(([t, w, h, lo, top = 1, sq = 2]) => ({
    y: mix(from[0], to[0], t),
    z: mix(from[1], to[1], t),
    w,
    h,
    lo,
    top,
    sq,
  }))

interface Joint {
  y: number
  z: number
  /** Half width across and half depth front to back. */
  w: number
  d: number
  /** Extra depth behind: the point of the hock or the elbow. */
  back?: number
  /** Kept in the distant statue. */
  far?: boolean
  /** Only in the distant statue. */
  only?: boolean
}
/** A limb in the plane of the body: ring after ring along the bones. */
function stalk(k: Kit, fine: boolean, joints: Joint[], coat: Tone, at: Vec, sides = 10, hoof?: Vec) {
  const use = joints.filter(j => (fine ? !j.only : j.far || j.only))
  const n = fine ? sides : 4
  const rings = use.map((j, i) => {
    const a = use[Math.max(0, i - 1)],
      b = use[Math.min(use.length - 1, i + 1)]
    const dy = b.y - a.y,
      dz = b.z - a.z,
      l = Math.hypot(dy, dz) || 1
    return Array.from({ length: n }, (_, q): Vec => {
      const ang = Math.PI / 2 - (q * tau) / n,
        s = Math.sin(ang)
      const d = j.d * (s < 0 ? 1 + (j.back ?? 0) : 1) * s
      return [Math.cos(ang) * j.w, j.y + (dz / l) * d, j.z - (dy / l) * d]
    })
  })
  const tone: Tone = hoof ? (p, up, t) => (p[1] < 0.012 ? hoof : coat(p, up, t)) : coat
  pelt(k, rings, tone, fine, hair, at)
}
/** Two claws of a cloven hoof below the pastern, and the dewclaws behind. */
function cloven(k: Kit, y: number, z: number, ground: number, r: number, c: Vec, dew = true) {
  for (const s of [-1, 1]) {
    const x = s * r * 0.5
    limb(
      k,
      [
        { p: [x, y + r * 0.4, z - r * 0.15], r: r * 0.5, s: r * 0.72 },
        { p: [x * 1.04, mix(y, ground, 0.45), z + r * 0.2], r: r * 0.56, s: r * 0.92 },
        { p: [x * 1.1, ground + r * 0.18, z + r * 0.48], r: r * 0.6, s: r * 1.12 },
        { p: [x * 1.1, ground + 0.002, z + r * 0.5], r: r * 0.52, s: r * 1.02 },
      ],
      6,
      [scaled(c, 1.15), c, scaled(c, 0.85), scaled(c, 0.7)]
    )
    if (dew) orb(k, [s * r * 0.55, y + r * 1.2, z - r * 1.05], [r * 0.24, r * 0.34, r * 0.3], c, 0)
  }
}
/** Toes at the front of a paw. */
function toes(k: Kit, y: number, z: number, r: number, c: Vec) {
  for (const s of [-1.5, -0.5, 0.5, 1.5])
    orb(k, [s * r * 0.42, y, z - Math.abs(s) * r * 0.22], [r * 0.3, r * 0.36, r * 0.42], c, 0)
}

/** Forelimb of a hoofed beast from the shoulder to the pastern. */
const fore = (l: number, r: number, bulk = 1): Joint[] => [
  { y: 0.3 * l, z: -0.02 * l, w: 1.5 * r * bulk, d: 3.2 * r * bulk, far: true },
  { y: 0.08 * l, z: -0.04 * l, w: 1.6 * r * bulk, d: 3.0 * r * bulk, back: 0.25 },
  { y: -0.14 * l, z: 0, w: 1.55 * r * bulk, d: 2.3 * r * bulk },
  { y: -0.4 * l, z: 0.015 * l, w: 1.25 * r, d: 1.45 * r },
  { y: -0.51 * l, z: 0.02 * l, w: 1.4 * r, d: 1.5 * r, far: true },
  { y: -0.6 * l, z: 0.012 * l, w: 1.1 * r, d: 1.2 * r },
  { y: -0.8 * l, z: 0.005 * l, w: 1.0 * r, d: 1.05 * r },
  { y: -0.875 * l, z: 0.015 * l, w: 1.2 * r, d: 1.35 * r, back: 0.2 },
  { y: -0.93 * l, z: 0.045 * l, w: 1.04 * r, d: 1.1 * r },
  { y: -l, z: 0.07 * l, w: 1.1 * r, d: 1.3 * r, only: true },
]
/** Hind limb: stifle forward, hock back, the cannon slanting to the hoof. */
const hind = (l: number, r: number, bulk = 1): Joint[] => [
  { y: 0.3 * l, z: 0, w: 1.5 * r * bulk, d: 4.1 * r * bulk, far: true },
  { y: 0.04 * l, z: 0.05 * l, w: 1.7 * r * bulk, d: 3.8 * r * bulk },
  { y: -0.2 * l, z: 0.03 * l, w: 1.6 * r * bulk, d: 2.7 * r * bulk },
  { y: -0.42 * l, z: -0.06 * l, w: 1.3 * r, d: 1.8 * r, back: 0.15 },
  { y: -0.53 * l, z: -0.1 * l, w: 1.2 * r, d: 1.5 * r, back: 0.45, far: true },
  { y: -0.61 * l, z: -0.085 * l, w: 1.04 * r, d: 1.22 * r },
  { y: -0.81 * l, z: -0.035 * l, w: 1.0 * r, d: 1.05 * r },
  { y: -0.88 * l, z: -0.015 * l, w: 1.2 * r, d: 1.35 * r, back: 0.2 },
  { y: -0.935 * l, z: 0.015 * l, w: 1.04 * r, d: 1.1 * r },
  { y: -l, z: 0.045 * l, w: 1.1 * r, d: 1.3 * r, only: true },
]
/** A hoofed leg; its pivot is the hip, `at` where that sits on the body. */
function hoofed(
  k: Kit,
  fine: boolean,
  joints: Joint[],
  l: number,
  r: number,
  coat: Tone,
  at: Vec,
  hoof: Vec,
  dew = true
) {
  stalk(k, fine, joints, coat, at, 10, hoof)
  if (!fine) return
  const p = joints[joints.length - 2]
  cloven(k, p.y, p.z, -l, r, hoof, dew)
}
/** Foreleg of a hunter, standing on its toes. */
const forepaw = (l: number, r: number, bulk = 1): Joint[] => [
  { y: 0.3 * l, z: -0.02 * l, w: 1.4 * r * bulk, d: 3.0 * r * bulk, far: true },
  { y: 0.06 * l, z: -0.05 * l, w: 1.6 * r * bulk, d: 2.6 * r * bulk, back: 0.3 },
  { y: -0.2 * l, z: 0, w: 1.45 * r * bulk, d: 1.8 * r * bulk },
  { y: -0.55 * l, z: 0.01 * l, w: 1.08 * r, d: 1.22 * r, far: true },
  { y: -0.78 * l, z: 0.015 * l, w: 1.0 * r, d: 1.08 * r },
  { y: -0.88 * l, z: 0.04 * l, w: 1.02 * r, d: 1.0 * r },
  { y: -0.95 * l, z: 0.1 * l, w: 1.25 * r, d: 0.95 * r },
  { y: -0.98 * l, z: 0.19 * l, w: 1.2 * r, d: 0.72 * r, far: true },
  { y: -0.985 * l, z: 0.25 * l, w: 0.7 * r, d: 0.42 * r },
]
const hindpaw = (l: number, r: number, bulk = 1): Joint[] => [
  { y: 0.3 * l, z: 0, w: 1.4 * r * bulk, d: 3.7 * r * bulk, far: true },
  { y: 0.02 * l, z: 0.06 * l, w: 1.7 * r * bulk, d: 3.4 * r * bulk },
  { y: -0.3 * l, z: -0.06 * l, w: 1.4 * r * bulk, d: 2.0 * r * bulk },
  { y: -0.55 * l, z: -0.16 * l, w: 1.0 * r, d: 1.25 * r, back: 0.4, far: true },
  { y: -0.8 * l, z: -0.1 * l, w: 0.95 * r, d: 1.0 * r },
  { y: -0.92 * l, z: -0.04 * l, w: 1.0 * r, d: 1.0 * r },
  { y: -0.96 * l, z: 0.06 * l, w: 1.25 * r, d: 0.95 * r },
  { y: -0.98 * l, z: 0.15 * l, w: 1.15 * r, d: 0.72 * r, far: true },
  { y: -0.985 * l, z: 0.21 * l, w: 0.65 * r, d: 0.42 * r },
]
function pawed(k: Kit, fine: boolean, joints: Joint[], l: number, r: number, coat: Tone, at: Vec, claw: Vec) {
  stalk(k, fine, joints, coat, at, 9)
  if (!fine) return
  const tip = joints[joints.length - 1]
  toes(k, -l + r * 0.32, tip.z - r * 0.15, r, scaled(coat([at[0], 0.01, at[2] + tip.z], 0, 1), 0.92))
  for (const s of [-0.5, 0.5])
    orb(k, [s * r * 0.5, -l + r * 0.2, tip.z + r * 0.25], [r * 0.1, r * 0.1, r * 0.2], claw, 0)
}
/** A tail as rings along its own spine below the rump. */
function tail(k: Kit, fine: boolean, joints: Joint[], coat: Tone, at: Vec, sides = 8) {
  stalk(k, fine, joints, coat, at, sides)
}

/** A feather or an ear: a thin leaf along a path, with a raised quill. */
function blade(k: Kit, path: Vec[], side: Vec, width: number[], from: Vec, to = from, lift = 0.12) {
  const points: Vec[] = [],
    tones: Vec[] = [],
    index: number[] = []
  const last = path.length - 1
  path.forEach((p, i) => {
    const c = blend(from, to, i / last),
      w = scaled(side, width[i])
    points.push(plus(p, scaled(w, -1)), [p[0], p[1] + width[i] * lift, p[2]], plus(p, w))
    tones.push(scaled(c, 0.8), scaled(c, 1.06), scaled(c, 0.86))
    if (i)
      for (const j of [0, 1]) {
        const a = (i - 1) * 3 + j,
          b = a + 1
        index.push(a, b, b + 3, a, b + 3, a + 3)
      }
  })
  k.patch(points, index, tones, Skin.Plaster, 0.2)
}
/** A cupped ear, darker outside, pale and pink inside, opening towards `face`. */
function lug(k: Kit, root: Vec, tip: Vec, face: Vec, w: number, outer: Vec, inner: Vec, cup = 0.4, bend = 0) {
  const dir = unit(sub(tip, root)),
    side = unit(cross(dir, face)),
    n = unit(cross(side, dir))
  const rows = [0, 0.3, 0.65, 1],
    widths = [0.55, 1, 0.78, 0.06]
  for (const [layer, c] of [
    [-1, outer],
    [1, inner],
  ] as [number, Vec][]) {
    const points: Vec[] = [],
      tones: Vec[] = [],
      index: number[] = []
    rows.forEach((t, i) => {
      const ww = widths[i] * w
      const mid = plus(blend(root, tip, t), scaled(n, bend * Math.sin(t * Math.PI) * w + layer * 0.0015))
      points.push(plus(mid, scaled(side, -ww)), plus(mid, scaled(n, -cup * ww)), plus(mid, scaled(side, ww)))
      const tc = layer > 0 ? blend(inner, outer, clamp(t * 1.6 - 0.6)) : c
      tones.push(scaled(outer, 0.9), scaled(tc, layer > 0 ? 0.8 : 1), scaled(outer, 0.92))
      if (i)
        for (const j of [0, 1]) {
          const a = (i - 1) * 3 + j,
            b = a + 1
          index.push(a, b, b + 3, a, b + 3, a + 3)
        }
    })
    k.patch(points, index, tones, Skin.Plaster, 0.1)
  }
}
/** A narrow lock of hair, bristle or beard. */
function tuft(k: Kit, root: Vec, tip: Vec, w: number, c: Vec, face: Vec = [1, 0, 0]) {
  const dir = unit(sub(tip, root)),
    side = scaled(unit(cross(dir, face)), w)
  const mid = blend(root, tip, 0.45)
  k.patch(
    [
      plus(root, scaled(side, -1)),
      plus(root, side),
      plus(mid, scaled(side, -0.7)),
      plus(mid, scaled(side, 0.7)),
      tip,
    ],
    [0, 1, 3, 0, 3, 2, 2, 3, 4],
    [scaled(c, 0.7), scaled(c, 0.75), c, c, scaled(c, 1.12)],
    hair,
    0.2
  )
}
function orb(k: Kit, p: Vec, r: Vec, c: Vec, detail = 1, skin = Skin.Plain) {
  const { points, index } = ball(detail)
  k.patch(
    points.map((v): Vec => [p[0] + v[0] * r[0], p[1] + v[1] * r[1], p[2] + v[2] * r[2]]),
    index,
    points.map(v => scaled(c, 0.86 + 0.16 * v[1])),
    skin
  )
}
function eyes(k: Kit, x: number, y: number, z: number, r: number, ring?: Vec) {
  for (const s of [-1, 1]) {
    if (ring) orb(k, [s * (x - r * 0.35), y, z], [r * 0.9, r * 1.35, r * 1.5], ring, 0)
    orb(k, [s * x, y, z], [r * 0.7, r, r], [0.07, 0.05, 0.045], 0)
    // A single lit point brings the eye to life.
    orb(k, [s * (x + r * 0.55), y + r * 0.45, z + r * 0.2], [r * 0.24, r * 0.24, r * 0.24], [0.95, 0.95, 0.92], 0)
  }
}
/** A mammal's eye in its socket: dark and moist, hooded by an upper lid
 * and set on a soft lower one. Without the lids every beast stares. */
function gaze(
  k: Kit,
  x: number,
  y: number,
  z: number,
  r: number,
  lid: Vec,
  iris: Vec = [0.1, 0.065, 0.045],
  slot = 0
) {
  const d = r > 0.009 ? 1 : 0
  for (const s of [-1, 1]) {
    const p: Vec = [s * x, y, z]
    orb(k, p, [r * 0.75, r, r * 1.1], iris, d)
    // A goat's pupil is a dark bar across the amber.
    if (slot) orb(k, [p[0] + s * r * 0.6, y, z + r * 0.12], [r * 0.2, r * 0.22, r * 0.62], [0.04, 0.03, 0.03], 0)
    orb(k, [p[0] + s * r * 0.55, y + r * 0.35, z + r * 0.35], [r * 0.16, r * 0.16, r * 0.16], [0.8, 0.8, 0.76], 0)
    orb(k, [p[0] + s * r * 0.02, y + r * 0.8, z - r * 0.06], [r * 0.84, r * 0.52, r * 1.22], lid, d)
    orb(k, [p[0] - s * r * 0.04, y - r * 0.86, z - r * 0.05], [r * 0.8, r * 0.38, r * 1.12], scaled(lid, 0.92), 0)
  }
}
/** Nostrils as dark commas on the nose. */
function nostrils(k: Kit, x: number, y: number, z: number, r: number, c: Vec = [0.12, 0.08, 0.07]) {
  for (const s of [-1, 1]) {
    orb(k, [s * x, y, z], [r * 0.8, r, r * 0.55], c, 0)
    orb(k, [s * (x + r * 0.55), y + r * 0.2, z - r * 0.15], [r * 0.5, r * 0.95, r * 0.6], scaled(c, 3.2), 0)
  }
}
export interface Beast {
  body: (k: Kit, fine: boolean) => void
  head: (k: Kit, fine: boolean) => void
  fore: (k: Kit, fine: boolean) => void
  hind: (k: Kit, fine: boolean) => void
  tail?: (k: Kit, fine: boolean) => void
  /** Pivots: height and distance along the spine. */
  neck: [number, number]
  rump: [number, number]
  /** Hips: half width, height, distance. */
  legs: [[number, number, number], [number, number, number]]
  /** Head angle that brings the mouth to the grass. */
  graze: number
  /** How it moves on: a hare hops, a fox trots, a wolf lopes low. */
  gait?: 'walk' | 'hop' | 'trot' | 'lope'
  /** Head carried below the line of the back while moving. */
  low?: number
}

const cream = paint(0xf1e6cf),
  pink = paint(0xc99482),
  horn = paint(0xcdbb98),
  black = paint(0x37302e),
  hoof = paint(0x3a3230),
  claw = paint(0x2a2522)

function cow(kind: number): Beast {
  // 0 red pied with a white head, 1 the plain brown cattle of the uplands.
  const red = paint(kind ? 0x76604e : 0x94502e),
    dark = paint(kind ? 0x45372e : 0x6a3420),
    white = paint(0xece3d2),
    pale = paint(0xdccdb4),
    nose = paint(kind ? 0x3d3535 : 0xc2958c)
  const neck: Vec = [0, 0.7, 0.45],
    nostril: Vec = [0, 0.585, 0.935]
  const coat: Tone = (p, up) => {
    const m = Math.hypot(p[0] * 0.7, p[1] - nostril[1], p[2] - nostril[2])
    const eye = Math.min(
      Math.hypot(p[0] - 0.086, p[1] - 0.785, p[2] - 0.79),
      Math.hypot(p[0] + 0.086, p[1] - 0.785, p[2] - 0.79)
    )
    const head = smooth(clamp((p[2] - 0.72) * 30)) * smooth(clamp((p[1] - 0.52) * 20))
    let c: Vec
    if (kind) {
      // Darker over the shoulders and the hams, pale under the belly and
      // round the muzzle, a faint light line along the back.
      const shade = smooth(clamp((p[2] - 0.45) * 3)) * 0.2 + clamp((0.3 - p[1]) * 3) * 0.45
      c = blend(red, dark, shade + (grain(p, 9, 3) - 0.5) * 0.12)
      c = blend(c, pale, clamp(-up - 0.35) * 0.55 + (Math.abs(p[0]) < 0.03 && up > 0.85 && p[2] < 0.4 ? 0.25 : 0))
      c = blend(c, pale, smooth(clamp((0.085 - m) * 30)) * 0.85 + smooth(clamp((0.032 - eye) * 60)) * 0.5)
      return m < 0.045 ? nose : c
    }
    const patch = smooth(clamp((grain(p, 2.2, 7) - 0.58) * 26))
    const belly = smooth(clamp((p[1] - 0.37 + 0.08 * (grain(p, 6, 2) - 0.5)) * 16))
    const sock = smooth(clamp((p[1] - 0.25 + 0.07 * (grain(p, 7, 4) - 0.5)) * 18))
    const face = head * (1 - smooth(clamp((0.04 - eye) * 50)))
    c = blend(white, red, (1 - patch) * belly * sock * (1 - face))
    c = blend(c, dark, clamp(up * 0.5) * (1 - patch) * belly * 0.25)
    return m < 0.05 ? blend(nose, white, smooth(clamp((m - 0.035) * 70))) : c
  }
  const legs: Beast['legs'] = [
    [0.115, 0.46, 0.34],
    [0.125, 0.48, -0.45],
  ]
  return {
    neck: [neck[1], neck[2]],
    rump: [0.755, -0.6],
    graze: 1.04,
    legs,
    body(k, fine) {
      hide(
        k,
        [
          { z: -0.67, y: 0.73, w: 0.04, h: 0.05, lo: 0.05 },
          { z: -0.61, y: 0.705, w: 0.11, h: 0.095, lo: 0.13, sq: 2.5 },
          { z: -0.5, y: 0.665, w: 0.18, h: 0.14, lo: 0.205, top: 1.06, sq: 2.7 },
          { z: -0.37, y: 0.635, w: 0.21, h: 0.175, lo: 0.235, top: 1.12, sq: 2.8 },
          { z: -0.22, y: 0.605, w: 0.222, h: 0.18, lo: 0.262, sq: 2.4 },
          { z: -0.02, y: 0.59, w: 0.255, h: 0.195, lo: 0.285, top: 0.88, sq: 2.1 },
          { z: 0.18, y: 0.6, w: 0.24, h: 0.2, lo: 0.27, top: 0.8, sq: 2.1 },
          { z: 0.34, y: 0.625, w: 0.2, h: 0.21, lo: 0.25, top: 0.66, sq: 2.2 },
          { z: 0.46, y: 0.63, w: 0.158, h: 0.18, lo: 0.225, top: 0.62, sq: 2.2 },
          { z: 0.555, y: 0.625, w: 0.11, h: 0.125, lo: 0.165, top: 0.66 },
          { z: 0.6, y: 0.625, w: 0.05, h: 0.06, lo: 0.07 },
        ],
        fine,
        coat,
        [20, 8],
        hair,
        0,
        undefined,
        [
          [0.17, 0.79, -0.37, 0.06, 0.028],
          [0.075, 0.77, -0.61, 0.045, 0.022],
          [0.205, 0.62, -0.23, 0.08, -0.03],
          [0.16, 0.7, 0.35, 0.08, 0.014],
          [0.165, 0.52, 0.45, 0.055, 0.018],
          [0.14, 0.43, 0.3, 0.045, 0.012],
          [0.15, 0.48, -0.5, 0.07, 0.016],
          [0.24, 0.5, 0.0, 0.1, 0.01],
        ]
      )
      if (!fine) return
      const bag = scaled(pink, kind ? 0.95 : 1)
      orb(k, [0, 0.39, -0.37], [0.075, kind ? 0.05 : 0.068, 0.095], bag, 2)
      for (const s of [-1, 1])
        for (const z of [-0.42, -0.33])
          limb(
            k,
            [
              { p: [s * 0.035, 0.36, z], r: 0.012 },
              { p: [s * 0.036, 0.32, z], r: 0.01 },
              { p: [s * 0.036, 0.305, z], r: 0.004 },
            ],
            5,
            [bag, bag, scaled(bag, 0.8)]
          )
    },
    head(k, fine) {
      const poll: [number, number] = [0.1, 0.29],
        tip: [number, number] = [-0.11, 0.47]
      hide(
        k,
        [
          { z: -0.1, y: -0.06, w: 0.12, h: 0.12, lo: 0.15 },
          { z: 0.04, y: -0.035, w: 0.125, h: 0.12, lo: 0.2 },
          { z: 0.15, y: 0.0, w: 0.105, h: 0.1, lo: 0.185 },
          { z: 0.235, y: 0.045, w: 0.085, h: 0.085, lo: 0.13 },
          { z: 0.29, y: 0.08, w: 0.068, h: 0.06, lo: 0.08 },
        ],
        fine,
        coat,
        [16, 5],
        hair,
        0,
        neck
      )
      hide(
        k,
        skull(poll, tip, [
          [-0.1, 0.055, 0.045, 0.06],
          [0, 0.08, 0.05, 0.09, 1.35, 2.8],
          [0.17, 0.09, 0.045, 0.12, 1.15, 2.6],
          [0.38, 0.072, 0.04, 0.1, 1, 2.6],
          [0.6, 0.06, 0.038, 0.072, 1, 2.6],
          [0.8, 0.062, 0.038, 0.056, 1, 3],
          [0.93, 0.068, 0.04, 0.048, 1, 3.2],
          [1.0, 0.062, 0.034, 0.04, 1, 3.2],
          [1.04, 0.036, 0.02, 0.022, 1, 2.6],
        ]),
        fine,
        coat,
        [16, 6],
        hair,
        0,
        neck
      )
      const hornTip = black
      for (const s of [-1, 1])
        limb(
          k,
          [
            { p: [s * 0.052, 0.145, 0.28], r: 0.02 },
            { p: [s * 0.115, 0.168, 0.295], r: 0.017 },
            { p: [s * 0.16, 0.215, 0.325], r: 0.011 },
            { p: [s * 0.163, 0.262, 0.35], r: 0.003 },
          ],
          fine ? 7 : 3,
          [scaled(horn, 0.8), horn, horn, hornTip]
        )
      if (!fine) return
      // The lower jaw and the lip below the muzzle.
      const d = 0.042
      hide(
        k,
        skull(
          [poll[0] - 0.65 * d, poll[1] - 0.76 * d],
          [tip[0] - 0.65 * d, tip[1] - 0.76 * d],
          [
            [0.5, 0.042, 0.022, 0.026],
            [0.78, 0.044, 0.02, 0.022],
            [0.95, 0.04, 0.016, 0.016],
            [1.01, 0.022, 0.01, 0.01],
          ]
        ),
        fine,
        coat,
        10,
        hair,
        0,
        neck
      )
      gaze(k, 0.086, 0.078, 0.334, 0.013, scaled(coat([0.09, 0.79, 0.8], 0.5, 0), 0.85))
      nostrils(k, 0.028, -0.113, 0.49, 0.011)
      const lobe = scaled(coat([0.09, 0.8, 0.72], 0.3, 0), 0.95)
      for (const s of [-1, 1])
        lug(
          k,
          [s * 0.072, 0.11, 0.27],
          [s * 0.19, 0.075, 0.25],
          [0, -0.35, 1],
          0.04,
          lobe,
          blend(pink, cream, 0.4),
          0.6
        )
      for (let i = 0; i < 7; i++) {
        const a = i * 2.4,
          x = 0.035 * Math.sin(a)
        tuft(
          k,
          [x, 0.14, 0.29 + 0.01 * Math.cos(a)],
          [x * 1.4, 0.135, 0.33 + 0.012 * Math.cos(a * 1.3)],
          0.012,
          scaled(coat([x, 0.84, 0.75], 1, 0), 1.05),
          [0, 1, 0]
        )
      }
      if (kind) return
      // A bell on a leather strap.
      const strap: Vec[] = Array.from({ length: 11 }, (_, i): Vec => {
        const a = (i / 10) * tau
        return [0.128 * Math.cos(a), -0.02 + Math.sin(a) * (Math.sin(a) > 0 ? 0.124 : 0.2), 0.1]
      })
      for (let i = 1; i < strap.length; i++)
        k.tube(strap[i - 1], strap[i], 0.008, 0.008, 0x6b3f24, Skin.Plain, 4, false)
      k.cylinder(0, -0.27, 0.1, 0.034, 0.018, 0.066, 0xb98c3f, 8)
    },
    fore: (k, f) => hoofed(k, f, fore(0.46, 0.03), 0.46, 0.03, coat, legs[0], hoof),
    hind: (k, f) => hoofed(k, f, hind(0.48, 0.031, 1.1), 0.48, 0.031, coat, legs[1], hoof),
    tail(k, fine) {
      const at: Vec = [0, 0.755, -0.6]
      const brush: Tone = (p, up, t) => (t > 0.62 ? (kind ? dark : white) : coat(p, up, t))
      tail(
        k,
        fine,
        [
          { y: 0.0, z: 0.03, w: 0.024, d: 0.026, far: true },
          { y: -0.05, z: -0.035, w: 0.02, d: 0.02 },
          { y: -0.2, z: -0.055, w: 0.013, d: 0.013, far: true },
          { y: -0.35, z: -0.05, w: 0.011, d: 0.011 },
          { y: -0.4, z: -0.048, w: 0.024, d: 0.022 },
          { y: -0.47, z: -0.045, w: 0.026, d: 0.024 },
          { y: -0.53, z: -0.04, w: 0.004, d: 0.004, far: true },
        ],
        brush,
        at,
        8
      )
      if (!fine) return
      for (let i = 0; i < 6; i++) {
        const a = i * 1.05
        tuft(
          k,
          [0.012 * Math.sin(a), -0.42, -0.048 + 0.012 * Math.cos(a)],
          [0.03 * Math.sin(a), -0.56, -0.04 + 0.03 * Math.cos(a)],
          0.012,
          kind ? dark : white,
          [Math.cos(a), 0, -Math.sin(a)]
        )
      }
    },
  }
}

function deer(stag: boolean): Beast {
  const coat = paint(stag ? 0x8a5634 : 0xa06a42),
    mane = paint(0x5b3e2a),
    pale = paint(0xe0c9a0),
    rump = paint(0xd9c29a),
    shank = paint(0x6d5340)
  const neck: Vec = [0, 0.6, 0.27]
  const tone: Tone = (p, up) => {
    const n = grain(p, 6, 5) - 0.5
    let c = blend(coat, scaled(coat, 0.82), clamp(up) * 0.35 + n * 0.3)
    // Stags wear a dark, shaggy mane in autumn.
    if (stag)
      c = blend(
        c,
        mane,
        smooth(clamp((p[2] - 0.22) * 9)) * smooth(clamp((p[1] - 0.45) * 8)) * smooth(clamp((0.86 - p[1]) * 9))
      )
    c = blend(c, pale, smooth(clamp(-up * 1.4 - 0.4)) * smooth(clamp((p[1] - 0.25) * 9)))
    c = blend(c, shank, smooth(clamp((0.3 - p[1]) * 6)))
    // The pale patch round the tail, ringed in darker hair.
    const disc = Math.hypot(p[0] * 1.3, (p[1] - 0.56) * 0.9, Math.min(0, p[2] + 0.33) * 2.4)
    c = blend(c, rump, smooth(clamp((0.14 - disc) * 40)) * smooth(clamp((-0.27 - p[2]) * 30)))
    const muzzle = Math.hypot(p[0], p[1] - 0.79, p[2] - 0.635)
    if (muzzle < 0.022) return black
    return blend(c, pale, smooth(clamp((0.045 - muzzle) * 60)) * 0.8)
  }
  const legs: Beast['legs'] = [
    [0.066, 0.41, 0.2],
    [0.072, 0.42, -0.28],
  ]
  return {
    neck: [neck[1], neck[2]],
    rump: [0.6, -0.375],
    graze: 1.32,
    legs,
    body: (k, fine) =>
      hide(
        k,
        [
          { z: -0.42, y: 0.585, w: 0.03, h: 0.04, lo: 0.045 },
          { z: -0.385, y: 0.57, w: 0.075, h: 0.06, lo: 0.09, sq: 2.4 },
          { z: -0.3, y: 0.548, w: 0.103, h: 0.083, lo: 0.13, top: 1.05, sq: 2.5 },
          { z: -0.18, y: 0.538, w: 0.098, h: 0.086, lo: 0.102, sq: 2.3 },
          { z: -0.03, y: 0.532, w: 0.11, h: 0.09, lo: 0.122, top: 0.9 },
          { z: 0.12, y: 0.535, w: 0.11, h: 0.1, lo: 0.142, top: 0.78 },
          { z: 0.22, y: 0.548, w: 0.095, h: 0.1, lo: 0.135, top: 0.64 },
          { z: 0.3, y: 0.548, w: 0.068, h: 0.078, lo: 0.105, top: 0.7 },
          { z: 0.34, y: 0.548, w: 0.034, h: 0.04, lo: 0.05 },
        ],
        fine,
        tone,
        [16, 6],
        hair,
        0,
        undefined,
        [
          [0.075, 0.62, -0.28, 0.04, 0.012],
          [0.04, 0.6, -0.39, 0.03, 0.01],
          [0.1, 0.52, -0.14, 0.05, -0.014],
          [0.085, 0.58, 0.22, 0.05, 0.01],
          [0.08, 0.47, 0.28, 0.035, 0.01],
          [0.075, 0.42, 0.17, 0.03, 0.007],
        ]
      ),
    head(k, fine) {
      const poll: [number, number] = [0.3, 0.125],
        tip: [number, number] = [0.19, 0.37]
      hide(
        k,
        [
          { z: -0.08, y: -0.07, w: 0.075, h: 0.08, lo: 0.1 },
          { z: 0.0, y: -0.005, w: stag ? 0.08 : 0.07, h: 0.08, lo: stag ? 0.13 : 0.1 },
          { z: 0.055, y: 0.085, w: stag ? 0.066 : 0.056, h: 0.065, lo: stag ? 0.1 : 0.078 },
          { z: 0.1, y: 0.18, w: stag ? 0.05 : 0.045, h: 0.052, lo: stag ? 0.07 : 0.058 },
          { z: 0.125, y: 0.25, w: 0.04, h: 0.045, lo: 0.05 },
          { z: 0.14, y: 0.29, w: 0.034, h: 0.035, lo: 0.04 },
        ],
        fine,
        tone,
        [12, 5],
        hair,
        stag && fine ? 0.22 : 0,
        neck
      )
      hide(
        k,
        skull(poll, tip, [
          [-0.1, 0.034, 0.03, 0.04],
          [0, 0.045, 0.035, 0.05, 1.1, 2.4],
          [0.16, 0.05, 0.036, 0.062],
          [0.36, 0.04, 0.03, 0.05],
          [0.6, 0.028, 0.025, 0.034],
          [0.84, 0.024, 0.022, 0.026],
          [0.97, 0.021, 0.018, 0.02],
          [1.03, 0.012, 0.01, 0.01],
        ]),
        fine,
        tone,
        [12, 5],
        hair,
        0,
        neck
      )
      if (stag)
        for (const s of [-1, 1]) {
          const beam: Vec[] = [
            [s * 0.024, 0.33, 0.13],
            [s * 0.066, 0.385, 0.085],
            [s * 0.125, 0.455, 0.06],
            [s * 0.138, 0.535, 0.09],
            [s * 0.108, 0.595, 0.13],
          ]
          limb(
            k,
            beam.map((p, i) => ({ p, r: 0.014 - i * 0.0024 })),
            fine ? 6 : 3,
            beam.map((_, i) => blend(paint(0x6e4c30), cream, i / 5))
          )
          for (const [i, tip] of [
            [1, [s * 0.075, 0.41, 0.175]],
            [2, [s * 0.145, 0.5, 0.155]],
            [3, [s * 0.18, 0.595, 0.065]],
          ] as [number, Vec][])
            k.tube(beam[i], tip, 0.0085, 0.002, 0xa58560, Skin.Plain, fine ? 5 : 3)
          if (fine) orb(k, [s * 0.026, 0.325, 0.135], [0.017, 0.012, 0.017], paint(0x5e4330), 0)
        }
      if (!fine) return
      const d = 0.022
      hide(
        k,
        skull(
          [poll[0] - 0.9 * d, poll[1] - 0.4 * d],
          [tip[0] - 0.9 * d, tip[1] - 0.4 * d],
          [
            [0.55, 0.019, 0.011, 0.011],
            [0.85, 0.017, 0.01, 0.01],
            [0.98, 0.013, 0.008, 0.008],
            [1.02, 0.008, 0.005, 0.005],
          ]
        ),
        fine,
        tone,
        8,
        hair,
        0,
        neck
      )
      gaze(k, 0.046, 0.296, 0.165, 0.0105, scaled(coat, 0.7))
      for (const s of [-1, 1]) orb(k, [s * 0.04, 0.283, 0.185], [0.006, 0.004, 0.009], paint(0x2a1d16), 0)
      nostrils(k, 0.011, 0.198, 0.377, 0.006)
      for (const s of [-1, 1])
        lug(
          k,
          [s * 0.03, 0.325, 0.11],
          [s * 0.125, 0.395, 0.075],
          [s * 0.35, 0.1, 1],
          0.04,
          coat,
          paint(0xd8c0a0),
          0.5
        )
    },
    fore: (k, f) => hoofed(k, f, fore(0.41, 0.0165), 0.41, 0.0165, tone, legs[0], hoof),
    hind: (k, f) => hoofed(k, f, hind(0.42, 0.017, 1.15), 0.42, 0.017, tone, legs[1], hoof),
    tail(k, fine) {
      const at: Vec = [0, 0.6, -0.375]
      tail(
        k,
        fine,
        [
          { y: 0.01, z: 0.03, w: 0.018, d: 0.016, far: true },
          { y: -0.015, z: -0.02, w: 0.022, d: 0.018 },
          { y: -0.06, z: -0.035, w: 0.017, d: 0.012 },
          { y: -0.09, z: -0.035, w: 0.003, d: 0.003, far: true },
        ],
        (_, up) => (up > 0.2 ? scaled(coat, 0.7) : rump),
        at,
        6
      )
    },
  }
}

/** Fleece is a cloud of curls. Their hollows stay dark and warm. */
function fleece(k: Kit, at: Vec, size: Vec, detail: number, wool: Vec, seed: number) {
  const { points, index } = ball(detail)
  const curl = (v: Vec) => 1 - Math.abs(noise3(v, 3.4, seed) * 2 - 1)
  const lumps: number[] = []
  const surface = points.map((v): Vec => {
    const c = detail > 2 ? 0.55 * curl(v) + 0.3 * curl(scaled(v, 2.1)) + 0.15 * curl(scaled(v, 4.7)) : 0.6
    lumps.push(c)
    const w = 0.87 + 0.23 * c
    // The belly is flatter than the back.
    return [
      at[0] + v[0] * w * size[0],
      at[1] + v[1] * w * size[1] * (v[1] < 0 ? 0.86 : 1),
      at[2] + v[2] * w * size[2],
    ]
  })
  const form = relief(surface, index)
  k.patch(
    surface,
    index,
    surface.map((_, i) =>
      scaled(
        blend(wool, paint(0x9c7f5c), clamp(0.78 - lumps[i]) * 0.9 + (points[i][1] < -0.4 ? 0.28 : 0)),
        0.8 + 0.2 * points[i][1] + 0.28 * (lumps[i] - 0.4) + clamp(form.curve[i] * 0.5, -0.12, 0.1)
      )
    ),
    Skin.Fabric
  )
}
function sheep(kind: number): Beast {
  const wool = paint([0xf3ead6, 0x5b463a][kind]),
    face = paint([0x3b322f, 0x2f2826][kind])
  const neck: Vec = [0, 0.39, 0.2]
  const skin: Tone = p => (Math.hypot(p[0], p[1] - 0.355, p[2] - 0.415) < 0.014 ? scaled(face, 0.55) : face)
  const shank: Tone = p => blend(face, wool, smooth(clamp((p[1] - 0.15) * 25)))
  const legs: Beast['legs'] = [
    [0.066, 0.21, 0.13],
    [0.07, 0.215, -0.16],
  ]
  return {
    neck: [neck[1], neck[2]],
    rump: [0.37, -0.24],
    graze: 0.98,
    legs,
    body: (k, fine) => fleece(k, [0, 0.33, -0.015], [0.165, 0.162, 0.275], fine ? 6 : 1, wool, 3 + kind),
    head(k, fine) {
      const poll: [number, number] = [0.045, 0.075],
        tip: [number, number] = [-0.035, 0.215]
      hide(
        k,
        skull(poll, tip, [
          [-0.15, 0.036, 0.034, 0.042],
          [0, 0.045, 0.04, 0.055, 1.1, 2.3],
          [0.25, 0.047, 0.036, 0.054],
          [0.55, 0.035, 0.031, 0.04],
          [0.82, 0.029, 0.028, 0.03, 1, 2.6],
          [0.97, 0.025, 0.021, 0.022, 1, 2.6],
          [1.03, 0.014, 0.01, 0.012],
        ]),
        fine,
        skin,
        [12, 5],
        hair,
        0,
        neck
      )
      if (!fine) return
      fleece(k, [0, 0.085, 0.06], [0.052, 0.036, 0.048], 2, wool, 9)
      fleece(k, [0, 0.0, 0.0], [0.084, 0.092, 0.075], 3, wool, 12)
      gaze(k, 0.043, 0.05, 0.125, 0.0085, scaled(face, 0.9), paint(0x5a4420))
      nostrils(k, 0.012, -0.03, 0.222, 0.0055)
      for (const s of [-1, 1])
        lug(
          k,
          [s * 0.04, 0.06, 0.085],
          [s * 0.115, 0.04, 0.07],
          [0, -0.3, 1],
          0.022,
          face,
          blend(face, pink, 0.5),
          0.45
        )
    },
    fore: (k, f) => hoofed(k, f, fore(0.21, 0.0165, 0.95), 0.21, 0.0165, shank, legs[0], black, false),
    hind: (k, f) => hoofed(k, f, hind(0.215, 0.017, 0.95), 0.215, 0.017, shank, legs[1], black, false),
    tail: (k, fine) => fleece(k, [0, -0.045, -0.035], [0.024, 0.062, 0.024], fine ? 2 : 0, wool, 4),
  }
}
function goat(): Beast {
  const coat = paint(0xc9ae8a),
    dark = paint(0x5c4233)
  const neck: Vec = [0, 0.43, 0.19]
  const tone: Tone = (p, up) => {
    let c = blend(coat, cream, clamp(-up * 0.9 - 0.1) + (grain(p, 9, 2) - 0.5) * 0.4)
    // An eel stripe down the back, dark socks and a dark bridge of the nose.
    c = blend(
      c,
      dark,
      smooth(clamp((0.03 - Math.abs(p[0])) * 60)) * clamp(up * 2 - 1) * smooth(clamp((p[2] + 0.25) * 9))
    )
    c = blend(c, dark, smooth(clamp((0.14 - p[1]) * 14)))
    if (p[2] > 0.27 && p[1] > 0.55) c = blend(c, dark, clamp(up * 2 - 0.4) * 0.8)
    return c
  }
  const legs: Beast['legs'] = [
    [0.056, 0.27, 0.15],
    [0.062, 0.28, -0.2],
  ]
  return {
    neck: [neck[1], neck[2]],
    rump: [0.46, -0.27],
    graze: 1.05,
    legs,
    body: (k, fine) =>
      hide(
        k,
        [
          { z: -0.3, y: 0.405, w: 0.03, h: 0.04, lo: 0.045 },
          { z: -0.26, y: 0.39, w: 0.075, h: 0.06, lo: 0.085, sq: 2.6 },
          { z: -0.18, y: 0.375, w: 0.095, h: 0.075, lo: 0.1, top: 1.12, sq: 2.7 },
          { z: -0.05, y: 0.36, w: 0.11, h: 0.085, lo: 0.125, top: 0.8 },
          { z: 0.08, y: 0.365, w: 0.104, h: 0.09, lo: 0.12, top: 0.72 },
          { z: 0.18, y: 0.385, w: 0.078, h: 0.085, lo: 0.105, top: 0.62 },
          { z: 0.25, y: 0.405, w: 0.05, h: 0.06, lo: 0.07 },
          { z: 0.28, y: 0.41, w: 0.025, h: 0.03, lo: 0.035 },
        ],
        fine,
        tone,
        [14, 6],
        hair,
        0.09
      ),
    head(k, fine) {
      const poll: [number, number] = [0.15, 0.07],
        tip: [number, number] = [0.07, 0.215]
      hide(
        k,
        [
          { z: -0.06, y: -0.035, w: 0.056, h: 0.06, lo: 0.075 },
          { z: 0.0, y: 0.03, w: 0.047, h: 0.05, lo: 0.062 },
          { z: 0.035, y: 0.09, w: 0.04, h: 0.045, lo: 0.05 },
          { z: 0.062, y: 0.14, w: 0.036, h: 0.04, lo: 0.044 },
        ],
        fine,
        tone,
        [10, 5],
        hair,
        fine ? 0.18 : 0,
        neck
      )
      hide(
        k,
        skull(poll, tip, [
          [-0.12, 0.033, 0.03, 0.038],
          [0, 0.041, 0.034, 0.048, 1.1, 2.3],
          [0.22, 0.043, 0.032, 0.048],
          [0.5, 0.032, 0.027, 0.036],
          [0.8, 0.022, 0.022, 0.025],
          [0.96, 0.019, 0.018, 0.019],
          [1.03, 0.01, 0.01, 0.01],
        ]),
        fine,
        tone,
        [10, 5],
        hair,
        0,
        neck
      )
      for (const s of [-1, 1])
        limb(
          k,
          [
            { p: [s * 0.02, 0.172, 0.08], r: 0.014, s: 0.018 },
            { p: [s * 0.032, 0.232, 0.045], r: 0.013, s: 0.016 },
            { p: [s * 0.05, 0.262, -0.025], r: 0.009, s: 0.012 },
            { p: [s * 0.066, 0.242, -0.08], r: 0.003 },
          ],
          fine ? 6 : 3,
          [scaled(horn, 0.62), scaled(horn, 0.74), scaled(horn, 0.68), scaled(horn, 0.5)]
        )
      if (!fine) return
      gaze(k, 0.039, 0.155, 0.11, 0.0082, scaled(coat, 0.8), paint(0xc99b3c), 1)
      nostrils(k, 0.01, 0.083, 0.222, 0.005)
      for (const s of [-1, 1])
        lug(
          k,
          [s * 0.034, 0.16, 0.066],
          [s * 0.11, 0.135, 0.05],
          [s * 0.2, -0.2, 1],
          0.02,
          coat,
          blend(coat, pink, 0.5),
          0.5
        )
      // The beard.
      for (let i = 0; i < 6; i++) {
        const x = (i - 2.5) * 0.004
        tuft(
          k,
          [x, 0.07, 0.178 - Math.abs(x)],
          [x * 1.6, 0.005 - (i % 2) * 0.01, 0.17],
          0.006,
          paint(0xe4d6bd),
          [0, 0, 1]
        )
      }
    },
    fore: (k, f) => hoofed(k, f, fore(0.27, 0.016), 0.27, 0.016, tone, legs[0], black),
    hind: (k, f) => hoofed(k, f, hind(0.28, 0.0165, 1.15), 0.28, 0.0165, tone, legs[1], black),
    tail(k, fine) {
      tail(
        k,
        fine,
        [
          { y: -0.02, z: 0.02, w: 0.014, d: 0.014, far: true },
          { y: 0.03, z: -0.03, w: 0.016, d: 0.014 },
          { y: 0.065, z: -0.05, w: 0.004, d: 0.004, far: true },
        ],
        () => dark,
        [0, 0.46, -0.27],
        6
      )
    },
  }
}
function pig(): Beast {
  const skin = paint(0xd39c88),
    spot = paint(0x4a3a37),
    snout = paint(0xc98a7c)
  const neck: Vec = [0, 0.32, 0.23]
  const coat: Tone = (p, up) => {
    const c = blend(skin, spot, smooth(clamp((grain(p, 3.4, 21) - 0.6) * 22)) * smooth(clamp((0.1 - p[2]) * 8)))
    return blend(c, scaled(c, 1.1), clamp(-up) * 0.3)
  }
  const legs: Beast['legs'] = [
    [0.082, 0.18, 0.18],
    [0.085, 0.19, -0.22],
  ]
  return {
    neck: [neck[1], neck[2]],
    rump: [0.38, -0.33],
    graze: 0.52,
    legs,
    body: (k, fine) =>
      hide(
        k,
        [
          { z: -0.37, y: 0.335, w: 0.03, h: 0.04, lo: 0.045 },
          { z: -0.33, y: 0.318, w: 0.1, h: 0.09, lo: 0.12, sq: 2.4 },
          { z: -0.2, y: 0.3, w: 0.14, h: 0.12, lo: 0.155, top: 1.05, sq: 2.5 },
          { z: 0.0, y: 0.285, w: 0.15, h: 0.125, lo: 0.165, sq: 2.3 },
          { z: 0.17, y: 0.3, w: 0.13, h: 0.12, lo: 0.15, top: 0.9 },
          { z: 0.27, y: 0.31, w: 0.09, h: 0.09, lo: 0.11 },
          { z: 0.31, y: 0.315, w: 0.045, h: 0.045, lo: 0.05 },
        ],
        fine,
        coat,
        [16, 6],
        hair,
        fine ? 0.05 : 0
      ),
    head(k, fine) {
      const poll: [number, number] = [-0.01, 0.02],
        tip: [number, number] = [-0.07, 0.24]
      hide(
        k,
        skull(poll, tip, [
          [-0.4, 0.1, 0.1, 0.12],
          [-0.15, 0.1, 0.085, 0.11],
          [0.1, 0.082, 0.065, 0.085, 1, 2.3],
          [0.35, 0.062, 0.05, 0.062],
          [0.62, 0.046, 0.04, 0.045],
          [0.86, 0.038, 0.034, 0.036],
          [0.96, 0.042, 0.04, 0.04],
          [1.0, 0.041, 0.04, 0.04, 1, 2.2],
          [1.01, 0.03, 0.03, 0.03],
        ]),
        fine,
        (p, up, t) => (p[2] > 0.464 ? snout : coat(p, up, t)),
        [14, 6],
        hair,
        0,
        neck
      )
      if (!fine) return
      const d = 0.03
      hide(
        k,
        skull(
          [poll[0] - 0.9 * d, poll[1] - 0.4 * d],
          [tip[0] - 0.9 * d, tip[1] - 0.4 * d],
          [
            [0.5, 0.04, 0.02, 0.025],
            [0.8, 0.032, 0.016, 0.018],
            [0.92, 0.024, 0.012, 0.012],
            [0.97, 0.014, 0.006, 0.006],
          ]
        ),
        fine,
        coat,
        10,
        hair,
        0,
        neck
      )
      gaze(k, 0.06, 0.005, 0.095, 0.0075, scaled(skin, 0.85))
      for (const s of [-1, 1]) {
        orb(k, [s * 0.014, -0.068, 0.248], [0.007, 0.011, 0.005], [0.32, 0.17, 0.15], 0)
        // Lop ears fall over the eyes.
        lug(
          k,
          [s * 0.05, 0.075, 0.04],
          [s * 0.088, 0.03, 0.135],
          [s * 0.4, 0.8, 0.2],
          0.04,
          scaled(skin, 0.95),
          scaled(pink, 0.9),
          0.3,
          -0.3
        )
      }
    },
    fore: (k, f) => hoofed(k, f, fore(0.18, 0.021, 1.2), 0.18, 0.021, coat, legs[0], spot),
    hind: (k, f) => hoofed(k, f, hind(0.19, 0.021, 1.3), 0.19, 0.021, coat, legs[1], spot),
    tail(k, fine) {
      if (!fine) return
      const curl = Array.from({ length: 10 }, (_, i) => {
        const a = i * 0.95
        return {
          p: [0.024 * Math.sin(a), 0.024 * Math.cos(a) - 0.02, -0.01 - i * 0.0085] as Vec,
          r: 0.009 - i * 0.0006,
        }
      })
      limb(k, curl, 5, 0xc98d7c)
    },
  }
}
/** Dog and cat share the light, springy frame of a hunter. */
function dog(): Beast {
  const brown = paint(0x54382a),
    tan = paint(0xb47a45)
  const neck: Vec = [0, 0.36, 0.15]
  const tone: Tone = (p, up) => {
    const chest = p[2] > 0.1 && up < 0.2 && p[1] > 0.22 && p[1] < 0.4
    let c = up < -0.55 || p[1] < 0.12 ? tan : brown
    if (chest || (p[2] > 0.3 && up < 0)) c = cream
    if (p[2] > 0.27 && p[1] > 0.4)
      c = Math.abs(p[0]) < 0.009 && up > 0 ? cream : p[2] > 0.31 || up < -0.2 ? tan : brown
    return blend(c, scaled(c, 0.85), (grain(p, 8, 4) - 0.5) * 0.6)
  }
  const legs: Beast['legs'] = [
    [0.046, 0.21, 0.12],
    [0.05, 0.215, -0.16],
  ]
  return {
    neck: [neck[1], neck[2]],
    rump: [0.35, -0.22],
    graze: 0.95,
    legs,
    body: (k, fine) =>
      hide(
        k,
        [
          { z: -0.245, y: 0.33, w: 0.022, h: 0.03, lo: 0.03 },
          { z: -0.21, y: 0.32, w: 0.056, h: 0.05, lo: 0.06 },
          { z: -0.12, y: 0.312, w: 0.058, h: 0.052, lo: 0.052 },
          { z: 0.0, y: 0.31, w: 0.068, h: 0.056, lo: 0.075 },
          { z: 0.12, y: 0.315, w: 0.07, h: 0.06, lo: 0.09, top: 0.8 },
          { z: 0.19, y: 0.33, w: 0.05, h: 0.055, lo: 0.07 },
          { z: 0.22, y: 0.335, w: 0.025, h: 0.03, lo: 0.035 },
        ],
        fine,
        tone,
        [14, 6],
        hair,
        fine ? 0.12 : 0
      ),
    head(k, fine) {
      const poll: [number, number] = [0.085, 0.06],
        tip: [number, number] = [0.055, 0.22]
      hide(
        k,
        [
          { z: -0.06, y: -0.04, w: 0.048, h: 0.05, lo: 0.06 },
          { z: 0.0, y: 0.02, w: 0.044, h: 0.045, lo: 0.055 },
          { z: 0.04, y: 0.065, w: 0.036, h: 0.036, lo: 0.04 },
        ],
        fine,
        tone,
        [10, 5],
        hair,
        fine ? 0.14 : 0,
        neck
      )
      hide(
        k,
        skull(poll, tip, [
          [-0.12, 0.034, 0.03, 0.034],
          [0, 0.044, 0.035, 0.042, 1.05],
          [0.25, 0.046, 0.034, 0.042],
          [0.45, 0.027, 0.026, 0.028],
          [0.72, 0.02, 0.019, 0.021],
          [0.95, 0.017, 0.015, 0.016],
          [1.03, 0.01, 0.009, 0.009],
        ]),
        fine,
        tone,
        [12, 5],
        hair,
        0,
        neck
      )
      orb(k, [0, 0.063, 0.224], [0.011, 0.009, 0.008], [0.09, 0.07, 0.07], fine ? 1 : 0)
      if (!fine) return
      const d = 0.018
      hide(
        k,
        skull(
          [poll[0] - d, poll[1] - 0.15 * d],
          [tip[0] - d, tip[1] - 0.15 * d],
          [
            [0.5, 0.02, 0.01, 0.012],
            [0.85, 0.016, 0.008, 0.009],
            [1.0, 0.009, 0.004, 0.004],
          ]
        ),
        fine,
        tone,
        8,
        hair,
        0,
        neck
      )
      gaze(k, 0.03, 0.1, 0.122, 0.0072, scaled(brown, 0.8), paint(0x3a2414))
      for (const s of [-1, 1])
        lug(
          k,
          [s * 0.03, 0.118, 0.07],
          [s * 0.06, 0.122, 0.112],
          [s * 0.6, 0.3, 0.75],
          0.02,
          brown,
          scaled(tan, 0.8),
          0.3,
          0.2
        )
    },
    fore: (k, f) => pawed(k, f, forepaw(0.21, 0.0145), 0.21, 0.0145, tone, legs[0], claw),
    hind: (k, f) => pawed(k, f, hindpaw(0.215, 0.0145, 1.15), 0.215, 0.0145, tone, legs[1], claw),
    tail: (k, f) =>
      tail(
        k,
        f,
        [
          { y: -0.02, z: 0.02, w: 0.013, d: 0.013, far: true },
          { y: 0.01, z: -0.05, w: 0.018, d: 0.02 },
          { y: 0.07, z: -0.1, w: 0.022, d: 0.024, far: true },
          { y: 0.135, z: -0.1, w: 0.016, d: 0.017 },
          { y: 0.165, z: -0.07, w: 0.003, d: 0.003, far: true },
        ],
        (_p, _u, t) => (t > 0.6 ? cream : brown),
        [0, 0.35, -0.22],
        7
      ),
  }
}
function cat(): Beast {
  const grey = paint(0xb8763d),
    dark = paint(0x7a4624)
  const tabby: Tone = (p, up) =>
    up < -0.5 || (p[2] > 0.15 && p[1] < 0.15)
      ? cream
      : blend(grey, dark, smooth(clamp((Math.sin(p[2] * 105 + p[0] * 20 + grain(p, 12, 3) * 6) - 0.1) * 1.6)) * 0.75)
  const legs: Beast['legs'] = [
    [0.024, 0.11, 0.07],
    [0.027, 0.115, -0.09],
  ]
  const neck: Vec = [0, 0.17, 0.085]
  return {
    neck: [neck[1], neck[2]],
    rump: [0.17, -0.12],
    graze: 0.8,
    legs,
    body: (k, fine) =>
      hide(
        k,
        [
          { z: -0.14, y: 0.16, w: 0.02, h: 0.024 },
          { z: -0.11, y: 0.155, w: 0.043, h: 0.042, lo: 0.048 },
          { z: -0.02, y: 0.152, w: 0.046, h: 0.042, lo: 0.05 },
          { z: 0.065, y: 0.155, w: 0.042, h: 0.045, lo: 0.052 },
          { z: 0.105, y: 0.165, w: 0.024, h: 0.03 },
        ],
        fine,
        tabby,
        10,
        hair
      ),
    head(k, fine) {
      hide(
        k,
        [
          { z: -0.02, y: 0, w: 0.024, h: 0.028 },
          { z: 0.012, y: 0.03, w: 0.026, h: 0.026 },
          { z: 0.04, y: 0.042, w: 0.036, h: 0.032, top: 1.1 },
          { z: 0.07, y: 0.036, w: 0.024, h: 0.021 },
          { z: 0.082, y: 0.032, w: 0.011, h: 0.01 },
        ],
        fine,
        (p, up, t) => (p[2] > 0.15 ? cream : tabby(p, up, t)),
        10,
        hair,
        0,
        neck
      )
      for (const s of [-1, 1])
        k.tri([s * 0.012, 0.068, 0.04], [s * 0.037, 0.055, 0.035], [s * 0.031, 0.098, 0.036], 0xa8662f, Skin.Plaster)
      if (fine) gaze(k, 0.019, 0.047, 0.066, 0.0052, grey, paint(0xb7b14a))
    },
    fore: (k, f) => pawed(k, f, forepaw(0.11, 0.0105, 1.2), 0.11, 0.0105, tabby, legs[0], claw),
    hind: (k, f) => pawed(k, f, hindpaw(0.115, 0.0105, 1.35), 0.115, 0.0105, tabby, legs[1], claw),
    tail: (k, f) =>
      tail(
        k,
        f,
        [
          { y: -0.005, z: 0.01, w: 0.009, d: 0.009, far: true },
          { y: 0.015, z: -0.04, w: 0.0095, d: 0.0095 },
          { y: 0.075, z: -0.065, w: 0.009, d: 0.009, far: true },
          { y: 0.135, z: -0.05, w: 0.0085, d: 0.0085 },
          { y: 0.16, z: -0.065, w: 0.004, d: 0.004, far: true },
        ],
        (_p, _u, t) => (Math.sin(t * 22) > 0.2 ? dark : grey),
        [0, 0.17, -0.12],
        6
      ),
  }
}

function hare(): Beast {
  const coat = paint(0x8f7457),
    dark = paint(0x4f3f30),
    belly = paint(0xe6dccb)
  const neck: Vec = [0, 0.13, 0.1]
  const tone: Tone = (p, up) => {
    // Agouti: every hair banded, so the coat flecks black and buff.
    const fleck = grain(p, 40, 9)
    let c = blend(coat, dark, smooth(clamp((fleck - 0.5) * 6)) * 0.55 + clamp(up) * 0.15)
    c = blend(c, paint(0xb59a76), smooth(clamp((p[1] - 0.12) * 20)) * clamp(-up + 0.3) * 0.4)
    return blend(c, belly, smooth(clamp(-up * 1.6 - 0.5)))
  }
  const legs: Beast['legs'] = [
    [0.026, 0.085, 0.085],
    [0.036, 0.1, -0.085],
  ]
  return {
    neck: [neck[1], neck[2]],
    rump: [0.12, -0.17],
    graze: 0.55,
    gait: 'hop',
    legs,
    body(k, fine) {
      // The scut never wags; it rides on the body and saves a draw.
      orb(k, [0, 0.12, -0.185], [0.016, 0.018, 0.016], paint(0xf2ece0), fine ? 1 : 0, hair)
      if (fine) orb(k, [0, 0.13, -0.189], [0.012, 0.012, 0.012], scaled(dark, 0.7), 0, hair)
      hide(
        k,
        [
          { z: -0.19, y: 0.115, w: 0.03, h: 0.035, lo: 0.035 },
          { z: -0.16, y: 0.12, w: 0.058, h: 0.055, lo: 0.06 },
          { z: -0.09, y: 0.125, w: 0.065, h: 0.06, lo: 0.065 },
          { z: 0.0, y: 0.12, w: 0.055, h: 0.052, lo: 0.055 },
          { z: 0.08, y: 0.12, w: 0.046, h: 0.048, lo: 0.055 },
          { z: 0.12, y: 0.125, w: 0.03, h: 0.035, lo: 0.04 },
        ],
        fine,
        tone,
        [12, 5],
        hair,
        fine ? 0.1 : 0
      )
    },
    head(k, fine) {
      const poll: [number, number] = [0.045, 0.03],
        tip: [number, number] = [0.01, 0.1]
      hide(
        k,
        skull(poll, tip, [
          [-0.6, 0.032, 0.03, 0.035],
          [-0.25, 0.03, 0.028, 0.03],
          [0, 0.03, 0.026, 0.03, 1.1],
          [0.35, 0.03, 0.024, 0.028],
          [0.7, 0.021, 0.019, 0.021],
          [0.95, 0.015, 0.014, 0.015],
          [1.04, 0.008, 0.008, 0.008],
        ]),
        fine,
        tone,
        [10, 5],
        hair,
        0,
        neck
      )
      for (const s of [-1, 1])
        lug(
          k,
          [s * 0.013, 0.065, 0.025],
          [s * 0.03, 0.15, -0.02],
          [s * 0.5, 0, 1],
          0.017,
          fine ? coat : dark,
          paint(0xc9ab90),
          0.5
        )
      if (!fine) return
      for (const s of [-1, 1]) tuft(k, [s * 0.029, 0.147, -0.017], [s * 0.031, 0.156, -0.022], 0.007, black)
      gaze(k, 0.026, 0.052, 0.05, 0.0085, coat, paint(0x8a5a22))
      nostrils(k, 0.006, 0.012, 0.104, 0.003)
      for (const s of [-1, 1])
        for (const a of [-0.25, 0, 0.25])
          tuft(k, [s * 0.012, 0.014, 0.096], [s * 0.05, 0.012 + a * 0.03, 0.1], 0.0012, cream, [0, 1, 0])
    },
    fore: (k, f) =>
      pawed(
        k,
        f,
        [
          { y: 0.04, z: 0, w: 0.016, d: 0.022, far: true },
          { y: -0.02, z: -0.005, w: 0.012, d: 0.016 },
          { y: -0.06, z: 0.0, w: 0.008, d: 0.009, far: true },
          { y: -0.078, z: 0.008, w: 0.008, d: 0.008 },
          { y: -0.083, z: 0.025, w: 0.008, d: 0.005, far: true },
        ],
        0.085,
        0.006,
        tone,
        legs[0],
        claw
      ),
    hind: (k, f) =>
      stalk(
        k,
        f,
        [
          // The long foot lies flat while the hare sits on its hocks.
          { y: 0.04, z: 0.01, w: 0.028, d: 0.05, far: true },
          { y: -0.015, z: 0.03, w: 0.032, d: 0.05 },
          { y: -0.05, z: -0.02, w: 0.02, d: 0.028 },
          { y: -0.085, z: -0.06, w: 0.012, d: 0.014, far: true },
          { y: -0.095, z: -0.035, w: 0.012, d: 0.01 },
          { y: -0.096, z: 0.03, w: 0.012, d: 0.009 },
          { y: -0.097, z: 0.05, w: 0.006, d: 0.005, far: true },
        ],
        tone,
        legs[1],
        9
      ),
  }
}
function fox(): Beast {
  const red = paint(0xb45a26),
    white = paint(0xefe6d6),
    sock = paint(0x2c221d)
  const neck: Vec = [0, 0.2, 0.13]
  const tone: Tone = (p, up) => {
    let c = blend(red, scaled(red, 0.8), clamp(up) * 0.3 + (grain(p, 10, 3) - 0.5) * 0.4)
    // White from the lip down the throat to the chest, black stockings.
    const throat = p[2] > 0.1 && up < 0.1 && p[1] > 0.12
    if (throat || (up < -0.6 && p[1] > 0.12)) c = blend(c, white, smooth(clamp(-up * 2 + 0.3)))
    if (p[2] > 0.27 && up < -0.1) c = white
    return blend(c, sock, smooth(clamp((0.075 - p[1]) * 30)))
  }
  const legs: Beast['legs'] = [
    [0.03, 0.13, 0.11],
    [0.032, 0.135, -0.1],
  ]
  return {
    neck: [neck[1], neck[2]],
    rump: [0.205, -0.16],
    graze: 0.95,
    gait: 'trot',
    legs,
    body: (k, fine) =>
      hide(
        k,
        [
          { z: -0.18, y: 0.205, w: 0.022, h: 0.025, lo: 0.03 },
          { z: -0.15, y: 0.2, w: 0.042, h: 0.04, lo: 0.045 },
          { z: -0.06, y: 0.196, w: 0.042, h: 0.04, lo: 0.04 },
          { z: 0.05, y: 0.2, w: 0.046, h: 0.044, lo: 0.055 },
          { z: 0.13, y: 0.205, w: 0.04, h: 0.042, lo: 0.055 },
          { z: 0.17, y: 0.21, w: 0.02, h: 0.024, lo: 0.03 },
        ],
        fine,
        tone,
        [12, 5],
        hair,
        fine ? 0.14 : 0
      ),
    head(k, fine) {
      const poll: [number, number] = [0.06, 0.05],
        tip: [number, number] = [0.03, 0.155]
      hide(
        k,
        [
          { z: -0.04, y: -0.03, w: 0.035, h: 0.036, lo: 0.045 },
          { z: 0.0, y: 0.015, w: 0.033, h: 0.032, lo: 0.04 },
          { z: 0.03, y: 0.045, w: 0.026, h: 0.026, lo: 0.028 },
        ],
        fine,
        tone,
        [10, 5],
        hair,
        fine ? 0.2 : 0,
        neck
      )
      hide(
        k,
        skull(poll, tip, [
          [-0.15, 0.024, 0.022, 0.025],
          [0, 0.032, 0.025, 0.03, 1.1],
          [0.2, 0.038, 0.024, 0.033],
          [0.42, 0.02, 0.018, 0.02],
          [0.72, 0.012, 0.012, 0.012],
          [0.96, 0.009, 0.009, 0.008],
          [1.04, 0.005, 0.005, 0.005],
        ]),
        fine,
        tone,
        [10, 5],
        hair,
        fine ? 0.1 : 0,
        neck
      )
      orb(k, [0, 0.03, 0.158], [0.006, 0.005, 0.005], [0.07, 0.06, 0.06], 0)
      for (const s of [-1, 1])
        lug(k, [s * 0.02, 0.078, 0.05], [s * 0.034, 0.128, 0.04], [s * 0.4, 0, 1], 0.017, sock, white, 0.4)
      if (!fine) return
      gaze(k, 0.022, 0.067, 0.088, 0.0052, scaled(red, 0.8), paint(0xb8862a))
    },
    fore: (k, f) => pawed(k, f, forepaw(0.13, 0.0085), 0.13, 0.0085, tone, legs[0], claw),
    hind: (k, f) => pawed(k, f, hindpaw(0.135, 0.0085, 1.1), 0.135, 0.0085, tone, legs[1], claw),
    tail(k, fine) {
      tail(
        k,
        fine,
        [
          { y: 0.0, z: 0.02, w: 0.016, d: 0.016, far: true },
          { y: -0.02, z: -0.03, w: 0.026, d: 0.028 },
          { y: -0.06, z: -0.1, w: 0.036, d: 0.036, far: true },
          { y: -0.1, z: -0.17, w: 0.034, d: 0.033 },
          { y: -0.12, z: -0.22, w: 0.022, d: 0.022 },
          { y: -0.125, z: -0.245, w: 0.004, d: 0.004, far: true },
        ],
        (_, up, t) => (t > 0.82 ? white : blend(red, sock, clamp(up) * 0.25 + (t > 0.6 ? 0.3 : 0))),
        [0, 0.205, -0.16],
        fine ? 10 : 4
      )
    },
  }
}
function boar(): Beast {
  const coat = paint(0x4b4038),
    tip = paint(0x8a7b6a),
    dark = paint(0x29221e)
  const neck: Vec = [0, 0.42, 0.3]
  const tone: Tone = (p, up) => {
    // Bristles with pale tips grizzle the dark coat, most on the cheeks.
    const fleck = grain(p, 30, 13)
    let c = blend(coat, tip, smooth(clamp((fleck - 0.55) * 5)) * 0.5)
    c = blend(c, dark, clamp(-up) * 0.3 + smooth(clamp((0.2 - p[1]) * 8)) * 0.6 + clamp(up - 0.6) * 0.5)
    if (p[2] > 0.48 && p[1] < 0.42 && p[1] > 0.2) c = blend(c, tip, 0.35 * clamp(-up + 0.5))
    return c
  }
  const legs: Beast['legs'] = [
    [0.07, 0.29, 0.22],
    [0.066, 0.28, -0.25],
  ]
  return {
    neck: [neck[1], neck[2]],
    rump: [0.46, -0.4],
    graze: 0.72,
    low: 0.3,
    gait: 'trot',
    legs,
    body(k, fine) {
      hide(
        k,
        [
          { z: -0.42, y: 0.44, w: 0.03, h: 0.035, lo: 0.04 },
          { z: -0.38, y: 0.43, w: 0.085, h: 0.065, lo: 0.1, sq: 2.3 },
          { z: -0.27, y: 0.415, w: 0.11, h: 0.08, lo: 0.13, sq: 2.4 },
          { z: -0.1, y: 0.425, w: 0.125, h: 0.095, lo: 0.15 },
          { z: 0.08, y: 0.45, w: 0.135, h: 0.115, lo: 0.165, top: 0.85 },
          { z: 0.22, y: 0.465, w: 0.125, h: 0.13, lo: 0.165, top: 0.6 },
          { z: 0.33, y: 0.45, w: 0.09, h: 0.11, lo: 0.135, top: 0.6 },
          { z: 0.39, y: 0.45, w: 0.04, h: 0.05, lo: 0.06 },
        ],
        fine,
        tone,
        [16, 6],
        hair,
        fine ? 0.12 : 0
      )
      if (!fine) return
      // The bristle mane stands along the spine from the nape to the loins.
      for (let i = 0; i < 30; i++) {
        const t = i / 29,
          z = mix(0.36, -0.18, t)
        const y = 0.45 + mix(0.115, 0.09, t) + 0.03 * Math.sin(t * 3) * (1 - t)
        const s = (i % 3) - 1
        tuft(
          k,
          [s * 0.012, y - 0.012, z],
          [s * 0.022, y + mix(0.04, 0.018, t), z - 0.04],
          0.016,
          scaled(dark, 0.85 + 0.15 * (i % 3)),
          [0, 0, 1]
        )
      }
    },
    head(k, fine) {
      const poll: [number, number] = [0.03, 0.1],
        snout: [number, number] = [-0.13, 0.38]
      hide(
        k,
        [
          { z: -0.1, y: 0.01, w: 0.11, h: 0.12, lo: 0.13 },
          { z: 0.02, y: 0.0, w: 0.105, h: 0.105, lo: 0.125 },
          { z: 0.1, y: -0.01, w: 0.085, h: 0.08, lo: 0.105 },
        ],
        fine,
        tone,
        [14, 5],
        hair,
        fine ? 0.16 : 0,
        neck
      )
      hide(
        k,
        skull(poll, snout, [
          [-0.1, 0.065, 0.055, 0.075],
          [0, 0.075, 0.06, 0.09, 0.8, 2.3],
          [0.2, 0.07, 0.05, 0.085],
          [0.48, 0.047, 0.04, 0.052],
          [0.78, 0.033, 0.03, 0.034],
          [0.95, 0.035, 0.033, 0.034],
          [1.0, 0.034, 0.033, 0.033, 1, 2.2],
          [1.01, 0.025, 0.024, 0.024],
        ]),
        fine,
        (p, up, t) => (p[2] > 0.676 ? paint(0x5a4a44) : tone(p, up, t)),
        [14, 6],
        hair,
        fine ? 0.08 : 0,
        neck
      )
      if (!fine) return
      const d = 0.04
      hide(
        k,
        skull(
          [poll[0] - 0.85 * d, poll[1] - 0.5 * d],
          [snout[0] - 0.85 * d, snout[1] - 0.5 * d],
          [
            [0.45, 0.05, 0.025, 0.03],
            [0.75, 0.035, 0.02, 0.02],
            [0.9, 0.025, 0.014, 0.014],
            [0.95, 0.012, 0.006, 0.006],
          ]
        ),
        fine,
        tone,
        10,
        hair,
        0,
        neck
      )
      gaze(k, 0.062, 0.035, 0.165, 0.0075, dark, paint(0x2d1a10))
      nostrils(k, 0.012, -0.128, 0.388, 0.007, [0.08, 0.05, 0.05])
      for (const s of [-1, 1]) {
        lug(
          k,
          [s * 0.045, 0.085, 0.12],
          [s * 0.085, 0.16, 0.085],
          [s * 0.6, 0.2, 1],
          0.03,
          dark,
          scaled(dark, 1.4),
          0.4
        )
        for (let i = 0; i < 3; i++)
          tuft(k, [s * 0.075, 0.13 + i * 0.01, 0.1], [s * 0.095, 0.17 + i * 0.008, 0.08], 0.006, dark)
        // The tusks curl up out of the lower jaw.
        limb(
          k,
          [
            { p: [s * 0.03, -0.12, 0.31], r: 0.007 },
            { p: [s * 0.045, -0.105, 0.325], r: 0.006 },
            { p: [s * 0.05, -0.08, 0.32], r: 0.004 },
            { p: [s * 0.046, -0.065, 0.305], r: 0.001 },
          ],
          5,
          [paint(0xb5a88c), paint(0xe8e0cc), paint(0xf0ead8), paint(0xf4efe0)]
        )
        // Tufts of the cheek beard.
        for (let i = 0; i < 4; i++)
          tuft(
            k,
            [s * 0.06, -0.02 - i * 0.015, 0.2 + i * 0.012],
            [s * 0.085, -0.06 - i * 0.012, 0.18 + i * 0.01],
            0.008,
            tip
          )
      }
    },
    fore: (k, f) => hoofed(k, f, fore(0.29, 0.02, 1.35), 0.29, 0.02, tone, legs[0], hoof),
    hind: (k, f) => hoofed(k, f, hind(0.28, 0.02, 1.2), 0.28, 0.02, tone, legs[1], hoof),
    tail(k, fine) {
      tail(
        k,
        fine,
        [
          { y: 0.0, z: 0.02, w: 0.012, d: 0.012, far: true },
          { y: -0.04, z: -0.03, w: 0.009, d: 0.009 },
          { y: -0.15, z: -0.045, w: 0.007, d: 0.007, far: true },
          { y: -0.2, z: -0.04, w: 0.012, d: 0.012 },
          { y: -0.24, z: -0.035, w: 0.003, d: 0.003, far: true },
        ],
        () => dark,
        [0, 0.46, -0.4],
        6
      )
    },
  }
}
function wolf(): Beast {
  const grey = paint(0x8e8576),
    saddle = paint(0x4c443b),
    pale = paint(0xe3d9c6),
    tawny = paint(0xa98a62)
  const neck: Vec = [0, 0.43, 0.25]
  const tone: Tone = (p, up) => {
    const fleck = grain(p, 18, 17)
    let c = blend(grey, tawny, smooth(clamp((0.38 - p[1]) * 6)) * 0.5)
    c = blend(
      c,
      saddle,
      smooth(clamp(up * 1.6 - 0.5)) * smooth(clamp((p[2] + 0.3) * 6)) * smooth(clamp((0.32 - p[2]) * 8)) * 0.85
    )
    c = blend(c, scaled(c, 0.7), smooth(clamp((fleck - 0.5) * 5)) * 0.4)
    c = blend(c, pale, smooth(clamp(-up * 1.5 - 0.4)) * smooth(clamp((p[1] - 0.15) * 8)))
    // A pale mask round the muzzle and the cheeks, darker on the bridge.
    if (p[2] > 0.42 && p[1] > 0.4) c = blend(c, up > 0.5 ? scaled(grey, 0.75) : pale, up > 0.5 ? 0.6 : 0.7)
    return c
  }
  const legs: Beast['legs'] = [
    [0.048, 0.3, 0.2],
    [0.05, 0.31, -0.22],
  ]
  return {
    neck: [neck[1], neck[2]],
    rump: [0.43, -0.3],
    graze: 0.95,
    low: 0.25,
    gait: 'lope',
    legs,
    body: (k, fine) =>
      hide(
        k,
        [
          { z: -0.33, y: 0.43, w: 0.03, h: 0.03, lo: 0.04 },
          { z: -0.29, y: 0.425, w: 0.062, h: 0.055, lo: 0.07 },
          { z: -0.17, y: 0.42, w: 0.07, h: 0.058, lo: 0.065 },
          { z: 0.0, y: 0.43, w: 0.08, h: 0.07, lo: 0.105 },
          { z: 0.14, y: 0.44, w: 0.086, h: 0.082, lo: 0.145, top: 0.9 },
          { z: 0.24, y: 0.45, w: 0.076, h: 0.085, lo: 0.14, top: 0.75 },
          { z: 0.31, y: 0.45, w: 0.05, h: 0.065, lo: 0.1 },
          { z: 0.345, y: 0.445, w: 0.024, h: 0.03, lo: 0.04 },
        ],
        fine,
        tone,
        [16, 6],
        hair,
        fine ? 0.16 : 0
      ),
    head(k, fine) {
      const poll: [number, number] = [0.1, 0.12],
        tip: [number, number] = [0.05, 0.29]
      hide(
        k,
        [
          { z: -0.08, y: -0.04, w: 0.07, h: 0.075, lo: 0.09 },
          { z: 0.02, y: 0.02, w: 0.07, h: 0.07, lo: 0.095 },
          { z: 0.08, y: 0.07, w: 0.058, h: 0.055, lo: 0.075 },
          { z: 0.12, y: 0.1, w: 0.042, h: 0.04, lo: 0.05 },
        ],
        fine,
        tone,
        [14, 5],
        hair,
        fine ? 0.28 : 0,
        neck
      )
      hide(
        k,
        skull(poll, tip, [
          [-0.12, 0.048, 0.04, 0.046],
          [0, 0.058, 0.044, 0.054, 1.1],
          [0.18, 0.066, 0.044, 0.062],
          [0.4, 0.036, 0.034, 0.038],
          [0.7, 0.025, 0.025, 0.027],
          [0.94, 0.021, 0.021, 0.02],
          [1.03, 0.012, 0.011, 0.011],
        ]),
        fine,
        tone,
        [12, 5],
        hair,
        fine ? 0.08 : 0,
        neck
      )
      orb(k, [0, 0.057, 0.294], [0.014, 0.011, 0.01], [0.07, 0.06, 0.06], fine ? 1 : 0)
      for (const s of [-1, 1])
        lug(k, [s * 0.034, 0.152, 0.115], [s * 0.058, 0.228, 0.1], [s * 0.35, 0, 1], 0.031, saddle, pale, 0.45)
      if (!fine) return
      const d = 0.024
      hide(
        k,
        skull(
          [poll[0] - d, poll[1] - 0.25 * d],
          [tip[0] - d, tip[1] - 0.25 * d],
          [
            [0.45, 0.026, 0.012, 0.015],
            [0.8, 0.02, 0.01, 0.012],
            [0.97, 0.012, 0.006, 0.006],
          ]
        ),
        fine,
        tone,
        8,
        hair,
        0,
        neck
      )
      gaze(k, 0.04, 0.115, 0.158, 0.0078, scaled(grey, 0.7), paint(0xc08a2e))
    },
    fore: (k, f) => pawed(k, f, forepaw(0.3, 0.02, 1.2), 0.3, 0.02, tone, legs[0], claw),
    hind: (k, f) => pawed(k, f, hindpaw(0.31, 0.02, 1.3), 0.31, 0.02, tone, legs[1], claw),
    tail(k, fine) {
      tail(
        k,
        fine,
        [
          { y: 0.0, z: 0.02, w: 0.02, d: 0.02, far: true },
          { y: -0.03, z: -0.03, w: 0.03, d: 0.032 },
          { y: -0.1, z: -0.07, w: 0.038, d: 0.04, far: true },
          { y: -0.2, z: -0.09, w: 0.034, d: 0.034 },
          { y: -0.26, z: -0.09, w: 0.02, d: 0.02 },
          { y: -0.285, z: -0.085, w: 0.004, d: 0.004, far: true },
        ],
        (_, up, t) => (t > 0.8 ? scaled(saddle, 0.6) : blend(grey, saddle, clamp(up) * 0.6)),
        [0, 0.43, -0.3],
        fine ? 10 : 4
      )
    },
  }
}
export const beasts = {
  cow: cow(0),
  heifer: cow(1),
  sheep: sheep(0),
  blackSheep: sheep(1),
  goat: goat(),
  pig: pig(),
  dog: dog(),
  cat: cat(),
  stag: deer(true),
  doe: deer(false),
  hare: hare(),
  fox: fox(),
  boar: boar(),
  wolf: wolf(),
}
// ------------------------------------------------------------------ birds

const comb = paint(0xc5281f),
  beak = paint(0xe0a440),
  shank = paint(0xd79a3c)
export interface Fowl {
  body: (k: Kit, fine: boolean) => void
  head: (k: Kit, fine: boolean) => void
  neck: [number, number]
  /** Hips: half width, height, distance. None while it swims. */
  leg?: [number, number, number]
  peck: number
}
function folded(
  k: Kit,
  s: number,
  y: number,
  z: number,
  l: number,
  w: number,
  out: number,
  tones: Vec[],
  fine: boolean
) {
  // Rows of feathers lie around the flank like shingles, coverts on top.
  const rows = fine ? 5 : 2
  for (let i = 0; i < rows; i++) {
    const t = i / (rows - 1),
      a = mix(1.02, -0.42, t)
    const c = tones[Math.min(tones.length - 1, Math.floor(t * tones.length))]
    const at = (reach: number, dz: number, lift = 0): Vec => [
      s * (out * Math.cos(a) * reach + 0.002 * (rows - i)),
      y + w * 0.72 * Math.sin(a) * reach + lift,
      z + dz * l,
    ]
    blade(
      k,
      [
        at(0.9, 0.5 - 0.1 * Math.abs(t - 0.4)),
        at(1.08, 0.24),
        at(1.05, -0.16, w * 0.04),
        at(0.62, -0.46 - 0.12 * (1 - Math.abs(t - 0.45) * 2), w * 0.26 * (1 - 0.3 * t)),
      ],
      [-Math.sin(a) * s, Math.cos(a), 0],
      [w * 0.14, w * 0.27, w * 0.25, w * 0.04],
      scaled(c, 1.06),
      scaled(c, 0.84),
      0
    )
  }
}
/** Contour feathers laid like shingles over a breast or a back: rows of
 * [place along the body -1 to 1, angle round it, 0 on top]. */
function plumage(k: Kit, at: Vec, size: Vec, rows: [number, number][], from: Vec, to: Vec, l: number, w: number) {
  for (const [t, a] of rows) {
    const f = Math.sqrt(Math.max(0.05, 1 - t * t))
    const p: Vec = [at[0] + Math.sin(a) * size[0] * f, at[1] + Math.cos(a) * size[1] * f, at[2] + t * size[2]]
    const n = unit([Math.sin(a) / size[0], Math.cos(a) / size[1], t / size[2]])
    const b: Vec = [0, -0.35, -1],
      d = unit(sub(b, scaled(n, dot(b, n)))),
      side = unit(cross(d, n))
    blade(
      k,
      [
        plus(p, scaled(n, 0.002)),
        plus(plus(p, scaled(d, l * 0.5)), scaled(n, 0.005)),
        plus(plus(p, scaled(d, l)), scaled(n, 0.002)),
      ],
      side,
      [w * 0.55, w, w * 0.15],
      blend(from, to, 0.5 + 0.5 * Math.sin(a * 3 + t * 7)),
      to,
      0
    )
  }
}
/** The long, narrow hackles that fall from the nape over the shoulders:
 * two staggered rows lying close, longest down the back, shorter towards
 * the breast, every feather its own length so no hem shows. */
function hackles(k: Kit, y: number, r: number, l: number, from: Vec, to: Vec) {
  for (let row = 0; row < 2; row++)
    for (let i = 0; i < 13; i++) {
      const a = Math.PI * (0.42 + ((i + row * 0.5) / 12.5) * 1.16)
      const back = 0.5 - 0.5 * Math.cos(a)
      const jag = 0.5 + 0.5 * Math.sin(i * 12.9898 + row * 78.233)
      const len = l * (0.45 + 0.45 * back + 0.18 * jag) * (row ? 0.78 : 1)
      // the roots tucked into the neck, which leans forward up to the head,
      // so no rim stands off behind it
      const ry = y + row * l * 0.12
      const root: Vec = [Math.sin(a) * r * 0.8, ry, Math.cos(a) * r * 0.8 + 0.018]
      const tip: Vec = [Math.sin(a) * r * 1.12, ry - len, Math.cos(a) * r * 1.08 - len * 0.32]
      const mid: Vec = [Math.sin(a) * r * 1.1, ry - len * 0.5, Math.cos(a) * r * 1.06 + 0.006 - len * 0.14]
      const d = unit(sub(tip, root))
      blade(k, [root, mid, tip], unit(cross(d, [Math.sin(a), 0, Math.cos(a)])), [0.0055, 0.006, 0], from, to, 0)
    }
}
function chicken(kind: number): Fowl {
  // 0 russet hen, 1 pale speckled hen, 2 rooster.
  const main = paint([0xa65c2c, 0xe6dccb, 0x8f3d1d][kind]),
    neck = paint([0xc98645, 0xf4eee0, 0xd98a34][kind]),
    tip = paint([0x5b2f1c, 0x5d564f, 0x1d3a35][kind])
  const up = kind === 2 ? 1.16 : 1
  return {
    neck: [0.185 * up, 0.088],
    leg: [0.034, 0.1 * up, 0.004],
    peck: 1.95,
    body(k, fine) {
      hide(
        k,
        [
          { z: -0.135, y: 0.222, w: 0.014, h: 0.02 },
          { z: -0.1, y: 0.2, w: 0.045, h: 0.047 },
          { z: -0.045, y: 0.165, w: 0.072, h: 0.068 },
          { z: 0.02, y: 0.148, w: 0.08, h: 0.075 },
          { z: 0.075, y: 0.156, w: 0.064, h: 0.07 },
          { z: 0.112, y: 0.178, w: 0.036, h: 0.046 },
        ].map(r => ({ ...r, y: r.y * up })),
        fine,
        p => {
          const flake = noise3([p[0] * 1.4, p[1] * 1.4, p[2] * 0.8], 58, kind)
          return blend(
            main,
            kind === 2 && p[2] > 0.02 ? tip : tip,
            clamp((flake - (kind === 1 ? 0.62 : 0.68)) * 3.4) * 0.72
          )
        },
        12
      )
      for (const s of [-1, 1])
        folded(k, s, 0.17 * up, -0.012, 0.15, 0.094, 0.079, [scaled(main, 1.08), main, blend(main, tip, 0.55)], fine)
      if (fine) {
        const breast: [number, number][] = []
        for (const t of [0.78, 0.58, 0.38])
          for (const a of [2.05, 2.45, 2.85, -2.85, -2.45, -2.05]) breast.push([t, a + t * 0.2])
        for (const t of [0.35, 0.05, -0.25]) for (const a of [-0.45, 0, 0.45]) breast.push([t, a])
        plumage(
          k,
          [0, 0.168 * up, -0.005],
          [0.074, 0.07, 0.12],
          breast,
          scaled(main, 1.1),
          blend(main, tip, 0.5),
          0.045,
          0.016
        )
      }
      const plumes = kind === 2 ? (fine ? 9 : 3) : fine ? 7 : 3
      for (let i = 0; i < plumes; i++) {
        const a = i - (plumes - 1) / 2,
          out = Math.abs(a) / plumes
        if (kind === 2) {
          // Long sickles rise and fall over in an arc.
          const l = 1.12 - out * 0.7
          blade(
            k,
            [
              [a * 0.004, 0.235, -0.115],
              [a * 0.007, 0.235 + 0.115 * l, -0.16],
              [a * 0.01, 0.235 + 0.15 * l, -0.225],
              [a * 0.013, 0.235 + 0.1 * l, -0.29],
              [a * 0.014, 0.235 + 0.005 * l, -0.31],
            ],
            unit([0.75, 0.2, 0.3 * Math.sign(a)]),
            [0.012, 0.018, 0.017, 0.012, 0.002],
            tip,
            i % 3 ? paint(0x2f6153) : paint(0x24304a)
          )
        } else
          blade(
            k,
            [
              [a * 0.005, 0.212, -0.105],
              [a * 0.011, 0.262 - out * 0.05, -0.155],
              [a * 0.016, 0.3 - out * 0.09, -0.188],
            ],
            unit([0.4, 0.55, 0.75 * Math.sign(a || 1)]),
            [0.014, 0.02, 0.012],
            blend(main, tip, 0.4),
            tip
          )
      }
    },
    head(k, fine) {
      hide(
        k,
        [
          { z: -0.03, y: -0.028, w: 0.054, h: 0.062 },
          { z: 0.0, y: 0.03, w: 0.042, h: 0.046 },
          { z: 0.022, y: 0.082, w: 0.027, h: 0.029 },
          { z: 0.035, y: 0.112, w: 0.026, h: 0.026 },
          { z: 0.06, y: 0.12, w: 0.021, h: 0.019 },
          { z: 0.07, y: 0.12, w: 0.012, h: 0.01 },
        ],
        fine,
        p =>
          p[2] > 0.045 && p[1] < 0.125
            ? comb
            : scaled(neck, p[1] > 0.085 ? 0.98 : 0.78 + 0.45 * noise3([p[0] * 3, p[1] * 0.5, p[2] * 3], 30, 2)),
        10
      )
      limb(
        k,
        [
          { p: [0, 0.119, 0.066], r: 0.01 },
          { p: [0, 0.117, 0.085], r: 0.006 },
          { p: [0, 0.111, 0.098], r: 0.001 },
        ],
        fine ? 6 : 3,
        [beak, beak, scaled(beak, 0.7)]
      )
      const h = kind === 2 ? 0.034 : 0.02
      const teeth = fine ? 5 : 1
      for (let i = 0; i < teeth; i++) {
        const z = fine ? 0.068 - i * 0.0135 : 0.045,
          t = 1 - Math.abs(i - 1.8) * 0.22
        orb(k, [0, 0.139 + h * 0.4 * t, z - i * 0.001], [0.0052, h * t, fine ? 0.0088 : 0.03], comb, 0)
      }
      if (!fine) return
      hackles(
        k,
        0.09,
        0.032,
        kind === 2 ? 0.09 : 0.065,
        scaled(neck, 1.05),
        kind === 2 ? scaled(main, 0.9) : blend(neck, tip, 0.35)
      )
      for (const s of [-1, 1]) orb(k, [s * 0.008, 0.094 - h * 0.35, 0.068], [0.006, 0.011 + h * 0.4, 0.008], comb, 0)
      eyes(k, 0.022, 0.123, 0.052, 0.0052, paint(0xe0912f))
    },
  }
}
function goose(): Fowl {
  const white = paint(0xfffaf0),
    grey = paint(0xcfc8bb)
  return {
    neck: [0.25, 0.115],
    leg: [0.045, 0.115, -0.01],
    peck: 1.75,
    body(k, fine) {
      hide(
        k,
        [
          { z: -0.23, y: 0.245, w: 0.012, h: 0.012 },
          { z: -0.17, y: 0.225, w: 0.055, h: 0.045 },
          { z: -0.07, y: 0.195, w: 0.096, h: 0.088 },
          { z: 0.04, y: 0.19, w: 0.1, h: 0.098 },
          { z: 0.12, y: 0.215, w: 0.072, h: 0.082 },
          { z: 0.165, y: 0.24, w: 0.038, h: 0.05 },
        ],
        fine,
        (p, up) => blend(white, grey, clamp((noise3(p, 24, 3) - 0.6) * 1.5) + (up < -0.6 ? 0.2 : 0)),
        12
      )
      for (const s of [-1, 1]) folded(k, s, 0.215, -0.035, 0.27, 0.115, 0.1, [white, white, grey], fine)
      if (fine) {
        const rows: [number, number][] = []
        for (const t of [0.45, 0.2, -0.05, -0.3]) for (const a of [-0.55, -0.18, 0.18, 0.55]) rows.push([t, a])
        for (const t of [0.72, 0.52]) for (const a of [2.3, 2.75, Math.PI, -2.75, -2.3]) rows.push([t, a])
        plumage(k, [0, 0.2, -0.02], [0.092, 0.09, 0.19], rows, white, grey, 0.06, 0.022)
      }
    },
    head(k, fine) {
      hide(
        k,
        [
          { z: -0.04, y: -0.045, w: 0.058, h: 0.075 },
          { z: 0.012, y: 0.02, w: 0.036, h: 0.043 },
          { z: 0.02, y: 0.1, w: 0.024, h: 0.026 },
          { z: 0.022, y: 0.18, w: 0.022, h: 0.024 },
          { z: 0.04, y: 0.222, w: 0.028, h: 0.03 },
          { z: 0.078, y: 0.225, w: 0.022, h: 0.022 },
          { z: 0.092, y: 0.222, w: 0.014, h: 0.014 },
        ],
        fine,
        () => white,
        10
      )
      limb(
        k,
        [
          { p: [0, 0.222, 0.082], r: 0.017, s: 0.016 },
          { p: [0, 0.212, 0.115], r: 0.013, s: 0.009 },
          { p: [0, 0.206, 0.135], r: 0.006, s: 0.004 },
        ],
        fine ? 7 : 3,
        0xe18a33
      )
      if (fine) eyes(k, 0.023, 0.234, 0.06, 0.0052, paint(0xd98b3a))
    },
  }
}
function duck(drake: boolean): Fowl {
  const flank = paint(drake ? 0xc9c4b8 : 0xa07a50),
    back = paint(drake ? 0x7c7267 : 0x7a5838),
    head = paint(drake ? 0x1f5a43 : 0x8c6a47),
    breast = paint(drake ? 0x6d3a26 : 0x9a7048)
  return {
    neck: [0.075, 0.082],
    peck: 1.2,
    body(k, fine) {
      hide(
        k,
        [
          { z: -0.165, y: 0.075, w: 0.012, h: 0.01 },
          { z: -0.12, y: 0.052, w: 0.045, h: 0.032 },
          { z: -0.045, y: 0.032, w: 0.074, h: 0.06 },
          { z: 0.04, y: 0.03, w: 0.074, h: 0.064 },
          { z: 0.1, y: 0.045, w: 0.05, h: 0.052 },
          { z: 0.125, y: 0.055, w: 0.024, h: 0.03 },
        ],
        fine,
        (p, up) => {
          if (p[2] < -0.12) return drake ? black : back
          const c = p[2] > 0.055 ? breast : up > 0.55 ? back : flank
          return drake ? c : blend(c, paint(0x4b3524), clamp((noise3(p, 50, 2) - 0.55) * 3))
        },
        12
      )
      for (const s of [-1, 1])
        folded(k, s, 0.055, -0.03, 0.18, 0.07, 0.073, [back, paint(drake ? 0x3f62a3 : 0x5d6f9d), flank], fine)
      if (drake)
        blade(
          k,
          [
            [0, 0.085, -0.145],
            [0, 0.115, -0.165],
            [0, 0.12, -0.14],
          ],
          [1, 0, 0],
          [0.012, 0.01, 0.002],
          black
        )
    },
    head(k, fine) {
      hide(
        k,
        [
          { z: -0.02, y: -0.03, w: 0.036, h: 0.04 },
          { z: 0.0, y: 0.02, w: 0.024, h: 0.026 },
          { z: 0.012, y: 0.05, w: 0.025, h: 0.026 },
          { z: 0.035, y: 0.075, w: 0.029, h: 0.029 },
          { z: 0.06, y: 0.072, w: 0.02, h: 0.02 },
          { z: 0.068, y: 0.068, w: 0.012, h: 0.012 },
        ],
        fine,
        p => (drake && p[1] > 0.012 && p[1] < 0.026 ? cream : p[1] < 0.014 ? breast : head),
        10
      )
      limb(
        k,
        [
          { p: [0, 0.068, 0.058], r: 0.014, s: 0.011 },
          { p: [0, 0.06, 0.09], r: 0.012, s: 0.005 },
          { p: [0, 0.058, 0.108], r: 0.009, s: 0.003 },
        ],
        fine ? 6 : 3,
        drake ? 0xd8b23e : 0xb8773a
      )
      if (fine) eyes(k, 0.026, 0.084, 0.048, 0.0045)
    },
  }
}
export const fowls = {
  hen: chicken(0),
  speckled: chicken(1),
  rooster: chicken(2),
  goose: goose(),
  drake: duck(true),
  duck: duck(false),
}

/** Bare shank with three spread toes and a spur behind. */
export function shankFoot(k: Kit, l: number, web = false) {
  const c = web ? paint(0xe08b35) : shank
  limb(
    k,
    [
      { p: [0, l * 0.14, -0.004], r: l * 0.2 },
      { p: [0, -l * 0.28, 0.006], r: l * 0.085 },
      { p: [0, -l * 0.95, -0.004], r: l * 0.06 },
    ],
    5,
    [scaled(c, 0.72), c, c]
  )
  const reach = l * 0.52
  for (const a of [-0.55, 0, 0.55, Math.PI])
    k.beam(
      [0, -l * 0.94, -0.004],
      [Math.sin(a) * reach * (a > 3 ? 0.6 : 1), -l * 0.97, Math.cos(a) * reach * (a > 3 ? 0.55 : 1)],
      l * 0.07,
      0xcd9038
    )
  if (web)
    for (const s of [-1, 1])
      k.tri(
        [0, -l * 0.95, 0],
        [s * Math.sin(0.55) * reach, -l * 0.97, Math.cos(0.55) * reach],
        [0, -l * 0.97, reach],
        0xd9822f
      )
}
/** An open wing with fingered primaries. The pivot is the shoulder. */
export function wing(k: Kit, s: number, l: number, w: number, tone: number, tip: number, fingers = 6) {
  const a = paint(tone),
    b = paint(tip)
  blade(
    k,
    [
      [0, 0, 0],
      [s * l * 0.24, 0.012, w * 0.13],
      [s * l * 0.52, 0.01, w * 0.16],
    ],
    [0, 0, 1],
    [w * 0.52, w * 0.5, w * 0.36],
    a,
    b,
    0.05
  )
  for (let i = 0; i < fingers; i++) {
    const t = i / (fingers - 1),
      r = mix(1.5, 0.08, t)
    const x = s * l * mix(0.24, 0.5, t),
      z = w * mix(-0.12, 0.2, t)
    const reach = l * mix(0.24, 0.52, t)
    blade(
      k,
      [
        [x, 0.004 + t * 0.004, z],
        [x + s * Math.cos(r) * reach * 0.6, 0.006, z - Math.sin(r) * reach * 0.6],
        [x + s * Math.cos(r + 0.1) * reach, 0.002, z - Math.sin(r + 0.1) * reach],
      ],
      [Math.sin(r) * s, 0, Math.cos(r)],
      [w * 0.13, w * 0.13, w * 0.03],
      b,
      scaled(b, 0.8),
      0.05
    )
  }
}
export function crow(k: Kit, perched: boolean) {
  const ink = paint(0x2b2d36)
  hide(
    k,
    [
      { z: -0.1, y: 0.062, w: 0.012, h: 0.01 },
      { z: -0.05, y: 0.07, w: 0.033, h: 0.032 },
      { z: 0.02, y: 0.078, w: 0.04, h: 0.041 },
      { z: 0.07, y: 0.1, w: 0.028, h: 0.031 },
      { z: 0.1, y: 0.12, w: 0.026, h: 0.026 },
      { z: 0.125, y: 0.12, w: 0.014, h: 0.013 },
    ],
    true,
    (_, up) => blend(ink, paint(0x4a5672), clamp(up) * 0.5),
    9
  )
  limb(
    k,
    [
      { p: [0, 0.12, 0.12], r: 0.011 },
      { p: [0, 0.114, 0.155], r: 0.007 },
      { p: [0, 0.105, 0.172], r: 0.001 },
    ],
    5,
    0x3a3a3e
  )
  eyes(k, 0.023, 0.128, 0.108, 0.0045)
  for (let i = -2; i <= 2; i++)
    blade(
      k,
      [
        [i * 0.005, 0.066, -0.08],
        [i * 0.011, 0.057, -0.13],
        [i * 0.017, 0.049, -0.175 + Math.abs(i) * 0.008],
      ],
      [1, 0, 0],
      [0.009, 0.012, 0.007],
      ink
    )
  if (!perched) return
  for (const s of [-1, 1]) {
    folded(k, s, 0.087, -0.03, 0.17, 0.056, 0.041, [paint(0x3b4152), ink], true)
    k.tube([s * 0.017, 0.045, 0.01], [s * 0.019, 0.004, 0.018], 0.005, 0.004, 0x3a3a3e, Skin.Plain, 4)
    for (const a of [-0.5, 0, 0.5])
      k.beam(
        [s * 0.019, 0.005, 0.016],
        [s * 0.019 + Math.sin(a) * 0.024, 0.004, 0.016 + Math.cos(a) * 0.024],
        0.004,
        0x3a3a3e
      )
  }
}
export function swallow(k: Kit) {
  const blue = paint(0x27375a)
  hide(
    k,
    [
      { z: -0.05, y: 0, w: 0.006, h: 0.005 },
      { z: -0.01, y: 0, w: 0.016, h: 0.014 },
      { z: 0.03, y: 0.001, w: 0.017, h: 0.016 },
      { z: 0.055, y: 0.004, w: 0.012, h: 0.012 },
      { z: 0.068, y: 0.003, w: 0.004, h: 0.003 },
    ],
    true,
    (p, up) => (up > -0.2 ? blue : p[2] > 0.04 ? paint(0x9c4a2c) : cream),
    7
  )
  for (const s of [-1, 1])
    blade(
      k,
      [
        [s * 0.003, 0, -0.04],
        [s * 0.013, 0, -0.08],
        [s * 0.026, 0, -0.13],
      ],
      [1, 0, 0],
      [0.006, 0.005, 0.001],
      blue
    )
}
export function fish(k: Kit) {
  hide(
    k,
    [
      { z: -0.1, y: 0, w: 0.006, h: 0.012 },
      { z: -0.05, y: 0, w: 0.014, h: 0.022 },
      { z: 0.02, y: 0, w: 0.021, h: 0.034 },
      { z: 0.07, y: 0, w: 0.016, h: 0.025 },
      { z: 0.1, y: -0.002, w: 0.006, h: 0.008 },
    ],
    true,
    (_, up) => blend(paint(0xdfe3dc), paint(0x5f7468), smooth(clamp(up * 1.6 + 0.4))),
    8,
    Skin.Plain
  )
  const fin = paint(0xb06a45)
  for (const s of [-1, 1])
    blade(
      k,
      [
        [0, 0, -0.095],
        [0, s * 0.022, -0.125],
        [0, s * 0.036, -0.155],
      ],
      [0, 0.3, 1],
      [0.008, 0.012, 0.003],
      fin
    )
  blade(
    k,
    [
      [0, 0.03, 0.03],
      [0, 0.05, 0.0],
      [0, 0.045, -0.03],
    ],
    [0, 0.3, 1],
    [0.008, 0.012, 0.003],
    fin
  )
}
export function duckling(k: Kit) {
  const down = paint(0xe2bd55)
  orb(k, [0, 0.022, -0.008], [0.026, 0.024, 0.036], down, 2, Skin.Plaster)
  orb(k, [0, 0.056, 0.022], [0.018, 0.017, 0.019], scaled(down, 1.05), 1, Skin.Plaster)
  k.beam([0, 0.053, 0.036], [0, 0.05, 0.05], 0.007, 0x8a5b2e)
  eyes(k, 0.016, 0.06, 0.03, 0.003)
}
/** The whole animal in one piece, for everything further away. */
export function statue(k: Kit, a: Beast | Fowl, fine = false) {
  a.body(k, fine)
  const [y, z] = a.neck
  k.at(0, y, z, 0, () => a.head(k, fine))
  if ('legs' in a) {
    a.legs.forEach(([x, hy, hz], i) => {
      for (const s of [-1, 1]) k.at(s * x, hy, hz, 0, () => (i ? a.hind : a.fore)(k, fine))
    })
    if (a.tail) k.at(0, a.rump[0], a.rump[1], 0, () => a.tail!(k, fine))
  } else if (a.leg) {
    const [x, hy, hz] = a.leg
    for (const s of [-1, 1])
      if (fine) k.at(s * x, hy, hz, 0, () => shankFoot(k, hy, a === fowls.goose))
      else k.beam([s * x, hy, hz], [s * x, 0, hz], hy * 0.12, 0xcd9038)
  }
}
