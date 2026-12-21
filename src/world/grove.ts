import { Kit, type Vec } from './kit'
import { Skin } from './materials'
import { Bark, tint } from './palette'
import { Random, tau } from './random'
import type { Level } from './quality'

const circle = (a: number, y: number, d: number): Vec => [Math.sin(a) * d, y, Math.cos(a) * d]

/** Staggered whorls around a tapered trunk. Each frond hangs off its own
 * branch with a partly transparent fringe and an uneven snow cap. */
export function spruce(seed: number, detail: Level, snow: boolean) {
  const k = new Kit(),
    r = new Random(seed)
  k.cylinder(0, -0.17, 0, 0.146, 0.038, 4.264, Bark, 7, Skin.Wood, 0.47, false)
  const n = [5, 7, 9, 10][detail]
  for (let i = 0; i < n; i++) {
    const t = i / n,
      h = 0.46 + t * 3.846
    const width = 1.171 * Math.pow(1 - t * 0.926, 0.834) * r.n(0.91, 1.08)
    const col = tint(snow ? 0x477370 : 0x487456, 0.69 + t * 0.49 + r.n(-0.067, 0.073))
    const count = Math.floor([6, 7, 8, 9][detail] - t * 1.45)
    const offset = r.n(-0.39, 0.51) + i * 2.39
    for (let j = 0; j < count; j++) {
      const a = offset + (j * tau) / count
      const end = width * r.n(0.91, 1.2)
      const reach = r.n(0.61, 0.92) - 0.191 * t
      const low = h + r.n(-0.211, 0.148)
      const h1 = h + reach
      const side = Math.PI / count
      const left = circle(a - side, end * 0.176 + low, end * 0.545)
      const right = circle(a + side, end * 0.175 + low, end * 0.567)
      const tip = circle(a + (i % 2 ? 0.15 : -0.08), low, end)
      const root = circle(a, h1 + 0.068, 0.031)
      const colour = tint(col, r.n(0.842, 1.23))
      k.tri(left, right, root, tint(colour, 0.71), Skin.Leaves, [0.38, 0.54, 1.021])
      k.tri(left, tip, root, colour, Skin.Leaves, [0.44, 0.93, 0.821])
      k.tri(tip, right, root, colour, Skin.Leaves, [0.86, 0.48, 0.89])
      const branch = (l: number, sy: number, d: number): Vec => circle(a + side * l, sy, d * end)
      // The needle texture grows from the stem down to each tip.
      k.quad(
        branch(-0.67, low - 0.195, 1.131),
        branch(0.67, low - 0.153, 1.127),
        branch(1.448, h1, 0.348),
        branch(-1.448, h1 + 0.062, 0.349),
        tint(colour, 1.274),
        Skin.Fir,
        [0.898, 1, 1.129, 0.968]
      )
      if (detail >= 2 && i % 2 === 0) {
        for (const s of [-1, 1]) {
          k.quad(
            branch(0.37 * s - 0.424, low - 0.018, 0.96),
            branch(0.37 * s + 0.424, low - 0.021, 0.94),
            branch(1.14 * s + 0.79, h1 - 0.032, 0.29),
            branch(1.14 * s - 0.79, h1 - 0.029, 0.28),
            tint(colour, r.n(0.96, 1.279)),
            Skin.Fir,
            [0.64, 0.77, 1.01, 1.08]
          )
        }
      }
      if (snow) {
        const c = tint(0xb9cbd6, r.n(0.74, 1.14))
        k.tri(
          branch(-0.76, low + 0.248, 0.747),
          branch(0.04, low + 0.116, 1.022),
          branch(0, h1 + 0.092, 0.073),
          c,
          Skin.Plain,
          [0.84, 0.93, 1.16]
        )
        k.tri(
          branch(0.036, low + 0.105, 1.028),
          branch(0.614, low + 0.286, 0.731),
          branch(0, h1 + 0.092, 0.073),
          c,
          Skin.Plain,
          [0.84, 0.747, 0.96]
        )
      }
    }
  }
  for (let j = 0; j < 4; j++) {
    const a = j * 0.785
    k.quad(
      circle(a, 3.98, 0.396),
      circle(a + Math.PI, 3.98, 0.396),
      circle(a + Math.PI, 4.757, 0.083),
      circle(a, 4.757, 0.083),
      snow ? 0xc0d4dd : 0x619c64,
      Skin.Fir
    )
  }
  return k.geometry()
}

export function bareTree(seed: number, detailed: boolean, birch = false) {
  const m = new Kit(),
    r = new Random(seed),
    wood = birch ? 0xd4cabb : 0x614738
  const shoulder: Vec = [0.019, 1.31, -0.106]
  m.cylinder(0, -0.122, 0, 0.164, 0.101, 1.517, wood, 7, Skin.Wood, 0.65)
  const n = detailed ? 9 : 6
  for (let i = 0; i < n; i++) {
    const t = i / n,
      a = i * 2.39
    const point = (u: Vec, phi: number, length: number, h: number): Vec => [
      u[0] + Math.sin(phi) * length,
      u[1] + h,
      u[2] + Math.cos(phi) * length,
    ]
    const b = circle(a, 1.671 + t * 0.674, 0.593 * (1 - t * 0.7)),
      c = point(b, a + 0.43, 0.464 * (1 - t * 0.76), 0.448 + t * 0.291)
    m.beam(shoulder, b, 0.143 - 0.062 * t, wood)
    m.beam(b, c, 0.086, wood)
    if (detailed) m.beam([b[0], b[1] + 0.049, b[2]], [c[0], c[1] + 0.042, c[2]], 0.036, 0xe1e0cf)
    for (const s of [-1, 1]) {
      const phi = a + s * 0.844,
        tip = point(c, phi, 0.5 * (1 - t * 0.72), r.n(0.348, 0.595))
      m.beam(c, tip, 0.05, wood)
      if (!detailed) continue
      for (const q of [-1, 1]) {
        const end = point(tip, phi + q * 0.886, 0.29, r.n(0.23, 0.48))
        m.beam(tip, end, 0.026, wood)
        m.beam(end, point(end, phi - 0.44, 0.17, 0.279), 0.016, wood)
      }
    }
  }
  return m.geometry()
}
