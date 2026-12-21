// A caparisoned destrier and its knight. All parts face +Z and stand on y=0.
// The horse shares its pivots with the draught horse of the caravan, so the
// same gait drives both: neck [0,.79,.30], tail [0,.86,-.55], haunches at
// [±.153,.62,±.341] with the lower leg hung .301 below the haunch pivot.
import { Kit, type Vec } from './kit'
import { banner, Cream, Dark, Gold, Ink, Oak, tint } from './palette'
import { Skin } from './materials'
import { tau } from './random'

/** The rider's right fist in horse space. Emit the lance here. */
export const LANCE_GRIP: [number, number, number] = [0.3, 1.245, 0.215]

const steel = 0xc5cacf,
  leather = 0x4f2c1b,
  saddle = 0x6a3a22,
  skin = 0xe6a16c,
  quilt = 0xc2a57a,
  hose = 0x5a4130,
  ring = 0x8a8c92
// Greys for the stag, dark bays for the keep, never the carthorse chestnut.
const coats = [
  { coat: 0xbcb5a8, shade: 0x77706a, mane: 0x3d3835, shank: 0x5d5751 },
  { coat: 0x46312a, shade: 0x2c221f, mane: 0x1c1817, shank: 0x2a2320 },
]

const flat = (n: number) => Array.from({ length: n }, (): [number, number] => [0.5, 0.5])
function poly(k: Kit, pts: Vec[], col: number) {
  k.face(pts, col, Skin.Plain, flat(pts.length))
}
const lerp = (a: Vec, b: Vec, t: number): Vec => [
  a[0] + (b[0] - a[0]) * t,
  a[1] + (b[1] - a[1]) * t,
  a[2] + (b[2] - a[2]) * t,
]

type Map2 = (u: number, v: number, lift?: number) => Vec
/** The two houses' charges on a unit field: antlers for the stag, a gate
 * between towers for the red keep. Drawn as flat gold onto any surface. */
function charge(k: Kit, side: number, map: Map2, field: number) {
  const q = (...uv: number[]) => {
    const pts: Vec[] = []
    for (let i = 0; i < uv.length; i += 2) pts.push(map(uv[i], uv[i + 1], 0))
    poly(k, pts, Gold)
  }
  if (side === 0) {
    q(-0.17, 0.02, 0.17, 0.02, 0.07, -0.5, -0.07, -0.5)
    for (const s of [-1, 1]) {
      q(s * 0.08, 0.02, s * 0.2, 0.02, s * 0.6, 0.62, s * 0.5, 0.68)
      q(s * 0.28, 0.24, s * 0.36, 0.31, s * 0.16, 0.6)
      q(s * 0.44, 0.44, s * 0.52, 0.5, s * 0.36, 0.8)
      q(s * 0.18, -0.12, s * 0.2, -0.04, s * 0.38, -0.02)
    }
  } else {
    q(-0.46, -0.5, -0.2, -0.5, -0.2, 0.42, -0.46, 0.42)
    q(0.2, -0.5, 0.46, -0.5, 0.46, 0.42, 0.2, 0.42)
    q(-0.2, -0.5, 0.2, -0.5, 0.2, 0.18, -0.2, 0.18)
    for (const u of [-0.46, -0.28, 0.2, 0.38]) q(u, 0.42, u + 0.08, 0.42, u + 0.08, 0.58, u, 0.58)
    q(-0.06, 0.18, 0.06, 0.18, 0.06, 0.3, -0.06, 0.3)
    const gate = [map(-0.1, -0.5, 0.006), map(0.1, -0.5, 0.006), map(0.1, -0.08, 0.006), map(-0.1, -0.08, 0.006)]
    poly(k, gate, field)
  }
}

/** A frame on a plane: centre, right and up axes, with lift along the normal. */
function plane(o: Vec, u: Vec, v: Vec, n: Vec, s: number): Map2 {
  return (a, b, l = 0) => [
    o[0] + (u[0] * a + v[0] * b) * s + n[0] * l,
    o[1] + (u[1] * a + v[1] * b) * s + n[1] * l,
    o[2] + (u[2] * a + v[2] * b) * s + n[2] * l,
  ]
}

// The caparison is a superellipsoid shell laid over the barrel, slit at the
// rump for the tail, falling as a pleated skirt with a dagged golden hem.
const cx = 0.318,
  cy = 0.345,
  cz = 0.71,
  centre: Vec = [0, 0.722, -0.03],
  hem = 0.47
const pow = (x: number, e: number) => Math.sign(x) * Math.abs(x) ** e
const around = Array.from({ length: 16 }, (_, i) =>
  i === 7 ? Math.PI - 0.5 : i === 9 ? Math.PI + 0.5 : (i * tau) / 16
)
function shell(phi: number, theta: number, grow = 1): Vec {
  const r = Math.sin(phi) ** 0.75 * grow,
    h = Math.cos(phi) ** 0.75
  return [
    centre[0] + cx * r * pow(Math.sin(theta), 0.8),
    centre[1] + cy * h * grow,
    centre[2] + cz * r * pow(Math.cos(theta), 0.8),
  ]
}
/** The skirt between the barrel's equator (t=0) and the hem (t=1). */
function skirt(theta: number, t: number, i: number, lift = 1): Vec {
  const p = shell(Math.PI / 2, theta),
    flare = (1 + 0.075 * t + (i % 2 ? 0.03 * t : 0)) * lift
  return [p[0] * flare, centre[1] + (hem - centre[1]) * t, centre[2] + (p[2] - centre[2]) * flare]
}

function horse(k: Kit, side: number) {
  const c = banner(side),
    hue = coats[side]
  // Barrel and rump under the cloth, seen through the tail slit.
  k.blob(0, 0.716, 0, 0.268, 0.31, 0.62, hue.coat, 0.67, 0.02)
  k.blob(0, 0.718, -0.375, 0.262, 0.296, 0.262, hue.coat, 0.69, 0.018)
  const bands = 4,
    n = around.length
  for (let j = 0; j < bands; j++) {
    const a = (j * Math.PI) / 2 / bands,
      b = ((j + 1) * Math.PI) / 2 / bands
    for (let i = 0; i < n; i++) {
      if (j >= 2 && (i === 7 || i === 8)) continue
      const t0 = around[i],
        t1 = around[(i + 1) % n]
      const shade = [0.93 + 0.07 * Math.cos(a), 0.93 + 0.07 * Math.cos(a), 0.93 + 0.07 * Math.cos(b)]
      if (j === 0) k.face([shell(a, t0), shell(b, t0), shell(b, t1)], c, Skin.Fabric, undefined, shade)
      else
        k.face([shell(a, t0), shell(b, t0), shell(b, t1), shell(a, t1)], c, Skin.Fabric, undefined, [
          shade[0],
          shade[2],
          shade[2],
          shade[0],
        ])
    }
  }
  for (let i = 0; i < n; i++) {
    if (i === 7 || i === 8) continue
    const t0 = around[i],
      t1 = around[(i + 1) % n]
    k.face(
      [skirt(t0, 1, i), skirt(t1, 1, i + 1), skirt(t1, 0, i + 1), skirt(t0, 0, i)],
      c,
      Skin.Fabric,
      undefined,
      [0.74, 0.74, 0.97, 0.97]
    )
    const tip = lerp(skirt(t0, 1, i), skirt(t1, 1, i + 1), 0.5)
    tip[1] -= 0.075
    k.face([skirt(t0, 1, i), tip, skirt(t1, 1, i + 1)], tint(c, 0.84), Skin.Fabric, undefined, [0.8, 0.7, 0.8])
    const band = 0.04 / (centre[1] - hem)
    k.quad(
      skirt(t0, 1, i, 1.012),
      skirt(t1, 1, i + 1, 1.012),
      skirt(t1, 1 - band, i + 1, 1.012),
      skirt(t0, 1 - band, i, 1.012),
      Gold
    )
  }
  // Gilded borders along both lips of the slit.
  for (const i of [7, 9]) {
    const th = around[i]
    const lip: Vec[] = [shell(Math.PI / 4, th), shell((Math.PI * 3) / 8, th), shell(Math.PI / 2, th), skirt(th, 1, i)]
    for (let s = 0; s < 3; s++) k.beam(lip[s], lip[s + 1], 0.024, Gold, 0.024, Skin.Plain)
  }
  // Peytral across the chest and breeching about the haunches, studded.
  const strap = (from: number, to: number, y: number, steps: number) => {
    const phi = Math.acos(((y - centre[1]) / cy) ** (1 / 0.75))
    let last: Vec | undefined
    for (let s = 0; s <= steps; s++) {
      const p = shell(phi, from + ((to - from) * s) / steps, 1.014)
      if (last) k.beam(last, p, 0.016, leather, 0.046, Skin.Plain)
      if (s % 2 === 0) k.blob(p[0], p[1], p[2], 0.022, 0.022, 0.022, Gold)
      last = p
    }
  }
  strap(-1.25, 1.25, 0.88, 6)
  strap(Math.PI - 1.15, Math.PI - 0.5, 0.84, 2)
  strap(Math.PI + 0.5, Math.PI + 1.15, 0.84, 2)
  // Heraldry on both flanks, behind the rider's calf.
  for (const s of [-1, 1]) {
    const z = -0.33,
      th = Math.acos(pow((z - centre[2]) / cz, 1.25))
    const p = skirt(th * s, 0.35, 0, 1.06)
    charge(k, side, plane(p, [0, 0, -s], [0, 1, 0], [s, 0, 0], 0.17), c)
  }
  // A high war saddle, cantle and pommel, with fenders and stirrups.
  k.blob(0, 1.072, -0.03, 0.19, 0.055, 0.26, saddle, 0.72, 0.01)
  k.beam([0, 1.06, -0.22], [0, 1.17, -0.27], 0.3, saddle, 0.05, Skin.Plain)
  k.beam([0, 1.165, -0.267], [0, 1.178, -0.272], 0.31, Gold, 0.054, Skin.Plain)
  k.beam([0, 1.04, 0.16], [0, 1.105, 0.182], 0.17, saddle, 0.06, Skin.Plain)
  k.blob(0, 1.108, 0.185, 0.03, 0.026, 0.03, Gold)
  for (const s of [-1, 1]) {
    k.box(s * 0.215, 0.99, -0.03, 0.025, 0.15, 0.3, leather)
    k.beam([s * 0.21, 1.05, -0.01], [s * 0.35, 0.8, 0.05], 0.03, leather, 0.012, Skin.Plain)
    k.box(s * 0.355, 0.742, 0.085, 0.085, 0.016, 0.06, steel)
    for (const z of [0.05, 0.12])
      k.beam([s * 0.35, 0.8, 0.07], [s * 0.355, 0.742, z], 0.014, steel, 0.014, Skin.Plain)
  }
}

function neck(k: Kit, side: number) {
  const c = banner(side),
    hue = coats[side]
  const muzzle = side ? 0x5a463c : 0x8a837b
  k.beam([0, 0, 0], [0, 0.37, 0.242], 0.237, hue.coat, 0.22, Skin.Plain)
  k.blob(0, 0.187, 0.119, 0.172, 0.252, 0.161, hue.coat, 0.72, 0.01)
  k.beam([0, 0.086, -0.142], [0, 0.436, 0.116], 0.108, hue.mane, 0.108, Skin.Plain)
  k.blob(0, 0.41, 0.243, 0.15, 0.197, 0.157, hue.coat, 0.8, 0.026)
  k.beam([0, 0.43, 0.257], [0, 0.207, 0.502], 0.174, muzzle, 0.146, Skin.Plain)
  k.blob(0, 0.203, 0.501, 0.113, 0.09, 0.093, hue.shade)
  // Forelock and a small plume between the ears.
  k.beam([0, 0.6, 0.26], [0, 0.53, 0.33], 0.06, hue.mane, 0.03, Skin.Plain)
  k.blob(0, 0.612, 0.262, 0.032, 0.026, 0.032, Gold)
  k.blob(0, 0.68, 0.245, 0.026, 0.07, 0.034, c, 0.8, 0.05)
  // Chanfron over the face, with a gilded boss.
  k.beam([0, 0.548, 0.342], [0, 0.3, 0.505], 0.118, 0xaab0b6, 0.034, Skin.Plain)
  k.beam([0, 0.548, 0.342], [0, 0.533, 0.352], 0.13, Gold, 0.04, Skin.Plain)
  k.blob(0, 0.483, 0.41, 0.028, 0.028, 0.022, Gold)
  // Crinet over the crest of the neck, edged in gold.
  const top = (t: number, s: number): Vec => [s * 0.056, 0.1 + 0.35 * t, -0.165 + 0.255 * t]
  const low = (t: number, s: number): Vec => [
    s * (0.19 + 0.03 * Math.sin(Math.PI * t)),
    -0.03 + 0.33 * t,
    0.06 + 0.23 * t,
  ]
  for (const s of [-1, 1]) {
    for (const [a, b] of [
      [0, 0.5],
      [0.5, 1],
    ]) {
      k.face([low(a, s), low(b, s), top(b, s), top(a, s)], c, Skin.Fabric, undefined, [0.78, 0.78, 1, 1])
      const edge = (t: number, y: number): Vec => {
        const p = low(t, s)
        return [p[0] + s * 0.006, p[1] + y, p[2]]
      }
      k.quad(edge(a, 0.03), edge(b, 0.03), edge(b, -0.01), edge(a, -0.01), Gold)
    }
  }
  for (const i of [-1, 1]) {
    k.tri([0.062 * i, 0.55, 0.215], [0.112 * i, 0.554, 0.302], [0.123 * i, 0.705, 0.22], hue.coat)
    k.blob(0.128 * i, 0.452, 0.341, 0.029, 0.026, 0.027, Ink)
    k.blob(0.132 * i, 0.452, 0.352, 0.012, 0.013, 0.012, Cream)
    // Cheek straps, noseband, gilded bit rings and the reins to the withers.
    k.beam([0.13 * i, 0.421, 0.247], [0.103 * i, 0.213, 0.465], 0.023, leather, 0.023, Skin.Plain)
    k.blob(0.132 * i, 0.43, 0.25, 0.026, 0.026, 0.02, Gold)
    k.blob(0.108 * i, 0.214, 0.468, 0.022, 0.022, 0.022, Gold)
    k.beam([0.108 * i, 0.214, 0.468], [0.178 * i, 0.33, 0.24], 0.018, leather, 0.018, Skin.Plain)
    k.beam([0.178 * i, 0.33, 0.24], [0.1 * i, 0.36, -0.02], 0.018, leather, 0.018, Skin.Plain)
  }
  k.beam([-0.115, 0.239, 0.497], [0.115, 0.239, 0.497], 0.04, leather, 0.04, Skin.Plain)
  k.beam([-0.14, 0.52, 0.3], [0.14, 0.52, 0.3], 0.026, Gold, 0.026, Skin.Plain)
}

function rider(k: Kit, side: number) {
  const c = banner(side)
  const deep = tint(c, 0.72)
  // Torso and head in foot-soldier proportions (scale 1.088), seated on the saddle.
  k.at(
    0,
    0.755,
    -0.03,
    0,
    () => {
      k.cylinder(0, 0.307, 0, 0.156, 0.124, 0.166, tint(c, 0.86), 8, Skin.Plain, 0.64)
      k.cylinder(0, 0.457, 0, 0.117, 0.161, 0.212, c, 8)
      k.cylinder(0, 0.423, 0, 0.145, 0.131, 0.054, leather, 8)
      k.box(0, 0.447, 0.142, 0.051, 0.056, 0.028, Gold)
      k.box(0, 0.548, 0.128, 0.17, 0.2, 0.03, c)
      k.box(0, 0.649, 0.128, 0.17, 0.016, 0.034, Gold)
      charge(k, side, plane([0, 0.548, 0.148], [1, 0, 0], [0, 1, 0], [0, 0, 1], 0.115), c)
      for (const s of [-1, 1]) k.blob(s * 0.15, 0.636, 0, 0.082, 0.078, 0.1, quilt, 0.72, 0.02)
      // Padded coif under the helmet, then the face.
      k.cylinder(0, 0.655, -0.008, 0.132, 0.141, 0.1, deep, 9)
      k.blob(0, 0.791, 0.015, 0.135, 0.147, 0.122, skin, 0.72, 0.012, Skin.Plain, true)
      k.blob(0, 0.732, 0.073, 0.094, 0.066, 0.074, tint(skin, 0.93), 0.81, 0.024, Skin.Plain, true)
      for (const s of [-1, 1]) {
        k.blob(s * 0.051, 0.795, 0.132, 0.013, 0.017, 0.012, 0x453222)
        k.blob(s * 0.121, 0.775, 0.015, 0.022, 0.034, 0.028, skin)
        k.box(s * 0.032, 0.738, 0.137, 0.05, 0.014, 0.012, 0x6b4630)
      }
      k.box(0, 0.716, 0.142, 0.038, 0.009, 0.011, 0x9a533a)
      k.blob(0, 0.768, 0.134, 0.037, 0.036, 0.027, skin)
      // Pointed helmet with nasal and gilded circlet.
      k.cylinder(0, 0.815, 0, 0.153, 0.147, 0.07, steel, 10)
      k.cylinder(0, 0.884, 0, 0.147, 0.022, 0.15, steel, 10)
      k.cylinder(0, 0.812, 0, 0.158, 0.157, 0.026, Gold, 12)
      k.box(0, 0.795, 0.153, 0.027, 0.11, 0.022, steel)
      // A small fan crest, striped in livery and cream, on a gold boss.
      const o: Vec = [0, 1.0, -0.012]
      for (let i = 0; i < 5; i++) {
        const a = -1.25 + (2.5 * i) / 5,
          b = -1.25 + (2.5 * (i + 1)) / 5
        k.tri(
          o,
          [0, o[1] + 0.12 * Math.cos(a), o[2] + 0.12 * Math.sin(a)],
          [0, o[1] + 0.12 * Math.cos(b), o[2] + 0.12 * Math.sin(b)],
          i % 2 ? Cream : c
        )
      }
      k.blob(o[0], o[1] - 0.004, o[2], 0.028, 0.028, 0.034, Gold)
    },
    1.088
  )
  // Surcoat flaps over the thighs and over the cantle, with golden hems.
  const flap = (pts: Vec[]) => {
    for (let s = 0; s + 2 < pts.length; s += 2)
      k.face([pts[s], pts[s + 1], pts[s + 3], pts[s + 2]], c, Skin.Fabric, undefined, [1, 1, 0.8, 0.8])
    const a = pts[pts.length - 2],
      b = pts[pts.length - 1]
    k.quad(a, b, [b[0], b[1] - 0.03, b[2]], [a[0], a[1] - 0.03, a[2]], Gold)
  }
  flap([
    [-0.15, 1.215, 0.09],
    [0.15, 1.215, 0.09],
    [-0.21, 1.02, 0.31],
    [0.21, 1.02, 0.31],
  ])
  flap([
    [0.15, 1.215, -0.14],
    [-0.15, 1.215, -0.14],
    [0.17, 1.205, -0.3],
    [-0.17, 1.205, -0.3],
    [0.21, 1.03, -0.42],
    [-0.21, 1.03, -0.42],
  ])
  // Legs astride the barrel, boots in the stirrups, gilded spurs.
  for (const s of [-1, 1]) {
    const hip: Vec = [s * 0.085, 1.19, -0.01],
      knee: Vec = [s * 0.31, 1.035, 0.12],
      ankle: Vec = [s * 0.35, 0.82, 0.04]
    k.beam(hip, knee, 0.13, hose, 0.13, Skin.Plain)
    k.blob(knee[0], knee[1], knee[2], 0.062, 0.062, 0.062, hose)
    k.beam(knee, lerp(knee, ankle, 0.45), 0.098, hose, 0.098, Skin.Plain)
    k.beam(lerp(knee, ankle, 0.4), ankle, 0.112, Dark, 0.112, Skin.Plain)
    k.beam(lerp(knee, ankle, 0.38), lerp(knee, ankle, 0.46), 0.122, Oak, 0.122, Skin.Plain)
    k.blob(s * 0.355, 0.795, 0.1, 0.052, 0.047, 0.098, 0x6c351d, 0.72, 0.01, Skin.Plain, true)
    k.box(s * 0.355, 0.758, 0.1, 0.09, 0.02, 0.17, 0x34211b)
    k.beam([s * 0.355, 0.8, 0.0], [s * 0.36, 0.79, -0.07], 0.012, Gold, 0.012, Skin.Plain)
    k.blob(s * 0.36, 0.79, -0.075, 0.018, 0.018, 0.018, Gold)
  }
  // Right arm brings the lance fist forward, the left holds the reins.
  for (const [shoulder, elbow, hand] of arms) {
    k.beam(shoulder, elbow, 0.108, quilt, 0.112, Skin.Plain)
    k.blob(elbow[0], elbow[1], elbow[2], 0.052, 0.052, 0.052, quilt)
    k.beam(elbow, lerp(elbow, hand, 0.78), 0.096, quilt, 0.1, Skin.Plain)
    k.beam(lerp(elbow, hand, 0.62), lerp(elbow, hand, 0.84), 0.108, leather, 0.112, Skin.Plain)
    k.blob(hand[0], hand[1], hand[2], 0.054, 0.058, 0.056, leather)
  }
  const [, , rein] = arms[1]
  for (const s of [-1, 1]) k.beam(rein, [s * 0.1, 1.15, 0.28], 0.016, leather, 0.016, Skin.Plain)
  // Sword at the left hip, hilt forward.
  k.beam([-0.205, 1.17, 0.05], [-0.33, 0.86, -0.25], 0.045, deep, 0.03, Skin.Plain)
  k.beam([-0.33, 0.86, -0.25], [-0.338, 0.84, -0.27], 0.05, Gold, 0.036, Skin.Plain)
  k.beam([-0.255, 1.17, 0.047], [-0.155, 1.17, 0.053], 0.026, Gold, 0.026, Skin.Plain)
  k.beam([-0.205, 1.17, 0.05], [-0.19, 1.24, 0.08], 0.024, leather, 0.024, Skin.Plain)
  k.blob(-0.188, 1.25, 0.083, 0.022, 0.022, 0.022, Gold)
}
const arms: [Vec, Vec, Vec][] = [
  [[0.181, 1.441, -0.017], [0.255, 1.215, 0.02], LANCE_GRIP],
  [
    [-0.181, 1.441, -0.017],
    [-0.255, 1.22, 0.03],
    [-0.07, 1.2, 0.2],
  ],
]

function lance(k: Kit, side: number) {
  const c = banner(side)
  k.cylinder(0, -0.3, 0, 0.032, 0.03, 0.045, Gold, 6)
  k.cylinder(0, -0.26, 0, 0.028, 0.028, 0.19, Oak, 6, Skin.Wood)
  k.cylinder(0, -0.08, 0, 0.032, 0.032, 0.16, Dark, 6)
  // Vamplate guarding the fist.
  k.cylinder(0, 0.085, 0, 0.098, 0.097, 0.016, Gold, 10)
  k.cylinder(0, 0.1, 0, 0.095, 0.03, 0.12, steel, 10)
  // A spiral painted shaft, tapering towards the head.
  const bands = 8,
    from = 0.22,
    to = 1.7
  for (let i = 0; i < bands; i++) {
    const y = from + ((to - from) * i) / bands,
      h = (to - from) / bands
    const r0 = 0.03 - 0.013 * (i / bands),
      r1 = 0.03 - 0.013 * ((i + 1) / bands)
    k.cylinder(0, y, 0, r0, r1, h, i % 2 ? Cream : c, 6, Skin.Plain, 0.9, false)
  }
  k.cylinder(0, to - 0.01, 0, 0.022, 0.022, 0.03, Gold, 6)
  k.cylinder(0, to + 0.02, 0, 0.026, 0, 0.17, steel, 4)
  // Swallow-tailed pennon streaming back, rippled.
  const w = (z: number) => 0.018 * Math.sin(z * 22)
  const p = (y: number, z: number): Vec => [w(z), y, z]
  k.face([p(1.62, -0.02), p(1.62, -0.17), p(1.555, -0.17), p(1.555, -0.02)], c, Skin.Fabric)
  k.face([p(1.62, -0.17), p(1.62, -0.33), p(1.555, -0.24), p(1.555, -0.17)], c, Skin.Fabric)
  k.face([p(1.555, -0.02), p(1.555, -0.17), p(1.49, -0.17), p(1.49, -0.02)], c, Skin.Fabric)
  k.face([p(1.555, -0.17), p(1.555, -0.24), p(1.49, -0.33), p(1.49, -0.17)], c, Skin.Fabric)
  k.quad(p(1.625, -0.02), p(1.625, -0.33), p(1.608, -0.31), p(1.608, -0.02), Gold)
}

/** Heater shield on the left forearm, angled to cover flank and thigh. */
function shield(k: Kit, side: number) {
  const c = banner(side)
  const n: Vec = [-0.866, 0, 0.5],
    u: Vec = [0.5, 0, 0.866],
    v: Vec = [0, 1, 0]
  const map = plane([-0.292, 1.25, 0.1], u, v, n, 1)
  const outline = (s: number, l: number) =>
    (
      [
        [-0.17, 0.21],
        [0.17, 0.21],
        [0.17, 0.03],
        [0.125, -0.13],
        [0, -0.29],
        [-0.125, -0.13],
        [-0.17, 0.03],
      ] as const
    ).map(([a, b]) => map(a * s, b * s, l))
  poly(k, outline(1.07, -0.026), Oak)
  poly(k, outline(1.07, -0.014), Gold)
  poly(k, outline(1, 0), c)
  charge(k, side, plane(map(0, 0.02, 0.006), u, v, n, 0.25), c)
  k.beam(map(-0.13, 0.13, -0.03), [-0.15, 1.44, -0.03], 0.02, leather, 0.012, Skin.Plain)
}

/** Hauberk sleeves, coif shawl and chausses, worn over the rider's baseline. */
function mail(k: Kit) {
  k.at(
    0,
    0.755,
    -0.03,
    0,
    () => {
      k.cylinder(0, 0.578, 0, 0.214, 0.128, 0.13, ring, 9, Skin.Stone)
      k.cylinder(0, 0.69, -0.008, 0.136, 0.146, 0.13, tint(ring, 0.92), 9, Skin.Stone)
    },
    1.088
  )
  for (const [shoulder, elbow, hand] of arms) {
    k.beam(shoulder, elbow, 0.126, ring, 0.13, Skin.Stone)
    k.beam(elbow, lerp(elbow, hand, 0.64), 0.112, tint(ring, 0.92), 0.116, Skin.Stone)
  }
  for (const s of [-1, 1]) {
    const hip: Vec = [s * 0.085, 1.19, -0.01],
      knee: Vec = [s * 0.31, 1.035, 0.12],
      ankle: Vec = [s * 0.35, 0.82, 0.04]
    k.beam(lerp(hip, knee, 0.3), knee, 0.148, ring, 0.148, Skin.Stone)
    k.beam(knee, lerp(knee, ankle, 0.42), 0.116, tint(ring, 0.92), 0.116, Skin.Stone)
  }
}

export function cavalry(side: number) {
  const parts = {
    horse: new Kit(),
    neck: new Kit(),
    haunch: new Kit(),
    leg: new Kit(),
    tail: new Kit(),
    rider: new Kit(),
    lance: new Kit(),
    shield: new Kit(),
    mail: new Kit(),
  }
  const hue = coats[side ? 1 : 0],
    s = side ? 1 : 0
  horse(parts.horse, s)
  neck(parts.neck, s)
  rider(parts.rider, s)
  lance(parts.lance, s)
  shield(parts.shield, s)
  mail(parts.mail)
  const { haunch, leg, tail } = parts
  haunch.blob(0, -0.074, 0, 0.102, 0.164, 0.112, hue.coat, 0.76, 0.012)
  haunch.beam([0, -0.031, 0], [0, -0.301, 0], 0.118, hue.coat, 0.124, Skin.Plain)
  haunch.blob(0, -0.301, 0, 0.073, 0.085, 0.081, hue.shade)
  leg.beam([0, 0, 0], [0, -0.266, 0.009], 0.066, hue.shank, 0.073, Skin.Plain)
  leg.beam([0, -0.183, 0], [0, -0.27, 0.024], 0.076, 0xeee6d4, 0.076, Skin.Plain)
  leg.box(0, -0.283, 0.034, 0.101, 0.082, 0.141, Ink)
  tail.beam([0, 0, 0], [0, -0.35, -0.118], 0.103, hue.mane, 0.092, Skin.Plain)
  tail.beam([0, -0.3, -0.094], [0, -0.64, -0.07], 0.082, tint(hue.mane, 1.12), 0.07, Skin.Plain)
  tail.beam([0, -0.06, -0.02], [0, -0.13, -0.044], 0.118, banner(s), 0.108, Skin.Plain)
  tail.beam([0, -0.13, -0.044], [0, -0.146, -0.049], 0.122, Gold, 0.112, Skin.Plain)
  return parts
}
