import { HouseKit, barrel, chimney, door, lantern, windowBox } from './details'
import { roof } from './houses'
import type { Kit, Vec } from './kit'
import { Skin } from './materials'
import { basket as creel } from './props'
import { limb, paint, scaled } from './sculpt'
import { Cream, Dark, Gold, Metal, Oak, Straw, Wood, tint } from './palette'
import { Random, smooth, tau } from './random'

/** Height of the open water in the scene, and the freeboard of the stage. */
export const waterline = 0.05
const freeboard = 0.42
const start = 1.18
export const stageEnd = 4.74
/** The gangway falls from the hut to the water, then runs level.
 * The crew walks on this same profile, see Land.walk. */
export function planks(v: number, drop: number) {
  const low = Math.min(0.2, freeboard - drop)
  const t = Math.min(1, Math.max(0, (v - 1.72) / 1.5))
  return 0.27 + (low - 0.27) * smooth(t)
}

const silver = [0xaab8bd, 0x8fa2a8, 0xc3c7bd]
/** A bream or a roach: deep in the body, dark along the back, forked tail. */
function fish(m: Kit, x: number, y: number, z: number, yaw: number, s: number, i: number, hanging = false) {
  const c = silver[i % 3]
  const l = 0.26 * s
  m.at(x, y, z, yaw, () => {
    // `v` runs from the nose to the tail, `u` across the deep side.
    const at = (v: number, u: number, out = 0): Vec => (hanging ? [out, -v * l, u * l] : [u * l, out, v * l])
    const girth: [number, number][] = [
      [0, 0.03],
      [0.1, 0.1],
      [0.3, 0.165],
      [0.52, 0.145],
      [0.76, 0.06],
      [0.84, 0.045],
    ]
    limb(
      m,
      girth.map(([v, g]) => ({ p: at(v, 0), r: (hanging ? 0.5 : 1) * g * l, s: (hanging ? 1 : 0.5) * g * l })),
      7,
      girth.map(([v]) => scaled(paint(c), v < 0.16 ? 0.72 : 1.06 - v * 0.2))
    )
    for (const q of [-1, 1]) m.tri(at(0.82, 0), at(1.03, 0.15 * q), at(0.94, 0.02 * q), tint(c, 0.7))
    m.tri(at(0.3, 0.15), at(0.58, 0.13), at(0.5, 0.23), tint(c, 0.62))
    for (const q of [-1, 1])
      m.blob(...at(0.085, 0.02, 0.044 * l * q), 0.006 * s, 0.006 * s, 0.006 * s, 0x1f1b18, 0.8, 0)
  })
}

function basket(m: Kit, x: number, y: number, z: number, r: number, seed: number) {
  const rnd = new Random(seed)
  const s = r / 0.178
  creel(m, x, y, z, s, false)
  for (let i = 0; i < 7; i++)
    fish(m, x + rnd.n(-0.26, 0.26) * r, y + 0.085 * s + 0.008 * i, z + rnd.n(-0.26, 0.26) * r, rnd.n(0, tau), 0.45, i)
}

/** A clinker-built skiff. Each strake is a ring of quads between stations. */
function skiff(m: Kit, x: number, y: number, z: number, yaw: number, ornate: boolean) {
  const half = 1.06,
    n = 9
  const rib = (i: number): [number, number, number, number] => {
    const t = (i / n) * 2 - 1
    const beam = 0.36 * Math.sqrt(Math.max(0, 1 - (t > 0 ? t ** 3.2 : t ** 4 * 0.72)))
    return [t * half, beam, 0.19 + 0.13 * t * t, -0.13 + 0.12 * t ** 4]
  }
  const at = (i: number, k: number, side: number, inset = 0): Vec => {
    const [v, w, rim, keel] = rib(i)
    const a = k / 3
    return [
      side * Math.max(0, w * Math.sin(a * 1.45) - inset),
      keel + (rim - keel) * (1 - Math.cos(a * 1.571)) + inset,
      v,
    ]
  }
  m.at(x, y, z, yaw, () => {
    for (const s of [-1, 1])
      for (let i = 0; i < n; i++)
        for (let k = 0; k < 3; k++) {
          const c = tint(k === 2 ? 0x6d7f74 : 0x7d5733, 0.94 + 0.09 * Math.sin(i * 3 + k))
          const outer: [Vec, Vec, Vec, Vec] = [at(i, k, s), at(i + 1, k, s), at(i + 1, k + 1, s), at(i, k + 1, s)]
          const inner: [Vec, Vec, Vec, Vec] = [
            at(i, k, s, 0.025),
            at(i, k + 1, s, 0.025),
            at(i + 1, k + 1, s, 0.025),
            at(i + 1, k, s, 0.025),
          ]
          if (s < 0) {
            outer.reverse()
            inner.reverse()
          }
          m.quad(...outer, c, Skin.Board)
          m.quad(...inner, tint(Oak, 0.78), Skin.Board)
          if (k === 2) m.beam(at(i, 3, s), at(i + 1, 3, s), 0.042, Wood)
        }
    for (const v of [-0.46, 0.14]) m.box(0, 0.1, v, 0.6, 0.032, 0.17, Oak, Skin.Wood)
    m.box(0, 0.12, -half, 0.42, 0.25, 0.05, Wood, Skin.Wood)
    m.beam([-0.2, 0.17, -0.72], [0.12, 0.2, 0.86], 0.03, Straw)
    m.beam([0.09, 0.17, -0.8], [-0.14, 0.2, 0.8], 0.03, Straw)
    if (ornate) for (const s of [-0.21, 0.1]) m.box(s, 0.185, 0.84, 0.085, 0.022, 0.27, Straw, Skin.Wood)
  })
}

/** Two forked poles and a rail with the net thrown across to dry. */
function rack(m: HouseKit, x: number, y: number, a: number, b: number) {
  const top = 1.22
  for (const z of [a, b]) {
    m.tube([x, y - 0.3, z], [x + 0.02, y + top + 0.09, z], 0.04, 0.031, Wood, Skin.Wood, 7)
    m.tube([x + 0.02, y + top - 0.04, z], [x + 0.1, y + top + 0.1, z], 0.021, 0.016, Wood, Skin.Wood, 5)
  }
  m.tube([x, y + top, a - 0.13], [x, y + top - 0.02, b + 0.13], 0.024, 0.024, Oak, Skin.Wood, 6)
  const cols = 9,
    rows = 6
  const knot = (i: number, j: number): Vec => {
    const u = i / cols,
      v = j / rows
    const sag = 0.1 * Math.sin(u * Math.PI)
    return [
      x - 0.03 - 0.1 * v - 0.035 * Math.sin(u * 9 + v * 3),
      y + top - 0.02 - v * (0.72 + sag),
      a + 0.04 + (b - a - 0.08) * u,
    ]
  }
  const twine = 0xbfa579
  for (let i = 0; i < cols; i++)
    for (let j = 0; j < rows; j++) {
      const down = (i + j) % 2 ? knot(i + 1, j) : knot(i, j)
      const end = (i + j) % 2 ? knot(i, j + 1) : knot(i + 1, j + 1)
      m.beam(down, end, 0.011, twine, 0.011, Skin.Plain)
    }
  for (let i = 0; i <= cols; i++) {
    const [px, py, pz] = knot(i, rows)
    m.blob(px, py, pz, 0.031, 0.031, 0.036, i % 3 ? 0xa65c33 : Cream, 0.7, 0.04)
  }
}

/** The fisherman's hut stands on short posts above the bank. Local z points
 * at the water, `drop` is how far the water lies below the threshold. */
export function fisher(ornate = true, drop = 0.75) {
  const m = new HouseKit()
  const w = 2.1,
    d = 1.72,
    mid = -0.52,
    floor = 0.27,
    h = 1.62
  const front = mid + d / 2
  const weathered = 0x8a6f53
  for (const x of [-1, 0, 1])
    for (const z of [-1, 1])
      m.tube([x * 0.95, -0.5, mid + z * 0.74], [x * 0.95, floor, mid + z * 0.74], 0.083, 0.075, Dark, Skin.Wood, 7)
  m.box(0, floor - 0.045, mid, w + 0.22, 0.1, d + 0.2, Wood, Skin.Board, 0.6)
  m.box(0, (h + floor) / 2, mid, w, h - floor, d, weathered, Skin.Board, 0.72)
  roof(m, 0, h, mid, w + 0.2, d + 0.16, 1.06, 0xb99a5a, Skin.Straw, tint(weathered, 1.06))
  for (const s of [-1, 1]) {
    for (const z of [-1, 1])
      m.box(s * (w / 2), (h + floor) / 2, mid + (z * d) / 2, 0.13, h - floor + 0.05, 0.13, Wood, Skin.Wood)
    for (const y of [floor + 0.06, h - 0.05]) {
      m.box(0, y, mid + s * (d / 2 + 0.02), w, 0.1, 0.08, Dark, Skin.Wood)
      m.box(s * (w / 2 + 0.02), y, mid, 0.08, 0.1, d, Dark, Skin.Wood)
    }
    m.at(0, 0, mid, (s * Math.PI) / 2, () => windowBox(m, 0, 0.98, w / 2 + 0.02, 0.36, 0.44, 0x4f6f72))
  }
  door(m, -0.42, floor, front + 0.02, 0.58, 1.02, 0x4f6f72)
  windowBox(m, 0.48, 1.03, front + 0.02, 0.42, 0.42, 0x4f6f72)
  lantern(m, -0.02, 1.3, front + 0.14)
  chimney(m, 0.66, h + 0.1, mid - 0.3, 1.12)

  // The working platform under the eaves.
  for (let i = 0; i < 5; i++)
    m.box(
      0,
      floor - 0.02,
      front + 0.115 + i * 0.178,
      w + 0.1,
      0.055,
      0.166,
      tint(Oak, 0.92 + 0.11 * Math.sin(i * 5)),
      Skin.Wood
    )
  for (const x of [-0.95, 0.95]) m.tube([x, -0.55, 1.1], [x, floor - 0.03, 1.1], 0.065, 0.06, Dark, Skin.Wood, 7)

  // The landing stage, one plank after another over paired piles.
  const step = 0.142,
    count = Math.floor((stageEnd - start) / step)
  m.thing('deck', () => {
    for (let i = 0; i < count; i++) {
      const z = start + (i + 0.5) * step,
        y = planks(z, drop)
      const wide = 0.98 + 0.075 * Math.sin(i * 7.3)
      m.box(
        0.016 * Math.sin(i * 11),
        y - 0.026,
        z,
        wide,
        0.048,
        step - 0.017,
        tint(Oak, 0.88 + 0.15 * Math.sin(i * 4.1)),
        Skin.Wood
      )
    }
  })
  for (const x of [-0.36, 0.36])
    for (let i = 0; i < 8; i++) {
      const a = start + ((stageEnd - start - 0.05) * i) / 8,
        b = start + ((stageEnd - start - 0.05) * (i + 1)) / 8
      m.beam([x, planks(a, drop) - 0.09, a], [x, planks(b, drop) - 0.09, b], 0.075, Dark)
    }
  const piles = [1.95, 2.85, 3.75, 4.6]
  for (const [i, z] of piles.entries())
    for (const x of [-0.53, 0.53]) {
      const tall = i === 3 || (i === 2 && x > 0) ? 0.36 : 0.05
      const y = planks(z, drop)
      m.tube([x * 1.04, -drop - 0.85, z], [x, y + tall, z], 0.067, 0.056, tint(Wood, 0.86), Skin.Wood, 8)
      if (tall > 0.1) m.cylinder(x, y + tall - 0.1, z, 0.067, 0.067, 0.045, Straw, 8)
    }

  skiff(m, 1.13, 0.045 - drop, 3.62, 0.08, ornate)
  const post: Vec = [0.53, planks(3.75, drop) + 0.27, 3.75]
  m.tube(post, [0.86, 0.13 - drop, 4.02], 0.013, 0.013, Straw, Skin.Plain, 4, false)
  m.tube([0.86, 0.13 - drop, 4.02], [1.18, 0.33 - drop, 4.62], 0.013, 0.013, Straw, Skin.Plain, 4, false)

  rack(m, -1.27, 0.02, 0.24, 1.62)
  barrel(m, 0.9, floor, 0.62, 1.02)
  basket(m, 0.55, floor + 0.01, 0.98, 0.21, 61)
  basket(m, -0.33, planks(4.42, drop), 4.38, 0.16, 17)
  // The day's catch hangs to dry below the eaves.
  m.beam([0.16, 1.42, front + 0.19], [0.98, 1.42, front + 0.19], 0.02, Straw)
  for (let i = 0; i < 6; i++) fish(m, 0.24 + i * 0.13, 1.41, front + 0.19, 0.5 * Math.sin(i * 4), 0.62, i, true)
  if (ornate) {
    for (const x of [-0.93, -0.83]) {
      m.tube([x - 0.1, floor, front + 0.33], [x, 1.71, front + 0.07], 0.018, 0.018, Oak, Skin.Wood, 6)
      m.box(x - 0.075, floor + 0.21, front + 0.3, 0.085, 0.36, 0.024, Oak, Skin.Wood)
    }
    for (const s of [-1, 1]) {
      m.box(s * (w / 2 - 0.02), h - 0.12, front + 0.12, 0.08, 0.09, 0.26, Wood, Skin.Wood)
      m.blob(s * (w / 2 + 0.03), 2.7, mid, 0.04, 0.07, 0.04, Gold)
    }
    m.cylinder(-0.62, floor, 1.0, 0.13, 0.15, 0.19, Oak, 9, Skin.Wood)
    m.cylinder(-0.62, floor + 0.12, 1.0, 0.146, 0.148, 0.02, Metal, 9, Skin.Plain, 1, false)
  }
  return m
}
