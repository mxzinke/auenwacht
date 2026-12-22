// What the new trades carry and wear: boards, hops, casks, grapes, wool,
// hides, leather and cloth; aprons, cloaks and the tools of the craft.
// Loads sit in the carrier's body frame, tools have their grip at the origin.
import { Kit, type Vec } from './kit'
import { Cream, Dark, Gold, Metal, Oak, Wood, tint } from './palette'
import { Skin } from './materials'
import { bolt } from './props'

const strap = 0x66371f,
  twine = 0xd4a265,
  wicker = 0xa47a45

/** The order of `load` 14 and up in the painter. */
export enum Load {
  Boards = 14,
  Hops,
  Beer,
  Grapes,
  Wine,
  Wool,
  Hides,
  Leather,
  Cloth,
}
export const loads = 9

function straps(k: Kit) {
  for (const d of [-1, 1]) {
    k.tube([d * 0.096, 0.536, 0.057], [d * 0.091, 0.718, 0.061], 0.013, 0.014, strap)
    k.tube([d * 0.091, 0.718, 0.061], [d * 0.089, 0.753, -0.016], 0.014, 0.014, strap)
    k.tube([d * 0.089, 0.753, -0.016], [d * 0.116, 0.691, -0.15], 0.014, 0.013, strap)
  }
}
/** A small cask of staves and hoops, `r` across the belly. */
function keg(k: Kit, y: number, z: number, r: number, h: number, wood: number) {
  const hoop = tint(Dark, 0.8)
  k.cylinder(0, y, z, r * 0.8, r, h * 0.5, wood, 12, Skin.Board)
  k.cylinder(0, y + h * 0.5, z, r, r * 0.8, h * 0.5, tint(wood, 1.06), 12, Skin.Board)
  for (const f of [0.08, 0.36, 0.64, 0.92]) {
    const w = r * (0.82 + 0.18 * Math.sin(f * Math.PI)) + 0.004
    k.cylinder(0, y + f * h - 0.009, z, w, w, 0.018, hoop, 12)
  }
  k.cylinder(0, y + h - 0.004, z, r * 0.74, r * 0.74, 0.006, tint(wood, 0.8), 12, Skin.Board)
}
/** A wicker back basket, wide at the top. */
function kiepe(k: Kit, z: number) {
  k.cylinder(0, 0.36, z, 0.1, 0.165, 0.44, wicker, 12, Skin.Straw)
  for (let i = 0; i < 5; i++) {
    const f = i / 4,
      r = 0.102 + 0.064 * f
    k.cylinder(0, 0.37 + f * 0.42, z, r + 0.004, r + 0.004, 0.018, tint(wicker, 0.78), 12)
  }
  k.cylinder(0, 0.79, z, 0.172, 0.172, 0.03, tint(wicker, 0.7), 12)
}

export function load(kind: Load) {
  const k = new Kit()
  if (kind === Load.Boards) {
    // Sawn boards over the right shoulder, the front end lower.
    for (let i = 0; i < 4; i++) {
      const y = 0.775 + i * 0.024,
        x = 0.1 + (i % 2) * 0.012
      k.beam(
        [x, y + 0.08, -0.62 + i * 0.03],
        [x, y - 0.05, 0.56 - i * 0.02],
        0.12,
        tint(0xd2a06a, 0.92 + 0.05 * i),
        0.022,
        Skin.Board
      )
    }
  } else if (kind === Load.Hops) {
    straps(k)
    k.blob(0, 0.57, -0.17, 0.13, 0.17, 0.11, 0xb49a6a, 0.7, 0.06, Skin.Fabric, true)
    k.cylinder(0, 0.69, -0.17, 0.1, 0.12, 0.05, 0xa88c5c, 10, Skin.Fabric)
    // Green cones crowd out of the open neck.
    for (let i = 0; i < 11; i++) {
      const a = i * 2.4,
        r = 0.03 + 0.05 * ((i * 0.37) % 1)
      k.blob(
        Math.sin(a) * r,
        0.74 + 0.02 * (i % 3),
        -0.17 + Math.cos(a) * r,
        0.026,
        0.036,
        0.026,
        i % 3 ? 0x8fb24a : 0x6f9a3a,
        0.8,
        0.12
      )
    }
    for (const a of [0.5, 2.6, 4.4]) {
      const p: Vec = [Math.sin(a) * 0.09, 0.76, -0.17 + Math.cos(a) * 0.08]
      k.tri(p, [p[0] * 1.6, 0.8, p[2] + 0.02], [p[0] * 1.3, 0.73, p[2] - 0.04], 0x55782c)
    }
  } else if (kind === Load.Beer) {
    straps(k)
    keg(k, 0.4, -0.2, 0.125, 0.3, 0xa36f3c)
  } else if (kind === Load.Wine) {
    straps(k)
    keg(k, 0.39, -0.19, 0.094, 0.36, 0x5e3522)
  } else if (kind === Load.Grapes) {
    straps(k)
    kiepe(k, -0.22)
    for (let i = 0; i < 14; i++) {
      const a = i * 2.2,
        r = 0.04 + 0.09 * ((i * 0.53) % 1)
      k.blob(
        Math.sin(a) * r,
        0.81 + 0.03 * (i % 2),
        -0.22 + Math.cos(a) * r,
        0.04,
        0.05,
        0.04,
        i % 4 ? 0x4b2a5a : 0x6a3c78,
        0.75,
        0.18
      )
    }
    for (const a of [0.3, 2.3, 4.2]) {
      const p: Vec = [Math.sin(a) * 0.15, 0.82, -0.22 + Math.cos(a) * 0.15]
      k.tri(p, [p[0] * 1.5, 0.86, p[2] + 0.05], [p[0] * 1.4, 0.8, p[2] - 0.06], 0x5d7f2e)
    }
  } else if (kind === Load.Wool) {
    // Thrown over the shoulder and held by the neck.
    k.blob(0.02, 0.6, -0.2, 0.15, 0.19, 0.13, 0xe7dcc3, 0.7, 0.07, Skin.Fabric, true)
    k.cylinder(0.04, 0.77, -0.12, 0.035, 0.05, 0.06, 0xd8c9a8, 8, Skin.Fabric)
    for (let i = 0; i < 6; i++) {
      const a = i * 1.1
      k.blob(
        0.02 + Math.sin(a) * 0.1,
        0.72 + 0.03 * Math.cos(a * 2),
        -0.2 + Math.cos(a) * 0.06,
        0.05,
        0.035,
        0.04,
        Cream,
        0.8,
        0.2
      )
    }
  } else if (kind === Load.Hides) {
    straps(k)
    const tones = [0x8a5a36, 0x6e4528, 0x9c6b44]
    for (let i = 0; i < 3; i++)
      k.blob(
        0.01 * i,
        0.5 + i * 0.075,
        -0.16 - i * 0.012,
        0.17 - i * 0.012,
        0.045,
        0.1,
        tones[i],
        0.75,
        0.22,
        Skin.Fabric
      )
    for (const y of [0.54, 0.66]) k.cylinder(0, y, -0.165, 0.13, 0.13, 0.014, twine, 10)
  } else if (kind === Load.Leather) {
    // A roll of tanned leather across the shoulders.
    k.tube([-0.24, 0.79, -0.08], [0.24, 0.79, -0.08], 0.068, 0.068, 0x9a5a2c, Skin.Fabric, 10)
    for (const s of [-1, 1]) {
      k.cylinder(s * 0.243, 0.79, -0.08, 0.04, 0.04, 0.004, 0x6e3c1c, 10)
      k.tube([s * 0.14, 0.73, -0.08], [s * 0.14, 0.86, -0.08], 0.072, 0.072, twine, Skin.Plain, 10, false)
    }
  } else {
    // Two bolts of dyed cloth in the arms, madder and woad.
    bolt(k, 0, 0.5, 0.21, 0.07, 0.38, 0x9a2f2a)
    bolt(k, 0, 0.62, 0.19, 0.06, 0.34, 0x34507a)
  }
  return k
}

/** A one-man frame saw, the blade forward along z. */
export function saw() {
  const k = new Kit()
  k.cylinder(0, -0.06, 0, 0.018, 0.018, 0.12, Oak, 7, Skin.Wood)
  k.beam([0, 0.05, 0], [0, 0.17, 0.08], 0.02, Wood)
  k.beam([0, 0.17, 0.08], [0, 0.17, 0.5], 0.02, Wood)
  k.beam([0, 0.17, 0.5], [0, -0.04, 0.58], 0.02, Wood)
  k.box(0, -0.03, 0.29, 0.004, 0.05, 0.58, tint(Metal, 1.3))
  k.beam([0, 0.12, 0.05], [0, 0.12, 0.53], 0.006, twine)
  return k
}
/** The brewer's mash paddle, held at the top, the blade down in the vat. */
export function paddle() {
  const k = new Kit()
  k.cylinder(0, -0.56, 0, 0.022, 0.024, 0.88, 0xc79a62, 7, Skin.Wood)
  k.box(0, -0.66, 0, 0.11, 0.26, 0.018, 0xc08f58, Skin.Board)
  for (const y of [-0.6, -0.71]) for (const x of [-0.03, 0.03]) k.box(x, y, 0.01, 0.022, 0.022, 0.004, Dark)
  return k
}
/** A stoneware tankard for beer, or a pewter cup for wine. */
export function jug(wine = false) {
  const k = new Kit()
  if (wine) {
    k.cylinder(0.02, -0.02, 0, 0.026, 0.034, 0.07, tint(Metal, 1.5), 9)
    k.cylinder(0.02, 0.046, 0, 0.029, 0.029, 0.004, 0x5a1a22, 9)
  } else {
    k.cylinder(0.045, -0.05, 0, 0.042, 0.04, 0.13, 0x8f7d68, 10)
    k.cylinder(0.045, 0.072, 0, 0.044, 0.044, 0.012, 0x6f6252, 10)
    k.blob(0.045, 0.084, 0, 0.034, 0.012, 0.034, Cream, 0.9, 0.2)
    k.beam([0, 0.04, 0], [0, -0.03, 0], 0.014, 0x6f6252, 0.008, Skin.Plain)
  }
  return k
}
/** The vintner's hooked knife. */
export function knife() {
  const k = new Kit()
  k.cylinder(0, -0.04, 0, 0.014, 0.016, 0.1, Oak, 6, Skin.Wood)
  let p: Vec = [0, 0.06, 0]
  for (let i = 1; i <= 4; i++) {
    const a = i * 0.45
    const q: Vec = [0, 0.06 + Math.sin(a) * 0.06, (1 - Math.cos(a)) * 0.06]
    k.beam(p, q, 0.006, tint(Metal, 1.4), 0.018, Skin.Plain)
    p = q
  }
  return k
}
/** The shepherd's crook. */
export function crook() {
  const k = new Kit()
  k.cylinder(0, -0.55, 0, 0.016, 0.019, 1.18, 0x8a6a44, 7, Skin.Wood)
  let p: Vec = [0, 0.63, 0]
  for (let i = 1; i <= 6; i++) {
    const a = (i / 6) * Math.PI * 1.1
    const q: Vec = [0, 0.63 + Math.sin(a) * 0.08, 0.08 - Math.cos(a) * 0.08]
    k.beam(p, q, 0.022, 0x8a6a44, 0.022)
    p = q
  }
  return k
}
/** The tanner's two-handled scraper, held across the body. */
export function scraper() {
  const k = new Kit()
  for (let i = 0; i < 6; i++) {
    const a = (i / 6 - 0.5) * 0.9,
      b = ((i + 1) / 6 - 0.5) * 0.9
    k.beam(
      [Math.sin(a) * 0.17, 0, 0.04 - Math.cos(a) * 0.04],
      [Math.sin(b) * 0.17, 0, 0.04 - Math.cos(b) * 0.04],
      0.004,
      Metal,
      0.04,
      Skin.Plain
    )
  }
  for (const s of [-1, 1]) k.cylinder(s * 0.15, -0.05, -0.01, 0.016, 0.016, 0.1, Oak, 6, Skin.Wood)
  return k
}
/** A ball of yarn and the strand to the other hand. */
export function yarn() {
  const k = new Kit()
  k.blob(0, 0, 0.02, 0.045, 0.045, 0.045, 0x5b7da6, 0.8, 0.15, Skin.Fabric)
  for (let i = 0; i < 3; i++) k.cylinder(0, -0.02 + i * 0.02, 0.02, 0.046, 0.046, 0.006, 0x4a6b92, 10)
  k.beam([0, 0, 0.06], [-0.3, 0, 0.06], 0.004, 0x5b7da6, 0.004, Skin.Plain)
  return k
}
/** A sawhorse with a log, a vat with mash, a scraping beam with a hide. */
export function bench(kind: 'horse' | 'vat' | 'beam' | 'skeins') {
  const k = new Kit()
  if (kind === 'horse') {
    for (const x of [-0.32, 0.32]) for (const s of [-1, 1]) k.beam([x, 0, s * 0.18], [x, 0.42, -s * 0.04], 0.04, Wood)
    k.tube([-0.55, 0.46, 0], [0.55, 0.47, 0], 0.09, 0.085, 0x8a5c38, Skin.Wood, 9)
    k.cylinder(0.551, 0.375, 0, 0.085, 0.085, 0.18, 0xd8b07a, 9)
  } else if (kind === 'vat') {
    keg(k, 0, 0, 0.34, 0.5, 0x8a5a32)
    k.cylinder(0, 0.47, 0, 0.27, 0.27, 0.01, 0x9c6a24, 14)
  } else if (kind === 'beam') {
    k.beam([0, 0.05, 0.75], [0, 0.55, 0], 0.16, 0x8a6a48, 0.12)
    for (const s of [-1, 1]) k.beam([s * 0.12, 0, 0.62], [s * 0.04, 0.2, 0.55], 0.04, Wood)
    k.blob(0, 0.36, 0.33, 0.17, 0.05, 0.34, 0xb08058, 0.7, 0.25, Skin.Fabric)
  } else {
    k.cylinder(0, 0, 0, 0.15, 0.17, 0.2, wicker, 12, Skin.Straw)
    const tones = [0x5b7da6, 0x9a2f2a, 0xc9a24a, 0xe7dcc3]
    for (let i = 0; i < 5; i++) {
      const a = i * 1.3
      k.blob(Math.sin(a) * 0.07, 0.21, Math.cos(a) * 0.07, 0.05, 0.04, 0.05, tones[i % 4], 0.8, 0.15, Skin.Fabric)
    }
  }
  return k
}
/** A working apron: linen for the brewer and the host, leather for the tanner. */
export function apron(k: Kit, colour: number, dress: boolean) {
  const z = dress ? 0.15 : 0.118,
    top = 0.6,
    hem = dress ? 0.14 : 0.27
  const rows: [number, number, number][] = [
    [hem, dress ? 0.13 : 0.125, z + 0.035],
    [0.45, 0.1, z],
    [top, 0.075, 0.085],
  ]
  for (let j = 1; j < rows.length; j++)
    for (let n = 0; n < 8; n++) {
      const p = (a: number, b: number): Vec => {
        const x = (b - 4) / 4,
          [h, w, d] = rows[a]
        return [x * w, h, d * (1 - 0.3 * x * x) + 0.008 * Math.sin(b * 2.7)]
      }
      k.quad(p(j - 1, n), p(j - 1, n + 1), p(j, n + 1), p(j, n), colour, Skin.Fabric)
    }
  for (const s of [-1, 1]) k.beam([s * 0.07, top, 0.085], [s * 0.085, 0.71, 0.06], 0.018, colour, 0.008, Skin.Fabric)
  k.beam([-0.1, 0.5, 0.07], [0.1, 0.5, 0.07], 0.012, tint(colour, 0.7), 0.012, Skin.Plain)
}
/** A wool cloak over the shoulders, open in front. */
export function cloak(colour: number) {
  const k = new Kit()
  const rows: [number, number, number][] = [
    [0.3, 0.2, 0.17],
    [0.5, 0.17, 0.14],
    [0.68, 0.15, 0.115],
    [0.74, 0.08, 0.07],
  ]
  const n = 14
  for (let j = 1; j < rows.length; j++)
    for (let i = 0; i < n; i++) {
      // From one side of the chest round the back to the other.
      const p = (a: number, b: number): Vec => {
        const t = -0.8 + (b / n) * 1.6,
          [h, w, d] = rows[a]
        const ang = t * Math.PI * 0.62
        return [Math.sin(ang) * w, h, -Math.cos(ang) * d + 0.012 * Math.sin(b * 2.3) * (3 - a)]
      }
      k.quad(p(j, i), p(j, i + 1), p(j - 1, i + 1), p(j - 1, i), tint(colour, 0.9 + 0.04 * j), Skin.Fabric)
    }
  k.blob(0, 0.73, 0.06, 0.02, 0.02, 0.012, Gold)
  return k
}
/** A cloth pulled over the head against rain and wind, down to the
 * shoulders. Open in front, so the face stays visible. */
export function shawl(colour: number) {
  const k = new Kit()
  const rows: [number, number, number][] = [
    [0.992, 0.02, 0.02],
    [0.962, 0.092, 0.098],
    [0.9, 0.124, 0.126],
    [0.81, 0.128, 0.122],
    [0.735, 0.185, 0.15],
    [0.69, 0.205, 0.16],
  ]
  const n = 12
  for (let j = 1; j < rows.length; j++)
    for (let i = 0; i < n; i++) {
      const p = (a: number, b: number): Vec => {
        const t = -1 + (b / n) * 2,
          [h, w, d] = rows[a]
        const ang = t * Math.PI * (a < 3 ? 0.74 : 0.8)
        return [Math.sin(ang) * w, h, -Math.cos(ang) * d + 0.005 + 0.006 * Math.sin(b * 2.1) * (a > 3 ? 1 : 0)]
      }
      k.quad(p(j, i), p(j, i + 1), p(j - 1, i + 1), p(j - 1, i), tint(colour, 0.86 + 0.04 * j), Skin.Fabric)
    }
  return k
}
/** A turned wooden bowl, with soup when `full`. Held at the origin. */
export function bowl(full = true) {
  const k = new Kit()
  k.cylinder(0, -0.025, 0, 0.038, 0.062, 0.045, 0x8a6240, 12, Skin.Wood)
  k.cylinder(0, 0.012, 0, 0.056, 0.056, 0.006, full ? 0xb07a3a : 0x4a3020, 12)
  return k
}
/** An iron ladle: grip at the origin, the cup at the lower end. */
export function ladle() {
  const k = new Kit()
  k.cylinder(0, -0.4, 0, 0.008, 0.008, 0.42, 0x3a3634, 5, Skin.Plain)
  k.cylinder(0, -0.45, 0.02, 0.03, 0.046, 0.045, 0x46423e, 10, Skin.Plain)
  return k
}
/** One round loaf, held in the hand. */
export function loaf() {
  const k = new Kit()
  k.blob(0, 0, 0, 0.065, 0.04, 0.06, 0xb07a3a, 0.9, 0.25)
  k.blob(0, 0.02, 0, 0.05, 0.025, 0.045, 0xc48d4a, 0.9, 0.2)
  return k
}
/** The parish's trestle table with two baskets of bread. */
export function breadTable() {
  const k = new Kit()
  k.box(0, 0.64, 0, 1.0, 0.05, 0.46, tint(Oak, 1.05), Skin.Board)
  for (const s of [-1, 1]) {
    k.beam([s * 0.4, 0, -0.17], [s * 0.4, 0.62, 0.13], 0.05, Oak)
    k.beam([s * 0.4, 0, 0.17], [s * 0.4, 0.62, -0.13], 0.05, Oak)
  }
  for (const s of [-1, 1]) {
    const x = s * 0.24
    k.cylinder(x, 0.665, 0, 0.13, 0.17, 0.1, wicker, 12, Skin.Straw)
    for (let i = 0; i < 4; i++) {
      const a = i * 1.7 + s
      k.blob(x + Math.sin(a) * 0.07, 0.775, Math.cos(a) * 0.06, 0.06, 0.035, 0.055, 0xb47e3e, 0.9, 0.25)
    }
  }
  k.box(0, 0.68, 0.14, 0.2, 0.02, 0.12, Cream, Skin.Fabric)
  return k
}
/** A wooden spoon: grip at the origin, the bowl at the upper end. */
export function spoon() {
  const k = new Kit()
  k.cylinder(0, -0.03, 0, 0.006, 0.007, 0.12, 0x9a6a40, 5, Skin.Wood)
  k.blob(0, 0.1, 0.008, 0.016, 0.022, 0.008, 0x9a6a40)
  return k
}
