import type { Kind } from '../state'
import { HouseKit, lantern, crate, planter } from './details'
import { type Vec } from './kit'
import { Skin } from './materials'
import { basket, bolt, firewood, implement, log, rope, rough, sack, shrub, skep } from './props'
import { hewn, limb, paint, scaled, weave } from './sculpt'
import { banner, Oak, Wood, tint } from './palette'
import { tau } from './random'

function tradesign(m: HouseKit, k: Kind, front: number) {
  const shade = k === 'bakery' ? 0x7c3126 : k === 'smithy' ? 0x34506a : 0x40583c
  const gilt = 0xc99644,
    iron = 0x3f3d40
  m.at(1.158, 1.197, front, 0, () => {
    // A wrought bracket ends in a scroll, the board swings from two rings.
    m.box(0, 0.307, 0.04, 0.09, 0.26, 0.03, iron)
    limb(
      m,
      [
        { p: [0, 0.38, 0.05], r: 0.017 },
        { p: [0, 0.385, 0.5], r: 0.016 },
        { p: [0, 0.385, 0.82], r: 0.014 },
        { p: [0, 0.43, 0.88], r: 0.012 },
        { p: [0, 0.46, 0.83], r: 0.01 },
        { p: [0, 0.43, 0.79], r: 0.007 },
      ],
      6,
      iron
    )
    limb(
      m,
      [
        { p: [0, 0.2, 0.05], r: 0.013 },
        { p: [0, 0.21, 0.2], r: 0.012 },
        { p: [0, 0.3, 0.33], r: 0.011 },
        { p: [0, 0.38, 0.36], r: 0.01 },
      ],
      6,
      iron
    )
    m.at(0, 0, 0.61, -0.87, () => {
      for (const i of [-1, 1]) m.tube([0.15 * i, 0.17, 0], [0.1 * i, 0.375, 0], 0.007, 0.007, iron, Skin.Plain, 4)
      // A shaped oak board: arched shoulders, a raised and painted field.
      const outline = (g: number): Vec[] =>
        [
          [-0.25, -0.13],
          [-0.17, -0.19],
          [0, -0.22],
          [0.17, -0.19],
          [0.25, -0.13],
          [0.24, 0.1],
          [0.17, 0.155],
          [0, 0.185],
          [-0.17, 0.155],
          [-0.24, 0.1],
        ].map(([u, v]): Vec => [u * g, v * g, 0])
      const layer = (g: number, z0: number, z1: number, tone: number, skin: Skin) => {
        const rim = outline(g),
          n = rim.length,
          c = paint(tone)
        const rings = [
          rim.map((p): Vec => [p[0], p[1], z0]),
          rim.map((p): Vec => [p[0], p[1], z1 - 0.006]),
          rim.map((p): Vec => [p[0] * 0.965, p[1] * 0.955, z1]),
        ]
        const { points, index } = weave(rings)
        points.push([0, 0, z1])
        for (let i = 0; i < n; i++) index.push(2 * n + i, 2 * n + ((i + 1) % n), 3 * n)
        m.patch(
          points,
          index,
          points.map((p, i) => scaled(c, i < n ? 0.6 : i < 2 * n ? 0.85 : 1 + p[1] * 0.4)),
          skin,
          0.7
        )
      }
      m.at(0, 0, 0, Math.PI, () => layer(1, 0, 0.034, tint(Wood, 1.1), Skin.Wood))
      layer(1, 0, 0.034, tint(Wood, 1.2), Skin.Wood)
      layer(0.88, 0.034, 0.04, gilt, Skin.Plain)
      layer(0.84, 0.04, 0.046, shade, Skin.Board)
      const curve = (path: [number, number][], r: number, tone = gilt) =>
        limb(
          m,
          path.map(([u, v], i) => ({
            p: [u, v, 0.056 + 0.006 * (i % 2)] as Vec,
            r: r * (0.75 + 0.25 * Math.sin((Math.PI * i) / (path.length - 1))),
          })),
          6,
          tone
        )
      if (k === 'bakery')
        curve(
          // The baker's pretzel: two wide loops, the arms crossed and laid on the foot.
          [
            [-0.052, -0.088],
            [-0.024, -0.05],
            [0.022, -0.006],
            [0.072, 0.055],
            [0.118, 0.062],
            [0.142, 0.012],
            [0.124, -0.056],
            [0.07, -0.102],
            [0, -0.117],
            [-0.07, -0.102],
            [-0.124, -0.056],
            [-0.142, 0.012],
            [-0.118, 0.062],
            [-0.072, 0.055],
            [-0.022, -0.006],
            [0.024, -0.05],
            [0.052, -0.088],
          ].map(([u, v]): [number, number] => [u, v + 0.012]),
          0.021,
          0xc08a45
        )
      else if (k === 'smithy') {
        curve(
          Array.from({ length: 11 }, (_, i): [number, number] => {
            const t = (i - 5) * 0.49
            return [Math.sin(t) * 0.1, -Math.cos(t) * 0.115 + 0.01]
          }),
          0.026,
          0xa8adb0
        )
        for (const t of [-1.5, -0.9, 0.9, 1.5])
          m.box(Math.sin(t) * 0.1, -Math.cos(t) * 0.115 + 0.01, 0.082, 0.014, 0.014, 0.008, iron)
      } else if (k === 'woodcutter') {
        curve(
          [
            [-0.12, -0.12],
            [0, 0],
            [0.1, 0.11],
          ],
          0.017,
          0xb98a58
        )
        m.quad([0.03, 0.03, 0.074], [0.085, 0.1, 0.074], [0.17, 0.03, 0.062], [0.12, -0.055, 0.062], 0xa8adb0)
      } else {
        curve(
          [
            [0, -0.15],
            [0.004, 0],
            [0, 0.12],
          ],
          0.011
        )
        for (const i of [-1, 1])
          for (let n = 0; n < 4; n++)
            m.blob(i * 0.03, n * 0.047 - 0.045, 0.062, 0.017, 0.034, 0.014, n % 2 ? gilt : 0xdcb668, 0.8, 0)
        m.blob(0, 0.14, 0.062, 0.016, 0.034, 0.014, gilt, 0.8, 0)
      }
    })
  })
}
/** Washing day: a slack line, shirts pinned by the hem and a sheet. */
function clothes(m: HouseKit, col: number) {
  const post = 1.61
  limb(
    m,
    [
      { p: [post, -0.1, -0.9], r: 0.034 },
      { p: [post + 0.02, 1.26, -0.93], r: 0.024 },
    ],
    6,
    Oak,
    Skin.Wood
  )
  limb(
    m,
    [
      { p: [post, -0.1, 0.89], r: 0.034 },
      { p: [post - 0.015, 1.24, 0.92], r: 0.024 },
    ],
    6,
    Oak,
    Skin.Wood
  )
  const line = (t: number): Vec => [post, 1.2 - 0.4 * t * (1 - t), -0.92 + 1.83 * t]
  rope(m, line(0), line(1), 0.008, 0.1, 0xcdbb92)
  const linen = [0xe6dcc3, col, 0xd8c7a0, 0x9a4a38]
  const pieces: [number, number, number, number][] = [
    [0.07, 0.34, 0.5, 0],
    [0.4, 0.21, 0.42, 1],
    [0.66, 0.26, 0.46, 2],
  ]
  for (const [t, w, h, kind] of pieces) {
    // Half breadth of the piece at each height, sleeves of a shirt included.
    const cut = kind === 0 ? [1, 1, 1, 1, 1] : [0.62, 0.74, 0.7, 0.74, 0.86]
    const cols = 5
    const points: Vec[] = [],
      tones: Vec[] = [],
      index: number[] = []
    const tone = paint(linen[kind])
    cut.forEach((c, j) => {
      for (let k = 0; k < cols; k++) {
        const u = (k / (cols - 1)) * 2 - 1,
          v = j / 4
        const at = line(t + (w / 1.83) * (0.5 + 0.5 * u * c))
        const wave = 0.045 * v * Math.sin(u * 3.4 + kind * 2) + 0.05 * v * v
        points.push([at[0] + wave, at[1] - v * h - 0.014 * (1 - u * u) * (1 - v), at[2]])
        tones.push(scaled(tone, 0.86 + 0.16 * Math.sin(u * 3.4 + kind * 2 + 1.2) + 0.06 * (1 - v)))
        if (j && k) {
          const p = j * cols + k
          index.push(p - cols - 1, p - 1, p, p - cols - 1, p, p - cols)
        }
      }
    })
    m.patch(
      points,
      index,
      tones,
      Skin.Fabric,
      -0.4,
      points.map((_, i) => [(i % cols) / 4, Math.floor(i / cols) / 4])
    )
    if (kind)
      for (const s of [-1, 1]) {
        const at = line(t + (w / 1.83) * (0.5 + 0.31 * s))
        const c = tint(linen[kind], 0.9)
        m.quad(
          [at[0], at[1] - 0.01, at[2]],
          [at[0] + 0.02, at[1] - 0.05, at[2] + s * 0.13],
          [at[0] + 0.045, at[1] - 0.2, at[2] + s * 0.1],
          [at[0] + 0.015, at[1] - 0.13, at[2]],
          c,
          Skin.Fabric
        )
      }
  }
  m.finish(k => {
    for (const [t, w] of pieces)
      for (const q of [0.12, 0.88]) {
        const p = line(t + (w / 1.83) * q)
        k.box(p[0], p[1] - 0.008, p[2], 0.026, 0.052, 0.012, 0xa77a48)
      }
    basket(k, post + 0.22, 0, 0.42, 1.05, false)
    k.blob(post + 0.22, 0.18, 0.42, 0.13, 0.05, 0.13, 0xe2d7bd, 0.7, 0.16, Skin.Fabric)
  })
}
function beehive(m: HouseKit, x: number, z: number) {
  m.thing('beehive', () => {
    rough(() => {
      m.box(x, 0.2, z, 0.5, 0.035, 0.44, Oak, Skin.Wood, 0.8)
      for (const a of [-1, 1])
        for (const b of [-1, 1])
          m.beam([x + a * 0.2, -0.04, z + b * 0.17], [x + a * 0.17, 0.19, z + b * 0.14], 0.045, Wood)
    })
    skep(m, x, 0.218, z, 0.94)
  })
}
function roofwork(m: HouseKit, w: number, d: number, h: number, high: boolean, colour: number) {
  const f = d * 0.5 + 0.214 + (high ? 0.09 : 0.046)
  for (const s of [-1, 1]) {
    for (let i = -4; i <= 4; i++)
      m.box(i * w * 0.115, h - 0.168, s * (f - 0.042), 0.061, 0.177, 0.169, Oak, Skin.Wood)
    for (const t of [-1, 1]) {
      const x = t * (w / 2 + 0.011 + (high ? 0.094 : 0))
      for (let j = 0; j < 3; j++)
        hewn(
          m,
          x - t * (j % 2 ? 0.035 : 0),
          0.02 + j * 0.142,
          s * (d / 2 + 0.03),
          j % 2 ? 0.21 : 0.27,
          0.138,
          j % 2 ? 0.25 : 0.19,
          0,
          tint(0xa99d8a, 0.9 + 0.08 * ((j + t + s + 4) % 3)),
          j * 3 + t + s * 2 + w
        )
      // Quoins of dressed stone, a painted corbel where the plate ends.
      m.beam([x, h - 0.33, s * (d / 2 + 0.02)], [x, h - 0.07, s * (f - 0.03)], 0.075, tint(colour, 0.8), 0.085)
    }
  }
}

export function fittings(m: HouseKit, k: Kind, id: number, side: number, deluxe: boolean) {
  if (k === 'fisher') return
  if (k === 'market') {
    for (let i = 0; i < 3; i++) {
      const a = (i * tau) / 3 - 0.54
      m.at(Math.sin(a) * 1.69, 0, Math.cos(a) * 1.69, a + Math.PI, () => {
        lantern(m, 0.709, 1.038, 0.534)
        for (let j = 0; j < 3; j++)
          bolt(
            m,
            0.92,
            0.39 + (j === 2 ? 0.098 : 0),
            -0.38 + (j === 0 ? -0.065 : j === 1 ? 0.065 : 0),
            0.056,
            0.4,
            [0xc07a34, 0x9b3a30, banner(side)][(j + i) % 3],
            0.06 * j
          )
      })
    }
    return
  }
  if (k === 'mill') {
    for (let i = 0; i < 14; i++) {
      const a = (i * tau) / 14
      m.at(0, 0, 0, a, () => {
        for (const x of [-0.235, 0.235]) m.box(x, 2.39, 1.614, 0.038, 0.548, 0.036, Oak)
        m.box(0, 2.293, 1.631, 0.72, 0.044, 0.056, Wood)
        if (i % 3 === 0) lantern(m, 0, 1.91, 1.574)
      })
    }
    return
  }
  if (k === 'quarry' || k === 'mine') return
  const farm = k === 'farm',
    smith = k === 'smithy',
    home = k === 'house',
    high = home && id % 2 === 1
  const h = high ? 2.22 : farm ? 1.87 : 1.55,
    d = farm ? 2.45 : 2.13,
    w = smith ? 3.03 : farm ? 3.15 : 2.66
  roofwork(m, w, d, h, high, banner(side))
  if (home) clothes(m, side === 0 ? 0x4c879e : 0x9c5341)
  else tradesign(m, k, d / 2)
  if (!deluxe) return
  if (k === 'farm') {
    beehive(m, -0.03, -1.573)
    beehive(m, 0.63, -1.58)
    beehive(m, 1.238, -1.57)
  }
  if (k === 'woodcutter') {
    log(m, [1.123, -0.03, -1.45], [1.123, 0.44, -1.45], 0.24, 5, 12)
    // The spare axe against the back wall; the block is for the one in use.
    implement(m, 'axe', [0.62, 0.6, -1.1], [0.7, 0.04, -1.3])
    firewood(m, -0.35, 0, -1.3, 1.25, 0.62, 0.36, 7)
  }
  if (k === 'bakery') {
    crate(m, 1.317, 0.012, -1.324, 0.98)
    sack(m, 0.92, 0, -1.36, 1, { tone: 0xdccba6 })
    firewood(m, -0.5, 0, -1.3, 0.92, 0.72, 0.34, 9)
  }
  if (k === 'smithy') {
    // The rack by the gable: two swords, a hayfork and a row of shoes.
    const x = w * 0.5 + 0.2,
      steel = 0x9ba1a6
    for (const i of [-1, 1]) m.box(w * 0.5 + 0.146, 0.834, 0.53 * i, 0.078, 1.78, 0.086, Wood)
    for (const z of [-0.36, -0.12]) {
      const at = (y: number, u: number, d: number): Vec => [x + d, y, z + u]
      for (const d of [-1, 1]) {
        m.quad(at(1.02, -0.026, 0), at(1.02, 0, 0.009 * d), at(0.4, 0, 0.007 * d), at(0.4, -0.018, 0), steel)
        m.quad(
          at(1.02, 0, 0.009 * d),
          at(1.02, 0.026, 0),
          at(0.4, 0.018, 0),
          at(0.4, 0, 0.007 * d),
          tint(steel, 1.16)
        )
        m.tri(at(0.4, -0.018, 0), at(0.4, 0.018, 0), at(0.32, 0, 0), tint(steel, 1.05))
      }
      m.tube(at(1.035, -0.085, 0), at(1.035, 0.085, 0), 0.012, 0.012, 0x4a484c, Skin.Plain, 6)
      m.tube(at(1.04, 0, 0), at(1.17, 0, 0), 0.013, 0.012, 0x4a2c1d, Skin.Fabric, 6)
      m.blob(...at(1.19, 0, 0), 0.024, 0.024, 0.024, 0x8f7a4c, 0.8, 0)
    }
    implement(m, 'fork', [x + 0.05, 0.02, 0.2], [x - 0.02, 1.4, 0.18])
    for (const z of [0.36, 0.47])
      limb(
        m,
        [-2.3, -1.5, -0.7, 0, 0.7, 1.5, 2.3].map(t => ({
          p: [x - 0.02, 0.98 - Math.cos(t) * 0.05, z + Math.sin(t) * 0.042] as Vec,
          r: 0.01,
        })),
        5,
        0x5e5c60
      )
    m.box(w * 0.5 + 0.149, 1.114, 0, 0.091, 0.108, 1.132, Oak)
  }
  // Box and briar at the back of the house, a tub of flowers between.
  for (const i of [-1, 1]) {
    const x = i * (w / 2 - 0.218)
    if ((k === 'woodcutter' || k === 'bakery') && i < 0) continue
    shrub(m, x, -0.02, -d / 2 - 0.2, 0.24, 0.42 + 0.12 * ((id + i) & 1), {
      seed: id * 7 + i + 3,
      bloom: id % 2 ? 0xb8455c : undefined,
      tone: 0x587634,
    })
    m.at(x - i * 0.52, 0.09, -d / 2 - 0.17, Math.PI, () => planter(m, 0, 0, 0), 0.86)
  }
}
