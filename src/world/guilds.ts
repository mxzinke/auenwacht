import { barrel } from './details'
import { type Kit, type Vec } from './kit'
import { Skin } from './materials'
import { Dark, Ink, Cream, Gold, Metal, Oak, Stone, Wood, tint } from './palette'
import { Random, tau } from './random'
import { entrance } from './gable'

// A sign hangs perpendicular to the row, so a traveller sees its mark
// walking in either direction. The real tools below fit under the jetty.
const colours = [0x234f48, 0x923829, 0x304c70]

function rim(m: Kit, r: number, w: number, col: number, n = 20) {
  const edge = (i: number): Vec => [Math.cos((tau * i) / n) * r, Math.sin((tau * i) / n) * r, 0]
  for (let i = 0; i < n; i++) m.tube(edge(i), edge(i + 1), w, w, col, Skin.Plain, 6, false)
}
function spokes(m: Kit, r: number, sign: boolean) {
  const w = r * 0.058
  rim(m, r, w * 1.42, sign ? Gold : Metal, sign ? 16 : 24)
  if (!sign) rim(m, r - w * 1.38, w * 1.36, Oak, 24)
  const n = sign ? 8 : 12
  for (let j = 0; j < n; j++) {
    const c = Math.cos((tau * j) / n),
      s = Math.sin((tau * j) / n)
    m.tube([0, 0, 0], [r * c, r * s, 0], w * 1.11, w * 0.82, sign ? Gold : Oak, Skin.Wood, 6, false)
  }
  m.tube([0, 0, -r * 0.22], [0, 0, r * 0.22], r * 0.211, r * 0.192, sign ? Cream : Wood, Skin.Wood, 10)
  if (!sign) m.tube([0, 0, r * 0.185], [0, 0, r * 0.279], r * 0.114, r * 0.096, Metal)
}
function signwork(m: Kit, i: number) {
  if (i === 1) {
    spokes(m, 0.143, true)
    return
  }
  if (i === 0) {
    // Gilded tankard, loop handle and a high crown of foam.
    m.box(-0.021, -0.014, 0, 0.139, 0.191, 0.019, Gold)
    for (const y of [-0.105, 0.075]) m.box(-0.021, y, 0.005, 0.177, 0.024, 0.021, Cream)
    for (let j = -1; j < 2; j++) {
      m.box(-0.021 + j * 0.038, -0.014, 0.011, 0.008, 0.155, 0.008, 0xb07427)
      m.blob(-0.026 + j * 0.057, 0.091, 0.022, 0.045, 0.045 + (1 - Math.abs(j)) * 0.021, 0.023, 0xffefd0)
    }
    const p = (n: number): Vec => [
      0.05 + 0.084 * Math.sin((n * Math.PI) / 10),
      -0.01 + 0.064 * Math.cos((n * Math.PI) / 10),
      0,
    ]
    for (let j = 0; j < 10; j++) m.tube(p(j), p(j + 1), 0.012, 0.012, Gold, Skin.Plain, 6, false)
  } else {
    m.beam([-0.102, -0.106, 0], [0.102, 0.115, 0], 0.026, Cream)
    m.beam([0.012, 0.161, 0], [0.158, 0.032, 0], 0.062, Gold)
    m.beam([0.095, -0.124, 0.011], [-0.11, 0.095, 0.011], 0.023, Gold)
    m.beam([-0.126, 0.121, 0.011], [-0.109, 0.091, 0.011], 0.045, Cream)
    m.beam([0.021, -0.131, 0.012], [0.107, -0.048, 0.012], 0.013, Gold)
  }
}
function shingle(m: Kit, trade: number, direction: number) {
  const col = colours[trade]
  m.box(0, 0, 0.28, 0.044, 0.061, 0.783, Ink)
  m.tube([0, -0.224, -0.032], [0, 0.001, 0.402], 0.021, 0.021, Ink)
  m.blob(0, 0, 0.681, 0.039, 0.043, 0.039, Gold)
  m.at(0, -0.334, 0.453, -direction * 1.17, () => {
    for (const i of [-1, 1])
      m.tube([i * 0.096, 0.319, -0.035 * i * direction], [i * 0.096, 0.165, 0], 0.009, 0.009, Metal)
    m.tube([0, 0, -0.037], [0, 0, 0.037], 0.222, 0.222, Gold, Skin.Plain, 16)
    m.tube([0, 0, -0.043], [0, 0, 0.043], 0.201, 0.201, col, Skin.Board, 16)
    for (const z of [-1, 1]) m.at(0, 0, 0.052 * z, z < 0 ? Math.PI : 0, () => signwork(m, trade))
    m.finish(k => rim(k, 0.222, 0.012, Dark, 16))
  })
}
// Stripes are curved over the awning bracket. Keep the street and the
// household door unobstructed when a customer joins the lane.
function shade(m: Kit, trade: number) {
  const width = 1.026
  const edge = (x: number, t: number): Vec => [x, 1.298 - 0.194 * t - 0.048 * Math.sin(Math.PI * t), 0.103 + t * 0.62]
  for (const x of [-0.484, 0.484]) {
    m.beam([x, 0.88, 0.054], [x, 1.102, 0.724], 0.035, Oak)
  }
  for (let i = 0; i < 7; i++) {
    const x = width * (i / 7 - 0.5),
      right = x + width / 7
    const c = i % 2 ? Cream : colours[trade]
    for (let j = 0; j < 4; j++)
      m.quad(edge(x, (j + 1) / 4), edge(right, (j + 1) / 4), edge(right, j / 4), edge(x, j / 4), c, Skin.Fabric)
    const tip = (u: number): Vec => [u, 0.993, 0.716]
    m.quad(tip(x), tip(right), edge(right, 1), edge(x, 1), c, Skin.Fabric)
    m.tri(tip(x), [(x + right) / 2, 0.94, 0.717], tip(right), c, Skin.Fabric)
  }
  m.beam(edge(-0.542, 1), edge(0.542, 1), 0.033, Dark)
}
export function storefront(m: Kit, trade: number, id: number, urban: boolean) {
  const x = urban ? -entrance(id) : 0.548
  const sign = Math.sign(x)
  const front = urban ? 1.038 : 1.168
  m.at(1.075 * sign, urban || id % 2 ? 1.991 : 1.406, front + 0.037, 0, () => shingle(m, trade, sign))
  m.at(x, 0, front, 0, () => {
    shade(m, trade)
    if (trade === 0) {
      barrel(m, 0.245, 0.014, 0.219, 1.136)
      barrel(m, -0.175, 0.017, 0.243, 0.782)
      m.finish(k => {
        k.cylinder(0.236, 0.541, 0.22, 0.059, 0.074, 0.115, 0xb27540, 10, Skin.Wood)
        k.cylinder(0.236, 0.651, 0.22, 0.073, 0.073, 0.014, Cream, 10)
        k.tube([0.245, 0.24, 0.415], [0.245, 0.24, 0.507], 0.031, 0.02, Gold)
        k.cylinder(0.245, 0.209, 0.499, 0.016, 0.017, 0.091, Gold, 8)
      })
    } else if (trade === 1) {
      m.box(0, 0.154, 0.181, 0.742, 0.289, 0.313, Dark, Skin.Board)
      m.box(0, 0.318, 0.188, 0.769, 0.05, 0.334, Oak, Skin.Wood)
      m.at(0, 0.341, 0.409, -0.11, () => {
        spokes(m, 0.301, false)
        m.finish(k => {
          for (let i = 0; i < 5; i++)
            k.beam([-0.267, 0.01 + i * 0.024, -0.244], [0.167, 0.007 + i * 0.022, -0.131], 0.027, Oak)
        })
      })
    } else {
      const random = new Random(31 + id)
      for (let j = 0; j < 2; j++)
        for (let i = 0; i < 2; i++) {
          const w = i + j === 0 ? 0.332 : 0.302
          m.box(
            (i - 0.5) * 0.341 + j * 0.012,
            0.121 + j * 0.18,
            0.209,
            w,
            0.176,
            0.32,
            tint(Stone, random.n(0.86, 1.19)),
            Skin.Stone,
            0.797
          )
        }
      m.finish(k => {
        for (let i = 0; i < 11; i++)
          k.blob(
            random.n(-0.346, 0.294),
            0.041,
            random.n(0.335, 0.494),
            0.049,
            0.021,
            0.043,
            tint(Stone, random.n(0.83, 1.25)),
            Skin.Stone
          )
        k.beam([-0.251, 0.437, 0.086], [0.204, 0.442, 0.271], 0.033, Oak)
        k.beam([0.229, 0.459, 0.203], [0.169, 0.461, 0.336], 0.074, Metal)
      })
    }
  })
}
