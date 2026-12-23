import { Kit, type Vec } from './kit'
import { Skin } from './materials'
import { Random, tau } from './random'
import { tint } from './palette'

/** A blade arches from a dark, upright sheath to a paler, flexible tip.
 * The small distance meshes reuse the same roots, colours and direction. */
function blade(
  k: Kit,
  x: number,
  z: number,
  a: number,
  w: number,
  h: number,
  bow: number,
  col: number,
  fine: boolean
) {
  const c = Math.cos(a),
    s = Math.sin(a)
  const p = (u: number, y: number, d: number): Vec => [x + c * u + s * d, y, z - s * u + c * d]
  const l = p(-w, -0.047, 0),
    r = p(w, -0.047, 0),
    tip = p(0, h, bow)
  if (fine) {
    const b = p(-w * 0.54, h * 0.69, bow * 0.23),
      q = p(w * 0.54, h * 0.69, bow * 0.23)
    k.quad(l, r, q, b, col, Skin.Plain, [0.12, 0.19, 0.88, 0.79])
    k.tri(b, q, tip, col, Skin.Plain, [0.79, 0.88, 1.34])
  } else k.tri(l, r, tip, col, Skin.Plain, [0.19, 0.25, 1.28])
}

function blossom(k: Kit, [x, y, z]: Vec, a: number, r: number, n: number, col: number, heart: number, fine: boolean) {
  const p = (m: number, w: number, h: number): Vec => [
    x + r * w * Math.sin(m),
    y + r * (h + 0.24 * Math.cos(m + a) * w),
    z + r * w * Math.cos(m),
  ]
  const center: Vec = [x, y, z]
  for (let i = 0; i < n; i++) {
    const phi = a + (i * tau) / n,
      spread = 2.61 / n
    const left = p(phi - spread, 0.85, 0.21),
      right = p(phi + spread, 0.86, 0.27)
    if (fine) k.quad(center, left, p(phi, 1.04, 0.35), right, col, Skin.Plain, [0.35, 1, 1.25, 1])
    else k.tri(center, left, right, col)
    if (fine) k.tri(p(0, 0, 0.29), p(phi, 0.28, 0.08), p(phi + tau / n, 0.28, 0.08), heart)
  }
}

const ground: Vec = [0, 0, 0]
/** Every part carries its kind for the year in the shader (canopy.ts):
 * 7 grass, 8 a flower head, 9 its stalk (with the flower's lateness), 10
 * corn, 12 cabbage. */
export function grass(seed: number, flower: 'daisy' | 'poppy' | null, fine: boolean) {
  const k = new Kit(),
    r = new Random(seed)
  k.anchor = { at: ground, kind: 7 }
  for (let i = 0; i < (fine ? 17 : 8); i++) {
    const x = r.n(-0.192, 0.18),
      z = r.n(-0.191, 0.206),
      a = r.n(0, tau),
      h = r.n(0.094, 0.253)
    blade(
      k,
      x,
      z,
      a,
      r.n(0.009, 0.021) * (fine ? 1 : 1.55),
      h,
      r.n(0.024, 0.146),
      tint(0x9fbb4b, r.n(0.69, 1.19)),
      fine
    )
  }
  if (flower)
    for (let j = 0; j < 3; j++) {
      const poppy = flower === 'poppy',
        a = (j * tau) / 3 + seed,
        x = Math.sin(a) * 0.11,
        z = Math.cos(a) * 0.13,
        h = (poppy ? 0.29 : 0.218) + 0.024 * j + 0.024 * Math.sin(a),
        top: Vec = [x * 1.315, h, z * 1.32]
      const late = poppy ? 0.5 : 0
      k.anchor = { at: ground, kind: 9 + late }
      if (fine) k.tube([x, -0.045, z], top, 0.006, 0.0038, 0x80952e, Skin.Plain, 3, false)
      else k.tri([x - 0.009, -0.01, z - 0.008], [x + 0.009, -0.01, z + 0.008], top, 0x7f9b36)
      k.anchor = { at: top, kind: 8 + late }
      blossom(
        k,
        top,
        a,
        poppy ? 0.061 : 0.049,
        fine ? (poppy ? 5 : 10) : 4,
        poppy ? 0xf24123 : 0xfffce1,
        poppy ? 0x311e23 : 0xffb512,
        fine
      )
    }
  return k.geometry()
}

export function grain(seed: number, fine: boolean, young = false) {
  const k = new Kit(),
    r = new Random(seed)
  k.anchor = { at: ground, kind: 10 }
  for (let i = 0; i < 8; i++) {
    const x = r.n(-0.135, 0.145),
      z = r.n(-0.147, 0.156),
      a = r.n(0, tau),
      h = r.n(0.379, 0.504)
    const lean = r.n(-0.079, 0.096),
      col = tint(young ? 0x9dab48 : 0xd9af64, r.n(0.79, 1.1))
    const p = (u: number, v: number, t = 0): Vec => [
      x + (lean * v) / h + u * Math.cos(a) + t * Math.sin(a),
      v,
      z - u * Math.sin(a) + t * Math.cos(a),
    ]
    if (young) {
      blade(k, x, z, a, 0.017, h, r.n(0.085, 0.183), col, fine)
      blade(k, x, z, a + 2.35, 0.014, h * 0.92, r.n(0.071, 0.189), col, fine)
    } else if (fine) {
      k.quad(p(-0.008, -0.064), p(0.008, -0.064), p(0.005, h), p(-0.005, h), col, Skin.Plain, [0.12, 0.13, 1, 1])
      blade(k, x, z, a, 0.011, h * 0.82, 0.109, tint(col, 0.71), true)
      // Kernels sit in alternating pairs up a gently drooping awn.
      const ear = (u: number, q: number, w = 0) => p(u, h - 0.037 + q * 0.134, w + 0.037 * q * q)
      for (let j = 0; j < 5; j++) {
        const side = j % 2 === 0 ? -1 : 1,
          q = j * 0.164,
          pigment = tint(0xeecc89, 0.874 + q * 0.19)
        k.quad(
          ear(0, q),
          ear(0.016 * side, q + 0.099, 0.005),
          ear(0.009 * side, q + 0.328),
          ear(-0.009 * side, q + 0.236, -0.007),
          pigment,
          Skin.Plain,
          [0.49, 0.981, 1.09, 0.864]
        )
        if (j > 2) k.tri(ear(0, q + 0.27), ear(0.009 * side, q + 0.23), ear(0.015 * side, q + 0.674), 0xf3dc9e)
      }
    } else {
      k.tri(
        p(-0.023, -0.053, -0.013),
        p(0.023, -0.053, 0.013),
        p(0, h + 0.064, 0.02),
        col,
        Skin.Plain,
        [0.135, 0.34, 1]
      )
      k.tri(p(0.013, h - 0.058), p(-0.017, h + 0.021, 0.021), p(0, h + 0.099, 0.046), 0xedcb83)
    }
  }
  return k.geometry()
}

export function flax(fine: boolean) {
  const k = new Kit(),
    r = new Random(241)
  for (let i = 0; i < 6; i++) {
    const x = r.n(-0.128, 0.128),
      z = r.n(-0.139, 0.139),
      h = r.n(0.32, 0.54)
    const top: Vec = [x + 0.069, h, z + 0.018]
    const green = tint(0x819c31, r.n(0.81, 1.17))
    k.anchor = { at: ground, kind: 9.3 }
    k.tri([x - 0.02, -0.05, z + 0.012], [x + 0.019, -0.05, z - 0.012], top, green, Skin.Plain, [0.25, 0.25, 1])
    blade(k, x, z, i, 0.018, h * 0.77, 0.09, green, fine)
    k.anchor = { at: top, kind: 8.3 }
    blossom(k, top, i, 0.061, fine ? 5 : 3, i % 2 ? 0x85aafa : 0x6882e2, 0xf6e4a5, fine)
  }
  return k.geometry()
}

export function cabbage(fine: boolean) {
  const k = new Kit()
  k.anchor = { at: ground, kind: 12 }
  for (let i = 0; i < (fine ? 18 : 8); i++) {
    const a = 2.4 * i,
      r = 0.235 - 0.008 * i,
      h = 0.108 + i * 0.0087
    const p = (b: number, y: number, w = 1): Vec => [Math.sin(a + b) * r * w, y, Math.cos(a + b) * r * w]
    const col = i < 6 ? 0x74974d : i < 12 ? 0x95b85e : 0xc2ce77
    const left = p(-0.54, h * 0.72),
      right = p(0.54, h * 0.68),
      top = p(0, h, i < 6 ? 1.12 : 0.84)
    if (!fine) k.quad([0, -0.015, 0], left, top, right, col, Skin.Plain, [0.13, 0.77, 1.15, 0.81])
    else {
      const mid = p(0, h * 0.48, 0.74)
      k.tri([0, -0.03, 0], left, mid, col, Skin.Plain, [0.13, 0.79, 0.51])
      k.quad(mid, left, p(-0.225, h * 0.94), top, col, Skin.Plain, [0.51, 0.79, 0.95, 1.18])
      k.quad(mid, top, p(0.275, h * 0.91), right, tint(col, 0.95), Skin.Plain, [0.51, 1.18, 0.97, 0.79])
      k.tri([0, -0.03, 0], mid, right, col, Skin.Plain, [0.13, 0.51, 0.79])
    }
  }
  k.blob(0, 0.154, 0, 0.095, 0.082, 0.092, 0xb7d277)
  return k.geometry()
}
