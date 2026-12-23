import { type HouseKit } from './details'
import { type Kit, type Vec } from './kit'
import { Random, tau } from './random'
import { shoot, tuft } from './boughs'
import { tint } from './palette'

// Hop bines and vine stocks in the trees' own sprays, for high quality.
// One model for the whole year: the leaves come out up the string in
// spring, the cones and grapes swell and ripen and are picked in autumn,
// all in the shader of the crowns (canopy.ts, kinds 7 and 5).

const hopLeaf = 0x4f7f30
const vineLeaf = [0x4f7f2e, 0x5d8a34]

/** A small clump of sprays at p, lit as if it were its own little tree.
 * `late` (0 to 0.9) is how far into the spring its leaves come out. */
function sprig(k: Kit, r: Random, p: Vec, w: number, color: number, late: number) {
  k.at(p[0], p[1] - 3, p[2], r.n(0, tau), () =>
    tuft(k, r, [0, 3, 0], w, w * 0.7, color, 1, 'beech', false, late, false, 7)
  )
}
/** Fruit that swells over the summer and is picked in autumn. */
export function fruit(k: Kit, p: Vec, w: number, h: number, color: number, ao = 0.75, rough = 0.25) {
  k.anchor = { at: p, kind: 5 }
  k.blob(p[0], p[1], p[2], w, h, w, color, ao, rough)
  k.anchor = undefined
}

/** Leaves up the string of a hop bine, two shoots trailing from the wire,
 * and the cones hanging under them from midsummer. */
export function hopBine(m: HouseKit, a: Vec, b: Vec, seed: number) {
  const r = new Random(seed)
  const len = Math.hypot(b[0] - a[0], b[1] - a[1], b[2] - a[2])
  const n = Math.max(2, Math.round(len / 0.22))
  const at = (t: number): Vec => [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
  const cones: Vec[] = []
  m.foliage(k => {
    for (let i = 0; i < n; i++) {
      const t = (i + 0.5) / n,
        p = at(t),
        ang = i * 2.2 + seed
      const w = 0.17 * r.n(0.85, 1.15) * (1 - 0.25 * (i / n))
      const q: Vec = [p[0] + Math.sin(ang) * 0.04, p[1], p[2] + Math.cos(ang) * 0.04]
      sprig(k, r, q, w, tint(hopLeaf, r.n(0.85, 1.1)), t * 0.8)
      if (i > n * 0.35 && r.chance(0.8)) cones.push(q)
    }
    // Above the wire the bine runs on and hangs down again.
    for (const s of [-1, 1]) {
      const from = at(1),
        bend: Vec = [from[0] + s * 0.18, from[1] + 0.06, from[2] + 0.03],
        end: Vec = [from[0] + s * 0.32, from[1] - r.n(0.45, 0.7), from[2] + 0.06]
      shoot(k, from, bend, 0.008, 0.007, 0x5a6a2a, 3)
      shoot(k, bend, end, 0.007, 0.004, 0x5a6a2a, 3)
      for (let j = 0; j < 4; j++) {
        const t = (j + 0.5) / 4
        const p: Vec = [
          bend[0] + (end[0] - bend[0]) * t,
          bend[1] + (end[1] - bend[1]) * t,
          bend[2] + (end[2] - bend[2]) * t,
        ]
        sprig(k, r, p, 0.14 * (1 - 0.3 * t), tint(hopLeaf, r.n(0.8, 1.05)), 0.85)
        if (j > 0) cones.push(p)
      }
    }
    // Cones: small pale catkins of scales.
    for (const p of cones)
      for (let j = 0; j < 2; j++) {
        const c = r.n(0, tau)
        const x = p[0] + Math.sin(c) * 0.07,
          z = p[2] + Math.cos(c) * 0.07,
          y = p[1] - 0.06 - j * 0.04
        const tone = tint(0xe4e29a, r.n(0.92, 1.06))
        fruit(k, [x, y, z], 0.034, 0.056, tone)
        fruit(k, [x, y - 0.045, z], 0.022, 0.032, tint(tone, 0.95), 0.75, 0.2)
      }
  })
}

/** A vine stock trained on its stake: a bush of leaves from the head along
 * the wire, and bunches of grapes hanging under it from midsummer. */
export function vineBush(m: HouseKit, head: Vec, wire: number, seed: number) {
  const r = new Random(seed)
  const spots: Vec[] = []
  const n = 7
  for (let i = 0; i < n; i++) {
    const t = i / (n - 1)
    const side = i % 2 ? 1 : -1
    spots.push([
      head[0] + side * r.n(0.04, 0.17) * (0.4 + t),
      head[1] + 0.06 + (wire - head[1]) * t * 1.1 + r.n(-0.03, 0.05),
      head[2] + r.n(-0.06, 0.06),
    ])
  }
  m.foliage(k => {
    spots.forEach((p, i) => {
      shoot(k, head, p, 0.012, 0.006, 0x5a3c28, 3)
      sprig(k, r, p, 0.15 * r.n(0.85, 1.15), tint(r.pick(vineLeaf), r.n(0.88, 1.08)), 0.2 + (0.5 * i) / n)
    })
    // Bunches: a tapering cone of berries on a short stalk.
    for (let b = 0; b < 3; b++) {
      const a = b * 2.1 + seed
      const top: Vec = [head[0] + Math.sin(a) * 0.1, head[1] + 0.02 - b * 0.03, head[2] + Math.cos(a) * 0.09]
      k.tube(top, [top[0], top[1] - 0.03, top[2]], 0.004, 0.003, 0x5a6a2a)
      k.anchor = { at: top, kind: 5 }
      for (let row = 0; row < 4; row++) {
        const count = 4 - row,
          ring = 0.035 - row * 0.008
        for (let j = 0; j < count; j++) {
          const c = (j / count) * tau + row
          k.blob(
            top[0] + Math.sin(c) * ring,
            top[1] - 0.04 - row * 0.032,
            top[2] + Math.cos(c) * ring,
            0.02,
            0.022,
            0.02,
            tint(0x4a2a5a, r.n(0.88, 1.1)),
            0.6,
            0.05
          )
        }
      }
      k.anchor = undefined
    }
  })
}
