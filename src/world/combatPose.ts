import * as T from 'three'
import type { Troop } from '../state'
import type { V3 } from './crowd/common'
import type { Beat } from './combat'

/** The moves of a fight as key poses on the engine's ticks, contact at 0.
 * Each key holds the weapon hand and the weapon's axis, the off hand (a
 * shield, or how far down the shaft the second hand holds), the body and
 * where the feet stand. Between keys the channels follow a Catmull-Rom
 * curve, so a cut accelerates into the blow and swings on past it. */

// channels of a sampled pose
const HX = 0,
  DX = 3,
  ROLL = 6,
  OX = 7,
  NX = 10,
  LEAN = 13,
  TWIST = 14,
  HIPS = 15,
  BANK = 16,
  DROP = 17,
  AHEAD = 18,
  FRONT = 19,
  BACK = 20,
  NOD = 21,
  WIDTH = 22

interface Key {
  t: number
  /** weapon hand, in the leaned frame of the figure: +x the weapon side */
  h: V3
  /** weapon axis from the grip towards the point */
  d: V3
  r?: number
  /** the shield hand; for a shaft held in both hands only o[0], the second
   * grip along the axis */
  o: V3
  /** the face of the shield */
  n?: V3
  /** lean, twist (+: weapon shoulder back), hips, bank, drop, ahead */
  b: [number, number, number, number, number, number]
  /** front (shield side) and back foot, distance ahead of the stance centre */
  f: [number, number]
  nod?: number
}
type Track = Float32Array[]

const unit = (v: V3): V3 => {
  const l = Math.hypot(v[0], v[1], v[2]) || 1
  return [v[0] / l, v[1] / l, v[2] / l]
}
function track(keys: Key[]): Track {
  return keys.map(k => {
    const c = new Float32Array(WIDTH + 1)
    c.set(k.h, HX)
    c.set(unit(k.d), DX)
    c[ROLL] = k.r ?? 0
    c.set(k.o, OX)
    c.set(unit(k.n ?? [-0.2, 0, 1]), NX)
    c.set(k.b, LEAN)
    c[FRONT] = k.f[0]
    c[BACK] = k.f[1]
    c[NOD] = k.nod ?? 0
    c[WIDTH] = k.t
    return c
  })
}
/** Sample a track at tick t into out, with ease at both ends. */
function sample(tr: Track, t: number, out: Float32Array) {
  const n = tr.length
  out[WIDTH] = out[WIDTH + 1] = 0
  if (t <= tr[0][WIDTH]) return out.set(tr[0].subarray(0, WIDTH))
  if (t >= tr[n - 1][WIDTH]) return out.set(tr[n - 1].subarray(0, WIDTH))
  let i = 0
  while (tr[i + 1][WIDTH] < t) i++
  const a = tr[i],
    b = tr[i + 1],
    p = tr[Math.max(0, i - 1)],
    q = tr[Math.min(n - 1, i + 2)]
  const t0 = a[WIDTH],
    t1 = b[WIDTH],
    h = t1 - t0
  const u = (t - t0) / h,
    u2 = u * u,
    u3 = u2 * u
  const h00 = 2 * u3 - 3 * u2 + 1,
    h10 = u3 - 2 * u2 + u,
    h01 = -2 * u3 + 3 * u2,
    h11 = u3 - u2
  const ma = i > 0 ? h / (b[WIDTH] - p[WIDTH]) : 0,
    mb = i + 2 < n ? h / (q[WIDTH] - a[WIDTH]) : 0
  for (let c = 0; c < WIDTH; c++)
    out[c] = h00 * a[c] + h10 * (b[c] - p[c]) * ma + h01 * b[c] + h11 * (q[c] - a[c]) * mb
  // a foot that moves is lifted and set down again, never slid
  for (const c of [FRONT, BACK])
    if (Math.abs(b[c] - a[c]) > 0.01) {
      out[c] = a[c] + (b[c] - a[c]) * (u2 * (3 - 2 * u))
      out[WIDTH + (c === FRONT ? 0 : 1)] = 0.045 * Math.sin(Math.PI * u) * Math.min(1, Math.abs(b[c] - a[c]) / 0.08)
    }
}

// The stance of a man with sword and shield: shield side forward, hips
// turned, the sword held up behind the shield's edge.
const SWORD_GUARD: Key = {
  t: 0,
  h: [0.135, 0.56, 0.17],
  d: [-0.08, 0.86, 0.5],
  o: [-0.1, 0.55, 0.22],
  n: [-0.15, 0.05, 1],
  b: [0.1, 0.22, 0.3, 0, 0.035, 0],
  f: [0.13, -0.12],
}
const at = (k: Key, t: number, patch: Partial<Key> = {}): Key => ({ ...k, ...patch, t })
const sword = {
  guard: SWORD_GUARD,
  // forehand: from over the weapon shoulder down across the body
  fore: track([
    at(SWORD_GUARD, -7),
    at(SWORD_GUARD, -4, {
      h: [0.2, 0.74, -0.03],
      d: [-0.25, 0.55, -0.8],
      r: 0.3,
      o: [-0.12, 0.57, 0.2],
      b: [-0.04, 0.62, 0.45, 0.05, 0.03, -0.03],
    }),
    at(SWORD_GUARD, -1.2, {
      h: [0.2, 0.8, 0.1],
      d: [-0.15, 0.95, 0.25],
      r: 0.5,
      o: [-0.13, 0.55, 0.16],
      b: [0.05, 0.35, 0.3, 0.04, 0.04, 0.02],
      f: [0.2, -0.12],
    }),
    at(SWORD_GUARD, 0, {
      h: [0.05, 0.6, 0.33],
      d: [-0.5, 0.02, 0.86],
      r: 1.2,
      o: [-0.16, 0.5, 0.1],
      n: [-0.6, 0, 0.8],
      b: [0.28, -0.42, 0.05, -0.06, 0.075, 0.1],
      f: [0.3, -0.12],
    }),
    at(SWORD_GUARD, 1.6, {
      h: [-0.09, 0.47, 0.27],
      d: [-0.82, -0.42, 0.38],
      r: 1.4,
      o: [-0.17, 0.48, 0.05],
      n: [-0.7, 0, 0.7],
      b: [0.33, -0.6, 0, -0.08, 0.085, 0.12],
      f: [0.3, -0.12],
    }),
    at(SWORD_GUARD, 4.5, {
      h: [0.06, 0.5, 0.24],
      d: [-0.2, 0.55, 0.8],
      b: [0.2, -0.05, 0.2, -0.02, 0.06, 0.07],
      f: [0.3, -0.12],
    }),
    at(SWORD_GUARD, 8, { f: [0.13, -0.12] }),
  ]),
  // backhand: from over the shield shoulder out to the weapon side
  back: track([
    at(SWORD_GUARD, -7),
    at(SWORD_GUARD, -3.6, {
      h: [-0.03, 0.7, 0.1],
      d: [-0.7, 0.62, -0.35],
      r: -0.4,
      o: [-0.15, 0.52, 0.12],
      b: [0.06, -0.45, 0.05, -0.05, 0.04, 0],
    }),
    at(SWORD_GUARD, 0, {
      h: [0.12, 0.6, 0.33],
      d: [0.62, 0.05, 0.78],
      r: -1.3,
      o: [-0.12, 0.52, 0.18],
      b: [0.22, 0.42, 0.4, 0.04, 0.065, 0.08],
      f: [0.25, -0.12],
    }),
    at(SWORD_GUARD, 1.8, {
      h: [0.22, 0.52, 0.22],
      d: [0.88, -0.25, 0.4],
      r: -1.4,
      b: [0.22, 0.6, 0.45, 0.06, 0.07, 0.09],
      f: [0.25, -0.12],
    }),
    at(SWORD_GUARD, 5, { b: [0.14, 0.3, 0.3, 0, 0.05, 0.04], f: [0.25, -0.12] }),
    at(SWORD_GUARD, 8.5),
  ]),
  // a thrust over the shield's rim with a long step
  thrust: track([
    at(SWORD_GUARD, -7),
    at(SWORD_GUARD, -3, {
      h: [0.19, 0.62, -0.02],
      d: [-0.05, 0.12, 1],
      r: 1.57,
      b: [0.02, 0.55, 0.5, 0, 0.04, -0.04],
    }),
    at(SWORD_GUARD, 0, {
      h: [0.06, 0.6, 0.38],
      d: [-0.1, 0.0, 1],
      r: 1.57,
      o: [-0.14, 0.52, 0.12],
      b: [0.32, -0.45, 0.1, 0, 0.09, 0.15],
      f: [0.34, -0.11],
    }),
    at(SWORD_GUARD, 2, {
      h: [0.07, 0.59, 0.36],
      d: [-0.08, -0.05, 1],
      r: 1.57,
      o: [-0.14, 0.52, 0.12],
      b: [0.3, -0.42, 0.1, 0, 0.09, 0.14],
      f: [0.34, -0.11],
    }),
    at(SWORD_GUARD, 5.5, { b: [0.14, 0.1, 0.25, 0, 0.05, 0.05], f: [0.22, -0.12] }),
    at(SWORD_GUARD, 8.5),
  ]),
  // the blade meets a shield and springs back
  checked: track([
    at(SWORD_GUARD, -7),
    at(SWORD_GUARD, -4, {
      h: [0.2, 0.74, -0.03],
      d: [-0.25, 0.55, -0.8],
      r: 0.3,
      b: [-0.04, 0.62, 0.45, 0.05, 0.03, -0.03],
    }),
    at(SWORD_GUARD, -1.2, {
      h: [0.2, 0.8, 0.1],
      d: [-0.15, 0.95, 0.25],
      r: 0.5,
      b: [0.05, 0.35, 0.3, 0.04, 0.04, 0.02],
      f: [0.2, -0.12],
    }),
    at(SWORD_GUARD, 0, {
      h: [0.08, 0.65, 0.29],
      d: [-0.45, 0.4, 0.8],
      r: 1.1,
      b: [0.2, -0.25, 0.1, -0.04, 0.06, 0.07],
      f: [0.26, -0.12],
    }),
    at(SWORD_GUARD, 1.3, {
      h: [0.13, 0.7, 0.21],
      d: [-0.2, 0.8, 0.55],
      r: 0.8,
      b: [0.08, 0.05, 0.25, 0, 0.05, 0.02],
      f: [0.26, -0.12],
    }),
    at(SWORD_GUARD, 5, { f: [0.18, -0.12] }),
    at(SWORD_GUARD, 8),
  ]),
  // the shield taken up against a blow from either side
  block: (side: number) =>
    track([
      at(SWORD_GUARD, -5),
      at(SWORD_GUARD, -1.2, {
        h: [0.17, 0.6, 0.1],
        d: [-0.1, 0.9, 0.3],
        o: side < 0 ? [0.0, 0.64, 0.26] : [-0.08, 0.66, 0.27],
        n: side < 0 ? [0.35, 0.15, 1] : [-0.35, 0.2, 1],
        b: [0.12, 0.25, 0.32, 0, 0.05, 0.01],
      }),
      at(SWORD_GUARD, 0.5, {
        h: [0.18, 0.61, 0.06],
        d: [-0.1, 0.9, 0.2],
        o: side < 0 ? [0.0, 0.62, 0.2] : [-0.08, 0.64, 0.21],
        n: side < 0 ? [0.3, 0.25, 1] : [-0.3, 0.3, 1],
        b: [-0.04, 0.3, 0.34, 0, 0.065, -0.05],
        f: [0.13, -0.15],
      }),
      at(SWORD_GUARD, 3, {
        h: [0.17, 0.6, 0.1],
        o: side < 0 ? [0.0, 0.62, 0.24] : [-0.08, 0.64, 0.25],
        n: side < 0 ? [0.3, 0.15, 1] : [-0.3, 0.2, 1],
        b: [0.08, 0.25, 0.32, 0, 0.05, -0.02],
        f: [0.13, -0.15],
      }),
      at(SWORD_GUARD, 7, { f: [0.13, -0.12] }),
    ]),
  // without a shield the blade is taken on the blade
  parry: (side: number) =>
    track([
      at(SWORD_GUARD, -5),
      at(SWORD_GUARD, -1, {
        h: side < 0 ? [0.0, 0.64, 0.27] : [0.17, 0.64, 0.26],
        d: side < 0 ? [-0.55, 0.8, 0.2] : [0.45, 0.85, 0.25],
        r: 0.4,
        b: [0.1, side < 0 ? -0.15 : 0.35, 0.25, 0, 0.05, 0.02],
      }),
      at(SWORD_GUARD, 0.6, {
        h: side < 0 ? [0.02, 0.62, 0.22] : [0.18, 0.62, 0.21],
        d: side < 0 ? [-0.5, 0.82, 0.25] : [0.4, 0.86, 0.3],
        r: 0.4,
        b: [0.0, side < 0 ? -0.1 : 0.3, 0.25, 0, 0.06, -0.04],
        f: [0.13, -0.15],
      }),
      at(SWORD_GUARD, 3, { b: [0.06, 0.1, 0.28, 0, 0.05, -0.02], f: [0.13, -0.15] }),
      at(SWORD_GUARD, 7, { f: [0.13, -0.12] }),
    ]),
}

// Halberd: both hands on the haft, the head at the height of the foe's face.
const HALBERD_GUARD: Key = {
  t: 0,
  h: [0.07, 0.57, 0.22],
  d: [0.02, 0.5, 0.87],
  o: [-0.32, 0, 0],
  b: [0.12, 0.35, 0.5, 0, 0.045, 0],
  f: [0.14, -0.13],
}
const halberd = {
  guard: HALBERD_GUARD,
  // the head swung up over the shoulder and brought down on the foe
  chop: track([
    at(HALBERD_GUARD, -8),
    at(HALBERD_GUARD, -4, {
      h: [0.13, 0.78, 0.02],
      d: [0.05, 0.98, -0.2],
      b: [-0.08, 0.6, 0.55, 0.04, 0.03, -0.04],
    }),
    at(HALBERD_GUARD, -1.2, {
      h: [0.1, 0.8, 0.14],
      d: [0.02, 0.92, 0.4],
      b: [0.0, 0.4, 0.45, 0.02, 0.04, 0.02],
      f: [0.22, -0.13],
    }),
    at(HALBERD_GUARD, 0, {
      h: [0.06, 0.6, 0.3],
      d: [0.0, 0.12, 1],
      b: [0.36, -0.1, 0.25, 0, 0.09, 0.12],
      f: [0.3, -0.13],
    }),
    at(HALBERD_GUARD, 2, {
      h: [0.05, 0.5, 0.28],
      d: [0.0, -0.2, 1],
      b: [0.42, -0.15, 0.25, 0, 0.1, 0.13],
      f: [0.3, -0.13],
    }),
    at(HALBERD_GUARD, 6, { b: [0.2, 0.25, 0.45, 0, 0.06, 0.05], f: [0.3, -0.13] }),
    at(HALBERD_GUARD, 10, { f: [0.14, -0.13] }),
  ]),
  // the spike driven at the chest
  thrust: track([
    at(HALBERD_GUARD, -7),
    at(HALBERD_GUARD, -3, {
      h: [0.12, 0.56, -0.02],
      d: [0.02, 0.2, 0.98],
      b: [0.02, 0.55, 0.6, 0, 0.04, -0.05],
    }),
    at(HALBERD_GUARD, 0, {
      h: [0.04, 0.58, 0.34],
      d: [0.0, 0.12, 0.99],
      b: [0.3, 0.05, 0.35, 0, 0.08, 0.13],
      f: [0.32, -0.12],
    }),
    at(HALBERD_GUARD, 2.5, {
      h: [0.08, 0.56, 0.18],
      d: [0.0, 0.05, 1],
      b: [0.25, 0.1, 0.4, 0, 0.07, 0.08],
      f: [0.32, -0.12],
    }),
    at(HALBERD_GUARD, 7, { f: [0.22, -0.13] }),
    at(HALBERD_GUARD, 9),
  ]),
  // the haft taken across against a blow
  parry: (side: number) =>
    track([
      at(HALBERD_GUARD, -5),
      at(HALBERD_GUARD, -1, {
        h: [0.1, 0.66, 0.2],
        d: side < 0 ? [-0.75, 0.62, 0.2] : [0.35, 0.92, 0.15],
        o: [-0.38, 0, 0],
        b: [0.05, 0.3, 0.45, 0, 0.05, 0],
      }),
      at(HALBERD_GUARD, 0.6, {
        h: [0.11, 0.64, 0.15],
        d: side < 0 ? [-0.72, 0.65, 0.2] : [0.32, 0.93, 0.12],
        o: [-0.38, 0, 0],
        b: [-0.05, 0.32, 0.45, 0, 0.065, -0.06],
        f: [0.14, -0.17],
      }),
      at(HALBERD_GUARD, 3.5, { f: [0.14, -0.17], b: [0.08, 0.32, 0.48, 0, 0.05, -0.02] }),
      at(HALBERD_GUARD, 8),
    ]),
}

// Spear: in both hands, low and forward, the point at the foe's chest.
const SPEAR_GUARD: Key = {
  t: 0,
  h: [0.11, 0.53, 0.12],
  d: [-0.06, 0.22, 0.97],
  o: [-0.3, 0, 0],
  b: [0.12, 0.4, 0.55, 0, 0.05, 0],
  f: [0.14, -0.14],
}
const SPEAR_SHIELD: Key = {
  ...SPEAR_GUARD,
  h: [0.17, 0.6, 0.1],
  d: [-0.06, 0.1, 1],
  o: [-0.1, 0.55, 0.22],
  n: [-0.15, 0.05, 1],
  b: [0.1, 0.25, 0.35, 0, 0.04, 0],
}
const spear = {
  guard: (shield: boolean) => (shield ? SPEAR_SHIELD : SPEAR_GUARD),
  thrust: (shield: boolean, high: boolean) => {
    const g = shield ? SPEAR_SHIELD : SPEAR_GUARD
    const y = high ? 0.08 : -0.06
    return track([
      at(g, -7),
      at(g, -3, {
        h: [g.h[0] + 0.03, g.h[1] + 0.02, g.h[2] - 0.15],
        d: [-0.04, 0.16 + y, 0.98],
        b: [0.04, g.b[1] + 0.2, g.b[2] + 0.1, 0, 0.04, -0.05],
      }),
      at(g, 0, {
        h: [g.h[0] - 0.06, g.h[1] + 0.02, g.h[2] + 0.24],
        d: [-0.04, 0.05 + y, 1],
        b: [0.3, -0.1, g.b[2] - 0.2, 0, 0.08, 0.13],
        f: [0.32, -0.13],
      }),
      at(g, 2, {
        h: [g.h[0] - 0.05, g.h[1] + 0.01, g.h[2] + 0.2],
        d: [-0.04, 0.05 + y, 1],
        b: [0.28, -0.05, g.b[2] - 0.15, 0, 0.08, 0.12],
        f: [0.32, -0.13],
      }),
      at(g, 6, { f: [0.22, -0.14] }),
      at(g, 9),
    ])
  },
  // a man without a shield gives ground: a step back and away
  evade: track([
    at(SPEAR_GUARD, -5),
    at(SPEAR_GUARD, 0, {
      h: [0.13, 0.55, 0.05],
      d: [0.1, 0.35, 0.93],
      b: [-0.12, 0.55, 0.6, 0.1, 0.06, -0.15],
      f: [0.02, -0.26],
    }),
    at(SPEAR_GUARD, 3, {
      h: [0.12, 0.54, 0.08],
      b: [-0.04, 0.5, 0.6, 0.05, 0.055, -0.12],
      f: [0.02, -0.26],
    }),
    at(SPEAR_GUARD, 8, { f: [0.14, -0.14] }),
  ]),
}

/** A rider's sword from the saddle: raised high, cut down to either side. */
const RIDER_GUARD: Key = {
  t: 0,
  h: [0.18, 0.75, 0.12],
  d: [0.05, 0.85, 0.5],
  o: [-0.07, 0.75, 0.2],
  b: [0.05, 0, 0, 0, 0, 0],
  f: [0, 0],
}
const riderCut = (side: number) =>
  track([
    at(RIDER_GUARD, -7),
    at(RIDER_GUARD, -3, {
      h: side > 0 ? [0.22, 0.98, -0.02] : [0.02, 0.98, 0.0],
      d: side > 0 ? [0.3, 0.6, -0.75] : [-0.5, 0.6, -0.6],
      r: 0.4,
      b: [-0.05, side > 0 ? 0.6 : -0.3, 0, side * 0.1, 0, 0],
    }),
    at(RIDER_GUARD, 0, {
      h: side > 0 ? [0.34, 0.66, 0.2] : [-0.2, 0.66, 0.2],
      d: side > 0 ? [0.65, -0.55, 0.5] : [-0.65, -0.55, 0.5],
      r: 1.3,
      b: [0.2, side > 0 ? -0.2 : 0.45, 0, side * 0.32, 0, 0],
    }),
    at(RIDER_GUARD, 2, {
      h: side > 0 ? [0.34, 0.55, 0.08] : [-0.2, 0.55, 0.08],
      d: side > 0 ? [0.45, -0.85, -0.1] : [-0.45, -0.85, -0.1],
      r: 1.4,
      b: [0.22, side > 0 ? -0.3 : 0.5, 0, side * 0.36, 0, 0],
    }),
    at(RIDER_GUARD, 7),
  ])
const rider = { guard: RIDER_GUARD, cut: [riderCut(-1), riderCut(1)] }

export type Move = 'guard' | 'fore' | 'back' | 'thrust' | 'checked' | 'block' | 'parry' | 'evade' | 'chop' | 'cut'

/** The sampled pose of a fighter at this instant. */
export class Posture {
  readonly c = new Float32Array(WIDTH + 2)
  /** weapon hand, axis, roll; the off hand and the shield's face */
  get hand(): V3 {
    return [this.c[HX], this.c[HX + 1], this.c[HX + 2]]
  }
  get axis(): V3 {
    return unit([this.c[DX], this.c[DX + 1], this.c[DX + 2]])
  }
  get roll() {
    return this.c[ROLL]
  }
  get off(): V3 {
    return [this.c[OX], this.c[OX + 1], this.c[OX + 2]]
  }
  get face(): V3 {
    return unit([this.c[NX], this.c[NX + 1], this.c[NX + 2]])
  }
  get lean() {
    return this.c[LEAN]
  }
  get twist() {
    return this.c[TWIST]
  }
  get hips() {
    return this.c[HIPS]
  }
  get bank() {
    return this.c[BANK]
  }
  get drop() {
    return this.c[DROP]
  }
  get ahead() {
    return this.c[AHEAD]
  }
  get front() {
    return this.c[FRONT]
  }
  get back() {
    return this.c[BACK]
  }
  get nod() {
    return this.c[NOD]
  }
  /** lift of the front and the back foot while it steps */
  get liftFront() {
    return this.c[WIDTH]
  }
  get liftBack() {
    return this.c[WIDTH + 1]
  }
  /** Blend another posture over this one. */
  mix(o: Posture, k: number) {
    for (let i = 0; i < this.c.length; i++) this.c[i] += (o.c[i] - this.c[i]) * k
  }
}

const guards = new Map<string, Track>()
function still(key: string, k: Key) {
  let t = guards.get(key)
  if (!t) guards.set(key, (t = track([k])))
  return t
}

/** The pose of a man with this weapon at this beat of his fight. */
export function posture(out: Posture, kind: Troop, shield: boolean, beat: Beat, breathing: number, seed: number) {
  const t = beat.at
  let tr: Track
  if (kind === 'halberd') {
    tr =
      beat.act === 'strike' || beat.act === 'checked'
        ? beat.side === 0
          ? halberd.thrust
          : halberd.chop
        : beat.act === 'parry' || beat.act === 'block'
          ? (parries.get('h' + beat.side) ?? memo(parries, 'h' + beat.side, halberd.parry(beat.side)))
          : beat.act === 'evade'
            ? spear.evade
            : still('halberd', halberd.guard)
  } else if (kind === 'spear' || kind === 'rider') {
    tr =
      beat.act === 'strike' || beat.act === 'checked'
        ? (spearThrusts.get(+shield * 2 + +(beat.aim === 0)) ??
          memo(spearThrusts, +shield * 2 + +(beat.aim === 0), spear.thrust(shield, beat.aim === 0)))
        : beat.act === 'block' && shield
          ? (parries.get('b' + beat.side) ?? memo(parries, 'b' + beat.side, sword.block(beat.side)))
          : beat.act === 'block' || beat.act === 'parry' || beat.act === 'evade'
            ? spear.evade
            : still('spear' + +shield, spear.guard(shield))
  } else {
    tr =
      beat.act === 'strike'
        ? beat.side > 0
          ? sword.fore
          : beat.side < 0
            ? sword.back
            : sword.thrust
        : beat.act === 'checked'
          ? sword.checked
          : beat.act === 'block' && shield
            ? (parries.get('b' + beat.side) ?? memo(parries, 'b' + beat.side, sword.block(beat.side)))
            : beat.act === 'block' || beat.act === 'parry'
              ? (parries.get('p' + beat.side) ?? memo(parries, 'p' + beat.side, sword.parry(beat.side)))
              : beat.act === 'evade'
                ? spear.evade
                : still('sword', sword.guard)
  }
  sample(tr, t, out.c)
  // At guard nobody stands like a post: the weight shifts, the point
  // searches, now and then a half step.
  const g = beat.act === 'guard' ? 1 : 0.3
  const w = Math.sin(beat.seed * 0.71 + seed),
    v = Math.sin(beat.seed * 0.43 + seed * 2.3)
  out.c[HX + 1] += 0.008 * breathing + g * 0.012 * w
  out.c[HX] += g * 0.01 * v
  out.c[DX] += g * 0.08 * w
  out.c[TWIST] += g * 0.08 * v
  out.c[LEAN] += 0.01 * breathing + g * 0.03 * Math.max(0, w)
  out.c[AHEAD] += g * 0.02 * w
}
const parries = new Map<string, Track>()
const spearThrusts = new Map<number, Track>()
function memo<K, V>(m: Map<K, V>, k: K, v: V) {
  m.set(k, v)
  return v
}

/** The pose of a rider's sword arm. */
export function saddle(out: Posture, beat: Beat) {
  const tr =
    beat.act === 'strike' || beat.act === 'checked' ? rider.cut[beat.side > 0 ? 1 : 0] : still('rider', rider.guard)
  sample(tr, beat.at, out.c)
}

// Braced against horse: down on the back knee, the butt of the shaft in
// the ground behind the foot, the point up at a horse's chest.
const BRACE: Key = {
  t: 0,
  h: [0.13, 0.3, 0.02],
  d: [0.0, 0.45, 0.89],
  o: [-0.3, 0, 0],
  b: [0.3, 0.3, 0.4, 0, 0.21, 0],
  f: [0.24, -0.22],
  nod: 0.15,
}
const BRACE_SHIELD: Key = { ...BRACE, o: [-0.12, 0.42, 0.2], n: [-0.1, 0.12, 1] }
const braced = new Posture()
/** A spear or halberd wall bracing for a charge, by k from 0 to 1. */
export function brace(out: Posture, shield: boolean, k: number) {
  if (k <= 0) return
  sample(shield ? still('brace1', BRACE_SHIELD) : still('brace0', BRACE), 0, braced.c)
  out.mix(braced, k)
}

// The foe beaten: the weapon thrust up and shaken, the shield let down.
const CHEER: Key = {
  t: 0,
  h: [0.17, 0.98, 0.06],
  d: [0.12, 0.95, 0.25],
  o: [-0.2, 0.42, 0.1],
  n: [-0.5, -0.1, 1],
  b: [-0.06, 0.05, 0.05, 0, 0, 0],
  f: [0.08, -0.08],
  nod: -0.2,
}
// Waiting for the clash: the flat of the blade beaten on the shield rim.
const BANG: Key = { ...SWORD_GUARD, h: [0.02, 0.6, 0.25], d: [-0.6, 0.75, 0.3] }
const bangs = track([
  at(SWORD_GUARD, 0),
  at(SWORD_GUARD, 0.55, { h: [0.15, 0.72, 0.1] }),
  at(BANG, 0.8),
  at(SWORD_GUARD, 1),
])
/** The victors (k from 0 to 1): weapons up, shaken by turns. */
export function cheer(out: Posture, t: number, seed: number, k: number) {
  if (k <= 0) return
  sample(still('cheer', CHEER), 0, braced.c)
  braced.c[HX + 1] += 0.05 * Math.max(0, Math.sin(t * 6 + seed))
  out.mix(braced, k)
}
/** Shields beaten in time as the lines close, one beat a second. */
export function bang(out: Posture, t: number, k: number) {
  if (k <= 0) return
  sample(bangs, t % 1, braced.c)
  out.mix(braced, k)
}

/** A blow taken: thrown back and round, the knees give, the hand goes to
 * the wound. Laid over whatever the man was doing. */
export function wound(out: Posture, beat: Beat) {
  const t = beat.at
  if (t < -0.5 || t > 11) return 0
  const rise = t < 0 ? 0 : t < 0.8 ? t / 0.8 : 1
  const fade = t < 2 ? 1 : Math.max(0, 1 - (t - 2) / 9)
  const e = rise * fade * fade * (3 - 2 * fade)
  const s = beat.side || 1
  const c = out.c
  c[LEAN] -= (beat.aim === 3 ? -0.25 : 0.3) * e
  c[TWIST] += -0.45 * s * e
  c[BANK] += 0.15 * s * e
  c[DROP] += (beat.aim === 3 ? 0.09 : 0.04) * e
  c[AHEAD] -= 0.13 * e
  c[BACK] -= 0.12 * e
  c[NOD] += (beat.aim === 0 ? -0.5 : 0.15) * e
  // the weapon sags, the off hand clutches at an arm or a thigh
  c[HX + 1] -= 0.08 * e
  c[HX + 2] -= 0.06 * e
  return e
}

const qa = new T.Quaternion(),
  qb = new T.Quaternion(),
  up = new T.Vector3(0, 1, 0),
  ax = new T.Vector3(),
  ea = new T.Euler()
/** Euler angles (XYZ) for a part whose +y should point along `dir`, rolled about it. */
export function aim(dir: V3, roll = 0): [number, number, number] {
  ax.set(dir[0], dir[1], dir[2]).normalize()
  qa.setFromUnitVectors(up, ax)
  qb.setFromAxisAngle(up, roll)
  qa.multiply(qb)
  ea.setFromQuaternion(qa, 'XYZ')
  return [ea.x, ea.y, ea.z]
}
/** Euler angles for a shield whose face (+z) looks along `face`, upright. */
export function front(face: V3): [number, number, number] {
  ax.set(face[0], face[1], face[2]).normalize()
  qa.setFromUnitVectors(fz, ax)
  ea.setFromQuaternion(qa, 'XYZ')
  return [ea.x, ea.y, ea.z]
}
const fz = new T.Vector3(0, 0, 1)

// The archer: the bow in the left hand, the right fetches an arrow from the
// quiver over the left shoulder, nocks it, draws to the jaw and looses on
// the tick the engine counts the shot. Hands, then the bow's limb axis.
const BOW_REST: Key = {
  t: 0,
  h: [0.17, 0.42, 0.04],
  d: [-0.08, 0.93, 0.36],
  o: [-0.17, 0.44, 0.12],
  b: [0.04, 0.25, 0.35, 0, 0.02, 0],
  f: [0.12, -0.1],
}
const bowman = track([
  at(BOW_REST, -17),
  // over the shoulder to the fletchings
  at(BOW_REST, -13, { h: [-0.04, 0.86, -0.08], o: [-0.12, 0.5, 0.18], b: [0.02, 0.2, 0.4, -0.08, 0.02, 0] }),
  // the arrow drawn out and brought round to the bow
  at(BOW_REST, -10, {
    h: [0.08, 0.66, 0.14],
    o: [-0.08, 0.56, 0.24],
    d: [0.0, 0.92, 0.38],
    b: [0.04, 0.45, 0.6, 0, 0.025, 0],
  }),
  at(BOW_REST, -7.5, {
    h: [-0.04, 0.6, 0.12],
    o: [-0.06, 0.6, 0.3],
    d: [0.08, 0.96, 0.25],
    b: [0.05, 0.7, 0.8, 0, 0.03, 0],
  }),
  // up and drawn to the jaw
  at(BOW_REST, -4, {
    h: [0.0, 0.72, 0.2],
    o: [-0.04, 0.71, 0.4],
    d: [0.15, 0.98, 0.1],
    b: [0.02, 1.0, 1.05, 0, 0.035, 0.01],
  }),
  at(BOW_REST, -1.4, {
    h: [0.04, 0.8, 0.03],
    o: [-0.03, 0.73, 0.44],
    d: [0.18, 0.98, 0.05],
    b: [0.0, 1.15, 1.15, -0.04, 0.035, 0.01],
  }),
  at(BOW_REST, 0, {
    h: [0.045, 0.8, 0.02],
    o: [-0.03, 0.735, 0.44],
    d: [0.18, 0.98, 0.05],
    b: [0.0, 1.15, 1.15, -0.04, 0.035, 0.01],
  }),
  // loosed: the string hand flies back past the ear
  at(BOW_REST, 0.7, {
    h: [0.11, 0.81, -0.06],
    o: [-0.03, 0.725, 0.45],
    d: [0.2, 0.97, 0.12],
    b: [-0.02, 1.2, 1.15, -0.05, 0.035, 0],
  }),
  at(BOW_REST, 3.5, {
    h: [0.1, 0.74, -0.02],
    o: [-0.05, 0.66, 0.4],
    d: [0.15, 0.95, 0.25],
    b: [0.0, 0.9, 1.0, 0, 0.03, 0],
  }),
  at(BOW_REST, 7),
])
/** How far the string is drawn back at this beat: 0 braced, 1 at the jaw. */
export const drawn = (t: number) => (t < -6 || t > 0.15 ? 0 : t < -1.4 ? (t + 6) / 4.6 : 1)
/** Whether an arrow is on the string. */
export const nocked = (t: number) => t > -8 && t < 0.15
export function archer(out: Posture, t: number) {
  sample(bowman, t, out.c)
}
