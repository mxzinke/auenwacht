import { wheel } from './details'
import { type Kit, type Vec } from './kit'
import { Skin } from './materials'
import { Dark, Ink, Cream, Gold, Metal, Oak, tint } from './palette'
import { Random, tau } from './random'
import { hewn, rubble } from './sculpt'
import { entrance } from './gable'

// A sign hangs perpendicular to the row, so a traveller sees its mark
// walking in either direction. The real tools below fit under the jetty.
const colours = [0x234f48, 0x923829, 0x304c70]

function rim(m: Kit, r: number, w: number, col: number, n = 20) {
  const edge = (i: number): Vec => [Math.cos((tau * i) / n) * r, Math.sin((tau * i) / n) * r, 0]
  for (let i = 0; i < n; i++) m.tube(edge(i), edge(i + 1), w, w, col, Skin.Plain, 6, false)
}
/** The wainwright's mark: a small gilded wheel. */
function spokes(m: Kit, r: number) {
  const w = r * 0.058
  rim(m, r, w * 1.42, Gold, 16)
  for (let j = 0; j < 8; j++) {
    const a = (tau * j) / 8
    m.tube([0, 0, 0], [r * Math.cos(a), r * Math.sin(a), 0], w * 1.11, w * 0.82, Gold, Skin.Plain, 6, false)
  }
  m.tube([0, 0, -r * 0.22], [0, 0, r * 0.22], r * 0.211, r * 0.192, Cream, Skin.Wood, 10)
}
function signwork(m: Kit, i: number) {
  if (i === 1) {
    spokes(m, 0.143)
    return
  }
  if (i === 0) {
    // The butcher's mark: a gilded cleaver over a ham.
    m.box(-0.03, 0.045, 0, 0.17, 0.11, 0.018, Gold)
    m.box(0.058, 0.096, 0.004, 0.012, 0.012, 0.02, Cream)
    m.box(-0.112, 0.045, 0.006, 0.012, 0.11, 0.02, 0xfff1c8)
    m.beam([0.055, 0.045, 0], [0.16, 0.035, 0], 0.03, 0x6b3f22)
    m.blob(-0.02, -0.085, 0.006, 0.085, 0.055, 0.02, 0xa8473a)
    m.blob(-0.055, -0.088, 0.012, 0.035, 0.03, 0.018, 0xe8c9a8)
    m.beam([0.06, -0.08, 0.006], [0.125, -0.07, 0.006], 0.026, Cream)
    m.blob(0.135, -0.068, 0.006, 0.02, 0.02, 0.015, Cream)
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
      // A chopping block, and a rail of hams and sausages under the awning.
      m.cylinder(0.22, 0, 0.3, 0.15, 0.16, 0.42, 0x8a6440, 10, Skin.Wood)
      m.cylinder(0.22, 0.42, 0.3, 0.15, 0.15, 0.012, 0xc9a77a, 10)
      m.box(-0.15, 0.2, 0.28, 0.42, 0.04, 0.24, Oak, Skin.Wood)
      for (const x of [-0.33, 0.03]) m.box(x, 0.1, 0.28, 0.04, 0.2, 0.2, Oak, Skin.Wood)
      m.beam([-0.44, 0.98, 0.5], [0.44, 0.98, 0.5], 0.025, Dark)
      m.finish(k => {
        k.box(0.2, 0.47, 0.3, 0.12, 0.08, 0.012, Metal)
        k.beam([0.26, 0.47, 0.3], [0.38, 0.45, 0.32], 0.025, 0x6b3f22)
        for (let j = 0; j < 2; j++) {
          const x = -0.32 + j * 0.2
          k.tube([x, 0.98, 0.5], [x, 0.9, 0.5], 0.006, 0.006, 0xb79a68, Skin.Plain, 4)
          k.blob(x, 0.8, 0.5, 0.06, 0.1, 0.055, tint(0x9a4a35, 1 - j * 0.08))
          k.blob(x, 0.72, 0.5, 0.025, 0.025, 0.025, 0xe8d4b8)
        }
        for (let j = 0; j < 5; j++) {
          const x = 0.06 + j * 0.07
          k.tube(
            [x, 0.98, 0.5],
            [x + 0.01, 0.8 - (j % 2) * 0.05, 0.5],
            0.022,
            0.02,
            j % 2 ? 0x8a3a2e : 0xa0503a,
            Skin.Plain,
            6
          )
        }
        k.box(-0.15, 0.24, 0.28, 0.3, 0.04, 0.16, 0xb8584a)
      })
    } else if (trade === 1) {
      m.box(0, 0.154, 0.181, 0.742, 0.289, 0.313, Dark, Skin.Board)
      m.box(0, 0.318, 0.188, 0.769, 0.05, 0.334, Oak, Skin.Wood)
      m.at(0, 0.341, 0.409, -0.11, () => {
        // A finished wheel waits in front, its successor leans half spoked.
        wheel(m, 0, 0, 0.02, 0.301)
        m.finish(k => {
          wheel(k, 0.31, 0.05, -0.16, 0.26, 6, -1, 0.5)
          for (let i = 0; i < 5; i++)
            k.beam([-0.267, 0.01 + i * 0.024, -0.244], [0.167, 0.007 + i * 0.022, -0.131], 0.027, Oak)
        })
      })
    } else {
      // The mason's banker: rough ashlar below, a dressed block on top.
      const random = new Random(31 + id)
      for (let i = 0; i < 2; i++)
        hewn(m, (i - 0.5) * 0.36, 0, 0.21, 0.34, 0.2, 0.33, 0, tint(0xb0a48f, random.n(0.86, 1.1)), i + id)
      hewn(m, 0.02, 0.2, 0.2, 0.44, 0.2, 0.3, 0.06, 0xc3b79f, 5 + id)
      m.finish(k => {
        rubble(k, 0, 0, 0.42, 0.42, 0.13, 12, 0xb9ad97, id + 2)
        k.beam([-0.251, 0.437, 0.086], [0.204, 0.442, 0.271], 0.033, Oak)
        k.beam([0.229, 0.459, 0.203], [0.169, 0.461, 0.336], 0.074, Metal)
      })
    }
  })
}
