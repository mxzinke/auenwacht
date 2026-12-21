import type { Land } from './land'
import { dist, homes, radius, segment, type Point, type State } from '../state'
import { arch, barrel, fence, HouseKit, lantern } from './details'
import type { Kit, Vec } from './kit'
import { banner, Cream, Dark, Gold, Leaf, Metal, Oak, tint, Wood } from './palette'
import { Random, tau } from './random'
import { Skin } from './materials'

export interface Fair {
  center: Point
  size: number
  wedding: boolean
}

// A travelling court needs a visible clearing. Keep the same site during
// the celebration unless a new house or stretch of wall crosses the green.
export function fairground(land: Land, s: State, prior?: Fair): Fair | undefined {
  const feast = s.realm?.feast
  if (!feast) return
  const wedding = feast.house !== null
  const { buildings, walls } = s.towns[0]
  function space(p: Point) {
    const y = land.y(...p)
    if (y < 0.36 || y > 4 || land.zone(...p) === 6) return 0
    let clear = 4.5
    for (const b of buildings) if (b) clear = Math.min(clear, dist(p, b.at) - radius(b.kind) - 0.25)
    for (const w of walls) clear = Math.min(clear, segment(p, w.a, w.b) - 0.6)
    if (clear < 2.8) return 0
    for (const place of land.march!.places) clear = Math.min(clear, dist(p, place.at) - 3.5)
    for (let i = 0; i < 12; i++) {
      const a = (i * tau) / 12
      const x = p[0] + Math.sin(a) * clear * 0.79,
        z = p[1] + Math.cos(a) * clear * 0.79
      if (Math.abs(land.y(x, z) - y) > 0.29 || land.y(x, z) < 0.23) return 0
    }
    return Math.min(1, clear / 4.5)
  }
  if (prior && prior.wedding === wedding && space(prior.center) >= prior.size) return prior
  let best = -Infinity,
    fair: Fair | undefined
  const gate = homes[0]
  for (let n = 0; n < 28; n++) {
    const d = 8.5 + n * 1.35
    for (let j = 0; j < 38; j++) {
      const a = ((j + 0.37 * n) * tau) / 38
      const center: Point = [gate[0] + Math.sin(a) * d, gate[1] + Math.cos(a) * d]
      const size = space(center)
      if (!size) continue
      const score = size * 44 + Math.cos(a) * 3.25 - d + Math.min(3, land.pathDistance(center, 4)) * 0.41
      if (score > best) {
        best = score
        fair = { center, size, wedding }
      }
    }
    if (fair?.size === 1 && n >= 4) break
  }
  return fair
}
const scarlet = 0xa82038
function pennants(m: HouseKit, a: Vec, b: Vec, colour: number, n: number) {
  function cord(t: number): Vec {
    return [
      a[0] + (b[0] - a[0]) * t,
      a[1] + (b[1] - a[1]) * t - 0.293 * Math.sin(t * Math.PI),
      a[2] + (b[2] - a[2]) * t,
    ]
  }
  for (let i = 0; i < n; i++) {
    const left = cord(i / n),
      right = cord((i + 1) / n),
      mid = cord((i + 0.5) / n)
    m.beam(left, right, 0.018, Oak)
    const [x, y, z] = mid
    const c = [Gold, colour, Cream, banner(0)][i % 4]
    const tip: Vec = [x + 0.039, y - 0.259 - 0.039 * Math.sin(i), z + 0.083]
    m.tri(left, right, tip, c)
    m.tri(cord((i + 0.25) / n), cord((i + 0.75) / n), [tip[0] - 0.008, tip[1] + 0.081, tip[2] - 0.017], tint(c, 1.3))
  }
}
function table(m: HouseKit, x: number, z: number, angle: number, colour: number, rich: boolean) {
  m.at(x, 0, z, angle, () => {
    for (const d of [-1, 1]) {
      for (const e of [-1, 1]) {
        m.box(1.13 * d, 0.161, e * 0.268, 0.091, 0.734, 0.088, Dark, Skin.Wood)
        m.box(1.11 * d, 0.076, e * 0.697, 0.117, 0.434, 0.126, Wood)
      }
      m.box(0, 0.29, d * 0.697, 2.77, 0.091, 0.179, Oak, Skin.Board)
    }
    m.box(0, 0.5, 0, 2.83, 0.083, 0.792, Oak, Skin.Board)
    m.box(0, 0.549, 0, 2.861, 0.037, 0.817, Cream)
    for (const d of [-1, 1]) {
      m.box(0, 0.456, 0.41 * d, 2.87, 0.201, 0.019, Cream)
      m.box(0, 0.403, 0.422 * d, 2.87, 0.038, 0.018, colour)
    }
    m.box(0, 0.573, 0, 2.865, 0.013, 0.234, colour)
    for (let j = 0; j < 5; j++) {
      const u = (j - 2) * 0.538
      m.cylinder(u, 0.578, 0, 0.148, 0.161, 0.025, Gold, 10)
      m.blob(u, 0.637, 0, 0.138, 0.093, 0.106, j % 2 === 0 ? 0xb96424 : 0x822c25)
      for (const d of [-1, 1]) {
        m.cylinder(u, 0.566, d * 0.267, 0.088, 0.096, 0.019, Cream, 10)
        m.cylinder(u - 0.168, 0.568, d * 0.242, 0.034, 0.051, 0.098, Gold, 7)
        if (rich) {
          m.cylinder(u - 0.168, 0.667, d * 0.242, 0.038, 0.038, 0.005, scarlet, 7)
          m.box(u + 0.132, 0.575, d * 0.257, 0.016, 0.018, 0.116, Metal)
        }
      }
    }
  })
}
function bower(m: HouseKit, rich: boolean) {
  const r = new Random(193)
  const z = -1.52
  for (const s of [-1, 1]) {
    m.box(s * 1.08, 0.61, z, 0.145, 1.96, 0.144, Wood, Skin.Wood)
    m.box(s * 1.08, 0.039, z, 0.401, 0.366, 0.401, Dark, Skin.Board)
    m.box(s * 1.08, 0.932, z + 0.084, 0.164, 1.376, 0.019, scarlet)
    m.box(s * 1.08, 1.353, z + 0.097, 0.169, 0.069, 0.018, Gold)
    m.box(s * 1.08, 0.528, z + 0.097, 0.169, 0.054, 0.018, Gold)
    lantern(m, 1.08 * s, 1.532, z + 0.22)
  }
  arch(m, 0, 1.51, z, 1.011, 0.169, 0.169, 15, Oak, 0.834)
  const n = rich ? 82 : 43
  for (let j = 0; j < n; j++) {
    const a = (j / (n - 1)) * Math.PI
    const x = Math.cos(a) * 1.084,
      y = 1.5 + Math.sin(a) * 0.936
    const dz = r.n(0.032, 0.16)
    m.blob(x, y, z + dz, 0.143, 0.123, 0.122, tint(Leaf, r.n(0.71, 1.49)), 0.51)
    const rose = r.pick([0xffdf8d, 0xbc1635, 0xeca5aa, 0xfffcf4, 0xe3385d])
    m.blob(x + r.n(-0.067, 0.067), y + r.n(-0.068, 0.068), z + dz + 0.121, 0.057, 0.061, 0.06, rose)
  }
  for (const d of [-1, 1]) {
    const x = d * 0.105,
      y = 2.15
    for (let i = 0; i < 15; i++) {
      const at = (a: number): Vec => [x + Math.sin(a) * 0.16, y + Math.cos(a) * 0.16, z + 0.168 + 0.016 * d]
      m.beam(at((tau * i) / 15), at((tau * (i + 1)) / 15), 0.034, Gold)
    }
  }
  for (let i = 0; i < 60; i++) {
    const x = r.n(-1.27, 1.27),
      z1 = r.n(-1.16, 2.81)
    m.tri(
      [x - 0.056, 0.032, z1],
      [x, 0.052, z1 + 0.065],
      [x + 0.043, 0.055, z1 - 0.015],
      r.pick([0xffdbac, 0xe54465, 0xffdae5])
    )
  }
}
function lists(m: HouseKit) {
  for (const i of [-1, 1]) {
    fence(m, [i * 1.864, 0, -2.16], [i * 1.864, 0, 2.16])
    m.box(i * 1.85, 0.342, 0, 0.049, 0.424, 1.06, banner(i === 1 ? 0 : 1))
    m.box(i * 1.85, 0.296, 0, 0.077, 0.081, 1.086, Gold)
    m.box(i * 1.85, 0.34, 0, 0.077, 0.415, 0.081, Gold)
    m.box(i * 0.85, 0.5, -2.52, 0.083, 1.27, 0.086, Oak)
    for (let j = 0; j < 4; j++)
      m.blob(
        i * 0.85,
        1.05,
        -2.49 + 0.036 * j,
        0.402 - 0.103 * j,
        0.402 - 0.103 * j,
        0.06,
        [Cream, scarlet, Cream, Gold][j],
        0.7
      )
  }
  m.box(0, 0.244, -2.58, 0.44, 0.628, 0.44, Dark, Skin.Board)
  m.cylinder(0, 0.547, -2.58, 0.109, 0.13, 0.077, Gold)
  m.cylinder(0, 0.621, -2.58, 0.057, 0.039, 0.127, Gold)
  m.cylinder(0, 0.748, -2.58, 0.068, 0.186, 0.203, Gold)
}
export function feastHall(wedding: boolean, rich: boolean) {
  const m = new HouseKit()
  const cloth = wedding ? scarlet : banner(0)
  for (const d of [-1, 1]) {
    const x = d * 3.18
    for (const s of [-1, 1]) {
      m.box(x, 1, s * 2.35, 0.094, 2.52, 0.092, Wood, Skin.Wood)
      m.box(x, 1.814, s * 2.35, 0.115, 0.052, 0.11, Gold)
      lantern(m, x, 1.61, s * 2.35 + 0.098)
      if (s === -1) m.flag(x, 2.03, s * 2.35, 0.634, 0)
    }
    pennants(m, [x, 2.22, -2.35], [x, 2.22, 2.35], cloth, 12)
    table(m, x * 0.847, -0.14, (d * Math.PI) / 2, cloth, rich)
    barrel(m, x * 0.879, 0.012, 1.82, 1.37)
    barrel(m, x * 0.879 - 0.442 * d, 0, 1.994, 1.04)
    pennants(m, [x, 2.22, -2.35], [0, 2.75, -2.78], cloth, 9)
  }
  m.box(0, 1.347, -2.78, 0.09, 2.844, 0.097, Wood)
  m.flag(0, 2.66, -2.78, 0.871, 0)
  if (wedding) bower(m, rich)
  else lists(m)
  return m
}

// A wreath and a veil distinguish the pair from visitors in work clothes.
export function robes(bride: Kit, groom: Kit) {
  const silk = 0xffefcf
  bride.cylinder(0, 0.039, 0, 0.266, 0.126, 0.408, silk, 14, Skin.Plain, 0.7)
  bride.cylinder(0, 0.066, 0, 0.268, 0.256, 0.024, Gold, 14)
  bride.cylinder(0, 0.422, 0, 0.148, 0.152, 0.036, Gold, 12)
  bride.cylinder(0, 0.921, 0, 0.15, 0.148, 0.059, 0x598733, 11)
  for (let i = 0; i < 13; i++) {
    const a = (tau * i) / 13
    bride.blob(
      0.142 * Math.sin(a),
      0.949,
      0.142 * Math.cos(a),
      0.043,
      0.045,
      0.045,
      [scarlet, 0xe57678, 0xfffcde][i % 3]
    )
  }
  bride.quad([-0.183, 0.272, -0.255], [0.188, 0.268, -0.271], [0.125, 0.924, -0.078], [-0.125, 0.924, -0.078], silk)
  for (const s of [-1, 1]) {
    groom.quad([s * 0.187, 0.661, 0.01], [s * 0.238, 0.212, -0.186], [0, 0.144, -0.269], [0, 0.632, -0.114], scarlet)
    groom.blob(s * 0.136, 0.642, 0.041, 0.09, 0.063, 0.078, Gold)
  }
  groom.cylinder(0, 0.903, 0, 0.156, 0.154, 0.072, Gold, 12)
  groom.cylinder(0, 0.919, 0, 0.14, 0.08, 0.102, scarlet, 12)
  for (let j = 0; j < 7; j++) {
    const a = (tau * j) / 7
    groom.blob(Math.sin(a) * 0.143, 0.978, Math.cos(a) * 0.143, 0.025, 0.048, 0.025, Gold)
  }
  groom.box(0, 0.511, 0.147, 0.05, 0.22, 0.022, Gold)
}
export function tourneySword() {
  const m = new HouseKit()
  m.box(0, -0.076, 0, 0.039, 0.249, 0.042, Oak)
  m.box(0, 0.05, 0, 0.26, 0.047, 0.067, Gold)
  m.box(0, 0.395, 0, 0.072, 0.647, 0.04, 0xd4e7ef)
  m.tri([-0.038, 0.699, 0.02], [0.038, 0.699, 0.02], [0, 0.839, 0.012], 0xd4e7ef)
  m.box(0, 0.38, 0.023, 0.011, 0.59, 0.011, Metal)
  m.blob(0, -0.205, 0, 0.05, 0.05, 0.05, Gold)
  return m
}
