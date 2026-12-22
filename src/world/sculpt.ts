import * as T from 'three'
import { Kit, plus, type Vec } from './kit'
import { Skin } from './materials'
import { Random, smooth, tau } from './random'
import { clamp, mix } from '../state'

// Forms that are modelled rather than joined: rock, sackcloth, fleece.
// The pigment follows the relief like a brush on a plaster cast. It stays
// dark in the hollows, rubs off on the ridges and lets moss settle on top.
const sub = (a: Vec, b: Vec): Vec => [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
export const scaled = (a: Vec, k: number): Vec => [a[0] * k, a[1] * k, a[2] * k]
const dot = (a: Vec, b: Vec) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
const cross = (a: Vec, b: Vec): Vec => [
  a[1] * b[2] - a[2] * b[1],
  a[2] * b[0] - a[0] * b[2],
  a[0] * b[1] - a[1] * b[0],
]
export const unit = (a: Vec) => scaled(a, 1 / (Math.hypot(...a) || 1))
export const blend = (a: Vec, b: Vec, t: number): Vec => [mix(a[0], b[0], t), mix(a[1], b[1], t), mix(a[2], b[2], t)]
export const paint = (c: number): Vec => [((c >> 16) & 255) / 255, ((c >> 8) & 255) / 255, (c & 255) / 255]

const cell = (x: number, y: number, z: number) => {
  let s = Math.imul(x, 0x1f1f1f1f) ^ Math.imul(y, 0x2c1b3c6d) ^ Math.imul(z, 0x5f356495)
  s = Math.imul(s ^ (s >>> 15), 0x2c1b3c6d)
  s = Math.imul(s ^ (s >>> 12), 0x297a2d39)
  return ((s ^ (s >>> 15)) >>> 0) / 4294967295
}
/** Value noise in space, 0 to 1. */
export function noise3([x, y, z]: Vec, f = 1, seed = 0) {
  x = x * f + seed * 7.31
  y = y * f - seed * 3.17
  z = z * f + seed * 1.93
  const i = Math.floor(x),
    j = Math.floor(y),
    k = Math.floor(z)
  const a = smooth(x - i),
    b = smooth(y - j),
    c = smooth(z - k)
  const row = (q: number, r: number) => mix(cell(i, j + q, k + r), cell(i + 1, j + q, k + r), a)
  return mix(mix(row(0, 0), row(1, 0), b), mix(row(0, 1), row(1, 1), b), c)
}

const balls = new Map<number, { points: Vec[]; index: number[] }>()
/** Welded sphere with 80, 180, 320, 500, 720 … triangles. */
export function ball(detail: number) {
  let known = balls.get(detail)
  if (known) return known
  const src = new T.IcosahedronGeometry(1, detail).getAttribute('position')
  const seen = new Map<string, number>()
  const points: Vec[] = [],
    index: number[] = []
  for (let i = 0; i < src.count; i++) {
    const p: Vec = [src.getX(i), src.getY(i), src.getZ(i)]
    const key = p.map(n => Math.round(n * 1e4)).join()
    let id = seen.get(key)
    if (id === undefined) {
      seen.set(key, (id = points.length))
      points.push(p)
    }
    index.push(id)
  }
  balls.set(detail, (known = { points, index }))
  return known
}

export interface Relief {
  normals: Vec[]
  /** Positive on ridges, negative in cracks. Independent of the scale. */
  curve: number[]
}
export function relief(points: Vec[], index: number[]): Relief {
  const normals = points.map((): Vec => [0, 0, 0])
  const around = points.map((): Vec => [0, 0, 0]),
    n = new Array(points.length).fill(0),
    l = new Array(points.length).fill(0)
  for (let i = 0; i < index.length; i += 3) {
    const t = [index[i], index[i + 1], index[i + 2]]
    const f = cross(sub(points[t[1]], points[t[0]]), sub(points[t[2]], points[t[0]]))
    for (let j = 0; j < 3; j++) {
      const a = t[j]
      normals[a] = plus(normals[a], f)
      for (const b of [t[(j + 1) % 3], t[(j + 2) % 3]]) {
        const d = sub(points[b], points[a])
        around[a] = plus(around[a], d)
        l[a] += Math.hypot(...d)
        n[a]++
      }
    }
  }
  const unitNormals = normals.map(unit)
  return { normals: unitNormals, curve: unitNormals.map((v, i) => (-dot(v, around[i]) / (l[i] || 1)) * 2) }
}

export interface Stone {
  seed?: number
  /** 1 gives 80 faces, 3 gives 320, 5 gives 720. */
  detail?: number
  /** Number of planes that split the block along its joints. */
  facets?: number
  moss?: number
  /** How strongly the beds of the rock show as ledges. */
  beds?: number
  /** Height above which nothing is darkened by the ground. */
  base?: number
  skin?: Skin
  turn?: number
}
const mossy = paint(0x71803a),
  lichen = paint(0xb7b18d),
  cool = paint(0x8a94a0),
  warm = paint(0xb99d78)

/** The painter's hand on any rock. `r` comes from the finished surface. */
export function weather(
  points: Vec[],
  r: Relief,
  col: Vec,
  seed: number,
  moss: number,
  ground: number,
  reach: number
) {
  return points.map((p, i): Vec => {
    const n = r.normals[i],
      c = r.curve[i]
    const patch = noise3(p, 1.9, seed),
      spot = noise3(p, 7.3, seed + 4)
    let pigment = blend(col, patch > 0.5 ? cool : warm, Math.abs(patch - 0.5) * 0.62)
    const light = 0.84 + 0.2 * spot + clamp(c * 1.5, -0.5, 0.34) + 0.06 * n[1]
    pigment = scaled(pigment, light * (0.5 + 0.5 * smooth(clamp((p[1] - ground) / reach))))
    if (spot > 0.72) pigment = blend(pigment, lichen, (spot - 0.72) * 1.5)
    const green =
      clamp((n[1] - 0.55) * 3.2) * clamp((noise3(p, 2.7, seed + 9) - 0.62 + moss * 0.5) * 5) * clamp(moss * 2)
    return blend(pigment, scaled(mossy, 0.72 + 0.5 * spot), green * 0.85)
  })
}

/** A boulder is the soft intersection of a handful of cleavage planes.
 * Its arrises are worn, its faces swell a little and are never coplanar. */
export function stone(k: Kit, at: Vec, size: Vec, colour: number, o: Stone = {}) {
  const { seed = 1, detail = 3, facets = 9, moss = 0.3, beds = 0, skin = Skin.Rock, turn = 0 } = o
  const { points, index } = ball(Kit.soft ? detail : Math.max(1, detail - 1))
  const r = new Random(Math.round(seed * 7919 + at[0] * 977 + at[2] * 541))
  const planes: { n: Vec; d: number }[] = []
  for (let i = 0; i < facets; i++) {
    // Spread the planes around the block so no side stays a sphere.
    const y = 1 - (2 * (i + 0.5)) / facets + r.n(-0.16, 0.16),
      a = i * 2.39996 + r.n(-0.42, 0.42),
      w = Math.sqrt(Math.max(0, 1 - y * y))
    planes.push({ n: unit([Math.sin(a) * w, y, Math.cos(a) * w]), d: r.n(0.56, 0.84) })
  }
  const phase = r.n(0, 40),
    ct = Math.cos(turn),
    st = Math.sin(turn)
  const surface = points.map((v): Vec => {
    let sum = Math.exp(-24)
    for (const { n, d } of planes) {
      const c = dot(v, n)
      if (c > 0.08) sum += Math.exp((-24 * d) / c)
    }
    let w = -Math.log(sum) / 24
    w *= 0.93 + 0.17 * noise3(v, 1.7, phase) + 0.05 * noise3(v, 5.1, phase)
    const crack = Math.abs(noise3(v, 1.35, phase + 3) - 0.5)
    w -= 0.075 * clamp(1 - crack * 15)
    if (beds) {
      const level = v[1] * w * beds + phase
      w *= 1 + 0.09 * (cell(Math.floor(level), 3, 1) - 0.5) - 0.05 * clamp(1 - Math.abs((level % 1) - 0.5) * 2 - 0.72)
    }
    const x = v[0] * w * size[0] * 1.24,
      z = v[2] * w * size[2] * 1.24
    return [at[0] + x * ct + z * st, at[1] + v[1] * w * size[1] * 1.24, at[2] + z * ct - x * st]
  })
  const form = relief(surface, index)
  const ground = o.base ?? at[1] - size[1] * 0.35
  const pigment = weather(surface, form, paint(colour), seed + phase, moss, ground, size[1] * 0.75)
  k.patch(surface, index, pigment, skin, 0.8)
}

/** Connect rings of equal length, from the bottom upwards. */
export function weave(rings: Vec[][], closed = true) {
  const n = rings[0].length,
    index: number[] = []
  for (let i = 1; i < rings.length; i++)
    for (let j = 0; j < (closed ? n : n - 1); j++) {
      const a = (i - 1) * n + j,
        b = (i - 1) * n + ((j + 1) % n)
      index.push(a, b, b + n, a, b + n, a + n)
    }
  return { points: rings.flat(), index }
}

export interface Strata {
  seed: number
  at: Vec
  /** Distance of the wall from the middle for an angle and a height 0 to 1. */
  reach: (a: number, t: number) => number
  height: number
  beds: number
  columns: number
  colour: number
  /** Protrusion of single blocks, in metres. */
  jut?: number
  dip?: [number, number]
  moss?: number
  /** Turf on the crown of the outcrop. */
  turf?: boolean
  /** Seams of ore, 0 to 1. */
  vein?: number
  /** How deep the bedding planes are weathered out, 0 to 1. */
  groove?: number
  /** Blocks per bed. */
  joints?: number
  /** Do not carry the rock deeper than this. */
  foot?: number
}
/** Layered rock. Each bed has its own depth and is split into blocks by
 * upright joints, so a wall gets ledges, fissures and overhangs. */
export function strata(k: Kit, s: Strata) {
  const { seed, at, reach, height, beds, jut = 0.11, dip = [0, 0], moss = 0.5, vein = 0, joints = 9, groove = 1 } = s
  const cols = Kit.soft ? s.columns : Math.round(s.columns * 0.6)
  const r = new Random(seed * 6151)
  const rings: Vec[][] = [],
    shade: number[] = [],
    ore: number[] = []
  const thick = Array.from({ length: beds }, () => r.n(0.42, 1.9))
  const total = thick.reduce((a, b) => a + b, 0)
  const row = (y: number, t: number, bed: number, joint: number[], lift: number[], inset: number, dark: number) => {
    const ring: Vec[] = []
    for (let i = 0; i < cols; i++) {
      const a = (i * tau) / cols
      let near = 9,
        block = 0
      for (let j = 0; j < joint.length; j++) {
        const d = Math.abs(Math.atan2(Math.sin(a - joint[j]), Math.cos(a - joint[j])))
        if (d < near) near = d
        if (a >= joint[j]) block = j + 1
      }
      block %= joint.length
      const crack = clamp(1 - (near * cols) / (tau * 0.62))
      const base = reach(a, t)
      const wave = noise3([Math.sin(a) * base, y, Math.cos(a) * base], 1.6, seed)
      const rough = noise3([Math.sin(a) * base, y * 1.7, Math.cos(a) * base], 4.7, seed + 2)
      const l = Math.max(
        0.02,
        base + (lift[block] - 0.5) * 2 * jut + (wave - 0.5) * 0.24 + (rough - 0.5) * 0.09 - inset - crack * 0.115
      )
      const x = Math.sin(a) * l,
        z = Math.cos(a) * l
      ring.push([
        at[0] + x,
        at[1] + y + (x * dip[0] + z * dip[1]) * Math.min(1, t * 1.7) + (wave - 0.5) * 0.09,
        at[2] + z,
      ])
      shade.push((0.88 + 0.2 * cell(bed, block, seed)) * (1 - 0.42 * crack) * dark)
      ore.push(vein && bed % 3 === 1 ? clamp((noise3([x, y * 2, z], 2.1, seed + 5) - 0.42) * 5) * vein : 0)
    }
    rings.push(ring)
  }
  // Master joints run through the whole face, the rest stay in one bed.
  const master = Array.from({ length: joints }, (_, j) => ((j + r.n(0.12, 0.88)) * tau) / joints)
  const column = master.map(() => r.next())
  const joint = () =>
    master.map((a, j) => (cell(j, 5, seed) > 0.45 ? a + r.n(-0.02, 0.02) : ((j + r.n(0.12, 0.88)) * tau) / joints))
  let y = 0
  row(s.foot ?? -0.34, 0, 0, joint(), Array(joints).fill(0.8), -0.1, 0.55)
  for (let b = 0; b < beds; b++) {
    const h = (thick[b] / total) * height,
      t = (b + 0.5) / beds
    const j = joint(),
      lift = j.map((_, i) => 0.55 * r.next() + 0.45 * column[i])
    row(y + h * 0.05, t, b, j, lift, 0.05 * groove, 1 - 0.38 * groove)
    row(y + h * 0.24, t, b, j, lift, 0, 0.96)
    if (h > 0.2) row(y + h * 0.6, t, b, j, lift, -0.014, 1)
    row(y + h * 0.9, t, b, j, lift, 0.006, 1.07)
    row(y + h * 0.99, t, b, j, lift, 0.05 * groove, 0.96)
    y += h
  }
  // The crown closes a hand below the arris. Soil and turf lie on it.
  const last = rings.at(-1)!
  const middle = last.reduce((a, p) => plus(a, scaled(p, 1 / cols)), [0, 0, 0] as Vec)
  const { points, index } = weave(rings)
  const top = points.length,
    crown = top - cols
  points.push(middle)
  shade.push(0.9)
  ore.push(0)
  for (let i = 0; i < cols; i++) index.push(crown + i, crown + ((i + 1) % cols), top)
  const form = relief(points, index)
  const pigment = weather(points, form, paint(s.colour), seed, moss, at[1] - 0.1, 0.42)
  const rust = paint(0x9c6a45),
    soil = paint(0x6f7d38)
  for (let i = 0; i < points.length; i++) {
    let c = scaled(pigment[i], shade[i])
    // Water carries iron down the wall below the wet seams.
    const p = points[i]
    const streak = noise3([p[0], p[1] * 0.22, p[2]], 3.4, seed + 7)
    c = blend(c, scaled(rust, 0.86 * shade[i]), clamp((streak - 0.66) * 1.6) * 0.5)
    if (ore[i] > 0) c = blend(c, scaled(rust, 0.92 + 0.5 * noise3(p, 9, seed)), ore[i] * 0.8)
    pigment[i] = c
  }
  k.patch(points, index, pigment, Skin.Rock, 0.55)
  if (!s.turf) return
  const cushion = ball(!Kit.soft || s.columns < 30 ? 2 : s.columns < 50 ? 4 : 6)
  const sod = cushion.points.map((v): Vec => {
    const a = Math.atan2(v[0], v[2]),
      f = Math.hypot(v[0], v[2])
    const at = ((a / tau + 1) % 1) * cols,
      i = Math.floor(at)
    const rim = blend(last[i % cols], last[(i + 1) % cols], at - i)
    const p = blend(middle, rim, f * (0.84 + 0.13 * noise3(v, 2.4, seed)))
    return [p[0], p[1] + v[1] * (0.1 + 0.16 * noise3([p[0], 0, p[2]], 1.4, seed + 6)) * (v[1] > 0 ? 1 : 0.3), p[2]]
  })
  const grown = relief(sod, cushion.index)
  k.patch(
    sod,
    cushion.index,
    sod.map((p, i) => {
      const n = noise3(p, 3.1, seed),
        q = noise3(p, 9.7, seed + 1)
      return scaled(
        blend(soil, paint(0x9a8f4c), clamp((n - 0.45) * 2)),
        0.66 + 0.45 * q + clamp(grown.curve[i], -0.3, 0.2)
      )
    }),
    Skin.Rock
  )
}

/** Loose rubble tipped around a point. Sizes fall off like real scree. */
export function rubble(
  k: Kit,
  x: number,
  y: number,
  z: number,
  w: number,
  d: number,
  n: number,
  colour: number,
  seed = 5
) {
  const r = new Random(seed * 3571)
  for (let i = 0; i < n; i++) {
    const s = 0.045 + 0.12 * r.next() ** 2.4
    const a = r.n(0, tau),
      l = Math.sqrt(r.next())
    const c = scaled(paint(colour), r.n(0.8, 1.08))
    stone(
      k,
      [x + Math.sin(a) * l * w, y + s * 0.42 + (1 - l) * d * 0.16, z + Math.cos(a) * l * d],
      [s * r.n(0.9, 1.4), s * r.n(0.62, 0.92), s],
      (Math.round(c[0] * 255) << 16) | (Math.round(Math.min(1, c[1]) * 255) << 8) | Math.round(c[2] * 255),
      { seed: seed + i, detail: s > 0.11 ? 2 : 1, facets: 7, moss: 0.1, base: y - s * 0.5 }
    )
  }
}

/** Turned and thrown things: a profile of radius and height spun around the
 * upright axis. `tone` gets the row and the column and returns the paint. */
export function turned(
  k: Kit,
  at: Vec,
  profile: [number, number][],
  sides: number,
  tone: number | ((row: number, column: number) => Vec),
  o: {
    skin?: Skin
    crease?: number
    warp?: (p: Vec, row: number, a: number) => Vec
    uv?: (row: number, column: number) => [number, number]
    cap?: boolean
    foot?: boolean
  } = {}
) {
  const flat = typeof tone === 'number' ? paint(tone) : null
  const rings = profile.map(([r, y], row) =>
    Array.from({ length: sides }, (_, i): Vec => {
      const a = (i * tau) / sides
      const p: Vec = [Math.sin(a) * r, y, Math.cos(a) * r]
      return plus(at, o.warp ? o.warp(p, row, a) : p)
    })
  )
  const { points, index } = weave(rings)
  const tones: Vec[] = [],
    uvs: [number, number][] = []
  profile.forEach((_, row) => {
    for (let i = 0; i < sides; i++) {
      tones.push(flat ?? (tone as (r: number, c: number) => Vec)(row, i))
      if (o.uv) uvs.push(o.uv(row, i))
    }
  })
  const close = (row: number, up: boolean) => {
    const id = points.length,
      start = row * sides
    points.push(rings[row].reduce((a, p) => plus(a, scaled(p, 1 / sides)), [0, 0, 0] as Vec))
    tones.push(tones[start])
    if (o.uv) uvs.push(o.uv(row, 0))
    for (let i = 0; i < sides; i++)
      index.push(...(up ? [start + i, start + ((i + 1) % sides), id] : [start + ((i + 1) % sides), start + i, id]))
  }
  if (o.cap) close(profile.length - 1, true)
  if (o.foot) close(0, false)
  k.patch(points, index, tones, o.skin ?? Skin.Plain, o.crease ?? 0.5, o.uv ? uvs : undefined)
}
/** A soft tube through several points with its own thickness at each. */
export function limb(
  k: Kit,
  path: { p: Vec; r: number; s?: number }[],
  sides: number,
  tone: Vec[] | number,
  skin = Skin.Plain
) {
  const flat = typeof tone === 'number' ? paint(tone) : null
  const rings: Vec[][] = [],
    tones: Vec[] = []
  let u: Vec | undefined
  path.forEach(({ p, r, s = r }, i) => {
    const dir = unit(sub(path[Math.min(path.length - 1, i + 1)].p, path[Math.max(0, i - 1)].p))
    // Carry the frame along, so a bend never twists the skin.
    u = unit(u ? sub(u, scaled(dir, dot(u, dir))) : cross(Math.abs(dir[1]) > 0.96 ? [0, 0, 1] : [0, 1, 0], dir))
    const side = u,
      v = cross(dir, side)
    rings.push(
      Array.from({ length: sides }, (_, j): Vec => {
        const a = (-j * tau) / sides
        return plus(p, plus(scaled(side, Math.cos(a) * r), scaled(v, Math.sin(a) * s)))
      })
    )
    for (let j = 0; j < sides; j++) tones.push(flat ?? (tone as Vec[])[i])
  })
  const { points, index } = weave(rings)
  for (const [row, flip] of [
    [0, true],
    [path.length - 1, false],
  ] as const) {
    if (path[row].r < 0.002) continue
    const id = points.length
    points.push(path[row].p)
    tones.push(tones[row * sides])
    for (let i = 0; i < sides; i++) {
      const a = row * sides + i,
        b = row * sides + ((i + 1) % sides)
      index.push(...(flip ? [b, a, id] : [a, b, id]))
    }
  }
  k.patch(points, index, tones, skin, 0.3)
}

/** One hand-dressed block: a box whose corners have been knocked about and
 * whose faces are not quite flat. 44 triangles near, 12 in the distance. */
export function hewn(
  k: Kit,
  x: number,
  y: number,
  z: number,
  w: number,
  h: number,
  d: number,
  yaw: number,
  colour: number,
  seed = 1,
  skin = Skin.Rock
) {
  const r = new Random(Math.round(seed * 1741 + w * 977))
  const c = Math.cos(yaw),
    s = Math.sin(yaw)
  const bevel = Math.min(w, h, d) * 0.16
  const base = paint(colour)
  const shade = 0.9 + 0.2 * r.next()
  const points: Vec[] = [],
    tones: Vec[] = [],
    index: number[] = []
  // Four rings: the inset foot, the two worn arrises and the inset top.
  const jitter = Array.from({ length: 8 }, () => [r.n(-1, 1), r.n(-1, 1), r.n(-1, 1)].map(v => v * bevel * 0.7))
  const rows = Kit.soft
    ? [
        [0, bevel, 0.62],
        [bevel, 0, 0.84],
        [h - bevel, 0, 1.02],
        [h, bevel, 1.2],
      ]
    : [
        [0, 0, 0.7],
        [h, 0, 1.05],
      ]
  for (const [v, inset, light] of rows) {
    const cut = Kit.soft ? bevel : 0
    const top = v > h / 2 ? 4 : 0
    for (let i = 0; i < 4; i++) {
      const sx = i === 0 || i === 3 ? -1 : 1,
        sz = i < 2 ? 1 : -1
      const j = jitter[top + i]
      const corners: [number, number][] = cut
        ? i % 2 === 0
          ? [
              [w / 2 - inset, d / 2 - inset - cut],
              [w / 2 - inset - cut, d / 2 - inset],
            ]
          : [
              [w / 2 - inset - cut, d / 2 - inset],
              [w / 2 - inset, d / 2 - inset - cut],
            ]
        : [[w / 2, d / 2]]
      for (const [a, b] of corners) {
        const u = sx * a + j[0],
          t = sz * b + j[2]
        points.push([x + u * c + t * s, y + v + j[1], z + t * c - u * s])
        tones.push(scaled(base, light * shade * (0.94 + 0.12 * r.next())))
      }
    }
  }
  const n = points.length / rows.length
  for (let i = 1; i < rows.length; i++)
    for (let j = 0; j < n; j++) {
      const a = (i - 1) * n + j,
        b = (i - 1) * n + ((j + 1) % n)
      index.push(a, b, b + n, a, b + n, a + n)
    }
  const last = points.length - n
  for (let j = 2; j < n; j++) index.push(last, last + j - 1, last + j)
  k.patch(points, index, tones, skin, 0.86)
}
