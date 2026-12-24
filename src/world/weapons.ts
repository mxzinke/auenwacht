// Arms of the new companies, the stone gun and its crew's tools, the camp
// of a feuding host and the pitch cauldron. Hand-held pieces have their
// grip at the origin, so a fist emitted at the same point closes round it.
import { Kit, type Vec } from './kit'
import { Cream, Dark, Gold, Metal, Oak, Stone, Wood, tint } from './palette'
import { Skin } from './materials'
import { tau } from './random'
import { wheel } from './details'
import { heralds } from './liveries'

const steel = 0xb9c2c7,
  // the older arms of the two houses: grey iron, gilt and dark leather
  blade = 0x9ca9af,
  silver = 0xd4ddda,
  goldleaf = 0xffce6e,
  leather = 0x59311d,
  bright = 0xdfe5e6,
  iron = 0x55585b,
  hide = 0x5b3420,
  hemp = 0xc9a66b,
  canvas = 0xe9dcbd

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
    k.blob(...p(i, 0.958, 0.028), 0.004, 0.004, 0.004, goldleaf, 0.79, 0.011, Skin.Plain, true)
  }
  k.beam([0, 0.086, -0.013], [0, -0.083, -0.013], 0.023, leather, 0.027, Skin.Plain)
  arms(k, side, 0.021, 0.039, 0.152, charge)
  return k
}

export function pike(side: number) {
  const k = new Kit()
  k.cylinder(0, -0.541, 0, 0.014, 0.011, 1.481, Wood, 8, Skin.Wood)
  k.cylinder(0, -0.555, 0, 0.008, 0.019, 0.062, Metal, 8)
  k.cylinder(0, -0.085, 0, 0.017, 0.017, 0.144, leather, 8)
  k.cylinder(0, 0.84, 0, 0.018, 0.02, 0.13, blade, 8)
  for (const y of [-0.087, 0.052, 0.831, 0.911]) k.cylinder(0, y, 0, 0.021, 0.021, 0.013, Gold, 8)
  for (const a of [-1, 1])
    for (const b of [-1, 1]) {
      k.quad(
        [0, 0.916, 0.014 * a],
        [b * 0.04, 0.965, 0],
        [0, 1.148, 0],
        [0, 0.977, 0.014 * a],
        a * b === 1 ? silver : blade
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
/** The longbow; without its string when the string is drawn separately. */
export function longbow(strung = true) {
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
    if (strung) k.beam([0, s * 0.439, -0.165], [0, 0, -0.165], 0.004, Cream, 0.004, Skin.Plain)
    k.cylinder(0, 0.06 * s, 0, 0.018, 0.018, 0.015, Gold, 7)
  }
  k.cylinder(0, -0.055, 0, 0.017, 0.016, 0.118, leather, 8)
  return k
}

/** Where the string of the longbow meets the tips, and its middle when braced. */
export const bowTips: [Vec, Vec] = [
  [0, 0.439, -0.165],
  [0, -0.439, -0.165],
]
/** An arrow of a yard, the point along +z: nocked, or stuck in a shield. */
export function shaft() {
  const k = new Kit()
  k.tube([0, 0, -0.2], [0, 0, 0.2], 0.0065, 0.006, Oak, Skin.Wood, 4, false)
  k.tube([0, 0, 0.2], [0, 0, 0.245], 0.011, 0, Metal, Skin.Plain, 4, false)
  for (const a of [0, 2.1, 4.2])
    k.tri([0, 0, -0.195], [Math.sin(a) * 0.024, Math.cos(a) * 0.024, -0.175], [0, 0, -0.11], Cream)
  return k
}
/** The sword; `gory` with blood run down the blade from the point. */
export function sword(gory = false) {
  const k = new Kit()
  k.cylinder(0, -0.06, 0, 0.016, 0.016, 0.115, hide, 7)
  k.blob(0, -0.075, 0, 0.026, 0.024, 0.026, Gold)
  k.box(0, 0.064, 0, 0.17, 0.022, 0.03, steel)
  for (const s of [-1, 1]) k.blob(s * 0.088, 0.064, 0, 0.014, 0.014, 0.014, Gold)
  // A broad fuller catches a thin line of light along the blade.
  k.face(
    [
      [-0.024, 0.075, 0],
      [0.024, 0.075, 0],
      [0.016, 0.54, 0],
      [0, 0.61, 0],
      [-0.016, 0.54, 0],
    ],
    steel,
    Skin.Plain,
    [
      [0, 0],
      [1, 0],
      [1, 1],
      [0.5, 1],
      [0, 1],
    ]
  )
  for (const s of [-1, 1]) {
    k.quad([-0.024, 0.075, 0], [0, 0.075, s * 0.008], [0, 0.6, s * 0.003], [-0.016, 0.54, 0], s > 0 ? bright : steel)
    k.quad([0, 0.075, s * 0.008], [0.024, 0.075, 0], [0.016, 0.54, 0], [0, 0.6, s * 0.003], s > 0 ? steel : bright)
  }
  if (gory)
    for (const z of [-1, 1])
      k.face(
        [
          [-0.017 * z, 0.3, 0.0035 * z],
          [0.012 * z, 0.36, 0.0035 * z],
          [0.016 * z, 0.54, 0.0035 * z],
          [0, 0.612, 0.0035 * z],
          [-0.016 * z, 0.5, 0.0035 * z],
        ],
        0x5a0806,
        Skin.Plain
      )
  return k
}
export function buckler() {
  const k = new Kit()
  k.at(0, 0, 0, 0, () => {
    for (let i = 0; i < 14; i++) {
      const a = (i * tau) / 14,
        b = ((i + 1) * tau) / 14
      const p = (r: number, t: number, z: number): Vec => [Math.sin(t) * r, Math.cos(t) * r, z]
      k.quad(p(0.13, a, 0), p(0.13, b, 0), p(0.11, b, 0.022), p(0.11, a, 0.022), tint(steel, 0.8))
      k.quad(p(0.11, a, 0.022), p(0.11, b, 0.022), p(0.045, b, 0.038), p(0.045, a, 0.038), steel)
      k.tri(p(0.045, a, 0.038), p(0.045, b, 0.038), [0, 0, 0.07], bright)
      k.tri(p(0.13, b, -0.004), p(0.13, a, -0.004), [0, 0, -0.01], Oak)
    }
    for (let i = 0; i < 8; i++) {
      const a = (i * tau) / 8
      k.blob(Math.sin(a) * 0.12, Math.cos(a) * 0.12, 0.014, 0.008, 0.008, 0.008, Gold)
    }
  })
  return k
}
export function halberd(l: number) {
  const k = new Kit()
  const { coat } = heralds[l]
  // drawn long, then brought to the length of a man and a half
  k.at(
    0,
    0,
    0,
    0,
    () => {
      k.cylinder(0, -0.78, 0, 0.015, 0.013, 1.76, Wood, 7, Skin.Wood)
      k.cylinder(0, -0.8, 0, 0.01, 0.017, 0.05, Metal, 6)
      for (const y of [-0.05, -0.45]) k.cylinder(0, y, 0, 0.018, 0.018, 0.1, hide, 7)
      // Langets riveted down the shaft keep the head from being cut off.
      for (const s of [-1, 1]) k.box(s * 0.016, 0.86, 0, 0.006, 0.26, 0.012, iron)
      k.cylinder(0, 0.97, 0, 0.02, 0.018, 0.04, iron, 7)
      k.cylinder(0, 1.0, 0, 0.012, 0.0, 0.3, steel, 4)
      // The axe blade, broad and bearded, the beak behind it.
      const blade: Vec[] = [
        [0, 0.94, 0.012],
        [0, 1.13, 0.012],
        [0, 1.17, 0.2],
        [0, 1.08, 0.23],
        [0, 0.96, 0.22],
        [0, 0.88, 0.17],
        [0, 0.91, 0.05],
      ]
      for (const s of [-1, 1]) {
        const f = blade.map(([, y, z]): Vec => [s * 0.007 * (1 - z * 3), y, z])
        k.face(s > 0 ? f : [...f].reverse(), s > 0 ? steel : tint(steel, 0.86), Skin.Plain)
      }
      k.beam([0, 1.17, 0.2], [0, 0.88, 0.17], 0.01, bright, 0.018, Skin.Plain)
      k.face(
        [
          [0, 1.07, -0.012],
          [0, 1.03, -0.16],
          [0, 0.99, -0.012],
        ],
        tint(steel, 0.9)
      )
      k.face(
        [
          [0, 0.99, -0.012],
          [0, 1.03, -0.16],
          [0, 1.07, -0.012],
        ],
        tint(steel, 0.9)
      )
      for (let j = 0; j < 4; j++) {
        const a = (j * tau) / 4
        k.beam(
          [0, 0.9, 0],
          [0.06 * Math.sin(a), 0.76, 0.06 * Math.cos(a)],
          0.018,
          j % 2 ? coat : heralds[l].trim,
          0.01,
          Skin.Fabric
        )
      }
    },
    0.72
  )
  return k
}
/** The stock points forwards along +Z, the trigger hand at the origin.
 * The string is a separate part. Its ends are `prodTips`. */
export const prodTips: [Vec, Vec] = [
  [0.215, 0.025, 0.272],
  [-0.215, 0.025, 0.272],
]
export const nut: Vec = [0, 0.04, 0.075]
export function crossbow() {
  const k = new Kit()
  k.beam([0, 0.008, -0.13], [0, 0.025, 0.36], 0.034, Oak, 0.042, Skin.Wood)
  k.beam([0, -0.006, -0.13], [0, -0.02, 0.02], 0.04, Wood, 0.06, Skin.Wood)
  k.box(0, 0.045, 0.075, 0.026, 0.018, 0.034, bright)
  k.beam([0, -0.015, 0.03], [0, -0.11, -0.02], 0.01, iron, 0.009, Skin.Plain)
  // A steel prod, slightly recurved, lashed in front with cord.
  for (const s of [-1, 1]) {
    const bow: Vec[] = [
      [0, 0.025, 0.325],
      [s * 0.075, 0.025, 0.322],
      [s * 0.15, 0.025, 0.305],
      [s * 0.215, 0.025, 0.272],
    ]
    for (let i = 1; i < bow.length; i++) k.beam(bow[i - 1], bow[i], 0.024 - i * 0.004, steel, 0.017, Skin.Plain)
    k.blob(s * 0.215, 0.025, 0.272, 0.01, 0.01, 0.01, Gold)
  }
  k.box(0, 0.025, 0.325, 0.05, 0.05, 0.042, hemp)
  // The stirrup for the foot when spanning.
  for (const s of [-1, 1]) k.beam([s * 0.04, 0.025, 0.35], [s * 0.05, 0.025, 0.44], 0.012, iron, 0.012, Skin.Plain)
  k.beam([0.05, 0.025, 0.44], [-0.05, 0.025, 0.44], 0.012, iron, 0.012, Skin.Plain)
  return k
}
/** One metre of cord along -Y, stretched by `Part.joint`. */
export function cord() {
  const k = new Kit()
  k.tube([0, 0, 0], [0, -1, 0], 0.005, 0.005, 0xe6d6ae, Skin.Plain, 3, false)
  return k
}
export function pavise(l: number) {
  const k = new Kit()
  const { field, charge, trim } = heralds[l]
  const w = 0.19,
    h = 0.66
  const p = (x: number, y: number, d = 0): Vec => [x, y, d + 0.03 * (1 - Math.abs(x) / w)]
  for (const s of [-1, 1]) {
    k.quad(p(0, 0), p(s * w, 0.015), p(s * w, h - 0.03), p(0, h), field, Skin.Board)
    k.quad(p(s * w, 0.015, -0.025), p(0, 0, -0.025), p(0, h, -0.025), p(s * w, h - 0.03, -0.025), Wood, Skin.Wood)
    k.quad(p(s * w, 0.015), p(s * w, h - 0.03), p(s * w, h - 0.03, -0.025), p(s * w, 0.015, -0.025), Dark)
    k.beam(p(s * w, 0.02, 0.004), p(s * w, h - 0.035, 0.004), 0.018, trim, 0.008, Skin.Plain)
  }
  k.beam(p(-w, h - 0.03, 0.004), p(w, h - 0.03, 0.004), 0.018, trim, 0.008, Skin.Plain)
  k.beam(p(-w, 0.015, 0.004), p(w, 0.015, 0.004), 0.018, trim, 0.008, Skin.Plain)
  k.beam([0, 0.01, 0.034], [0, h - 0.01, 0.034], 0.04, tint(field, 0.85), 0.012, Skin.Plain)
  arms(k, l, 0.39, 0.042, 0.15, charge)
  k.beam([-0.12, 0.5, -0.03], [0.12, 0.2, -0.03], 0.02, hide, 0.008, Skin.Plain)
  return k
}
export function bolt() {
  const k = new Kit()
  k.box(0, 0, 0, 0.026, 0.026, 0.4, Oak)
  k.box(0, 0, 0.21, 0.038, 0.038, 0.05, Metal)
  for (const s of [-1, 1]) k.box(s * 0.024, 0, -0.16, 0.022, 0.006, 0.08, Cream)
  k.box(0, 0.024, -0.16, 0.006, 0.022, 0.08, Cream)
  return k
}
export function ball() {
  const k = new Kit()
  k.blob(0, 0, 0, 0.07, 0.07, 0.07, 0x9c968c, 0.6, 0.08, Skin.Rock, true)
  return k
}

/** A hooped wrought-iron bombard bedded in a timber trough on a low truck.
 * The muzzle points along +Z. The wheels are a separate part. */
export function bombard(l: number) {
  const k = new Kit(),
    { coat, trim } = heralds[l]
  const y = 0.36
  k.at(0, y, 0, 0, () => {
    const tube = (z0: number, z1: number, r: number, c: number, n = 14) =>
      k.tube([0, 0, z0], [0, 0, z1], r, r, c, Skin.Stone, n)
    tube(-0.55, -0.2, 0.105, 0x4d5154)
    tube(-0.2, 0.52, 0.165, 0x5b5f62, 16)
    for (let i = 0; i < 9; i++) {
      const z = -0.5 + i * 0.12 + (i > 2 ? 0.04 : 0)
      tube(z, z + 0.035, (i > 2 ? 0.165 : 0.105) + 0.014, 0x3d4043, 16)
    }
    tube(0.5, 0.56, 0.19, 0x3a3d40, 16)
    k.at(0, 0, 0.562, 0, () => {
      for (let i = 0; i < 14; i++) {
        const a = (i * tau) / 14,
          b = ((i + 1) * tau) / 14
        k.tri(
          [Math.sin(a) * 0.13, Math.cos(a) * 0.13, 0],
          [Math.sin(b) * 0.13, Math.cos(b) * 0.13, 0],
          [0, 0, -0.01],
          0x141414
        )
        k.quad(
          [Math.sin(a) * 0.19, Math.cos(a) * 0.19, 0],
          [Math.sin(b) * 0.19, Math.cos(b) * 0.19, 0],
          [Math.sin(b) * 0.13, Math.cos(b) * 0.13, 0],
          [Math.sin(a) * 0.13, Math.cos(a) * 0.13, 0],
          0x46494c
        )
      }
    })
    k.box(0, 0.11, -0.42, 0.04, 0.02, 0.04, 0x2a2a2a)
    k.blob(0, 0, -0.57, 0.07, 0.07, 0.05, iron)
  })
  // The bed and the cheeks of the trough, with rope lashings over the gun.
  k.box(0, 0.17, 0.02, 0.46, 0.1, 1.28, Oak, Skin.Wood)
  for (const s of [-1, 1]) {
    k.box(s * 0.2, 0.3, 0.02, 0.07, 0.2, 1.16, Wood, Skin.Wood)
    k.box(s * 0.25, 0.12, 0.02, 0.06, 0.1, 1.34, Dark, Skin.Wood)
  }
  for (const z of [-0.35, 0.05, 0.38]) {
    for (let i = 0; i < 6; i++) {
      const a = -Math.PI / 2 + (i * Math.PI) / 5,
        b = -Math.PI / 2 + ((i + 1) * Math.PI) / 5
      const r = z < -0.2 ? 0.125 : 0.18
      k.beam(
        [Math.sin(a) * r * 1.08, y + Math.cos(a) * r * 1.02, z],
        [Math.sin(b) * r * 1.08, y + Math.cos(b) * r * 1.02, z],
        0.024,
        hemp,
        0.024,
        Skin.Plain
      )
    }
  }
  k.box(0, 0.23, -0.6, 0.3, 0.08, 0.14, Oak, Skin.Wood)
  for (const s of [-1, 1]) k.beam([s * 0.17, 0.2, -0.6], [s * 0.2, 0.44, -0.94], 0.05, Wood, 0.05)
  k.beam([-0.27, 0.44, -0.94], [0.27, 0.44, -0.94], 0.045, Oak, 0.045)
  // A pennon in the colours of the lord on a short staff at the back.
  k.cylinder(-0.22, 0.38, -0.55, 0.012, 0.01, 0.62, Wood, 6)
  for (let j = 0; j < 4; j++) {
    const p = (i: number, h: number): Vec => [-0.22, 0.96 - h, -0.55 - i * 0.055 + 0.01 * Math.sin(i * 2)]
    k.quad(
      p(j, 0),
      p(j, 0.11 * (1 - j / 5)),
      p(j + 1, 0.11 * (1 - (j + 1) / 5)),
      p(j + 1, 0),
      j === 1 ? trim : coat,
      Skin.Fabric
    )
  }
  // A basket of balls and a powder keg ride on the back of the bed.
  k.cylinder(0.1, 0.22, -0.82, 0.08, 0.09, 0.1, 0x9a6b3d, 8, Skin.Straw)
  for (const x of [0.07, 0.13]) k.blob(x, 0.34, -0.82, 0.05, 0.05, 0.05, Stone, 0.6, 0.08, Skin.Rock)
  k.cylinder(-0.13, 0.22, -0.8, 0.065, 0.065, 0.13, Oak, 8)
  for (const h of [0.24, 0.33]) k.cylinder(-0.13, h, -0.8, 0.07, 0.07, 0.015, iron, 8)
  return k
}
export function truck() {
  const k = new Kit()
  wheel(k, 0, 0, 0, 0.13, 6, 1, Math.PI / 2)
  return k
}
export function rammer() {
  const k = new Kit()
  k.cylinder(0, -0.5, 0, 0.013, 0.013, 1.25, Wood, 6, Skin.Wood)
  k.cylinder(0, 0.75, 0, 0.06, 0.06, 0.12, 0x7a5a3c, 9)
  k.cylinder(0, 0.87, 0, 0.055, 0.03, 0.02, Dark, 9)
  return k
}
export function linstock() {
  const k = new Kit()
  k.cylinder(0, -0.55, 0, 0.012, 0.012, 1.1, Wood, 6, Skin.Wood)
  k.cylinder(0, -0.56, 0, 0.008, 0.014, 0.04, Metal, 6)
  k.beam([0, 0.55, 0], [0.05, 0.64, 0], 0.012, iron, 0.012, Skin.Plain)
  k.beam([0, 0.55, 0], [-0.05, 0.64, 0], 0.012, iron, 0.012, Skin.Plain)
  k.tube([0.05, 0.64, 0], [-0.03, 0.66, 0.02], 0.009, 0.009, 0x7b6a4b, Skin.Plain, 4)
  k.tube([0.05, 0.64, 0], [0.04, 0.52, 0.01], 0.009, 0.009, 0x7b6a4b, Skin.Plain, 4)
  k.blob(-0.03, 0.66, 0.02, 0.013, 0.013, 0.013, 0xff9a3a)
  return k
}

/** Back standard of a company that has seen battles, one pennant for a
 * proven company and a second for a veteran one. */
export function pennants(l: number, n: number) {
  const k = new Kit(),
    { coat, trim } = heralds[l]
  k.cylinder(0, 0, 0, 0.01, 0.008, 0.66, Wood, 6)
  k.blob(0, 0.67, 0, 0.016, 0.02, 0.016, Gold)
  for (let p = 0; p < n; p++)
    for (let j = 0; j < 4; j++) {
      const y = 0.63 - p * 0.14
      const q = (i: number, h: number): Vec => [0.008 * Math.sin(i * 2.1), y - h, -i * 0.06]
      k.quad(
        q(j, 0),
        q(j, 0.08 * (1 - j / 5)),
        q(j + 1, 0.08 * (1 - (j + 1) / 5)),
        q(j + 1, 0),
        (j + p) % 2 ? trim : coat,
        Skin.Fabric
      )
    }
  return k
}
/** A small banner on the back of a lord's man, so his host is known
 * from afar: the field, the sign, a fringe in the second colour. */
export function flag(l: number) {
  const k = new Kit(),
    { field, charge, trim, ragged } = heralds[l]
  k.cylinder(0, 0, 0, 0.011, 0.009, 0.92, Wood, 6)
  k.blob(0, 0.93, 0, 0.018, 0.022, 0.018, Gold)
  k.beam([0, 0.88, 0], [0, 0.88, -0.3], 0.012, Wood, 0.012)
  const h = 0.26
  for (let i = 0; i < 4; i++) {
    const z0 = -i * 0.075,
      z1 = -(i + 1) * 0.075
    const w = (z: number) => 0.012 * Math.sin(z * 26)
    const low = (z: number) => (ragged ? h - 0.05 * Math.abs(Math.sin(z * 41)) : h)
    for (const s of [-1, 1])
      k.quad(
        [w(z0) + s * 0.002, 0.875, z0],
        [w(z1) + s * 0.002, 0.875, z1],
        [w(z1) + s * 0.002, 0.875 - low(z1), z1],
        [w(z0) + s * 0.002, 0.875 - low(z0), z0],
        tint(field, s > 0 ? 1 : 0.82),
        Skin.Fabric
      )
  }
  for (const s of [-1, 1]) k.at(s * 0.016, 0.745, -0.15, (s * Math.PI) / 2, () => arms(k, l, 0, 0, 0.16, charge))
  if (!ragged) for (let i = 0; i < 6; i++) k.box(0, 0.875 - h - 0.012, -0.025 - i * 0.05, 0.008, 0.024, 0.02, trim)
  return k
}
/** Marks of the drill ground on a captain: a crest feather for the fast
 * march, a sash for the weapon masters, a gilt gorget for the shield wall.
 * The feather sits on the head (headwear.ts), the others on the body. */
export function badges() {
  const pace = new Kit(),
    blade = new Kit(),
    wall = new Kit()
  for (let i = 0; i < 4; i++) {
    const a = i / 4,
      b = (i + 1) / 4
    const p = (t: number): Vec => [0.008, 0.112 + 0.075 * Math.sin(t * 2.2), -0.012 - 0.1 * t]
    pace.beam(p(a), p(b), 0.022 - i * 0.004, i % 2 ? 0xf3eee0 : 0xffffff, 0.004, Skin.Plain)
  }
  blade.beam([-0.12, 0.72, 0.07], [0.12, 0.47, 0.11], 0.04, 0xb22c28, 0.012, Skin.Fabric)
  blade.beam([-0.12, 0.72, -0.07], [0.12, 0.47, -0.11], 0.04, 0xb22c28, 0.012, Skin.Fabric)
  blade.blob(0.12, 0.47, 0.11, 0.02, 0.03, 0.012, Gold)
  wall.cylinder(0, 0.7, 0.0, 0.15, 0.08, 0.06, Gold, 14)
  return { pace, blade, wall }
}

/** Ridge tent in striped canvas, guyed and pegged. */
export function tent(l: number) {
  const k = new Kit(),
    { coat } = heralds[l]
  const w = 0.95,
    h = 1.05,
    d = 1.6
  for (const s of [-1, 1])
    for (let i = 0; i < 6; i++) {
      const z0 = -d / 2 + (i * d) / 6,
        z1 = -d / 2 + ((i + 1) * d) / 6
      k.quad([s * w, 0.02, z0], [0, h, z0], [0, h, z1], [s * w, 0.02, z1], i % 2 ? canvas : coat, Skin.Fabric)
      k.quad(
        [0, h, z0],
        [s * w, 0.02, z0],
        [s * w, 0.02, z1],
        [0, h, z1],
        tint(i % 2 ? canvas : coat, 0.6),
        Skin.Fabric
      )
    }
  for (const e of [-1, 1]) {
    k.tri([-w, 0.02, (e * d) / 2], [0, h, (e * d) / 2], [w, 0.02, (e * d) / 2], tint(canvas, 0.94), Skin.Fabric)
    k.cylinder(0, 0, (e * d) / 2 + 0.02 * e, 0.025, 0.022, h + 0.12, Wood, 6)
    for (const s of [-1, 1]) {
      k.tube([0, h, (e * d) / 2], [s * 0.4, 0, (e * d) / 2 + e * 0.75], 0.006, 0.006, hemp, Skin.Plain, 3)
      k.beam([s * 0.4, 0.07, (e * d) / 2 + e * 0.75], [s * 0.4, -0.03, (e * d) / 2 + e * 0.75], 0.025, Wood, 0.025)
    }
  }
  k.tri([-0.2, 0.02, d / 2 + 0.005], [0, 0.6, d / 2 + 0.005], [0.2, 0.02, d / 2 + 0.005], 0x2b2018, Skin.Fabric)
  k.beam([0, h + 0.005, -d / 2], [0, h + 0.005, d / 2], 0.04, tint(coat, 0.8), 0.03, Skin.Fabric)
  return k
}
/** The lord's round pavilion with a scalloped valance. */
export function pavilion(l: number) {
  const k = new Kit(),
    { coat, trim } = heralds[l]
  const r = 1.15,
    n = 16
  for (let i = 0; i < n; i++) {
    const a = (i * tau) / n,
      b = ((i + 1) * tau) / n
    const p = (t: number, rr: number, y: number): Vec => [Math.sin(t) * rr, y, Math.cos(t) * rr]
    const c = i % 2 ? canvas : coat
    k.quad(p(a, r, 0.02), p(b, r, 0.02), p(b, r, 1.05), p(a, r, 1.05), c, Skin.Fabric)
    k.quad(p(a, r, 1.05), p(b, r, 1.05), p(b, 0.02, 2.05), p(a, 0.02, 2.05), i % 2 ? coat : canvas, Skin.Fabric)
    k.quad(p(a, r * 1.04, 1.07), p(b, r * 1.04, 1.07), p(b, r * 1.04, 0.92), p(a, r * 1.04, 0.92), trim, Skin.Fabric)
    k.tri(p(a, r * 1.04, 0.92), p(b, r * 1.04, 0.92), p((a + b) / 2, r * 1.04, 0.8), trim, Skin.Fabric)
  }
  k.quad(
    [-0.25, 0.02, r + 0.01],
    [0.25, 0.02, r + 0.01],
    [0.2, 0.8, r + 0.01],
    [-0.2, 0.8, r + 0.01],
    0x2b2018,
    Skin.Fabric
  )
  k.cylinder(0, 2.0, 0, 0.03, 0.02, 0.4, Wood, 6)
  k.blob(0, 2.42, 0, 0.05, 0.05, 0.05, Gold)
  for (let j = 0; j < 4; j++) {
    const q = (i: number, h: number): Vec => [0.01 * Math.sin(i * 2), 2.38 - h, -i * 0.1]
    k.quad(
      q(j, 0),
      q(j, 0.14 * (1 - j / 5)),
      q(j + 1, 0.14 * (1 - (j + 1) / 5)),
      q(j + 1, 0),
      j % 2 ? trim : coat,
      Skin.Fabric
    )
  }
  return k
}
/** The field banner, hoisted on a tall pole by the lord's pavilion. */
export function standard(l: number) {
  const k = new Kit(),
    { field, charge, trim } = heralds[l]
  k.cylinder(0, -0.1, 0, 0.03, 0.022, 2.55, Wood, 7)
  k.blob(0, 2.48, 0, 0.04, 0.05, 0.04, Gold)
  k.beam([0, 2.36, 0], [0, 2.36, -0.82], 0.022, Wood, 0.022)
  const ragged = heralds[l].ragged
  const w = 0.8,
    h = 0.6
  for (let i = 0; i < 6; i++) {
    const u0 = i / 6,
      u1 = (i + 1) / 6
    const fold = (u: number) => 0.04 * Math.sin(u * 9)
    const low = (u: number) => h + (ragged ? 0.12 * Math.abs(Math.sin(u * 17)) : u > 0.75 ? (u - 0.75) * 0.6 : 0)
    for (const s of [-1, 1])
      k.quad(
        [fold(u0) + s * 0.002, 2.34, -u0 * w],
        [fold(u1) + s * 0.002, 2.34, -u1 * w],
        [fold(u1) + s * 0.002, 2.34 - low(u1), -u1 * w],
        [fold(u0) + s * 0.002, 2.34 - low(u0), -u0 * w],
        tint(field, s > 0 ? 1 : 0.8),
        Skin.Fabric
      )
  }
  for (const s of [-1, 1]) k.at(s * 0.045, 2.0, -w * 0.45, (s * Math.PI) / 2, () => arms(k, l, 0, 0, 0.32, charge), 1)
  k.beam([0, 2.345, 0], [0, 2.345, -w], 0.012, trim, 0.012, Skin.Plain)
  return k
}
export function campfire() {
  const k = new Kit()
  for (let i = 0; i < 9; i++) {
    const a = (i * tau) / 9
    k.blob(
      Math.sin(a) * 0.3,
      0.04,
      Math.cos(a) * 0.3,
      0.08,
      0.06,
      0.07,
      tint(Stone, 0.7 + 0.1 * (i % 3)),
      0.6,
      0.15,
      Skin.Rock
    )
  }
  for (let i = 0; i < 5; i++) {
    const a = (i * tau) / 5 + 0.3
    k.beam([Math.sin(a) * 0.22, 0.03, Math.cos(a) * 0.22], [0, 0.2, 0], 0.04, i % 2 ? Wood : Dark, 0.04)
  }
  k.blob(0, 0.04, 0, 0.18, 0.04, 0.18, 0x2a1d16)
  k.blob(0, 0.08, 0, 0.1, 0.06, 0.1, 0xff8a2a)
  for (let i = 0; i < 3; i++) {
    const a = (i * tau) / 3
    k.beam([Math.sin(a) * 0.38, 0, Math.cos(a) * 0.38], [0, 0.85, 0], 0.025, Dark, 0.025)
  }
  k.tube([0, 0.85, 0], [0, 0.6, 0], 0.006, 0.006, iron, Skin.Plain, 3)
  k.cylinder(0, 0.45, 0, 0.1, 0.13, 0.15, 0x3b3633, 10)
  return k
}
export function bedroll(l: number) {
  const k = new Kit()
  k.at(0, 0.06, 0, 0, () => {
    k.box(0, 0, 0, 0.42, 0.04, 0.95, tint(heralds[l].trim, 0.7), Skin.Fabric)
    k.tube([-0.2, 0.06, -0.42], [0.2, 0.06, -0.42], 0.07, 0.07, canvas, Skin.Fabric, 8)
  })
  return k
}

/** A kettle on trunnions over the gate, its bracket and a brazier of
 * coals beneath. The kettle turns about its trunnions at the origin and
 * pours towards +Z, away from the wall. */
export function cauldron() {
  const kettle = new Kit(),
    bracket = new Kit()
  kettle.cylinder(0, -0.13, 0, 0.15, 0.2, 0.26, 0x3c3c3c, 12)
  kettle.cylinder(0, 0.11, 0, 0.205, 0.215, 0.04, 0x2a2a2a, 12)
  kettle.blob(0, -0.14, 0, 0.15, 0.06, 0.15, 0x333333, 0.6, 0.02)
  kettle.cylinder(0, 0.14, 0, 0.19, 0.19, 0.005, 0x15110e, 12)
  kettle.beam([0, 0.14, 0.2], [0, 0.15, 0.27], 0.08, 0x2a2a2a, 0.015, Skin.Plain)
  for (const s of [-1, 1]) kettle.beam([s * 0.19, 0, 0], [s * 0.27, 0, 0], 0.035, iron, 0.035, Skin.Plain)
  for (const s of [-1, 1]) {
    bracket.beam([s * 0.3, 0.02, -0.55], [s * 0.3, 0.02, 0.02], 0.05, iron, 0.05, Skin.Plain)
    bracket.beam([s * 0.3, -0.5, -0.55], [s * 0.3, -0.02, -0.05], 0.035, iron, 0.035, Skin.Plain)
    bracket.blob(s * 0.3, 0, 0, 0.045, 0.045, 0.045, Gold)
  }
  bracket.beam([-0.33, 0.02, -0.55], [0.33, 0.02, -0.55], 0.04, Wood, 0.06)
  bracket.cylinder(0, -0.46, -0.02, 0.11, 0.15, 0.09, iron, 10)
  for (let i = 0; i < 6; i++) {
    const a = (i * tau) / 6
    bracket.beam(
      [Math.sin(a) * 0.11, -0.46, -0.02 + Math.cos(a) * 0.11],
      [Math.sin(a) * 0.16, -0.35, -0.02 + Math.cos(a) * 0.16],
      0.012,
      iron,
      0.012,
      Skin.Plain
    )
  }
  bracket.blob(0, -0.37, -0.02, 0.12, 0.035, 0.12, 0xd8561e, 0.9, 0.2)
  bracket.beam([-0.3, -0.48, -0.55], [0.3, -0.48, -0.55], 0.04, Wood, 0.06)
  bracket.box(0, -0.5, -0.27, 0.5, 0.035, 0.55, Wood, Skin.Board)
  return { kettle, bracket }
}
/** The rim the pitch leaves the kettle by, before turning. */
export const lip: Vec = [0, 0.13, 0.25]

/** What the new trades carry home: Quader on a hand cart, a sack of
 * charcoal, a cask of pitch, bars of iron, weapons, a keg of powder. */
export function goods() {
  const charcoal = new Kit(),
    cask = new Kit(),
    bars = new Kit(),
    bundle = new Kit(),
    keg = new Kit(),
    plan = new Kit(),
    rod = new Kit()
  for (const k of [charcoal, bars, bundle])
    for (const d of [-1, 1]) {
      k.tube([d * 0.096, 0.536, 0.057], [d * 0.091, 0.718, 0.061], 0.013, 0.014, hide)
      k.tube([d * 0.091, 0.718, 0.061], [d * 0.089, 0.753, -0.016], 0.014, 0.014, hide)
      k.tube([d * 0.089, 0.753, -0.016], [d * 0.116, 0.691, -0.15], 0.014, 0.013, hide)
    }
  charcoal.blob(0, 0.56, -0.16, 0.14, 0.17, 0.12, 0x2c2826, 0.6, 0.12, Skin.Fabric, true)
  charcoal.blob(0, 0.74, -0.17, 0.07, 0.05, 0.05, 0x3a3532)
  for (let i = 0; i < 4; i++)
    charcoal.blob(
      Math.sin(i * 2.3) * 0.06,
      0.77,
      -0.17 + Math.cos(i) * 0.03,
      0.03,
      0.025,
      0.03,
      0x161414,
      0.5,
      0.3,
      Skin.Rock
    )
  cask.at(0.02, 0.74, -0.02, 0, () => {
    cask.tube([-0.16, 0, 0], [0.16, 0, 0], 0.1, 0.1, Oak, Skin.Wood, 10)
    for (const x of [-0.12, 0, 0.12])
      cask.tube([x - 0.012, 0, 0], [x + 0.012, 0, 0], 0.108, 0.108, iron, Skin.Plain, 10)
    cask.blob(-0.165, 0, 0, 0.01, 0.07, 0.07, 0x15110e)
  })
  for (let i = 0; i < 5; i++) {
    const x = -0.06 + (i % 3) * 0.06,
      y = 0.5 + Math.floor(i / 3) * 0.05
    bars.box(x, y + 0.1, -0.16, 0.05, 0.045, 0.3, i % 2 ? 0x6d7175 : 0x7b8084, Skin.Stone)
  }
  bars.box(0, 0.6, -0.16, 0.2, 0.03, 0.03, hide)
  // Two halberds and a crossbow tied together on the shoulder.
  for (const x of [-0.03, 0.03]) {
    bundle.beam([x + 0.17, 0.1, -0.35], [x + 0.17, 1.4, 0.3], 0.025, Wood, 0.025)
    bundle.face(
      [
        [x + 0.17, 1.28, 0.24],
        [x + 0.17, 1.38, 0.29],
        [x + 0.17, 1.4, 0.15],
        [x + 0.17, 1.3, 0.12],
      ],
      steel
    )
  }
  bundle.beam([0.14, 0.62, -0.05], [0.2, 0.92, 0.1], 0.06, Oak, 0.04)
  bundle.beam([0.08, 0.84, 0.05], [0.28, 0.82, 0.05], 0.025, steel, 0.02, Skin.Plain)
  for (const y of [0.55, 0.9]) bundle.blob(0.17, y, -0.08 + (y - 0.55) * 0.5, 0.05, 0.03, 0.05, hemp)
  keg.at(0.17, 0.78, 0.02, 0, () => {
    keg.cylinder(0, -0.1, 0, 0.075, 0.075, 0.2, Oak, 9)
    for (const y of [-0.08, 0.06]) keg.cylinder(0, y, 0, 0.08, 0.08, 0.02, iron, 9)
    keg.blob(0, 0.1, 0, 0.03, 0.01, 0.03, 0x15110e)
  })
  plan.tube([0, -0.13, 0], [0, 0.13, 0], 0.032, 0.032, 0xefe2bf, Skin.Fabric, 8)
  plan.tube([0, -0.03, 0], [0, 0.03, 0], 0.034, 0.034, 0x8c2a24, Skin.Plain, 8)
  rod.cylinder(0, -0.55, 0, 0.011, 0.011, 1.15, 0xc8a36a, 6)
  for (let i = 0; i < 8; i++) rod.cylinder(0, -0.5 + i * 0.14, 0, 0.013, 0.013, 0.02, i % 2 ? Dark : Gold, 6)
  return { charcoal, cask, bars, bundle, keg, plan, rod }
}
/** A two-wheeled hand cart with one squared block of stone. It is pushed
 * by the handles at the origin and rolls in front of the carrier. */
export function barrow() {
  const cart = new Kit(),
    rim = new Kit()
  cart.box(0, 0.33, 0.62, 0.46, 0.05, 0.6, Oak, Skin.Board)
  for (const s of [-1, 1]) {
    cart.box(s * 0.23, 0.39, 0.62, 0.035, 0.09, 0.6, Wood)
    cart.beam([s * 0.19, 0.31, 0.9], [s * 0.19, 0.44, 0.02], 0.035, Wood, 0.035)
    cart.blob(s * 0.19, 0.44, 0.02, 0.022, 0.022, 0.03, Dark)
  }
  cart.box(0, 0.29, 0.62, 0.62, 0.03, 0.035, iron)
  const block = new Kit()
  block.box(0, 0.5, 0.62, 0.32, 0.28, 0.36, 0xd8cdb4, Skin.Stone)
  block.box(0, 0.642, 0.62, 0.33, 0.006, 0.37, 0xe6dcc5, Skin.Stone)
  wheel(rim, 0, 0, 0, 0.2, 8, 1, Math.PI / 2)
  return { cart, wheel: rim, block }
}
/** A plain log to sit on by the camp fire. */
export function log() {
  const k = new Kit()
  k.tube([-0.28, 0.1, 0], [0.28, 0.1, 0], 0.1, 0.095, 0x6a4a30, Skin.Wood, 8)
  for (const s of [-1, 1]) k.blob(s * 0.285, 0.1, 0, 0.012, 0.085, 0.085, 0xc59a66)
  return k
}
/** A tapered pour of black pitch, one metre down along -Y. */
export function pour() {
  const k = new Kit()
  k.tube([0, 0, 0], [0, -1, 0], 0.05, 0.11, 0x17120e, Skin.Plain, 7, false)
  return k
}
