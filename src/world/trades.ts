import type { Kind } from '../state'
import { flowers, HouseKit, lantern, crate } from './details'
import { type Vec } from './kit'
import { Skin } from './materials'
import { banner, Cream, Dark, Gold, Leaf, Metal, Oak, Stone, Wood, tint } from './palette'
import { Random, tau } from './random'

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
function clothes(m: HouseKit, col: number) {
  const post = 1.61
  m.box(post, 0.532, -0.875, 0.063, 1.376, 0.057, Oak)
  m.box(post, 0.53, 0.865, 0.057, 1.366, 0.063, Oak)
  for (let i = 0; i < 4; i++) {
    const a = -0.869 + i * 0.43,
      b = a + 0.43
    const l = 1.186 - 0.103 * Math.sin((tau * i) / 8),
      r = 1.186 - 0.103 * Math.sin((tau * (i + 1)) / 8)
    m.beam([post, l, a], [post, r, b], 0.018, Cream)
    if (i === 2) continue
    const d = 0.397 + 0.104 * Math.cos(i)
    m.quad(
      [post, l, a + 0.04],
      [post, r, b - 0.037],
      [post + 0.068, r - d, b],
      [post + 0.069, l - d, a + 0.056],
      i === 0 ? col : i === 3 ? 0xa73a22 : Cream,
      Skin.Fabric
    )
    for (const z of [a + 0.078, b - 0.072]) m.box(post, (l + r) * 0.5, z, 0.042, 0.083, 0.018, Oak)
  }
}
function beehive(m: HouseKit, x: number, z: number) {
  m.box(x, 0.104, z, 0.48, 0.235, 0.45, Wood, Skin.Board)
  for (let i = 0; i < 7; i++) {
    const r = 0.202 * Math.sqrt(1 - (i / 7) ** 3)
    m.cylinder(x, 0.232 + 0.051 * i, z, r + 0.016, r, 0.056, tint(0xe4ae4f, 1 - i * 0.035), 10, Skin.Straw)
  }
  m.box(x, 0.296, z + 0.204, 0.082, 0.048, 0.042, Dark)
}
function roofwork(m: HouseKit, w: number, d: number, h: number, high: boolean, colour: number) {
  const f = d * 0.5 + 0.214 + (high ? 0.09 : 0.046)
  for (const s of [-1, 1]) {
    for (let i = -4; i <= 4; i++)
      m.box(i * w * 0.115, h - 0.168, s * (f - 0.042), 0.061, 0.177, 0.169, Oak, Skin.Wood)
    for (const t of [-1, 1]) {
      const x = t * (w / 2 + 0.011 + (high ? 0.094 : 0))
      m.box(x, 0.383, s * (d / 2 + 0.047), 0.238, 0.268, 0.181, Stone, Skin.Stone)
      m.box(x, h - 0.106, s * (f - 0.023), 0.117, 0.148, 0.176, colour)
      m.blob(x, h - 0.18, s * (f + 0.075), 0.037, 0.041, 0.034, Gold)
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
        for (let j = 0; j < 4; j++)
          m.box(
            0.829,
            0.372 + 0.089 * j,
            -0.322,
            0.338,
            0.084,
            0.257,
            [0xdd8327, 0xb83f34, Cream, banner(side)][(j + i) % 4],
            Skin.Fabric
          )
        if (deluxe)
          for (let n = -2; n <= 2; n++)
            m.beam([n * 0.31 - 0.12, 1.515, -0.381], [n * 0.31 - 0.12, 1.292, 0.515], 0.027, Gold)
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
    for (let i = 0; i < 3; i++) {
      m.blob(0.72 + i * 0.231, 0.29, 1.059 - i * 0.092, 0.183, 0.322, 0.194, Cream, 0.63, 0.089)
      m.blob(0.719 + i * 0.231, 0.582, 1.051 - i * 0.092, 0.091, 0.086, 0.093, 0xd1a357)
    }
    return
  }
  if (k === 'quarry' || k === 'mine') {
    const rnd = new Random(471)
    for (let i = 0; i < 9; i++) {
      const x = rnd.n(-1.026, 1.027),
        y = rnd.n(0.547, 1.432)
      m.blob(x, y, 0.435, 0.229, 0.173, 0.166, k === 'mine' ? 0xb56338 : 0xc2b7a5, 0.547, 0.21, Skin.Rock)
    }
    if (k === 'mine') for (let i = 0; i < 5; i++) m.box(0, 0.039, 1.179 + i * 0.252, 0.838, 0.067, 0.108, Dark)
    else
      for (let j = 0; j < 3; j++) m.box(-1.37, 0.164 + j * 0.31, 1.12, 0.406, 0.296, 0.566, Stone, Skin.Stone, 0.67)
    return
  }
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
    m.cylinder(1.123, -0.029, -1.45, 0.299, 0.274, 0.493, Dark, 11, Skin.Wood)
    m.cylinder(1.123, 0.463, -1.45, 0.25, 0.251, 0.015, 0xd0a367, 11)
    m.beam([1.028, 0.512, -1.5], [1.349, 0.934, -1.5], 0.059, Oak)
    m.box(1.027, 0.585, -1.51, 0.211, 0.157, 0.073, Metal)
  }
  if (k === 'bakery') {
    crate(m, 1.317, 0.012, -1.324, 0.98)
    m.blob(1.261, 0.488, -1.316, 0.171, 0.12, 0.247, Cream)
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
  for (const i of [-1, 1]) {
    const x = i * (w / 2 - 0.218)
    m.box(x, 0.106, -d / 2 - 0.161, 0.63, 0.248, 0.239, 0xa45b3e, Skin.Board)
    flowers(m, x, 0.235, -d / 2 - 0.159, 13, 57 + id)
    const n = 2 + (id % 3)
    for (let j = 0; j < n; j++)
      m.blob(i * (w / 2 - 0.116), 0.39 + j * 0.167, -d / 2 - 0.134, 0.138, 0.185, 0.127, Leaf)
  }
}
