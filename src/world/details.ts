import { Kit, type Vec } from './kit'
import { Stone, Wood, Oak, Metal, Dark, Ink, Gold, Cream, Leaf, tint, Straw, Clay } from './palette'
import { Skin } from './materials'
import { Random, tau } from './random'

export interface Marker {
  p: Vec
  size: number
  side: number
  yaw: number
}
export class HouseKit extends Kit {
  flags: Marker[] = []
  smoke: Vec[] = []
  lights: Vec[] = []
  sails?: Vec
  wheel?: Vec
  flag(x: number, y: number, z: number, size: number, side: number, yaw = 0) {
    this.cylinder(x, y, z, 0.041 * size, 0.029 * size, 1.66 * size, Dark, 7)
    this.blob(x, y + size * 1.67, z, 0.072 * size, 0.111 * size, 0.072 * size, Gold)
    this.flags.push({ p: this.world([x, y + size * 1.58, z]), size, side, yaw })
  }
  lamp(x: number, y: number, z: number) {
    this.lights.push(this.world([x, y, z]))
  }
}

/** Vertical arch in local XY, facing +Z. Leaves the middle genuinely open.
 * Segmented stone blocks are cut radially at the springing line. */
export function arch(
  m: Kit,
  x: number,
  y: number,
  z: number,
  r: number,
  thick: number,
  depth: number,
  n = 11,
  color = Stone,
  rise = r
) {
  const block = (t: number, s: number, d: number): Vec => [
    x + Math.cos(t) * (r + s),
    y + Math.sin(t) * (rise + s),
    z + d,
  ]
  for (let i = 0; i < n; i++) {
    const a = (i * Math.PI) / n + 0.003,
      b = ((i + 1) * Math.PI) / n - 0.003,
      k = i === (n - 1) / 2
    const h = thick * (k ? 1.26 : 1),
      d = depth * 0.5 + (k ? 0.035 : 0)
    const col = tint(color, 0.93 + 0.08 * Math.sin(i * 76))
    const v = [block(a, 0, d), block(a, h, d), block(b, h, d), block(b, 0, d)]
    const u = v.map(([px, py]): Vec => [px, py, z - d])
    m.face(v, col, Skin.Plaster)
    m.face([...u].reverse(), col, Skin.Plaster)
    for (const j of [1, 3]) {
      const next = (j + 1) % 4
      m.quad(v[j], u[j], u[next], v[next], j === 3 ? tint(col, 0.72) : col)
    }
  }
}

export function windowBox(
  m: HouseKit,
  x: number,
  y: number,
  z: number,
  w = 0.42,
  h = 0.55,
  shutters = 0,
  arched = false,
  closed = false
) {
  const half = w * 0.5,
    bot = y - h / 2,
    top = y + h / 2
  m.box(x, y, z, w + 0.095, h + 0.09, 0.07, Dark)
  if (closed && shutters && !arched) {
    m.box(x, bot - 0.045, z + 0.055, w + 0.19, 0.08, 0.19, 0xcfbfa1)
    for (const sign of [-1, 1]) {
      const leaf = x + sign * w * 0.251
      m.box(leaf, y, z + 0.064, w * 0.474, h + 0.005, 0.066, shutters, Skin.Board, 0.78)
      m.beam(
        [leaf + sign * w * 0.154, bot + h * 0.19, z + 0.101],
        [leaf - sign * w * 0.154, top - h * 0.19, z + 0.101],
        0.028,
        tint(shutters, 0.76),
        0.022
      )
      for (const d of [-1, 1]) {
        m.box(leaf, y + h * 0.32 * d, z + 0.109, w * 0.476, 0.034, 0.022, Metal)
        m.cylinder(x + sign * (half + 0.011), y + h * 0.32 * d - 0.053, z + 0.112, 0.013, 0.013, 0.094, Dark, 6)
      }
    }
    m.box(x, y - 0.04, z + 0.127, 0.117, 0.027, 0.02, Metal)
    m.box(x + 0.047, y - 0.04, z + 0.139, 0.017, 0.056, 0.018, Gold)
    return
  }
  m.box(x, y, z + 0.04, w, h, 0.03, 0x30414d, Skin.Glass)
  if (arched) {
    for (let i = 0; i < 8; i++) {
      const arcs = (n: number): Vec => [
        x + Math.cos((n * Math.PI) / 8) * half,
        top + Math.sin((n * Math.PI) / 8) * half,
        z + 0.056,
      ]
      m.tri([x, top, z + 0.056], arcs(i), arcs(i + 1), 0x293d44, Skin.Glass)
    }
    arch(m, x, top, z + 0.025, half, 0.058, 0.092, 7, 0xe2d1af)
  }
  m.box(x, bot - 0.045, z + 0.055, w + 0.19, 0.08, 0.19, 0xcfbfa1)
  m.box(x, y, z + 0.065, 0.04, h, 0.038, 0xbf9662)
  m.box(x, y + 0.07, z + 0.066, w, 0.04, 0.039, 0xb38a5d)
  if (shutters)
    for (const sign of [-1, 1]) {
      m.box(x + (half + w * 0.24 + 0.05) * sign, y, z + 0.023, w * 0.45, h + 0.035, 0.075, shutters, Skin.Board, 0.7)
      for (const a of [-1, 1])
        m.box(x + (half + w * 0.24 + 0.05) * sign, y + h * 0.32 * a, z + 0.065, w * 0.45, 0.036, 0.027, Metal)
    }
  // Leading follows the glass, inside the existing wooden transom.
  m.finish((k, royal) => {
    const oak = 0x875732
    for (const d of [-1, 1]) {
      k.box(x + d * (half + 0.024), y, z + 0.048, 0.039, h + 0.056, 0.048, oak, Skin.Wood, 0.74)
      k.box(x, y + d * (h * 0.5 + 0.021), z + 0.043, w + 0.12, 0.041, 0.046, oak, Skin.Wood)
      if (!shutters) continue
      const pos = x + (half + w * 0.24 + 0.05) * d
      k.beam(
        [pos - d * w * 0.185, y - h * 0.301, z + 0.062],
        [pos + d * w * 0.19, y + h * 0.311, z + 0.062],
        0.029,
        tint(shutters, 0.86),
        0.026
      )
      for (const q of [-1, 1]) {
        k.cylinder(pos - w * 0.222 * d, y + h * 0.32 * q - 0.035, z + 0.083, 0.012, 0.012, 0.07, 0x353533, 5)
        for (const s of [-1, 1])
          k.blob(pos + w * 0.141 * s, y + h * 0.32 * q, z + 0.082, 0.009, 0.009, 0.006, 0xb9a382)
      }
    }
    if (!royal || w < 0.249) return
    for (const sign of [-1, 1]) {
      // Clip each diamond lead to the pane. No decorative bars over the
      // plaster, even for narrow dormers.
      for (let j = -4; j <= 4; j++) {
        const a = Math.max(0, j / 4),
          b = Math.min(1, 1 + j / 4)
        if (b - a < 0.02) continue
        const pane = (n: number): Vec => [x + sign * w * (n - 0.5), bot + h * (n - j / 4), z + 0.057]
        k.beam(pane(a), pane(b), 0.0068, 0x8c8672, 0.004, Skin.Plain)
      }
    }
    for (const d of [-1, 1])
      k.box(x + w * d * 0.31, bot - 0.089, z + 0.064, 0.052, 0.082, 0.115, 0xaa9580, Skin.Plaster)
  })
  m.lamp(x, y, z + 0.124)
}

/** A recessed plank door. Vertical grain, iron straps with flared ends and
 * the knocker are visible from the path. Depth stays inside the doorstep. */
export function door(m: HouseKit, x: number, y: number, z: number, w = 0.65, h = 1.02, color = Oak) {
  m.at(x, y, z, 0, () => {
    const post = tint(Wood, 0.92)
    m.box(0, h / 2, 0.017, w + 0.147, h + 0.076, 0.119, Dark, Skin.Wood, 0.61)
    for (const s of [-1, 1])
      m.beam([s * (w * 0.5 + 0.042), 0.012, 0.077], [s * (w * 0.5 + 0.042), h + 0.032, 0.077], 0.084, post, 0.115)
    m.box(0, h + 0.026, 0.084, w + 0.225, 0.094, 0.127, Wood, Skin.Wood)
    for (let i = 0; i < 6; i++) {
      const left = w * (i / 6 - 0.5),
        right = left + w / 6 - 0.006
      const a = left + 0.003,
        b = right + 0.003,
        front = 0.088 + 0.002 * Math.sin(i * 47)
      const oak = tint(color, 1.04 + Math.sin(i * 7) * 0.115)
      m.face(
        [
          [a, 0.018, front],
          [b, 0.018, front],
          [b, h - 0.01, front],
          [a, h - 0.01, front],
        ],
        oak,
        Skin.Wood,
        [
          [0, 0.07],
          [0, 0.91],
          [1, 0.91],
          [1, 0.07],
        ],
        [0.33, 0.39, 0.938, 0.91]
      )
    }
    const iron = 0x343238
    for (const a of [0.226, 0.786]) {
      m.box(-w * 0.084, h * a, 0.102, w * 0.857, 0.037, 0.023, iron)
      m.tri([w * 0.333, h * a - 0.035, 0.115], [w * 0.451, h * a, 0.115], [w * 0.333, h * a + 0.035, 0.115], iron)
    }
    m.box(w * 0.304, 0.482 * h, 0.101, 0.064, 0.108, 0.026, iron)
    m.blob(w * 0.304, 0.505 * h, 0.124, 0.026, 0.024, 0.021, Gold, 0.71, 0.01, Skin.Plain, true)
    m.box(0, -0.013, 0.167, w + 0.31, 0.131, 0.396, 0xb6ab99, Skin.Stone, 0.46)
    m.finish((k, royal) => {
      for (const s of [-1, 1]) {
        const x = s * (w * 0.5 + 0.046)
        k.box(x, 0.133, 0.081, 0.107, 0.194, 0.131, 0x897964, Skin.Stone, 0.73)
        k.box(x, h - 0.046, 0.08, 0.102, 0.049, 0.128, Oak, Skin.Wood)
        k.tube([x, h - 0.198, 0.126], [x - s * 0.154, h - 0.02, 0.126], 0.026, 0.028, Wood, Skin.Wood, 6)
        k.blob(x, h + 0.025, 0.154, 0.014, 0.014, 0.008, 0xb48b47)
      }
      for (const a of [0.226, 0.786]) {
        const v = h * a
        k.cylinder(-0.498 * w, v - 0.047, 0.114, 0.019, 0.019, 0.094, 0x49474b, 7)
        for (let i = 0; i < 5; i++) k.blob(w * (-0.417 + 0.174 * i), v, 0.117, 0.009, 0.009, 0.007, 0x938777)
        if (royal)
          for (const d of [-1, 1]) {
            k.tube([0.229 * w, v, 0.116], [0.302 * w, v + d * 0.037, 0.116], 0.009, 0.008, iron, Skin.Plain, 6)
            k.tube(
              [0.302 * w, v + d * 0.037, 0.116],
              [0.302 * w, v + d * 0.058, 0.116],
              0.008,
              0.003,
              iron,
              Skin.Plain,
              6
            )
          }
      }
      const ring = (i: number): Vec => [
        w * 0.304 + 0.04 * Math.sin((i * tau) / 12),
        0.475 * h + 0.044 * Math.cos((i * tau) / 12),
        0.146 - 0.007 * Math.cos((tau * i) / 12),
      ]
      for (let i = 0; i < 12; i++) k.tube(ring(i), ring(i + 1), 0.008, 0.008, 0xc39c56, Skin.Plain, 5, false)
      k.box(0, 0.045, 0.112, w + 0.027, 0.045, 0.199, tint(Oak, 0.79), Skin.Wood)
      if (!royal) return
      for (let j = 0; j < 5; j++) {
        const d = w / 5,
          x = -0.5 * w + (j + 0.5) * d
        k.box(
          x,
          0.055 + 0.004 * Math.cos(j),
          0.283,
          d - 0.003,
          0.016,
          0.147,
          tint(Stone, 1 + 0.126 * Math.sin(j * 4.62)),
          Skin.Plaster
        )
      }
    })
  })
}

export function barrel(m: Kit, x: number, y: number, z: number, s = 1) {
  m.cylinder(x, y, z, 0.164 * s, 0.195 * s, 0.234 * s, Oak, 9, Skin.Wood, 0.72, false)
  m.cylinder(x, y + 0.23 * s, z, 0.195 * s, 0.16 * s, 0.228 * s, Oak, 9, Skin.Wood, 0.92)
  for (const h of [0.075, 0.375])
    m.cylinder(x, y + h * s, z, 0.187 * s, 0.185 * s, 0.026 * s, Metal, 9, Skin.Plain, 1, false)
}
export function crate(m: Kit, x: number, y: number, z: number, s = 1) {
  m.box(x, y + s * 0.183, z, 0.47 * s, 0.365 * s, 0.42 * s, Oak, Skin.Board, 0.7)
  for (const i of [-1, 1]) m.box(x + 0.19 * i * s, y + 0.18 * s, z, 0.038 * s, 0.388 * s, 0.447 * s, Wood)
}
export function flowers(m: Kit, x: number, y: number, z: number, n: number, seed = 5) {
  const rng = new Random(seed)
  for (let i = 0; i < n; i++) {
    const a = x + rng.n(-0.3, 0.3),
      b = y + rng.n(0.04, 0.12),
      c = z + rng.n(-0.055, 0.055)
    m.blob(a, b, c, 0.089, 0.092, 0.084, tint(Leaf, rng.n(0.83, 1.34)), 0.45)
    if (i % 2 === 0)
      m.blob(a, b + 0.067, c + 0.028, 0.056, 0.055, 0.06, rng.pick([0xde4929, 0xf5c445, 0xfcf1c1, 0xc1343f]))
  }
}
export function planter(m: Kit, x: number, y: number, z: number) {
  m.box(x, y, z, 0.74, 0.15, 0.22, 0x9b4424, Skin.Board, 0.65)
  const seed = Math.floor((m.world([x, y, z])[2] + 0.216 + z + y) * 179)
  const r = new Random(seed)
  m.box(x, y + 0.079, z, 0.682, 0.017, 0.19, Dark)
  m.box(x, y + 0.056, z, 0.753, 0.032, 0.24, Oak, Skin.Wood)
  for (const d of [-1, 1]) m.box(x + 0.304 * d, y, z + 0.114, 0.032, 0.149, 0.019, Metal)
  const petals = [0xb32c38, 0xed6946, 0xf5c54e, 0xfff1d8, 0x9874aa]
  const bloom = r.pick(petals)
  for (let i = 0; i < 13; i++) {
    const a = x + r.n(-0.32, 0.32),
      b = y + r.n(0.081, 0.194),
      c = z + r.n(-0.069, 0.075)
    m.blob(a, b, c, 0.061, 0.065, 0.067, tint(Leaf, r.n(0.73, 1.34)), 0.47, 0.11, Skin.Plain, true)
    const col = i % 4 ? bloom : r.pick(petals)
    if (i % 2 === 0) m.blob(a, b + 0.054, c + 0.025, 0.031, 0.024, 0.032, col, 0.82, 0.02, Skin.Plain, true)
    m.finish((k, rich) => {
      const x = a + 0.021,
        z = c + 0.039,
        v = b + 0.041
      if (i % 2 === 0 && rich) {
        for (let j = 0; j < 5; j++) {
          const t = (j * tau) / 5
          k.blob(
            a + Math.sin(t) * 0.022,
            b + 0.057 + Math.cos(t) * 0.021,
            c + 0.043,
            0.016,
            0.018,
            0.02,
            tint(col, 1.12),
            0.79,
            0.02,
            Skin.Plain,
            true
          )
        }
        k.blob(a, b + 0.062, c + 0.069, 0.011, 0.011, 0.011, Gold)
      }
      for (let j = 0; j < 5; j++) {
        const t = (j * tau) / 5 + i
        const u = Math.cos(t),
          w = Math.sin(t)
        k.quad(
          [x, v - 0.036, z],
          [x + 0.038 * u - 0.026 * w, v + 0.01, z + 0.048 * w + 0.022 * u],
          [x + 0.087 * u, v + 0.032, z + 0.09 * w],
          [x + 0.042 * u + 0.026 * w, v + 0.018, z + 0.045 * w - 0.021 * u],
          tint(Leaf, 1 + i * 0.019),
          Skin.Plain,
          [0.36, 0.74, 1.38, 0.94]
        )
      }
    })
  }
}
export function chimney(m: HouseKit, x: number, y: number, z: number, h: number, smoke = true) {
  m.box(x, y + h * 0.5, z, 0.38, h, 0.39, 0xc29d79, Skin.Stone, 0.74)
  m.box(x, y + h - 0.07, z, 0.47, 0.14, 0.48, 0xb66940, Skin.Stone)
  m.box(x, y + h + 0.008, z, 0.26, 0.025, 0.27, Ink)
  if (smoke) m.smoke.push(m.world([x, y + h, z]))
}
export function fence(m: Kit, a: Vec, b: Vec, h = 0.58) {
  const n = Math.max(1, Math.round(Math.hypot(a[0] - b[0], a[2] - b[2]) / 1.18))
  const p = (t: number, dh: number): Vec => [
    a[0] + (b[0] - a[0]) * t,
    a[1] + (b[1] - a[1]) * t + dh,
    a[2] + (b[2] - a[2]) * t,
  ]
  for (let i = 0; i <= n; i++) m.beam(p(i / n, -0.09), p(i / n, h * (1 + Math.sin(22 * i) * 0.085)), 0.084, Wood)
  for (const v of [0.37, 0.83]) m.beam(p(0, h * v), p(1, h * v), 0.065, Oak, 0.074)
}
export function wheel(m: Kit, x: number, y: number, z: number, r: number) {
  for (let i = 0; i < 10; i++) {
    const pt = (t: number): Vec => [x + r * Math.cos(t), y + r * Math.sin(t), z]
    m.beam(pt((i * tau) / 10), pt(((i + 1) * tau) / 10), 0.047, Dark, 0.054)
    if (i % 2 === 0) m.beam([x, y, z], pt((i * tau) / 10), 0.035, Oak)
  }
  m.blob(x, y, z, 0.081, 0.081, 0.079, Metal)
}
export function cart(m: Kit, x: number, y: number, z: number, a: number, load = true) {
  m.at(x, y, z, a, () => {
    m.box(0, 0.35, 0, 1.2, 0.1, 0.76, Wood, Skin.Board)
    for (const s of [-1, 1]) {
      m.box(0, 0.53, 0.36 * s, 1.2, 0.32, 0.06, Oak, Skin.Board)
      m.box(0.95, 0.33, 0.23 * s, 1.15, 0.075, 0.075, Wood)
      wheel(m, -0.1, 0.287, s * 0.46, 0.27)
    }
    m.box(-0.57, 0.5, 0, 0.06, 0.37, 0.73, Oak, Skin.Board)
    if (load) for (const i of [-0.25, 0.25]) m.blob(i, 0.61, 0.03, 0.35, 0.29, 0.327, Cream, 0.6)
  })
}

export function timber(m: Kit, x: number, y: number, z: number, num = 3) {
  for (let j = 0; j < num; j++)
    for (let i = 0; i < num - j; i++) {
      const h = y + 0.117 + j * 0.19,
        px = x + i * 0.231 + j * 0.116
      m.beam([px, h, z - 0.67], [px, h, z + 0.67], 0.218, Wood)
      m.blob(px, h, z + 0.67, 0.103, 0.108, 0.019, Straw)
    }
}
export function lantern(m: HouseKit, x: number, y: number, z: number) {
  m.box(x, y, z, 0.125, 0.203, 0.125, 0xffc15a, Skin.Glass)
  m.cylinder(x, y + 0.092, z, 0.136, 0.03, 0.09, Dark, 4)
  m.cylinder(x, y - 0.15, z, 0.052, 0.11, 0.07, Metal, 4)
  m.finish(k => {
    for (const d of [-1, 1])
      for (const q of [-1, 1]) k.cylinder(x + 0.061 * d, y - 0.091, z + 0.061 * q, 0.009, 0.009, 0.192, Dark, 5)
    for (const d of [-1, 1])
      k.tube(
        [x - 0.062 * d, y - 0.082, z + 0.064],
        [x + 0.062 * d, y + 0.082, z + 0.064],
        0.005,
        0.005,
        Metal,
        Skin.Plain,
        5
      )
    k.tube([x, y + 0.161, z], [x, y + 0.19, z - 0.171], 0.016, 0.016, Metal)
  })
  m.lamp(x, y, z)
}
export function well(m: Kit) {
  m.cylinder(0, -0.05, 0, 0.66, 0.6, 0.46, Stone, 12, Skin.Stone)
  m.cylinder(0, 0.41, 0, 0.48, 0.48, 0.015, 0x223033, 12)
  for (const i of [-1, 1]) {
    m.box(i * 0.52, 0.8, 0, 0.107, 1.45, 0.104, Wood)
    m.quad([-0.84, 1.27, 0.64 * i], [0.84, 1.27, 0.64 * i], [0.84, 1.66, 0], [-0.84, 1.66, 0], Clay, Skin.Tile)
  }
  m.box(0, 1.04, 0, 1.28, 0.083, 0.086, Oak)
  m.box(0.09, 0.82, 0, 0.022, 0.49, 0.022, Wood)
  barrel(m, 0.08, 0.43, 0, 0.54)
}
