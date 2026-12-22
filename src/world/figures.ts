import { Kit, type Vec } from './kit'
import { Skin } from './materials'
import { banner, Cream, Dark, Gold, Metal, Oak, Straw, Wood, tint } from './palette'
import { tau } from './random'
import { heralds } from './liveries'

export type Role = 'citizen' | 'guard' | 'pilgrim' | 'bride' | 'groom' | 'champion'
export const liveries = [
  0x9d462d, 0x346953, 0x285e85, 0xa53d45, 0x9b6227, 0x544574, 0x395b4e, 0x366973, 0x833938, 0x88713d,
]
const steel = 0x9ca9af,
  silver = 0xd4ddda,
  goldleaf = 0xffce6e,
  hide = 0x59311d,
  cloth = 0xf5dfb2,
  wool = 0xd0b084
const hair = [0x5b3220, 0x6a391e, 0x9c5e2e, 0x432719, 0x907861, 0x492c1b, 0x472e26, 0xcd8341, 0x73402b, 0x693819]
const faces = [0xd78d5a, 0xe5a071, 0xca8053, 0xe1a679, 0xc17c52, 0xc68659, 0xaf6943, 0xf2bd87, 0xdaa16c, 0xcf8e5e]
const red = 0xad302c
export const neckHeight = 0.766
export const shoulderHeight = 0.704
export const hipHeight = 0.455
export const strideLength = 0.209

// Elliptical sections, from the ground up. Centres can drift to suggest a
// jaw, bent neck, toe, calf or chin. A fold carries across every section,
// including the contrasting band sewn into the hem.
type Section = [height: number, width: number, depth: number, front?: number, pleat?: number, offset?: number]
export function tailor(k: Kit, rows: Section[], colour: number, n = 12, fabric = Skin.Plain, folds = 0) {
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

function soft(m: Kit, x: number, y: number, z: number, w: number, h: number, d: number, c: number) {
  m.blob(x, y, z, w, h, d, c, 0.79, 0.011, Skin.Plain, true)
}
function apparel(role: Role, i: number) {
  const soldier = role === 'guard' || role === 'champion'
  const dress = role === 'bride' || (role === 'citizen' && i % 2 === 1)
  return { soldier, dress }
}

/** A recognisable three-pronged tine and lowered muzzle or the red house's
 * crenellated keep, or the sign of one of the five lords. The plane follows
 * the curvature of the shield. */
export function arms(k: Kit, side: number, y: number, z: number, size: number, ink = goldleaf) {
  const p = (x: number, h: number): Vec => [x * size, y + h * size, z - x * x * size * 0.165]
  const line = (x: number, h: number, a: number, b: number, w: number, c = ink) =>
    k.beam(p(x, h), p(a, b), w * size, c, 0.035 * size, Skin.Plain)
  const poly = (c: number, ...uv: number[]) => {
    const pts: Vec[] = []
    for (let i = 0; i < uv.length; i += 2) pts.push(p(uv[i], uv[i + 1]))
    k.face(
      pts,
      c,
      Skin.Plain,
      pts.map(() => [0.5, 0.5])
    )
  }
  const disc = (x: number, h: number, rx: number, ry: number, c: number, n = 9, a0 = 0, a1 = tau) => {
    for (let i = 0; i < n; i++) {
      const a = a0 + ((a1 - a0) * i) / n,
        b = a0 + ((a1 - a0) * (i + 1)) / n
      poly(c, x, h, x + rx * Math.cos(a), h + ry * Math.sin(a), x + rx * Math.cos(b), h + ry * Math.sin(b))
    }
  }
  const sign = heralds[side]?.sign ?? (side ? 'keep' : 'stag')
  if (sign === 'keep') {
    for (const s of [-1, 1]) {
      k.quad(p(s * 0.11, -0.54), p(s * 0.55, -0.49), p(s * 0.55, 0.39), p(s * 0.11, 0.39), ink)
      line(s * 0.22, 0.31, s * 0.22, 0.6, 0.18)
      line(s * 0.49, 0.3, s * 0.49, 0.6, 0.18)
    }
    k.quad(p(-0.14, 0.02), p(0.14, 0.02), p(0.14, 0.47), p(-0.14, 0.47), ink)
    line(0, 0.29, 0, 0.77, 0.124)
  } else if (sign === 'stag') {
    for (const s of [-1, 1]) {
      const a = s
      line(0.09 * a, 0.077, 0.522 * a, 0.31, 0.111)
      line(0.5 * a, 0.28, 0.711 * a, 0.641, 0.079)
      line(0.27 * a, 0.184, 0.333 * a, 0.585, 0.074)
      line(0.473 * a, 0.264, 0.437 * a, 0.74, 0.075)
      k.tri(p(0, -0.153), p(0.423 * a, 0.009), p(0.17 * a, -0.23), ink)
      k.quad(p(0.17 * a, -0.067), p(0, 0.051), p(0, -0.71), p(0.151 * a, -0.603), ink)
    }
  } else if (sign === 'spoon') {
    // A wooden ladle, set askew like everything in the robbers' camp.
    disc(-0.16, 0.22, 0.22, 0.29, ink, 10)
    disc(-0.16, 0.22, 0.13, 0.19, tint(ink, 0.8), 8)
    line(-0.03, 0.02, 0.42, -0.62, 0.11)
  } else if (sign === 'raven') {
    disc(0, -0.05, 0.36, 0.2, ink, 10)
    disc(0.3, 0.2, 0.14, 0.13, ink, 8)
    poly(ink, 0.4, 0.24, 0.62, 0.17, 0.41, 0.15)
    poly(ink, -0.28, -0.02, -0.66, -0.3, -0.6, -0.12)
    poly(ink, -0.25, 0.02, 0.18, 0.04, -0.06, 0.56, -0.38, 0.5)
    poly(ink, 0.05, -0.22, 0.13, -0.24, 0.08, -0.55, 0.02, -0.53)
    poly(ink, -0.11, -0.22, -0.03, -0.24, -0.08, -0.55, -0.14, -0.53)
    disc(0.33, 0.23, 0.03, 0.03, heralds[3].field, 5)
  } else if (sign === 'thorn') {
    // A briar bent like a chevron, thorns on both edges, a rose at the head.
    const stem: [number, number][] = [
      [-0.55, -0.55],
      [-0.28, -0.05],
      [0, 0.36],
      [0.28, -0.05],
      [0.55, -0.55],
    ]
    for (let i = 1; i < stem.length; i++) {
      const [a, b] = stem[i - 1],
        [c, d] = stem[i]
      line(a, b, c, d, 0.1)
      const mx = (a + c) / 2,
        my = (b + d) / 2,
        nx = -(d - b),
        ny = c - a
      for (const s of [-1, 1]) poly(ink, mx - 0.05, my, mx + 0.05, my, mx + s * nx * 0.32, my + s * ny * 0.32)
    }
    disc(0, 0.46, 0.17, 0.17, ink, 10)
    disc(0, 0.46, 0.07, 0.07, 0xd9a13a, 6)
  } else if (sign === 'ham') {
    disc(-0.08, -0.08, 0.34, 0.42, ink, 12)
    poly(ink, 0.06, 0.24, 0.24, 0.47, 0.14, 0.55, -0.12, 0.28)
    disc(-0.1, -0.12, 0.2, 0.26, tint(ink, 1.35), 10)
    disc(0.24, 0.55, 0.09, 0.08, 0xf2e6cc, 6)
    line(0.08, 0.28, 0.21, 0.52, 0.08, 0xf2e6cc)
  } else {
    // The iron crown: a heavy band with three points and studs.
    poly(ink, -0.46, -0.32, 0.46, -0.32, 0.46, -0.06, -0.46, -0.06)
    for (const x of [-0.38, 0, 0.38]) poly(ink, x - 0.12, -0.07, x + 0.12, -0.07, x, 0.42)
    for (const x of [-0.38, 0, 0.38]) disc(x, 0.46, 0.06, 0.06, ink, 6)
    for (const x of [-0.25, 0, 0.25]) disc(x, -0.19, 0.05, 0.05, 0xd9a13a, 5)
  }
}
function apron(k: Kit, cloth: number, colour: number) {
  const rows = [
    [0.135, 0.12, 0.166],
    [0.31, 0.098, 0.135],
    [0.465, 0.079, 0.091],
    [0.54, 0.064, 0.08],
  ]
  for (let j = 1; j < rows.length; j++)
    for (let n = 0; n < 10; n++) {
      const p = (a: number, b: number): Vec => {
        const x = (b - 5) / 5,
          [h, w, d] = rows[a]
        return [x * w, h, d * (1 - 0.225 * x * x) + 0.01 * Math.sin(b * 2.7) * (1 - a * 0.28)]
      }
      k.quad(p(j - 1, n), p(j - 1, n + 1), p(j, n + 1), p(j, n), cloth, Skin.Fabric)
      if (j === 1) k.beam(p(0, n), p(0, n + 1), 0.01, colour, 0.006, Skin.Plain)
    }
  for (const s of [-1, 1])
    k.beam([s * 0.059, 0.549, 0.07], [s * 0.084, 0.709, 0.068], 0.022, cloth, 0.01, Skin.Fabric)
}
/** Wool surcote or working dress. All tunics have a short opening in front
 * and drape around the hips rather than joining the head to the skirt. */
export function garment(k: Kit, role: Role, c: number, i: number, skirt = k, herald?: number) {
  const { soldier, dress } = apparel(role, i)
  const bride = role === 'bride',
    groom = role === 'groom',
    pilgrim = role === 'pilgrim'
  const tunic = soldier || groom
  const trim = tunic || bride ? goldleaf : pilgrim ? 0xb78b4b : cloth
  if (dress) {
    const w = bride ? 0.238 : 0.18,
      d = bride ? 0.207 : 0.16
    tailor(
      skirt,
      [
        [0.048, w, d, -0.018, 0.116],
        [0.125, w * 0.969, d, -0.016, 0.107],
        [0.34, 0.14, 0.109, -0.008, 0.084],
        [0.455, 0.118, 0.089, 0, 0.06],
        [0.539, 0.091, 0.073, 0, 0.024],
      ],
      tint(c, 0.93),
      24,
      Skin.Fabric,
      8
    )
    tailor(
      skirt,
      [
        [0.069, w * 1.013, d * 1.03, -0.018, 0.118],
        [0.082, w * 1.011, d * 1.03, -0.018, 0.115],
      ],
      trim,
      24,
      Skin.Fabric,
      8
    )
    if (!bride && i !== 5) apron(skirt, i === 1 ? 0xe9c687 : 0xffe6bc, tint(c, 0.84))
  } else {
    const hem = pilgrim ? 0.18 : tunic ? 0.309 : 0.358 + (i % 3) * 0.008
    const w = pilgrim ? 0.161 : 0.146
    tailor(
      k,
      [
        [hem, w, 0.111, -0.003, 0.067],
        [hem + 0.021, w * 0.997, 0.111, -0.003, 0.066],
        [0.467, 0.116, 0.084, 0, 0.036],
        [0.547, 0.102, 0.076, 0, 0.021],
      ],
      tint(c, 0.89),
      18,
      Skin.Fabric,
      6
    )
    tailor(
      k,
      [
        [hem + 0.016, w * 1.02, 0.114, -0.003, 0.07],
        [hem + 0.028, w * 1.016, 0.113, -0.003, 0.07],
      ],
      trim,
      18,
      Skin.Fabric,
      6
    )
    if (tunic)
      for (const d of [-1, 1]) {
        const x = d * 0.044
        k.quad(
          [x, 0.312, 0.105],
          [x + d * 0.055, 0.331, 0.079],
          [x + d * 0.021, 0.515, 0.066],
          [x * 0.5, 0.515, 0.082],
          c,
          Skin.Fabric,
          [0.73, 0.73, 1, 1]
        )
      }
  }
  const waist = dress ? 0.088 : 0.104
  tailor(
    k,
    [
      [0.509, waist + 0.008, 0.079, 0, 0.067],
      [0.54, waist, 0.075, 0, 0.056],
      [0.566, waist + 0.007, 0.084, 0, 0.061],
      [0.61, 0.111, 0.084, 0, 0.04],
      [0.66, 0.127, 0.097, 0.003, 0.026],
      [0.704, 0.143, 0.086, 0, 0.025],
      [0.731, 0.127, 0.076],
      [0.753, 0.059, 0.053],
    ],
    c,
    16,
    Skin.Fabric,
    5
  )
  tailor(
    k,
    [
      [0.511, waist + 0.009, 0.085],
      [0.544, waist + 0.007, 0.083],
    ],
    bride ? Gold : hide,
    16
  )
  k.box(-0.012, 0.528, 0.086, 0.041, 0.032, 0.011, Gold)
  k.box(-0.012, 0.529, 0.093, 0.027, 0.018, 0.006, hide)
  k.box(-0.006, 0.529, 0.098, 0.021, 0.005, 0.004, Gold)
  if (soldier || groom || (!dress && i % 3 !== 2)) {
    k.beam([0.04, 0.529, 0.083], [0.064, 0.395, 0.101], 0.018, hide, 0.011, Skin.Plain)
    soft(k, 0.063, 0.409, 0.107, 0.013, 0.012, 0.008, Gold)
    for (const d of [-1, 1])
      for (let n = 0; n < 3; n++) soft(k, d * (0.04 + n * 0.021), 0.529, 0.078 - 0.012 * n, 0.004, 0.004, 0.005, Gold)
  }
  if (role === 'citizen') {
    k.beam([-0.102, 0.518, 0.032], [-0.116, 0.464, 0.036], 0.028, hide, 0.013, Skin.Plain)
    soft(k, -0.123, 0.463, 0.041, 0.044, 0.052, 0.044, 0x964f29)
    soft(k, -0.124, 0.478, 0.049, 0.048, 0.03, 0.046, 0xbc7641)
    soft(k, -0.126, 0.473, 0.094, 0.009, 0.009, 0.006, Gold)
  }
  tailor(
    k,
    [
      [0.718, 0.052, 0.048],
      [0.793, 0.046, 0.039, 0.005],
    ],
    faces[i % faces.length],
    10
  )
  tailor(
    k,
    [
      [0.716, 0.093, 0.08, 0, 0.065],
      [0.743, 0.07, 0.07, 0, 0.041],
      [0.76, 0.054, 0.054],
    ],
    tunic ? tint(c, 0.78) : cloth,
    14,
    Skin.Fabric,
    4
  )
  if (tunic) {
    for (const d of [-1, 1]) {
      k.beam([0, 0.676, 0.103], [d * 0.081, 0.733, 0.054], 0.013, trim, 0.01, Skin.Plain)
      k.beam([d * 0.092, 0.715, 0.076], [d * 0.075, 0.538, 0.065], 0.012, trim, 0.01, Skin.Plain)
      k.quad(
        [d * 0.129, 0.702, -0.012],
        [d * 0.157, 0.361, -0.124],
        [0, 0.32, -0.161],
        [0, 0.721, -0.085],
        groom ? red : tint(c, 0.71),
        Skin.Fabric
      )
      soft(k, d * 0.09, 0.729, 0.064, 0.021, 0.02, 0.012, Gold)
    }
    const h = herald ?? (c === banner(1) ? 1 : 0)
    arms(k, h, 0.622, 0.107, 0.065, heralds[h].charge)
  } else if (!pilgrim) {
    for (const d of [-1, 1]) {
      k.tri([d * 0.084, 0.729, 0.062], [0, 0.691, 0.104], [d * 0.043, 0.659, 0.099], cloth, Skin.Fabric)
      for (let j = 0; j < 4; j++)
        k.beam(
          [d * 0.019, 0.639 - 0.02 * j, 0.098 - j * 0.003],
          [-d * 0.019, 0.615 - 0.02 * j, 0.095 - j * 0.003],
          0.005,
          trim,
          0.004,
          Skin.Plain
        )
    }
    if (bride) {
      for (let n = -5; n <= 5; n++)
        soft(k, n * 0.015, 0.697 + n * n * 0.0012, 0.105 - 0.0014 * n * n, 0.008, 0.009, 0.01, goldleaf)
    }
  } else {
    tailor(
      k,
      [
        [0.642, 0.174, 0.119, 0, 0.068],
        [0.704, 0.164, 0.107, 0, 0.047],
        [0.761, 0.086, 0.076],
      ],
      tint(c, 1.14),
      16,
      Skin.Fabric,
      5
    )
    k.beam([-0.116, 0.478, 0.087], [0.084, 0.731, 0.103], 0.034, Dark, 0.019, Skin.Fabric)
    soft(k, -0.108, 0.447, 0.088, 0.074, 0.065, 0.037, hide)
    soft(k, -0.108, 0.474, 0.106, 0.074, 0.031, 0.026, Oak)
    soft(k, -0.103, 0.458, 0.128, 0.012, 0.011, 0.007, Gold)
    k.box(0.068, 0.666, 0.119, 0.013, 0.067, 0.012, Cream)
    k.box(0.068, 0.674, 0.119, 0.043, 0.013, 0.013, Cream)
    soft(k, 0, 0.568, -0.129, 0.134, 0.112, 0.098, 0xa27b48)
    k.beam([-0.131, 0.676, -0.146], [0.131, 0.676, -0.146], 0.076, Cream, 0.095, Skin.Fabric)
    for (const q of [-1, 1]) k.box(0.081 * q, 0.676, -0.146, 0.017, 0.081, 0.099, hide)
  }
}
function helmet(k: Kit, c: number, i: number) {
  const pointed = i % 3 === 0,
    brim = i % 3 === 1
  const metal = pointed ? 0xa9b8bf : brim ? 0x929eab : 0x8594a1
  tailor(
    k,
    [
      [0.124, 0.097, 0.107],
      [0.158, 0.095, 0.102],
      [0.199, 0.079, 0.081, -0.003],
      [0.222, 0.052, 0.054, -0.008],
      [pointed ? 0.269 : 0.234, 0.004, 0.004, -0.009],
    ],
    metal,
    16
  )
  tailor(
    k,
    [
      [0.117, 0.1, 0.111],
      [0.13, 0.1, 0.111],
      [0.145, 0.097, 0.108],
    ],
    tint(metal, 0.6),
    16
  )
  if (brim)
    tailor(
      k,
      [
        [0.117, 0.141, 0.15],
        [0.124, 0.142, 0.151],
        [0.15, 0.095, 0.105],
      ],
      steel,
      18
    )
  tailor(
    k,
    brim
      ? [
          [0.116, 0.143, 0.152],
          [0.123, 0.143, 0.152],
        ]
      : [
          [0.125, 0.102, 0.113],
          [0.135, 0.102, 0.113],
        ],
    pointed ? Gold : silver,
    18
  )
  for (let n = 0; n < 12; n++) {
    const a = (n * tau) / 12
    soft(k, 0.1 * Math.sin(a), brim ? 0.147 : 0.143, 0.108 * Math.cos(a), 0.004, 0.005, 0.004, Gold)
  }
  for (const s of [-1, 1]) {
    k.quad(
      [s * 0.079, 0.026, 0.008],
      [s * 0.062, 0.031, 0.067],
      [s * 0.077, 0.12, 0.068],
      [s * 0.102, 0.137, 0.001],
      tint(metal, 0.84)
    )
    k.quad(
      [s * 0.058, 0.033, 0.066],
      [s * 0.069, 0.043, 0.068],
      [s * 0.073, 0.11, 0.076],
      [s * 0.064, 0.117, 0.075],
      silver
    )
    k.beam([s * 0.073, 0.053, 0.041], [s * 0.026, 0.009, 0.052], 0.011, hide, 0.011, Skin.Plain)
    soft(k, s * 0.081, 0.074, 0.061, 0.006, 0.008, 0.008, Gold)
    k.quad(
      [s * 0.081, -0.012, -0.044],
      [0, -0.015, -0.09],
      [0, 0.124, -0.109],
      [s * 0.105, 0.126, -0.035],
      tint(metal, 0.69),
      Skin.Fabric
    )
  }
  if (pointed) {
    k.beam([0, 0.146, 0.114], [0, 0.059, 0.122], 0.018, steel, 0.012, Skin.Plain)
    k.beam([0, 0.134, 0.12], [0, 0.177, 0.095], 0.011, goldleaf, 0.009, Skin.Plain)
    for (let i = 0; i < 5; i++) {
      const a = i / 5,
        b = (i + 1) / 5
      const p = (u: number): Vec => [
        0.02 * Math.sin(u * 6.37),
        0.254 + 0.068 * Math.sin(Math.PI * (u + 0.19)),
        -0.009 - u * 0.118,
      ]
      const q = (u: number): Vec => [0.014 * Math.sin(u * 6.37), p(u)[1] - 0.049 * (1 - u), p(u)[2] - 0.009]
      k.quad(p(a), q(a), q(b), p(b), i % 2 ? tint(c, 0.87) : tint(c, 1.31), Skin.Fabric)
    }
    soft(k, 0, 0.259, -0.01, 0.018, 0.018, 0.018, Gold)
  }
}
/** Rotate about the atlas, low in the neck. The visible face is a continuous
 * surface with a narrow jaw, cheekbones and temples under the hairline. */
export function visage(k: Kit, role: Role, c: number, n: number, hat?: Hat) {
  const i = n % faces.length,
    skin = faces[i],
    // From a hundred upwards the villagers have earned their grey hair.
    locks = n < 100 ? hair[i] : 0xd9d3c6
  const { soldier, dress } = apparel(role, i)
  const beard = !dress && i % 3 !== 2
  const cheek = 0.077 + (i % 3) * 0.002
  const nose = dress ? 0.102 : 0.111
  tailor(
    k,
    [
      [0.012, 0.019, 0.019, 0.055],
      [0.021, 0.04, 0.044, 0.036],
      [0.043, 0.061, 0.061, 0.023],
      [0.064, 0.07, 0.07, 0.014],
      [0.086, cheek, 0.079, 0.011],
      [0.104, 0.075, 0.078, 0.008],
      [0.119, 0.08, 0.084, 0.007],
      [0.145, 0.081, 0.087, 0.002],
      [0.171, 0.073, 0.077],
      [0.19, 0.049, 0.051],
      [0.203, 0.006, 0.007],
    ],
    skin,
    16
  )
  for (const s of [-1, 1]) {
    soft(k, s * cheek, 0.083, 0.002, 0.013, 0.024, 0.016, tint(skin, 0.96))
    soft(k, s * cheek, 0.082, 0.016, 0.009, 0.014, 0.006, tint(skin, 0.73))
    k.at(s * 0.033, 0.099, 0.081, s * 0.33, () => {
      soft(k, 0, 0, 0, 0.017, 0.007, 0.004, tint(skin, 1.15))
      soft(k, -s * 0.0007, -0.0005, 0.0031, 0.0065, 0.0074, 0.0046, 0x443222)
      soft(k, -s * 0.001, 0.002, 0.007, 0.0019, 0.002, 0.002, 0xfff1c2)
      k.beam([-s * 0.014, 0.015, 0.006], [s * 0.008, 0.02, 0.004], dress ? 0.005 : 0.007, locks, 0.005, Skin.Plain)
      k.beam([s * 0.008, 0.02, 0.004], [s * 0.021, 0.014, -0.001], 0.005, locks, 0.005, Skin.Plain)
    })
    k.tri([0, 0.114, 0.087], [s * 0.012, 0.065, 0.09], [0, 0.068, nose], s === -1 ? skin : tint(skin, 0.87))
    k.beam([0, 0.046, 0.086], [s * 0.019, 0.048, 0.082], 0.004, 0x924931, 0.005, Skin.Plain)
    if (dress) soft(k, s * 0.082, 0.061, 0.013, 0.006, 0.009, 0.005, Gold)
  }
  soft(k, 0, 0.068, nose - 0.006, 0.011, 0.008, 0.01, skin)
  if (beard) {
    const long = i === 0 || i === 4
    tailor(
      k,
      [
        [long ? -0.023 : 0.001, 0.011, 0.016, 0.067],
        [0.018, 0.044, 0.043, 0.046],
        [0.039, 0.061, 0.049, 0.039],
        [0.05, 0.061, 0.039, 0.037],
      ],
      locks,
      14,
      Skin.Plain
    )
    for (const s of [-1, 1]) {
      soft(k, s * 0.062, 0.054, 0.047, 0.015, 0.034, 0.02, locks)
      k.beam([s * 0.003, 0.059, 0.093], [s * 0.03, 0.047, 0.088], 0.011, locks, 0.011, Skin.Plain)
      k.beam([s * 0.028, 0.048, 0.088], [s * 0.043, 0.037, 0.077], 0.009, locks, 0.011, Skin.Plain)
      soft(k, s * 0.031, 0.022, 0.059, 0.02, 0.029, 0.023, tint(locks, 0.93))
      if (long) soft(k, s * 0.01, -0.006, 0.074, 0.022, 0.03, 0.021, tint(locks, 1.12))
    }
  }
  if (hat) {
    headgear(k, hat, c, n)
    return
  }
  if (soldier) {
    helmet(k, c, n)
    return
  }
  // The fringe is separate from the eyes, so the brow is still readable
  // under the moving shadow of a field hat.
  tailor(
    k,
    [
      [0.13, 0.089, 0.091, -0.002],
      [0.159, 0.088, 0.096, -0.003],
      [0.19, 0.079, 0.081, -0.008],
      [0.211, 0.045, 0.054, -0.014],
      [0.216, 0.002, 0.003, -0.02],
    ],
    locks,
    14
  )
  soft(k, 0, 0.109, -0.034, 0.091, 0.099, 0.08, locks)
  for (let j = 0; j < 12; j++) {
    const a = (j * tau) / 12
    const back = 0.5 - 0.5 * Math.cos(a)
    if (back < 0.19) continue
    const x = 0.074 * Math.sin(a),
      z = 0.081 * Math.cos(a)
    const len = 0.033 + back * (dress ? 0.093 : 0.037) + 0.011 * Math.sin(j * 3.41)
    soft(k, x, 0.156 - back * 0.081, z, 0.019, len * 0.84, 0.019, tint(locks, 0.98 + 0.106 * Math.cos(5 * j)))
  }
  if (dress) {
    for (let n = 0; n < 6; n++) {
      const a = (n - 2.5) * 0.242
      soft(
        k,
        0.073 * Math.sin(a),
        0.143 + n * 0.003,
        0.081 * Math.cos(a),
        0.023,
        0.024,
        0.016,
        tint(locks, 0.88 + n * 0.038)
      )
    }
  }
  if (role === 'bride') {
    tailor(
      k,
      [
        [0.141, 0.111, 0.109],
        [0.167, 0.106, 0.106],
      ],
      0x55702e,
      14
    )
    for (let j = 0; j < 17; j++) {
      const a = (j * tau) / 17
      const x = 0.108 * Math.sin(a),
        z = 0.106 * Math.cos(a)
      soft(k, x, 0.168, z, 0.023, 0.024, 0.022, [0xb63148, 0xff8984, 0xfffbdb][j % 3])
      soft(k, x, 0.186, z, 0.009, 0.008, 0.009, Gold)
    }
    for (let i = 0; i < 8; i++) {
      const veil = (j: number, t: number): Vec => [
        Math.sin(j * 0.393 - 1.57) * (0.1 + t * 0.081),
        0.15 - 0.557 * t,
        -0.04 - Math.cos(j * 0.393 - 1.57) * 0.092 - t * 0.113,
      ]
      k.quad(veil(i, 0), veil(i, 1), veil(i + 1, 1), veil(i + 1, 0), 0xfff2d5, Skin.Fabric)
    }
  } else if (role === 'groom') {
    tailor(
      k,
      [
        [0.13, 0.098, 0.105],
        [0.178, 0.097, 0.104],
        [0.212, 0.084, 0.091],
        [0.24, 0.037, 0.04],
        [0.243, 0.004, 0.004],
      ],
      red,
      14,
      Skin.Fabric
    )
    tailor(
      k,
      [
        [0.134, 0.103, 0.109],
        [0.16, 0.104, 0.11],
      ],
      Gold,
      14
    )
    for (let j = 0; j < 8; j++) {
      const a = (j * tau) / 8
      const p = (u: number, h: number): Vec => [0.105 * Math.sin(u), h, 0.111 * Math.cos(u)]
      k.tri(p(a - 0.39, 0.159), p(a + 0.39, 0.159), p(a, 0.214), Gold)
      soft(k, ...p(a, 0.209), 0.009, 0.012, 0.009, goldleaf)
    }
    soft(k, 0, 0.17, 0.114, 0.009, 0.014, 0.009, 0x2186a3)
  } else if (dress) {
    if (i === 1 || i === 5) {
      soft(k, 0, 0.155, -0.045, 0.111, 0.096, 0.112, 0xffebc6)
      tailor(
        k,
        [
          [0.134, 0.099, 0.102, -0.007],
          [0.148, 0.109, 0.106, -0.008],
          [0.189, 0.093, 0.092, -0.008],
        ],
        cloth,
        14,
        Skin.Fabric
      )
      for (const s of [-1, 1]) soft(k, 0.087 * s, 0.115, -0.047, 0.024, 0.067, 0.053, cloth)
    } else {
      soft(k, -0.002, 0.147, -0.092, 0.078, 0.08, 0.07, locks)
      tailor(
        k,
        [
          [0.147, 0.098, 0.099],
          [0.16, 0.096, 0.102],
        ],
        tint(c, 1.36),
        16,
        Skin.Fabric
      )
      for (let j = 0; j < 7; j++) {
        const s = (j % 2) * 2 - 1
        soft(
          k,
          0.093 + 0.012 * s,
          0.13 - j * 0.034,
          -0.047 + 0.017 * j,
          0.018,
          0.039,
          0.022,
          tint(locks, 1 + s * 0.08)
        )
      }
      soft(k, 0.094, -0.095, 0.071, 0.025, 0.014, 0.026, Gold)
    }
  } else if (role === 'pilgrim' || i === 0 || i === 6) {
    const felt = role === 'pilgrim'
    const dye = felt ? hide : Straw
    tailor(
      k,
      [
        [0.138, 0.149, 0.158],
        [0.15, 0.151, 0.157],
        [0.169, 0.087, 0.096],
      ],
      dye,
      18,
      felt ? Skin.Fabric : Skin.Straw
    )
    tailor(
      k,
      [
        [0.149, 0.109, 0.111],
        [0.206, 0.096, 0.099],
        [0.237, 0.072, 0.077],
        [0.244, 0.006, 0.006],
      ],
      felt ? c : tint(Straw, 0.97),
      14,
      felt ? Skin.Fabric : Skin.Straw
    )
    tailor(
      k,
      [
        [0.157, 0.112, 0.113],
        [0.175, 0.107, 0.109],
      ],
      felt ? Oak : tint(c, 0.83),
      16
    )
    if (felt) {
      soft(k, 0.035, 0.192, 0.1, 0.019, 0.022, 0.009, Cream)
      for (const x of [-1, 0, 1])
        k.beam([0.035, 0.176, 0.109], [0.035 + x * 0.012, 0.204, 0.107], 0.002, Gold, 0.003, Skin.Plain)
    }
  } else {
    tailor(
      k,
      [
        [0.133, 0.101, 0.103],
        [0.158, 0.096, 0.101],
        [0.178, 0.122, 0.128, 0, 0.041, -0.027],
        [0.207, 0.099, 0.108, -0.006, 0.027, -0.035],
        [0.227, 0.006, 0.006, -0.039, 0, -0.04],
      ],
      tint(c, 0.89),
      16,
      Skin.Fabric,
      6
    )
    tailor(
      k,
      [
        [0.132, 0.103, 0.104],
        [0.157, 0.104, 0.106],
      ],
      tint(c, 1.12),
      16,
      Skin.Fabric
    )
    soft(k, -0.061, 0.158, 0.083, 0.015, 0.015, 0.011, Gold)
  }
}
export function thigh() {
  const k = new Kit()
  tailor(
    k,
    [
      [-0.229, 0.028, 0.03, 0.004],
      [-0.208, 0.043, 0.044, 0.004],
      [-0.176, 0.041, 0.046, 0, 0.03],
      [-0.081, 0.057, 0.063, -0.008, 0.023],
      [0.013, 0.057, 0.061, 0, 0.015],
    ],
    0x68422b,
    10,
    Skin.Fabric,
    3
  )
  soft(k, 0, -0.209, 0.011, 0.036, 0.031, 0.038, 0x68442d)
  return k
}
export function gaiter() {
  const k = new Kit()
  tailor(
    k,
    [
      [-0.219, 0.027, 0.032],
      [-0.19, 0.031, 0.036],
      [-0.128, 0.034, 0.044, -0.003],
      [-0.077, 0.041, 0.051, -0.01],
      [-0.02, 0.04, 0.044],
      [0.011, 0.036, 0.041],
    ],
    0x603824,
    10
  )
  tailor(
    k,
    [
      [-0.066, 0.045, 0.054, -0.008],
      [-0.038, 0.047, 0.055, -0.006],
      [-0.025, 0.046, 0.054, -0.005],
    ],
    0x895032,
    10
  )
  for (let i = 0; i < 2; i++) {
    const h = -0.18 + i * 0.033
    tailor(
      k,
      [
        [h, 0.036 + i * 0.002, 0.042 + i * 0.003, -0.003],
        [h + 0.008, 0.036 + i * 0.002, 0.043 + i * 0.003, -0.003],
      ],
      0xa36a3c,
      10
    )
  }
  return k
}
export function shoe() {
  const k = new Kit()
  tailor(
    k,
    [
      [-0.049, 0.042, 0.083, 0.032],
      [-0.037, 0.044, 0.084, 0.032],
    ],
    0x302320,
    12
  )
  tailor(
    k,
    [
      [-0.038, 0.044, 0.084, 0.032],
      [-0.021, 0.042, 0.088, 0.034],
      [-0.006, 0.039, 0.08, 0.027],
      [0.012, 0.037, 0.055, 0.006],
      [0.046, 0.035, 0.041, -0.002],
    ],
    0x714026,
    12
  )
  tailor(
    k,
    [
      [0.006, 0.04, 0.063, 0.01],
      [0.015, 0.04, 0.06, 0.008],
    ],
    0x452416,
    12
  )
  k.box(0.022, 0.015, 0.056, 0.014, 0.009, 0.009, Gold)
  return k
}
export const humerus = 0.166,
  radiusBone = 0.181
export function sleeve(guard: boolean) {
  const k = new Kit()
  tailor(
    k,
    [
      [-0.179, 0.035, 0.038],
      [-0.145, 0.044, 0.043, 0, 0.065],
      [-0.088, 0.047, 0.05, 0, 0.069],
      [-0.025, 0.055, 0.057],
      [0.02, 0.049, 0.048],
      [0.042, 0.024, 0.021],
      [0.045, 0.002, 0.003],
    ],
    guard ? 0x656567 : cloth,
    12,
    Skin.Fabric,
    4
  )
  tailor(
    k,
    [
      [-0.164, 0.041, 0.045, 0, 0.074],
      [-0.147, 0.044, 0.045, 0, 0.093],
      [-0.129, 0.047, 0.048, 0, 0.054],
    ],
    guard ? tint(steel, 0.71) : wool,
    12,
    Skin.Fabric,
    4
  )
  if (guard) {
    tailor(
      k,
      [
        [-0.08, 0.06, 0.062],
        [-0.059, 0.063, 0.065],
        [-0.022, 0.061, 0.063],
        [0.021, 0.052, 0.054],
        [0.044, 0.032, 0.031],
        [0.053, 0.004, 0.004],
      ],
      steel,
      12
    )
    tailor(
      k,
      [
        [-0.077, 0.062, 0.064],
        [-0.069, 0.063, 0.065],
      ],
      Gold,
      12
    )
    for (let i = 0; i < 8; i++) {
      const a = (i * tau) / 8
      soft(k, 0.063 * Math.cos(a), -0.051, 0.065 * Math.sin(a), 0.004, 0.005, 0.004, Gold)
    }
  }
  return k
}
export function arm(guard: boolean) {
  const k = new Kit()
  tailor(
    k,
    [
      [-0.167, 0.025, 0.026],
      [-0.119, 0.027, 0.028],
      [-0.06, 0.036, 0.038, 0, 0.033],
      [-0.014, 0.039, 0.037, 0, 0.042],
      [0.018, 0.032, 0.033],
    ],
    guard ? 0x636468 : 0xd19768,
    10
  )
  soft(k, 0, 0, 0, 0.038, 0.038, 0.038, guard ? Metal : 0xeac692)
  if (guard) {
    tailor(
      k,
      [
        [-0.157, 0.034, 0.033],
        [-0.067, 0.041, 0.041],
        [-0.05, 0.043, 0.043],
      ],
      0x684532,
      10
    )
    for (const h of [-0.143, -0.068])
      tailor(
        k,
        [
          [h, 0.036 + (h + 0.143) * 0.1, 0.035 + (h + 0.143) * 0.1],
          [h + 0.008, 0.037 + (h + 0.143) * 0.1, 0.036 + (h + 0.143) * 0.1],
        ],
        0xc89252,
        10
      )
  } else {
    tailor(
      k,
      [
        [-0.044, 0.04, 0.043, 0, 0.04],
        [-0.026, 0.046, 0.048, 0, 0.059],
        [-0.012, 0.045, 0.045, 0, 0.06],
        [0.01, 0.039, 0.04, 0, 0.041],
      ],
      cloth,
      12,
      Skin.Fabric,
      4
    )
    tailor(
      k,
      [
        [-0.146, 0.028, 0.029],
        [-0.134, 0.028, 0.03],
      ],
      hide,
      10
    )
  }
  return k
}
export function fist(guard: boolean) {
  const k = new Kit(),
    skin = guard ? hide : 0xe6a16c
  soft(k, 0, 0, 0, 0.032, 0.041, 0.029, skin)
  for (let i = 0; i < 4; i++)
    soft(k, 0.009, 0.025 - i * 0.014, 0.016, 0.025, 0.01, 0.021, tint(skin, 0.931 - 0.027 * i))
  soft(k, 0.018, 0.02, -0.007, 0.021, 0.022, 0.035, tint(skin, 1.08))
  return k
}
export function hauberk() {
  const k = new Kit()
  tailor(
    k,
    [
      [0.282, 0.141, 0.116, -0.005],
      [0.318, 0.148, 0.119, -0.005],
    ],
    0x747b82,
    16,
    Skin.Stone
  )
  tailor(
    k,
    [
      [0.558, 0.121, 0.089],
      [0.599, 0.126, 0.096],
      [0.667, 0.14, 0.103],
      [0.701, 0.149, 0.092],
      [0.727, 0.124, 0.08],
    ],
    steel,
    14,
    Skin.Stone
  )
  for (const s of [-1, 1])
    k.quad(
      [s * 0.041, 0.555, 0.108],
      [0, 0.554, 0.107],
      [0, 0.713, 0.118],
      [s * 0.066, 0.706, 0.107],
      0x384759,
      Skin.Fabric
    )
  for (const y of [0.57, 0.592, 0.614, 0.636]) k.box(0, y, 0.118, 0.043, 0.008, 0.012, Gold)
  return k
}
export function shield(side: number) {
  const k = new Kit(),
    { field, charge } = heralds[side]
  const outline = [
    [-0.153, 0.076],
    [-0.148, 0.165],
    [-0.117, 0.181],
    [0, 0.194],
    [0.117, 0.181],
    [0.148, 0.165],
    [0.153, 0.076],
    [0.144, -0.023],
    [0.126, -0.099],
    [0.085, -0.157],
    [0, -0.224],
    [-0.085, -0.157],
    [-0.126, -0.099],
    [-0.144, -0.023],
  ]
  const p = (j: number, r: number, d: number): Vec => {
    const [x, y] = outline[j % outline.length]
    return [x * r, y * r, d - x * x * r * r * 0.99]
  }
  for (let i = 0; i < outline.length; i++) {
    k.quad(p(i, 1, 0), p(i + 1, 1, 0), p(i + 1, 1, 0.024), p(i, 1, 0.024), Dark, Skin.Wood)
    k.quad(p(i, 1, 0.024), p(i + 1, 1, 0.024), p(i + 1, 0.925, 0.029), p(i, 0.925, 0.029), Gold)
    k.quad(p(i, 0.922, 0.028), p(i + 1, 0.922, 0.028), p(i + 1, 0.47, 0.031), p(i, 0.47, 0.031), field, Skin.Fabric)
    k.tri(p(i, 0.47, 0.031), p(i + 1, 0.47, 0.031), [0, 0, 0.032], field, Skin.Fabric)
    k.tri(p(i, 1, 0.002), p(i + 1, 1, 0.002), [0, 0, 0.003], Oak, Skin.Wood)
    soft(k, ...p(i, 0.958, 0.028), 0.004, 0.004, 0.004, goldleaf)
  }
  k.beam([0, 0.086, -0.013], [0, -0.083, -0.013], 0.023, hide, 0.027, Skin.Plain)
  arms(k, side, 0.021, 0.039, 0.152, charge)
  return k
}

export function pike(side: number) {
  const k = new Kit()
  k.cylinder(0, -0.541, 0, 0.014, 0.011, 1.481, Wood, 8, Skin.Wood)
  k.cylinder(0, -0.555, 0, 0.008, 0.019, 0.062, Metal, 8)
  k.cylinder(0, -0.085, 0, 0.017, 0.017, 0.144, hide, 8)
  k.cylinder(0, 0.84, 0, 0.018, 0.02, 0.13, steel, 8)
  for (const y of [-0.087, 0.052, 0.831, 0.911]) k.cylinder(0, y, 0, 0.021, 0.021, 0.013, Gold, 8)
  for (const a of [-1, 1])
    for (const b of [-1, 1]) {
      k.quad(
        [0, 0.916, 0.014 * a],
        [b * 0.04, 0.965, 0],
        [0, 1.148, 0],
        [0, 0.977, 0.014 * a],
        a * b === 1 ? silver : steel
      )
    }
  for (let j = 0; j < 4; j++) {
    const p = (i: number, h: number): Vec => [
      -i * 0.044,
      0.812 - h - 0.006 * i - 0.008 * Math.sin(1.43 * i),
      0.021 * Math.sin(i * 1.52),
    ]
    k.quad(
      p(j, 0),
      p(j, 0.079 * (1 - j / 5)),
      p(j + 1, 0.079 * (1 - (j + 1) / 5)),
      p(j + 1, 0),
      j === 1 ? heralds[side].trim : heralds[side].coat,
      Skin.Fabric
    )
  }
  return k
}
export function longbow() {
  const k = new Kit()
  for (const s of [-1, 1]) {
    const curve: Vec[] = [
      [0, 0, 0],
      [0, 0.146 * s, -0.013],
      [0, 0.246 * s, -0.045],
      [0, 0.341 * s, -0.111],
      [0, 0.444 * s, -0.168],
      [0, 0.47 * s, -0.158],
    ]
    for (let i = 1; i < curve.length; i++)
      k.beam(curve[i - 1], curve[i], 0.023 - i * 0.0021, Oak, 0.026 - i * 0.002, Skin.Wood)
    k.beam([0, s * 0.439, -0.165], [0, 0, -0.165], 0.004, Cream, 0.004, Skin.Plain)
    k.cylinder(0, 0.06 * s, 0, 0.018, 0.018, 0.015, Gold, 7)
  }
  k.cylinder(0, -0.055, 0, 0.017, 0.016, 0.118, hide, 8)
  return k
}

/** One joint at either shoulder is enough once a person is smaller than the
 * dial of the compass. Keep the hem, head covering and colour consistent. */
export function distantVillager(c: number, i: number) {
  const m = new Kit()
  const dress = i % 2 === 1,
    hat = i === 0 || i === 6
  tailor(
    m,
    [
      [dress ? 0.058 : 0.36, dress ? 0.177 : 0.134, dress ? 0.143 : 0.105],
      [0.52, 0.092, 0.074],
      [0.699, 0.146, 0.094],
      [0.75, 0.066, 0.059],
    ],
    c,
    7,
    Skin.Fabric
  )
  tailor(
    m,
    [
      [0.504, 0.109, 0.081],
      [0.536, 0.104, 0.081],
    ],
    hide,
    7
  )
  soft(m, 0, 0.853, 0, 0.089, 0.113, 0.09, faces[i % faces.length])
  soft(m, 0, 0.883, -0.044, 0.09, 0.108, 0.089, hair[i] ?? 0xd9d3c6)
  if (!dress || i === 1 || i === 5)
    m.cylinder(0, 0.896, 0, hat ? 0.157 : 0.104, 0.084, 0.093, hat ? Straw : dress ? Cream : c, 7)
  if (dress && i !== 5)
    m.quad([-0.108, 0.12, 0.159], [0.108, 0.12, 0.159], [0.075, 0.52, 0.085], [-0.075, 0.52, 0.085], cloth)
  return m
}

export type Hat = 'kettle' | 'bascinet' | 'pot' | 'coif' | 'hood'
/** Rings around the head that leave the face open, for a mail aventail or
 * the sides of a hood. Angles within `gap` of the nose stay uncovered. */
function curtain(k: Kit, rows: Section[], colour: number, gap: number, fabric = Skin.Fabric, n = 16) {
  const at = ([y, w, d, z = 0]: Section, a: number): Vec => [Math.sin(a) * w, y, z + Math.cos(a) * d]
  for (let i = 1; i < rows.length; i++)
    for (let j = 0; j < n; j++) {
      const a = gap + ((tau - 2 * gap) * j) / n,
        b = gap + ((tau - 2 * gap) * (j + 1)) / n
      const v0 = i / rows.length
      k.quad(at(rows[i - 1], a), at(rows[i - 1], b), at(rows[i], b), at(rows[i], a), colour, fabric, [
        1 - 0.25 * v0,
        1 - 0.25 * v0,
        0.75 - 0.2 * v0,
        0.75 - 0.2 * v0,
      ])
    }
}
/** Iron hats of the companies, the robbers' cooking pot and a cloth hood. */
export function headgear(k: Kit, hat: Hat, c: number, i: number) {
  const iron = 0x8d989f
  if (hat === 'kettle') {
    tailor(
      k,
      [
        [0.118, 0.099, 0.108],
        [0.168, 0.097, 0.104],
        [0.214, 0.078, 0.083, -0.004],
        [0.245, 0.04, 0.043, -0.008],
        [0.255, 0.004, 0.004, -0.009],
      ],
      iron,
      16
    )
    // The brim slopes down like the eaves of a roof and throws a shadow
    // over the eyes. A rolled edge keeps it from looking like tin.
    tailor(
      k,
      [
        [0.13, 0.1, 0.11],
        [0.118, 0.12, 0.13],
        [0.092, 0.168, 0.176],
        [0.083, 0.174, 0.182],
      ],
      tint(iron, 1.1),
      20
    )
    tailor(
      k,
      [
        [0.08, 0.176, 0.184],
        [0.087, 0.178, 0.186],
        [0.094, 0.172, 0.18],
      ],
      tint(iron, 0.72),
      20
    )
    k.beam([0, 0.252, -0.1], [0, 0.257, 0.1], 0.012, tint(iron, 1.18), 0.03, Skin.Plain)
    for (const s of [-1, 1]) k.beam([s * 0.085, 0.12, 0.01], [s * 0.04, 0.0, 0.05], 0.01, hide, 0.01, Skin.Plain)
    for (let n = 0; n < 10; n++) {
      const a = (n * tau) / 10
      soft(k, 0.1 * Math.sin(a), 0.126, 0.108 * Math.cos(a), 0.005, 0.005, 0.005, tint(iron, 0.8))
    }
  } else if (hat === 'bascinet') {
    tailor(
      k,
      [
        [0.11, 0.1, 0.11, -0.004],
        [0.17, 0.098, 0.106, -0.012],
        [0.225, 0.074, 0.082, -0.026],
        [0.27, 0.036, 0.042, -0.044],
        [0.3, 0.003, 0.003, -0.058],
      ],
      0xa3adb3,
      16
    )
    // The aventail hangs from a row of staples and spreads over the shoulders.
    curtain(
      k,
      [
        [0.112, 0.1, 0.11, -0.004],
        [0.05, 0.106, 0.11, -0.01],
        [-0.01, 0.13, 0.13, -0.016],
        [-0.06, 0.168, 0.15, -0.02],
        [-0.075, 0.176, 0.152, -0.02],
      ],
      0x6f767c,
      0.62,
      Skin.Stone
    )
    tailor(
      k,
      [
        [-0.02, 0.07, 0.07, 0.03],
        [-0.06, 0.14, 0.13, 0.01],
      ],
      0x6f767c,
      14,
      Skin.Stone
    )
    tailor(
      k,
      [
        [0.105, 0.102, 0.113, -0.004],
        [0.118, 0.103, 0.114, -0.004],
      ],
      Gold,
      16
    )
    for (const s of [-1, 1]) soft(k, s * 0.09, 0.14, 0.05, 0.008, 0.008, 0.008, Gold)
  } else if (hat === 'pot') {
    // A cooking pot with a handle, rust on the rim. Not every robber owns one.
    const pot = i % 2 ? 0x6c665d : 0x7a6a58
    tailor(
      k,
      [
        [0.112, 0.118, 0.12],
        [0.124, 0.122, 0.124],
        [0.13, 0.112, 0.114],
        [0.2, 0.104, 0.107],
        [0.234, 0.094, 0.096],
        [0.242, 0.07, 0.072],
        [0.246, 0.004, 0.004],
      ],
      pot,
      14,
      Skin.Stone
    )
    k.tube([0.1, 0.2, 0.02], [0.17, 0.215, 0.03], 0.009, 0.009, tint(pot, 0.8), Skin.Plain, 5)
    k.tube([0.17, 0.215, 0.03], [0.175, 0.17, 0.03], 0.009, 0.009, tint(pot, 0.8), Skin.Plain, 5)
    k.tube([0.175, 0.17, 0.03], [0.11, 0.155, 0.02], 0.009, 0.009, tint(pot, 0.8), Skin.Plain, 5)
    soft(k, -0.06, 0.2, 0.08, 0.03, 0.02, 0.01, 0x8a5634)
    soft(k, 0.08, 0.13, -0.06, 0.025, 0.012, 0.012, 0x8a5634)
  } else if (hat === 'coif') {
    // A padded arming cap of brown linen, quilted in rings, with a lace
    // under the chin. Worn alone it is the cheap helmet of the halberdier.
    const cap = 0x8a6a45
    tailor(
      k,
      [
        [0.05, 0.09, 0.092, -0.014],
        [0.12, 0.1, 0.107, -0.004],
        [0.18, 0.095, 0.101, -0.006],
        [0.218, 0.064, 0.07, -0.012],
        [0.236, 0.004, 0.004, -0.014],
      ],
      cap,
      14,
      Skin.Fabric,
      7
    )
    for (const y of [0.1, 0.15, 0.195])
      tailor(
        k,
        [
          [y - 0.003, y < 0.12 ? 0.101 : y < 0.17 ? 0.1 : 0.088, y < 0.12 ? 0.107 : y < 0.17 ? 0.106 : 0.094, -0.005],
          [y + 0.003, y < 0.12 ? 0.101 : y < 0.17 ? 0.1 : 0.088, y < 0.12 ? 0.107 : y < 0.17 ? 0.106 : 0.094, -0.005],
        ],
        tint(cap, 0.6),
        14
      )
    for (const s of [-1, 1])
      k.beam([s * 0.085, 0.07, 0.0], [s * 0.03, 0.005, 0.06], 0.008, tint(cap, 0.7), 0.008, Skin.Plain)
  } else {
    // A hood with a shoulder cape and a long tail, in the colour of the lord.
    tailor(
      k,
      [
        [0.13, 0.1, 0.104, -0.004],
        [0.17, 0.099, 0.104, -0.006],
        [0.212, 0.076, 0.082, -0.014],
        [0.236, 0.03, 0.036, -0.03],
        [0.24, 0.003, 0.003, -0.034],
      ],
      c,
      14,
      Skin.Fabric,
      4
    )
    curtain(
      k,
      [
        [0.15, 0.104, 0.108, -0.004],
        [0.08, 0.112, 0.112, -0.008],
        [0.01, 0.12, 0.124, -0.01],
      ],
      c,
      0.85
    )
    tailor(
      k,
      [
        [0.02, 0.092, 0.098, 0.02],
        [-0.035, 0.15, 0.14, 0.004, 0.06],
        [-0.085, 0.188, 0.152, 0, 0.09],
        [-0.1, 0.19, 0.154, 0, 0.09],
      ],
      tint(c, 0.9),
      16,
      Skin.Fabric,
      7
    )
    for (let n = 0; n < 4; n++) {
      const u = n / 4,
        v = (n + 1) / 4
      const q = (t: number): Vec => [0.01 * Math.sin(t * 5), 0.235 - t * 0.3, -0.04 - t * 0.1 - 0.06 * t * t]
      k.beam(q(u), q(v), 0.036 - n * 0.006, tint(c, 0.86), 0.03 - n * 0.005, Skin.Fabric)
    }
  }
}

export type Garb = 'sword' | 'quilt' | 'jack' | 'gunner' | 'robber'
const rags = [0x5a6b35, 0x6e5434, 0x5d5a4c, 0x4c5e3b, 0x7c6440],
  soot = [0x2e2925, 0x3a3029, 0x27292b, 0x342b24, 0x2b2622]
/** Clothes of a company, built on the plain tunic or the guard's surcote. */
export function uniform(k: Kit, garb: Garb, herald: number, i: number) {
  const l = heralds[herald]
  if (garb === 'sword') {
    garment(k, 'guard', l.coat, i, k, herald)
    tailor(
      k,
      [
        [0.262, 0.15, 0.121, -0.004],
        [0.316, 0.152, 0.121, -0.004],
      ],
      0x7a8188,
      16,
      Skin.Stone
    )
    tailor(
      k,
      [
        [0.704, 0.15, 0.094],
        [0.737, 0.132, 0.084],
        [0.772, 0.07, 0.066],
      ],
      0x8c949a,
      14,
      Skin.Stone
    )
    return
  }
  if (garb === 'gunner' || garb === 'robber') {
    const cloth = l.dark ? soot : rags
    const c = garb === 'robber' ? cloth[i % cloth.length] : tint(l.coat, 0.82)
    garment(k, 'citizen', c, i % 2 ? i + 1 : i, k, herald)
    if (garb === 'gunner') {
      // A scorched leather apron, a bag of match cord and a powder horn.
      tailor(
        k,
        [
          [0.3, 0.12, 0.13, 0.03],
          [0.54, 0.108, 0.104, 0.012],
        ],
        0x4a2c1c,
        14,
        Skin.Plain
      )
      k.beam([-0.1, 0.71, 0.05], [0.12, 0.5, 0.09], 0.016, l.trim, 0.012, Skin.Fabric)
      k.tube([0.12, 0.5, 0.1], [0.16, 0.42, 0.09], 0.024, 0.01, 0xe4d2a8, Skin.Plain, 6)
      soft(k, -0.12, 0.47, 0.03, 0.035, 0.045, 0.035, 0x6a4a2a)
      tailor(
        k,
        [
          [0.704, 0.148, 0.09],
          [0.73, 0.13, 0.08],
          [0.76, 0.06, 0.055],
        ],
        l.coat,
        14,
        Skin.Fabric
      )
    } else {
      // Patches of other cloth and a torn hem.
      for (let n = 0; n < 4; n++) {
        const a = n * 1.9 + i,
          y = 0.42 + (n % 3) * 0.1
        const x = Math.sin(a) * 0.12,
          z = Math.cos(a) * 0.095
        k.at(x * 1.04, y, z * 1.06, a, () =>
          k.quad(
            [-0.035, -0.03, 0],
            [0.035, -0.032, 0],
            [0.032, 0.03, 0],
            [-0.03, 0.033, 0],
            cloth[(i + n + 2) % 5],
            Skin.Fabric
          )
        )
      }
      for (let n = 0; n < 9; n++) {
        const a = (n * tau) / 9 + i
        const p = (u: number, h: number): Vec => [Math.sin(u) * 0.15, h, Math.cos(u) * 0.114]
        k.tri(
          p(a - 0.25, 0.36),
          p(a + 0.25, 0.36),
          p(a + 0.05 * Math.sin(n * 3), 0.31 - 0.02 * (n % 3)),
          tint(c, 0.85),
          Skin.Fabric
        )
      }
      k.beam([-0.11, 0.72, 0.06], [0.11, 0.52, 0.1], 0.018, 0x5a3a22, 0.012, Skin.Plain)
    }
    return
  }
  // Gambeson for the halberdiers, a shorter jack for the crossbows. Many
  // vertical channels of quilting carry the light round the body.
  const long = garb === 'quilt'
  const c = long ? tint(l.coat, 1.04) : 0xb49a6c
  const hem = long ? 0.262 : 0.34
  tailor(
    k,
    [
      [hem, 0.158, 0.128, -0.003, 0.045],
      [hem + 0.03, 0.156, 0.126, -0.003, 0.045],
      [0.42, 0.136, 0.106, 0, 0.042],
      [0.5, 0.122, 0.095, 0, 0.04],
      [0.56, 0.124, 0.096, 0, 0.038],
      [0.62, 0.136, 0.102, 0.003, 0.034],
      [0.67, 0.15, 0.108, 0.003, 0.03],
      [0.706, 0.158, 0.098, 0, 0.025],
      [0.736, 0.132, 0.084],
      [0.762, 0.074, 0.068],
      [0.79, 0.064, 0.06],
    ],
    c,
    28,
    Skin.Fabric,
    14
  )
  tailor(
    k,
    [
      [hem - 0.004, 0.162, 0.131, -0.003, 0.045],
      [hem + 0.014, 0.161, 0.13, -0.003, 0.045],
    ],
    long ? l.trim : l.coat,
    28,
    Skin.Fabric,
    14
  )
  // Stitched channels: dark seams down the body, following its swell.
  const seam = tint(c, 0.62)
  const prof: [number, number, number][] = [
    [hem + 0.02, 0.16, 0.13],
    [0.42, 0.139, 0.109],
    [0.5, 0.125, 0.098],
    [0.56, 0.127, 0.099],
    [0.62, 0.139, 0.105],
    [0.68, 0.153, 0.11],
  ]
  for (let j = 0; j < 16; j++) {
    const a = ((j + 0.5) * tau) / 16
    if (Math.abs(Math.sin(a)) > 0.97) continue
    for (let r = 1; r < prof.length; r++) {
      const p = ([y, w, d]: [number, number, number]): Vec => [Math.sin(a) * w, y, Math.cos(a) * d]
      if (prof[r][0] <= prof[r - 1][0]) continue
      k.beam(p(prof[r - 1]), p(prof[r]), 0.006, seam, 0.004, Skin.Plain)
    }
  }
  for (const [y, w, d] of [prof[1], prof[4]])
    tailor(
      k,
      [
        [y - 0.004, w + 0.002, d + 0.002],
        [y + 0.004, w + 0.002, d + 0.002],
      ],
      seam,
      28
    )
  tailor(
    k,
    [
      [0.495, 0.126, 0.099],
      [0.53, 0.125, 0.098],
    ],
    hide,
    16
  )
  k.box(-0.012, 0.512, 0.1, 0.04, 0.03, 0.012, Gold)
  for (let n = 0; n < 6; n++)
    soft(k, 0.004, 0.57 + n * 0.035, 0.1 + 0.006 * Math.sin(n), 0.007, 0.007, 0.006, 0x3d2a1c)
  tailor(
    k,
    [
      [0.718, 0.052, 0.048],
      [0.8, 0.046, 0.039, 0.005],
    ],
    faces[i % faces.length],
    10
  )
  if (long) arms(k, herald, 0.638, 0.108, 0.05, l.charge)
  else {
    // The bolts hang at the right hip, fletched in the lord's colours.
    k.box(0.13, 0.42, 0.02, 0.07, 0.16, 0.06, 0x5b3520)
    k.box(0.13, 0.5, 0.02, 0.078, 0.02, 0.068, Gold)
    for (let n = 0; n < 5; n++) {
      const x = 0.112 + (n % 3) * 0.016,
        z = 0.005 + Math.floor(n / 3) * 0.025
      k.beam([x, 0.5, z], [x, 0.56, z], 0.008, Oak, 0.008, Skin.Plain)
      k.tri([x, 0.56, z], [x, 0.53, z - 0.012], [x, 0.53, z + 0.012], n % 2 ? l.coat : cloth)
    }
    k.beam([0.1, 0.52, 0.05], [0.04, 0.53, 0.09], 0.012, hide, 0.01, Skin.Plain)
  }
}
