// Horse anatomy shared by the stable, draft horses, and armoured mounts.
// The long axis is +Z. One set of pivots serves every coat and harness.
import { Kit, type Vec } from './kit'
import { Skin } from './materials'
import { banner, Cream, Gold, Ink, tint } from './palette'
import { tau } from './random'

// Elliptical sections, from the ground up. Centres can drift to suggest a
// jaw, bent neck, toe, calf or chin. A fold carries across every section,
// including the contrasting band sewn into the hem.
type Section = [height: number, width: number, depth: number, front?: number, pleat?: number, offset?: number]
function tailor(k: Kit, rows: Section[], colour: number, n = 12, fabric = Skin.Plain, folds = 0) {
  const ring = rows.map(([y, w, d, z = 0, f = 0, x = 0]) =>
    Array.from({ length: n }, (_, i): Vec => {
      const a = (i * tau) / n
      const l = 1 + f * (0.67 * Math.sin(folds * a) + 0.19 * Math.sin(a * 3 + 1.6) + 0.14 * Math.sin(a * 5))
      return [x + Math.sin(a) * w * l, y, z + Math.cos(a) * d * l]
    })
  )
  const pos = (i: number, j: number) => ring[Math.max(0, Math.min(rows.length - 1, i))][(j + n) % n]
  const norm = ring.map((r, i) =>
    r.map((_, j): Vec => {
      const l = pos(i, j - 1),
        h = pos(i, j + 1),
        lo = pos(i - 1, j),
        hi = pos(i + 1, j)
      const dx = h[0] - l[0],
        dz = h[2] - l[2],
        dy = hi[1] - lo[1]
      const x = -dz * dy,
        y = dz * (hi[0] - lo[0]) - dx * (hi[2] - lo[2]),
        z = dx * dy
      const w = 1 / (Math.hypot(x, y, z) || 1)
      return [x * w, y * w, z * w]
    })
  )
  const denom = rows.at(-1)![0] - rows[0][0] || 1
  for (let i = 1; i < rows.length; i++) {
    const v0 = (rows[i - 1][0] - rows[0][0]) / denom,
      v1 = (rows[i][0] - rows[0][0]) / denom
    for (let j = 0; j < n; j++) {
      const b = (j + 1) % n,
        u0 = j / n,
        u1 = (j + 1) / n
      const ao = 0.69 + 0.31 * Math.sqrt(v0),
        light = 0.69 + 0.31 * Math.sqrt(v1)
      k.face(
        [ring[i - 1][j], ring[i - 1][b], ring[i][b], ring[i][j]],
        colour,
        fabric,
        [
          [u0, 1 - v0],
          [u1, 1 - v0],
          [u1, 1 - v1],
          [u0, 1 - v1],
        ],
        [ao, ao, light, light],
        [norm[i - 1][j], norm[i - 1][b], norm[i][b], norm[i][j]]
      )
    }
  }
}

const leather = 0x4d291b
export const coats = [
  { coat: 0xbeb9ad, shade: 0x7d7771, mane: 0x393435, shank: 0x544e49, nose: 0x736465 },
  { coat: 0x59392c, shade: 0x362620, mane: 0x221b19, shank: 0x37231c, nose: 0x392724 },
  { coat: 0xa4552a, shade: 0x6d3520, mane: 0x351e19, shank: 0x603824, nose: 0x513028 },
]
type Coat = (typeof coats)[number]
const unit = ([x, y, z]: Vec): Vec => {
  const r = 1 / (Math.hypot(x, y, z) || 1)
  return [x * r, y * r, z * r]
}
const between = (a: Vec, b: Vec): Vec => [b[0] - a[0], b[1] - a[1], b[2] - a[2]]
const cross = (a: Vec, b: Vec): Vec => [
  a[1] * b[2] - a[2] * b[1],
  a[2] * b[0] - a[0] * b[2],
  a[0] * b[1] - a[1] * b[0],
]
// Elliptical sections on a curved spine. Normals follow both the taper
// between adjacent stations and the varying curvature of each section.
export function horseLoft(k: Kit, points: Vec[], width: number[], height: number[], colour: number, n = 12) {
  const last = points.length - 1
  const axis = (i: number) => unit(between(points[Math.max(0, i - 1)], points[Math.min(last, i + 1)]))
  const rings = points.map(([x, y, z], i) => {
    const up = unit(cross(axis(i), [1, 0, 0]))
    return Array.from({ length: n }, (_, j): Vec => {
      const a = (tau * j) / n,
        r = height[i] * Math.sin(a)
      return [x + width[i] * Math.cos(a), y + up[1] * r, z + up[2] * r]
    })
  })
  const at = (i: number, j: number): Vec => rings[Math.min(last, Math.max(0, i))][(j + n) % n]
  const normals = rings.map((row, i) =>
    row.map((_, j) => unit(cross(between(at(i, j - 1), at(i, j + 1)), between(at(i - 1, j), at(i + 1, j)))))
  )
  for (let i = 1; i <= last; i++)
    for (let j = 0; j < n; j++) {
      const b = (j + 1) % n
      const ns = [normals[i - 1][j], normals[i - 1][b], normals[i][b], normals[i][j]]
      k.face(
        [rings[i - 1][j], rings[i - 1][b], rings[i][b], rings[i][j]],
        colour,
        Skin.Plain,
        undefined,
        ns.map(v => 0.86 + 0.14 * v[1]),
        ns
      )
    }
  for (const s of [-1, 1]) {
    const i = s === 1 ? last : 0,
      u = axis(i),
      p = points[i],
      len = s * Math.min(width[i], height[i]) * 0.53
    const tip: Vec = [p[0] + u[0] * len, p[1] + u[1] * len, p[2] + u[2] * len]
    for (let j = 0; j < n; j++) {
      const b = (j + s + n) % n
      k.face([rings[i][j], rings[i][b], tip], colour, Skin.Plain, undefined, undefined, [
        normals[i][j],
        normals[i][b],
        [s * u[0], s * u[1], s * u[2]],
      ])
    }
  }
}

function socket(k: Kit, p: Vec, w: number, h: number, d: number, colour: number) {
  k.blob(...p, w, h, d, colour, 0.76, 0.006, Skin.Plain, true)
}
function braid(k: Kit, path: Vec[], r: number, col: number) {
  for (let j = 1; j < path.length; j++) k.tube(path[j - 1], path[j], r, r, col, Skin.Plain, 6, false)
}
export function horseHead(k: Kit, h: Coat, side?: number, dye?: number) {
  const { coat, shade, mane, nose } = h,
    c = dye ?? banner(side || 0)
  // From the brisket to the poll, then down along the bridge of the nose.
  horseLoft(
    k,
    [
      [0, -0.116, -0.036],
      [0, 0.015, 0.029],
      [0, 0.157, 0.082],
      [0, 0.293, 0.143],
      [0, 0.416, 0.207],
      [0, 0.492, 0.242],
    ],
    [0.163, 0.183, 0.16, 0.135, 0.11, 0.08],
    [0.197, 0.253, 0.227, 0.181, 0.139, 0.094],
    coat,
    16
  )
  const face: Vec[] = [
    [0, 0.531, 0.247],
    [0, 0.469, 0.32],
    [0, 0.395, 0.383],
    [0, 0.295, 0.468],
    [0, 0.235, 0.509],
    [0, 0.198, 0.528],
  ]
  const fx = [0.089, 0.124, 0.113, 0.09, 0.091, 0.078],
    fy = [0.081, 0.132, 0.106, 0.08, 0.08, 0.071]
  horseLoft(k, face, fx, fy, coat, 16)
  socket(k, [0, 0.385, 0.276], 0.129, 0.144, 0.139, coat)
  socket(k, [0, 0.206, 0.524], 0.085, 0.08, 0.08, nose)
  socket(k, [0, 0.158, 0.482], 0.062, 0.042, 0.062, tint(nose, 0.91))
  // The bridle follows the head, keeping both ears clear of the browband.
  const brow = (t: number): Vec => [0.115 * Math.cos(t), 0.51 + 0.055 * Math.sin(t), 0.289 + 0.109 * Math.sin(t)]
  const ring = (t: number): Vec => [0.095 * Math.cos(t), 0.267 + 0.05 * Math.sin(t), 0.486 + 0.071 * Math.sin(t)]
  for (let i = 0; i < 16; i++) {
    const a = (tau * i) / 16,
      b = (tau * (i + 1)) / 16
    k.beam(ring(a), ring(b), 0.025, i < 8 ? c : leather, 0.014, Skin.Plain)
    if (i < 8) k.beam(brow(a), brow(b), 0.022, leather, 0.014, Skin.Plain)
  }
  for (const s of [-1, 1]) {
    socket(k, [s * 0.045, 0.222, 0.584], 0.018, 0.017, 0.012, 0x211b1a)
    braid(
      k,
      [
        [s * 0.069, 0.182, 0.512],
        [s * 0.064, 0.165, 0.546],
        [s * 0.04, 0.162, 0.578],
        [0, 0.16, 0.588],
      ],
      0.006,
      Ink
    )
    socket(k, [s * 0.113, 0.464, 0.351], 0.022, 0.025, 0.024, 0x211713)
    socket(k, [s * 0.13, 0.471, 0.362], 0.008, 0.009, 0.009, Cream)
    k.tube([s * 0.105, 0.49, 0.327], [s * 0.127, 0.485, 0.374], 0.012, 0.006, shade, Skin.Plain, 6)
    // Pricked ears are cupped and lined in a warmer shade.
    const tip: Vec = [s * 0.09, 0.695, 0.246]
    const ear: Vec[] = [
      [s * 0.035, 0.559, 0.254],
      [s * 0.072, 0.575, 0.281],
      [s * 0.111, 0.558, 0.259],
      [s * 0.084, 0.554, 0.207],
    ]
    for (let j = 0; j < 4; j++) k.tri(ear[j], ear[(j + 1) % 4], tip, j > 1 ? shade : coat)
    k.tri([s * 0.059, 0.593, 0.274], [s * 0.094, 0.594, 0.265], [s * 0.089, 0.672, 0.255], tint(shade, 1.14))
    const cheek: Vec = [s * 0.137, 0.405, 0.278],
      bit: Vec = [s * 0.104, 0.24, 0.461]
    braid(k, [[s * 0.091, 0.558, 0.235], cheek, bit, ring(s > 0 ? 0 : Math.PI)], 0.013, leather)
    braid(k, [cheek, [s * 0.124, 0.315, 0.257], [s * 0.043, 0.269, 0.216]], 0.009, leather)
    socket(k, cheek, 0.021, 0.022, 0.021, Gold)
    socket(k, bit, 0.017, 0.024, 0.024, Gold)
    const reins: Vec[] =
      side === undefined
        ? [bit, [s * 0.186, 0.104, 0.232], [s * 0.236, 0.017, -0.064], [s * 0.25, 0.019, -0.231]]
        : [bit, [s * 0.213, 0.167, 0.204], [s * 0.2, 0.211, -0.014], [s * 0.123, 0.373, -0.157]]
    braid(k, reins, 0.009, leather)
  }
  const ridge: Vec[] = [
    [0, 0.581, 0.317],
    [0, 0.514, 0.412],
    [0, 0.453, 0.456],
    [0, 0.352, 0.519],
    [0, 0.301, 0.558],
    [0, 0.246, 0.593],
  ]
  const bridge = (i: number, s: number): Vec => {
    const p = ridge[i]
    return [
      s *
        (side === undefined
          ? [0.02, 0.049, 0.026, 0.021, 0.013, 0.024][i]
          : [0.053, 0.066, 0.059, 0.046, 0.039, 0.037][i]),
      p[1] - 0.01,
      p[2] - 0.004,
    ]
  }
  for (let i = 1; i < ridge.length; i++)
    for (const s of [-1, 1]) {
      k.quad(ridge[i - 1], ridge[i], bridge(i, s), bridge(i - 1, s), side === undefined ? Cream : 0xbfc4c9)
      if (side !== undefined) k.tube(bridge(i - 1, s), bridge(i, s), 0.007, 0.007, Gold, Skin.Plain, 5)
    }
  if (side !== undefined) {
    socket(k, [0, 0.48, 0.452], 0.031, 0.031, 0.023, Gold)
    socket(k, [0, 0.493, 0.465], 0.014, 0.016, 0.011, c)
    k.tube([0, 0.558, 0.244], [0, 0.635, 0.224], 0.034, 0.024, Gold)
    for (let j = -1; j <= 1; j++) {
      const tip: Vec = [j * 0.025, 0.72 - 0.018 * j * j, 0.118 + j * 0.018]
      k.tube([0, 0.623, 0.219], [j * 0.018, 0.708, 0.204], 0.015, 0.026, c, Skin.Fabric)
      k.tube([j * 0.018, 0.708, 0.204], tip, 0.025, 0.004, tint(c, 1.12), Skin.Fabric)
    }
  }
  // A continuous crest with small overlapping locks on each side.
  horseLoft(
    k,
    [
      [0, 0.079, -0.192],
      [0, 0.25, -0.107],
      [0, 0.416, 0.003],
      [0, 0.529, 0.099],
      [0, 0.566, 0.218],
    ],
    [0.071, 0.065, 0.059, 0.049, 0.037],
    [0.047, 0.048, 0.045, 0.039, 0.032],
    mane,
    9
  )
  // The locks overlap and sweep back from the crest, mostly to the left.
  for (let i = 0; i < 18; i++) {
    const t = i / 17,
      u = Math.PI * t * 0.48,
      y = 0.101 + 0.474 * Math.sin(u),
      z = -0.185 + 0.38 * (1 - Math.cos(u)),
      root: Vec = [0.014, y, z]
    for (const s of [-1, 1]) {
      const hang = (s < 0 ? 0.177 : 0.118) * (0.8 + 0.24 * Math.sin(i * 2.39) + 0.07 * Math.sin(i * 4.28))
      const bulk = 0.126 - 0.049 * t,
        flow = -0.04 - 0.043 * t + 0.012 * Math.sin(i * 0.65)
      const mid: Vec = [s * bulk, y - 0.032, z + 0.019]
      const low: Vec = [s * (bulk + 0.049), y - hang * 0.61, z + 0.03 + flow * 0.47]
      const tip: Vec = [s * (bulk + 0.076 - 0.038 * t + 0.008 * Math.cos(i)), y - hang, z + 0.029 + flow]
      const color = tint(mane, 1.04 + 0.186 * Math.sin(i * 1.72))
      k.tube(root, mid, 0.029, 0.032, color, Skin.Plain, 6, false)
      k.tube(mid, low, 0.032, 0.024, color, Skin.Plain, 6, false)
      k.tube(low, tip, 0.024, 0.004, color, Skin.Plain, 5, false)
    }
  }
  k.tube([0, 0.596, 0.221], [0.014, 0.585, 0.311], 0.05, 0.046, mane, Skin.Plain, 7)
  k.tube([0.014, 0.585, 0.311], [0.045, 0.524, 0.415], 0.045, 0.002, mane, Skin.Plain, 7)
}

function harness(k: Kit) {
  // Curved, padded collar and traces down to the shafts.
  const collar = (a: number): Vec => [0.239 * Math.cos(a), 0.793 + 0.31 * Math.sin(a), 0.371 - 0.101 * Math.sin(a)]
  for (let j = 0; j < 20; j++) {
    const a = collar((tau * j) / 20),
      b = collar((tau * (j + 1)) / 20)
    k.tube(a, b, 0.05, 0.05, leather, Skin.Plain, 8, false)
    k.tube([a[0], a[1], a[2] + 0.044], [b[0], b[1], b[2] + 0.044], 0.016, 0.016, 0xa5723b, Skin.Plain, 5, false)
  }
  for (const s of [-1, 1]) {
    const p: Vec = [s * 0.263, 0.78, 0.377]
    socket(k, p, 0.036, 0.034, 0.036, Gold)
    braid(k, [p, [s * 0.284, 0.66, 0.282], [s * 0.287, 0.609, 0.056], [s * 0.322, 0.433, 0.117]], 0.027, leather)
    braid(
      k,
      [
        p,
        [s * 0.267, 0.716, 0.137],
        [s * 0.276, 0.715, -0.166],
        [s * 0.245, 0.698, -0.46],
        [s * 0.179, 0.699, -0.571],
        [0, 0.693, -0.628],
      ],
      0.021,
      leather
    )
    braid(
      k,
      [
        [0, 1.027, -0.03],
        [s * 0.179, 0.942, -0.02],
        [s * 0.25, 0.866, -0.01],
        [s * 0.282, 0.717, -0.001],
        [s * 0.231, 0.554, 0.01],
      ],
      0.033,
      leather
    )
    socket(k, [s * 0.284, 0.715, 0.002], 0.028, 0.026, 0.026, Gold)
    const pin: Vec = [s * 0.263, 0.835, -0.005]
    const lock: Vec = [s * 0.288, 0.759, -0.115]
    socket(k, pin, 0.027, 0.025, 0.023, Gold)
    k.beam(pin, lock, 0.036, banner(0), 0.017, Skin.Fabric)
    k.beam([s * 0.269, 0.821, -0.037], [s * 0.29, 0.753, -0.153], 0.017, Gold, 0.013, Skin.Fabric)
    k.tri([s * 0.288, 0.768, -0.129], [s * 0.29, 0.753, -0.154], [s * 0.289, 0.766, -0.193], banner(0))
  }
}

export function steed(side?: number, dye?: number) {
  const horse = new Kit(),
    neck = new Kit(),
    fore = new Kit(),
    haunch = new Kit(),
    leg = new Kit(),
    hoof = new Kit(),
    tail = new Kit()
  const draft = side === undefined
  const tone = coats[draft ? 2 : side ? 1 : 0]
  const { coat, shade, shank, mane } = tone
  // The barrel narrows at the loin and rises into the withers. Most of it
  // stays under the caparison on a warhorse, so use fewer stations around it.
  horseLoft(
    horse,
    [
      [0, 0.761, -0.612],
      [0, 0.747, -0.541],
      [0, 0.729, -0.402],
      [0, 0.726, -0.284],
      [0, 0.727, -0.149],
      [0, 0.728, 0.006],
      [0, 0.741, 0.147],
      [0, 0.78, 0.264],
      [0, 0.777, 0.396],
      [0, 0.743, 0.502],
      [0, 0.731, 0.559],
    ],
    [0.086, 0.199, 0.255, 0.248, 0.232, 0.262, 0.256, 0.238, 0.222, 0.154, 0.094],
    [0.114, 0.216, 0.279, 0.265, 0.265, 0.295, 0.291, 0.294, 0.261, 0.207, 0.138],
    coat,
    draft ? 16 : 9
  )
  if (draft) harness(horse)
  horseHead(neck, tone, side, dye)
  // Two upper shapes. The stifle belongs above and forward of the hock.
  // Lower portions run along -Y. Their lengths are set by the gait solver.
  tailor(
    haunch,
    [
      [-0.356, 0.009, 0.012, -0.006],
      [-0.317, 0.059, 0.067, -0.007],
      [-0.285, 0.064, 0.071, 0.017],
      [-0.208, 0.067, 0.083, 0.05],
      [-0.12, 0.083, 0.115, 0.066],
      [-0.061, 0.103, 0.155, 0.031],
      [0.033, 0.114, 0.171, -0.002],
      [0.147, 0.097, 0.155, -0.024],
      [0.245, 0.071, 0.098, -0.018],
      [0.284, 0.016, 0.027, -0.019],
    ],
    coat,
    12
  )
  tailor(
    fore,
    [
      [-0.351, 0.014, 0.017],
      [-0.321, 0.055, 0.054],
      [-0.286, 0.059, 0.056, -0.004],
      [-0.232, 0.048, 0.053, -0.011],
      [-0.117, 0.067, 0.075, -0.015],
      [-0.047, 0.082, 0.107, -0.024],
      [0.072, 0.096, 0.139, -0.016],
      [0.17, 0.075, 0.103],
      [0.249, 0.03, 0.044],
      [0.258, 0.009, 0.01],
    ],
    coat,
    11
  )
  tailor(
    leg,
    [
      [-0.262, 0.013, 0.012],
      [-0.241, 0.046, 0.048],
      [-0.218, 0.048, 0.048],
      [-0.183, 0.037, 0.036],
      [-0.088, 0.035, 0.038],
      [-0.04, 0.04, 0.046],
      [0.006, 0.051, 0.054],
      [0.023, 0.043, 0.039],
    ],
    shank,
    10
  )
  tailor(
    leg,
    [
      [-0.235, 0.046, 0.049],
      [-0.215, 0.049, 0.05],
      [-0.164, 0.041, 0.039],
      [-0.131, 0.037, 0.04],
    ],
    draft ? 0xeed3aa : tint(coat, 1.05),
    10
  )
  tailor(
    hoof,
    [
      [-0.067, 0.044, 0.042, 0.022],
      [-0.046, 0.043, 0.041, 0.019],
      [-0.024, 0.042, 0.042, 0.008],
      [0.011, 0.036, 0.036],
    ],
    shade,
    10
  )
  tailor(
    hoof,
    [
      [-0.11, 0.056, 0.075, 0.035],
      [-0.102, 0.058, 0.078, 0.035],
      [-0.076, 0.054, 0.064, 0.031],
      [-0.047, 0.047, 0.05, 0.018],
      [-0.041, 0.039, 0.037, 0.018],
    ],
    0x302a28,
    12
  )
  tailor(
    hoof,
    [
      [-0.113, 0.056, 0.074, 0.035],
      [-0.104, 0.059, 0.079, 0.035],
      [-0.099, 0.057, 0.076, 0.035],
    ],
    0x6f675b,
    12
  )
  hoof.cylinder(0, -0.112, 0.035, 0.054, 0.055, 0.005, Ink, 10)
  tailor(
    tail,
    [
      [-0.674, 0.01, 0.024, -0.115],
      [-0.597, 0.062, 0.047, -0.127],
      [-0.468, 0.071, 0.057, -0.138],
      [-0.315, 0.065, 0.052, -0.155],
      [-0.209, 0.057, 0.053, -0.157],
      [-0.105, 0.056, 0.064, -0.127],
      [-0.021, 0.061, 0.071, -0.06],
      [0.024, 0.035, 0.048, -0.006],
    ],
    mane,
    11
  )
  for (let j = -3; j <= 3; j++) {
    const x = j * 0.019,
      z = -0.148 + 0.009 * Math.abs(j)
    const col = tint(mane, 1.08 + 0.105 * Math.sin(5.4 * j))
    tail.tube([x * 0.49, -0.103, -0.136], [x, -0.36, z - 0.05], 0.022, 0.03, col, Skin.Plain, 5, false)
    tail.tube(
      [x, -0.36, z - 0.05],
      [x * 1.6, -0.685 + 0.055 * Math.cos(j * 2.7), z - 0.02],
      0.03,
      0.004,
      col,
      Skin.Plain,
      5,
      false
    )
  }
  if (!draft) {
    tail.tube([0, -0.138, -0.137], [0, -0.204, -0.154], 0.087, 0.076, dye ?? banner(side), Skin.Fabric, 10)
    tail.tube([0, -0.204, -0.154], [0, -0.219, -0.159], 0.076, 0.076, Gold, Skin.Plain, 10)
  }
  return { horse, neck, fore, haunch, leg, hoof, tail }
}
