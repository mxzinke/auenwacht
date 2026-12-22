import type { Kind } from '../state'
import { HouseKit, lantern, crate, planter } from './details'
import { type Vec } from './kit'
import { Skin } from './materials'
import { basket, bolt, firewood, implement, log, rope, rough, sack, shrub, skep } from './props'
import { hewn, limb, paint, scaled } from './sculpt'
import { banner, Cream, Dark, Gold, Metal, Oak, Wood, tint } from './palette'
import { tau } from './random'

function tradesign(m: HouseKit, k: Kind, front: number) {
  const red = 0x9d3021
  const shade = k === 'bakery' ? red : k === 'smithy' ? 0x365374 : 0x416540
  m.at(1.158, 1.197, front, 0, () => {
    m.beam([0, 0.077, 0.023], [0, 0.307, 0.477], 0.046, Metal)
    m.box(0, 0.307, 0.337, 0.072, 0.077, 0.884, Wood)
    m.blob(0, 0.307, 0.793, 0.048, 0.077, 0.048, Gold)
    m.at(0, 0, 0.61, -0.87, () => {
      for (const i of [-1, 1]) {
        m.box(0.114 * i, 0.224, 0.015, 0.022, 0.175, 0.023, Metal)
        m.blob(0.141 * i, 0.145, 0.063, 0.029, 0.029, 0.027, Gold)
      }
      m.box(0, 0, 0, 0.497, 0.373, 0.068, Gold)
      m.box(0, 0, 0, 0.455, 0.332, 0.094, shade, Skin.Board)
      if (k === 'bakery') {
        m.blob(0, 0, 0.062, 0.157, 0.093, 0.063, Gold)
        for (let i = -1; i <= 1; i++)
          m.beam([i * 0.061 - 0.026, 0.055, 0.12], [i * 0.061 + 0.025, 0.003, 0.121], 0.016, Cream)
      } else if (k === 'smithy') {
        for (let i = 0; i < 8; i++) {
          const p = (j: number): Vec => [Math.sin((j - 4) * 0.52) * 0.108, -Math.cos((j - 4) * 0.52) * 0.108, 0.066]
          m.beam(p(i), p(i + 1), 0.04, Gold)
        }
      } else if (k === 'woodcutter') {
        m.beam([-0.102, -0.106, 0.061], [0.088, 0.114, 0.061], 0.041, Cream)
        m.quad([0.042, 0.045, 0.086], [0.106, 0.124, 0.086], [0.181, 0.044, 0.086], [0.137, -0.047, 0.086], Gold)
      } else {
        m.box(0, -0.021, 0.067, 0.021, 0.236, 0.024, Cream)
        for (const i of [-1, 1])
          for (let n = 0; n < 3; n++)
            m.beam([0, n * 0.056 - 0.059, 0.076], [i * 0.076, n * 0.056, 0.071], 0.035, Gold)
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
  rough(() => {
    m.box(x, 0.2, z, 0.5, 0.035, 0.44, Oak, Skin.Wood, 0.8)
    for (const a of [-1, 1])
      for (const b of [-1, 1])
        m.beam([x + a * 0.2, -0.04, z + b * 0.17], [x + a * 0.17, 0.19, z + b * 0.14], 0.045, Wood)
  })
  skep(m, x, 0.218, z, 0.94)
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
    implement(m, 'axe', [1.42, 0.86, -1.48], [1.09, 0.45, -1.48])
    firewood(m, -0.35, 0, -1.3, 1.25, 0.62, 0.36, 7)
  }
  if (k === 'bakery') {
    crate(m, 1.317, 0.012, -1.324, 0.98)
    sack(m, 0.92, 0, -1.36, 1, { tone: 0xdccba6 })
    firewood(m, -0.5, 0, -1.3, 0.92, 0.72, 0.34, 9)
  }
  if (k === 'smithy') {
    for (const i of [-1, 1]) {
      m.box(w * 0.5 + 0.146, 0.834, 0.53 * i, 0.078, 1.78, 0.086, Wood)
      m.box(w * 0.5 + 0.215, 0.725, 0.34 * i, 0.042, 1.017, 0.082, Metal)
      m.box(w * 0.5 + 0.225, 1.169, 0.34 * i, 0.054, 0.072, 0.326, Gold)
      m.box(w * 0.5 + 0.221, 1.292, 0.34 * i, 0.053, 0.202, 0.064, Dark)
    }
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
