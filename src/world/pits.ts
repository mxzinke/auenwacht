import { HouseKit, lantern, wheel } from './details'
import { type Kit, type Vec } from './kit'
import { Skin } from './materials'
import { Metal, Oak, Wood, tint } from './palette'
import { basket, bucket, implement, ladder, log, rope, rough, sack, tussock } from './props'
import { Random, tau } from './random'
import { ball, blend, hewn, limb, noise3, paint, rubble, scaled, stone, strata, weave } from './sculpt'
import { clamp } from '../state'

/** Trodden dust and chips in front of a face, thinning out at its rim. */
function apron(m: Kit, z: number, w: number, d: number, tone: number, seed: number) {
  const { points, index } = ball(4)
  const body = points.map((v): Vec => {
    const f = 0.82 + 0.34 * noise3(v, 1.7, seed)
    return [v[0] * w * f, v[1] * (v[1] > 0 ? 0.05 * (0.4 + noise3(v, 3.1, seed)) : 0.1), z + v[2] * d * f]
  })
  const chalk = paint(tone),
    earth = paint(0x8d7a55)
  m.patch(
    body,
    index,
    body.map((p, i) => {
      const edge = Math.hypot(points[i][0], points[i][2])
      return scaled(blend(chalk, earth, clamp((edge - 0.45) * 1.9)), 0.78 + 0.3 * noise3(p, 4.3, seed))
    }),
    Skin.Rock,
    -1
  )
}
/** A wheel with a groove for the rope. */
export function pulley(m: Kit, x: number, y: number, z: number, r: number) {
  m.at(x, y, z, 0, () => {
    const n = 14
    const { points, index } = weave(
      [
        [0.02, 0.03],
        [1, 0.032],
        [1, 0.022],
        [0.76, 0],
        [1, -0.022],
        [1, -0.032],
        [0.02, -0.03],
      ].map(([l, d]) =>
        Array.from({ length: n }, (_, i): Vec => [
          Math.cos((i * tau) / n) * l * r,
          Math.sin((i * tau) / n) * l * r,
          d,
        ])
      )
    )
    m.patch(
      points,
      index.reverse(),
      points.map((_, i) => scaled(paint(Oak), [0.7, 1.1, 1.2, 0.5, 1.2, 1.1, 0.7][Math.floor(i / n)])),
      Skin.Wood,
      0.5
    )
    m.tube([0, 0, -0.06], [0, 0, 0.06], 0.017, 0.017, 0x4b4846, Skin.Plain, 6)
  })
}

/** The stone lift: a braced mast, a jib with two pulleys, a windlass and a
 * squared block hanging in its chains above the banker. */
function derrick(m: HouseKit) {
  const mast: Vec = [-1.06, 0, 1.16],
    head: Vec = [-1.04, 2.62, 1.14],
    tip: Vec = [0.18, 2.86, 1.3]
  const pole = (a: Vec, b: Vec, r: number, s = r * 0.8, c = Wood) =>
    limb(
      m,
      [
        { p: a, r },
        { p: blend(a, b, 0.5), r: (r + s) * 0.51 },
        { p: b, r: s },
      ],
      8,
      c,
      Skin.Wood
    )
  pole([mast[0], -0.1, mast[2]], head, 0.085, 0.066)
  pole([-1.03, 1.42, 1.15], [-0.36, 2.74, 1.24], 0.05, 0.042, Oak)
  pole([-1.48, 2.47, 1.07], tip, 0.062, 0.048, Oak)
  for (const [x, z] of [
    [-1.62, 1.42],
    [-1.36, 0.62],
    [-0.62, 1.42],
  ])
    pole([x, -0.05, z], [-1.05, 1.12, 1.15], 0.045, 0.036, 0x6d4a2c)
  for (const h of [0.98, 2.36]) m.cylinder(-1.05, h, 1.15, 0.092, 0.09, 0.07, 0x55504c, 8)
  rope(m, [-1.46, 2.5, 1.07], [-1.6, 0.08, 1.4], 0.012)
  // The rope runs from the drum over the head to the hanging block.
  m.beam([0.16, 2.86, 1.24], [0.16, 2.62, 1.24], 0.03, 0x4e4a47)
  m.beam([0.16, 2.86, 1.36], [0.16, 2.62, 1.36], 0.03, 0x4e4a47)
  pulley(m, 0.16, 2.64, 1.3, 0.1)
  pulley(m, -0.99, 2.5, 1.27, 0.075)
  rope(m, [0.08, 2.7, 1.3], [-0.95, 2.57, 1.28])
  rope(m, [-0.94, 2.46, 1.28], [-0.9, 0.62, 1.31])
  const hang = 0.92
  rope(m, [0.26, 2.63, 1.3], [0.26, hang + 0.5, 1.3])
  m.blob(0.26, hang + 0.49, 1.3, 0.032, 0.04, 0.03, 0x4c4947)
  for (const s of [-1, 1]) {
    rope(m, [0.26, hang + 0.48, 1.3], [0.26 + s * 0.2, hang + 0.23, 1.3 + s * 0.1], 0.012)
    rope(m, [0.26, hang + 0.48, 1.3], [0.26 + s * 0.2, hang + 0.23, 1.3 - s * 0.1], 0.012)
  }
  hewn(m, 0.26, hang - 0.08, 1.3, 0.47, 0.32, 0.36, 0.4, 0xc7b998, 5)
  for (const s of [-1, 1]) m.box(-0.9 + s * 0.24, 0.32, 1.37, 0.06, 0.66, 0.1, Oak, Skin.Wood)
  log(m, [-1.12, 0.55, 1.37], [-0.68, 0.55, 1.37], 0.075, 3, 10, true)
  for (const s of [-1, 1])
    for (let i = 0; i < 4; i++) {
      const a = (i * tau) / 4 + 0.4
      m.tube(
        [-0.9 + s * 0.29, 0.55, 1.37],
        [-0.9 + s * 0.29, 0.55 + Math.cos(a) * 0.21, 1.37 + Math.sin(a) * 0.21],
        0.013,
        0.012,
        0x9c7143,
        Skin.Wood,
        5
      )
    }
}

/** Bays and spurs of the hill, so that no outcrop is round. */
const lump = (a: number, seed: number) => 0.72 + 0.5 * noise3([Math.sin(a) * 1.3, Math.cos(a) * 1.3, seed], 1.2, seed)

/** Blocks that have come down from the outcrop and lie at its foot. */
function scree(m: HouseKit, tone: number, blocks: [number, number, number][]) {
  blocks.forEach(([x, z, s], i) =>
    stone(m, [x, s * 0.38, z], [s, s * (0.66 + 0.16 * (i % 3)), s * 0.84], tint(tone, 0.94 + 0.05 * (i % 3)), {
      seed: i * 5 + 3,
      detail: s > 0.4 ? 4 : 3,
      facets: 8,
      moss: 0.3,
      beds: 2,
      base: -0.1,
    })
  )
}

/** Limestone worked in benches from the top. The beds lie almost level,
 * the back of the outcrop is still the hill it was cut from. */
function quarry(m: HouseKit) {
  strata(m, {
    seed: 11,
    at: [0.1, 0, -0.62],
    height: 1.92,
    beds: 6,
    groove: 0.55,
    columns: 60,
    joints: 9,
    jut: 0.17,
    dip: [0.19, -0.06],
    moss: 0.55,
    turf: true,
    colour: 0xc3b493,
    reach: (a, t) => {
      const s = Math.sin(a),
        c = Math.cos(a)
      const hill = (1.98 / Math.sqrt((s / 1.02) ** 2 + (c / 0.68) ** 2)) * lump(a, 11)
      const natural = hill * (1.02 - 0.44 * t * t)
      if (c < 0.05) return natural
      // Benches step back towards the turf and curve around the pit.
      const bench = t < 0.24 ? 1.13 : t < 0.5 ? 0.76 : t < 0.78 ? 0.4 : 0.08
      const side = 0.32 * clamp(Math.abs(s / c) - 0.35, 0, 1.4)
      return Math.min(natural, (bench + side) / c)
    },
  })
  scree(m, 0xb1a485, [
    [-1.36, -1.42, 0.42],
    [1.5, -1.16, 0.48],
    [0.35, -1.84, 0.32],
    [-1.78, -0.72, 0.26],
  ])
  m.ground = m.mark()
  apron(m, 1.02, 1.62, 0.72, 0xcdbf9f, 5)
  stone(m, [1.68, 0.14, 0.12], [0.27, 0.24, 0.24], 0xab9f86, { seed: 5, moss: 0.4 })
  derrick(m)
  // Squared stone waits on rollers for the wagon.
  for (const z of [1.06, 1.36]) log(m, [0.86, 0.05, z], [1.62, 0.05, z], 0.05, z * 9, 8, true)
  hewn(m, 1.05, 0.1, 1.21, 0.36, 0.22, 0.44, 0.04, 0xcbbd9d, 1)
  hewn(m, 1.45, 0.1, 1.2, 0.37, 0.24, 0.42, -0.05, 0xc0b291, 2)
  hewn(m, 1.24, 0.335, 1.2, 0.42, 0.22, 0.38, 0.12, 0xd0c3a5, 3)
  hewn(m, 0.62, 0, 1.68, 0.4, 0.23, 0.3, 0.5, 0xc7b998, 7)
  // A stone sledge: two runners turned up in front, slats, a block lashed on.
  m.at(-0.02, 0, 1.5, -0.25, () => {
    for (const q of [-1, 1]) {
      m.box(q * 0.17, 0.045, -0.04, 0.06, 0.07, 0.62, Oak, Skin.Wood)
      m.beam([q * 0.17, 0.05, 0.27], [q * 0.17, 0.15, 0.36], 0.06, Oak, 0.07)
    }
    for (let i = 0; i < 5; i++)
      m.box(0, 0.1, -0.3 + i * 0.13, 0.44, 0.03, 0.08, tint(Wood, 0.9 + 0.05 * (i % 2)), Skin.Wood)
    hewn(m, 0, 0.115, -0.04, 0.34, 0.2, 0.4, 0.08, 0xd2c4a4, 11)
    rope(m, [-0.17, 0.15, 0.36], [0.1, 0.02, 0.62], 0.012)
    rope(m, [0.17, 0.15, 0.36], [0.1, 0.02, 0.62], 0.012)
  })
  m.finish(k => {
    rubble(k, 1.32, 0, 0.72, 0.42, 0.34, 15, 0xb9ab8c, 3)
    rubble(k, -1.62, 0, 0.42, 0.24, 0.3, 8, 0xb0a386, 9)
    rubble(k, 0.35, 0.02, 0.66, 0.55, 0.16, 9, 0xc3b596, 21)
    // A block that is just being split: wedges stand in a drilled line.
    hewn(k, -0.28, 0.03, 0.92, 0.52, 0.27, 0.34, -0.12, 0xc9bb99, 8)
    for (let i = 0; i < 5; i++) k.box(-0.45 + i * 0.085, 0.325, 0.94 - i * 0.012, 0.022, 0.07, 0.03, 0x56524f)
    ladder(k, [-0.5, 0, 0.92], [-0.42, 1.3, 0.12], 0.28)
    implement(k, 'pick', [0.72, 0.02, 0.98], [0.84, 0.62, 0.66])
    implement(k, 'hammer', [0.95, 0.02, 1.68], [1.05, 0.5, 1.4])
    basket(k, -0.62, 0.02, 1.78, 0.95)
    bucket(k, 1.72, 0, 0.78, 0.9)
    rubble(k, 0.2, 0.02, 1.35, 1.35, 0.55, 34, 0xcabd9d, 33)
    const r = new Random(17)
    for (let i = 0; i < 9; i++) {
      const x = r.n(-0.8, 1.1)
      stone(k, [x, 0.46 + 0.02 * r.next(), 0.3 + r.n(-0.05, 0.12)], [0.05, 0.035, 0.045], 0xc3b596, {
        seed: i,
        detail: 1,
        facets: 6,
        moss: 0,
      })
    }
  })
}

/** Two rails on sleepers, flush with the trodden floor. */
function rails(m: Kit, z0: number, z1: number) {
  const n = Math.round((z1 - z0) / 0.19)
  const r = new Random(8)
  rough(() => {
    for (let i = 0; i <= n; i++)
      m.at(r.n(-0.02, 0.02), 0, z0 + ((z1 - z0) * i) / n, r.n(-0.05, 0.05), () =>
        m.box(0, 0.035, 0, 0.72, 0.05, 0.085, tint(0x5b4431, r.n(0.8, 1.2)), Skin.Wood, 0.6)
      )
  })
  for (const s of [-1, 1]) m.box(0.215 * s, 0.078, (z0 + z1) / 2, 0.034, 0.045, z1 - z0 + 0.12, 0x75665b)
}
/** The hutch: a tub of boards between iron straps, heaped with ore. */
function hutch(m: Kit, z: number, ore: number) {
  const top = 0.52,
    foot = 0.235
  const p = (x: number, y: number, d: number): Vec => {
    const k = 0.86 + ((y - foot) / (top - foot)) * 0.16
    return [x * 0.27 * k, y, z + d * 0.34 * k]
  }
  for (const s of [-1, 1]) {
    for (let i = 0; i < 3; i++) {
      const a = foot + (i * (top - foot)) / 3 + 0.004,
        b = foot + ((i + 1) * (top - foot)) / 3 - 0.004
      const c = tint(0x6b4a30, 0.86 + 0.13 * ((i * 2 + s + 3) % 4))
      const side = [p(s, a, -s), p(s, a, s), p(s, b, s), p(s, b, -s)]
      m.quad(side[0], side[1], side[2], side[3], c, Skin.Wood, [0.7, 0.7, 1, 1])
      const end = [p(-s, a, s), p(s, a, s), p(s, b, s), p(-s, b, s)]
      m.quad(end[0], end[1], end[2], end[3], c, Skin.Wood, [0.7, 0.7, 1, 1])
    }
    for (const d of [-0.94, -0.02, 0.94])
      m.beam(p(s * 1.02, foot - 0.02, d), p(s * 1.03, top + 0.015, d), 0.03, 0x4e4a48, 0.014, Skin.Plain)
    for (const d of [-0.62, 0.62]) wheel(m, s * 0.215, 0.163, z + d * 0.3, 0.083, 5, s, Math.PI / 2)
    m.beam(p(s, top, -1.02), p(s, top, 1.02), 0.034, 0x57524f, 0.026, Skin.Plain)
    m.beam(p(-1.02, top, s), p(1.02, top, s), 0.034, 0x57524f, 0.026, Skin.Plain)
  }
  m.box(0, 0.215, z, 0.33, 0.05, 0.66, Wood, Skin.Wood)
  m.tube([-0.1, 0.4, z + 0.36], [0.1, 0.4, z + 0.36], 0.013, 0.013, 0x4b4846, Skin.Plain, 6)
  m.quad(p(-1, 0.47, -1), p(-1, 0.47, 1), p(1, 0.47, 1), p(1, 0.47, -1), 0x5a483b)
  m.finish(k => {
    const r = new Random(6)
    for (let i = 0; i < 13; i++) {
      const s = r.n(0.06, 0.095)
      stone(
        k,
        [r.n(-0.19, 0.19), 0.49 + r.n(0, 0.055), z + r.n(-0.25, 0.25)],
        [s, s * 0.8, s],
        i % 3 === 0 ? ore : 0x7b6e66,
        { seed: i + 2, detail: 1, facets: 7, moss: 0, base: 0.3 }
      )
    }
  })
}

/** A timbered adit driven into a slope of dark, tilted rock. Behind the
 * second frame the light gives out. */
/** Ore by vein: iron rust, copper green and ochre, silver grey with glints. */
const ores = [
  { lump: 0xa0583a, rust: 0x7e3f2a, spoil: 0x9a6a4a, glint: 0 },
  { lump: 0x4f9a7a, rust: 0xb08a3e, spoil: 0x7f8a62, glint: 0 },
  { lump: 0xc9c8c2, rust: 0x8d8f94, spoil: 0x9c9a96, glint: 0xf4f1e6 },
]

function adit(m: HouseKit, vein: number) {
  const ore = ores[vein] ?? ores[0]
  strata(m, {
    seed: 23,
    at: [0, 0, -0.62],
    height: 1.95,
    beds: 5,
    groove: 0.55,
    columns: 58,
    joints: 9,
    jut: 0.21,
    dip: [0.24, 0.03],
    moss: 0.7,
    turf: true,
    vein: 1,
    colour: 0x938a80,
    reach: (a, t) => {
      const s = Math.sin(a),
        c = Math.cos(a)
      const hill = (1.98 / Math.sqrt((s / 1.02) ** 2 + (c / 0.8) ** 2)) * lump(a, 23)
      const slope = hill * (1.03 - 0.55 * t * t)
      // The mouth is cut back so the frames stand free of the rock.
      const mouth = c > 0.1 && Math.abs(s / c) < 0.56 && t < 0.76 ? 0.52 / c : 9
      const face = c > 0.1 ? (1.42 - 0.62 * t) / c : 9
      return Math.min(slope, mouth, face)
    },
  })
  scree(m, 0x877f76, [
    [1.46, -1.24, 0.5],
    [-1.44, -1.12, 0.44],
    [1.78, -0.46, 0.3],
    [-0.42, -1.9, 0.34],
  ])
  m.ground = m.mark()
  apron(m, 1.12, 1.35, 0.82, 0x94836b, 12)
  // The passage, painted from dusk to black.
  const depth = [0.98, 0.62, 0.26],
    light = [0.42, 0.17, 0.02]
  const w = 0.5,
    h = 1.24
  for (let i = 1; i < 3; i++) {
    const a = depth[i - 1],
      b = depth[i],
      f = [light[i - 1], light[i], light[i], light[i - 1]]
    for (const s of [-1, 1])
      m.quad([s * w, 0, a], [s * w, 0, b], [s * w, h, b], [s * w, h, a], 0x7d6f63, Skin.Rock, f)
    m.quad([-w, h, a], [-w, h, b], [w, h, b], [w, h, a], 0x6b5139, Skin.Board, f)
    m.quad([-w, 0.01, a], [w, 0.01, a], [w, 0.01, b], [-w, 0.01, b], 0x7d6f63, Skin.Rock, f)
  }
  m.quad([-w, 0, 0.27], [w, 0, 0.27], [w, h, 0.27], [-w, h, 0.27], 0x050404)
  const set = (z: number, k: number) => {
    for (const s of [-1, 1]) log(m, [s * 0.63 * k, -0.08, z], [s * 0.52 * k, 1.3, z - 0.02], 0.088, z * 3 + s, 9)
    log(m, [-0.82 * k, 1.37, z - 0.01], [0.82 * k, 1.35, z - 0.01], 0.1, z * 7, 9)
    for (const s of [-1, 1]) m.beam([s * 0.545 * k, 0.98, z + 0.02], [s * 0.27, 1.29, z + 0.02], 0.062, Oak)
  }
  set(1.24, 1)
  set(0.84, 0.97)
  rough(() => {
    for (let i = 0; i < 6; i++) {
      const x = (i - 2.5) * 0.262
      m.box(
        x,
        1.47 + 0.012 * Math.sin(i * 7),
        0.95,
        0.24,
        0.045,
        0.94 + 0.06 * Math.sin(i * 3),
        tint(0x7b5b3b, 0.86 + 0.09 * ((i * 3) % 4)),
        Skin.Wood
      )
    }
    for (const s of [-1, 1])
      for (let i = 0; i < 4; i++)
        m.box(
          s * 0.7,
          0.2 + i * 0.29,
          0.98,
          0.04,
          0.25,
          0.6,
          tint(0x6a4c31, 0.85 + 0.1 * ((i + 2) % 3)),
          Skin.Wood,
          0.7
        )
  })
  m.finish(k => {
    // Grass has crept onto the planks from the slope behind.
    const sod = new Random(4)
    for (let i = 0; i < 12; i++)
      tussock(k, sod.n(-0.72, 0.72), 1.485, 0.56 + sod.n(0, 0.22) ** 1.4, sod.n(0.09, 0.15), i, 0x66803a)
  })
  rails(m, 0.5, 2.05)
  hutch(m, 1.6, ore.lump)
  lantern(m, 0.42, 1.06, 1.36)
  // Spoil from the drift, with the better pieces sorted out.
  stone(m, [1.38, 0.06, 0.98], [0.5, 0.26, 0.42], 0x8b7f74, { seed: 9, detail: 4, facets: 12, moss: 0.1 })
  m.finish(k => {
    rubble(k, 1.38, 0.08, 1.06, 0.58, 0.46, 26, 0x8d8176, 14)
    rubble(k, 1.06, 0, 1.52, 0.22, 0.2, 9, ore.spoil, 15)
    rubble(k, -1.36, 0, 0.92, 0.34, 0.26, 10, 0x90867b, 16)
    stone(k, [-1.62, 0.16, 0.62], [0.3, 0.28, 0.26], 0x8d8479, { seed: 4, moss: 0.5 })
    // Pit props lie ready, the smith has sharpened the picks.
    for (let i = 0; i < 4; i++)
      log(
        k,
        [-1.52 + (i % 3) * 0.16, 0.07 + (i > 2 ? 0.13 : 0), 1.12],
        [-1.4 + (i % 3) * 0.16, 0.07 + (i > 2 ? 0.13 : 0), 1.92],
        0.072,
        i + 3,
        8
      )
    implement(k, 'pick', [-0.86, 0, 1.52], [-0.78, 0.72, 1.28])
    implement(k, 'shovel', [0.92, 0, 1.52], [0.82, 0.62, 1.28])
    basket(k, 0.88, 0, 1.86, 1)
    sack(k, -0.98, 0, 1.72, 0.8)
    k.box(-0.62, 0.84, 1.34, 0.022, 0.12, 0.03, Metal)
    rubble(k, 0.1, 0.02, 1.62, 1.2, 0.5, 30, 0x94887b, 40)
    const r = new Random(3)
    for (let i = 0; i < 7; i++)
      stone(k, [0.88 + r.n(-0.08, 0.08), 0.17, 1.86 + r.n(-0.08, 0.08)], [0.05, 0.045, 0.05], ore.lump, {
        seed: i,
        detail: 1,
        facets: 6,
        moss: 0,
      })
  })
}

export function works(m: HouseKit, mine: boolean, vein = 0) {
  if (mine) adit(m, vein)
  else quarry(m)
}
