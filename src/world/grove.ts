import { Kit, type Vec } from './kit'
import { Skin } from './materials'
import { Random } from './random'

const circle = (a: number, y: number, d: number): Vec => [Math.sin(a) * d, y, Math.cos(a) * d]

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
