import { Kit, type Vec } from './kit'
import { Stone, Wood, Oak, Metal, Dark, Ink, Gold, tint } from './palette'
import { Skin } from './materials'
import { Random, tau } from './random'
import { barrel, bed, bucket, hayload, log, rope, rough, sack } from './props'
import { hewn, limb, paint, scaled, turned, weave } from './sculpt'
import { ridge, roofPlane } from './shingles'

export interface Marker {
  p: Vec
  size: number
  side: number
  yaw: number
}
/** A working part that is drawn on its own and moves while the house works. */
export interface Motor {
  kit: Kit
  at: Vec
  yaw: number
  motion: 'spin' | 'rock' | 'lift' | 'glow'
  axis: 0 | 1 | 2
  rate: number
  reach: number
  phase: number
}
export class HouseKit extends Kit {
  flags: Marker[] = []
  smoke: Vec[] = []
  lights: Vec[] = []
  /** Lit windows in house space: foot of the pane, outward normal, width.
   * They lay a pool of light on the ground in front after dark. */
  panes: { at: Vec; out: Vec; w: number; strong?: boolean }[] = []
  /** Smoke and glow of the craft itself, only while it works. */
  fumes: { p: Vec; size: number }[] = []
  fires: Vec[] = []
  motors: Motor[] = []
  /** Rock and earth built before this mark are no work of the masons. */
  ground?: { v: number; i: number }
  sails?: Vec
  wheel?: Vec
  /** Every door built, in house space, for boards over an empty home. */
  doors: { at: Vec; yaw: number; w: number; h: number }[] = []
  /** Leaves drawn with the trees' paint: cut-out sprays, wind and shadow. */
  leaves?: Kit
  /** Build into the leaves in the current frame of this kit. */
  foliage(build: (k: Kit) => void) {
    const o = this.world([0, 0, 0]),
      e = this.world([1, 0, 0])
    const k = (this.leaves ??= new Kit())
    k.at(o[0], o[1], o[2], this.heading, () => build(k), Math.hypot(e[0] - o[0], e[1] - o[1], e[2] - o[2]))
  }
  /** Build a moving part around its own pivot at (x, y, z). */
  motor(
    x: number,
    y: number,
    z: number,
    motion: Motor['motion'],
    build: (k: Kit) => void,
    o: { axis?: 0 | 1 | 2; rate?: number; reach?: number; phase?: number } = {}
  ) {
    const kit = new Kit()
    build(kit)
    this.motors.push({
      kit,
      at: this.world([x, y, z]),
      yaw: this.heading,
      motion,
      axis: o.axis ?? 0,
      rate: o.rate ?? 1,
      reach: o.reach ?? 1,
      phase: o.phase ?? 0,
    })
  }
  fume(x: number, y: number, z: number, size = 1) {
    this.fumes.push({ p: this.world([x, y, z]), size })
  }
  fire(x: number, y: number, z: number) {
    this.fires.push(this.world([x, y, z]))
  }
  flag(x: number, y: number, z: number, size: number, side: number, yaw = 0) {
    this.cylinder(x, y, z, 0.041 * size, 0.029 * size, 1.66 * size, Dark, 7)
    this.blob(x, y + size * 1.67, z, 0.072 * size, 0.111 * size, 0.072 * size, Gold)
    this.flags.push({ p: this.world([x, y + size * 1.58, z]), size, side, yaw })
  }
  lamp(x: number, y: number, z: number) {
    this.lights.push(this.world([x, y, z]))
  }
}

/** Vertical arch in local XY, facing +Z. Leaves the middle genuinely open.
 * Segmented stone blocks are cut radially at the springing line. */
export function arch(
  m: Kit,
  x: number,
  y: number,
  z: number,
  r: number,
  thick: number,
  depth: number,
  n = 11,
  color = Stone,
  rise = r
) {
  const block = (t: number, s: number, d: number): Vec => [
    x + Math.cos(t) * (r + s),
    y + Math.sin(t) * (rise + s),
    z + d,
  ]
  for (let i = 0; i < n; i++) {
    const a = (i * Math.PI) / n + 0.003,
      b = ((i + 1) * Math.PI) / n - 0.003,
      k = i === (n - 1) / 2
    const h = thick * (k ? 1.26 : 1),
      d = depth * 0.5 + (k ? 0.035 : 0)
    const col = tint(color, 0.93 + 0.08 * Math.sin(i * 76))
    const v = [block(a, 0, d), block(a, h, d), block(b, h, d), block(b, 0, d)]
    const u = v.map(([px, py]): Vec => [px, py, z - d])
    m.face(v, col, Skin.Plaster)
    m.face([...u].reverse(), col, Skin.Plaster)
    for (const j of [1, 3]) {
      const next = (j + 1) % 4
      m.quad(v[j], u[j], u[next], v[next], j === 3 ? tint(col, 0.72) : col)
    }
  }
}

export function windowBox(
  m: HouseKit,
  x: number,
  y: number,
  z: number,
  w = 0.42,
  h = 0.55,
  shutters = 0,
  arched = false,
  closed = false
) {
  const half = w * 0.5,
    bot = y - h / 2,
    top = y + h / 2
  m.box(x, y, z, w + 0.095, h + 0.09, 0.07, Dark)
  if (closed && shutters && !arched) {
    m.box(x, bot - 0.045, z + 0.055, w + 0.19, 0.075, 0.19, 0xa8977b, Skin.Rock)
    for (const sign of [-1, 1]) {
      const leaf = x + sign * w * 0.251
      m.box(leaf, y, z + 0.064, w * 0.474, h + 0.005, 0.066, shutters, Skin.Board, 0.78)
      m.beam(
        [leaf + sign * w * 0.154, bot + h * 0.19, z + 0.101],
        [leaf - sign * w * 0.154, top - h * 0.19, z + 0.101],
        0.028,
        tint(shutters, 0.76),
        0.022
      )
      for (const d of [-1, 1]) {
        m.box(leaf, y + h * 0.32 * d, z + 0.109, w * 0.476, 0.034, 0.022, Metal)
        m.cylinder(x + sign * (half + 0.011), y + h * 0.32 * d - 0.053, z + 0.112, 0.013, 0.013, 0.094, Dark, 6)
      }
    }
    m.box(x, y - 0.04, z + 0.127, 0.117, 0.027, 0.02, Metal)
    m.box(x + 0.047, y - 0.04, z + 0.139, 0.017, 0.056, 0.018, Gold)
    return
  }
  if (arched) {
    // One sheet of glass from the sill to the crown of the arch, so the
    // room behind it and the leading run on without a seam.
    const total = h + half,
      spring = half / total
    m.face(
      [
        [x - half, bot, z + 0.055],
        [x + half, bot, z + 0.055],
        [x + half, top, z + 0.055],
        [x - half, top, z + 0.055],
      ],
      0x30414d,
      Skin.Glass,
      [
        [0, 1],
        [1, 1],
        [1, spring],
        [0, spring],
      ]
    )
    for (let i = 0; i < 8; i++) {
      const a = (i * Math.PI) / 8,
        b = ((i + 1) * Math.PI) / 8
      m.face(
        [
          [x, top, z + 0.055],
          [x + Math.cos(a) * half, top + Math.sin(a) * half, z + 0.055],
          [x + Math.cos(b) * half, top + Math.sin(b) * half, z + 0.055],
        ],
        0x30414d,
        Skin.Glass,
        [
          [0.5, spring],
          [0.5 + 0.5 * Math.cos(a), spring * (1 - Math.sin(a))],
          [0.5 + 0.5 * Math.cos(b), spring * (1 - Math.sin(b))],
        ]
      )
    }
    arch(m, x, top, z + 0.025, half, 0.058, 0.092, 7, 0xe2d1af)
  } else m.box(x, y, z + 0.04, w, h, 0.03, 0x30414d, Skin.Glass)
  const foot = m.world([x, bot, z]),
    ahead = m.world([x, bot, z + 1])
  const dx = ahead[0] - foot[0],
    dz = ahead[2] - foot[2]
  m.panes.push({ at: foot, out: [dx, 0, dz], w: w * Math.hypot(dx, dz) })
  m.box(x, bot - 0.045, z + 0.055, w + 0.19, 0.075, 0.19, 0xa8977b, Skin.Rock)
  m.box(x, y, z + 0.065, 0.04, h, 0.038, 0xbf9662)
  m.box(x, y + 0.07, z + 0.066, w, 0.04, 0.039, 0xb38a5d)
  if (shutters)
    for (const sign of [-1, 1]) {
      m.box(x + (half + w * 0.24 + 0.05) * sign, y, z + 0.023, w * 0.45, h + 0.035, 0.075, shutters, Skin.Board, 0.7)
      for (const a of [-1, 1])
        m.box(x + (half + w * 0.24 + 0.05) * sign, y + h * 0.32 * a, z + 0.065, w * 0.45, 0.036, 0.027, Metal)
    }
  // Leading follows the glass, inside the existing wooden transom.
  m.finish((k, royal) => {
    const oak = 0x875732
    for (const d of [-1, 1]) {
      k.box(x + d * (half + 0.024), y, z + 0.048, 0.039, h + 0.056, 0.048, oak, Skin.Wood, 0.74)
      k.box(x, y + d * (h * 0.5 + 0.021), z + 0.043, w + 0.12, 0.041, 0.046, oak, Skin.Wood)
      if (!shutters) continue
      const pos = x + (half + w * 0.24 + 0.05) * d
      k.beam(
        [pos - d * w * 0.185, y - h * 0.301, z + 0.062],
        [pos + d * w * 0.19, y + h * 0.311, z + 0.062],
        0.029,
        tint(shutters, 0.86),
        0.026
      )
      for (const q of [-1, 1]) {
        k.cylinder(pos - w * 0.222 * d, y + h * 0.32 * q - 0.035, z + 0.083, 0.012, 0.012, 0.07, 0x353533, 5)
        for (const s of [-1, 1]) stud(k, pos + w * 0.141 * s, y + h * 0.32 * q, z + 0.082, 0xb9a382)
      }
    }
    // The diamond leads are drawn by the glass itself (glass.ts).
    if (!royal || w < 0.249) return
    for (const d of [-1, 1])
      k.box(x + w * d * 0.31, bot - 0.089, z + 0.064, 0.052, 0.082, 0.115, 0xaa9580, Skin.Plaster)
  })
  m.lamp(x, y, z + 0.124)
}

/** Forged nail head, a mere glint. */
const stud = (k: Kit, x: number, y: number, z: number, c: number, r = 0.011) =>
  k.quad([x, y - r, z + 0.002], [x + r, y, z + 0.002], [x, y + r, z + 0.002], [x - r, y, z + 0.002], c)

/** A recessed plank door. Vertical grain, iron straps with flared ends and
 * the knocker are visible from the path. Depth stays inside the doorstep. */
export function door(m: HouseKit, x: number, y: number, z: number, w = 0.65, h = 1.02, color = Oak) {
  m.doors.push({ at: m.world([x, y, z]), yaw: m.heading, w, h })
  m.at(x, y, z, 0, () => {
    const post = tint(Wood, 0.92)
    m.box(0, h / 2, 0.017, w + 0.147, h + 0.076, 0.119, Dark, Skin.Wood, 0.61)
    for (const s of [-1, 1])
      m.beam([s * (w * 0.5 + 0.042), 0.012, 0.077], [s * (w * 0.5 + 0.042), h + 0.032, 0.077], 0.084, post, 0.115)
    m.box(0, h + 0.026, 0.084, w + 0.225, 0.094, 0.127, Wood, Skin.Wood)
    for (let i = 0; i < 6; i++) {
      const left = w * (i / 6 - 0.5),
        right = left + w / 6 - 0.006
      const a = left + 0.003,
        b = right + 0.003,
        front = 0.088 + 0.002 * Math.sin(i * 47)
      const oak = tint(color, 1.04 + Math.sin(i * 7) * 0.115)
      m.face(
        [
          [a, 0.018, front],
          [b, 0.018, front],
          [b, h - 0.01, front],
          [a, h - 0.01, front],
        ],
        oak,
        Skin.Wood,
        [
          [0, 0.07],
          [0, 0.91],
          [1, 0.91],
          [1, 0.07],
        ],
        [0.33, 0.39, 0.938, 0.91]
      )
    }
    const iron = 0x343238
    for (const a of [0.226, 0.786]) {
      m.box(-w * 0.084, h * a, 0.102, w * 0.857, 0.037, 0.023, iron)
      m.tri([w * 0.333, h * a - 0.035, 0.115], [w * 0.451, h * a, 0.115], [w * 0.333, h * a + 0.035, 0.115], iron)
    }
    m.box(w * 0.304, 0.482 * h, 0.101, 0.064, 0.108, 0.026, iron)
    m.blob(w * 0.304, 0.505 * h, 0.124, 0.026, 0.024, 0.021, Gold, 0.71, 0.01, Skin.Plain, true)
    m.box(0, -0.013, 0.167, w + 0.31, 0.131, 0.396, 0xb6ab99, Skin.Stone, 0.46)
    m.finish((k, royal) => {
      for (const s of [-1, 1]) {
        const x = s * (w * 0.5 + 0.046)
        k.box(x, 0.133, 0.081, 0.107, 0.194, 0.131, 0x897964, Skin.Stone, 0.73)
        k.box(x, h - 0.046, 0.08, 0.102, 0.049, 0.128, Oak, Skin.Wood)
        k.tube([x, h - 0.198, 0.126], [x - s * 0.154, h - 0.02, 0.126], 0.026, 0.028, Wood, Skin.Wood, 6)
        k.blob(x, h + 0.025, 0.154, 0.014, 0.014, 0.008, 0xb48b47)
      }
      for (const a of [0.226, 0.786]) {
        const v = h * a
        k.cylinder(-0.498 * w, v - 0.047, 0.114, 0.019, 0.019, 0.094, 0x49474b, 7)
        for (let i = 0; i < 5; i++) stud(k, w * (-0.417 + 0.174 * i), v, 0.116, 0x938777)
        if (royal)
          for (const d of [-1, 1]) {
            k.tube([0.229 * w, v, 0.116], [0.302 * w, v + d * 0.037, 0.116], 0.009, 0.008, iron, Skin.Plain, 6)
            k.tube(
              [0.302 * w, v + d * 0.037, 0.116],
              [0.302 * w, v + d * 0.058, 0.116],
              0.008,
              0.003,
              iron,
              Skin.Plain,
              6
            )
          }
      }
      const ring = (i: number): Vec => [
        w * 0.304 + 0.04 * Math.sin((i * tau) / 12),
        0.475 * h + 0.044 * Math.cos((i * tau) / 12),
        0.146 - 0.007 * Math.cos((tau * i) / 12),
      ]
      for (let i = 0; i < 12; i++) k.tube(ring(i), ring(i + 1), 0.008, 0.008, 0xc39c56, Skin.Plain, 5, false)
      k.box(0, 0.045, 0.112, w + 0.027, 0.045, 0.199, tint(Oak, 0.79), Skin.Wood)
      if (!royal) return
      for (let j = 0; j < 5; j++) {
        const d = w / 5,
          x = -0.5 * w + (j + 0.5) * d
        k.box(
          x,
          0.055 + 0.004 * Math.cos(j),
          0.283,
          d - 0.003,
          0.016,
          0.147,
          tint(Stone, 1 + 0.126 * Math.sin(j * 4.62)),
          Skin.Plaster
        )
      }
    })
  })
}

export { barrel, crate } from './props'
export function flowers(m: Kit, x: number, y: number, z: number, n: number, seed = 5) {
  bed(m, x, y, z, 0.62, 0.17, Math.ceil(n * 0.6), seed)
}
/** Nobody hangs out flowers before there is a roof. */
export const shell = { bare: false }
export function planter(m: Kit, x: number, y: number, z: number) {
  m.thing('planter', () => {
    if (shell.bare) return
    const seed = Math.floor((m.world([x, y, z])[2] + 0.216 + z + y) * 179)
    // A box of a metre under the sill, a hand and a half deep, on two irons.
    rough(() => {
      m.box(x, y, z - 0.03, 0.5, 0.1, 0.14, 0x7d4a2a, Skin.Wood, 0.62)
      m.box(x, y + 0.044, z + 0.041, 0.52, 0.02, 0.018, Oak, Skin.Wood)
      for (const d of [-1, 1]) {
        m.box(x + 0.252 * d, y + 0.044, z - 0.03, 0.018, 0.02, 0.14, Oak, Skin.Wood)
        m.box(x + 0.18 * d, y - 0.01, z + 0.043, 0.018, 0.11, 0.01, 0x4c4947)
      }
    })
    bed(m, x, y + 0.04, z - 0.03, 0.47, 0.12, 6, seed)
  })
}
export function chimney(m: HouseKit, x: number, y: number, z: number, h: number, smoke = true) {
  // Built up in lifts, so the stack leans and never stands quite true.
  const r = new Random(Math.round((x + z * 3 + h * 7) * 971)),
    lx = r.n(-0.045, 0.045),
    lz = r.n(-0.03, 0.03)
  const lifts = 3
  for (let i = 0; i < lifts; i++) {
    const t = ((i + 0.5) / lifts) ** 2
    m.box(
      x + lx * t,
      y + (h * (i + 0.5)) / lifts,
      z + lz * t,
      0.38 - 0.012 * i,
      h / lifts,
      0.39 - 0.012 * i,
      tint(0xb4937a, 0.94 + 0.05 * i),
      Skin.Stone,
      0.9
    )
  }
  const cx = x + lx,
    cz = z + lz
  m.box(cx, y + h - 0.15, cz, 0.42, 0.06, 0.43, 0xa4694a, Skin.Stone)
  m.box(cx, y + h - 0.05, cz, 0.48, 0.12, 0.49, 0x9c5d40, Skin.Stone)
  m.box(cx, y + h + 0.014, cz, 0.26, 0.022, 0.27, Ink)
  m.finish((k, royal) => {
    // Soot runs down from the mouth, clay pots break the skyline.
    if (!royal) return
    const r = new Random(Math.round(h * 971))
    for (const s of [-1, 1])
      k.cylinder(cx + s * 0.075, y + h + 0.01, cz, 0.062, 0.048, 0.17, tint(0xa65c3c, 1 + s * 0.08), 9)
    for (let i = 0; i < 7; i++)
      hewn(
        k,
        x + lx * 0.2 + r.pick([-1, 1]) * 0.172,
        y + r.n(0.2, 0.8) * h,
        z + r.n(-0.14, 0.14),
        0.055,
        0.075,
        r.n(0.09, 0.15),
        0,
        r.pick([0xa06a4c, 0xb08a70, 0x937a68]),
        i
      )
  })
  if (smoke) m.smoke.push(m.world([x, y + h, z]))
}
/** Hewn posts driven in by eye, split rails that sag between them. */
export function fence(m: Kit, a: Vec, b: Vec, h = 0.52) {
  m.thing('fence', () => {
    const l = Math.hypot(a[0] - b[0], a[2] - b[2])
    const n = Math.max(1, Math.round(l / 1.18))
    const r = new Random(Math.round(Math.abs(a[0] * 131 + a[2] * 77 + b[0] * 17)) + 5)
    const ux = (b[2] - a[2]) / (l || 1),
      uz = -(b[0] - a[0]) / (l || 1)
    // In a yard on a slope each post is driven into the ground where it stands.
    const ground = Kit.ground
    const rise = (x: number, z: number) => {
      if (!ground) return 0
      const q = m.world([x, 0, z]),
        g = ground(q[0], q[2])
      return Number.isNaN(g) ? 0 : g
    }
    const p = (t: number, dh: number, out = 0): Vec => {
      const x = a[0] + (b[0] - a[0]) * t + ux * out,
        z = a[2] + (b[2] - a[2]) * t + uz * out
      return [x, a[1] + (b[1] - a[1]) * t + dh + rise(x, z), z]
    }
    const rows = [0.36, 0.82].map(v => Array.from({ length: n + 1 }, () => h * v + r.n(-0.035, 0.035)))
    for (let i = 0; i <= n; i++) {
      const t = i / n,
        lean = r.n(-0.035, 0.035),
        top = h * r.n(0.98, 1.1),
        w = r.n(0.036, 0.048)
      limb(
        m,
        [
          { p: p(t, -0.12), r: w * 1.1 },
          { p: p(t, top * 0.6, lean * 0.6), r: w },
          { p: p(t, top, lean), r: w * 0.92 },
          { p: p(t, top + 0.05, lean * 1.1), r: 0.008 },
        ],
        6,
        tint(Wood, r.n(0.84, 1.24)),
        Skin.Wood
      )
      if (i === n) continue
      for (const row of rows) {
        const over = 0.09 / l
        const tone = tint(Oak, r.n(0.78, 1.12)),
          q = r.n(0.024, 0.032)
        limb(
          m,
          [
            { p: p(t - over, row[i] + r.n(-0.01, 0.014), 0.045), r: q * 0.8, s: q * 1.1 },
            { p: p(t + 0.5 / n, (row[i] + row[i + 1]) / 2 - r.n(0.005, 0.03), 0.05), r: q * 0.85, s: q * 1.3 },
            { p: p(t + 1 / n + over, row[i + 1], 0.045), r: q * 0.7, s: q },
          ],
          5,
          tone,
          Skin.Wood
        )
      }
    }
  })
}

/** Six ash felloes under an iron tyre, tapered spokes, a turned nave with
 * its bands and linch pin. The spokes lean outwards (`dish`), so a wheel has
 * a front and a back and does not look punched out of a board. */
export function wheel(m: Kit, x: number, y: number, z: number, r: number, spokes = 12, out = 1, yaw = 0) {
  m.at(x, y, z, yaw + (out < 0 ? Math.PI : 0), () => {
    const n = 24,
      w = r * 0.088,
      rim = r * 0.8,
      tyre = r * 0.955
    const wood = paint(0x835a37),
      iron = paint(0x5a544f)
    const band = (sections: [number, number][], tone: Vec, wear: number[], joints: boolean) => {
      const rings = sections.map(([l, d]) =>
        Array.from({ length: n }, (_, i): Vec => [Math.cos((i * tau) / n) * l, Math.sin((i * tau) / n) * l, d])
      )
      const { points, index } = weave(rings)
      m.patch(
        points,
        index,
        points.map((_, i) => {
          const a = i % n
          const piece = joints
            ? 0.88 + 0.22 * Math.abs(Math.sin(Math.floor(a / 4) * 2.4 + r * 9))
            : 0.94 + 0.12 * (a % 2)
          return scaled(tone, wear[Math.floor(i / n)] * piece)
        }),
        joints ? Skin.Wood : Skin.Plain,
        0.5
      )
    }
    band(
      [
        [rim, w * 0.86],
        [rim, -w * 0.86],
        [tyre, -w],
        [tyre, w],
        [rim, w * 0.86],
      ].reverse() as [number, number][],
      wood,
      [0.8, 1.1, 1.1, 0.72, 0.8],
      true
    )
    band(
      [
        [tyre, w * 0.9],
        [r, w * 0.98],
        [r, -w * 0.98],
        [tyre, -w * 0.9],
      ],
      iron,
      [0.8, 1.35, 1.35, 0.8],
      false
    )
    for (let i = 0; i < 6; i++) {
      // The dowelled joints between two felloes.
      const a = ((i + 0.02) * tau) / 6,
        b = a + 0.018 / r
      for (const s of [-1, 1]) {
        const p = (t: number, l: number): Vec => [Math.cos(t) * l, Math.sin(t) * l, s * w * 1.02]
        m.quad(p(a, rim), p(b, rim), p(b, tyre), p(a, tyre), 0x2e2018)
      }
    }
    const dish = r * 0.085
    for (let i = 0; i < spokes; i++) {
      const a = ((i + 0.5) * tau) / spokes,
        c = Math.cos(a),
        s = Math.sin(a)
      const p = (l: number, d: number): Vec => [c * l, s * l, d]
      limb(
        m,
        [
          { p: p(r * 0.12, dish), r: r * 0.034, s: r * 0.05 },
          { p: p(r * 0.4, dish * 0.55), r: r * 0.04, s: r * 0.032 },
          { p: p(rim * 1.01, 0), r: r * 0.03, s: r * 0.026 },
        ],
        5,
        tint(0x94683f, 0.88 + 0.2 * Math.abs(Math.sin(i * 1.7))),
        Skin.Wood
      )
    }
    // The nave is turned from elm; its profile runs along the axle.
    const profile: [number, number, number][] = [
      [0.02, -0.24, 0.6],
      [0.115, -0.24, 0.8],
      [0.13, -0.17, 1],
      [0.185, -0.05, 1.05],
      [0.19, 0.12, 1.1],
      [0.13, 0.25, 1],
      [0.112, 0.36, 1.1],
      [0.06, 0.36, 0.5],
      [0.055, 0.42, 0.7],
      [0.004, 0.42, 0.8],
    ]
    const sides = 11
    const nave = weave(
      profile.map(([l, d]) =>
        Array.from({ length: sides }, (_, i): Vec => [
          Math.cos((i * tau) / sides) * l * r,
          Math.sin((i * tau) / sides) * l * r,
          d * r,
        ])
      )
    )
    m.patch(
      nave.points,
      nave.index,
      nave.points.map((_, i) => {
        const row = Math.floor(i / sides)
        return scaled(row > 6 ? iron : paint(0x7a4f2e), profile[row][2])
      }),
      Skin.Plain,
      0.4
    )
    for (const [l, d] of [
      [0.137, -0.17],
      [0.137, 0.26],
    ]) {
      const hoop = weave(
        [0, 1].map(k =>
          Array.from({ length: sides }, (_, i): Vec => [
            Math.cos((i * tau) / sides) * (l + 0.012) * r,
            Math.sin((i * tau) / sides) * (l + 0.012) * r,
            (d - 0.03 + k * 0.06) * r,
          ])
        )
      )
      m.patch(
        hoop.points,
        hoop.index,
        hoop.points.map((_, i) => scaled(iron, i < sides ? 0.9 : 1.3))
      )
    }
  })
}

export type Load = 'sacks' | 'hay' | 'barrels' | 'wood'
/** What a wagon carries, on a floor of 2w by 2l whose length runs along x. */
export function cargo(m: Kit, load: Load, l: number, w: number, y: number) {
  if (load === 'sacks') {
    for (const [a, b, s, lean] of [
      [-0.62, -0.42, 1.12, 0.03],
      [-0.55, 0.46, 1.05, -0.05],
      [0.02, -0.48, 1.08, 0.05],
      [0.08, 0.44, 1.16, 0.02],
      [0.64, -0.36, 1.02, -0.08],
      [0.62, 0.48, 0.96, 0.04],
    ])
      sack(m, a * l, y, b * w, s, { lean, yaw: a * 9 + b * 5 })
  } else if (load === 'hay') {
    hayload(m, y, l * 1.06, w * 1.08, 0.47)
  } else if (load === 'barrels') {
    for (const [a, b] of [
      [-0.52, -0.44],
      [-0.5, 0.46],
      [0.05, 0],
      [0.56, -0.46],
      [0.54, 0.44],
    ])
      barrel(m, a * l, y, b * w, 0.88)
  } else
    for (let j = 0; j < 3; j++)
      for (let i = 0; i < 4 - j; i++) {
        const z = (i - (3 - j) / 2) * w * 0.52
        log(m, [-l * 1.08, y + 0.085 + j * 0.142, z], [l * 0.98, y + 0.085 + j * 0.142, z], 0.08, i * 3 + j * 7 + 2)
      }
}
/** A two-wheeled cart at rest on its shafts, sides held by ash stakes. */
export function cart(m: Kit, x: number, y: number, z: number, a: number, load: boolean | Load = true) {
  const kind: Load | null = load === true ? 'sacks' : load || null
  m.at(x, y, z, a, () =>
    m.thing('cart', () => {
      // Wheels of 1.1 m, a bed 1.2 m wide at knee height, 1.6 m track.
      const r = 0.28,
        deck = 0.4,
        w = 0.3,
        l = 0.62
      rough(() => {
        for (let i = 0; i < 5; i++)
          m.box(
            0,
            deck,
            (i - 2) * 0.132,
            l * 2 * (0.99 + 0.02 * (i % 2)),
            0.035,
            0.124,
            tint(Oak, 0.8 + 0.09 * ((i * 3) % 4)),
            Skin.Wood,
            0.8
          )
        for (const i of [-1, 0, 1]) m.box(i * l * 0.8, deck - 0.045, 0, 0.07, 0.06, w * 2.05, Wood, Skin.Wood)
        for (const s of [-1, 1]) {
          for (let i = 0; i < 2; i++)
            m.box(
              0,
              deck + 0.11 + i * 0.125,
              s * (w + 0.018 + i * 0.022),
              l * 2.03,
              0.105,
              0.022,
              tint(Oak, 0.94 + 0.13 * ((i + s) & 1)),
              Skin.Wood,
              0.86
            )
          for (const i of [-0.86, -0.06, 0.8])
            m.beam([i * l, deck - 0.05, s * (w + 0.034)], [i * l, deck + 0.35, s * (w + 0.085)], 0.04, Wood)
          // A long shaft runs from under the deck and curves down to rest.
          limb(
            m,
            [
              { p: [-l, deck - 0.06, s * 0.24], r: 0.03 },
              { p: [l, deck - 0.05, s * 0.25], r: 0.032 },
              { p: [l + 0.5, deck - 0.03, s * 0.27], r: 0.028 },
              { p: [l + 1.02, deck + 0.055, s * 0.235], r: 0.02 },
            ],
            6,
            0x7b5030,
            Skin.Wood
          )
          m.tube([l * 0.86, deck - 0.05, s * 0.2], [l * 0.98, 0, s * 0.2], 0.022, 0.019, Wood, Skin.Wood, 6)
        }
        for (let i = 0; i < 2; i++)
          m.box(
            -l - 0.012,
            deck + 0.11 + i * 0.125,
            0,
            0.022,
            0.105,
            w * 2 + i * 0.04,
            tint(Oak, 1.02 - i * 0.12),
            Skin.Wood,
            0.86
          )
        m.box(l + 0.01, deck + 0.1, 0, 0.022, 0.1, w * 2, tint(Oak, 0.9), Skin.Wood, 0.86)
        m.box(-0.06, r, 0, 0.07, 0.07, w * 2 + 0.2, 0x5d3b22, Skin.Wood)
      })
      for (const s of [-1, 1]) wheel(m, -0.06, r, s * (w + 0.1), r, 12, s)
      if (kind) cargo(m, kind, l, w, deck + 0.02)
    })
  )
}

/** Felled trunks, held by two stakes at each side of the pile. */
export function timber(m: Kit, x: number, y: number, z: number, num = 3) {
  m.thing('timber', () => {
    const r = new Random(num * 17 + Math.round(Math.abs(x * 31)))
    for (let j = 0; j < num; j++)
      for (let i = 0; i < num - j; i++) {
        const h = y + 0.106 + j * 0.186,
          px = x + i * 0.231 + j * 0.116
        const a = r.n(-0.07, 0.07)
        log(m, [px, h, z - 0.67 + a], [px, h, z + 0.67 + a], 0.109 * r.n(0.9, 1.05), i * 5 + j * 11 + num, 9)
      }
    for (const s of [-1, 1])
      for (const e of [0, 1])
        m.beam(
          [x + (e ? (num - 1) * 0.231 + 0.13 : -0.13), y - 0.05, z + s * 0.42],
          [x + (e ? (num - 1) * 0.231 + 0.16 : -0.16), y + 0.33, z + s * 0.42],
          0.05,
          Oak
        )
  })
}
export function lantern(m: HouseKit, x: number, y: number, z: number) {
  // A lantern of 0.3 m glass on an arm that still reaches the wall.
  m.thing('lantern', () => {
    m.at(
      x,
      y,
      z,
      0,
      () => {
        m.box(0, 0, 0, 0.125, 0.203, 0.125, 0xffc15a, Skin.Glass)
        m.cylinder(0, 0.092, 0, 0.136, 0.03, 0.09, Dark, 4)
        m.cylinder(0, -0.15, 0, 0.052, 0.11, 0.07, Metal, 4)
        m.finish(k => {
          for (const d of [-1, 1])
            for (const q of [-1, 1]) k.cylinder(0.061 * d, -0.091, 0.061 * q, 0.009, 0.009, 0.192, Dark, 5)
          for (const d of [-1, 1])
            k.tube([-0.062 * d, -0.082, 0.064], [0.062 * d, 0.082, 0.064], 0.005, 0.005, Metal, Skin.Plain, 5)
        })
      },
      0.74
    )
    m.finish(k => k.tube([x, y + 0.119, z], [x, y + 0.15, z - 0.171], 0.012, 0.012, Metal))
    m.lamp(x, y, z)
  })
}
/** A dry-stone ring with a worn coping, a winch on two crutches and a
 * bucket on its rope over real water. */
export function well(m: Kit) {
  m.thing('well', () => {
    const r = new Random(77)
    const n = 15
    for (let j = 0; j < 4; j++) {
      const lift = j * 0.118
      for (let i = 0; i < n; i++) {
        if (j === 3) continue
        const a = ((i + (j % 2) * 0.5) * tau) / n,
          w = (tau * 0.6) / n
        const l = 0.6 + r.n(-0.016, 0.016)
        hewn(
          m,
          Math.sin(a) * l,
          lift - 0.035,
          Math.cos(a) * l,
          w * r.n(0.93, 1.02),
          0.126,
          0.17,
          a,
          r.pick([0xaaa190, 0x99907f, 0xb6ac98, 0x8f8a7e]),
          i + j * 31
        )
      }
    }
    for (let i = 0; i < 10; i++) {
      const a = ((i + 0.3) * tau) / 10
      hewn(
        m,
        Math.sin(a) * 0.585,
        0.33,
        Math.cos(a) * 0.585,
        0.375,
        0.085,
        0.215,
        a,
        r.pick([0xc0b6a2, 0xb0a792, 0xa9a08e]),
        i + 200
      )
    }
    turned(
      m,
      [0, 0, 0],
      [
        [0.51, -0.05],
        [0.51, 0.34],
      ],
      16,
      row => paint(row ? 0x6d675c : 0x2e2f2c),
      { skin: Skin.Rock }
    )
    // The surface lies deep in the shaft, dark at the rim and bright inside.
    turned(
      m,
      [0, 0.13, 0],
      [
        [0.51, 0],
        [0.3, 0.004],
      ],
      16,
      row => paint(row ? 0x4c6f7c : 0x1d2b31),
      { cap: true }
    )
    for (const i of [-1, 1]) {
      m.beam([i * 0.6, 0.2, 0], [i * 0.56, 1.5, 0], 0.1, Wood)
      m.beam([i * 0.58, 1.12, 0], [i * 0.57, 1.42, 0.3], 0.055, Oak)
      m.beam([i * 0.58, 1.12, 0], [i * 0.57, 1.42, -0.3], 0.055, Oak)
      const eave = 0.6
      const corner: Vec[] = [
        [-0.86, 1.31, eave * i],
        [0.86, 1.31, eave * i],
        [0.84, 1.74, 0],
        [-0.84, 1.74, 0],
      ]
      m.quad(corner[0], corner[1], corner[2], corner[3], 0x8a4a2c, Skin.Tile, [0.72, 0.8, 1.05, 1])
      roofPlane(m, corner[0], corner[1], corner[2], corner[3], 0xa2512f, Skin.Tile, 3 + i)
      m.beam(corner[0], corner[1], 0.045, Wood)
      for (const q of [-1, 1]) m.beam([q * 0.83, 1.29, eave * 1.02 * i], [q * 0.83, 1.75, 0], 0.055, Wood)
    }
    ridge(m, [-0.88, 1.735, 0], [0.88, 1.735, 0], 0xa2512f)
    m.box(0, 1.72, 0, 1.74, 0.06, 0.07, 0x8a4a2c)
    // Winch at 1.25 m, the crank at the height of a hand, the bucket half
    // down in the shaft.
    const axle = 0.62
    m.tube([-0.66, axle, 0], [0.74, axle, 0], 0.03, 0.03, Oak, Skin.Wood, 8)
    log(m, [-0.3, axle, 0], [0.34, axle, 0], 0.075, 4, 10, true)
    m.tube([0.74, axle, 0], [0.75, axle - 0.16, 0.11], 0.018, 0.018, 0x4f4b49, Skin.Plain, 6)
    m.tube([0.75, axle - 0.16, 0.11], [0.87, axle - 0.16, 0.11], 0.018, 0.02, Oak, Skin.Wood, 6)
    for (let i = 0; i < 5; i++) turnedRope(m, -0.03 + i * 0.026, axle)
    rope(m, [0.03, axle, 0.088], [0.03, 0.47, 0.088], 0.012)
    m.tube([-0.055, 0.37, 0.088], [0.03, 0.48, 0.088], 0.007, 0.007, 0x55504b, Skin.Plain, 4)
    m.tube([0.115, 0.37, 0.088], [0.03, 0.48, 0.088], 0.007, 0.007, 0x55504b, Skin.Plain, 4)
    bucket(m, 0.03, 0.2, 0.088, 1)
  })
}
function turnedRope(m: Kit, x: number, y: number) {
  const n = 9,
    { points, index } = weave(
      [-1, 0, 1].map(d =>
        Array.from({ length: n }, (_, i): Vec => {
          const a = (-i * tau) / n,
            l = d ? 0.078 : 0.092
          return [x + d * 0.013, y + Math.sin(a) * l, Math.cos(a) * l]
        })
      )
    )
  m.patch(
    points,
    index,
    points.map((_, i) => scaled(paint(0xb79a68), Math.floor(i / n) === 1 ? 1.05 : 0.55))
  )
}

/** Weather has broken the plaster open. Mortar and bricks look out, the
 * torn rim of the lime coat stands a finger proud of them. */
export function spall(m: Kit, x: number, y: number, z: number, r: number, lime: number, seed: number) {
  m.finish((k, royal) => {
    if (!royal) return
    const rnd = new Random(seed * 517 + 3),
      n = 13
    const reach = Array.from({ length: n }, () => r * rnd.n(0.58, 1.12))
    const ring = (f: number, dz: number, grow = 0) =>
      reach.map((l, i): Vec => {
        const a = (i * tau) / n
        return [x + Math.sin(a) * (l * f + grow) * 1.15, y + Math.cos(a) * (l * f + grow) * 0.8, z + dz]
      })
    const coat = paint(lime)
    const rows = [ring(1, 0, 0.024), ring(1, 0.011, 0.006), ring(1, 0.003, -0.007)]
    const { points, index } = weave(rows)
    k.patch(
      points,
      index,
      points.map((_, i) => scaled(coat, [0.93, 1.08, 0.5][Math.floor(i / n)])),
      Skin.Plaster,
      0.3
    )
    const hole = ring(1, 0.003)
    k.patch(
      [[x, y, z + 0.003], ...hole],
      hole.flatMap((_, i) => [0, ((i + 1) % n) + 1, i + 1]),
      [paint(0x8c7a66), ...hole.map(() => paint(0x54463a))],
      Skin.Rock
    )
    // Courses of brick, only as far as the plaster has gone.
    const h = 0.052,
      w = 0.115
    for (let j = -4; j <= 4; j++)
      for (let i = -3; i <= 3; i++) {
        const bx = (i + (j & 1) * 0.5) * w,
          by = j * h
        const a = Math.atan2(bx / 1.15, by / 0.8),
          l = reach[((Math.round((a * n) / tau) % n) + n) % n]
        if (Math.hypot(bx / 1.15, by / 0.8) > l - 0.045) continue
        hewn(
          k,
          x + bx,
          y + by - h * 0.42,
          z + 0.001,
          w * 0.9,
          h * 0.82,
          0.02,
          0,
          rnd.pick([0xa2573a, 0x8d4a34, 0xb46a48]),
          i * 9 + j
        )
      }
  })
}
