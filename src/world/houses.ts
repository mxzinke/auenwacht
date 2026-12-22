import { roofPlane, ridge as ridgeCap } from './shingles'
import { church } from './church'
import { gable } from './gable'
import { fisher } from './fisher'
import { stable } from './stable'
import { Kit, type Vec } from './kit'
import {
  HouseKit,
  barrel,
  crate,
  planter,
  chimney,
  cart,
  windowBox,
  door,
  timber,
  well,
  lantern,
  wheel,
} from './details'
import { Wood, Dark, Oak, Stone, Cream, Gold, Metal, Plaster, Ink, tint, banner } from './palette'
import { Skin } from './materials'
import { Random, tau } from './random'
import type { Kind } from '../state'

/** Pitched roof with kicked eaves. Separate verge, ridge tiles, plaster end
 * gables and timbers give each silhouette detail at every camera angle. */
export function roof(
  m: Kit,
  x: number,
  y: number,
  z: number,
  w: number,
  d: number,
  h: number,
  color: number,
  style = Skin.Tile,
  walls = Plaster
) {
  m.at(x, y, z, 0, () => {
    const r = w * 0.5,
      t = d * 0.5
    for (const s of [-1, 1]) {
      const v = 1.09
      const a: Vec = [-r * v, -0.095, s * (t + 0.2)],
        b: Vec = [r * v, -0.095, s * (t + 0.2)]
      const c: Vec = [r * v * 0.97, h, 0],
        u: Vec = [-r * v * 0.97, h, 0]
      roofPlane(m, a, b, c, u, color, style, s)
      m.quad(a, b, c, u, color, style, [0.77, 0.85, 1.1, 1.04])
      m.beam(a, b, 0.12, Dark, 0.176)
      m.beam(a, u, 0.114, Wood, 0.14)
      m.beam(b, c, 0.114, Wood, 0.14)
      m.tri([s * r, 0, t], [s * r, 0, -t], [s * r, h, 0], walls, Skin.Plaster, [0.98, 0.93, 0.6])
      m.box(s * r, h * 0.49, 0, 0.105, h, 0.089, Wood)
      m.box(s * r, h * 0.37, 0, 0.107, 0.081, d * 0.62, Wood)
      for (const q of [-1, 1]) m.beam([s * r, 0.035, t * 0.82 * q], [s * r, h * 0.45, 0], 0.075, Wood)
    }
    if (style !== Skin.Straw) ridgeCap(m, [-w * 0.554, h + 0.029, 0], [w * 0.554, h + 0.029, 0], color)
    m.box(0, h + 0.025, 0, w * 1.103, 0.115, 0.15, tint(color, 0.98), style)
  })
}
function cottage(m: HouseKit, k: Kind, id: number, side: number, shop: boolean) {
  const rng = new Random(67 * id + 121)
  const farm = k === 'farm',
    smith = k === 'smithy',
    baker = k === 'bakery',
    house = k === 'house',
    wood = k === 'woodcutter'
  const high = house && id % 2 === 1,
    w = farm ? 3.15 : smith ? 3.03 : 2.66,
    d = farm ? 2.45 : 2.13,
    h = high ? 2.22 : farm ? 1.87 : 1.55
  const shade = wood
    ? 0x84522f
    : smith
      ? 0xaba69b
      : baker
        ? 0xffdfad
        : rng.pick([0xf5e2c4, 0xeecf94, 0xf2dab0, 0xf8e2c5])
  const color = smith
    ? 0x555966
    : farm
      ? 0xdfa33c
      : wood
        ? 0x8b542c
        : baker
          ? 0xdb642e
          : id % 4 === 0
            ? 0xb24221
            : 0xca5a2c
  const shutter = rng.pick([0x456655, 0x48677a, 0x874737, 0x6a7951])
  m.box(0, 0.04, 0, w + 0.14, 0.71, d + 0.13, 0x92867a, Skin.Stone, 0.52)
  m.box(0, (h + 0.32) * 0.5, 0, w, h - 0.31, d, shade, wood ? Skin.Board : Skin.Plaster, 0.78)
  if (high) {
    m.box(0, 1.73, 0, w + 0.2, 1.04, d + 0.16, shade, Skin.Plaster, 0.82)
    m.box(0, 1.25, 0, w + 0.26, 0.12, d + 0.19, Dark, Skin.Wood)
  }
  const ridge = farm ? 1.62 : high ? 1.39 : 1.26
  roof(
    m,
    0,
    h,
    0,
    w + (high ? 0.25 : 0.12),
    d + (high ? 0.18 : 0.09),
    ridge,
    color,
    farm ? Skin.Straw : smith ? Skin.Slate : Skin.Tile,
    shade
  )
  for (let j = 0; j < 4; j++) {
    const width = j % 2 === 0 ? w : d
    const front = (j % 2 === 0 ? d : w) * 0.5
    m.at(0, 0, 0, (j * Math.PI) / 2, () => {
      m.box(0, h - 0.065, front + 0.04, width + 0.11, 0.124, 0.133, Dark, Skin.Wood)
      m.box(0, 0.424, front + 0.035, width, 0.093, 0.092, Wood, Skin.Wood)
      for (const s of [-1, 1]) {
        m.box(s * (width * 0.5 - 0.025), h * 0.53, front + 0.013, 0.129, h * 0.96, 0.117, Wood, Skin.Wood)
        if (high) {
          m.box(s * (width * 0.5 + 0.036), 1.75, front + 0.092, 0.114, 0.99, 0.114, Wood, Skin.Wood)
          m.beam([s * (width * 0.49), 2.13, front + 0.108], [s * (width * 0.19), 1.3, front + 0.108], 0.08, Wood)
          m.box(s * width * 0.286, 1.743, front + 0.072, 0.079, 0.99, 0.11, Dark, Skin.Wood)
        } else if (j !== 0 || s === 1) {
          m.beam(
            [s * (width * 0.48), h - 0.05, front + 0.025],
            [s * (width * 0.21), 0.46, front + 0.025],
            0.075,
            Wood
          )
        }
      }
      if (high) {
        windowBox(m, 0, 1.74, front + 0.1, 0.44, 0.55, shutter)
        if (j === 0 || j === 3) planter(m, 0, 1.41, front + 0.239)
      }
      if (j === 0) {
        door(m, -width * 0.212, 0.016, front + 0.037, 0.63, 1.09, wood ? Oak : shutter)
        windowBox(m, 0.43, 0.85, front + 0.031, 0.45, 0.53, shutter)
        if (!baker && !shop) planter(m, 0.44, 0.55, front + 0.17)
        if (!high) {
          m.box(0, (h + 0.39) * 0.5, front + 0.043, 0.098, h - 0.36, 0.098, Wood)
        }
        lantern(m, -0.12, 1.06, front + 0.19)
      } else {
        windowBox(m, 0, 0.81, front + 0.034, 0.43, 0.55, j === 1 || j === 3 ? shutter : 0)
        if (j % 2 === 1) windowBox(m, 0, h + 0.39, front + (high ? 0.14 : 0.067), 0.31, 0.38)
      }
    })
  }
  if (house || baker) {
    // Dormer facing the street, lead flashing under the window.
    const x = -0.4,
      z = d * 0.31
    m.at(x, h + ridge * 0.54, z, Math.PI / 2, () => {
      m.box(0, 0, 0, 0.84, 0.62, 0.75, shade, Skin.Plaster)
      roof(m, 0, 0.26, 0, 0.9, 0.81, 0.44, color)
      m.at(0, 0, 0, -Math.PI / 2, () => windowBox(m, 0, -0.002, 0.43, 0.26, 0.32))
    })
    chimney(m, w * 0.33, h + 0.22, -0.32, ridge + 0.32, id % 3 !== 1 || baker)
  }
  if (baker || smith) {
    const c = baker ? 0x9e3b24 : banner(side)
    awning(m, -0.24, 1.43, d * 0.5, 1.92, 0.93, c)
    barrel(m, 1.14, 0, 1.43)
    if (smith) {
      chimney(m, -0.86, 1.36, -0.16, 2.4)
      m.box(0.03, 0.41, 1.56, 1.32, 0.81, 0.62, 0x645c57, Skin.Stone)
      m.box(0.02, 0.84, 1.56, 1, 0.04, 0.35, 0xe9792e, Skin.Glass)
      m.lamp(0, 1, 1.71)
      m.cylinder(-1.28, 0, 1.54, 0.21, 0.17, 0.48, Oak, 8, Skin.Wood)
      m.box(-1.28, 0.55, 1.54, 0.47, 0.14, 0.16, 0x393b3e)
    } else {
      m.box(0.13, 0.5, 1.57, 1.28, 0.54, 0.56, Oak, Skin.Board, 0.55)
      for (let i = 0; i < 7; i++)
        m.blob(-0.26 + (i % 4) * 0.24, 0.84, 1.45 + (i % 2) * 0.22, 0.13, 0.083, 0.089, Gold)
    }
  }
  if (farm || wood) {
    timber(m, -1.69, 0, -0.16, wood ? 5 : 3)
    if (farm) cart(m, 1.01, 0, 1.84, 0.16)
    else wheel(m, 0.5, 0.38, 1.32, 0.37)
  } else {
    crate(m, -1.46, 0, 0.77, 0.94)
    barrel(m, -1.64, 0.01, 0.25, 1.22)
    if (house && !shop) barrel(m, 1.23, 0.02, 1.31)
  }
}
function awning(m: Kit, x: number, y: number, z: number, w: number, d: number, c: number) {
  const bands = 7,
    drop = 0.28
  m.at(x, y, z, 0, () => {
    for (const s of [-1, 1]) {
      m.box(s * w * 0.47, -y * 0.54, d * 0.96, 0.058, y * 0.85, 0.058, Wood)
      m.beam([s * w * 0.49, -0.07, 0], [s * w * 0.49, -drop - 0.021, d], 0.07, Wood)
    }
    m.box(0, -drop - 0.008, d, w, 0.072, 0.054, Wood)
    for (let i = 0; i < bands; i++) {
      const a = (i / bands) * w - w * 0.5,
        b = a + w / bands,
        col = i % 2 === 0 ? c : Cream
      m.quad([a, -drop, d], [b, -drop, d], [b, 0, 0], [a, 0, 0], col, Skin.Fabric)
      m.quad(
        [a, -drop - 0.12, d + 0.02],
        [b, -drop - 0.12, d + 0.02],
        [b, -drop, d + 0.02],
        [a, -drop, d + 0.02],
        col
      )
      m.tri([a, -drop - 0.12, d + 0.02], [b, -drop - 0.12, d + 0.02], [(a + b) / 2, -drop - 0.18, d + 0.02], col)
    }
  })
}
function market(m: HouseKit, side: number) {
  well(m)
  for (let i = 0; i < 3; i++) {
    const a = (i * tau) / 3 - 0.54
    m.at(Math.sin(a) * 1.69, 0, Math.cos(a) * 1.69, a + Math.PI, () => {
      for (const sign of [-1, 1]) m.box(sign * 0.66, 0.74, -0.39, 0.065, 1.52, 0.063, Wood)
      awning(m, 0, 1.56, -0.52, 1.71, 1.07, [0xb83922, banner(side), 0xdf9a2c][i])
      m.box(0, 0.4, 0.19, 1.48, 0.57, 0.67, Oak, Skin.Board, 0.67)
      for (let k = 0; k < 4; k++) {
        m.box(k * 0.341 - 0.512, 0.73, 0.226, 0.312, 0.095, 0.46, Wood)
        for (let l = 0; l < 8; l++)
          m.blob(
            k * 0.341 - 0.57 + (l % 2) * 0.122,
            0.805 + (l % 3) * 0.008,
            0.047 + Math.floor(l / 2) * 0.1,
            0.067,
            0.071,
            0.074,
            [0xc43821, 0x829e24, 0xf6bd3b, 0x9b4026][(i + k) % 4]
          )
      }
      barrel(m, -0.98, 0, 0)
      crate(m, 0.85, 0.01, -0.4)
    })
  }
  m.flag(-0.71, 0, -0.37, 0.91, side)
}
function mill(m: HouseKit) {
  m.cylinder(0, -0.46, 0, 1.25, 1.04, 2.67, 0xd3c2a8, 14, Skin.Stone, 0.45)
  m.cylinder(0, 2.1, 0, 1.08, 0.87, 2.24, 0xffe6c6, 14, Skin.Plaster, 0.76)
  for (const h of [0.23, 2.03, 2.33, 4.14])
    m.cylinder(0, h, 0, h > 4 ? 0.97 : 1.174, h > 4 ? 0.97 : 1.166, 0.126, Dark, 14, Skin.Wood)
  m.cylinder(0, 4.25, 0, 1.25, 0.74, 0.55, 0xb74322, 16, Skin.Tile)
  m.cylinder(0, 4.78, 0, 0.75, 0.084, 0.88, 0xcd5427, 16, Skin.Tile)
  m.blob(0, 5.69, 0, 0.11, 0.17, 0.11, Gold)
  for (let i = 0; i < 14; i++) {
    const t = (tau * i) / 14
    m.at(0, 0, 0, t, () => {
      m.box(0, 2.12, 1.36, 0.74, 0.105, 0.71, Oak, Skin.Board)
      m.beam([0, 1.4, 1.12], [0, 2.09, 1.64], 0.082, Wood)
      m.box(0, 2.43, 1.65, 0.055, 0.59, 0.056, Wood)
      m.box(0, 2.71, 1.642, 0.77, 0.066, 0.059, Oak)
      if (i % 2 === 0) {
        m.beam([0, 2.13, 1.08], [0, 4.22, 0.86], 0.077, Wood)
        if (i !== 0) windowBox(m, 0, 1.075, 1.107, 0.306, 0.54, 0x547668)
      } else if (i % 3 === 0) windowBox(m, 0, 3.54, 0.93, 0.32, 0.56, 0, true)
    })
  }
  door(m, 0, 0, 1.239, 0.7, 1.19, 0x54745b)
  m.box(0, 3.85, 1.35, 0.203, 0.21, 1.18, Wood)
  m.sails = m.world([0, 3.85, 1.98])
  barrel(m, -0.96, 0, 1.16, 1.38)
  crate(m, -1.31, 0, 0.66)
  for (let i = 0; i < 5; i++) m.blob(0.77 + i * 0.168, 0.211, 1.3 - (i % 3) * 0.16, 0.19, 0.28, 0.19, Cream, 0.55)
}
export function sails() {
  const m = new Kit()
  for (let i = 0; i < 4; i++) {
    const a = (i * tau) / 4
    const pt = (u: number, v: number, z = 0): Vec => [
      u * Math.cos(a) - v * Math.sin(a),
      v * Math.cos(a) + u * Math.sin(a),
      z,
    ]
    m.beam(pt(0.04, 0, 0.04), pt(3.12, 0, 0.04), 0.115, Dark)
    m.beam(pt(0.81, -0.44, -0.045), pt(3.02, -0.64, -0.045), 0.055, Oak)
    for (let j = 0; j <= 9; j++) {
      const t = j / 9,
        r = 0.81 + t * 2.15,
        k = 0.442 + 0.199 * t
      m.beam(pt(r, -k - 0.057, -0.02), pt(r, 0.1, -0.02), 0.033, Wood)
      if (j < 9)
        m.quad(
          pt(r, -k),
          pt(r + 0.238, -k - 0.022),
          pt(r + 0.238, -0.04),
          pt(r, -0.04),
          j % 3 === 0 ? 0xffedc4 : 0xf5dfb2,
          Skin.Fabric
        )
    }
  }
  m.blob(0, 0, 0.094, 0.234, 0.235, 0.18, 0x744024)
  m.blob(0, 0, 0.253, 0.099, 0.098, 0.06, Metal)
  return m
}
function works(m: HouseKit, mine: boolean) {
  const rng = new Random(mine ? 24 : 67)
  for (let i = 0; i < 18; i++) {
    const x = rng.n(-1.6, 1.6),
      z = rng.n(-1.23, 0.31)
    m.blob(x, 0.34, z, rng.n(0.51, 0.91), rng.n(0.59, 1.93), 0.87, tint(Stone, rng.n(0.71, 1.1)), 0.6, 0.19)
  }
  if (mine) {
    m.box(0, 0.68, 0.94, 1.24, 1.42, 0.34, Ink)
    for (const s of [-1, 1]) {
      m.box(0.62 * s, 0.73, 1.17, 0.146, 1.51, 0.157, Wood)
      m.box(0.281 * s, 0.059, 1.63, 0.045, 0.064, 1.5, Metal)
      lantern(m, 0.79 * s, 1.21, 1.26)
    }
    m.box(0, 1.43, 1.21, 1.76, 0.18, 0.194, Oak)
    m.box(0.04, 0.283, 1.64, 0.71, 0.35, 0.64, Metal, Skin.Board)
  } else {
    m.box(-0.8, 1.59, 1.33, 0.16, 3.21, 0.16, Oak)
    m.beam([-0.85, 1.86, 1.35], [0.36, 2.95, 1.35], 0.114, Wood)
    m.box(0, 2.97, 1.33, 2.6, 0.165, 0.161, Wood)
    m.box(1, 2.211, 1.33, 0.026, 1.46, 0.026, Dark)
    m.box(1, 1.35, 1.33, 0.59, 0.43, 0.44, Stone)
    crate(m, 0.24, 0, 1.74)
  }
}
export function house(
  kind: Kind,
  id: number,
  side: number,
  ornate = true,
  ends?: number[],
  shop = false,
  drop?: number
) {
  if (kind === 'gable') return gable(id, ornate, ends, shop)
  if (kind === 'fisher') return fisher(ornate, drop)
  if (kind === 'church') return church(side, ornate)
  if (kind === 'stable') return stable(side, ornate)
  const m = new HouseKit()
  if (kind === 'market') market(m, side)
  else if (kind === 'mill') mill(m)
  else if (kind === 'quarry' || kind === 'mine') works(m, kind === 'mine')
  else cottage(m, kind, id, side, shop)
  return m
}
export function construction() {
  const m = new HouseKit()
  m.box(0, -0.04, 0, 2.9, 0.45, 2.25, Stone, Skin.Stone, 0.7)
  for (const s of [-1, 1]) {
    for (const x of [-1.4, 0, 1.4]) m.box(x, 0.91, s * 1.11, 0.115, 1.9, 0.105, Wood)
    for (const y of [0.37, 1.46]) m.box(0, y, s * 1.11, 3.1, 0.085, 0.104, Oak)
    m.beam([-1.4, 0.15, 1.15 * s], [0, 1.37, 1.15 * s], 0.074, Oak)
    m.box(s * 1.4, 1.72, 0, 0.11, 0.17, 2.36, Wood)
  }
  timber(m, -1, 0, 1.46)
  crate(m, 0.91, 0.05, 1.21)
  return m
}
