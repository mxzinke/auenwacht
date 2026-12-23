import { type Kind, clamp } from '../state'
import { HouseKit, barrel, chimney, crate, door, fence, lantern, windowBox } from './details'
import { Kit, type Vec } from './kit'
import { Skin } from './materials'
import { Dark, Gold, Metal, Oak, Wood, banner, tint } from './palette'
import { basket, bucket, firewood, implement, ladder, log, rope, rough, sack } from './props'
import { Random, tau } from './random'
import { ball, blend, hewn, limb, noise3, paint, rubble, scaled, stone, weave } from './sculpt'
import { roofPlane } from './shingles'
import { roof } from './houses'

const ashlar = 0xcfc2a4,
  iron = 0x3e3c3e,
  steel = 0x8a8d90,
  leather = 0x6a4429,
  soot = 0x2a2420

/** Trodden ground of a yard: dust, chips or charcoal. It dips below the
 * turf at the rim, so it lies on a slope as well as on the flat. */
export function floor(
  m: Kit,
  x: number,
  z: number,
  w: number,
  d: number,
  tone: number,
  seed: number,
  edge = 0x8d7a55,
  lift = 0
) {
  const { points, index } = ball(4)
  const body = points.map((v): Vec => {
    const f = 0.84 + 0.3 * noise3(v, 1.7, seed)
    const r = Math.min(1, Math.hypot(v[0], v[2]))
    if (v[1] < 0 && r > 0.01) {
      // On a slope the lower edge runs out as a bank of earth, not as the
      // dark underside of a plate.
      const out = (1 + 0.3 * (1 - r)) / r
      return [x + v[0] * out * w * f, -0.085 - lift - 0.55 * (1 - r), z + v[2] * out * d * f]
    }
    const y = v[1] > 0 ? (0.035 * (0.4 + noise3(v, 3.1, seed)) + lift) * (1 - r * r) - (0.085 + lift) * r ** 4 : -0.6
    return [x + v[0] * w * f, y, z + v[2] * d * f]
  })
  const inner = paint(tone),
    outer = paint(edge)
  m.patch(
    body,
    index,
    body.map((p, i) => {
      const r = Math.hypot(points[i][0], points[i][2])
      return scaled(blend(inner, outer, clamp((r - 0.55) * 2.2)), 0.6 + 0.2 * noise3(p, 4.3, seed))
    }),
    Skin.Plain,
    -1
  )
}
/** Mono-pitch roof from a low eave (a, b) up to (d, c), with verges and tiles. */
export function lean(m: Kit, a: Vec, b: Vec, c: Vec, d: Vec, colour: number, skin = Skin.Tile) {
  for (let i = 0; i < 5; i++) {
    const cut = (p: Vec, q: Vec, t: number) => blend(p, q, t / 5)
    m.quad(cut(a, b, i), cut(a, b, i + 1), cut(d, c, i + 1), cut(d, c, i), colour, skin, [0.8, 0.8, 1.05, 1.05])
  }
  roofPlane(m, a, b, c, d, colour, skin, Math.round(a[0] * 7 + 3))
  soffit(m, a, b, c, d)
  m.beam(a, b, 0.1, Dark, 0.13)
  m.beam(a, d, 0.09, Wood, 0.12)
  m.beam(b, c, 0.09, Wood, 0.12)
  m.beam(d, c, 0.1, Wood, 0.1)
}
/** Boards under an open roof, seen from below when the eye is low. */
export function soffit(m: Kit, a: Vec, b: Vec, c: Vec, d: Vec, drop = 0.035) {
  const n = 6
  for (let i = 0; i < n; i++) {
    const p = (q: Vec, r: Vec, t: number): Vec => {
      const v = blend(q, r, t)
      return [v[0], v[1] - drop, v[2]]
    }
    m.quad(
      p(a, d, i / n),
      p(b, c, i / n),
      p(b, c, (i + 1) / n),
      p(a, d, (i + 1) / n),
      tint(0x6a4a30, 0.85 + 0.12 * (i % 2)),
      Skin.Board
    )
  }
}
/** A hewn post on a flat stone. */
export function post(m: Kit, x: number, z: number, h: number, w = 0.12, top = h) {
  hewn(m, x, -0.12, z, w + 0.12, 0.2, w + 0.12, 0.2, 0x9a8f80, Math.round(x * 13 + z * 7))
  m.beam([x, 0.06, z], [x, top, z], w, Wood)
}
/** Squared blocks stacked crosswise on two sleepers, ready for the cart. */
function stack(m: Kit, x: number, z: number, yaw: number, rows: number, seed: number) {
  const r = new Random(seed)
  m.at(x, 0, z, yaw, () => {
    for (const s of [-1, 1]) m.box(s * 0.2, 0.035, 0, 0.07, 0.07, 0.62, tint(Oak, 0.8), Skin.Wood)
    for (let j = 0; j < rows; j++)
      for (let i = 0; i < 2; i++)
        hewn(
          m,
          (i - 0.5) * 0.31 + r.n(-0.01, 0.01),
          0.07 + j * 0.205,
          r.n(-0.02, 0.02),
          0.29,
          0.2,
          0.5,
          r.n(-0.04, 0.04),
          tint(ashlar, r.n(0.92, 1.06)),
          seed + j * 3 + i
        )
  })
}
/** Three poles lashed at the head, a pulley block and a chain to the stone. */
function tripod(m: HouseKit, x: number, z: number, h: number, load: number, seed: number) {
  const head: Vec = [x, h, z]
  for (let i = 0; i < 3; i++) {
    const a = (i * tau) / 3 + 0.4
    limb(
      m,
      [
        { p: [x + Math.sin(a) * h * 0.42, -0.1, z + Math.cos(a) * h * 0.42], r: 0.042 },
        { p: [x + Math.sin(a) * 0.05, h + 0.12, z + Math.cos(a) * 0.05], r: 0.03 },
      ],
      6,
      tint(0x8a6a48, 0.9 + 0.1 * i),
      Skin.Wood
    )
  }
  m.cylinder(x, h - 0.06, z, 0.07, 0.07, 0.12, 0xb79a68, 6)
  m.box(x, h - 0.2, z, 0.06, 0.16, 0.1, Oak, Skin.Wood)
  m.cylinder(x, h - 0.34, z, 0.04, 0.04, 0.1, iron, 6)
  // The chain: links as short alternating bars.
  const n = Math.max(3, Math.round((h - 0.4 - load) / 0.055))
  for (let i = 0; i < n; i++) {
    const y = h - 0.36 - i * 0.055
    m.box(x, y - 0.027, z, i % 2 ? 0.012 : 0.03, 0.05, i % 2 ? 0.03 : 0.012, 0x4b4846)
  }
  // The lewis bites into the top of the block.
  m.box(x, load + 0.02, z, 0.06, 0.05, 0.04, iron)
  hewn(m, x, load - 0.28, z, 0.42, 0.28, 0.32, 0.3, tint(ashlar, 0.97), seed)
  rope(m, [x + 0.02, h - 0.2, z], [x + 0.5, 0.05, z + 0.35], 0.011)
  void head
}

// ------------------------------------------------------------------ mason

/** The stone mason's lodge: an open shed against a rubble wall, the banker
 * under it, ashlar stacked for the cart, chips everywhere. */
function mason(m: HouseKit, ornate: boolean) {
  floor(m, 0, 0.1, 1.85, 1.55, 0xd6ccb4, 7, 0x9a8a64)
  const x0 = -1.3,
    x1 = 0.75,
    zb = -1.15,
    zf = 0.45,
    eave = 1.22
  // Back wall of rubble, boarded above; the gable end opens to the street.
  const r = new Random(11)
  for (let j = 0; j < 4; j++)
    for (let i = 0; i < 7; i++)
      hewn(
        m,
        x0 + 0.15 + i * 0.29 + (j % 2) * 0.1,
        j * 0.16 - 0.08,
        zb,
        0.28,
        0.17,
        0.26,
        r.n(-0.05, 0.05),
        r.pick([0xa39785, 0x958a7a, 0xb0a490]),
        i + j * 9
      )
  m.box((x0 + x1) / 2, 0.87, zb, x1 - x0, 0.7, 0.08, tint(0xa07a52, 0.95), Skin.Board, 0.8)
  m.box(x0, 0.62, (zb + zf) / 2, 0.08, 1.2, zf - zb, tint(0xa07a52, 0.9), Skin.Board, 0.8)
  for (const z of [zb, (zb + zf) / 2, zf]) m.box(x0, 0.6, z, 0.13, 1.25, 0.12, Wood)
  m.box(x0, 0.5, (zb + zf) / 2, 0.14, 0.08, zf - zb, Dark)
  for (const [x, z] of [
    [x1, zf],
    [x1, (zb + zf) / 2],
    [x1, zb],
    [-0.28, zf],
  ])
    post(m, x, z, eave)
  m.box(x1, eave - 0.05, (zb + zf) / 2, 0.13, 0.12, zf - zb + 0.12, Dark)
  m.box(x0, eave - 0.05, (zb + zf) / 2, 0.14, 0.12, zf - zb + 0.12, Dark)
  m.box((x0 + x1) / 2, eave - 0.05, zf, x1 - x0, 0.12, 0.13, Dark)
  for (const [x, s] of [
    [x0 + 0.05, 1],
    [x1 - 0.03, -1],
    [-0.28, 1],
    [-0.28, -1],
  ])
    m.beam([x, eave - 0.45, zf], [x + s * 0.3, eave - 0.08, zf], 0.07, Wood)
  m.beam([x1, eave - 0.45, zf - 0.02], [x1, eave - 0.08, zf - 0.3], 0.07, Wood)
  m.at((x0 + x1) / 2, 0, (zb + zf) / 2, Math.PI / 2, () =>
    roof(m, 0, eave, 0, zf - zb + 0.42, x1 - x0 + 0.3, 0.82, 0xa9573a, Skin.Tile, 0xb08a5e)
  )
  // The banker: two stone piers and a thick slab, a block half dressed on it.
  for (const s of [-1, 1]) hewn(m, -0.25 + s * 0.42, 0, -0.42, 0.22, 0.5, 0.36, 0, 0x9d9282, 30 + s)
  hewn(m, -0.25, 0.5, -0.42, 1.18, 0.12, 0.46, 0, 0xb3a891, 33)
  // Rough below, dressed and drafted above: the work in hand.
  stone(m, [-0.12, 0.79, -0.42], [0.34, 0.2, 0.24], 0xcdbf9d, { seed: 5, detail: 3, facets: 9, moss: 0 })
  hewn(m, -0.12, 0.84, -0.42, 0.46, 0.16, 0.3, 0.02, 0xe2d7bf, 12)
  m.box(-0.12, 1.0, -0.42, 0.44, 0.006, 0.28, 0xece3cf)
  // Templates of thin board hang on the back wall.
  for (let i = 0; i < 3; i++)
    m.at(-0.95 + i * 0.32, 1.02, zb + 0.07, 0, () => {
      m.box(0, 0, 0, 0.22, 0.3 - i * 0.05, 0.012, tint(0xc49a62, 1 - i * 0.06), Skin.Board)
      m.box(0, 0.17 - i * 0.025, 0.0, 0.02, 0.02, 0.03, iron)
    })
  // A finished pinnacle stands ready for the minster.
  m.at(0.55, 0, -0.55, 0.3, () => {
    hewn(m, 0, 0, 0, 0.3, 0.12, 0.3, 0, 0xe0d4ba, 51)
    m.cylinder(0, 0.12, 0, 0.11, 0.1, 0.32, 0xe0d4ba, 4, Skin.Stone, 0.9)
    m.cylinder(0, 0.44, 0, 0.12, 0.002, 0.42, 0xe6dbc3, 4, Skin.Stone, 0.95)
    for (let i = 0; i < 4; i++) {
      const a = (i * tau) / 4 + tau / 8
      for (const t of [0.3, 0.6])
        m.blob(
          Math.sin(a) * 0.12 * (1 - t),
          0.44 + t * 0.42,
          Math.cos(a) * 0.12 * (1 - t),
          0.03,
          0.025,
          0.03,
          0xe6dbc3
        )
    }
    m.blob(0, 0.88, 0, 0.05, 0.05, 0.05, 0xe6dbc3)
  })
  // Ashlar stacked for the cart, a rough block still waiting.
  stack(m, -1.05, 0.95, 0.12, 3, 61)
  stack(m, -0.35, 1.18, -0.08, 2, 67)
  stone(m, [0.5, 0.2, 1.25], [0.32, 0.26, 0.3], 0xc4b796, { seed: 8, detail: 3, facets: 8, moss: 0.05 })
  tripod(m, 1.15, 0.72, 1.82, 0.55, 71)
  m.finish(k => {
    rubble(k, -0.25, 0.01, -0.05, 0.62, 0.32, 18, 0xe0d6be, 3)
    rubble(k, 0.6, 0.01, 0.55, 0.42, 0.3, 10, 0xd6cbb2, 9)
    rubble(k, -0.95, 0.01, 0.35, 0.3, 0.2, 7, 0xd9ceb6, 15)
    // Mallet and chisels on the banker, the square on its nail.
    k.cylinder(0.25, 0.56, -0.32, 0.055, 0.055, 0.11, tint(Oak, 1.1), 10)
    k.beam([0.25, 0.615, -0.32], [0.25, 0.62, -0.08], 0.025, Wood)
    for (let i = 0; i < 4; i++)
      k.beam([-0.62 + i * 0.05, 0.57, -0.3], [-0.6 + i * 0.05, 0.575, -0.12], 0.014, steel, 0.014, Skin.Plain)
    k.box(-0.7, 0.95, zb + 0.07, 0.3, 0.025, 0.01, steel)
    k.box(-0.84, 0.82, zb + 0.07, 0.025, 0.28, 0.01, steel)
    bucket(k, 0.95, 0, -0.35, 0.9)
    implement(k, 'pick', [1.3, 0.02, -0.15], [1.36, 0.6, -0.45])
    if (ornate) {
      basket(k, -1.55, 0, 0.05, 0.9)
      sack(k, -1.55, 0, -0.45, 0.8, { open: 0xe9e4d6 })
    }
  })
}

// ------------------------------------------------------------------- kiln

/** A charcoal mound under its coat of earth and sods. Rings of vents near
 * the foot are where the collier lets the fire draw. */
function mound(m: HouseKit, x: number, z: number, r: number, h: number, seed: number) {
  const { points, index } = ball(Kit.soft ? 4 : 3)
  const body = points.map((v): Vec => {
    const k = 1 + 0.06 * (noise3(v, 2.2, seed) - 0.5)
    const y = v[1] > 0 ? Math.pow(v[1], 0.85) * h : v[1] * 0.12
    return [x + v[0] * r * k, y * k, z + v[2] * r * k]
  })
  const earth = paint(0x4b3b2c),
    coal = paint(0x231b16),
    ash = paint(0x9d968a),
    sod = paint(0x6a6236)
  m.patch(
    body,
    index,
    body.map((p, i) => {
      const v = points[i]
      // Sods laid like shingles low down, dust and ash where it burns through.
      const lap = noise3([p[0] * 3.1, p[1] * 5, p[2] * 3.1], 1, seed)
      let c = blend(earth, coal, clamp(v[1] * 1.3 - 0.2 + (noise3(p, 2.6, seed + 4) - 0.5)))
      if (lap > 0.58 && v[1] < 0.75) c = blend(c, sod, clamp((lap - 0.58) * 5) * 0.75)
      c = blend(c, ash, clamp((noise3(p, 4.4, seed + 2) - 0.62) * 3) * 0.7)
      return scaled(c, 0.82 + 0.32 * noise3(p, 9.1, seed + 5))
    }),
    Skin.Plain,
    0.2
  )
  // Clods and a few loose sods on the coat.
  const r2 = new Random(seed)
  for (let i = 0; i < (Kit.soft ? 22 : 8); i++) {
    const a = r2.n(0, tau),
      t = r2.n(0.15, 0.85)
    const y = h * Math.pow(Math.sqrt(1 - t * t), 0.85)
    m.blob(
      x + Math.sin(a) * r * t,
      y,
      z + Math.cos(a) * r * t,
      r2.n(0.04, 0.08),
      0.03,
      r2.n(0.04, 0.07),
      r2.pick([0x3e3126, 0x5d5530, 0x2a221c]),
      0.9,
      0.2
    )
  }
  // Vents and the smoking crown.
  for (let i = 0; i < 9; i++) {
    const a = (i * tau) / 9 + seed
    const t = 0.32
    const vy = h * (1 - (1 - t) ** 2) * 0.55
    m.blob(x + Math.sin(a) * r * 0.9, vy, z + Math.cos(a) * r * 0.9, 0.045, 0.035, 0.045, 0x120d0a, 0.9, 0.05)
  }
  m.blob(x, h - 0.02, z, 0.12, 0.05, 0.12, 0x1a120d, 0.8, 0.1)
}
/** Billets set upright around the central shaft: a mound before its coat. */
function pile(m: HouseKit, x: number, z: number, r: number, h: number, seed: number) {
  const rng = new Random(seed)
  m.beam([x, -0.05, z], [x, h + 0.25, z], 0.05, 0x5b3a22)
  for (let ring = 0; ring < 3; ring++) {
    const rr = r * (0.35 + ring * 0.3),
      n = Math.round(rr * 22)
    for (let i = 0; i < n; i++) {
      const a = (i * tau) / n + ring * 0.3
      const top = h * (1 - ((ring * 0.3 + 0.35) * 0.9) ** 2)
      log(
        m,
        [x + Math.sin(a) * rr, 0, z + Math.cos(a) * rr],
        [x + Math.sin(a) * rr * 0.75, top + rng.n(-0.04, 0.04), z + Math.cos(a) * rr * 0.75],
        0.045,
        seed + i + ring * 17,
        6,
        true
      )
    }
  }
}
/** The collier's hut: poles in a cone, covered with bark and sods. */
function hut(m: HouseKit, x: number, z: number, yaw: number) {
  m.at(x, 0, z, yaw, () => {
    const n = 9,
      r = 0.55,
      h = 1.3
    for (let i = 0; i < n; i++) {
      const a = (i * tau) / n,
        b = ((i + 1) * tau) / n
      if (i === 0) continue
      const p = (t: number, s: number): Vec => [Math.sin(t) * r * s, h * (1 - s), Math.cos(t) * r * s]
      for (let j = 0; j < 3; j++) {
        const s0 = 1 - j / 3,
          s1 = 1 - (j + 1) / 3
        const c = j === 0 ? 0x5c5a34 : tint(0x5a3f2a, 0.85 + 0.1 * ((i + j) % 3))
        m.quad(
          p(a, s0),
          p(b, s0),
          p(b, s1 * 1.02),
          p(a, s1 * 1.02),
          c,
          j === 0 ? Skin.Rock : Skin.Board,
          [0.7, 0.7, 1, 1]
        )
      }
    }
    for (let i = 0; i < n; i++) {
      const a = (i * tau) / n
      limb(
        m,
        [
          { p: [Math.sin(a) * r * 1.02, -0.05, Math.cos(a) * r * 1.02], r: 0.03 },
          { p: [Math.sin(a) * -0.06, h + 0.18, Math.cos(a) * -0.06], r: 0.02 },
        ],
        5,
        0x6b4c30,
        Skin.Wood
      )
    }
    // The doorway, hung with a hide.
    const a0 = -tau / (2 * n),
      a1 = tau / (2 * n)
    m.quad(
      [Math.sin(a0) * r * 0.9, 0, Math.cos(a0) * r * 0.9],
      [Math.sin(a1) * r * 0.9, 0, Math.cos(a1) * r * 0.9],
      [Math.sin(a1) * r * 0.45, h * 0.55, Math.cos(a1) * r * 0.45],
      [Math.sin(a0) * r * 0.45, h * 0.55, Math.cos(a0) * r * 0.45],
      0x1c140e
    )
    m.quad(
      [Math.sin(a0) * r * 0.96, 0.02, Math.cos(a0) * r * 0.96],
      [Math.sin(a0 * 0.2) * r * 0.96, 0.02, Math.cos(a0 * 0.2) * r * 0.96],
      [Math.sin(a0 * 0.2) * r * 0.5, h * 0.52, Math.cos(a0 * 0.2) * r * 0.5],
      [Math.sin(a0) * r * 0.5, h * 0.52, Math.cos(a0) * r * 0.5],
      0x7a5a3c,
      Skin.Fabric
    )
  })
}
/** Pitch boils in an iron pot on three legs over a small fire. */
function pitchpot(m: HouseKit, x: number, z: number) {
  for (let i = 0; i < 3; i++) {
    const a = (i * tau) / 3
    m.beam([x + Math.sin(a) * 0.32, -0.02, z + Math.cos(a) * 0.32], [x, 0.72, z], 0.03, 0x6b4c30)
  }
  m.box(x, 0.7, z, 0.04, 0.08, 0.04, iron)
  rope(m, [x, 0.7, z], [x, 0.5, z], 0.008, 0, 0x3a3634)
  m.cylinder(x, 0.24, z, 0.13, 0.16, 0.22, 0x2b2927, 12)
  m.cylinder(x, 0.45, z, 0.16, 0.16, 0.02, 0x3a3735, 12)
  m.cylinder(x, 0.448, z, 0.14, 0.14, 0.005, 0x0d0a08, 12)
  for (let i = 0; i < 5; i++) {
    const a = (i * tau) / 5
    log(m, [x + Math.sin(a) * 0.2, 0.03, z + Math.cos(a) * 0.2], [x, 0.1, z], 0.025, i + 3, 5)
  }
  for (const s of [-1, 1])
    stone(m, [x + s * 0.22, 0.04, z + 0.12], [0.07, 0.05, 0.07], 0x7a7068, { seed: 3 + s, detail: 1 })
}
function kiln(m: HouseKit, ornate: boolean) {
  floor(m, 0, 0, 1.95, 1.75, 0x3b332c, 3, 0x6d5e46)
  mound(m, -0.25, -0.2, 0.95, 0.88, 2)
  m.fume(-0.25, 0.92, -0.2, 1.5)
  m.fume(-0.25 + 0.86, 0.32, -0.2 + 0.1, 0.55)
  m.fume(-0.25 - 0.4, 0.32, -0.2 + 0.8, 0.5)
  m.fire(-0.25, 0.95, -0.2)
  // Embers show through the vents while the mound draws.
  m.motor(-0.25, 0, -0.2, 'glow', k => {
    for (let i = 0; i < 9; i++) {
      const a = (i * tau) / 9 + 2
      const y = 0.88 * (1 - 0.68 ** 2) * 0.55
      if (i % 3 === 1) continue
      k.blob(
        Math.sin(a) * 0.95 * 0.91,
        y,
        Math.cos(a) * 0.95 * 0.91,
        0.03,
        0.025,
        0.03,
        i % 2 ? 0xff7a26 : 0xffb347,
        1,
        0.05
      )
    }
    k.blob(0, 0.875, 0, 0.07, 0.025, 0.07, 0xff8a30, 1, 0.1)
  })
  ladder(m, [0.55, 0, 0.62], [0.08, 0.78, 0.12])
  pile(m, 1.12, 0.72, 0.5, 0.62, 9)
  hut(m, 1.05, -1.0, -0.7)
  firewood(m, -0.55, 0, -1.55, 1.5, 0.52, 0.34, 7)
  firewood(m, -1.45, 0, -0.6, 0.9, 0.42, 0.34, 9)
  pitchpot(m, -1.2, 0.9)
  barrel(m, -0.75, 0, 1.35, 0.95, 0x3b2a1e)
  barrel(m, -0.45, 0, 1.5, 0.9, 0x3b2a1e)
  m.box(-0.75, 0.47, 1.35, 0.12, 0.01, 0.12, 0x0e0b09)
  m.finish(k => {
    implement(k, 'rake', [0.3, 0.02, 1.15], [0.62, 0.05, 1.55])
    implement(k, 'shovel', [1.55, 0, 0.05], [1.45, 0.72, -0.2])
    basket(k, 0.2, 0, 1.45, 0.95)
    rubble(k, 0.2, 0.18, 1.45, 0.08, 0.08, 6, 0x1c1916, 5)
    rubble(k, 0.75, 0.01, 0.15, 0.4, 0.3, 12, 0x221d19, 7)
    if (ornate) {
      sack(k, 1.58, 0, -0.5, 0.85, { tone: 0x5b5650 })
      for (let i = 0; i < 3; i++)
        log(k, [-1.6, 0.04 + i * 0.07, 0.3 + i * 0.02], [-0.95, 0.05 + i * 0.07, 0.45], 0.045, i + 20, 6)
    }
  })
}

// ---------------------------------------------------------------- smelter

/** Leather between two boards, the upper one hinged at the nozzle. */
function bellows(k: Kit, len: number, wide: number, open: number) {
  const tip = 0.05
  const outline = (y: number, l: number): Vec[] => [
    [0, y, -tip],
    [-l * 0.2, y, -wide * 0.5],
    [-l, y, -wide * 0.42],
    [-l, y, wide * 0.42],
    [-l * 0.2, y, wide * 0.5],
    [0, y, tip],
  ]
  k.face(outline(0, len).reverse(), tint(Oak, 0.9), Skin.Board)
  k.face(outline(0.03, len), tint(Oak, 1.05), Skin.Board)
  const lo = outline(-open, len * 0.98)
  for (let i = 0; i < lo.length; i++) {
    const a = lo[i],
      b = lo[(i + 1) % lo.length]
    if (i === lo.length - 1) continue
    k.quad(a, b, [b[0], -0.01, b[2]], [a[0], -0.01, a[2]], leather, Skin.Fabric, [0.7, 0.7, 1, 1])
  }
  for (const t of [0.35, 0.7]) k.box(-len * t, 0.045, 0, 0.04, 0.02, wide * 0.9, iron)
  k.beam([-len - 0.25, 0.18, 0], [-len + 0.02, 0.05, 0], 0.05, Wood)
}
function smelter(m: HouseKit, ornate: boolean, side: number) {
  floor(m, 0, 0, 1.95, 1.7, 0x6b5a48, 13, 0x7e6c4f)
  const fx = -0.45,
    fz = -0.35
  // The furnace: a shaft of rough stone, clay daubed into the joints,
  // banded with iron where the heat would burst it.
  const r = new Random(21)
  const courses = 8
  for (let j = 0; j < courses; j++) {
    const w = 1.14 - j * 0.065
    for (let i = 0; i < 4; i++)
      m.at(fx, 0, fz, (i * tau) / 4 + (j % 2) * 0.0, () => {
        for (let q = 0; q < 3; q++)
          hewn(
            m,
            (q - 1) * (w / 3) + (j % 2 ? 0.05 : -0.05),
            j * 0.22 - 0.12,
            w / 2 - 0.09,
            w / 3 + 0.02,
            0.22,
            0.2,
            r.n(-0.03, 0.03),
            j > 4 ? r.pick([0x8a6650, 0x7b5d4a, 0x94705a]) : r.pick([0x8f8376, 0x7f756c, 0x9a8d7e]),
            i * 31 + j * 7 + q
          )
      })
  }
  m.at(fx, 0, fz, tau / 8, () => m.cylinder(0, -0.1, 0, 0.62, 0.36, 1.74, 0x5a4a3e, 4, Skin.Rock, 0.7))
  for (const y of [0.98, 1.42]) {
    const w = 1.14 - ((y + 0.12) / 0.22) * 0.065 + 0.03
    m.box(fx, y, fz, w, 0.05, w, iron)
  }
  m.box(fx, 1.66, fz, 0.7, 0.08, 0.7, 0x6d5444, Skin.Stone)
  // A brick stack carries the fumes over the roof.
  for (let i = 0; i < 5; i++)
    m.box(
      fx,
      1.78 + i * 0.2,
      fz,
      0.38 - i * 0.012,
      0.2,
      0.38 - i * 0.012,
      tint(0xa8573a, 0.92 + 0.04 * i),
      Skin.Stone,
      0.85
    )
  m.box(fx, 2.78, fz, 0.44, 0.08, 0.44, 0x8a4a33, Skin.Stone)
  m.box(fx, 2.825, fz, 0.24, 0.012, 0.24, soot)
  m.fume(fx, 2.83, fz, 1.15)
  // Tap arch at the front, the runnel and a cake of bloom cooling in sand.
  m.at(fx, 0, fz + 0.5, 0, () => {
    m.box(0, 0.26, 0.02, 0.36, 0.42, 0.04, 0x1a1311)
    for (let i = 0; i < 5; i++) {
      const a = (i * Math.PI) / 4
      hewn(m, Math.cos(a) * 0.2, 0.32 + Math.sin(a) * 0.2, 0.05, 0.1, 0.09, 0.1, -a, 0x6f655d, 80 + i)
    }
    m.box(0, 0.06, 0.32, 0.12, 0.05, 0.6, 0x2b2422)
    m.box(0, 0.025, 0.72, 0.6, 0.04, 0.42, 0xb7a17a, Skin.Rock)
    for (let i = 0; i < 3; i++) m.box(-0.18 + i * 0.18, 0.05, 0.74, 0.12, 0.02, 0.26, 0x241d1a)
  })
  m.motor(fx, 0, fz + 0.5, 'glow', k => {
    k.box(0, 0.2, 0.045, 0.22, 0.24, 0.02, 0xffa53a)
    k.box(0, 0.12, 0.05, 0.16, 0.08, 0.02, 0xfff0a0)
    k.box(0, 0.088, 0.32, 0.07, 0.012, 0.55, 0xff6a1e)
    k.box(0, 0.075, 0.74, 0.1, 0.01, 0.2, 0xd04010)
  })
  m.fire(fx, 0.35, fz + 0.7)
  // Bellows under a lean-to: the lever and its stone rock them in turn.
  lean(m, [1.45, 1.15, 0.75], [1.45, 1.15, -1.25], [0.15, 1.75, -1.25], [0.15, 1.75, 0.75], 0x7a6a5a, Skin.Slate)
  for (const z of [0.7, -1.2]) post(m, 1.38, z, 1.15)
  m.box(1.38, 1.1, -0.25, 0.12, 0.12, 2.05, Dark)
  m.box(0.95, 0.3, -0.35, 0.9, 0.06, 0.62, tint(Oak, 0.85), Skin.Board)
  for (const [x, z] of [
    [0.55, -0.6],
    [1.32, -0.6],
    [0.55, -0.1],
    [1.32, -0.1],
  ])
    m.box(x, 0.13, z, 0.07, 0.28, 0.07, Wood)
  m.cylinder(0.12, 0.38, -0.35, 0.035, 0.03, 0.08, iron, 6)
  m.beam([0.0, 0.36, -0.35], [0.3, 0.38, -0.35], 0.05, iron, 0.05, Skin.Plain)
  m.at(0.32, 0.33, -0.35, Math.PI, () => {
    m.box(-0.55, 0, 0, 1.1, 0.04, 0.5, tint(Oak, 0.8), Skin.Board)
  })
  m.motor(0.32, 0.37, -0.35, 'rock', k => k.at(0, 0, 0, Math.PI, () => bellows(k, 1.0, 0.5, 0.2)), {
    axis: 2,
    rate: 2.1,
    reach: 0.12,
  })
  // Ore waiting, slag thrown out, bars ready for the market.
  m.finish(k => {
    rubble(k, -1.25, 0.02, 0.85, 0.42, 0.34, 26, 0x8e5a3e, 4)
    rubble(k, -1.3, 0.12, 0.85, 0.2, 0.16, 8, 0x6f7f63, 8)
    rubble(k, 1.2, 0.02, -1.45, 0.38, 0.3, 22, 0x2f2b30, 6)
    rubble(k, 1.25, 0.15, -1.45, 0.15, 0.12, 6, 0x5a3626, 9)
    basket(k, 0.3, 0, 0.75, 0.95)
    rubble(k, 0.3, 0.2, 0.75, 0.09, 0.09, 6, 0x1c1916, 5)
    implement(k, 'shovel', [-1.6, 0.01, 0.2], [-1.25, 0.04, 0.55])
    k.beam([0.1, 0.02, 0.6], [0.38, 0.5, 0.5], 0.018, iron, 0.018, Skin.Plain)
    k.beam([0.14, 0.02, 0.62], [0.4, 0.49, 0.55], 0.018, iron, 0.018, Skin.Plain)
    if (ornate) sack(k, -1.55, 0, -0.55, 0.85, { tone: 0x5b5650 })
  })
  // Bars on a pallet: iron and the warmer copper.
  rough(() => m.box(1.05, 0.05, 1.05, 0.62, 0.08, 0.42, tint(Oak, 0.8), Skin.Board))
  for (let j = 0; j < 3; j++)
    for (let i = 0; i < 4 - j; i++)
      m.at(1.05 + (i - (3 - j) / 2) * 0.13, 0.12 + j * 0.055, 1.05, j % 2 ? Math.PI / 2 : 0, () =>
        m.box(0, 0, 0, 0.1, 0.05, 0.34, j === 2 ? 0xb8673e : 0x5a5d61, Skin.Plain)
      )
  barrel(m, 1.55, 0, 0.35, 0.95)
  bucket(m, -0.05, 0, 0.95, 1)
  void side
}

// ---------------------------------------------------------------- armoury

function halberd(m: Kit, foot: Vec, head: Vec) {
  m.tube(foot, head, 0.016, 0.014, 0x7a5634, Skin.Wood, 6)
  const d = [head[0] - foot[0], head[1] - foot[1], head[2] - foot[2]]
  const l = Math.hypot(...d)
  const u: Vec = [d[0] / l, d[1] / l, d[2] / l]
  const at = (t: number): Vec => [head[0] - u[0] * t, head[1] - u[1] * t, head[2] - u[2] * t]
  m.tube(
    at(0),
    [head[0] + u[0] * 0.16, head[1] + u[1] * 0.16, head[2] + u[2] * 0.16],
    0.012,
    0.002,
    steel,
    Skin.Plain,
    4
  )
  const p = at(0.08)
  m.face(
    [
      [p[0], p[1] + 0.06, p[2]],
      [p[0] + 0.15, p[1] + 0.1, p[2]],
      [p[0] + 0.17, p[1] - 0.06, p[2]],
      [p[0], p[1] - 0.06, p[2]],
    ],
    steel
  )
  m.face(
    [
      [p[0], p[1] + 0.03, p[2]],
      [p[0], p[1] - 0.04, p[2]],
      [p[0] - 0.1, p[1] - 0.06, p[2]],
    ],
    steel
  )
}
function sword(m: Kit, x: number, y: number, z: number, yaw: number) {
  m.at(x, y, z, yaw, () => {
    m.box(0, 0.25, 0, 0.035, 0.5, 0.008, 0xb7babd)
    m.tri([-0.0175, 0.5, 0], [0.0175, 0.5, 0], [0, 0.56, 0], 0xb7babd)
    m.box(0, -0.005, 0, 0.16, 0.022, 0.025, iron)
    m.box(0, -0.07, 0, 0.026, 0.12, 0.026, leather)
    m.blob(0, -0.14, 0, 0.022, 0.022, 0.022, Gold)
  })
}
function crossbow(m: Kit, x: number, y: number, z: number) {
  m.at(x, y, z, 0, () => {
    m.box(0, -0.18, 0, 0.04, 0.42, 0.035, 0x7a5634, Skin.Wood)
    limb(
      m,
      [
        { p: [-0.22, -0.02, 0.02], r: 0.008 },
        { p: [0, 0.04, 0.03], r: 0.014 },
        { p: [0.22, -0.02, 0.02], r: 0.008 },
      ],
      5,
      0x5f6266
    )
    m.tube([-0.22, -0.02, 0.025], [0.0, -0.16, 0.03], 0.003, 0.003, 0xe0d0b0, Skin.Plain, 3)
    m.tube([0.22, -0.02, 0.025], [0.0, -0.16, 0.03], 0.003, 0.003, 0xe0d0b0, Skin.Plain, 3)
    m.tube([-0.04, 0.05, 0.03], [0.04, 0.05, 0.03], 0.006, 0.006, iron, Skin.Plain, 4)
  })
}
/** The board over the door: crossed swords on the house colour. */
function sign(m: Kit, x: number, y: number, z: number, side: number) {
  m.at(x, y, z, 0, () => {
    m.box(0, 0.3, 0.02, 0.05, 0.05, 0.62, iron)
    m.beam([0, 0.08, 0.02], [0, 0.3, 0.3], 0.025, iron, 0.025, Skin.Plain)
    m.at(0, 0, 0.5, Math.PI / 2, () => {
      for (const s of [-1, 1]) m.tube([s * 0.14, 0.28, 0], [s * 0.12, 0.15, 0], 0.006, 0.006, iron, Skin.Plain, 4)
      m.box(0, 0, 0, 0.44, 0.32, 0.035, tint(Wood, 1.1), Skin.Board)
      m.box(0, 0, 0.022, 0.4, 0.28, 0.01, banner(side))
      for (const s of [-1, 1])
        m.at(0, 0, 0.03, s * 0.7, () => {
          m.box(0, 0.02, 0, 0.025, 0.24, 0.005, 0xd8dadc)
          m.box(0, -0.1, 0, 0.08, 0.015, 0.006, Gold)
          m.box(0, -0.125, 0, 0.016, 0.05, 0.006, 0x5a3a24)
        })
      m.box(0, 0, -0.022, 0.4, 0.28, 0.01, banner(side))
    })
  })
}
function armoury(m: HouseKit, ornate: boolean, side: number) {
  floor(m, 0, 0.35, 1.95, 1.55, 0x8a7a62, 17, 0x7e6c4f)
  const w = 2.7,
    d = 1.95,
    h = 1.55
  // Coursed rubble below, a dark slate roof and a great stack at the back.
  m.box(0, 0.02, 0, w + 0.12, 0.72, d + 0.12, 0x847a6f, Skin.Stone, 0.5)
  const r = new Random(5)
  for (let j = 0; j < 4; j++)
    m.at(0, 0, 0, 0, () => {
      for (const side of [-1, 1])
        m.box(
          side * (w / 2),
          0.38 + j * 0.3,
          0,
          0.12,
          0.3,
          d,
          r.pick([0xa59886, 0x9a8e7f, 0xb0a28f]),
          Skin.Stone,
          0.85
        )
    })
  m.box(0, 0.98, -d / 2, w, 1.2, 0.12, 0xa49784, Skin.Stone, 0.8)
  for (const s of [-1, 1]) m.box(s * (w / 2 - 0.35), 0.98, d / 2, 0.7, 1.2, 0.12, 0xa49784, Skin.Stone, 0.8)
  m.box(0, h - 0.06, d / 2 + 0.02, w + 0.1, 0.14, 0.16, Dark, Skin.Wood)
  m.box(0, 0.4, d / 2 - 0.02, w - 1.4, 0.04, 0.1, 0x6a6058)
  roof(m, 0, h, 0, w + 0.2, d + 0.2, 1.3, 0x4d5766, Skin.Slate, 0xc4b394)
  for (const s of [-1, 1])
    m.at(s * (w / 2 - 0.35), 0, d / 2 + 0.06, 0, () => {
      for (let i = 0; i < 4; i++)
        m.box(
          s * (0.33 - (i % 2) * 0.05),
          0.5 + i * 0.27,
          0,
          0.16 + (i % 2) * 0.1,
          0.25,
          0.04,
          0xd9cfbb,
          Skin.Plaster
        )
    })
  windowBox(m, -1.0, 1.0, d / 2 + 0.05, 0.36, 0.42, 0x4b5a4a)
  chimney(m, -0.75, 1.0, -0.7, 2.25, false)
  m.fume(-0.75, 3.25, -0.7, 1.1)
  // The open workshop: hearth glowing at the back, anvil at the door.
  m.box(0, 0.42, 0, w - 0.2, 0.02, d - 0.2, 0x4a3e34, Skin.Rock)
  m.box(-0.45, 0.62, -0.62, 0.7, 0.42, 0.5, 0x7b716a, Skin.Stone)
  m.box(-0.45, 0.85, -0.62, 0.72, 0.04, 0.52, 0x37302c)
  m.cylinder(-0.45, 1.05, -0.7, 0.36, 0.12, 0.6, 0x5a524c, 4, Skin.Stone)
  m.motor(-0.45, 0.88, -0.6, 'glow', k => {
    k.blob(0, 0, 0, 0.2, 0.04, 0.14, 0xff6a1e, 1, 0.2)
    k.blob(0.04, 0.02, 0.02, 0.1, 0.03, 0.07, 0xffc060, 1, 0.2)
  })
  m.fire(-0.45, 1.0, -0.4)
  log(m, [0.35, 0.4, -0.05], [0.35, 0.75, -0.05], 0.16, 6, 10)
  m.box(0.35, 0.78, -0.05, 0.3, 0.07, 0.15, iron)
  m.box(0.35, 0.84, -0.05, 0.38, 0.08, 0.13, 0x5a5c5f)
  // Racks: halberds left, swords and crossbows right.
  m.at(-1.55, 0, 0.3, 0, () => {
    for (const z of [-0.6, 0.55]) m.box(0, 0.6, z, 0.08, 1.2, 0.08, Wood)
    m.box(0, 1.1, 0, 0.1, 0.06, 1.25, Oak)
    m.box(0, 0.25, 0, 0.12, 0.08, 1.25, Oak)
    for (let i = 0; i < 4; i++) halberd(m, [-0.06, 0.2, -0.45 + i * 0.3], [0.08, 1.75, -0.45 + i * 0.3 + 0.04])
  })
  m.at(1.5, 0, 0.4, 0, () => {
    rough(() => m.box(0, 0.32, 0, 0.3, 0.12, 0.9, tint(Oak, 0.9), Skin.Board))
    for (const z of [-0.38, 0.38]) m.box(0, 0.14, z, 0.26, 0.28, 0.06, Wood)
    for (let i = 0; i < 5; i++) sword(m, 0, 0.42, -0.32 + i * 0.16, Math.PI / 2)
  })
  m.at(w / 2 + 0.07, 0, -0.35, Math.PI / 2, () => {
    m.box(0, 1.25, 0, 0.9, 0.06, 0.06, Oak)
    for (let i = 0; i < 2; i++) crossbow(m, -0.25 + i * 0.5, 1.18, 0.06)
  })
  // The grindstone turns in its trough.
  m.at(1.1, 0, 1.45, 0.3, () => {
    for (const s of [-1, 1]) {
      m.box(s * 0.16, 0.25, 0, 0.06, 0.5, 0.06, Wood)
      m.beam([s * 0.16, 0, 0.25], [s * 0.16, 0.45, 0], 0.04, Wood)
    }
    m.box(0, 0.1, 0, 0.3, 0.16, 0.3, tint(Oak, 0.8), Skin.Board)
    m.box(0, 0.185, 0, 0.24, 0.01, 0.24, 0x4a6670)
    m.tube([0.25, 0.42, 0], [0.32, 0.42, 0], 0.012, 0.012, iron, Skin.Plain, 4)
  })
  m.motor(
    1.1,
    0.42,
    1.45,
    'spin',
    k => {
      k.at(0, 0, 0, 0.3, () => {
        k.tube([-0.24, 0, 0], [0.26, 0, 0], 0.018, 0.018, iron, Skin.Plain, 5)
        k.tube([-0.06, 0, 0], [0.06, 0, 0], 0.26, 0.26, 0xb2a790, Skin.Rock, 14)
        k.beam([0.25, 0, 0], [0.25, 0.14, 0], 0.025, iron, 0.025, Skin.Plain)
        k.beam([0.25, 0.14, 0], [0.33, 0.14, 0], 0.025, Wood)
      })
    },
    { axis: 0, rate: -3 }
  )
  door(m, 0.95, 0.4, d / 2 + 0.05, 0.5, 0.95, 0x5c4630)
  sign(m, 0.62, 1.15, d / 2 + 0.1, side)
  lantern(m, -0.6, 1.25, d / 2 + 0.18)
  m.finish(k => {
    bucket(k, -0.15, 0, 1.4, 1.1)
    rough(() => {
      k.box(-0.7, 0.18, 1.35, 0.72, 0.36, 0.3, tint(Oak, 0.8), Skin.Board, 0.7)
      k.box(-0.7, 0.33, 1.35, 0.66, 0.01, 0.24, 0x3c5a62)
    })
    for (let i = 0; i < 3; i++)
      k.beam([-1.05 + i * 0.06, 0.37, 1.22], [-0.95 + i * 0.06, 0.55, 1.5], 0.016, iron, 0.016, Skin.Plain)
    implement(k, 'hammer', [0.3, 0.86, 0.1], [0.55, 0.87, 0.05])
    if (ornate) {
      crate(k, -1.2, 0, 1.45, 0.8)
      barrel(k, 1.62, 0, -0.85, 0.9)
    }
  })
}

// ------------------------------------------------------------------ drill

function dummy(m: Kit, x: number, z: number, yaw: number, seed: number) {
  const r = new Random(seed)
  m.at(x, 0, z, yaw, () => {
    m.beam([0, -0.1, 0], [0, 1.05, 0], 0.07, Wood)
    m.beam([-0.36, 0.78, 0], [0.36, 0.8, 0], 0.05, Wood)
    // Straw bound with rope over the post.
    const rows: [number, number][] = [
      [0.1, 0.38],
      [0.16, 0.45],
      [0.18, 0.6],
      [0.17, 0.76],
      [0.13, 0.86],
      [0.05, 0.9],
    ]
    const straw = paint(0xcfa654)
    const { points, index } = weave(
      rows.map(([rr, y]) =>
        Array.from({ length: 10 }, (_, i): Vec => [
          Math.sin((i * tau) / 10) * rr * (1 + 0.1 * Math.sin(i * 3 + seed)),
          y,
          Math.cos((i * tau) / 10) * rr * 0.8,
        ])
      )
    )
    m.patch(
      points,
      index,
      points.map((p, i) => scaled(straw, 0.75 + 0.3 * noise3(p, 9, seed) + 0.05 * (i % 3))),
      Skin.Straw,
      0.3
    )
    for (const y of [0.5, 0.7]) m.cylinder(0, y, 0, 0.18, 0.18, 0.025, 0x8a6e45, 10)
    m.blob(0, 1.0, 0, 0.11, 0.12, 0.1, 0xb9a173, 0.8, 0.12, Skin.Fabric)
    m.cylinder(0, 1.06, 0, 0.12, 0.08, 0.08, 0x7d8085, 10)
    m.cylinder(0, 1.05, 0, 0.17, 0.17, 0.012, 0x7d8085, 12)
    m.at(0, 0.6, 0.15, r.n(-0.2, 0.2), () => {
      m.box(0, 0, 0, 0.3, 0.36, 0.03, banner(seed % 2), Skin.Board)
      m.box(0, 0, 0.018, 0.04, 0.3, 0.01, 0xe8d8b0)
    })
  })
}
function butt(m: Kit, x: number, z: number, yaw: number) {
  m.at(x, 0, z, yaw, () => {
    for (const s of [-1, 1]) m.beam([s * 0.3, -0.05, 0.1], [s * 0.18, 0.95, -0.02], 0.05, Wood)
    m.beam([0, -0.05, -0.45], [0, 0.9, -0.05], 0.05, Wood)
    m.at(0, 0.6, 0, 0, () => {
      m.cylinder(0, 0, -0.06, 0.34, 0.34, 0.14, 0xc9a45a, 16, Skin.Straw)
      const rings = [
        [0.34, 0xf0e6cc],
        [0.26, 0x3b3530],
        [0.18, 0xf0e6cc],
        [0.1, 0xb8322a],
        [0.04, 0xe8b440],
      ] as const
      m.at(0, 0, 0.081, Math.PI / 2, () => void 0)
      rings.forEach(([rr, c], i) => {
        const pts: Vec[] = Array.from({ length: 16 }, (_, j) => {
          const a = (j * tau) / 16
          return [Math.cos(a) * rr, Math.sin(a) * rr, 0.082 + i * 0.002]
        })
        m.face(pts, c, Skin.Fabric)
      })
    })
    m.at(0, 0.6, 0, -Math.PI / 2, () =>
      m.cylinder(0, -0.08, 0, 0.345, 0.345, 0.16, 0xb59048, 16, Skin.Straw, 0.8, false)
    )
    for (const [ax, ay] of [
      [0.05, 0.08],
      [-0.12, -0.04],
      [0.14, -0.12],
    ])
      m.tube([ax, 0.6 + ay, 0.08], [ax + 0.02, 0.6 + ay + 0.01, 0.38], 0.005, 0.005, 0x8a6a48, Skin.Plain, 3)
  })
}
function quintain(m: Kit, x: number, z: number, yaw: number) {
  m.at(x, 0, z, yaw, () => {
    m.beam([0, -0.1, 0], [0, 1.35, 0], 0.09, Wood)
    m.cylinder(0, 1.33, 0, 0.06, 0.06, 0.08, iron, 8)
    m.beam([-0.65, 1.4, 0], [0.55, 1.4, 0], 0.06, Oak)
    m.at(-0.62, 1.15, 0, 0, () => {
      const pts: Vec[] = [
        [-0.16, 0.16, 0.04],
        [0.16, 0.16, 0.04],
        [0.16, -0.02, 0.04],
        [0, -0.2, 0.04],
        [-0.16, -0.02, 0.04],
      ]
      m.face(pts, 0xd9c39a, Skin.Board)
      m.face(pts.map((p): Vec => [p[0], p[1], 0.01]).reverse(), tint(Oak, 0.8), Skin.Board)
      m.box(0, 0.02, 0.05, 0.3, 0.06, 0.01, 0xa0262c)
      m.box(0, 0.24, 0.02, 0.03, 0.12, 0.03, Wood)
    })
    rope(m, [0.52, 1.38, 0], [0.5, 1.0, 0], 0.01)
    m.blob(0.5, 0.88, 0, 0.11, 0.15, 0.1, 0xa8916a, 0.8, 0.15, Skin.Fabric)
  })
}
function drill(m: HouseKit, ornate: boolean, side: number) {
  floor(m, 0, 0, 2.15, 1.95, 0xd8ac6a, 19, 0xa88a58, 0.07)
  const r = new Random(3)
  // A fence of split rails with the gate open towards the road.
  const ring: Vec[] = Array.from({ length: 12 }, (_, i) => {
    const a = (i * tau) / 12 + tau / 24
    return [Math.sin(a) * 2.15, 0, Math.cos(a) * 1.95]
  })
  for (let i = 0; i < 12; i++) if (i !== 0 && i !== 11) fence(m, ring[i], ring[(i + 1) % 12], 0.55)
  for (const s of [-1, 1]) m.beam([s * 0.55, -0.1, 1.9], [s * 0.55, 0.85, 1.9], 0.07, Wood)
  m.beam([-0.6, 0.82, 1.9], [0.6, 0.82, 1.9], 0.06, Oak)
  dummy(m, -1.1, -0.35, 0.3, 1)
  dummy(m, -0.45, -1.0, -0.1, 2)
  butt(m, 0.65, -1.35, 0.15)
  butt(m, 1.35, -0.85, -0.45)
  quintain(m, 0.55, 0.35, 0.6)
  // The weapon rack under a small roof, a bench and the water butt.
  m.at(-1.45, 0, 0.75, 1.15, () => {
    for (const s of [-1, 1]) m.box(s * 0.4, 0.55, 0, 0.07, 1.1, 0.07, Wood)
    m.box(0, 0.95, 0, 0.92, 0.05, 0.08, Oak)
    m.box(0, 0.2, 0.05, 0.92, 0.05, 0.14, Oak)
    for (let i = 0; i < 5; i++) {
      const x = -0.32 + i * 0.16
      m.tube([x, 0.2, 0.08], [x + 0.02, 1.55, -0.02], 0.014, 0.012, 0x8a6440, Skin.Wood, 5)
      if (i % 2) m.tube([x + 0.02, 1.55, -0.02], [x + 0.025, 1.7, -0.03], 0.012, 0.001, steel, Skin.Plain, 4)
      else m.box(x, 0.65, 0.12, 0.04, 0.55, 0.02, 0xa27b52)
    }
    lean(m, [-0.55, 1.18, 0.35], [0.55, 1.18, 0.35], [0.55, 1.42, -0.15], [-0.55, 1.42, -0.15], 0x8a5a3a, Skin.Board)
  })
  m.at(1.25, 0, 0.75, -0.9, () => {
    log(m, [-0.45, 0.22, 0], [0.45, 0.22, 0], 0.07, 5, 8)
    for (const s of [-1, 1]) log(m, [s * 0.32, 0, 0], [s * 0.32, 0.18, 0], 0.07, 6 + s, 7)
  })
  barrel(m, 1.7, 0, 0.15, 1)
  m.finish(k => {
    // Hoof and foot prints in the sand, a shield left on the bench.
    for (let i = 0; i < 26; i++) {
      const a = r.n(0, tau),
        l = r.n(0.3, 1.6)
      k.blob(Math.sin(a) * l, 0.035, Math.cos(a) * l * 0.85, 0.05, 0.008, 0.035, 0xa8935f, 1, 0.1)
    }
    k.at(1.25, 0.32, 0.75, -0.9, () => k.box(0.15, 0.02, 0, 0.32, 0.03, 0.26, banner(side), Skin.Board))
    bucket(k, 1.55, 0, 0.55, 0.9)
    if (ornate)
      for (let i = 0; i < 3; i++)
        k.tube([-0.2 + i * 0.1, 0.02, 1.2], [0.4 + i * 0.1, 0.03, 1.0], 0.012, 0.012, 0x8a6440, Skin.Wood, 4)
  })
}

// ----------------------------------------------------------------- powder

/** A horseshoe of earth thrown up around the dangerous house. */
function bank(m: Kit, r: number, h: number, seed: number) {
  const n = 22,
    a0 = 0.9,
    a1 = tau - 0.9
  const rows = Array.from({ length: n + 1 }, (_, i) => {
    const a = a0 + ((a1 - a0) * i) / n
    const end = Math.min(1, Math.min(i, n - i) / 3)
    const hh = h * (0.35 + 0.65 * Math.sqrt(end)) * (0.92 + 0.15 * noise3([a, 0, seed], 2, seed))
    return [-0.55, -0.3, 0, 0.3, 0.55].map((o, j): Vec => {
      const y = [-0.15, hh * 0.65, hh, hh * 0.7, -0.15][j]
      return [Math.sin(a) * (r + o), y, Math.cos(a) * (r + o) * 0.92]
    })
  })
  const turf = paint(0x6c7d3c),
    earth = paint(0x7a6446)
  const points = rows.flat(),
    index: number[] = []
  for (let i = 0; i < n; i++)
    for (let j = 0; j < 4; j++) {
      const p = i * 5 + j
      index.push(p, p + 5, p + 6, p, p + 6, p + 1)
    }
  m.patch(
    points,
    index,
    points.map((p, i) =>
      scaled(
        blend(turf, earth, clamp(noise3(p, 2.4, seed) * 1.4 - 0.55) + (i % 5 === 2 ? 0.1 : 0)),
        0.8 + 0.25 * noise3(p, 7, seed)
      )
    ),
    Skin.Rock,
    0.3
  )
}
function keg(m: Kit, x: number, y: number, z: number, lying: boolean) {
  m.thing('barrel', () => {
    if (!lying) return barrel(m, x, y, z, 0.55, 0x5a3f2a)
    m.at(x, y + 0.14, z, 0, () => {
      m.at(0, 0, 0, 0, () => {
        m.tube([-0.14, 0, 0], [0.14, 0, 0], 0.12, 0.12, 0x5e4430, Skin.Wood, 10)
        for (const t of [-0.1, 0.1]) m.tube([t - 0.012, 0, 0], [t + 0.012, 0, 0], 0.128, 0.128, Metal, Skin.Plain, 10)
        m.tube([-0.145, 0, 0], [-0.14, 0, 0], 0.11, 0.11, 0x2a1d14, Skin.Plain, 10)
      })
    })
  })
}
function powder(m: HouseKit, ornate: boolean) {
  floor(m, 0, 0.2, 1.7, 1.45, 0x8a7d62, 23, 0x7a7048)
  bank(m, 1.55, 0.75, 5)
  // A light shed: thin posts, boards only half way, a roof that would fly.
  const x0 = -0.95,
    x1 = 0.75,
    z0 = -0.75,
    z1 = 0.45,
    eave = 1.25
  for (const [x, z] of [
    [x0, z0],
    [x1, z0],
    [x0, z1],
    [x1, z1],
    [(x0 + x1) / 2, z0],
  ])
    post(m, x, z, eave, 0.09)
  for (const z of [z0, z1]) m.box((x0 + x1) / 2, eave - 0.03, z, x1 - x0 + 0.12, 0.09, 0.1, Wood)
  m.box((x0 + x1) / 2, 0.42, z0, x1 - x0, 0.72, 0.04, tint(0xa98258, 0.9), Skin.Board, 0.75)
  m.box(x0, 0.42, (z0 + z1) / 2, 0.04, 0.72, z1 - z0, tint(0xa98258, 0.86), Skin.Board, 0.75)
  roof(m, (x0 + x1) / 2, eave, (z0 + z1) / 2, x1 - x0 + 0.3, z1 - z0 + 0.36, 0.55, 0x9a7650, Skin.Board, 0x9a7650)
  // The stamp battery: a heavy frame, the trough and four stamps.
  const sx = -0.25,
    sz = -0.2
  for (const s of [-1, 1]) m.box(sx + s * 0.42, 0.72, sz, 0.12, 1.4, 0.14, tint(Oak, 0.8))
  m.box(sx, 1.25, sz, 0.98, 0.1, 0.14, tint(Oak, 0.8))
  m.box(sx, 0.95, sz + 0.02, 0.98, 0.08, 0.1, tint(Oak, 0.8))
  m.box(sx, 0.14, sz, 0.98, 0.3, 0.38, tint(Oak, 0.7), Skin.Wood, 0.6)
  for (let i = 0; i < 4; i++) m.box(sx - 0.3 + i * 0.2, 0.3, sz, 0.13, 0.03, 0.18, 0x1e1a18)
  for (let pair = 0; pair < 2; pair++)
    m.motor(
      sx,
      0.33,
      sz,
      'lift',
      k => {
        for (const i of [pair, pair + 2]) {
          const x = -0.3 + i * 0.2
          k.box(x, 0.5, 0, 0.09, 1.0, 0.09, tint(Oak, 0.95), Skin.Wood)
          k.box(x, 0.04, 0, 0.11, 0.08, 0.11, iron)
          k.box(x, 0.68, -0.07, 0.05, 0.05, 0.08, Oak)
        }
      },
      { rate: 0.9, reach: 0.12, phase: pair * 0.5 }
    )
  // Camshaft and the hand wheel that drives it.
  m.motor(
    sx,
    0.96,
    sz - 0.16,
    'spin',
    k => {
      k.tube([-0.55, 0, 0], [0.75, 0, 0], 0.05, 0.05, tint(Oak, 0.9), Skin.Wood, 8)
      for (let i = 0; i < 4; i++) {
        const a = i * Math.PI * 0.5
        k.beam([-0.3 + i * 0.2, 0, 0], [-0.3 + i * 0.2, Math.sin(a) * 0.1, Math.cos(a) * 0.1], 0.03, Oak)
      }
      k.at(0.72, 0, 0, Math.PI / 2, () => {
        for (let i = 0; i < 8; i++) {
          const a = (i * tau) / 8
          k.beam([0, 0, 0], [Math.sin(a) * 0.36, Math.cos(a) * 0.36, 0], 0.03, Wood)
        }
        for (let i = 0; i < 16; i++) {
          const a = (i * tau) / 16,
            b = ((i + 1) * tau) / 16
          k.beam([Math.sin(a) * 0.36, Math.cos(a) * 0.36, 0], [Math.sin(b) * 0.36, Math.cos(b) * 0.36, 0], 0.04, Oak)
        }
        k.beam([0.36, 0, 0], [0.36, 0, 0.12], 0.025, Wood)
      })
    },
    { axis: 0, rate: 1.8 }
  )
  for (const s of [-1, 1]) m.box(sx + 0.47 + (s > 0 ? 0 : -0.02), 0.5, sz - 0.16 + s * 0.06, 0.06, 0.95, 0.06, Wood)
  // Kegs under a little cover, out of the sun and the sparks.
  const kx = 1.05,
    kz = 0.95
  // One shelter: it settles on the ground, or is left out, as a whole.
  m.thing('shelter', () => {
    for (const [x, z] of [
      [kx - 0.38, kz - 0.25],
      [kx + 0.38, kz - 0.25],
      [kx - 0.38, kz + 0.25],
      [kx + 0.38, kz + 0.25],
    ])
      post(m, x, z, 0.8, 0.06)
    lean(
      m,
      [kx - 0.5, 0.78, kz + 0.38],
      [kx + 0.5, 0.78, kz + 0.38],
      [kx + 0.5, 0.95, kz - 0.38],
      [kx - 0.5, 0.95, kz - 0.38],
      0x8a5a3a,
      Skin.Board
    )
    for (let i = 0; i < 3; i++) keg(m, kx - 0.2 + i * 0.2, 0, kz, i === 1)
    keg(m, kx, 0.27, kz, true)
    keg(m, kx - 0.1, 0, kz + 0.2, false)
  })
  // Water stands ready against fire.
  barrel(m, -1.35, 0, 0.65, 0.95)
  bucket(m, -1.1, 0, 0.95, 1)
  m.finish(k => {
    k.at(1.0, 0, -0.15, 0.4, () => {
      k.cylinder(0, 0.3, 0, 0.2, 0.2, 0.06, 0xa27b52, 14)
      k.cylinder(0, 0.33, 0, 0.18, 0.18, 0.005, 0x6a6058, 14)
    })
    sack(k, 0.3, 0, 0.88, 0.75, { tone: 0xe6e0d2 })
    sack(k, 0.04, 0, 0.98, 0.7, { tone: 0x3a3530 })
    if (ornate) basket(k, -1.25, 0, -0.1, 0.9)
  })
}

export const crafts: Kind[] = ['mason', 'kiln', 'smelter', 'armoury', 'drill', 'powder']
const builders: Partial<Record<Kind, (m: HouseKit, ornate: boolean, side: number) => void>> = {
  mason,
  kiln,
  smelter,
  armoury,
  drill,
  powder,
}
export function craft(m: HouseKit, kind: Kind, side: number, ornate: boolean) {
  builders[kind]?.(m, ornate, side)
}
