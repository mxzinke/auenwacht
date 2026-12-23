import { Kit, type Vec } from './kit'
import { Skin } from './materials'
import { Gold, tint } from './palette'
import { tau } from './random'

/** What sits on a skinned person's head without being part of the mesh. All
 * pieces are made around the head bone of the man (human.ts `crown`): origin
 * at the bone, the crown of the hair 0.105 above it, +z ahead. */

/** A wedding wreath of box and myrtle, with a few roses for the bride. */
export function wreath(roses: boolean) {
  const k = new Kit()
  const leaf = 0x3f5a2a,
    light = 0x5d7836
  // sits on the hair, a little lower at the brow than at the back
  const at = (a: number, r = 1): Vec => [
    Math.sin(a) * 0.058 * r,
    0.071 - 0.012 * Math.cos(a),
    0.004 + Math.cos(a) * 0.064 * r,
  ]
  const n = 18
  for (let i = 0; i < n; i++) {
    const a = (i * tau) / n
    k.tube(at(a), at(a + tau / n), 0.0055, 0.0055, 0x4a3a22, Skin.Plain, 4, false)
    // two leaves per step, one laid outwards, one upwards
    const p = at(a + tau / (2 * n), 1.04)
    k.blob(p[0], p[1] + 0.004, p[2], 0.011, 0.006, 0.014, i % 2 ? leaf : light, 0.6, 0.01, Skin.Plain, true)
    const q = at(a, 1.1)
    k.blob(q[0], q[1] - 0.002, q[2], 0.01, 0.005, 0.012, i % 2 ? light : leaf, 0.6, 0.01, Skin.Plain, true)
    if (roses && i % 3 === 0) {
      const r = at(a + 0.1, 1.08)
      const rose = i % 2 ? 0xc8484a : 0xf2d4cc
      k.blob(r[0], r[1] + 0.006, r[2], 0.0095, 0.008, 0.0095, rose, 0.7, 0.01, Skin.Plain, true)
      k.blob(r[0], r[1] + 0.012, r[2], 0.004, 0.003, 0.004, tint(rose, 0.8))
    }
  }
  return k
}

/** The great helm of a knight at the tourney: a flat-topped pot of iron
 * over the whole head, eye slits, a gilt cross on the face and a painted
 * fan in his colours on top. */
export function greatHelm(colour: number, trim: number) {
  const k = new Kit()
  const iron = 0x7d868b,
    light = 0x9aa3a7,
    slit = 0x141414
  const n = 20,
    cz = 0.004
  // a low ridge down the face
  const at = (a: number, y: number, rx: number, rz: number, out = 0): Vec => {
    const ridge = 1 + 0.1 * Math.max(0, Math.cos(a)) ** 6
    return [Math.sin(a) * (rx + out), y, cz + Math.cos(a) * (rz * ridge + out)]
  }
  const rings: [number, number, number][] = [
    [-0.04, 0.053, 0.064],
    [0.02, 0.0555, 0.0665],
    [0.1, 0.053, 0.064],
    [0.117, 0.046, 0.057],
  ]
  for (let r = 0; r + 1 < rings.length; r++) {
    const [y0, x0, z0] = rings[r],
      [y1, x1, z1] = rings[r + 1]
    for (let i = 0; i < n; i++) {
      const a = (i * tau) / n,
        b = ((i + 1) * tau) / n
      k.quad(at(a, y0, x0, z0), at(b, y0, x0, z0), at(b, y1, x1, z1), at(a, y1, x1, z1), r === 2 ? light : iron)
      // the inside, seen from below
      k.quad(
        at(a, y1, x1 - 0.003, z1 - 0.003),
        at(b, y1, x1 - 0.003, z1 - 0.003),
        at(b, y0, x0 - 0.003, z0 - 0.003),
        at(a, y0, x0 - 0.003, z0 - 0.003),
        slit
      )
    }
  }
  const [yt, xt, zt] = rings[3]
  for (let i = 0; i < n; i++) {
    const a = (i * tau) / n,
      b = ((i + 1) * tau) / n
    k.tri([0, yt + 0.008, cz], at(a, yt, xt, zt), at(b, yt, xt, zt), light)
  }
  // the shell's radii at a height
  const size = (y: number): [number, number] => {
    let r = 0
    while (r < rings.length - 2 && y > rings[r + 1][0]) r++
    const [y0, x0, z0] = rings[r],
      [y1, x1, z1] = rings[r + 1]
    const f = (y - y0) / (y1 - y0)
    return [x0 + (x1 - x0) * f, z0 + (z1 - z0) * f]
  }
  // a band laid on the surface between two heights and two angles
  const band = (a0: number, a1: number, y0: number, y1: number, colour: number, out: number) => {
    const steps = Math.max(1, Math.round(((a1 - a0) / tau) * n * 2))
    for (let i = 0; i < steps; i++) {
      const a = a0 + ((a1 - a0) * i) / steps,
        b = a0 + ((a1 - a0) * (i + 1)) / steps
      k.quad(
        at(a, y0, ...size(y0), out),
        at(b, y0, ...size(y0), out),
        at(b, y1, ...size(y1), out),
        at(a, y1, ...size(y1), out),
        colour
      )
    }
  }
  for (const s of [-1, 1]) band(s > 0 ? 0.1 : -0.78, s > 0 ? 0.78 : -0.1, 0.056, 0.066, slit, 0.002)
  band(-0.1, 0.1, -0.038, 0.098, Gold, 0.003)
  band(-0.82, 0.82, 0.068, 0.076, Gold, 0.003)
  // breaths on the right cheek
  for (let i = 0; i < 6; i++) {
    const a = 0.35 + (i % 3) * 0.16,
      y = 0.0 + Math.floor(i / 3) * 0.018
    const c = at(a, y, ...size(y), 0.002)
    k.blob(c[0], c[1], c[2], 0.004, 0.004, 0.004, slit)
  }
  // the fan: a painted board from brow to nape, in a border of his second colour
  const fan = (r: number, x: number, colour: number) => {
    const arc: Vec[] = []
    for (let i = 0; i <= 10; i++) {
      const a = Math.PI * (i / 10)
      arc.push([x, yt + 0.01 + Math.sin(a) * r * 0.9, cz - 0.006 + Math.cos(a) * r])
    }
    k.face(x > 0 ? [...arc].reverse() : arc, colour, Skin.Plain)
  }
  for (const x of [-1, 1]) {
    fan(0.068, x * 0.003, trim)
    fan(0.058, x * 0.0045, colour)
  }
  k.box(0, yt + 0.008, cz - 0.006, 0.012, 0.012, 0.138, Gold)
  return k
}
