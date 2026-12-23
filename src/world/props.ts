import { Kit, type Vec } from './kit'
import { Skin } from './materials'
import { Dark, Gold, Metal, Oak, Straw, Wood, tint } from './palette'
import { Random, tau } from './random'
import { ball, blend, limb, noise3, paint, relief, scaled, turned, weave } from './sculpt'
import { clamp } from '../state'
import { wear } from './shingles'

// Things that stand, lean and lie about in a yard. Everything keeps a
// recognisable outline from afar. Stalks, stitches and chips are `finish`
// work and exist only while somebody is close enough to see them.
const zigzag = (n: number) => Math.abs((((n % 2) + 2) % 2) - 1)
/** Rough boards need no worn arris, the gaps between them carry the relief. */
export function rough(build: () => void) {
  const soft = Kit.soft
  Kit.soft = false
  build()
  Kit.soft = soft
}

/** Coopered staves with a belly, a sunken head and four iron hoops. */
export function barrel(m: Kit, x: number, y: number, z: number, s = 1, tone = Oak) {
  m.thing('barrel', () => {
    const seed = Math.sin(x * 31 + z * 17 + y * 5) * 9
    const wood = paint(tone),
      dark = scaled(wood, 0.45)
    const r = (h: number) => 0.146 + 0.026 * (1 - (2 * h - 1) ** 2)
    const h = 0.462
    const rows = [0, 0.16, 0.5, 0.84, 1]
    const n = 14
    turned(
      m,
      [x, y, z],
      [
        ...rows.map((t): [number, number] => [r(t) * s, t * h * s]),
        [r(1) * 0.87 * s, h * s],
        [r(1) * 0.85 * s, (h - 0.028) * s],
      ],
      n,
      (row, i) => {
        const stave = 0.86 + 0.24 * zigzag(i * 0.37 + seed)
        const c = scaled(wood, stave * [0.62, 0.9, 1.04, 1.02, 1.12, 1.2, 0.72][row])
        return row === 5 ? blend(c, dark, 0.15) : c
      },
      {
        skin: Skin.Board,
        crease: 0.6,
        cap: true,
        uv: (row, i) => [0.1 + 0.8 * [0, 0.16, 0.5, 0.84, 1, 0.98, 0.9][row], zigzag(1 + i / 7)],
      }
    )
    for (const [t, w] of [
      [0.055, 0.032],
      [0.25, 0.022],
      [0.75, 0.022],
      [0.945, 0.032],
    ]) {
      const a = r(t - w / 2) + 0.007,
        b = r(t + w / 2) + 0.007
      turned(
        m,
        [x, y, z],
        [
          [a * s, (t * h - w / 2) * s],
          [b * s, (t * h + w / 2) * s],
        ],
        n,
        (row, i) => scaled(paint(0x59524c), (row ? 1.16 : 0.8) * (0.9 + 0.2 * zigzag(i * 0.71 + seed)))
      )
    }
  })
}

/** A crate of rough slats around a dark hollow. */
export function crate(m: Kit, x: number, y: number, z: number, s = 1) {
  m.thing('crate', () => {
    const r = new Random(Math.abs(Math.round(x * 877 + z * 311 + s * 97)) + 3)
    const w = 0.36 * s,
      h = 0.26 * s,
      d = 0.28 * s
    m.at(x, y, z, r.n(-0.03, 0.03), () =>
      rough(() => {
        m.box(0, h * 0.5, 0, w * 0.9, h * 0.94, d * 0.9, 0x2f2018, Skin.Plain, 0.6)
        for (const a of [-1, 1]) {
          for (let i = 0; i < 3; i++) {
            const v = h * (0.17 + i * 0.33) + r.n(-0.006, 0.006) * s,
              t = h * 0.29 * r.n(0.93, 1.06)
            m.box(0, v, a * d * 0.485, w * r.n(0.98, 1.03), t, 0.013 * s, tint(Oak, r.n(0.82, 1.2)), Skin.Wood, 0.86)
            m.box(a * w * 0.475, v, 0, 0.013 * s, t, d * r.n(0.94, 0.99), tint(Oak, r.n(0.82, 1.2)), Skin.Wood, 0.86)
          }
          for (const b of [-1, 1])
            m.box(a * w * 0.45, h * 0.51, b * d * 0.505, 0.034 * s, h * 1.03, 0.018 * s, Wood, Skin.Wood, 0.8)
        }
        for (let i = 0; i < 3; i++)
          m.box(
            0,
            h + r.n(0.006, 0.013) * s,
            d * (i - 1) * 0.345,
            w * r.n(1, 1.05),
            0.013 * s,
            d * 0.3,
            tint(Oak, r.n(0.9, 1.22)),
            Skin.Wood
          )
      })
    )
  })
}

/** A filled sack, slumped to one side, with a tied neck and a ruffle: 0.75 m
 * tall and half a metre across, what a man still carries on his back. */
const girth = 0.66,
  tall = 0.82
/** Height of the tied neck of a full sack, where a fist takes hold of it. */
export const neck = 0.383 * tall
export function sack(
  m: Kit,
  x: number,
  y: number,
  z: number,
  s = 1,
  o: { tone?: number; lean?: number; yaw?: number; open?: number } = {}
) {
  m.thing('sack', () => {
    const { tone = 0xc9b083, lean = 0.05, yaw = x * 7 + z * 13, open } = o
    const cloth = paint(tone)
    const seed = x * 3.7 + z * 5.1
    const rows = (
      open
        ? [
            [0.13, 0],
            [0.178, 0.05],
            [0.19, 0.15],
            [0.172, 0.27],
            [0.166, 0.34],
            [0.186, 0.365],
            [0.18, 0.335],
            [0.15, 0.325],
          ]
        : [
            [0.12, 0],
            [0.176, 0.045],
            [0.192, 0.14],
            [0.172, 0.25],
            [0.12, 0.335],
            [0.052, 0.385],
            [0.04, 0.402],
            [0.075, 0.45],
            [0.062, 0.462],
          ]
    ).map(([r, h]): [number, number] => [r * girth, h * tall])
    const fold = (row: number, a: number) =>
      girth *
      (open ? 0.012 : [0.012, 0.012, 0.014, 0.028, 0.044, 0.02, 0.014, 0.036, 0.034][row]) *
      Math.sin(a * 6 + seed * 4 + Math.sin(a * 2) * 1.3)
    const c = Math.cos(yaw),
      q = Math.sin(yaw)
    turned(
      m,
      [x, y, z],
      rows,
      16,
      (row, i) => {
        const a = (i * tau) / 16
        const crease = fold(row, a) * 7
        const light = [0.52, 0.8, 0.98, 1, 0.97, 0.8, 0.62, 1.05, 0.7][row]
        if (open && row === 7) return scaled(paint(open), 1)
        return scaled(cloth, light * (0.95 + crease) * (0.9 + 0.18 * noise3([a, row, seed], 1.3)))
      },
      {
        skin: Skin.Fabric,
        crease: -0.2,
        cap: true,
        uv: (row, i) => [zigzag(i / 8), 0.06 + (row / rows.length) * 0.85],
        warp: ([px, py, pz], row, a) => {
          const l = 1 + fold(row, a) / (0.17 * girth),
            t = py / (0.42 * tall)
          const u = px * l * 1.08 + lean * girth * t * t * 1.6,
            v = pz * l * 0.86 + 0.02 * t * Math.sin(seed)
          const h = py * (1 - 0.1 * Math.sin(a + seed)) - (row > 1 ? Math.abs(u) * 0.06 : 0)
          return [(u * c + v * q) * s, h * s, (v * c - u * q) * s]
        },
      }
    )
    if (open) return
    const t = 0.392 / 0.42
    const u = lean * girth * t * t * 1.6
    turned(
      m,
      [x + u * c * s, y + neck * s, z - u * q * s],
      [
        [0.034 * s, 0],
        [0.034 * s, 0.018 * s],
      ],
      9,
      0x6e4a2b
    )
  })
}

const wicker = [paint(0xa9743f), paint(0x7c4f2b), paint(0xc79a5c)]
/** Woven willow, 0.45 m across. Neighbouring rods pass in front and behind
 * the stakes. */
export function basket(m: Kit, x: number, y: number, z: number, size = 1, handle = true) {
  const s = size * 0.62
  m.thing('basket', () => {
    const rows = 6,
      n = 18
    turned(
      m,
      [x, y, z],
      [
        ...Array.from({ length: rows }, (_, i): [number, number] => [
          (0.115 + 0.055 * Math.sin((i / rows) * 1.7)) * s,
          i * 0.034 * s,
        ]),
        [0.182 * s, 0.182 * s],
        [0.176 * s, 0.2 * s],
        [0.155 * s, 0.185 * s],
        [0.12 * s, 0.09 * s],
      ],
      n,
      (row, i) =>
        row > 6
          ? scaled(wicker[0], row > 7 ? 0.6 : 1.25)
          : scaled(wicker[row % 2 ? 2 : i % 3 ? 0 : 1], 0.8 + row * 0.08),
      {
        crease: 0.93,
        skin: Skin.Fabric,
        cap: true,
        warp: ([a, b, c], row, t) => {
          // Withies lie in rings, the stakes press through every third time.
          const w = row < 7 ? 1 + (row % 2 ? 0.05 : -0.035) + (Math.round((t * n) / tau) % 3 ? 0 : 0.02) : 1
          return [a * w, b, c * w]
        },
      }
    )
    if (handle)
      limb(
        m,
        Array.from({ length: 7 }, (_, i) => {
          const a = (i * Math.PI) / 6
          return { p: [x + Math.cos(a) * 0.17 * s, y + (0.17 + Math.sin(a) * 0.17) * s, z], r: 0.016 * s }
        }),
        5,
        0x94622f
      )
  })
}

/** A coopered pail, 0.3 m across and as tall, two iron hoops. */
export function bucket(m: Kit, x: number, y: number, z: number, s = 1, water = true) {
  m.thing('bucket', () => {
    turned(
      m,
      [x, y, z],
      [
        [0.056 * s, 0],
        [0.076 * s, 0.15 * s],
        [0.068 * s, 0.15 * s],
        [0.064 * s, 0.115 * s],
      ],
      12,
      (row, i) =>
        scaled(paint(row === 3 && water ? 0x4a6a78 : Oak), [0.6, 1.05, 1.2, 0.8][row] * (0.92 + 0.16 * (i % 2))),
      { cap: true, skin: Skin.Wood, uv: (row, i) => [0.2 + 0.2 * row, zigzag(i / 6)] }
    )
    for (const h of [0.025, 0.11])
      turned(
        m,
        [x, y + h * s, z],
        [
          [(0.0585 + h * 0.135) * s, 0],
          [(0.0605 + h * 0.135) * s, 0.012 * s],
        ],
        12,
        0x5b5651
      )
  })
}

/** Rope between two points. The slack is measured in metres. */
export function rope(m: Kit, a: Vec, b: Vec, r = 0.013, slack = 0, tone = 0xb79a68) {
  const n = slack ? 6 : 1
  limb(
    m,
    Array.from({ length: n + 1 }, (_, i) => {
      const t = i / n
      const p = blend(a, b, t)
      p[1] -= slack * 4 * t * (1 - t)
      return { p, r }
    }),
    5,
    tone
  )
}
/** A ladder of two split poles, 0.45 m wide, rungs a foot apart. */
export function ladder(m: Kit, foot: Vec, head: Vec, w = 0.22, tone = 0x8d6a41) {
  m.thing('ladder', () => {
    const dx = head[0] - foot[0],
      dz = head[2] - foot[2],
      l = Math.hypot(...head.map((v, i) => v - foot[i]))
    const flat = Math.hypot(dx, dz) || 1
    const sx = (dz / flat) * w * 0.5,
      sz = (-dx / flat) * w * 0.5
    for (const q of [-1, 1])
      limb(
        m,
        [0, 0.5, 1].map(t => ({
          p: [
            foot[0] + dx * t + sx * q * (1.08 - 0.16 * t),
            foot[1] + (head[1] - foot[1]) * t,
            foot[2] + dz * t + sz * q * (1.08 - 0.16 * t) + 0.012 * Math.sin(t * 5 + q),
          ],
          r: 0.022 - 0.004 * t,
        })),
        6,
        tint(tone, q > 0 ? 1 : 0.88),
        Skin.Wood
      )
    const n = Math.max(3, Math.round(l / 0.15))
    for (let i = 1; i < n; i++) {
      const t = i / n,
        k = 1.2 - 0.12 * t
      const p: Vec = [foot[0] + dx * t, foot[1] + (head[1] - foot[1]) * t, foot[2] + dz * t]
      m.tube(
        [p[0] - sx * k, p[1], p[2] - sz * k],
        [p[0] + sx * k, p[1] + 0.006, p[2] + sz * k],
        0.011,
        0.011,
        tint(tone, 1.15),
        Skin.Wood,
        5
      )
    }
  })
}

export type Implement = 'pick' | 'shovel' | 'rake' | 'fork' | 'scythe' | 'broom' | 'axe' | 'hammer'
/** A tool that somebody has leaned against a wall or left in the grass. */
export function implement(m: Kit, kind: Implement, foot: Vec, head: Vec) {
  m.thing('tool', () => {
    const at = (t: number, dx = 0, dy = 0, dz = 0): Vec => {
      const p = blend(foot, head, t)
      return [p[0] + dx, p[1] + dy, p[2] + dz]
    }
    const ash = 0xa07c4e,
      steel = 0x7d7f80
    limb(
      m,
      [0, 0.45, 1].map((t, i) => ({ p: at(t, i === 1 ? 0.007 : 0), r: 0.015 })),
      6,
      ash,
      Skin.Wood
    )
    if (kind === 'pick') {
      limb(
        m,
        [
          { p: at(1, -0.2, -0.06), r: 0.006 },
          { p: at(1, -0.09, 0), r: 0.02 },
          { p: at(1, 0, 0.018), r: 0.028 },
          { p: at(1, 0.09, 0), r: 0.02 },
          { p: at(1, 0.2, -0.06), r: 0.01, s: 0.024 },
        ],
        6,
        steel
      )
    } else if (kind === 'axe') {
      m.box(...at(0.97), 0.05, 0.06, 0.03, 0x55565a)
      m.quad(
        at(0.97, 0.02, -0.03, 0.012),
        at(0.97, 0.12, -0.065, 0.002),
        at(0.97, 0.12, 0.055, 0.002),
        at(0.97, 0.02, 0.03, 0.012),
        steel
      )
      m.quad(
        at(0.97, 0.02, -0.03, -0.012),
        at(0.97, 0.12, -0.065, 0.002),
        at(0.97, 0.12, 0.055, 0.002),
        at(0.97, 0.02, 0.03, -0.012),
        steel
      )
    } else if (kind === 'hammer') m.box(...at(1), 0.17, 0.075, 0.075, 0x5c5d61)
    else if (kind === 'shovel') {
      limb(
        m,
        [
          { p: at(1, 0, -0.03), r: 0.018 },
          { p: at(1, 0, 0.04), r: 0.072, s: 0.013 },
          { p: at(1, 0, 0.15), r: 0.078, s: 0.01 },
          { p: at(1, 0, 0.21), r: 0.03, s: 0.006 },
        ],
        8,
        steel
      )
    } else if (kind === 'broom') {
      for (let i = 0; i < 9; i++) {
        const a = (i * tau) / 9
        m.tube(
          at(1, 0, -0.05),
          at(1, Math.sin(a) * 0.06, 0.24 + 0.03 * Math.cos(i * 5), Math.cos(a) * 0.045),
          0.02,
          0.009,
          tint(0x8f6a33, 0.85 + 0.05 * (i % 5)),
          Skin.Plain,
          4,
          false
        )
      }
    } else if (kind === 'scythe') {
      limb(
        m,
        [0, 1, 2, 3, 4].map(i => ({
          p: at(1, 0.11 * i, 0.012 * i - 0.011 * i * i, 0.01 * i * i),
          r: 0.004,
          s: 0.026 - 0.0055 * i,
        })),
        5,
        0x9a9c9d
      )
      m.tube(at(0.55), at(0.55, 0.09, 0.02, 0.04), 0.012, 0.012, ash, Skin.Wood, 5)
    } else {
      const n = kind === 'rake' ? 7 : 3,
        w = kind === 'rake' ? 0.17 : 0.07
      m.tube(at(1, -w), at(1, w), 0.014, 0.014, kind === 'rake' ? ash : steel, Skin.Plain, 6)
      for (let i = 0; i < n; i++) {
        const u = ((i / (n - 1)) * 2 - 1) * w * 0.94
        if (kind === 'rake') m.tube(at(1, u), at(1, u, 0, 0.07), 0.008, 0.005, ash, Skin.Plain, 4)
        else m.tube(at(1, u), at(1, u * 0.9, 0.2, 0.02), 0.009, 0.004, steel, Skin.Plain, 5)
      }
    }
  })
}

/** A felled trunk with bark, a slight bend and yearly rings on its ends. */
export function log(m: Kit, a: Vec, b: Vec, r: number, seed = 1, sides = 9, pale = false) {
  const rnd = new Random(Math.round(Math.abs(seed) * 919 + 7))
  const dir = scaled([b[0] - a[0], b[1] - a[1], b[2] - a[2]], 1 / Math.hypot(b[0] - a[0], b[1] - a[1], b[2] - a[2]))
  const u: Vec = Math.abs(dir[1]) > 0.9 ? [1, 0, 0] : scaled([dir[2], 0, -dir[0]], 1 / Math.hypot(dir[0], dir[2])),
    v: Vec = [dir[1] * u[2] - dir[2] * u[1], dir[2] * u[0] - dir[0] * u[2], dir[0] * u[1] - dir[1] * u[0]]
  const bark = paint(tint(pale ? 0x8f7f69 : 0x65462e, rnd.n(0.84, 1.16)))
  const jag = Array.from({ length: sides }, () => rnd.n(0.93, 1.07))
  const ring = (c: Vec, f: number, bump = 1) =>
    Array.from({ length: sides }, (_, i): Vec => {
      const t = (-i * tau) / sides,
        l = r * f * (1 + (jag[i] - 1) * bump)
      const x = Math.cos(t) * l,
        y = Math.sin(t) * l
      return [c[0] + u[0] * x + v[0] * y, c[1] + u[1] * x + v[1] * y, c[2] + u[2] * x + v[2] * y]
    })
  const middle = blend(a, b, 0.5)
  middle[1] += rnd.n(-0.03, 0.03) * r * 4
  const shell = weave([ring(a, 1.02), ring(middle, 0.98), ring(b, 0.95)])
  m.patch(
    shell.points,
    shell.index,
    shell.points.map((_, i) => scaled(bark, 0.8 + 0.4 * zigzag(i * 0.43 + seed))),
    Skin.Wood,
    -0.3,
    shell.points.map((_, i) => [0.08 + 0.4 * Math.floor(i / sides), zigzag(((i % sides) * 2) / sides) * 0.9])
  )
  const heart = paint(0xd9ae72),
    sap = paint(0xc08b50),
    edge = paint(0x7d5936)
  for (const [c, f, flip] of [
    [a, 1.02, true],
    [b, 0.95, false],
  ] as const) {
    const rings = [ring(c, f), ring(c, f * 0.86), ring(c, f * 0.45, 0.4)]
    const cap = weave(rings)
    const id = cap.points.length
    cap.points.push(c)
    for (let i = 0; i < sides; i++) cap.index.push(2 * sides + i, 2 * sides + ((i + 1) % sides), id)
    if (flip) cap.index.reverse()
    m.patch(
      cap.points,
      cap.index,
      cap.points.map((_, i) => (i < sides ? edge : i < 2 * sides ? heart : i < id ? sap : scaled(heart, 1.05)))
    )
  }
}
/** Split billets stacked between two stakes, end grain to the front. */
export function firewood(m: Kit, x: number, y: number, z: number, w: number, h: number, d = 0.34, seed = 4) {
  m.thing('firewood', () => {
    const r = new Random(Math.round(seed * 77 + 11))
    const s = 0.105,
      rows = Math.max(1, Math.round(h / (s * 0.86)))
    rough(() => {
      m.box(x, y + h * 0.48, z, w * 0.97, h * 0.92, d * 0.86, 0x2c1d14, Skin.Plain, 0.7)
      for (const q of [-1, 1])
        m.beam([x + q * (w / 2 + 0.03), y - 0.05, z], [x + q * (w / 2 + 0.045), y + h * 1.12, z], 0.045, Wood)
    })
    for (let j = 0; j < rows; j++) {
      const n = Math.round(w / s) - (j % 2)
      for (let i = 0; i < n; i++) {
        const cx = x + (i - (n - 1) / 2) * s + r.n(-0.008, 0.008),
          cy = y + (j + 0.52) * s * 0.86
        const sides = r.pick([3, 4, 5, 6]),
          a = r.n(0, tau),
          size = s * r.n(0.47, 0.58),
          front = z + d * r.n(0.46, 0.55)
        const p = (k: number, f: number, dz: number): Vec => [
          cx + Math.cos(a + (k * tau) / sides) * size * f,
          cy + Math.sin(a + (k * tau) / sides) * size * f,
          dz,
        ]
        const face = tint(r.pick([0xd6a96c, 0xc8975b, 0xe0ba83, 0xb9834c]), r.n(0.88, 1.08))
        const shell = weave([
          Array.from({ length: sides }, (_, k) => p(k, 1.05, z)),
          Array.from({ length: sides }, (_, k) => p(k, 1, front)),
          Array.from({ length: sides }, (_, k) => p(k, 0.8, front + 0.004)),
        ])
        const id = shell.points.length
        shell.points.push([cx, cy, front + 0.004])
        for (let k = 0; k < sides; k++) shell.index.push(2 * sides + k, 2 * sides + ((k + 1) % sides), id)
        const bark = paint(tint(0x6d4c31, r.n(0.8, 1.2)))
        m.patch(
          shell.points,
          shell.index,
          shell.points.map((_, k) => (k < sides ? scaled(bark, 0.7) : k < 2 * sides ? bark : paint(face))),
          Skin.Plain,
          0.5
        )
      }
    }
  })
}

/** Hay around a pole. Loose stalks hang out of it when seen up close. */
export function haystack(m: Kit, x: number, y: number, z: number, r: number, h: number, pole = true, seed = 3) {
  m.thing('haystack', () => {
    const straw = paint(0xd8a84a)
    const rows = [
      [0.86, 0],
      [1.02, 0.1],
      [1.05, 0.28],
      [0.95, 0.5],
      [0.72, 0.72],
      [0.4, 0.9],
      [0.1, 1],
    ]
    const shape = (t: number, a: number) =>
      1 + 0.16 * (noise3([Math.sin(a), t * 2.4, Math.cos(a)], 1.9, seed) - 0.5) + 0.03 * Math.sin(a * 9 + t * 6)
    turned(
      m,
      [x, y, z],
      rows.map(([a, b]) => [a * r, b * h]),
      18,
      (row, i) =>
        scaled(
          straw,
          (0.6 + 0.07 * row) *
            (0.82 + 0.4 * noise3([Math.sin((i * tau) / 18) * 3, row, Math.cos((i * tau) / 18) * 3], 1.7, seed))
        ),
      {
        skin: Skin.Straw,
        crease: -0.2,
        cap: true,
        uv: (row, i) => [zigzag(i / 6), 0.95 - row * 0.13],
        warp: ([a, b, c], row, t) => {
          const k = shape(rows[row][1], t)
          return [a * k, b * (1 + 0.06 * Math.sin(t * 2 + seed)), c * k]
        },
      }
    )
    if (pole) m.tube([x, y + h * 0.9, z], [x + 0.03, y + h * 1.18, z], 0.024, 0.017, Wood, Skin.Wood, 6)
    m.finish((k, rich) => {
      const rnd = new Random(seed * 31)
      for (let i = 0; i < (rich ? 130 : 60); i++) {
        const a = rnd.n(0, tau),
          t = rnd.next() ** 1.3 * 0.93
        const at = rows.findIndex(q => q[1] >= t),
          [r1, t1] = rows[Math.max(1, at)],
          [r0, t0] = rows[Math.max(1, at) - 1]
        const l = (r0 + ((r1 - r0) * (t - t0)) / (t1 - t0)) * r * shape(t, a)
        const p: Vec = [x + Math.sin(a) * l, y + t * h, z + Math.cos(a) * l]
        const s = rnd.n(0.07, 0.17),
          b = a + rnd.n(-0.9, 0.9)
        const e: Vec = [p[0] + Math.sin(b) * s * 0.55, p[1] - s * rnd.n(0.3, 0.9), p[2] + Math.cos(b) * s * 0.55]
        if (e[1] < y) e[1] = y + 0.008
        k.tri([p[0] - 0.006, p[1], p[2]], [p[0] + 0.006, p[1] + 0.006, p[2]], e, tint(Straw, rnd.n(0.62, 1.2)))
      }
    })
  })
}
/** Hay pitched onto a wagon, higher than its sides and hanging over them. */
export function hayload(m: Kit, y: number, l: number, w: number, h: number, seed = 5) {
  const { points, index } = ball(4)
  const straw = paint(0xd2a347)
  const body = points.map((v): Vec => {
    const f = 0.9 + 0.3 * noise3(v, 1.9, seed)
    const flat = Math.sign(v[1]) * Math.abs(v[1]) ** 0.62
    return [
      Math.sign(v[0]) * Math.abs(v[0]) ** 0.7 * l * f,
      y + h * (0.42 + 0.58 * flat * f),
      Math.sign(v[2]) * Math.abs(v[2]) ** 0.75 * w * f,
    ]
  })
  m.patch(
    body,
    index,
    body.map((p, i) => scaled(straw, (0.62 + 0.4 * (points[i][1] * 0.5 + 0.5)) * (0.75 + 0.5 * noise3(p, 6, seed)))),
    Skin.Straw,
    -0.3
  )
  const r = new Random(seed * 13)
  for (let i = 0; i < 90; i++) {
    const v = body[Math.floor(r.next() * body.length)]
    if (v[1] < y + 0.02) continue
    const a = Math.atan2(v[0], v[2]) + r.n(-0.8, 0.8),
      s = r.n(0.07, 0.19)
    m.tri(
      [v[0] * 0.97, v[1], v[2] * 0.97],
      [v[0] * 0.97, v[1] - 0.012, v[2] * 0.97 + 0.01],
      [v[0] + Math.sin(a) * s, v[1] - s * r.n(0.1, 0.8), v[2] + Math.cos(a) * s],
      tint(Straw, r.n(0.62, 1.16))
    )
  }
}
/** Bound sheaves leaning against each other in a stubble field. */
export function stook(m: Kit, x: number, y: number, z: number, s = 1, seed = 1) {
  m.thing('stook', () => {
    for (let i = 0; i < 5; i++) {
      const a = (i * tau) / 5 + seed,
        lean = 0.2
      const c = Math.cos(a),
        q = Math.sin(a)
      const tone = paint(tint(0xdcab50, 0.9 + 0.2 * zigzag(i * 0.7 + seed)))
      turned(
        m,
        [x + q * lean * s, y, z + c * lean * s],
        [
          [0.13, 0],
          [0.095, 0.2],
          [0.062, 0.36],
          [0.066, 0.4],
          [0.12, 0.52],
          [0.05, 0.62],
        ].map(([r, h]) => [r * s, h * s]),
        9,
        (row, k) =>
          row === 2 ? paint(0x8a5f2c) : scaled(tone, [0.6, 0.85, 1, 0.9, 1.12, 1.2][row] * (0.85 + 0.3 * (k % 2))),
        {
          skin: Skin.Straw,
          crease: -0.2,
          cap: true,
          uv: (row, k) => [zigzag(k / 4.5), 0.9 - row * 0.15],
          warp: ([u, v, w], _, t) => {
            const k = 1 + 0.12 * Math.sin(t * 5 + i)
            return [u * k - q * v * 0.42, v * (1 + 0.05 * Math.sin(t * 3)), w * k - c * v * 0.42]
          },
        }
      )
    }
  })
}

/** Coils of straw rope sewn into a dome. */
export function skep(m: Kit, x: number, y: number, z: number, s = 1) {
  m.thing('skep', () => {
    // 0.4 m across and as tall: eight coils of straw rope, 5 cm each.
    const coils = 8,
      n = 14,
      step = 0.025
    const profile: [number, number][] = []
    for (let i = 0; i < coils; i++) {
      const r = 0.104 * Math.sqrt(1 - (i / coils) ** 2.6)
      profile.push([(r - 0.004) * s, i * step * s], [(r + 0.006) * s, (i * step + step / 2) * s])
    }
    profile.push([0.016 * s, coils * step * s])
    turned(
      m,
      [x, y, z],
      profile,
      n,
      (row, i) => scaled(paint(0xd2a04a), (row % 2 ? 1.08 : 0.55) * (0.9 + 0.2 * ((i + (row >> 1)) % 2))),
      {
        crease: -0.4,
        cap: true,
        skin: Skin.Straw,
        uv: (row, i) => [zigzag(i / 7), 0.3 + 0.02 * row],
      }
    )
    m.blob(x, y + coils * step * s, z, 0.017 * s, 0.014 * s, 0.017 * s, 0xb98438)
    m.box(x, y + 0.016 * s, z + 0.104 * s, 0.04 * s, 0.026 * s, 0.012 * s, 0x2a1a10)
  })
}

/* Food --------------------------------------------------------------- */
function lump(m: Kit, detail: number, at: Vec, shape: (v: Vec) => Vec, tone: (v: Vec) => Vec, skin = Skin.Plain) {
  const { points, index } = ball(detail)
  const p = points.map((v): Vec => {
    const q = shape(v)
    return [at[0] + q[0], at[1] + q[1], at[2] + q[2]]
  })
  m.patch(p, index, points.map(tone), skin, -0.2)
}
export function apple(m: Kit, x: number, y: number, z: number, r: number, tone: number, seed = 1) {
  const red = paint(tone),
    sun = paint(0xe6b84c)
  turned(
    m,
    [x, y, z],
    [
      [0.4 * r, -0.84 * r],
      [0.98 * r, -0.16 * r],
      [0.88 * r, 0.52 * r],
      [0.34 * r, 0.84 * r],
    ],
    r < 0.025 ? 5 : r < 0.03 ? 6 : 7,
    (row, i) =>
      scaled(blend(red, sun, clamp(0.3 + 0.7 * Math.sin(i * 0.9 + seed)) * 0.6), [0.5, 0.86, 1.08, 0.9][row]),
    { crease: -0.5, cap: true }
  )
  m.tri([x - 0.003, y + r * 0.72, z], [x + 0.003, y + r * 0.72, z], [x + 0.008, y + r * 1.25, z + 0.006], 0x4c3320)
}
export function cabbageHead(m: Kit, x: number, y: number, z: number, r: number, seed = 1, red = false) {
  const heart = paint(red ? 0x8d5a86 : 0x9dbb67),
    leaf = paint(red ? 0x5b3f66 : 0x5c8a3c),
    rib = paint(red ? 0xb58fae : 0xc3d597)
  lump(
    m,
    1,
    [x, y, z],
    v => {
      const a = Math.atan2(v[0], v[2])
      const l = r * (0.86 + 0.06 * Math.abs(Math.sin(a * 2.5 + v[1] * 2 + seed)))
      return [v[0] * l, v[1] * l * 0.86, v[2] * l]
    },
    v => {
      const a = Math.atan2(v[0], v[2])
      const vein = Math.abs(Math.sin(a * 2.5 + v[1] * 2 + seed))
      return scaled(blend(heart, vein < 0.24 ? rib : leaf, vein < 0.24 ? 0.7 : 0.35 * (1 - v[1])), 0.68 + 0.34 * v[1])
    }
  )
  for (let i = 0; i < 5; i++) {
    const a = (i * tau) / 5 + seed
    const p = (u: number, f: number, h: number): Vec => {
      const l = r * f
      return [x + Math.sin(a + u) * l, y + h * r, z + Math.cos(a + u) * l]
    }
    const pts = [
      p(0, 0.3, -0.8),
      p(-0.62, 0.98, -0.25),
      p(0, 0.98, -0.3),
      p(0.62, 0.98, -0.25),
      p(-0.42, 1.26, 0.38),
      p(0.05, 1.38, 0.3),
      p(0.45, 1.24, 0.42),
    ]
    m.patch(
      pts,
      [0, 2, 1, 0, 3, 2, 1, 2, 5, 1, 5, 4, 2, 3, 6, 2, 6, 5],
      [
        scaled(leaf, 0.4),
        scaled(leaf, 0.85),
        rib,
        scaled(leaf, 0.85),
        scaled(leaf, 1.2),
        scaled(leaf, 1.32),
        scaled(leaf, 1.16),
      ],
      Skin.Plain,
      -0.5
    )
  }
}
export function pumpkin(m: Kit, x: number, y: number, z: number, r: number, tone = 0xd9772b) {
  const skin = paint(tone)
  const rows = [0.12, 0.62, 0.95, 1, 0.82, 0.42, 0.12]
  turned(
    m,
    [x, y, z],
    rows.map((f, i) => [f * r, [0, 0.04, 0.24, 0.5, 0.82, 1, 0.92][i] * r * 1.24]),
    16,
    (row, i) => scaled(skin, (i % 2 ? 0.62 : 1.08) * (0.66 + 0.07 * row)),
    {
      crease: -0.2,
      cap: true,
      warp: ([a, b, c], _, t) => (Math.round((t * 16) / tau) % 2 ? [a * 0.9, b * 0.985, c * 0.9] : [a, b, c]),
    }
  )
  limb(
    m,
    [
      { p: [x, y + r * 1.1, z], r: r * 0.13 },
      { p: [x + r * 0.08, y + r * 1.34, z], r: r * 0.08 },
      { p: [x + r * 0.26, y + r * 1.42, z + r * 0.05], r: r * 0.1 },
    ],
    5,
    0x75803a
  )
}
export function turnip(m: Kit, x: number, y: number, z: number, r: number, yaw = 0, tone = 0x9c4d78) {
  const c = Math.cos(yaw),
    s = Math.sin(yaw)
  const white = paint(0xf0e4cd),
    top = paint(tone)
  // Lies on its side with the greens towards `yaw`.
  const turn = (u: number, v: number, w: number): Vec => [x + (u * s + w * c) * r, y + v * r, z + (u * c - w * s) * r]
  const rows = [
    [0.02, -1.7],
    [0.16, -1.1],
    [0.72, -0.62],
    [1, 0],
    [0.82, 0.55],
    [0.2, 0.86],
  ]
  const rings = rows.map(([w, u]) =>
    Array.from({ length: 9 }, (_, i) => turn(u, Math.sin((i * tau) / 9) * w, Math.cos((i * tau) / 9) * w))
  )
  const { points, index } = weave(rings)
  m.patch(
    points,
    index,
    points.map((_, i) =>
      scaled(blend(white, top, clamp((Math.floor(i / 9) - 2.4) * 0.9)), 0.72 + 0.3 * Math.sin(((i % 9) * tau) / 9))
    ),
    Skin.Plain,
    -0.4
  )
  for (let i = -1; i <= 1; i++)
    m.quad(
      turn(0.8, 0.1, 0),
      turn(1.6, 0.35 + 0.1 * i, i * 0.5 - 0.22),
      turn(2.5, 0.1, i * 0.85),
      turn(1.6, 0.25, i * 0.5 + 0.22),
      tint(0x5f8a38, 1 + i * 0.12),
      Skin.Plain,
      [0.5, 0.95, 1.25, 1]
    )
}
export function onion(m: Kit, x: number, y: number, z: number, r: number, tone = 0xc98440) {
  const skin = paint(tone)
  turned(
    m,
    [x, y, z],
    [
      [0.3, -0.85],
      [0.94, -0.25],
      [0.9, 0.3],
      [0.32, 0.88],
      [0.08, 1.5],
    ].map(([a, b]) => [a * r, b * r]),
    8,
    (row, i) => scaled(skin, (i % 2 ? 0.86 : 1.1) * [0.6, 0.85, 1.05, 1.15, 0.8][row]),
    { crease: -0.3, cap: true }
  )
}
export function loaf(m: Kit, x: number, y: number, z: number, s = 1, yaw = 0, round = false) {
  const crust = paint(0x9f5a22),
    flour = paint(0xf0cf95),
    pale = paint(0xd99a4e)
  const c = Math.cos(yaw),
    q = Math.sin(yaw)
  const l = round ? 0.062 : 0.076,
    w = round ? 0.062 : 0.045
  lump(
    m,
    2,
    [x, y, z],
    v => {
      const cut = Math.max(0, v[1]) * clamp(1 - Math.abs(Math.sin((v[0] * 1.3 + v[2] * 0.7) * 3.6)) * 3.2)
      const u = v[0] * l * s,
        t = v[2] * w * s
      return [u * c + t * q, (Math.max(-0.5, v[1]) * 0.05 - cut * 0.008) * s, t * c - u * q]
    },
    v => {
      const cut = Math.max(0, v[1]) * clamp(1 - Math.abs(Math.sin((v[0] * 1.3 + v[2] * 0.7) * 3.6)) * 2)
      return scaled(
        blend(blend(pale, crust, clamp(0.25 + v[1] * 0.75)), flour, cut),
        0.74 + 0.32 * clamp(v[1] + 0.4) + 0.2 * cut
      )
    }
  )
}
export function cheese(m: Kit, x: number, y: number, z: number, r: number, cut = false, tone = 0xc99a45) {
  const rind = paint(tone),
    paste = paint(0xe9d397)
  const n = 14,
    gap = cut ? 3 : 0
  const h = r * 0.62
  const rows: [number, number][] = [
    [0.93, 0],
    [1, 0.14],
    [1, 0.82],
    [0.92, 1],
  ]
  const rings = rows.map(([a, b]) =>
    Array.from({ length: n - gap + 1 }, (_, i): Vec => {
      const t = (i * tau) / n
      return [x + Math.sin(t) * a * r, y + b * h, z + Math.cos(t) * a * r]
    })
  )
  const { points, index } = weave(rings, false)
  const cols = n - gap + 1
  const tones = points.map((_, i) => scaled(rind, [0.55, 0.82, 0.96, 1.14][Math.floor(i / cols)]))
  const mid = points.length
  points.push([x, y + h, z])
  tones.push(scaled(rind, 1.1))
  for (let i = 0; i < cols - 1; i++) index.push(3 * cols + i, 3 * cols + i + 1, mid)
  m.patch(points, index, tones, Skin.Plain, 0.4)
  if (cut)
    for (const i of [0, cols - 1])
      m.quad(
        [x, y, z],
        rings[0][i],
        rings[3][i],
        [x, y + h, z],
        (Math.round(paste[0] * 255) << 16) | (Math.round(paste[1] * 255) << 8) | Math.round(paste[2] * 255),
        Skin.Plain,
        [0.7, 0.8, 1, 0.95]
      )
}

/** A tray whose contents read as a heap from afar and as single pieces
 * from the counter. */
export type Fare = 'apple' | 'cabbage' | 'turnip' | 'onion' | 'pumpkin' | 'loaf' | 'cheese' | 'pear'
export function tray(m: Kit, x: number, y: number, z: number, w: number, d: number, fare: Fare, seed = 1) {
  rough(() => {
    for (const q of [-1, 1]) {
      m.box(x + q * w * 0.49, y + 0.03, z, 0.011, 0.065, d, tint(Oak, 1.05), Skin.Wood, 0.75)
      m.box(x, y + 0.026, z + q * d * 0.49, w, 0.056, 0.011, tint(Oak, 0.92), Skin.Wood, 0.75)
    }
  })
  const r = new Random(Math.round(seed * 613 + 5))
  const tones: Record<Fare, number> = {
    apple: 0xa92c1d,
    pear: 0xb9a63c,
    cabbage: 0x7f9f4e,
    turnip: 0xcfa7b0,
    onion: 0xbd7b3a,
    pumpkin: 0xcf6f28,
    loaf: 0xb9752f,
    cheese: 0xbf9242,
  }
  // The heap itself: a soft mound with the colour of its goods.
  const nx = 9,
    nz = 11
  const pts: Vec[] = [],
    index: number[] = [],
    tone: Vec[] = []
  const height = (u: number, v: number) => 0.022 + 0.034 * (1 - u ** 4) * (1 - v ** 4)
  for (let j = 0; j < nz; j++)
    for (let i = 0; i < nx; i++) {
      const u = (i / (nx - 1)) * 2 - 1,
        v = (j / (nz - 1)) * 2 - 1
      const bump = i % 2 && j % 2 ? 1 : 0
      pts.push([x + u * w * 0.47, y + height(u, v) + bump * 0.01 - 0.01, z + v * d * 0.47])
      tone.push(scaled(paint(tones[fare]), bump ? 1 : 0.42))
      if (i && j) {
        const a = j * nx + i
        index.push(a - nx - 1, a - 1, a, a - nx - 1, a, a - nx)
      }
    }
  m.patch(pts, index, tone, Skin.Plain, -0.4)
  m.finish(k => {
    // Radii in units of two metres: an apple is 8 cm, a cabbage 25 cm.
    const size = {
      apple: 0.021,
      pear: 0.021,
      cabbage: 0.05,
      turnip: 0.027,
      onion: 0.019,
      pumpkin: 0.075,
      loaf: 1,
      cheese: 0.075,
    }[fare]
    const step = {
      apple: 0.05,
      pear: 0.05,
      cabbage: 0.11,
      turnip: 0.065,
      onion: 0.048,
      pumpkin: 0.15,
      loaf: 0.1,
      cheese: 0.15,
    }[fare]
    // Small fruit only on top of the heap, some thirty to a tray: the mound shows between.
    const spread = Math.max(step, Math.sqrt((w * d * 0.9) / 30))
    const cols = Math.max(1, Math.floor((w * 0.95) / spread)),
      rows = Math.max(1, Math.floor((d * 0.95) / spread))
    for (let j = 0; j < rows; j++)
      for (let i = 0; i < cols; i++) {
        const u = ((i + 0.5) / cols) * 2 - 1,
          v = ((j + 0.5) / rows) * 2 - 1
        const px = x + u * w * 0.47 + r.n(-0.008, 0.008),
          pz = z + v * d * 0.47 + r.n(-0.008, 0.008)
        const py = y + height(u, v)
        const id = r.n(0, 9)
        if (fare === 'apple')
          apple(k, px, py + 0.012, pz, size * r.n(0.9, 1.1), r.pick([0xb52a1c, 0xa3231c, 0xc4502a, 0x9aa23a]), id)
        else if (fare === 'pear') apple(k, px, py + 0.012, pz, size, r.pick([0xb8a83e, 0xa9a744, 0xc6a03c]), id)
        else if (fare === 'cabbage') cabbageHead(k, px, py + 0.02, pz, size, id, seed % 3 === 0 && i === 0)
        else if (fare === 'turnip') turnip(k, px, py + 0.012, pz, size, r.n(-0.5, 0.5) + (j % 2 ? 0 : 0.4))
        else if (fare === 'onion')
          onion(k, px, py + 0.01, pz, size * r.n(0.85, 1.15), r.pick([0xc98440, 0xb8622f, 0xd79a53]))
        else if (fare === 'pumpkin')
          pumpkin(k, px, py - 0.02, pz, size * r.n(0.8, 1.05), r.pick([0xd9772b, 0xc9641f, 0xc58a34]))
        else if (fare === 'cheese') cheese(k, px, py - 0.02, pz, size, id > 5)
        else loaf(k, px, py + 0.012, pz, size, r.n(-0.3, 0.3) + 1.4, id > 6)
      }
  })
}

/** Rolled cloth. The end shows the spiral, a tail hangs over the edge. */
export function bolt(
  m: Kit,
  x: number,
  y: number,
  z: number,
  r: number,
  l: number,
  tone: number,
  yaw = 0,
  drape = 0
) {
  m.at(x, y, z, yaw, () => {
    const n = 11
    const ring = (u: number, f = 1) =>
      Array.from({ length: n }, (_, i): Vec => [
        u,
        Math.sin((-i * tau) / n) * r * f,
        Math.cos((-i * tau) / n) * r * f,
      ])
    const c = paint(tone)
    const { points, index } = weave([ring(-l / 2), ring(-l * 0.17), ring(l * 0.17), ring(l / 2)])
    m.patch(
      points,
      index,
      points.map((_, i) =>
        scaled(c, (0.94 + 0.12 * zigzag(i * 0.61)) * (0.72 + 0.3 * (1 + Math.sin((-(i % n) * tau) / n)) * 0.5 + 0.14))
      ),
      Skin.Fabric,
      0.2,
      points.map((_, i) => [0.1 + 0.26 * Math.floor(i / n), zigzag((i % n) / 5.5)])
    )
    for (const s of [-1, 1]) {
      const rings = [1, 0.74, 0.7, 0.42, 0.38].map(f => ring((s * l) / 2, f))
      const cap = weave(rings)
      const id = cap.points.length
      cap.points.push([(s * l) / 2, 0, 0])
      for (let i = 0; i < n; i++) cap.index.push(4 * n + i, 4 * n + ((i + 1) % n), id)
      if (s < 0) cap.index.reverse()
      m.patch(
        cap.points,
        cap.index,
        cap.points.map((_, i) => scaled(c, i === id ? 0.35 : [1.18, 1.1, 0.5, 0.98, 0.45][Math.floor(i / n)]))
      )
    }
    if (drape) {
      const w = l * 0.94
      const at = (u: number, t: number): Vec => [
        u * w,
        r * 0.95 - t * drape,
        r * (0.35 + 0.75 * Math.sin(Math.min(1, t * 3) * 1.57)) + 0.012 * Math.sin(u * 16),
      ]
      for (let i = 0; i < 4; i++)
        for (let j = 0; j < 3; j++) {
          const u = i / 4 - 0.5,
            v = u + 0.25
          m.quad(
            at(u, (j + 1) / 3),
            at(v, (j + 1) / 3),
            at(v, j / 3),
            at(u, j / 3),
            tint(tone, i % 2 ? 0.9 : 1.06),
            Skin.Fabric
          )
        }
    }
  })
}

/* Green -------------------------------------------------------------- */
/** One folded leaf: two facets on either side of its rib. */
export function leaf(k: Kit, p: Vec, a: number, rise: number, l: number, w: number, tone: number) {
  const u = Math.sin(a),
    v = Math.cos(a)
  const tip: Vec = [p[0] + u * l * Math.cos(rise), p[1] + l * Math.sin(rise), p[2] + v * l * Math.cos(rise)]
  const mid = blend(p, tip, 0.52)
  const lift = w * 0.55
  k.quad(
    p,
    [mid[0] + v * w, mid[1] + lift, mid[2] - u * w],
    tip,
    [mid[0] - v * w, mid[1] + lift, mid[2] + u * w],
    tone,
    Skin.Plain,
    [0.5, 0.92, 1.3, 1.04]
  )
}
export function blossom(k: Kit, p: Vec, r: number, tone: number, heart = Gold, petals = 5, turn = 0) {
  const c = paint(tone)
  const pts: Vec[] = [[p[0], p[1], p[2]]],
    tones: Vec[] = [scaled(paint(heart), 0.9)],
    index: number[] = []
  const n = petals * 2
  for (let i = 0; i < n; i++) {
    const a = (i * tau) / n + turn,
      l = i % 2 ? 0.58 : 1.06
    pts.push([
      p[0] + Math.cos(a) * r * l,
      p[1] + Math.sin(a) * r * l * 0.8 + (i % 2 ? 0 : r * 0.12),
      p[2] + r * (i % 2 ? 0.05 : 0.3) - Math.sin(a) * r * 0.45,
    ])
    tones.push(scaled(c, i % 2 ? 0.72 : 1.1))
    index.push(0, i + 1, ((i + 1) % n) + 1)
  }
  k.patch(pts, index, tones, Skin.Plain, -1)
}
/** Clipped or wild greenery: a dense body of foliage whose outline is
 * broken up by real leaves near the viewer. */
export function shrub(
  m: Kit,
  x: number,
  y: number,
  z: number,
  w: number,
  h: number,
  o: { tone?: number; seed?: number; bloom?: number; leaves?: number; blade?: number } = {}
) {
  const { tone = 0x5b7a35, seed = Math.round(x * 71 + z * 37), bloom, leaves = 1, blade = 1 } = o
  const { points, index } = ball(w > 0.12 ? 3 : 2)
  const base = paint(tone)
  const shape = (v: Vec): Vec => {
    const f = 0.8 + 0.42 * noise3(v, 2.1, seed) + 0.1 * noise3(v, 5.7, seed)
    return [x + v[0] * w * f, y + h * (0.48 + v[1] * 0.52 * f), z + v[2] * w * f]
  }
  const body = points.map(shape)
  const form = relief(body, index)
  m.patch(
    body,
    index,
    body.map((p, i) =>
      scaled(
        blend(base, paint(0x9caa4c), 0.3 * noise3(p, 6, seed)),
        0.5 + 0.34 * (points[i][1] * 0.5 + 0.5) + clamp(form.curve[i] * 1.6, -0.3, 0.3)
      )
    ),
    Skin.Leaves,
    -0.4
  )
  m.finish((k, rich) => {
    const r = new Random(seed * 17 + 3)
    const n = Math.round((rich ? 190 : 80) * leaves * clamp((w * h) / 0.05, 0.4, 1.5))
    for (let i = 0; i < n; i++) {
      const v = r.n(-0.72, 1),
        a = r.n(0, tau),
        q = Math.sqrt(1 - v * v)
      const p = shape([Math.sin(a) * q, v, Math.cos(a) * q])
      const l = r.n(0.045, 0.085) * blade
      leaf(
        k,
        [x + (p[0] - x) * 0.95, p[1], z + (p[2] - z) * 0.95],
        a + r.n(-0.7, 0.7),
        0.2 + v * 0.8 + r.n(-0.4, 0.4),
        l,
        l * 0.3,
        tint(tone, r.n(0.72, 1.5))
      )
      if (bloom && i % 6 === 0)
        blossom(
          k,
          [x + (p[0] - x) * 1.05, p[1] + 0.01, z + (p[2] - z) * 1.05],
          r.n(0.022, 0.032),
          bloom,
          0xf0c04a,
          5,
          i
        )
    }
  })
}
/** A tuft of low leaves at the foot of a wall, with a flower or two. */
export function tussock(
  m: Kit,
  x: number,
  y: number,
  z: number,
  s: number,
  seed: number,
  tone: number,
  bloom?: number
) {
  const r = new Random(seed * 97 + 5)
  const n = 9
  for (let i = 0; i < n; i++) {
    const a = i * 2.4 + r.n(-0.3, 0.3),
      l = s * r.n(0.75, 1.2)
    leaf(
      m,
      [x + Math.sin(a) * s * 0.18, y, z + Math.cos(a) * s * 0.18],
      a,
      r.n(0.35, 1.2),
      l,
      l * 0.24,
      tint(tone, r.n(0.7, 1.35))
    )
  }
  if (bloom)
    for (let i = 0; i < 3; i++) {
      const a = i * 2.1 + seed,
        p: Vec = [x + Math.sin(a) * s * 0.45, y + s * r.n(0.65, 0.95), z + Math.cos(a) * s * 0.4]
      m.tube([x, y, z], p, 0.004, 0.003, 0x55702f, Skin.Plain, 3, false)
      blossom(m, p, 0.034, bloom, 0xe8b23c, 5, i)
    }
}
/** Leaves, stalks and blossom growing out of a trough of earth. */
export function bed(
  m: Kit,
  x: number,
  y: number,
  z: number,
  w: number,
  d: number,
  n: number,
  seed: number,
  petals = [0xb32c38, 0xe0603c, 0xf0c552, 0xf6ead2, 0x8a6aa6]
) {
  const r = new Random(seed * 131 + 9)
  const main = r.pick(petals)
  // An empty house: the box has dried out, nothing flowers.
  const dry = wear.value > 1
  if (dry) n = 0
  // A low cushion keeps the box green from the far side of the valley.
  const cols = 7
  const pts: Vec[] = [],
    index: number[] = [],
    tone: Vec[] = []
  for (let j = 0; j < 4; j++)
    for (let i = 0; i < cols; i++) {
      const u = (i / (cols - 1)) * 2 - 1,
        v = (j / 3) * 2 - 1
      pts.push([
        x + u * w * 0.5 * (j % 3 ? 1.02 : 0.96),
        y + (j % 3 ? 0.075 : 0.004) * (0.7 + 0.6 * r.next()),
        z + v * d * 0.52,
      ])
      tone.push(scaled(paint(dry ? 0x6e5a36 : 0x4e6e2e), r.n(0.55, 1.15) * (j % 3 ? 1 : 0.7)))
      if (i && j) {
        const a = j * cols + i
        index.push(a - cols - 1, a - 1, a, a - cols - 1, a, a - cols)
      }
    }
  m.patch(pts, index, tone, Skin.Leaves, -0.3)
  const heads: { p: Vec; c: number }[] = []
  for (let i = 0; i < n; i++) {
    const p: Vec = [x + r.n(-0.47, 0.47) * w, y + r.n(0.1, 0.17), z + r.n(-0.3, 0.62) * d]
    heads.push({ p, c: i % 4 ? main : r.pick(petals) })
    blossom(m, p, 0.036, heads[i].c, 0xe8b23c, 4, i)
  }
  m.finish((k, rich) => {
    const q = new Random(seed * 37 + 1)
    const many = Math.round((rich ? 130 : 60) * w * (dry ? 0.3 : 1))
    for (let i = 0; i < many; i++) {
      const a = q.n(0, tau),
        l = q.n(0.06, 0.13)
      const p: Vec = [x + q.n(-0.49, 0.49) * w, y + q.n(0.03, 0.09), z + q.n(-0.45, 0.45) * d]
      leaf(k, p, a, q.n(-0.2, 1), l, l * 0.27, tint(dry ? 0x7a6438 : 0x5b7f33, q.n(0.7, 1.45)))
    }
    if (rich)
      heads.forEach(({ p, c }, i) => {
        blossom(k, [p[0] + 0.035, p[1] - 0.02, p[2] + 0.03], 0.024, tint(c, 0.92), 0xe8b23c, 5, i * 2)
        k.tube([p[0], y, p[2] - 0.01], p, 0.004, 0.003, 0x55702f, Skin.Plain, 3, false)
      })
  })
}

/** Iron that has seen rain. */
export const iron = tint(Metal, 0.78)
export { Dark }

/** Ivy on a wall that faces +Z: a woody stem, a dark cushion of growth and
 * single leaves that overlap like scales and turn to the light. */
export function creeper(m: Kit, x: number, y: number, z: number, h: number, w: number, seed = 1, drift = 0.1) {
  const rows = Math.max(5, Math.round(h / 0.17)),
    cols = 5
  const middle = (t: number) => x + drift * t + w * 0.42 * Math.sin(t * 5.3 + seed) * (1 - 0.4 * t)
  const half = (t: number) => w * (1 - 0.72 * t) * (0.72 + 0.5 * noise3([t * 6, seed, 0], 1, 3))
  const points: Vec[] = [],
    index: number[] = [],
    tones: Vec[] = []
  const deep = paint(0x33482a),
    fresh = paint(0x64813a)
  for (let j = 0; j <= rows; j++)
    for (let i = 0; i < cols; i++) {
      const t = j / rows,
        u = (i / (cols - 1)) * 2 - 1
      const n = noise3([u * 2, t * h * 5, seed], 1.6, 2)
      const swell = (1 - u * u) * (j === rows ? 0 : 1)
      points.push([
        middle(t) + u * half(t) * (0.82 + 0.4 * n),
        y + t * h,
        z + 0.004 + swell * (0.025 + 0.05 * n) * (1 - 0.5 * t),
      ])
      tones.push(scaled(blend(deep, fresh, n * 0.7), 0.65 + 0.35 * swell))
      if (i && j) {
        const a = j * cols + i
        index.push(a - cols - 1, a - cols, a, a - cols - 1, a, a - 1)
      }
    }
  m.patch(points, index, tones, Skin.Leaves, -0.5)
  m.finish((k, rich) => {
    const r = new Random(seed * 53 + 9)
    const n = Math.round(h * w * (rich ? 620 : 260))
    for (let i = 0; i < n; i++) {
      const t = r.next() ** 1.15,
        u = r.n(-1.15, 1.15)
      const l = r.n(0.05, 0.09) * (1 - 0.25 * t)
      const p: Vec = [middle(t) + u * half(t), y + t * h, z + 0.02 + 0.055 * (1 - u * u * 0.7) * (1 - 0.4 * t)]
      const a = r.n(-0.9, 0.9)
      const tip: Vec = [p[0] + Math.sin(a) * l, p[1] - Math.cos(a) * l, p[2] + 0.022]
      const side = l * 0.46
      k.quad(
        [p[0], p[1], p[2]],
        [p[0] - Math.cos(a) * side, p[1] - 0.35 * l, p[2] + 0.004],
        tip,
        [p[0] + Math.cos(a) * side, p[1] - 0.35 * l, p[2] + 0.004],
        tint(0x5c7a35, r.n(0.62, 1.4)),
        Skin.Plain,
        [0.7, 0.92, 1.2, 1]
      )
    }
  })
}
