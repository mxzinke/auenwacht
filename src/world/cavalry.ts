// A caparisoned destrier and its knight. All parts face +Z and stand on y=0.
// Under the caparison the warhorse shares its form and gait with the wagon team.
import { steed } from './horse'
import { Kit, type Vec } from './kit'
import { Cream, Dark, Gold, Oak, tint } from './palette'
import { Skin } from './materials'
import { tau } from './random'
import { arms as sign, garment, visage, neckHeight, tailor } from './figures'
import { heralds } from './liveries'

/** The rider's right fist in horse space. Emit the lance here. */
export const LANCE_GRIP: [number, number, number] = [0.3, 1.245, 0.215]

const steel = 0xc5cacf,
  leather = 0x4f2c1b,
  saddle = 0x6a3a22,
  quilt = 0xc2a57a,
  hose = 0x5a4130,
  ring = 0x8a8c92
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
  const c = heralds[side].coat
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
    if (side < 2) charge(k, side, plane(p, [0, 0, -s], [0, 1, 0], [s, 0, 0], 0.17), c)
    else
      k.at(p[0], p[1], p[2], (s * Math.PI) / 2, () =>
        sign(k, side, 0, 0, 0.15, heralds[side].trim === 0x18181d ? 0xd2d6d8 : heralds[side].trim)
      )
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

function rider(k: Kit, legs: Kit, side: number, portrait: boolean) {
  const c = heralds[side].coat
  const deep = tint(c, 0.72)
  // A static pose for the inventory painting. In the battle the rider
  // uses the same articulated shoulders, arms, helmets and faces as on foot.
  if (portrait)
    k.at(
      0,
      0.69,
      -0.03,
      0,
      () => {
        garment(k, 'guard', c, side * 3, k, side)
        k.at(0, neckHeight, 0.005, 0, () => visage(k, 'guard', c, side * 3))
        for (const d of [-1, 1]) {
          k.blob(d * 0.154, 0.691, 0, 0.071, 0.071, 0.076, steel, 0.74, 0.01, Skin.Plain, true)
          k.blob(d * 0.166, 0.677, 0.072, 0.017, 0.017, 0.012, Gold)
        }
      },
      1.088
    )
  // The split back hem flows around the cantle in overlapping folds.
  function flap(d: number) {
    const seam = (i: number, j: number): Vec => {
      const u = i / 12 - 0.5,
        t = j / 7,
        fold = Math.cos(i * 2.365 + t) * 0.012 * t
      const x = u * (0.285 + 0.133 * t)
      const z = d * (0.084 + 0.26 * t + 0.049 * Math.sin(Math.PI * t) - 0.045 * u * u)
      const y = 1.208 - 0.162 * t * t - 0.069 * t - 0.244 * u * u + fold
      return [x, y, z]
    }
    for (let i = 0; i < 12; i++) {
      for (let j = 0; j < 7; j++) {
        const hue = j === 6 ? Gold : j === 5 ? deep : c
        k.quad(
          seam(i, j),
          seam(i + 1, j),
          seam(i + 1, j + 1),
          seam(i, j + 1),
          tint(hue, 0.966 + 0.066 * Math.sin(i * 2.31)),
          Skin.Fabric
        )
      }
    }
  }
  flap(1)
  flap(-1)
  // Legs astride the barrel, boots in the stirrups, gilded spurs. The legs
  // are their own part: a skinned rider brings his own.
  for (const s of [-1, 1]) {
    const hip: Vec = [s * 0.085, 1.19, -0.01],
      knee: Vec = [s * 0.31, 1.035, 0.12],
      ankle: Vec = [s * 0.35, 0.82, 0.04]
    legs.tube(hip, knee, 0.068, 0.059, hose, Skin.Plain)
    legs.blob(knee[0], knee[1], knee[2], 0.062, 0.062, 0.062, hose)
    legs.tube(knee, lerp(knee, ankle, 0.45), 0.049, 0.055, hose, Skin.Plain)
    legs.tube(lerp(knee, ankle, 0.4), ankle, 0.057, 0.042, Dark, Skin.Plain)
    legs.tube(lerp(knee, ankle, 0.38), lerp(knee, ankle, 0.46), 0.065, 0.063, Oak, Skin.Plain)
    legs.blob(s * 0.355, 0.795, 0.1, 0.052, 0.047, 0.098, 0x6c351d, 0.72, 0.01, Skin.Plain, true)
    k.box(s * 0.355, 0.758, 0.1, 0.09, 0.02, 0.17, 0x34211b)
    legs.beam([s * 0.355, 0.8, 0.0], [s * 0.36, 0.79, -0.07], 0.012, Gold, 0.012, Skin.Plain)
    legs.blob(s * 0.36, 0.79, -0.075, 0.018, 0.018, 0.018, Gold)
  }
  // Right arm brings the lance fist forward, the left holds the reins.
  if (portrait)
    for (const [shoulder, elbow, hand] of arms) {
      k.tube(shoulder, elbow, 0.064, 0.043, quilt, Skin.Plain)
      k.blob(elbow[0], elbow[1], elbow[2], 0.052, 0.052, 0.052, quilt)
      k.tube(elbow, lerp(elbow, hand, 0.86), 0.045, 0.036, quilt, Skin.Plain)
      k.tube(lerp(elbow, hand, 0.44), lerp(elbow, hand, 0.872), 0.047, 0.042, leather, Skin.Plain)
      k.blob(hand[0], hand[1], hand[2], 0.045, 0.048, 0.043, leather, 0.71, 0.01, Skin.Plain, true)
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
  const c = heralds[side].coat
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
  const c = heralds[side].field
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
  if (side < 2) charge(k, side, plane(map(0, 0.02, 0.006), u, v, n, 0.25), c)
  else k.at(...map(0, 0.02, 0.006), Math.atan2(n[0], n[2]), () => sign(k, side, 0, 0, 0.27, heralds[side].charge))
  k.beam(map(-0.13, 0.13, -0.03), [-0.15, 1.44, -0.03], 0.02, leather, 0.012, Skin.Plain)
}

/** Hauberk sleeves, coif shawl and chausses, worn over the rider's baseline. */
function mail(k: Kit, portrait: boolean) {
  if (portrait)
    k.at(0, 1.42, -0.03, 0, () =>
      tailor(
        k,
        [
          [-0.067, 0.153, 0.127],
          [-0.026, 0.174, 0.123],
          [0.036, 0.143, 0.11],
          [0.107, 0.086, 0.084],
        ],
        ring,
        14,
        Skin.Stone
      )
    )
  if (portrait)
    for (const [shoulder, elbow, hand] of arms) {
      k.tube(shoulder, elbow, 0.068, 0.057, ring, Skin.Stone)
      k.tube(elbow, lerp(elbow, hand, 0.54), 0.056, 0.05, tint(ring, 0.92), Skin.Stone)
    }
  for (const s of [-1, 1]) {
    const hip: Vec = [s * 0.085, 1.19, -0.01],
      knee: Vec = [s * 0.31, 1.035, 0.12],
      ankle: Vec = [s * 0.35, 0.82, 0.04]
    k.tube(lerp(hip, knee, 0.3), knee, 0.071, 0.068, ring, Skin.Stone)
    k.tube(knee, lerp(knee, ankle, 0.42), 0.059, 0.063, tint(ring, 0.92), Skin.Stone)
  }
}

export function cavalry(side: number, portrait = false) {
  const parts = {
    ...steed(side < 2 ? side : 1, heralds[side].coat),
    rider: new Kit(),
    legs: new Kit(),
    lance: new Kit(),
    shield: new Kit(),
    mail: new Kit(),
  }
  const s = side
  horse(parts.horse, s)
  rider(parts.rider, parts.legs, s, portrait)
  lance(parts.lance, s)
  shield(parts.shield, s)
  mail(parts.mail, portrait)
  return parts
}
