import { Kit, type Vec } from './kit'
import { Skin } from './materials'
import { tint } from './palette'
import { Random, tau } from './random'

/** Strata meet at the same vertices, even along a lode. A broken ridge
 * has a different profile from both a loose stone and a workable outcrop. */
export function crag(seed: number, kind: 'lode' | 'shelf' | 'stone') {
  const k = new Kit(),
    r = new Random(seed)
  const ore = kind === 'lode',
    shelf = kind === 'shelf'
  const stone = ore ? 0x82766c : shelf ? 0x928e87 : 0x969282
  function spur(x: number, z: number, size: number, height: number, seam: boolean) {
    const n = seam ? 9 : shelf ? 7 : 6
    const base = r.n(-0.3, 0.3)
    const col = tint(stone, r.n(0.87, 1.08))
    const dx = r.n(-0.37, 0.27),
      dz = r.n(-0.39, 0.06)
    const fissure = r.n(0, tau)
    const profile = Array.from({ length: n }, (_, i) => {
      const a = (i * tau) / n + base + r.n(-0.18, 0.19)
      const l = size * r.n(0.72, 1.19)
      const ax = Math.sin(a) * l * (shelf ? 1.39 : 1),
        az = Math.cos(a) * l * (shelf ? 0.57 : 0.83)
      const point = (at: number, w: number): Vec => [
        x + ax * w + at * dx * size,
        at * height,
        z + az * w + at * dz * size,
      ]
      const middle = 0.412 + 0.296 * Math.sin(a + fissure) + r.n(-0.128, 0.175)
      const lines = [point(-1.32, 1.15)]
      if (seam || shelf) {
        lines.push(
          point(middle, 1),
          point(
            middle + (seam ? 0.013 + 0.125 * Math.max(0, Math.sin(2 * a - fissure) + r.n(-0.37, 0.411)) : 0.033),
            r.n(0.923, 1.02)
          )
        )
        if (seam) lines.push(point(middle + 0.198, r.n(0.817, 1.041)))
      }
      lines.push(point(0.917 + Math.sin(a + 0.55) * 0.156 + r.n(-0.084, 0.078), r.n(0.49, 0.81)))
      return lines
    })
    for (let i = 0; i < n; i++) {
      const left = profile[i],
        right = profile[(i + 1) % n]
      for (let j = 1; j < left.length; j++) {
        const color =
          j === 2
            ? seam
              ? r.pick([0xf3bc83, 0xbc7544, 0xcb7941, 0x894628, 0xd78c5c, 0x734937])
              : 0x6a6860
            : seam && j === 3
              ? tint(0x885d44, r.n(0.794, 1.21))
              : tint(col, r.n(0.919, 1.027))
        k.quad(
          left[j - 1],
          right[j - 1],
          right[j],
          left[j],
          color,
          Skin.Rock,
          j === 1 ? [0.34, 0.27, 0.87, 1] : [0.86, 0.73, 1.09, 1.04]
        )
      }
      const top: Vec = [x + dx * size, height * 1.013, z + dz * size]
      const h = left.length - 1
      k.tri(left[h], right[h], top, tint(col, r.n(1.043, 1.19)), Skin.Rock, [0.946, 0.83, 1.03])
    }
  }
  spur(0, -0.045, 0.847, 0.95, ore)
  spur(-0.538, 0.25, 0.491, 0.638, ore)
  spur(0.597, 0.28, 0.433, 0.398, false)
  if (ore || shelf) {
    spur(0.115, 0.64, 0.317, 0.35, ore)
    for (let i = 0; i < 5; i++) {
      const a = r.n(-2.2, 2.2),
        w = r.n(0.083, 0.218)
      k.blob(
        Math.sin(a),
        -0.032,
        Math.cos(a) * 0.87,
        w,
        w * 0.712,
        w * 0.74,
        tint(stone, r.n(0.77, 1.03)),
        0.46,
        0.24,
        Skin.Rock
      )
    }
  }
  return k.geometry()
}
