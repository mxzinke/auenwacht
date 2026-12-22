import { HouseKit, arch, chimney, door, lantern, planter, spall, windowBox } from './details'
import type { Vec } from './kit'
import { Skin } from './materials'
import { Dark, Gold, Metal, Oak, Wood, tint } from './palette'
import { log } from './props'
import { ridge, roofPlane } from './shingles'
import { Random, hash, tau } from './random'
import { clamp } from '../state'
import { blend, hewn } from './sculpt'

// Shared walls stay blank. The two outer elevations of a row have their
// own windows. Joining or splitting two rows changes the exposed sides.
const rows = [
  [0xefd6a8, 0xa4472d, 0x446450],
  [0xd6ac78, 0x45596b, 0x793f30],
  [0xeeddb7, 0xb35832, 0x365466],
  [0xf3cb8b, 0x8e3924, 0x536d46],
  [0xe4c6a9, 0x556376, 0x7d483d],
  [0xe7d2a4, 0x9e4724, 0x4e6f70],
  [0xe9a46e, 0x8c412f, 0x504635],
]

export const entrance = (id: number) => (id % 3 === 0 ? 0.533 : -0.536)

export function gable(id: number, ornate = true, ends = [-1, 1], shop = false) {
  const m = new HouseKit(),
    r = new Random(id * 37879 + 105)
  const [lime, tile, shutters] = rows[id % rows.length]
  const step = id % 5 === 1,
    bay = !step && id % 4 === 0
  const beam = tint(Wood, r.n(0.812, 1.14)),
    trim = tint(Oak, r.n(0.813, 1.14))
  const h = r.n(2.511, 2.77),
    rise = r.n(1.151, 1.522),
    peak = h + rise
  // Party walls stand straight, only the ridge has sunk behind the gable.
  const sag = r.n(0.03, 0.085)
  m.bend = ([x, y, z]) => [x, y - sag * clamp((y - h) / rise) * Math.max(0, 1 - (z / 1.1) ** 2), z]
  const masonry = step ? 0xa35a3d : lime
  const skin = tile === 0x45596b || tile === 0x556376 ? Skin.Slate : Skin.Tile
  const stone = step || id % 7 === 4
  const gate = entrance(id),
    direction = Math.sign(gate)
  m.box(0, -0.214, 0, 2.417, 0.97, 2.024, 0x978573, Skin.Stone, 0.46)
  m.box(0, 0.757, 0, 2.373, 1.06, 1.946, stone ? 0xccb59b : lime, stone ? Skin.Stone : Skin.Plaster, 0.764)
  m.box(0, 1.256, 0, 2.411, 0.132, 2.166, Dark, Skin.Wood)
  m.box(0, (h + 1.285) * 0.5, 0, 2.425, h - 1.249, 2.121, masonry, step ? Skin.Stone : Skin.Plaster, 0.759)
  // The door is offset away from the little street-facing workbench.
  door(m, gate, 0.031, 1.008, 0.648, 1.012, id % 2 ? shutters : trim)
  lantern(m, 0.054 * direction, 1.016, 1.144)
  windowBox(m, -gate, 0.768, 1.007, 0.519, 0.481, stone ? 0 : shutters, step)
  if (ornate) {
    if (step) arch(m, gate, 0.945, 1.047, 0.41, 0.074, 0.132, 9, 0xc79962, 0.134)
    if (!shop && hash(id, 47) > 0.622) {
      m.at(-0.734 * direction, 0, 1.38, 0, () => {
        for (const n of [-1, 1]) {
          m.box(0.209 * n, 0.104, 0, 0.066, 0.247, 0.199, Wood, Skin.Wood)
          m.box(0, 0.229, n * 0.052, 0.61, 0.039, 0.096, Oak, Skin.Board)
        }
      })
    }
    if (!shop && id % 3 === 1) planter(m, -gate, 0.433, 1.172)
    else if (!shop) {
      m.box(-gate, 0.411, 1.143, 0.759, 0.057, 0.342, trim, Skin.Wood)
      for (const n of [-1, 1]) {
        const x = -gate + n * 0.293
        m.beam([x, 0.184, 1.024], [x, 0.398, 1.256], 0.06, Wood)
      }
      if (id % 3 === 2)
        for (let i = 0; i < 4; i++) {
          const x = -gate + (i - 1.5) * 0.136,
            k = i % 2
          m.cylinder(x, 0.444, 1.169, 0.052, 0.071, 0.124 + k * 0.032, 0x9d5537, 9)
          m.cylinder(x, 0.565 + k * 0.032, 1.169, 0.071, 0.041, 0.046, 0xbc683d, 9)
          m.cylinder(x, 0.603 + k * 0.032, 1.169, 0.052, 0.052, 0.018, 0xd39869, 9)
        }
    }
  }
  // Quoins: every corner of the footing is one large dressed stone.
  if (ornate)
    m.finish((k, royal) => {
      const q = new Random(id * 71)
      for (const sx of [-1, 1])
        for (const sz of [-1, 1])
          for (let j = 0; j < (royal ? 2 : 1); j++)
            hewn(
              k,
              sx * (1.15 - 0.05 * (j % 2)),
              j * 0.17 - 0.03,
              sz * (0.96 - 0.05 * ((j + 1) % 2)),
              j % 2 ? 0.34 : 0.22,
              0.165,
              j % 2 ? 0.2 : 0.32,
              0,
              q.pick([0xa8987f, 0x978a7a, 0xb5a58b]),
              id + j + sx * 3 + sz
            )
    })
  // Carved corbels carry the projecting beams of the first storey.
  for (const end of [0, Math.PI])
    m.at(0, 0, 0, end, () => {
      const front = end === 0
      for (let i = -2; i <= 2; i++) {
        const x = i * 0.558
        m.box(x, 1.195, 1.037, 0.115, 0.143, 0.302, trim, Skin.Wood)
        if (ornate) {
          m.beam([x, 0.989, 0.985], [x, 1.183, 1.13], 0.083, beam)
        }
      }
      for (const s of [-1, 1]) {
        m.box(1.134 * s, 0.693, 0.991, 0.116, 1.222, 0.105, beam, Skin.Wood)
        if (!front) windowBox(m, s * 0.564, 0.743, 1.018, 0.397, 0.418, shutters, false, (id + s) % 4 === 0)
        if (!bay || !front)
          windowBox(
            m,
            s * 0.544,
            1.916,
            1.098,
            0.431,
            step ? 0.491 : 0.625,
            step ? 0 : shutters,
            step,
            (id + (front ? 1 : 3) + s) % 4 === 0
          )
        if (front && ornate && !bay && !step && id % 2 === 1) planter(m, s * 0.544, 1.51, 1.218)
      }
      if (!step) {
        for (const x of [-1.141, 0, 1.141]) m.box(x, (1.25 + h) * 0.5, 1.09, 0.108, h - 1.197, 0.094, beam, Skin.Wood)
        m.box(0, 0.638, 0.991, 0.096, 1.221, 0.084, Wood, Skin.Wood)
        for (const s of [-1, 1]) {
          m.beam([s * 1.14, 1.322, 1.11], [s * 0.75, 1.553, 1.11], 0.074, trim)
          m.beam([s * 1.14, h - 0.015, 1.11], [s * 0.813, h - 0.292, 1.11], 0.072, beam)
          m.beam([s * 0.053, 1.337, 1.114], [s * 0.399, 1.556, 1.11], 0.063, beam)
        }
      } else {
        for (const s of [-1, 1]) m.box(1.119 * s, 1.911, 1.063, 0.181, 1.26, 0.121, 0xd7ac78, Skin.Stone)
      }
      for (const y of [1.32, h - 0.036])
        m.box(0, y, 1.069, 2.441, 0.106, 0.174, step ? 0xd4a17b : Dark, step ? Skin.Stone : Skin.Wood)
      // The stone merchants' gables step above the tiles. Timber gables
      // project over the street and carry a small winch or a carved star.
      const face = step ? 1.196 : 1.074
      m.tri(
        [-1.188, h - 0.079, face],
        [1.188, h - 0.079, face],
        [0, peak, face],
        masonry,
        step ? Skin.Stone : Skin.Plaster,
        [0.94, 0.97, 0.61]
      )
      if (step) {
        for (let i = -4; i <= 4; i++) {
          const y = peak + 0.239 - Math.abs(i) * (rise + 0.039) * 0.227
          m.box(i * 0.261, (h + y) * 0.5 - 0.04, 1.177, 0.263, y - h + 0.091, 0.129, masonry, Skin.Stone)
          m.box(i * 0.261, y, 1.177, 0.289, 0.076, 0.209, 0xd3a782, Skin.Plaster)
        }
        windowBox(m, 0, h + 0.393, 1.256, 0.337, 0.421, 0, true)
        for (const s of [-1, 1]) {
          m.box(s * 0.532, h + 0.301, 1.249, 0.134, 0.391, 0.038, 0x4c3a2f)
          arch(m, s * 0.532, h + 0.482, 1.262, 0.073, 0.04, 0.05, 7, 0xdcbf9a)
        }
      } else {
        for (const s of [-1, 1]) {
          m.beam([s * 1.174, h - 0.067, 1.104], [0, peak, 1.104], 0.123, Dark)
          m.beam([s * 1.034, h + 0.021, 1.103], [s * 0.387, h + 0.432, 1.103], 0.074, trim)
          m.box(s * 0.374, h + rise * 0.315, 1.104, 0.081, rise * 0.655, 0.081, beam, Skin.Wood)
        }
        m.box(0, h + rise * 0.594, 1.107, 0.988, 0.082, 0.084, beam, Skin.Wood)
        m.box(0, peak - rise * 0.189, 1.094, 0.083, rise * 0.388, 0.091, Wood, Skin.Wood)
        if (id % 3 === 0 && front) {
          m.box(0, h + 0.295, 1.092, 0.55, 0.586, 0.071, shutters, Skin.Board, 0.667)
          m.beam([-0.232, h + 0.055, 1.139], [0.231, h + 0.532, 1.139], 0.054, trim)
          m.box(0, h + 0.762, 1.324, 0.114, 0.108, 0.611, Dark, Skin.Wood)
          m.tube([0, h + 0.737, 1.561], [0, h + 0.265, 1.561], 0.014, 0.014, 0xaa884a, Skin.Plain, 5)
          m.tube([-0.035, h + 0.672, 1.557], [0.035, h + 0.672, 1.557], 0.066, 0.066, Metal, Skin.Plain, 8)
        } else windowBox(m, 0, h + 0.323, 1.112, 0.352, 0.387)
      }
    })
  if (bay) {
    m.box(0, 1.942, 1.168, 1.643, 1.008, 0.305, trim, Skin.Wood)
    for (let i = -1; i <= 1; i++) windowBox(m, 0.525 * i, 1.984, 1.352, 0.306, 0.523)
    m.box(0, 1.456, 1.224, 1.814, 0.104, 0.471, Dark, Skin.Wood)
    for (const x of [-0.756, 0.756]) m.beam([x, 1.242, 1.014], [x, 1.476, 1.421], 0.095, beam)
    const top: Vec[] = [
      [-0.956, 2.376, 1.539],
      [0.956, 2.376, 1.539],
      [0.837, 2.598, 1.042],
      [-0.837, 2.598, 1.042],
    ]
    m.face(top, tile, skin)
    roofPlane(m, top[0], top[1], top[2], top[3], tile, skin, 23)
  }
  for (const s of [-1, 1]) {
    const d = step ? 1.154 : 1.239
    const a: Vec = [s * 1.183, h - 0.055, -s * d],
      b: Vec = [s * 1.183, h - 0.055, s * d],
      c: Vec = [0, peak, s * d],
      e: Vec = [0, peak, -s * d]
    for (let i = 0; i < 6; i++)
      m.quad(
        blend(a, b, i / 6),
        blend(a, b, (i + 1) / 6),
        blend(e, c, (i + 1) / 6),
        blend(e, c, i / 6),
        tile,
        skin,
        [0.78, 0.78, 1.02, 1.02]
      )
    roofPlane(m, a, b, c, e, tile, skin, id + s)
    m.beam(a, b, 0.096, Dark, 0.087)
    m.beam(a, e, 0.094, Dark, 0.114)
    m.beam(b, c, 0.094, Dark, 0.114)
    if (ends.includes(s))
      m.at(0, 0, 0, (s * Math.PI) / 2, () => {
        const side = s * direction
        m.box(0, 1.26, 1.217, 2.14, 0.135, 0.117, Dark, Skin.Wood)
        m.box(0, h - 0.065, 1.228, 2.24, 0.103, 0.097, trim, Skin.Wood)
        for (const x of [-0.984, 0, 0.984]) {
          m.box(x, 1.29, 1.217, 0.096, h - 0.05, 0.083, step ? 0xd4a17b : beam, step ? Skin.Stone : Skin.Wood)
          if (ornate) {
            m.box(x, 1.191, 1.293, 0.135, 0.129, 0.171, trim, Skin.Wood)
            m.beam([x, 0.945, 1.224], [x, 1.165, 1.331], 0.073, Wood)
          }
        }
        for (const wing of [-1, 1]) {
          if (!step) {
            m.beam([wing * 0.953, 1.325, 1.238], [wing * 0.664, 1.528, 1.238], 0.066, trim)
            m.beam([wing * 0.953, h - 0.049, 1.242], [wing * 0.712, h - 0.292, 1.242], 0.078, beam)
          }
          if (!step && (id + s * wing) % 3 === 0) spall(m, wing * 0.71, 1.42, 1.212, 0.12, lime, id + wing)
          windowBox(m, wing * 0.488, 1.933, 1.251, 0.361, 0.515, step ? 0 : shutters, step, (id + s + wing) % 3 === 0)
        }
        windowBox(m, side * 0.466, 0.737, 1.221, 0.356, 0.41, shutters, stone)
        if (ornate) {
          if (id % 3 === 0) planter(m, side * 0.488, 1.57, 1.358)
          m.box(-side * 0.494, 1.086, 1.286, 0.072, 0.054, 0.224, Dark, Skin.Wood)
          lantern(m, -side * 0.494, 0.934, 1.378)
          m.box(-side * 0.48, 0.027, 1.321, 0.802, 0.127, 0.258, Dark, Skin.Wood)
          for (let j = 0; j < 3; j++)
            for (let i = 0; i < 4 - j; i++) {
              const x = side * (-0.48 + 0.178 * (i + j * 0.5 - 1.5)),
                y = 0.179 + j * 0.154
              const z = 1.437 + 0.023 * Math.sin(i + id + j * 3)
              log(m, [x, y, 1.194], [x, y, z], 0.086, i * 3 + j * 7 + id, 8)
            }
        }
      })
  }
  for (let i = 0; i < 6; i++) m.box(0, peak + 0.022, (i - 2.5) * 0.403, 0.122, 0.094, 0.403, tile, skin)
  ridge(m, [0, peak + 0.012, -1.216], [0, peak + 0.012, 1.216], tile)
  chimney(m, r.pick([-0.489, 0.456]), h + 0.234, -0.529, rise + 0.039, id % 3 === 1)
  if (ornate && id % 3 !== 0 && !step)
    m.finish(k => {
      for (let j = 0; j < 8; j++) {
        const a = (j * tau) / 8
        k.beam([0, h + 0.891, 1.163], [0.103 * Math.sin(a), h + 0.891 + 0.103 * Math.cos(a), 1.163], 0.028, Gold)
      }
    })
  return m
}
