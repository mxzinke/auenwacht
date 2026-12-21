import { Kit, type Vec } from './kit'
import { HouseKit, arch, barrel, crate, lantern, door, windowBox } from './details'
import { Wood, Dark, Oak, Stone, Cream, Gold, Metal, Shale, Ink, tint, banner } from './palette'
import { Skin } from './materials'
import { Random, tau } from './random'
import { roof } from './houses'
import { dist, type Wall } from '../state'

const pale = 0xd2c7af,
  trim = 0xe5d6b7,
  base = 0x9f9787
const slate = (side: number) => (side ? 0x934135 : 0x425e7b)
function standard(m: Kit, x: number, y: number, z: number, w: number, h: number, side: number) {
  m.at(x, y, z, 0, () => {
    const c = banner(side)
    m.box(0, 0, 0, w * 1.38, 0.037, 0.039, Gold)
    m.quad([-w / 2, -h, 0], [w / 2, -h, 0], [w / 2, 0, 0], [-w / 2, 0, 0], c, Skin.Fabric)
    m.tri([-w / 2, -h, 0], [0, -h - w * 0.4, 0], [w / 2, -h, 0], c)
    for (const s of [-1, 1]) {
      m.box((w * 0.5 - 0.045) * s, -h * 0.5, 0.014, 0.026, h, 0.018, Gold)
      m.beam([0, -h * 0.52, 0.028], [s * w * 0.235, -h * 0.3, 0.028], 0.049, Gold)
      m.beam([0, -h * 0.52, 0.028], [s * w * 0.235, -h * 0.47, 0.028], 0.044, Gold)
    }
    m.tri([0, -h * 0.76, 0.03], [w * 0.105, -h * 0.45, 0.03], [-w * 0.105, -h * 0.45, 0.03], Cream)
  })
}
function crenels(m: Kit, w: number, y: number, n: number) {
  m.box(0, y - 0.015, 0, w, 0.17, 0.58, trim, Skin.Stone)
  const pitch = w / n
  for (let i = 0; i < n; i++) {
    const x = -w * 0.5 + (i + 0.5) * pitch
    m.box(x, y + 0.22, 0, pitch * 0.57, 0.39, 0.48, pale, Skin.Stone, 0.74)
    m.box(x, y + 0.425, 0, pitch * 0.67, 0.073, 0.53, trim)
    m.box(x, y - 0.22, 0.211, pitch * 0.28, 0.36, 0.176, tint(Stone, 1.08))
  }
}

function turret(m: HouseKit, x: number, z: number, r: number, h: number, cap: number, side: number, flag = false) {
  m.at(x, 0, z, 0, () => {
    const n = r > 0.8 ? 16 : 12
    m.cylinder(0, -1.62, 0, r * 1.245, r * 1.07, 2.4, base, n, Skin.Stone, 0.48, false)
    m.cylinder(0, 0.61, 0, r * 1.095, r * 1.073, 0.18, trim, n, Skin.Stone, 0.85, false)
    m.cylinder(0, 0.75, 0, r, r * 0.973, h - 0.75, pale, n, Skin.Stone, 0.77)
    m.cylinder(0, h - 1.42, 0, r * 1.035, r * 1.02, 0.107, trim, n, Skin.Plaster, 0.7, false)
    m.cylinder(0, h - 0.51, 0, r * 0.98, r * 1.149, 0.38, Stone, n, Skin.Stone, 0.67, false)
    m.cylinder(0, h - 0.155, 0, r * 1.16, r * 1.16, 0.19, trim, n, Skin.Plaster, 0.79)
    for (let i = 0; i < 8; i++) {
      m.at(0, 0, 0, (i * tau) / 8, () => {
        if (i % 2 === 0 && r > 0.78) windowBox(m, 0, h - 0.93, r * 0.961, 0.197, 0.395, 0, true)
        else m.box(0, h - 0.975, 0.97 * r, 0.087, 0.398, 0.041, Ink)
        if (h > 3.7 && i % 2 === 0) m.box(0, 1.87, r * 0.998, 0.085, 0.524, 0.043, Ink)
        m.box(0, h - 0.34, r * 1.04, 0.141, 0.32, 0.172, pale)
        if (!cap) {
          m.box(0, h + 0.192, r * 0.958, r * 0.45, 0.496, 0.289, pale, Skin.Stone, 0.82)
          m.box(0, h + 0.437, r * 0.958, r * 0.49, 0.067, 0.312, trim)
        }
      })
    }
    if (cap > 0) {
      const c = slate(side)
      m.cylinder(0, h + 0.036, 0, r * 1.31, r * 0.91, cap * 0.186, c, n, Skin.Slate, 0.79, false)
      m.cylinder(0, h + 0.032, 0, r * 1.33, r * 1.321, 0.096, Dark, n, Skin.Wood, 0.63, false)
      m.cylinder(0, h + cap * 0.184, 0, r * 0.92, r * 0.115, cap * 0.769, tint(c, 1.15), n, Skin.Slate, 0.88, false)
      m.cylinder(0, h + cap * 0.843, 0, r * 0.233, 0.02, cap * 0.231, Gold, n, Skin.Plain, 0.85)
      m.blob(0, h + cap * 1.045, 0, 0.088, 0.126, 0.088, Gold)
    }
    if (flag) m.flag(0, h + cap, 0, r > 0.8 ? 0.93 : 0.72, side)
  })
}

/** Put a genuine through-passage under the gatehouse. */
function gatehouse(m: HouseKit, w: number, h: number, side: number, raised = false, port = false) {
  const r = Math.min(w * 0.293, 0.94),
    lintel = h * 0.445,
    post = w / 2 - r
  for (const s of [-1, 1]) {
    m.box((r + post * 0.5) * s, (h - 1.3) * 0.5, 0, post, h + 1.3, 1.21, pale, Skin.Stone, 0.62)
    for (let k = 0; k < 4; k++)
      m.box((r + 0.096) * s, (k + 0.5) * lintel * 0.25, 0.609, 0.195, lintel * 0.237, 0.144, trim, Skin.Plaster)
  }
  const upper = h - lintel - r
  m.box(0, h - upper * 0.5, 0, r * 2, upper, 1.19, pale, Skin.Stone, 0.86)
  arch(m, 0, lintel, 0, r, 0.212, 1.363, 13, trim)
  for (const s of [-1, 1]) {
    const cap = (u: number, y: number): Vec => [s * u, y, 0.592]
    for (let j = 0; j < 7; j++) {
      const a = (j * r) / 7,
        b = ((j + 1) * r) / 7
      m.quad(
        cap(a, lintel + Math.sqrt(Math.max(0, r * r - a * a))),
        cap(b, lintel + Math.sqrt(Math.max(0, r * r - b * b))),
        cap(b, lintel + r),
        cap(a, lintel + r),
        pale,
        Skin.Stone
      )
    }
  }
  if (!raised) {
    for (let i = 0; i < 12; i++) {
      const x = r * ((i + 0.5) / 6 - 1),
        y = lintel + Math.sqrt(r * r - x * x)
      m.box(x, y / 2 - 0.078, 0.264, r / 6 - 0.015, y + 0.18, 0.135, tint(Oak, 1 + (i % 3) * 0.043), Skin.Wood, 0.53)
    }
    for (const s of [-1, 1]) {
      for (const h2 of [0.29, 0.86, 1.34]) m.box(0.55 * r * s, h2, 0.348, 0.86 * r, 0.071, 0.047, Metal)
      m.blob(s * 0.147, 0.693, 0.405, 0.064, 0.068, 0.025, Gold)
    }
  }
  for (const s of [-1, 1]) lantern(m, s * (r + 0.27), lintel + 0.086, 0.746)
  if (port) {
    m.box(0, -0.043, 0.834, r * 2.39, 0.118, 1.21, Wood, Skin.Board, 0.79)
    for (const s of [-1, 1]) m.beam([s * (r + 0.073), lintel + 0.48, 0.695], [s * r, 0.023, 1.34], 0.043, Metal)
  }
  if (h > 2.91) {
    for (const i of [-1, 1]) m.box(i * 0.513, h - 0.425, 0.618, 0.134, 0.359, 0.05, Ink)
    standard(m, 0, h + 0.094, 0.771, 0.486, 0.615, side)
  }
}

export function castle(side: number, keep: boolean, infirmary: boolean) {
  const m = new HouseKit()
  // Low retaining ring, curtain wall and narrow timber fighting platform.
  m.cylinder(0, -1.87, 0, 5.55, 4.78, 1.9, 0x958a77, 24, Skin.Stone, 0.58)
  m.cylinder(0, -0.04, 0, 4.73, 4.69, 0.122, 0xbca888, 24, Skin.Stone)
  const towers = [
    [-1.81, 3.83],
    [-3.92, 1.85],
    [-4.08, -1.85],
    [-1.84, -3.78],
    [2.07, -3.66],
    [4.06, -1.71],
    [3.92, 1.85],
    [1.81, 3.83],
  ]
  for (let i = 0; i < towers.length - 1; i++) {
    const [x, z] = towers[i],
      [u, v] = towers[i + 1],
      w = Math.hypot(u - x, v - z)
    m.at((x + u) / 2, 0, (z + v) / 2, Math.atan2(z - v, u - x), () => {
      const h = keep ? 3.09 : 2.48
      m.box(0, h / 2 - 0.52, 0, w, h + 1.04, 0.51, pale, Skin.Stone, 0.6)
      m.box(0, 0.156, 0, w, 0.58, 0.68, base, Skin.Stone, 0.6)
      m.box(0, h - 0.65, -0.383, w, 0.17, 0.61, Oak, Skin.Board)
      crenels(m, w, h, Math.round(w / 0.68))
      for (let j = 0; j < 3; j++) m.box((j - 1) * 0.612, h - 0.86, 0.26, 0.071, 0.51, 0.024, 0x443d32)
      if (i === 1 || i === 5) standard(m, 0, h - 0.11, 0.382, 0.612, 1.352, side)
    })
  }
  m.at(0, 0, 3.82, 0, () => {
    gatehouse(m, 3.51, 3.06, side, false, true)
    crenels(m, 3.61, 3.105, 5)
  })
  for (let i = 0; i < towers.length; i++) {
    const [x, z] = towers[i]
    const pair = i === 0 || i === 7,
      rear = i === 2 || i === 5
    if (i === 3 || i === 4) continue
    turret(
      m,
      x,
      z,
      pair ? 0.944 : 1.027,
      (pair ? 3.86 : rear ? 4.75 : 3.26) + (keep ? 0.54 : 0),
      pair ? 2.16 : rear ? 2.48 : 0,
      side,
      rear || i === 7
    )
    if (pair) standard(m, x, 2.99 + (keep ? 0.54 : 0), z + 1.03, 0.674, 1.337, side)
  }
  // Palas on a square stone plinth with steep slate roof.
  m.at(-0.34, 0.04, -1.16, -0.058, () => {
    m.box(0, 2.68, 0, 3.78, 5.36, 3.12, 0xded0b5, Skin.Stone, 0.63)
    for (const h of [0.72, 3.32, 5.27]) m.box(0, h, 0, 3.93, 0.185, 3.29, trim, Skin.Plaster)
    for (let i = 0; i < 4; i++) {
      m.at(0, 0, 0, (i * tau) / 4, () => {
        const z = i % 2 ? 1.91 : 1.58
        for (const x of [-0.86, 0, 0.86]) windowBox(m, x, 4.26, z, 0.345, 0.739, 0, true)
        for (const x of [-0.8, 0.8]) windowBox(m, x, 2.53, z, 0.37, 0.693)
        if (i === 0) door(m, 0, 0, z, 0.87, 1.51)
      })
    }
    roof(m, 0, 5.41, 0, 4.06, 3.48, 2.12, tint(slate(side), 1.16), Skin.Slate, pale)
    for (let i = -1; i <= 1; i++)
      m.at(i * 1.053, 6.12, 1.21, Math.PI * 0.5, () => {
        m.box(0, 0, 0, 0.83, 0.814, 0.649, pale, Skin.Stone)
        roof(m, 0, 0.34, 0, 0.831, 0.638, 0.53, Shale, Skin.Slate, pale)
        m.box(-0.425, 0.051, 0, 0.034, 0.428, 0.25, Ink)
      })
    for (const s of [-1, 1]) turret(m, s * 1.781, 1.47, 0.49, 5.96, 1.99, side)
    standard(m, 0, 3.16, 1.735, 0.716, 1.36, side)
  })
  // Bergfried visible over the gables.
  m.at(-1.37, 0, -2.36, 0, () => turret(m, 0, 0, 1.244, 7.66 + (keep ? 0.71 : 0), 3.29, side, true))
  turret(m, 1.94, -2.609, 0.828, 6.85, 2.68, side)
  if (infirmary) {
    m.at(2.33, 0.16, 0.51, Math.PI * 0.5, () => {
      m.box(0, 1.29, 0, 2.91, 2.56, 1.46, Cream, Skin.Plaster)
      roof(m, 0, 2.61, 0, 2.98, 1.61, 1.12, 0xab4430)
      for (const s of [-1, 1]) windowBox(m, 0.63 * s, 1.87, 0.76, 0.32, 0.56)
    })
  }
  if (keep) {
    m.at(0, 3.12, 3.85, 0, () => {
      for (const i of [-1, 1]) m.box(i, 0.53, 0, 0.129, 1.1, 0.129, Wood)
      roof(m, 0, 1.02, 0, 2.9, 1.18, 0.88, slate(side), Skin.Slate)
    })
  }
  barrel(m, -1, 0.094, 2.37, 1.29)
  crate(m, 1.308, 0.094, 2.63, 1.22)
  return m
}

export function watchtower(side: number, manned = false) {
  const m = new HouseKit()
  turret(m, 0, 0, 1.027, 3.72, manned ? 0 : 2.33, side, !manned)
  if (manned) m.flag(-0.46, 3.85, -0.713, 0.916, side)
  standard(m, 0, 2.43, 1.07, 0.59, 1.14, side)
  door(m, 0, 0.046, 1.066, 0.52, 0.946)
  return m
}
export function fort(w: Wall, side: number) {
  const m = new HouseKit(),
    d = dist(w.a, w.b)
  if (w.kind === 'gate') {
    gatehouse(m, d, 2.42, side, w.open)
    if (w.iron) {
      const r = Math.min(d * 0.293, 0.94),
        y = w.open ? 1.42 : 0
      for (const face of [-1, 1]) {
        for (let i = -3; i <= 3; i++) {
          const x = (r * i) / 3.5
          const length = Math.max(0.24, 1.08 + Math.sqrt(r * r - x * x) - y)
          m.box(x, y + length / 2, 0.447 * face, 0.073, length, 0.082, Metal)
          m.cylinder(x, y - 0.11, 0.447 * face, 0.004, 0.065, 0.185, Metal, 5)
        }
        for (const h of [0.31, 0.84]) m.box(0, Math.min(1.62, y + h), 0.48 * face, r * 2, 0.087, 0.088, Dark)
        for (const dx of [-1, 1]) m.box(dx * (r + 0.062), 1.142, 0.738 * face, 0.109, 2.32, 0.104, Metal)
      }
    }
    roof(m, 0, 2.43, 0, d + 0.1, 1.28, 0.825, slate(side), Skin.Slate, pale)
    m.flag(0, 3.11, 0, 0.712, side)
  } else if (w.kind === 'stone') {
    m.box(0, 0.712, 0, d + 0.05, 2.8, 0.538, Stone, Skin.Stone, 0.55)
    m.box(0, 0.181, 0, d + 0.03, 0.786, 0.699, base, Skin.Stone, 0.68)
    crenels(m, d, 2.12, Math.ceil(d / 0.77))
    m.box(0, 1.175, 0.28, 0.085, 0.42, 0.04, Ink)
  } else {
    const rng = new Random(w.id),
      n = Math.ceil(d / 0.194)
    for (let i = 0; i < n; i++) {
      const x = ((i + 0.5) * d) / n - d / 2,
        y = rng.n(1.34, 1.64),
        c = tint(Oak, rng.n(0.7, 1.05))
      m.cylinder(x, -0.51, 0, 0.116, 0.107, y + 0.512, c, 6, Skin.Wood, 0.44, false)
      m.cylinder(x, y, 0, 0.109, 0.006, 0.243, 0xd2a165, 6)
    }
    for (const y of [0.42, 1.16]) m.box(0, y, 0, d + 0.06, 0.106, 0.277, Wood, Skin.Wood)
  }
  return m
}

export const bridgeY = (x: number) => 1.11 + 0.53 * Math.cos(((x - 16) * Math.PI) / 10)
export function bridge() {
  const m = new HouseKit()
  for (let j = 0; j < 3; j++) {
    const x = (j - 1) * 3.29
    arch(m, x, -0.195, 0, 1.418, 0.251, 2.27, 13, 0xd4c4a4, 1.054)
    for (const s of [-1, 1]) {
      for (let i = 0; i < 7; i++) {
        const a = (i / 7) * 1.456,
          b = ((i + 1) / 7) * 1.456
        const base = (u: number) => Math.sqrt(Math.max(0, 1 - (u / 1.524) ** 2)) * 1.205 - 0.215
        const q = (u: number, dy: number): Vec => [x + s * u, dy, 1.08]
        for (const side of [-1, 1])
          m.at(0, 0, 0, side > 0 ? 0 : Math.PI, () => {
            m.quad(
              q(a, base(a)),
              q(b, base(b)),
              q(b, bridgeY(x + s * b + 16)),
              q(a, bridgeY(x + s * a + 16)),
              Stone,
              Skin.Stone
            )
          })
      }
    }
  }
  for (let i = 0; i < 4; i++) {
    const x = (i - 1.5) * 3.29
    m.box(x, 0.103, 0, 0.535, 2.165, 2.31, Stone, Skin.Stone, 0.63)
    for (const s of [-1, 1]) {
      m.cylinder(x, -1.29, 1.02 * s, 0.42, 0.26, bridgeY(x + 16) + 1.62, base, 8, Skin.Stone, 0.42)
      m.box(x, bridgeY(x + 16) + 0.376, 1.02 * s, 0.52, 0.155, 0.48, trim, Skin.Stone)
      if (i === 0 || i === 3) {
        m.box(x, bridgeY(x + 16) + 0.248, 1.02 * s, 0.571, 1.065, 0.599, pale, Skin.Stone)
        m.box(x, bridgeY(x + 16) + 0.783, 1.02 * s, 0.65, 0.155, 0.68, trim)
        m.flag(x, bridgeY(x + 16) + 0.82, 1.02 * s, 0.879, i === 3 ? 1 : 0)
      }
    }
  }
  for (let i = 0; i < 20; i++) {
    const x = i * 0.5 - 5,
      h = bridgeY(x + 16),
      u = bridgeY(x + 16.5)
    m.quad([x, h, 1.134], [x + 0.5, u, 1.134], [x + 0.5, u, -1.134], [x, h, -1.134], 0xc7b394, Skin.Plaster)
    for (const s of [-1, 1]) {
      m.beam([x, h + 0.051, s * 1.051], [x + 0.513, u + 0.051, s * 1.051], 0.512, Stone, 0.253, Skin.Stone)
      m.beam([x, h + 0.338, s * 1.051], [x + 0.51, u + 0.338, s * 1.051], 0.134, trim, 0.305, Skin.Plaster)
    }
  }
  return m
}

/** One free-standing standard on each neutral crossing. */
export function boundary(index: number, bridge: boolean) {
  const m = new HouseKit()
  const plinth = bridge ? 0.32 : 0.53
  m.cylinder(0, -0.31, 0, plinth, plinth * 0.91, 0.72, Stone, 8, Skin.Stone, 0.51)
  m.cylinder(0, 0.41, 0, plinth, plinth * 0.95, 0.106, pale, 8)
  m.cylinder(0, 0.51, 0, 0.172, 0.12, 1, Oak, 8, Skin.Wood)
  for (const y of [0.65, 1.3, 1.44]) m.cylinder(0, y, 0, 0.173, 0.173, 0.045, Gold, 8)
  m.flag(0, 1.46, 0, 1.8, index + 2)
  lantern(m, -0.18, 1.16, 0.19)
  return m
}
