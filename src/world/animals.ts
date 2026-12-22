import { Kit, plus, type Vec } from './kit'
import { Skin } from './materials'
import { smooth, tau } from './random'
import { ball, blend, limb, noise3, paint, relief, scaled, unit, weave } from './sculpt'
import { clamp, mix } from '../state'

// Beasts of the yard, the pasture and the wild. Every animal looks along
// +Z and stands on y = 0. 0.6 units are one metre, like the people. Parts
// that move hang from their own pivot, the far shape is one single mesh.

type Tone = (p: Vec, up: number, t: number) => Vec
interface Rib {
  z: number
  y: number
  w: number
  h: number
}
/** Ribs along a spine with a smooth hide stretched over them. */
function hide(k: Kit, ribs: Rib[], fine: boolean, coat: Tone, sides = 12, skin = Skin.Plaster, shag = 0) {
  const steps = fine ? 3 : 1,
    n = fine ? sides : Math.max(5, Math.round(sides / 2))
  const list: Rib[] = []
  const pick = (i: number) => ribs[Math.max(0, Math.min(ribs.length - 1, i))]
  for (let i = 0; i < ribs.length - 1; i++)
    for (let j = 0; j < steps; j++) {
      const t = j / steps,
        [a, b, c, d] = [pick(i - 1), pick(i), pick(i + 1), pick(i + 2)]
      const f = (key: keyof Rib) =>
        b[key] +
        0.5 *
          t *
          (c[key] -
            a[key] +
            t * (2 * a[key] - 5 * b[key] + 4 * c[key] - d[key] + t * (3 * (b[key] - c[key]) + d[key] - a[key])))
      list.push({ z: f('z'), y: f('y'), w: Math.max(0.003, f('w')), h: Math.max(0.003, f('h')) })
    }
  list.push(ribs[ribs.length - 1])
  const tones: Vec[] = []
  const rings = list.map((r, i) => {
    const a = list[Math.max(0, i - 1)],
      b = list[Math.min(list.length - 1, i + 1)]
    const [, dy, dz] = unit([0, b.y - a.y, b.z - a.z])
    return Array.from({ length: n }, (_, j): Vec => {
      const q = (-j * tau) / n
      const l = Math.sin(q) * r.h
      const ruff = shag ? 1 + shag * (noise3([Math.cos(q) * 2, Math.sin(q) * 2, i * 0.6], 2.1, 5) - 0.5) : 1
      const p: Vec = [Math.cos(q) * r.w * ruff, r.y + dz * l * ruff, r.z - dy * l * ruff]
      const up = Math.sin(q) * dz
      const c = coat(p, up, i / (list.length - 1))
      const fur = fine ? 0.93 + 0.14 * noise3([p[0], p[1], p[2] * 0.5], 46, 3) : 1
      tones.push(scaled(c, (0.7 + 0.3 * smooth(up * 0.5 + 0.5)) * fur))
      return p
    })
  })
  const { points, index } = weave(rings)
  for (const [row, flip] of [
    [0, true],
    [rings.length - 1, false],
  ] as const) {
    const id = points.length,
      r = list[row]
    points.push([0, r.y, r.z + (flip ? -0.3 : 0.3) * Math.min(r.w, r.h)])
    tones.push(tones[row * n])
    for (let i = 0; i < n; i++) {
      const a = row * n + i,
        b = row * n + ((i + 1) % n)
      index.push(...(flip ? [b, a, id] : [a, b, id]))
    }
  }
  k.patch(points, index, tones, skin)
}
/** A feather or an ear: a thin leaf along a path, with a raised quill. */
function blade(k: Kit, path: Vec[], side: Vec, width: number[], from: Vec, to = from, lift = 0.12) {
  const points: Vec[] = [],
    tones: Vec[] = [],
    index: number[] = []
  const last = path.length - 1
  path.forEach((p, i) => {
    const c = blend(from, to, i / last),
      w = scaled(side, width[i])
    points.push(plus(p, scaled(w, -1)), [p[0], p[1] + width[i] * lift, p[2]], plus(p, w))
    tones.push(scaled(c, 0.8), scaled(c, 1.06), scaled(c, 0.86))
    if (i)
      for (const j of [0, 1]) {
        const a = (i - 1) * 3 + j,
          b = a + 1
        index.push(a, b, b + 3, a, b + 3, a + 3)
      }
  })
  k.patch(points, index, tones, Skin.Plaster, 0.2)
}
function orb(k: Kit, p: Vec, r: Vec, c: Vec, detail = 1, skin = Skin.Plain) {
  const { points, index } = ball(detail)
  k.patch(
    points.map((v): Vec => [p[0] + v[0] * r[0], p[1] + v[1] * r[1], p[2] + v[2] * r[2]]),
    index,
    points.map(v => scaled(c, 0.86 + 0.16 * v[1])),
    skin
  )
}
function eyes(k: Kit, x: number, y: number, z: number, r: number, ring?: Vec) {
  for (const s of [-1, 1]) {
    if (ring) orb(k, [s * (x - r * 0.35), y, z], [r * 0.9, r * 1.35, r * 1.5], ring, 0)
    orb(k, [s * x, y, z], [r * 0.7, r, r], [0.07, 0.05, 0.045], 0)
    // A single lit point brings the eye to life.
    orb(k, [s * (x + r * 0.55), y + r * 0.45, z + r * 0.2], [r * 0.24, r * 0.24, r * 0.24], [0.95, 0.95, 0.92], 0)
  }
}
/** One leg from the hip to the hoof. Its pivot is the hip. */
function leg(
  k: Kit,
  fine: boolean,
  l: number,
  r: number,
  hind: boolean,
  coat: Vec,
  sock: Vec,
  hoof: Vec,
  thigh = 1.9
) {
  const b = hind ? 1 : 0
  const path = [
    { p: [0, l * 0.27, b * 0.02 * l] as Vec, r: r * thigh * 0.4, s: r * thigh * 0.7 },
    { p: [0, l * 0.1, b * -0.01 * l] as Vec, r: r * thigh * 0.8, s: r * thigh * 1.25 },
    { p: [0, -l * 0.2, l * (0.02 + 0.03 * b)] as Vec, r: r * thigh * 0.74, s: r * thigh * (1 + 0.2 * b) },
    { p: [0, -l * 0.47, l * (0.02 - 0.12 * b)] as Vec, r: r * 1.05, s: r * 1.25 },
    { p: [0, -l * 0.56, l * (0.01 - 0.13 * b)] as Vec, r: r * 1.04, s: r * 1.1 },
    { p: [0, -l * 0.84, l * -0.02] as Vec, r: r * 0.74, s: r * 0.8 },
    { p: [0, -l * 0.89, l * 0] as Vec, r: r * 0.98, s: r * 1 },
    { p: [0, -l * 0.94, l * 0.03] as Vec, r: r * 0.95, s: r * 1.1 },
    { p: [0, -l, l * 0.045] as Vec, r: r * 1.12, s: r * 1.35 },
  ]
  const tones = [coat, coat, coat, blend(coat, sock, 0.4), sock, sock, sock, hoof, scaled(hoof, 0.8)].map((c, i) =>
    scaled(c, 0.95 - 0.02 * i)
  )
  const use = fine ? path.map((_, i) => i) : [1, 3, 8]
  limb(
    k,
    use.map(i => path[i]),
    fine ? 8 : 4,
    use.map(i => tones[i]),
    Skin.Plaster
  )
}
const ear = (k: Kit, s: number, y: number, z: number, out: number, drop: number, w: number, c: Vec, back = 0) =>
  blade(
    k,
    [
      [s * z * 0, y, z],
      [s * out * 0.35, y + drop * 0.15 + 0.01, z - back * 0.3],
      [s * out * 0.75, y + drop * 0.6, z - back * 0.7],
      [s * out, y + drop, z - back],
    ].map((p): Vec => [p[0] + s * 0.02, p[1], p[2]]),
    unit([0, 0.92, 0.3]),
    [w * 0.5, w, w * 0.8, w * 0.1],
    c,
    scaled(c, 0.8)
  )

export interface Beast {
  body: (k: Kit, fine: boolean) => void
  head: (k: Kit, fine: boolean) => void
  fore: (k: Kit, fine: boolean) => void
  hind: (k: Kit, fine: boolean) => void
  tail?: (k: Kit, fine: boolean) => void
  /** Pivots: height and distance along the spine. */
  neck: [number, number]
  rump: [number, number]
  /** Hips: half width, height, distance. */
  legs: [[number, number, number], [number, number, number]]
  /** Head angle that brings the mouth to the grass. */
  graze: number
}

const cream = paint(0xf1e6cf),
  pink = paint(0xc99482),
  horn = paint(0xcdbb98),
  black = paint(0x37302e)

function cow(kind: number): Beast {
  const red = paint([0x9a5230, 0x4b3a33][kind]),
    white = paint(0xefe4d0)
  const coat: Tone = p => {
    const n = noise3([p[0] * 0.8 + 3, p[1], p[2]], 3.6, 7 + kind * 4)
    return blend(red, white, smooth(clamp((n - 0.53) * 16)))
  }
  return {
    neck: [0.7, 0.45],
    rump: [0.755, -0.6],
    graze: 1.04,
    legs: [
      [0.115, 0.46, 0.34],
      [0.125, 0.48, -0.45],
    ],
    body(k, fine) {
      hide(
        k,
        [
          { z: -0.63, y: 0.68, w: 0.06, h: 0.08 },
          { z: -0.57, y: 0.655, w: 0.15, h: 0.15 },
          { z: -0.45, y: 0.625, w: 0.198, h: 0.195 },
          { z: -0.3, y: 0.59, w: 0.205, h: 0.2 },
          { z: -0.08, y: 0.548, w: 0.25, h: 0.24 },
          { z: 0.14, y: 0.555, w: 0.236, h: 0.238 },
          { z: 0.34, y: 0.607, w: 0.186, h: 0.232 },
          { z: 0.48, y: 0.645, w: 0.125, h: 0.18 },
          { z: 0.55, y: 0.66, w: 0.07, h: 0.12 },
        ],
        fine,
        coat,
        16
      )
      if (!fine) return
      orb(k, [0, 0.38, -0.36], [0.085, 0.07, 0.1], pink, 2, Skin.Plaster)
      for (const s of [-1, 1])
        for (const z of [-0.4, -0.32]) orb(k, [s * 0.036, 0.315, z], [0.011, 0.026, 0.011], pink, 0)
    },
    head(k, fine) {
      hide(
        k,
        [
          { z: -0.09, y: -0.035, w: 0.075, h: 0.1 },
          { z: -0.04, y: -0.01, w: 0.112, h: 0.165 },
          { z: 0.08, y: 0.035, w: 0.092, h: 0.145 },
          { z: 0.19, y: 0.1, w: 0.076, h: 0.1 },
          { z: 0.27, y: 0.12, w: 0.084, h: 0.09 },
          { z: 0.36, y: 0.075, w: 0.077, h: 0.077 },
          { z: 0.44, y: 0.02, w: 0.056, h: 0.058 },
          { z: 0.485, y: -0.01, w: 0.055, h: 0.047 },
          { z: 0.51, y: -0.025, w: 0.036, h: 0.03 },
        ],
        fine,
        (p, up) => {
          const face = p[2] > 0.46 ? pink : Math.abs(p[0]) < 0.034 && p[2] > 0.27 && up > 0.3 ? white : red
          return p[2] > 0.44 ? blend(red, pink, smooth(clamp((p[2] - 0.445) * 28))) : face
        }
      )
      if (!fine) return
      eyes(k, 0.078, 0.128, 0.325, 0.014, scaled(red, 0.6))
      for (const s of [-1, 1]) {
        orb(k, [s * 0.027, -0.002, 0.507], [0.011, 0.012, 0.009], [0.2, 0.12, 0.11], 0)
        ear(k, s, 0.165, 0.225, 0.15, -0.02, 0.042, red, 0.03)
        limb(
          k,
          [
            { p: [s * 0.05, 0.19, 0.25], r: 0.021 },
            { p: [s * 0.12, 0.225, 0.262], r: 0.018 },
            { p: [s * 0.16, 0.285, 0.29], r: 0.012 },
            { p: [s * 0.15, 0.335, 0.31], r: 0.003 },
          ],
          6,
          [scaled(horn, 0.8), horn, horn, black]
        )
      }
      orb(k, [0, 0.21, 0.25], [0.05, 0.03, 0.045], white, 1, Skin.Plaster)
      // A bell on a leather strap.
      k.tube([-0.05, -0.115, 0.1], [0.05, -0.115, 0.1], 0.011, 0.011, 0x6b3f24, Skin.Plain, 5)
      k.cylinder(0, -0.2, 0.1, 0.034, 0.018, 0.066, 0xb98c3f, 8)
    },
    fore: (k, f) => leg(k, f, 0.46, 0.029, false, red, white, black, 2),
    hind: (k, f) => leg(k, f, 0.48, 0.03, true, kind ? white : red, white, black, 2.5),
    tail(k, fine) {
      limb(
        k,
        [
          { p: [0, 0, 0.02], r: 0.02 },
          { p: [0, -0.05, -0.035], r: 0.017 },
          { p: [0, -0.24, -0.05], r: 0.012 },
          { p: [0, -0.32, -0.045], r: 0.026 },
          { p: [0, -0.42, -0.04], r: 0.005 },
        ],
        fine ? 6 : 3,
        [red, red, red, white, white],
        Skin.Plaster
      )
    },
  }
}

/** Fleece is a cloud of curls. Their hollows stay dark and warm. */
function fleece(k: Kit, at: Vec, size: Vec, detail: number, wool: Vec, seed: number) {
  const { points, index } = ball(detail)
  const curl = (v: Vec) => 1 - Math.abs(noise3(v, 3.4, seed) * 2 - 1)
  const lumps: number[] = []
  const surface = points.map((v): Vec => {
    const c = detail > 2 ? 0.62 * curl(v) + 0.38 * curl(scaled(v, 2.1)) : 0.6
    lumps.push(c)
    const w = 0.87 + 0.23 * c
    // The belly is flatter than the back.
    return [
      at[0] + v[0] * w * size[0],
      at[1] + v[1] * w * size[1] * (v[1] < 0 ? 0.86 : 1),
      at[2] + v[2] * w * size[2],
    ]
  })
  const form = relief(surface, index)
  k.patch(
    surface,
    index,
    surface.map((_, i) =>
      scaled(
        blend(wool, paint(0x9c7f5c), clamp(0.78 - lumps[i]) * 0.9 + (points[i][1] < -0.4 ? 0.28 : 0)),
        0.8 + 0.2 * points[i][1] + 0.28 * (lumps[i] - 0.4) + clamp(form.curve[i] * 0.5, -0.12, 0.1)
      )
    ),
    Skin.Plaster
  )
}
function sheep(kind: number): Beast {
  const wool = paint([0xf3ead6, 0x5b463a][kind]),
    face = paint([0x3b322f, 0x2f2826][kind])
  return {
    neck: [0.39, 0.2],
    rump: [0.37, -0.24],
    graze: 0.98,
    legs: [
      [0.066, 0.21, 0.13],
      [0.07, 0.215, -0.16],
    ],
    body: (k, fine) => fleece(k, [0, 0.33, -0.015], [0.165, 0.162, 0.275], fine ? 6 : 1, wool, 3 + kind),
    head(k, fine) {
      hide(
        k,
        [
          { z: -0.06, y: -0.02, w: 0.075, h: 0.09 },
          { z: 0.03, y: 0.03, w: 0.058, h: 0.07 },
          { z: 0.09, y: 0.06, w: 0.05, h: 0.056 },
          { z: 0.15, y: 0.035, w: 0.043, h: 0.047 },
          { z: 0.2, y: 0, w: 0.031, h: 0.034 },
          { z: 0.225, y: -0.015, w: 0.02, h: 0.02 },
        ],
        fine,
        p => blend(wool, face, smooth(clamp((p[2] - 0.045) * 40))),
        10
      )
      if (!fine) return
      fleece(k, [0, 0.1, 0.065], [0.05, 0.036, 0.05], 2, wool, 9)
      fleece(k, [0, 0.0, 0.0], [0.084, 0.092, 0.075], 3, wool, 12)
      eyes(k, 0.045, 0.055, 0.135, 0.0085, paint(0x8c6f45))
      for (const s of [-1, 1]) ear(k, s, 0.07, 0.08, 0.075, -0.025, 0.022, face, 0.015)
    },
    fore: (k, f) => leg(k, f, 0.21, 0.017, false, face, face, black, 1.5),
    hind: (k, f) => leg(k, f, 0.215, 0.017, true, face, face, black, 1.7),
    tail: (k, fine) => fleece(k, [0, -0.045, -0.035], [0.024, 0.062, 0.024], fine ? 2 : 0, wool, 4),
  }
}
function goat(): Beast {
  const coat = paint(0xcdb491),
    dark = paint(0x5c4233)
  return {
    neck: [0.43, 0.19],
    rump: [0.46, -0.27],
    graze: 1.05,
    legs: [
      [0.056, 0.27, 0.15],
      [0.062, 0.28, -0.2],
    ],
    body: (k, fine) =>
      hide(
        k,
        [
          { z: -0.29, y: 0.4, w: 0.03, h: 0.045 },
          { z: -0.25, y: 0.385, w: 0.08, h: 0.09 },
          { z: -0.08, y: 0.355, w: 0.107, h: 0.11 },
          { z: 0.08, y: 0.36, w: 0.1, h: 0.112 },
          { z: 0.2, y: 0.39, w: 0.07, h: 0.1 },
          { z: 0.26, y: 0.41, w: 0.04, h: 0.06 },
        ],
        fine,
        (p, up) =>
          Math.abs(p[0]) < 0.026 && up > 0 ? dark : blend(coat, cream, clamp(-up * 0.9 + noise3(p, 9, 2) * 0.3)),
        12,
        Skin.Plaster,
        0.09
      ),
    head(k, fine) {
      hide(
        k,
        [
          { z: -0.06, y: -0.03, w: 0.06, h: 0.09 },
          { z: 0.02, y: 0.06, w: 0.045, h: 0.06 },
          { z: 0.055, y: 0.135, w: 0.043, h: 0.05 },
          { z: 0.11, y: 0.145, w: 0.042, h: 0.044 },
          { z: 0.18, y: 0.1, w: 0.03, h: 0.033 },
          { z: 0.21, y: 0.075, w: 0.018, h: 0.02 },
        ],
        fine,
        (p, up) => (p[2] > 0.1 && up > 0.4 ? dark : p[2] > 0.17 ? cream : coat),
        10
      )
      for (const s of [-1, 1])
        limb(
          k,
          [
            { p: [s * 0.02, 0.17, 0.075], r: 0.014, s: 0.018 },
            { p: [s * 0.032, 0.235, 0.035], r: 0.013, s: 0.016 },
            { p: [s * 0.05, 0.265, -0.035], r: 0.009, s: 0.012 },
            { p: [s * 0.066, 0.245, -0.09], r: 0.003 },
          ],
          fine ? 6 : 3,
          [scaled(horn, 0.62), scaled(horn, 0.74), scaled(horn, 0.68), scaled(horn, 0.5)]
        )
      if (!fine) return
      eyes(k, 0.039, 0.152, 0.115, 0.008, paint(0xc99b3c))
      for (const s of [-1, 1]) ear(k, s, 0.15, 0.065, 0.08, -0.03, 0.02, coat, 0.01)
      limb(
        k,
        [
          { p: [0, 0.07, 0.175], r: 0.016 },
          { p: [0, 0.02, 0.175], r: 0.013 },
          { p: [0, -0.035, 0.165], r: 0.002 },
        ],
        6,
        [coat, cream, cream],
        Skin.Plaster
      )
    },
    fore: (k, f) => leg(k, f, 0.27, 0.016, false, coat, dark, black, 1.8),
    hind: (k, f) => leg(k, f, 0.28, 0.0165, true, coat, dark, black, 2.4),
    tail: (k, f) =>
      limb(
        k,
        [
          { p: [0, -0.02, 0.02], r: 0.014 },
          { p: [0, 0.03, -0.03], r: 0.016 },
          { p: [0, 0.065, -0.05], r: 0.004 },
        ],
        f ? 6 : 3,
        [coat, dark, dark],
        Skin.Plaster
      ),
  }
}
function pig(): Beast {
  const skin = paint(0xd9a08c),
    spot = paint(0x4a3a37)
  const coat: Tone = p =>
    blend(skin, spot, smooth(clamp((noise3([p[0], p[1], p[2]], 5.4, 21) - 0.63) * 22)) * (p[2] < 0.13 ? 1 : 0))
  return {
    neck: [0.32, 0.23],
    rump: [0.38, -0.33],
    graze: 0.52,
    legs: [
      [0.082, 0.18, 0.18],
      [0.085, 0.19, -0.22],
    ],
    body: (k, fine) =>
      hide(
        k,
        [
          { z: -0.36, y: 0.335, w: 0.03, h: 0.045 },
          { z: -0.32, y: 0.315, w: 0.105, h: 0.115 },
          { z: -0.17, y: 0.29, w: 0.142, h: 0.148 },
          { z: 0.03, y: 0.275, w: 0.15, h: 0.15 },
          { z: 0.2, y: 0.3, w: 0.128, h: 0.14 },
          { z: 0.29, y: 0.315, w: 0.08, h: 0.1 },
        ],
        fine,
        coat,
        14
      ),
    head(k, fine) {
      hide(
        k,
        [
          { z: -0.07, y: 0, w: 0.115, h: 0.128 },
          { z: 0.03, y: 0, w: 0.1, h: 0.112 },
          { z: 0.1, y: -0.02, w: 0.076, h: 0.082 },
          { z: 0.16, y: -0.05, w: 0.05, h: 0.052 },
          { z: 0.215, y: -0.062, w: 0.041, h: 0.04 },
          { z: 0.228, y: -0.065, w: 0.043, h: 0.043 },
          { z: 0.235, y: -0.065, w: 0.032, h: 0.032 },
        ],
        fine,
        p => (p[2] > 0.215 ? scaled(pink, 0.96) : skin),
        12
      )
      if (!fine) return
      eyes(k, 0.067, 0.012, 0.11, 0.0085, scaled(skin, 0.78))
      for (const s of [-1, 1]) {
        orb(k, [s * 0.014, -0.064, 0.243], [0.007, 0.011, 0.005], [0.32, 0.17, 0.15], 0)
        // Lop ears fall over the eyes.
        blade(
          k,
          [
            [s * 0.055, 0.085, 0.035],
            [s * 0.075, 0.1, 0.075],
            [s * 0.085, 0.07, 0.12],
            [s * 0.083, 0.02, 0.135],
          ],
          unit([0.9, 0.2 * -s, -0.2 * s]),
          [0.026, 0.04, 0.03, 0.004],
          scaled(skin, 0.95),
          scaled(pink, 0.86)
        )
      }
    },
    fore: (k, f) => leg(k, f, 0.18, 0.021, false, skin, skin, spot, 1.9),
    hind: (k, f) => leg(k, f, 0.19, 0.021, true, skin, skin, spot, 2.5),
    tail(k, fine) {
      if (!fine) return
      const curl = Array.from({ length: 10 }, (_, i) => {
        const a = i * 0.95
        return {
          p: [0.024 * Math.sin(a), 0.024 * Math.cos(a) - 0.02, -0.01 - i * 0.0085] as Vec,
          r: 0.009 - i * 0.0006,
        }
      })
      limb(k, curl, 5, 0xc98d7c)
    },
  }
}
/** Dog and cat share the light, springy frame of a hunter. */
function dog(): Beast {
  const brown = paint(0x54382a),
    tan = paint(0xb47a45)
  return {
    neck: [0.36, 0.15],
    rump: [0.35, -0.22],
    graze: 0.95,
    legs: [
      [0.046, 0.21, 0.12],
      [0.05, 0.215, -0.16],
    ],
    body: (k, fine) =>
      hide(
        k,
        [
          { z: -0.24, y: 0.325, w: 0.022, h: 0.035 },
          { z: -0.2, y: 0.305, w: 0.062, h: 0.068 },
          { z: -0.08, y: 0.3, w: 0.06, h: 0.064 },
          { z: 0.05, y: 0.29, w: 0.078, h: 0.088 },
          { z: 0.15, y: 0.305, w: 0.068, h: 0.088 },
          { z: 0.2, y: 0.33, w: 0.042, h: 0.06 },
        ],
        fine,
        (p, up) => (p[2] > 0.1 && up < 0.2 ? cream : up < -0.55 ? tan : brown),
        12,
        Skin.Plaster,
        0.12
      ),
    head(k, fine) {
      hide(
        k,
        [
          { z: -0.05, y: -0.03, w: 0.05, h: 0.07 },
          { z: 0.02, y: 0.035, w: 0.046, h: 0.054 },
          { z: 0.065, y: 0.085, w: 0.05, h: 0.05 },
          { z: 0.115, y: 0.085, w: 0.043, h: 0.043 },
          { z: 0.15, y: 0.063, w: 0.025, h: 0.027 },
          { z: 0.2, y: 0.054, w: 0.019, h: 0.02 },
          { z: 0.215, y: 0.054, w: 0.011, h: 0.012 },
        ],
        fine,
        (p, up) =>
          p[2] < 0.045 && up < 0.5
            ? cream
            : Math.abs(p[0]) < 0.011 && up > 0
              ? cream
              : p[2] > 0.145 || up < -0.2
                ? tan
                : brown,
        12
      )
      orb(k, [0, 0.063, 0.217], [0.011, 0.009, 0.008], [0.09, 0.07, 0.07], fine ? 1 : 0)
      if (!fine) return
      eyes(k, 0.032, 0.102, 0.137, 0.0072, scaled(brown, 0.7))
      for (const s of [-1, 1])
        blade(
          k,
          [
            [s * 0.03, 0.122, 0.07],
            [s * 0.045, 0.158, 0.068],
            [s * 0.056, 0.152, 0.092],
            [s * 0.06, 0.12, 0.105],
          ],
          unit([0.6, 0, -0.75 * s]),
          [0.02, 0.018, 0.013, 0.002],
          brown
        )
    },
    fore: (k, f) => leg(k, f, 0.21, 0.0145, false, brown, cream, cream, 1.7),
    hind: (k, f) => leg(k, f, 0.215, 0.0145, true, brown, tan, cream, 2.5),
    tail: (k, f) =>
      limb(
        k,
        [
          { p: [0, -0.02, 0.02], r: 0.013 },
          { p: [0, 0.01, -0.05], r: 0.02 },
          { p: [0, 0.07, -0.1], r: 0.024 },
          { p: [0, 0.135, -0.1], r: 0.017 },
          { p: [0, 0.165, -0.07], r: 0.003 },
        ],
        f ? 7 : 3,
        [brown, brown, brown, cream, cream],
        Skin.Plaster
      ),
  }
}
function cat(): Beast {
  const grey = paint(0xb8763d),
    dark = paint(0x814c26)
  const tabby: Tone = (p, up) =>
    up < -0.5 ? cream : blend(grey, dark, smooth(clamp((Math.sin(p[2] * 105 + p[0] * 20) - 0.1) * 1.6)) * 0.75)
  return {
    neck: [0.17, 0.085],
    rump: [0.17, -0.12],
    graze: 0.8,
    legs: [
      [0.024, 0.11, 0.07],
      [0.027, 0.115, -0.09],
    ],
    body: (k, fine) =>
      hide(
        k,
        [
          { z: -0.135, y: 0.155, w: 0.015, h: 0.02 },
          { z: -0.105, y: 0.15, w: 0.035, h: 0.037 },
          { z: -0.02, y: 0.148, w: 0.038, h: 0.038 },
          { z: 0.07, y: 0.15, w: 0.034, h: 0.04 },
          { z: 0.105, y: 0.16, w: 0.02, h: 0.027 },
        ],
        fine,
        tabby,
        10
      ),
    head(k, fine) {
      hide(
        k,
        [
          { z: -0.02, y: 0, w: 0.024, h: 0.028 },
          { z: 0.012, y: 0.03, w: 0.026, h: 0.026 },
          { z: 0.04, y: 0.042, w: 0.036, h: 0.032 },
          { z: 0.07, y: 0.036, w: 0.024, h: 0.021 },
          { z: 0.082, y: 0.032, w: 0.011, h: 0.01 },
        ],
        fine,
        (p, up, t) => (p[2] > 0.066 ? cream : tabby(p, up, t)),
        10
      )
      for (const s of [-1, 1])
        k.tri([s * 0.012, 0.068, 0.04], [s * 0.037, 0.055, 0.035], [s * 0.031, 0.098, 0.036], 0xa8662f, Skin.Plaster)
      if (fine) eyes(k, 0.019, 0.047, 0.066, 0.0052, paint(0xb7b14a))
    },
    fore: (k, f) => leg(k, f, 0.11, 0.0085, false, grey, grey, cream, 1.5),
    hind: (k, f) => leg(k, f, 0.115, 0.0085, true, grey, grey, cream, 2.5),
    tail: (k, f) =>
      limb(
        k,
        [
          { p: [0, -0.005, 0.01], r: 0.009 },
          { p: [0, 0.015, -0.04], r: 0.0095 },
          { p: [0, 0.075, -0.065], r: 0.009 },
          { p: [0, 0.135, -0.05], r: 0.0085 },
          { p: [0, 0.16, -0.065], r: 0.004 },
        ],
        f ? 6 : 3,
        [grey, dark, grey, dark, dark],
        Skin.Plaster
      ),
  }
}
function deer(stag: boolean): Beast {
  const coat = paint(stag ? 0x8f5b35 : 0xa96f42),
    pale = paint(0xe2cba4)
  return {
    neck: [0.6, 0.27],
    rump: [0.62, -0.36],
    graze: 1.32,
    legs: [
      [0.066, 0.41, 0.2],
      [0.072, 0.42, -0.28],
    ],
    body: (k, fine) =>
      hide(
        k,
        [
          { z: -0.38, y: 0.56, w: 0.03, h: 0.045 },
          { z: -0.345, y: 0.545, w: 0.078, h: 0.095 },
          { z: -0.25, y: 0.54, w: 0.1, h: 0.118 },
          { z: -0.1, y: 0.54, w: 0.096, h: 0.104 },
          { z: 0.07, y: 0.52, w: 0.112, h: 0.126 },
          { z: 0.2, y: 0.522, w: 0.105, h: 0.146 },
          { z: 0.29, y: 0.55, w: 0.058, h: 0.098 },
          { z: 0.325, y: 0.565, w: 0.03, h: 0.06 },
        ],
        fine,
        (p, up) => {
          if (p[2] < -0.34) return cream
          const speck = !stag && up > 0 && noise3(p, 22, 4) > 0.78 ? 0.55 : 0
          return blend(coat, pale, Math.max(speck, clamp(-up * 1.3 - 0.35)))
        },
        12
      ),
    head(k, fine) {
      hide(
        k,
        [
          { z: -0.045, y: -0.045, w: 0.05, h: 0.062 },
          { z: -0.02, y: 0.005, w: 0.066, h: 0.092 },
          { z: 0.03, y: 0.08, w: stag ? 0.062 : 0.048, h: stag ? 0.09 : 0.066 },
          { z: 0.09, y: 0.21, w: 0.04, h: 0.055 },
          { z: 0.135, y: 0.265, w: 0.047, h: 0.05 },
          { z: 0.2, y: 0.25, w: 0.037, h: 0.037 },
          { z: 0.265, y: 0.21, w: 0.024, h: 0.024 },
          { z: 0.285, y: 0.2, w: 0.014, h: 0.014 },
        ],
        fine,
        (p, up) =>
          p[2] > 0.268 ? black : up < -0.4 && p[2] > 0.1 ? pale : stag && p[1] < 0.15 ? scaled(coat, 0.72) : coat,
        10
      )
      if (stag)
        for (const s of [-1, 1]) {
          const beam: Vec[] = [
            [s * 0.024, 0.3, 0.12],
            [s * 0.066, 0.355, 0.075],
            [s * 0.125, 0.425, 0.05],
            [s * 0.138, 0.505, 0.08],
            [s * 0.108, 0.565, 0.12],
          ]
          limb(
            k,
            beam.map((p, i) => ({ p, r: 0.014 - i * 0.0024 })),
            fine ? 6 : 3,
            beam.map((_, i) => blend(paint(0x6e4c30), cream, i / 5))
          )
          for (const [i, tip] of [
            [1, [s * 0.075, 0.38, 0.165]],
            [2, [s * 0.145, 0.47, 0.145]],
            [3, [s * 0.18, 0.565, 0.055]],
          ] as [number, Vec][])
            k.tube(beam[i], tip, 0.0085, 0.002, 0xa58560, Skin.Plain, fine ? 5 : 3)
        }
      if (!fine) return
      eyes(k, 0.043, 0.272, 0.165, 0.0095, scaled(coat, 0.6))
      for (const s of [-1, 1]) ear(k, s, 0.295, 0.105, 0.105, 0.05, 0.03, coat, 0.03)
    },
    fore: (k, f) => leg(k, f, 0.41, 0.0165, false, coat, scaled(coat, 0.8), black, 1.9),
    hind: (k, f) => leg(k, f, 0.42, 0.017, true, coat, scaled(coat, 0.8), black, 3),
    tail: (k, f) =>
      limb(
        k,
        [
          { p: [0, 0, 0.02], r: 0.018 },
          { p: [0, -0.025, -0.03], r: 0.022 },
          { p: [0, -0.09, -0.035], r: 0.003 },
        ],
        f ? 6 : 3,
        [coat, cream, cream],
        Skin.Plaster
      ),
  }
}
export const beasts = {
  cow: cow(0),
  heifer: cow(1),
  sheep: sheep(0),
  blackSheep: sheep(1),
  goat: goat(),
  pig: pig(),
  dog: dog(),
  cat: cat(),
  stag: deer(true),
  doe: deer(false),
}

// ------------------------------------------------------------------ birds

const comb = paint(0xc5281f),
  beak = paint(0xe0a440),
  shank = paint(0xd79a3c)
export interface Fowl {
  body: (k: Kit, fine: boolean) => void
  head: (k: Kit, fine: boolean) => void
  neck: [number, number]
  /** Hips: half width, height, distance. None while it swims. */
  leg?: [number, number, number]
  peck: number
}
function folded(
  k: Kit,
  s: number,
  y: number,
  z: number,
  l: number,
  w: number,
  out: number,
  tones: Vec[],
  fine: boolean
) {
  // Rows of feathers lie around the flank like shingles, coverts on top.
  const rows = fine ? 5 : 2
  for (let i = 0; i < rows; i++) {
    const t = i / (rows - 1),
      a = mix(1.02, -0.42, t)
    const c = tones[Math.min(tones.length - 1, Math.floor(t * tones.length))]
    const at = (reach: number, dz: number, lift = 0): Vec => [
      s * (out * Math.cos(a) * reach + 0.002 * (rows - i)),
      y + w * 0.72 * Math.sin(a) * reach + lift,
      z + dz * l,
    ]
    blade(
      k,
      [
        at(0.9, 0.5 - 0.1 * Math.abs(t - 0.4)),
        at(1.08, 0.24),
        at(1.05, -0.16, w * 0.04),
        at(0.62, -0.46 - 0.12 * (1 - Math.abs(t - 0.45) * 2), w * 0.26 * (1 - 0.3 * t)),
      ],
      [-Math.sin(a) * s, Math.cos(a), 0],
      [w * 0.14, w * 0.27, w * 0.25, w * 0.04],
      scaled(c, 1.06),
      scaled(c, 0.84),
      0
    )
  }
}
function chicken(kind: number): Fowl {
  // 0 russet hen, 1 pale speckled hen, 2 rooster.
  const main = paint([0xa65c2c, 0xe6dccb, 0x8f3d1d][kind]),
    neck = paint([0xc98645, 0xf4eee0, 0xd98a34][kind]),
    tip = paint([0x5b2f1c, 0x5d564f, 0x1d3a35][kind])
  const up = kind === 2 ? 1.16 : 1
  return {
    neck: [0.185 * up, 0.088],
    leg: [0.034, 0.1 * up, 0.004],
    peck: 1.95,
    body(k, fine) {
      hide(
        k,
        [
          { z: -0.135, y: 0.222, w: 0.014, h: 0.02 },
          { z: -0.1, y: 0.2, w: 0.045, h: 0.047 },
          { z: -0.045, y: 0.165, w: 0.072, h: 0.068 },
          { z: 0.02, y: 0.148, w: 0.08, h: 0.075 },
          { z: 0.075, y: 0.156, w: 0.064, h: 0.07 },
          { z: 0.112, y: 0.178, w: 0.036, h: 0.046 },
        ].map(r => ({ ...r, y: r.y * up })),
        fine,
        p => {
          const flake = noise3([p[0] * 1.4, p[1] * 1.4, p[2] * 0.8], 58, kind)
          return blend(
            main,
            kind === 2 && p[2] > 0.02 ? tip : tip,
            clamp((flake - (kind === 1 ? 0.62 : 0.68)) * 3.4) * 0.72
          )
        },
        12
      )
      for (const s of [-1, 1])
        folded(k, s, 0.17 * up, -0.012, 0.15, 0.094, 0.079, [scaled(main, 1.08), main, blend(main, tip, 0.55)], fine)
      const plumes = kind === 2 ? (fine ? 9 : 3) : fine ? 7 : 3
      for (let i = 0; i < plumes; i++) {
        const a = i - (plumes - 1) / 2,
          out = Math.abs(a) / plumes
        if (kind === 2) {
          // Long sickles rise and fall over in an arc.
          const l = 1.12 - out * 0.7
          blade(
            k,
            [
              [a * 0.004, 0.235, -0.115],
              [a * 0.007, 0.235 + 0.115 * l, -0.16],
              [a * 0.01, 0.235 + 0.15 * l, -0.225],
              [a * 0.013, 0.235 + 0.1 * l, -0.29],
              [a * 0.014, 0.235 + 0.005 * l, -0.31],
            ],
            unit([0.75, 0.2, 0.3 * Math.sign(a)]),
            [0.012, 0.018, 0.017, 0.012, 0.002],
            tip,
            i % 3 ? paint(0x2f6153) : paint(0x24304a)
          )
        } else
          blade(
            k,
            [
              [a * 0.005, 0.212, -0.105],
              [a * 0.011, 0.262 - out * 0.05, -0.155],
              [a * 0.016, 0.3 - out * 0.09, -0.188],
            ],
            unit([0.4, 0.55, 0.75 * Math.sign(a || 1)]),
            [0.014, 0.02, 0.012],
            blend(main, tip, 0.4),
            tip
          )
      }
    },
    head(k, fine) {
      hide(
        k,
        [
          { z: -0.03, y: -0.028, w: 0.054, h: 0.062 },
          { z: 0.0, y: 0.03, w: 0.042, h: 0.046 },
          { z: 0.022, y: 0.082, w: 0.027, h: 0.029 },
          { z: 0.035, y: 0.112, w: 0.026, h: 0.026 },
          { z: 0.06, y: 0.12, w: 0.021, h: 0.019 },
          { z: 0.07, y: 0.12, w: 0.012, h: 0.01 },
        ],
        fine,
        p =>
          p[2] > 0.045 && p[1] < 0.125
            ? comb
            : scaled(neck, p[1] > 0.085 ? 0.98 : 0.78 + 0.45 * noise3([p[0] * 3, p[1] * 0.5, p[2] * 3], 30, 2)),
        10
      )
      limb(
        k,
        [
          { p: [0, 0.119, 0.066], r: 0.01 },
          { p: [0, 0.117, 0.085], r: 0.006 },
          { p: [0, 0.111, 0.098], r: 0.001 },
        ],
        fine ? 6 : 3,
        [beak, beak, scaled(beak, 0.7)]
      )
      const h = kind === 2 ? 0.034 : 0.02
      const teeth = fine ? 5 : 1
      for (let i = 0; i < teeth; i++) {
        const z = fine ? 0.068 - i * 0.0135 : 0.045,
          t = 1 - Math.abs(i - 1.8) * 0.22
        orb(k, [0, 0.139 + h * 0.4 * t, z - i * 0.001], [0.0052, h * t, fine ? 0.0088 : 0.03], comb, 0)
      }
      if (!fine) return
      for (const s of [-1, 1]) orb(k, [s * 0.008, 0.094 - h * 0.35, 0.068], [0.006, 0.011 + h * 0.4, 0.008], comb, 0)
      eyes(k, 0.022, 0.123, 0.052, 0.0052, paint(0xe0912f))
    },
  }
}
function goose(): Fowl {
  const white = paint(0xf3eee2),
    grey = paint(0xb9b2a6)
  return {
    neck: [0.25, 0.115],
    leg: [0.045, 0.115, -0.01],
    peck: 1.75,
    body(k, fine) {
      hide(
        k,
        [
          { z: -0.23, y: 0.245, w: 0.012, h: 0.012 },
          { z: -0.17, y: 0.225, w: 0.055, h: 0.045 },
          { z: -0.07, y: 0.195, w: 0.096, h: 0.088 },
          { z: 0.04, y: 0.19, w: 0.1, h: 0.098 },
          { z: 0.12, y: 0.215, w: 0.072, h: 0.082 },
          { z: 0.165, y: 0.24, w: 0.038, h: 0.05 },
        ],
        fine,
        (p, up) => blend(white, grey, clamp((noise3(p, 24, 3) - 0.6) * 1.5) + (up < -0.6 ? 0.2 : 0)),
        12
      )
      for (const s of [-1, 1]) folded(k, s, 0.215, -0.035, 0.27, 0.115, 0.1, [white, white, grey], fine)
    },
    head(k, fine) {
      hide(
        k,
        [
          { z: -0.04, y: -0.045, w: 0.058, h: 0.075 },
          { z: 0.012, y: 0.02, w: 0.036, h: 0.043 },
          { z: 0.02, y: 0.1, w: 0.024, h: 0.026 },
          { z: 0.022, y: 0.18, w: 0.022, h: 0.024 },
          { z: 0.04, y: 0.222, w: 0.028, h: 0.03 },
          { z: 0.078, y: 0.225, w: 0.022, h: 0.022 },
          { z: 0.092, y: 0.222, w: 0.014, h: 0.014 },
        ],
        fine,
        () => white,
        10
      )
      limb(
        k,
        [
          { p: [0, 0.222, 0.082], r: 0.017, s: 0.016 },
          { p: [0, 0.212, 0.115], r: 0.013, s: 0.009 },
          { p: [0, 0.206, 0.135], r: 0.006, s: 0.004 },
        ],
        fine ? 7 : 3,
        0xe18a33
      )
      if (fine) eyes(k, 0.023, 0.234, 0.06, 0.0052, paint(0xd98b3a))
    },
  }
}
function duck(drake: boolean): Fowl {
  const flank = paint(drake ? 0xc9c4b8 : 0xa07a50),
    back = paint(drake ? 0x7c7267 : 0x7a5838),
    head = paint(drake ? 0x1f5a43 : 0x8c6a47),
    breast = paint(drake ? 0x6d3a26 : 0x9a7048)
  return {
    neck: [0.075, 0.082],
    peck: 1.2,
    body(k, fine) {
      hide(
        k,
        [
          { z: -0.165, y: 0.075, w: 0.012, h: 0.01 },
          { z: -0.12, y: 0.052, w: 0.045, h: 0.032 },
          { z: -0.045, y: 0.032, w: 0.074, h: 0.06 },
          { z: 0.04, y: 0.03, w: 0.074, h: 0.064 },
          { z: 0.1, y: 0.045, w: 0.05, h: 0.052 },
          { z: 0.125, y: 0.055, w: 0.024, h: 0.03 },
        ],
        fine,
        (p, up) => {
          if (p[2] < -0.12) return drake ? black : back
          const c = p[2] > 0.055 ? breast : up > 0.55 ? back : flank
          return drake ? c : blend(c, paint(0x4b3524), clamp((noise3(p, 50, 2) - 0.55) * 3))
        },
        12
      )
      for (const s of [-1, 1])
        folded(k, s, 0.055, -0.03, 0.18, 0.07, 0.073, [back, paint(drake ? 0x3f62a3 : 0x5d6f9d), flank], fine)
      if (drake)
        blade(
          k,
          [
            [0, 0.085, -0.145],
            [0, 0.115, -0.165],
            [0, 0.12, -0.14],
          ],
          [1, 0, 0],
          [0.012, 0.01, 0.002],
          black
        )
    },
    head(k, fine) {
      hide(
        k,
        [
          { z: -0.02, y: -0.03, w: 0.036, h: 0.04 },
          { z: 0.0, y: 0.02, w: 0.024, h: 0.026 },
          { z: 0.012, y: 0.05, w: 0.025, h: 0.026 },
          { z: 0.035, y: 0.075, w: 0.029, h: 0.029 },
          { z: 0.06, y: 0.072, w: 0.02, h: 0.02 },
          { z: 0.068, y: 0.068, w: 0.012, h: 0.012 },
        ],
        fine,
        p => (drake && p[1] > 0.012 && p[1] < 0.026 ? cream : p[1] < 0.014 ? breast : head),
        10
      )
      limb(
        k,
        [
          { p: [0, 0.068, 0.058], r: 0.014, s: 0.011 },
          { p: [0, 0.06, 0.09], r: 0.012, s: 0.005 },
          { p: [0, 0.058, 0.108], r: 0.009, s: 0.003 },
        ],
        fine ? 6 : 3,
        drake ? 0xd8b23e : 0xb8773a
      )
      if (fine) eyes(k, 0.026, 0.084, 0.048, 0.0045)
    },
  }
}
export const fowls = {
  hen: chicken(0),
  speckled: chicken(1),
  rooster: chicken(2),
  goose: goose(),
  drake: duck(true),
  duck: duck(false),
}

/** Bare shank with three spread toes and a spur behind. */
export function shankFoot(k: Kit, l: number, web = false) {
  const c = web ? paint(0xe08b35) : shank
  limb(
    k,
    [
      { p: [0, l * 0.14, -0.004], r: l * 0.2 },
      { p: [0, -l * 0.28, 0.006], r: l * 0.085 },
      { p: [0, -l * 0.95, -0.004], r: l * 0.06 },
    ],
    5,
    [scaled(c, 0.72), c, c]
  )
  const reach = l * 0.52
  for (const a of [-0.55, 0, 0.55, Math.PI])
    k.beam(
      [0, -l * 0.94, -0.004],
      [Math.sin(a) * reach * (a > 3 ? 0.6 : 1), -l * 0.97, Math.cos(a) * reach * (a > 3 ? 0.55 : 1)],
      l * 0.07,
      0xcd9038
    )
  if (web)
    for (const s of [-1, 1])
      k.tri(
        [0, -l * 0.95, 0],
        [s * Math.sin(0.55) * reach, -l * 0.97, Math.cos(0.55) * reach],
        [0, -l * 0.97, reach],
        0xd9822f
      )
}
/** An open wing with fingered primaries. The pivot is the shoulder. */
export function wing(k: Kit, s: number, l: number, w: number, tone: number, tip: number, fingers = 6) {
  const a = paint(tone),
    b = paint(tip)
  blade(
    k,
    [
      [0, 0, 0],
      [s * l * 0.24, 0.012, w * 0.13],
      [s * l * 0.52, 0.01, w * 0.16],
    ],
    [0, 0, 1],
    [w * 0.52, w * 0.5, w * 0.36],
    a,
    b,
    0.05
  )
  for (let i = 0; i < fingers; i++) {
    const t = i / (fingers - 1),
      r = mix(1.5, 0.08, t)
    const x = s * l * mix(0.24, 0.5, t),
      z = w * mix(-0.12, 0.2, t)
    const reach = l * mix(0.24, 0.52, t)
    blade(
      k,
      [
        [x, 0.004 + t * 0.004, z],
        [x + s * Math.cos(r) * reach * 0.6, 0.006, z - Math.sin(r) * reach * 0.6],
        [x + s * Math.cos(r + 0.1) * reach, 0.002, z - Math.sin(r + 0.1) * reach],
      ],
      [Math.sin(r) * s, 0, Math.cos(r)],
      [w * 0.13, w * 0.13, w * 0.03],
      b,
      scaled(b, 0.8),
      0.05
    )
  }
}
export function crow(k: Kit, perched: boolean) {
  const ink = paint(0x2b2d36)
  hide(
    k,
    [
      { z: -0.1, y: 0.062, w: 0.012, h: 0.01 },
      { z: -0.05, y: 0.07, w: 0.033, h: 0.032 },
      { z: 0.02, y: 0.078, w: 0.04, h: 0.041 },
      { z: 0.07, y: 0.1, w: 0.028, h: 0.031 },
      { z: 0.1, y: 0.12, w: 0.026, h: 0.026 },
      { z: 0.125, y: 0.12, w: 0.014, h: 0.013 },
    ],
    true,
    (_, up) => blend(ink, paint(0x4a5672), clamp(up) * 0.5),
    9
  )
  limb(
    k,
    [
      { p: [0, 0.12, 0.12], r: 0.011 },
      { p: [0, 0.114, 0.155], r: 0.007 },
      { p: [0, 0.105, 0.172], r: 0.001 },
    ],
    5,
    0x3a3a3e
  )
  eyes(k, 0.023, 0.128, 0.108, 0.0045)
  for (let i = -2; i <= 2; i++)
    blade(
      k,
      [
        [i * 0.005, 0.066, -0.08],
        [i * 0.011, 0.057, -0.13],
        [i * 0.017, 0.049, -0.175 + Math.abs(i) * 0.008],
      ],
      [1, 0, 0],
      [0.009, 0.012, 0.007],
      ink
    )
  if (!perched) return
  for (const s of [-1, 1]) {
    folded(k, s, 0.087, -0.03, 0.17, 0.056, 0.041, [paint(0x3b4152), ink], true)
    k.tube([s * 0.017, 0.045, 0.01], [s * 0.019, 0.004, 0.018], 0.005, 0.004, 0x3a3a3e, Skin.Plain, 4)
    for (const a of [-0.5, 0, 0.5])
      k.beam(
        [s * 0.019, 0.005, 0.016],
        [s * 0.019 + Math.sin(a) * 0.024, 0.004, 0.016 + Math.cos(a) * 0.024],
        0.004,
        0x3a3a3e
      )
  }
}
export function swallow(k: Kit) {
  const blue = paint(0x27375a)
  hide(
    k,
    [
      { z: -0.05, y: 0, w: 0.006, h: 0.005 },
      { z: -0.01, y: 0, w: 0.016, h: 0.014 },
      { z: 0.03, y: 0.001, w: 0.017, h: 0.016 },
      { z: 0.055, y: 0.004, w: 0.012, h: 0.012 },
      { z: 0.068, y: 0.003, w: 0.004, h: 0.003 },
    ],
    true,
    (p, up) => (up > -0.2 ? blue : p[2] > 0.04 ? paint(0x9c4a2c) : cream),
    7
  )
  for (const s of [-1, 1])
    blade(
      k,
      [
        [s * 0.003, 0, -0.04],
        [s * 0.013, 0, -0.08],
        [s * 0.026, 0, -0.13],
      ],
      [1, 0, 0],
      [0.006, 0.005, 0.001],
      blue
    )
}
export function fish(k: Kit) {
  hide(
    k,
    [
      { z: -0.1, y: 0, w: 0.006, h: 0.012 },
      { z: -0.05, y: 0, w: 0.014, h: 0.022 },
      { z: 0.02, y: 0, w: 0.021, h: 0.034 },
      { z: 0.07, y: 0, w: 0.016, h: 0.025 },
      { z: 0.1, y: -0.002, w: 0.006, h: 0.008 },
    ],
    true,
    (_, up) => blend(paint(0xdfe3dc), paint(0x5f7468), smooth(clamp(up * 1.6 + 0.4))),
    8,
    Skin.Plain
  )
  const fin = paint(0xb06a45)
  for (const s of [-1, 1])
    blade(
      k,
      [
        [0, 0, -0.095],
        [0, s * 0.022, -0.125],
        [0, s * 0.036, -0.155],
      ],
      [0, 0.3, 1],
      [0.008, 0.012, 0.003],
      fin
    )
  blade(
    k,
    [
      [0, 0.03, 0.03],
      [0, 0.05, 0.0],
      [0, 0.045, -0.03],
    ],
    [0, 0.3, 1],
    [0.008, 0.012, 0.003],
    fin
  )
}
export function duckling(k: Kit) {
  const down = paint(0xe2bd55)
  orb(k, [0, 0.022, -0.008], [0.026, 0.024, 0.036], down, 2, Skin.Plaster)
  orb(k, [0, 0.056, 0.022], [0.018, 0.017, 0.019], scaled(down, 1.05), 1, Skin.Plaster)
  k.beam([0, 0.053, 0.036], [0, 0.05, 0.05], 0.007, 0x8a5b2e)
  eyes(k, 0.016, 0.06, 0.03, 0.003)
}
/** The whole animal in one piece, for everything further away. */
export function statue(k: Kit, a: Beast | Fowl, fine = false) {
  a.body(k, fine)
  const [y, z] = a.neck
  k.at(0, y, z, 0, () => a.head(k, fine))
  if ('legs' in a) {
    a.legs.forEach(([x, hy, hz], i) => {
      for (const s of [-1, 1]) k.at(s * x, hy, hz, 0, () => (i ? a.hind : a.fore)(k, fine))
    })
    if (a.tail) k.at(0, a.rump[0], a.rump[1], 0, () => a.tail!(k, fine))
  } else if (a.leg) {
    const [x, hy, hz] = a.leg
    for (const s of [-1, 1])
      if (fine) k.at(s * x, hy, hz, 0, () => shankFoot(k, hy, a === fowls.goose))
      else k.beam([s * x, hy, hz], [s * x, 0, hz], hy * 0.12, 0xcd9038)
  }
}
