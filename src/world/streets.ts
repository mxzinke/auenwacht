import { beside, dist, segment, type Point, type State } from '../state'
import { Kit, type Vec } from './kit'
import type { Land } from './land'
import { Skin } from './materials'
import { Random, hash } from './random'
import { Oak, tint, Wood } from './palette'

export interface Lane {
  a: Point
  b: Point
  face: number
  side: number
  sites: number[]
  pitch: number
}

/** Reconstruct continuous frontages after individual builds, demolition
 * or reloading a save. Buildings need not have consecutive identifiers. */
export function streets(state: State) {
  const result: Lane[] = []
  const key = (p: Point) => p.join('/')
  const walls = state.towns.flatMap(t => t.walls)
  for (const [side, t] of state.towns.entries()) {
    const lots = new Map(t.buildings.flatMap((b, i) => (b?.kind === 'gable' ? [[key(b.at), { b, i }] as const] : [])))
    for (const { b, i } of lots.values()) {
      const bearing = b.bearing ?? 0
      const face = (Math.round((bearing * 4) / Math.PI) + 8) % 8
      const forward = (at: Point) => project(at, bearing, 0, 1.886)
      const neighbour = (n: number) => {
        const q = lots.get(key(beside(b.at, face, n)))
        if (!q || q.b.bearing !== bearing) return
        const a = forward(beside(b.at, face, n > 0 ? n - 1 : 0)),
          end = forward(q.b.at)
        if (
          walls.some(
            w =>
              segment(a, w.a, w.b) < 0.37 ||
              segment(end, w.a, w.b) < 0.37 ||
              segment([(a[0] + end[0]) * 0.5, (a[1] + end[1]) * 0.5], w.a, w.b) < 0.66
          )
        )
          return
        return q
      }
      if (neighbour(-1)) continue
      const sites = [i]
      for (let i = 1; i < lots.size; i++) {
        const lot = neighbour(i)
        if (!lot) break
        sites.push(lot.i)
      }
      const a = forward(b.at),
        end = forward(beside(b.at, face, sites.length - 1))
      result.push({ a, b: end, sites, face: bearing, side, pitch: dist(b.at, beside(b.at, face, 1)) })
    }
  }
  return result
}

export function project(p: Point, angle: number, u: number, v: number): Point {
  const c = Math.cos(angle),
    s = Math.sin(angle)
  return [p[0] + c * u + s * v, p[1] - s * u + c * v]
}

/** Narrow stoops in front of each house leave the middle dirt lane for
 * carts. A paved road through it is still a separate purchase. */
export function verge(land: Land, lane: Lane, fine: boolean) {
  const k = new Kit(),
    { a, face, sites, pitch } = lane
  const pt = (s: number, v: number, y = 0): Vec => {
    const [x, z] = project(a, face, s, v)
    return [x, land.y(x, z) + y, z]
  }
  sites.forEach((site, i) => {
    const seed = hash(site, 47)
    const r = new Random(seed * 0xffffffff)
    const x = i * pitch
    const stones = fine ? 10 : 8
    for (let j = 0; j < 3; j++) {
      const v = -0.806 + j * 0.17
      const w = pitch / stones
      for (let n = 0; n < stones; n++) {
        const l = x - pitch * 0.5 + n * w + 0.009,
          h = l + w - 0.018,
          d = r.n(0.145, 0.168)
        const floor = r.n(0.021, 0.036)
        const color = tint(r.pick([0xbdab91, 0x9d8b77, 0x9b8a78, 0xbbae95]), r.n(0.854, 1.139))
        const a = pt(l, v, floor),
          b = pt(l, v + d, floor),
          c = pt(h, v + d, floor),
          e = pt(h, v, floor)
        k.quad(a, b, c, e, color, Skin.Rock, [0.72, 0.903, 1, 0.952])
        if (fine) {
          k.quad(b, pt(l, v + d + 0.013, -0.012), pt(h, v + d + 0.013, -0.012), c, tint(color, 0.713))
          k.quad(a, pt(l - 0.009, v, -0.014), pt(l - 0.009, v + d, -0.014), b, tint(color, 0.612))
        }
      }
    }
    // A seat outside the house at the end of the lane.
    if (seed > 0.622 && fine) {
      const side = -Math.sign(site % 3 === 0 ? 1 : -1)
      const [x0, y, z0] = pt(x + 0.734 * side, -0.506, 0.013)
      k.at(x0, y, z0, face, () => {
        for (const n of [-1, 1]) {
          k.box(0.209 * n, 0.104, 0, 0.066, 0.247, 0.199, Wood, Skin.Wood)
          k.box(0, 0.229, n * 0.052, 0.61, 0.039, 0.096, Oak, Skin.Board)
        }
      })
    }
  })
  return k
}
