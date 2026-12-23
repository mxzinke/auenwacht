import { type Kind, radius } from '../state'
import type { V3 } from './crowd/common'
import { smooth } from './random'
import { type Body, type Step, follow } from './routine'

/** The trades as data: postures with the tools they hold, and the round of
 * each workplace as a list of steps (routine.ts). Coordinates of hands and
 * tools are in the upright frame of the figure, y above the feet, z ahead;
 * the places of the steps in the frame of the house, its door towards +z. */

export type Gear =
  | 'axe'
  | 'hammer'
  | 'pick'
  | 'sickle'
  | 'saw'
  | 'paddle'
  | 'knife'
  | 'crook'
  | 'scraper'
  | 'mallet'
  | 'trowel'
  | 'pail'
  | 'loaf'
  | 'jug'
  | 'scythe'
  | 'flail'
  | 'fork'
  | 'pitch'
  | 'hoe'
  | 'rake'
  | 'spade'
  | 'peel'
  | 'bread'
  | 'tongs'
  | 'glowing'
  | 'sack'
  | 'net'
  | 'cast'
  | 'sheaf'
  | 'billet'
  | 'chisel'
  | 'stake'
  | 'sapling'
  | 'seedcloth'
/** A tool or load: along a shaft from one hand through the other, at a hand
 * with a turn of its own, or somewhere in the figure's frame. */
export type Hold =
  | { two: Gear; top: 'r' | 'l' }
  | { one: Gear; hand: 'r' | 'l'; rx?: number; ry?: number; rz?: number }
  | { prop: Gear; at: V3; rx?: number; ry?: number; rz?: number; s?: number }
export interface Pose extends Body {
  hold?: Hold[]
  /** Something that leaves the hand now: seed, chips, sparks, steam. */
  spray?: 'seed' | 'chips' | 'sparks' | 'steam' | 'dust'
}
export type Posture = (u: number, t: number) => Pose

const lerp3 = (a: V3, b: V3, k: number): V3 => [
  a[0] + (b[0] - a[0]) * k,
  a[1] + (b[1] - a[1]) * k,
  a[2] + (b[2] - a[2]) * k,
]
const wave = (t: number, period: number, offset = 0) => (((t / period + offset) % 1) + 1) % 1
/** The height of a tool over its blow, 0 to 1: raised with care, down in a
 * moment, landing at `hit` with a small bounce, and a breath before the next. */
const blow = (p: number, hit = 0.6) => {
  const top = hit - 0.15
  if (p < top) return smooth(p / top)
  if (p < hit) return 1 - ((p - top) / 0.15) ** 2
  return p < hit + 0.12 ? 0.09 * Math.sin((Math.PI * (p - hit)) / 0.12) : 0
}
const upright: Pose = { stoop: 0, crouch: 0, gaze: 0, right: null, left: null }

export const postures: Record<string, Posture> = {
  stand: () => upright,
  /** Looking over the work, a hand at the chin or the hips. */
  look: (_u, t) => ({ ...upright, gaze: -0.1, mime: Math.sin(t * 0.7) > 0 ? 'think' : 'hips' }),
  /** A short break: the sleeve across the brow, the back stretched. */
  rest: u => ({
    ...upright,
    stoop: -0.12 * Math.sin(Math.PI * u),
    right: u < 0.5 ? [0.05, 0.86, 0.12] : null,
    left: u >= 0.5 ? [-0.2, 0.5, -0.1] : null,
  }),
  /** Bread from the pocket and a drink. */
  bread: (_u, t) => ({
    ...upright,
    seated: true,
    right: [0.06, 0.62 + 0.18 * Math.max(0, Math.sin(t * 1.3)) ** 4, 0.2],
    left: [-0.08, 0.42, 0.22],
    hold: [{ one: 'loaf', hand: 'r', rx: -0.4 }],
  }),
  /** The axe comes down on the block: a log splits and falls apart. */
  chop: (_u, t) => {
    const p = wave(t, 1.35),
      k = blow(p, 0.58)
    const hand: V3 = [0.03, 0.42 + 0.5 * k, 0.32 - 0.3 * k]
    return {
      stoop: 0.28 * (1 - k),
      crouch: 0.06 * (1 - k),
      gaze: 0,
      right: hand,
      left: [hand[0] - 0.03, hand[1] - 0.09, hand[2] - 0.03],
      hold: [{ one: 'axe', hand: 'r', rx: 1.7 - 2.3 * k }],
      spray: p > 0.58 && p < 0.66 ? 'chips' : undefined,
    }
  },
  /** Stooping to the woodpile or a stack, setting something down. */
  stack: u => {
    const d = Math.sin(Math.PI * u)
    return {
      stoop: 0.65 * d,
      crouch: 0.12 * d,
      gaze: 0,
      right: [0.1, 0.42 - 0.18 * d, 0.3],
      left: [-0.1, 0.42 - 0.18 * d, 0.3],
      hold: u < 0.5 ? [{ prop: 'billet', at: [0, 0.4 - 0.18 * d, 0.32], rx: Math.PI / 2, ry: 0.3 }] : undefined,
    }
  },
  /** Lifting a log, a sack or a stone from the ground to the arms. */
  lift: u => {
    const d = u < 0.5 ? smooth(u * 2) : 1 - smooth(u * 2 - 1)
    return {
      stoop: 0.7 * d,
      crouch: 0.14 * d,
      gaze: 0,
      right: [0.12, 0.45 - 0.25 * d, 0.24 + 0.08 * d],
      left: [-0.12, 0.45 - 0.25 * d, 0.24 + 0.08 * d],
    }
  },
  /** Sawing a log on the trestle, the other hand holding it down. */
  saw: (_u, t) => {
    const stroke = Math.sin((t * Math.PI * 2) / 0.9)
    return {
      stoop: 0.26,
      crouch: 0.04,
      gaze: 0,
      right: [0.05, 0.56, 0.2 + 0.12 * stroke],
      left: [-0.17, 0.53, 0.34],
      hold: [{ one: 'saw', hand: 'r', rx: 0.06 }],
      spray: stroke > 0.9 ? 'dust' : undefined,
    }
  },
  /** The spade in the earth, a foot on it, the clod turned aside. */
  dig: (_u, t) => {
    const p = wave(t, 2.2),
      push = p < 0.35 ? smooth(p / 0.35) : p < 0.7 ? 1 : 1 - smooth((p - 0.7) / 0.3)
    const lever = p > 0.45 && p < 0.85 ? Math.sin(((p - 0.45) / 0.4) * Math.PI) : 0
    return {
      stoop: 0.3 + 0.25 * push - 0.15 * lever,
      crouch: 0.08 * push,
      gaze: 0,
      right: [0.06, 0.68 - 0.2 * push + 0.12 * lever, 0.2],
      left: [0.0, 0.42 - 0.08 * push + 0.12 * lever, 0.28],
      hold: [{ two: 'spade', top: 'r' }],
    }
  },
  /** Setting a sapling in its hole and treading it in. */
  plant: u => ({
    stoop: 0.75,
    crouch: 0.2,
    gaze: 0,
    right: [0.08, 0.22, 0.34],
    left: [-0.08, 0.22, 0.34],
    hold: u < 0.6 ? [{ prop: 'sapling', at: [0, 0.18 - 0.12 * u, 0.36] }] : undefined,
  }),
  /** The bellows lever pulled down and let up again. */
  bellows: (_u, t) => {
    const p = Math.sin((t * Math.PI * 2) / 1.6) * 0.5 + 0.5
    return {
      stoop: 0.1 + 0.12 * p,
      crouch: 0,
      gaze: 0,
      right: [0.12, 0.74 - 0.26 * p, 0.32],
      left: [-0.1, 0.74 - 0.26 * p, 0.32],
    }
  },
  /** The iron in the fire, turned now and then with the tongs. */
  heat: (_u, t) => ({
    stoop: 0.18,
    crouch: 0,
    gaze: -0.1,
    right: [0.06, 0.48 + 0.01 * Math.sin(t * 2.3), 0.36],
    left: [-0.02, 0.46, 0.3],
    hold: [{ one: 'glowing', hand: 'r', rx: 1.45 + 0.08 * Math.sin(t * 1.1) }],
    spray: Math.sin(t * 3.1) > 0.97 ? 'sparks' : undefined,
  }),
  /** Hammer and tongs over the anvil: three blows and a light one on the face. */
  forge: (_u, t) => {
    const n = Math.floor(t / 0.62),
      p = wave(t, 0.62),
      light = n % 4 === 3
    const k = blow(p, 0.62) * (light ? 0.35 : 1)
    return {
      stoop: 0.22,
      crouch: 0.03,
      gaze: 0,
      right: [0.12, 0.44 + 0.34 * k, 0.32 - 0.12 * k],
      left: [-0.1, 0.42, 0.3],
      hold: [
        { one: 'hammer', hand: 'r', rx: 1.55 - 1.5 * k },
        { one: 'glowing', hand: 'l', rx: 1.5, ry: 0.5 },
      ],
      spray: p > 0.62 && p < 0.68 && !light ? 'sparks' : undefined,
    }
  },
  /** The hot piece hissing in the tub. */
  quench: u => {
    const d = Math.sin(Math.PI * Math.min(1, u * 1.4))
    return {
      stoop: 0.35 * d,
      crouch: 0.08 * d,
      gaze: 0,
      right: [0.08, 0.46 - 0.22 * d, 0.36],
      left: [-0.12, 0.42, 0.2],
      hold: [{ one: u < 0.3 ? 'glowing' : 'tongs', hand: 'r', rx: 1.4 + 0.5 * d }],
      spray: u > 0.3 && u < 0.8 ? 'steam' : undefined,
    }
  },
  /** Kneading: both heels of the hands push the dough away and fold it back. */
  knead: (_u, t) => {
    const p = Math.sin((t * Math.PI * 2) / 1.3)
    return {
      stoop: 0.32 + 0.08 * p,
      crouch: 0,
      gaze: 0,
      right: [0.09, 0.5, 0.3 + 0.07 * p],
      left: [-0.09, 0.5, 0.3 + 0.07 * p],
    }
  },
  /** The peel slides into the oven with a loaf, and out again empty or full. */
  peel: (u, _t) => {
    const k = Math.sin(Math.PI * u)
    return {
      stoop: 0.15 + 0.1 * k,
      crouch: 0.05,
      gaze: 0,
      right: [0.08, 0.48, 0.12 + 0.22 * k],
      left: [0.02, 0.5, 0.3 + 0.22 * k],
      hold: [{ two: u < 0.5 ? 'bread' : 'peel', top: 'r' }],
    }
  },
  draw: u => {
    const k = Math.sin(Math.PI * u)
    return {
      stoop: 0.15 + 0.1 * k,
      crouch: 0.05,
      gaze: 0,
      right: [0.08, 0.48, 0.12 + 0.22 * k],
      left: [0.02, 0.5, 0.3 + 0.22 * k],
      hold: [{ two: u < 0.5 ? 'peel' : 'bread', top: 'r' }],
    }
  },
  /** Loaves set out on the board to cool. */
  set: u => ({
    stoop: 0.3 * Math.sin(Math.PI * u),
    crouch: 0,
    gaze: 0,
    right: [0.12, 0.52, 0.3],
    left: [-0.06, 0.5, 0.3],
    hold: u < 0.6 ? [{ one: 'loaf', hand: 'r', rx: 0 }] : undefined,
  }),
  /** Ploughing: both hands on the stilts, leaning on them to hold the share down. */
  plough: (_u, t) => ({
    stoop: 0.34 + 0.03 * Math.sin(t * 3.1),
    crouch: 0.04,
    gaze: -0.05,
    right: [0.15, 0.43 + 0.012 * Math.sin(t * 5.3), 0.34],
    left: [-0.15, 0.43 + 0.012 * Math.sin(t * 4.7 + 1), 0.34],
  }),
  /** Leading the ox at the head, the goad over the shoulder. */
  lead: (_u, _t) => ({
    ...upright,
    right: [0.12, 0.7, 0.02],
    left: [-0.18, 0.55, 0.22],
    hold: [{ one: 'stake', hand: 'r', rx: -0.35, s: 1.6 }],
  }),
  /** Drawing the harrow: the rope over the shoulder, leaning into it. */
  harrow: () => ({ stoop: 0.3, crouch: 0.05, gaze: -0.05, right: [0.08, 0.6, 0.14], left: [-0.02, 0.57, 0.2] }),
  /** Sowing from the cloth: the hand dips in at the left hip and casts wide to the right. */
  sow: (_u, t) => {
    const p = wave(t, 1.6),
      out = p < 0.45 ? smooth(p / 0.45) : 1 - smooth((p - 0.45) / 0.55)
    const hand = lerp3([-0.08, 0.44, 0.17], [0.34, 0.58, 0.28], out)
    return {
      stoop: 0.06,
      crouch: 0,
      gaze: -0.05,
      right: hand,
      left: [-0.14, 0.47, 0.13],
      spray: p > 0.3 && p < 0.5 ? 'seed' : undefined,
      hold: [{ prop: 'seedcloth', at: [0, 0, 0] }],
    }
  },
  /** Filling the seed cloth from the sack on the headland. */
  fill: u => {
    const d = u < 0.2 ? smooth(u / 0.2) : u > 0.8 ? 1 - smooth((u - 0.8) / 0.2) : 1
    const scoop = Math.sin(u * 19) * 0.04 * d
    return {
      stoop: 0.5 * d,
      crouch: 0.22 * d,
      gaze: -0.1,
      right: [0.05, 0.42 - 0.2 * d + scoop, 0.3],
      left: [-0.14, 0.47 - 0.05 * d, 0.13],
      hold: [{ prop: 'seedcloth', at: [0, 0, 0] }],
    }
  },
  /** Chopping weeds between the rows with the hoe. */
  hoe: (_u, t) => {
    const p = wave(t, 1.25),
      k = blow(p, 0.55)
    return {
      stoop: 0.32 - 0.12 * k,
      crouch: 0.04,
      gaze: 0,
      right: [0.06, 0.5 + 0.16 * k, 0.24 - 0.04 * k],
      left: [0.0, 0.38 + 0.12 * k, 0.32],
      hold: [{ two: 'hoe', top: 'r' }],
    }
  },
  /** Arms up and a shout: the crows lift off the young corn. */
  shoo: (_u, t) => ({ ...upright, stoop: -0.05, mime: Math.sin(t * 5) > -0.3 ? 'cheer' : 'scold' }),
  /** The scythe swings from right to left a hand above the ground. */
  mow: (_u, t) => {
    const p = wave(t, 1.5),
      sweep = p < 0.62 ? smooth(p / 0.62) : 1 - smooth((p - 0.62) / 0.38)
    const turn = 0.75 - 1.5 * sweep
    const c = Math.cos(turn),
      s = Math.sin(turn)
    const rot = ([x, y, z]: V3): V3 => [x * c + z * s, y, -x * s + z * c]
    return {
      stoop: 0.24,
      crouch: 0.1,
      gaze: 0,
      turn: -0.25 * (sweep - 0.5),
      right: rot([0.1, 0.4, 0.3]),
      left: rot([0.06, 0.62, 0.06]),
      hold: [{ two: 'scythe', top: 'l' }],
    }
  },
  /** Whetting the scythe at the end of the swath: snath on the ground, blade up. */
  whet: (_u, t) => {
    const k = Math.sin(t * 9) * 0.5 + 0.5
    return {
      stoop: 0.05,
      crouch: 0,
      gaze: 0.15,
      right: [0.08 + 0.1 * k, 0.78, 0.3],
      left: [-0.05, 0.72, 0.26],
      hold: [{ prop: 'scythe', at: [0.0, 0.92, 0.3], rx: Math.PI, rz: 0.15 }],
    }
  },
  /** Gathering an armful of stalks and twisting a band of straw around it. */
  bind: (u, t) => {
    const d = u < 0.6 ? smooth(u / 0.6) : 1 - smooth((u - 0.6) / 0.4)
    const twist = u > 0.4 && u < 0.75 ? Math.sin(t * 11) * 0.04 : 0
    return {
      stoop: 0.72 * d + 0.1,
      crouch: 0.16 * d,
      gaze: 0,
      right: [0.07 + twist, 0.42 - 0.2 * d, 0.32],
      left: [-0.07 - twist, 0.42 - 0.2 * d, 0.32],
      hold: u > 0.35 ? [{ prop: 'sheaf', at: [0, 0.4 - 0.2 * d, 0.34], rx: Math.PI / 2 - 0.4 * d }] : undefined,
    }
  },
  /** Lifting a stook on the fork and up onto the wagon to the left. */
  pitch: u => {
    const down = u < 0.35 ? smooth(u / 0.35) : u < 0.5 ? 1 : 1 - smooth((u - 0.5) / 0.3)
    const up = u < 0.5 ? 0 : smooth(Math.min(1, (u - 0.5) / 0.35))
    const turn = -1.1 * up
    const c = Math.cos(turn),
      s = Math.sin(turn)
    const rot = ([x, y, z]: V3): V3 => [x * c + z * s, y, -x * s + z * c]
    const loaded = u > 0.45 && u < 0.88
    return {
      stoop: 0.45 * down - 0.1 * up,
      crouch: 0.1 * down,
      gaze: 0.3 * up,
      right: rot([0.08, 0.5 - 0.15 * down + 0.45 * up, 0.12 + 0.1 * down]),
      left: rot([0.02, 0.32 - 0.1 * down + 0.5 * up, 0.38 + 0.05 * down]),
      hold: [{ two: loaded ? 'pitch' : 'fork', top: 'r' }],
    }
  },
  /** The flail over the head and down flat onto the sheaves. */
  thresh: (_u, t) => {
    const p = wave(t, 1.1),
      k = blow(p, 0.55)
    return {
      stoop: 0.16 * (1 - k),
      crouch: 0.04,
      gaze: 0,
      right: [0.04, 0.48 + 0.4 * k, 0.24 - 0.12 * k],
      left: [0.0, 0.42 + 0.3 * k, 0.12 - 0.05 * k],
      hold: [{ two: 'flail', top: 'l' }],
      spray: p > 0.55 && p < 0.62 ? 'dust' : undefined,
    }
  },
  /** Driving a stake with the mallet. */
  mend: (_u, t) => {
    const p = wave(t, 1.0),
      k = blow(p, 0.6)
    return {
      stoop: 0.2,
      crouch: 0.05,
      gaze: 0,
      right: [0.08, 0.6 + 0.25 * k, 0.32 - 0.08 * k],
      left: [-0.06, 0.56, 0.36],
      hold: [{ one: 'mallet', hand: 'r', rx: 1.5 - 1.2 * k }],
    }
  },
  /** Raking straw or cut stalks together. */
  rake: (_u, t) => {
    const p = Math.sin((t * Math.PI * 2) / 1.8)
    return {
      stoop: 0.22,
      crouch: 0.02,
      gaze: 0,
      right: [0.05, 0.58, 0.12 + 0.08 * p],
      left: [0.0, 0.46, 0.3 + 0.1 * p],
      hold: [{ two: 'rake', top: 'r' }],
    }
  },
  /** Picking a stone off the tilth and tossing it to the edge. */
  pick: u => {
    const d = u < 0.5 ? smooth(u * 2) : 1 - smooth(u * 2 - 1)
    return {
      stoop: 0.75 * d,
      crouch: 0.15 * d,
      gaze: 0,
      right: [0.1, 0.42 - 0.3 * d + (u > 0.8 ? 0.3 : 0), 0.3 + (u > 0.8 ? 0.15 : 0)],
      left: [-0.12, 0.45, 0.15],
    }
  },
  /** A pick against a rock face at chest height. */
  hew: (_u, t) => {
    const p = wave(t, 1.3),
      k = blow(p, 0.6)
    return {
      stoop: 0.2 * (1 - k) + 0.05,
      crouch: 0.05,
      gaze: 0.05,
      right: [0.04, 0.5 + 0.38 * k, 0.3 - 0.2 * k],
      left: [-0.02, 0.44 + 0.3 * k, 0.24 - 0.16 * k],
      hold: [{ one: 'pick', hand: 'r', rx: 1.35 - 1.7 * k }],
      spray: p > 0.6 && p < 0.68 ? 'chips' : undefined,
    }
  },
  /** Mallet and chisel on a block on the banker. */
  dress: (_u, t) => {
    const p = wave(t, 0.5),
      k = blow(p, 0.6)
    return {
      stoop: 0.3,
      crouch: 0,
      gaze: 0,
      right: [0.08, 0.6 + 0.14 * k, 0.28 - 0.04 * k],
      left: [-0.02, 0.56, 0.36],
      hold: [
        { one: 'mallet', hand: 'r', rx: 1.1 - 0.9 * k, rz: 0.4 },
        { one: 'chisel', hand: 'l', rx: 0.9 },
      ],
      spray: p > 0.6 && p < 0.7 ? 'chips' : undefined,
    }
  },
  /** Shovelling: earth onto the mound, ore into the furnace, coal into a basket. */
  shovel: (_u, t) => {
    const p = wave(t, 1.9),
      dig = p < 0.4 ? smooth(p / 0.4) : 1 - smooth((p - 0.4) / 0.6)
    const throwing = p > 0.5 ? Math.sin(((p - 0.5) / 0.5) * Math.PI) : 0
    return {
      stoop: 0.45 * dig + 0.1,
      crouch: 0.1 * dig,
      gaze: 0.1 * throwing,
      turn: 0.5 * throwing,
      right: [0.07, 0.55 - 0.15 * dig + 0.15 * throwing, 0.18],
      left: [0.0, 0.36 - 0.12 * dig + 0.2 * throwing, 0.34],
      hold: [{ two: 'spade', top: 'r' }],
    }
  },
  /** A pole poked into the vents of the mound or the mouth of the furnace. */
  poke: (_u, t) => {
    const k = Math.max(0, Math.sin(t * 2.4)) ** 2
    return {
      stoop: 0.25,
      crouch: 0.05,
      gaze: 0,
      right: [0.06, 0.58, 0.18 + 0.14 * k],
      left: [0.0, 0.5, 0.34 + 0.14 * k],
      hold: [{ two: 'rake', top: 'r' }],
      spray: k > 0.95 ? 'sparks' : undefined,
    }
  },
  /** Gutting a fish on the board. */
  gut: (_u, t) => ({
    stoop: 0.3,
    crouch: 0,
    gaze: 0,
    right: [0.06 + 0.04 * Math.sin(t * 6), 0.46, 0.32],
    left: [-0.06, 0.45, 0.34],
    hold: [{ one: 'knife', hand: 'r', rx: 1.4 }],
  }),
  /** Mending a net over the rack, the needle going in and out. */
  mesh: (_u, t) => ({
    stoop: 0.05,
    crouch: 0,
    gaze: 0,
    right: [0.08 + 0.05 * Math.sin(t * 4), 0.6 + 0.03 * Math.cos(t * 4), 0.3],
    left: [-0.08, 0.62, 0.3],
  }),
  /** Casting the net from the landing: swing, throw, let it sink. */
  cast: u => {
    const swing = u < 0.4 ? Math.sin((u / 0.4) * Math.PI) : 0
    const thrown = u > 0.4
    return {
      stoop: 0.1 - 0.1 * swing,
      crouch: 0.05,
      gaze: thrown ? -0.2 : 0,
      turn: 0.6 * swing,
      right: thrown ? [0.12, 0.55, 0.32] : [0.18, 0.5 + 0.2 * swing, 0.18],
      left: thrown ? [-0.1, 0.5, 0.3] : [-0.05, 0.48 + 0.1 * swing, 0.2],
      hold: thrown ? undefined : [{ one: 'net', hand: 'r' }],
    }
  },
  /** Hauling the net in hand over hand. */
  haul: (u, t) => {
    const p = Math.sin(t * 3.4)
    return {
      stoop: 0.3,
      crouch: 0.08,
      gaze: -0.1,
      right: [0.08, 0.45 + 0.1 * p, 0.32 - 0.1 * p],
      left: [-0.08, 0.45 - 0.1 * p, 0.32 + 0.1 * p],
      hold: u > 0.8 ? [{ one: 'net', hand: 'r' }] : undefined,
    }
  },
  /** Stirring the mash, the paddle in both hands. */
  stir: (_u, t) => {
    const a = (t * Math.PI * 2) / 2.6
    return {
      stoop: 0.12,
      crouch: 0,
      gaze: 0,
      right: [0.04 + 0.07 * Math.cos(a), 0.8, 0.34 + 0.06 * Math.sin(a)],
      left: [-0.01 + 0.07 * Math.cos(a), 0.64, 0.42 + 0.06 * Math.sin(a)],
      hold: [{ two: 'paddle', top: 'r' }],
    }
  },
  /** Scraping a hide over the beam. */
  scrape: (_u, t) => {
    const s = 0.5 + 0.5 * Math.sin((t * Math.PI * 2) / 1.1)
    return {
      stoop: 0.28,
      crouch: 0.02,
      gaze: 0,
      right: [0.14, 0.6 - 0.14 * s, 0.26 + 0.2 * s],
      left: [-0.14, 0.6 - 0.14 * s, 0.26 + 0.2 * s],
      hold: [{ prop: 'scraper', at: [0, 0.6 - 0.14 * s, 0.26 + 0.2 * s], rx: 0.55 }],
    }
  },
  /** Winding yarn from the skein, seated. */
  wind: (_u, t) => {
    const a = t * 3.1
    return {
      ...upright,
      seated: true,
      right: [0.03 + 0.05 * Math.cos(a), 0.5 + 0.05 * Math.sin(a), 0.26],
      left: [-0.06, 0.48, 0.24],
    }
  },
  /** Cutting grapes or hop cones and dropping them into the basket. */
  snip: (_u, t) => {
    const s = Math.sin(t * 3.3)
    return {
      stoop: 0.25,
      crouch: 0.06,
      gaze: 0.1,
      right: [0.08 + 0.03 * s, 0.55 + 0.03 * s, 0.3],
      left: [-0.1, 0.62, 0.33],
      hold: [{ one: 'knife', hand: 'r', rx: 1.2 + 0.3 * s }],
    }
  },
  /** Pouring from a pail into a trough or tub. */
  pour: u => {
    const tip = Math.sin(Math.PI * u)
    return {
      stoop: 0.2 + 0.1 * tip,
      crouch: 0,
      gaze: 0,
      right: [0.14, 0.5 + 0.06 * tip, 0.28],
      left: [-0.04, 0.42, 0.3],
      hold: [{ one: 'pail', hand: 'r', rz: -1.1 * tip }],
    }
  },
  /** Scooping water from the trough or the stream. */
  /** Hands rubbed together and blown into against the frost. */
  warm: (_u, t) => {
    const r = Math.sin(t * 9) * 0.025
    return {
      ...upright,
      stoop: 0.08,
      gaze: -0.05,
      right: [0.03 + r, 0.66, 0.16],
      left: [-0.03 - r, 0.66, 0.17],
    }
  },
  /** Passing a corner on the way: nothing in the hands. */
  by: () => upright,
  /** A blade held to the turning grindstone, sparks off the edge. */
  grind: (_u, t) => ({
    stoop: 0.3,
    crouch: 0.05,
    gaze: 0,
    right: [0.07, 0.42 + 0.02 * Math.sin(t * 2.1), 0.3],
    left: [-0.05, 0.43, 0.36],
    hold: [{ one: 'glowing', hand: 'r', rx: 1.5, ry: 0.4 }],
    spray: Math.sin(t * 7) > 0.6 ? 'sparks' : undefined,
  }),
  /** Leaning on the crook and watching the flock. */
  watch: (_u, t) => ({
    ...upright,
    stoop: 0.06,
    gaze: 0.05 * Math.sin(t * 0.4),
    right: [0.16, 0.58, 0.2],
    left: Math.sin(t * 0.23) > 0.3 ? [0.12, 0.6, 0.22] : null,
    hold: [{ one: 'crook', hand: 'r', rx: 0.08 }],
  }),
  draw_water: u => {
    const d = Math.sin(Math.PI * u)
    return {
      stoop: 0.65 * d,
      crouch: 0.2 * d,
      gaze: 0,
      right: [0.12, 0.42 - 0.24 * d, 0.3],
      left: [-0.12, 0.4, 0.2],
      hold: [{ one: 'pail', hand: 'r' }],
    }
  },
}

/** Loads by name for a walk between steps (smocks.ts and cargo in common.ts). */
export const Load = {
  wood: 0,
  stone: 1,
  grain: 2,
  flour: 3,
  bread: 4,
  ore: 5,
  fish: 6,
  coal: 7,
  bars: 9,
  block: 12,
  boards: 14,
  hops: 15,
  grapes: 17,
  wool: 19,
  hides: 20,
  cloth: 22,
} as const
/** What stands at a workplace for its round, in the frame of the house. */
export interface Fixture {
  gear: string
  at: readonly [number, number, number]
  y?: number
  s?: number
}
/** A workplace: its fixtures and its round. `door` trades face the road
 * (crowd/common.ts) like their work in crowd/labour.ts did. */
export interface Workshop {
  door?: boolean
  /** Working hours: the baker starts at three, fires are tended day and night. */
  hours?: 'early' | 'always'
  /** Work under a roof goes on in the rain. */
  roofed?: boolean
  fixtures?: Fixture[]
  steps: Step[]
}
const { PI } = Math
/** A corner on the way round the house. */
const by = (x: number, z: number, carry?: number): Step => ({ at: [x, z, 0], act: 'by', for: 0, carry })

/** The smith's round between the hearth and the anvil, wherever the lie of the
 * yard put it (buildingPlan.ts); without one there is only the fire to mind. */
export function smithing(anvil: readonly [number, number] | null): Workshop {
  const fire: Step[] = [
    { at: [0.18, 1.98, PI], act: 'heat', for: 4.2 },
    { at: [0.62, 1.95, PI], act: 'bellows', for: 2.6 },
  ]
  if (!anvil) return { roofed: true, steps: [...fire, { at: [0.62, 1.95, PI], act: 'rest', for: 2.4, every: 3 }] }
  const [x, z] = anvil,
    block: Step['at'] = [x - 0.08, z + 0.42, PI + 0.2]
  return {
    roofed: true,
    steps: [
      ...fire,
      { at: block, act: 'forge', for: 6.8 },
      { at: [0.18, 1.98, PI], act: 'heat', for: 3.2 },
      { at: block, act: 'forge', for: 5.6 },
      { at: [x - 0.34, z + 0.52, PI], act: 'quench', for: 2.2 },
      { at: block, act: 'rest', for: 2.4, every: 3 },
    ],
  }
}

/** The rounds of the workplaces. Every place a hand goes there is something
 * to take or to strike: a block, an anvil, a pile, a vat. */
export const rounds: Partial<Record<Kind, Workshop>> = {
  woodcutter: {
    steps: [
      { at: [-0.35, -1.75, PI], act: 'lift', for: 1.6, carry: Load.wood },
      { at: [1.12, -1.95, 0], act: 'chop', for: 9.4 },
      { at: [1.12, -1.95, 0], act: 'rest', for: 2.2, every: 3 },
      { at: [0.2, -1.75, PI], act: 'stack', for: 2.4 },
      { at: [-0.9, -1.75, PI], act: 'stack', for: 2.0 },
      { at: [2.3, -2.4, 2.4], act: 'dig', for: 6.6, every: 4 },
      { at: [2.3, -2.4, 2.4], act: 'plant', for: 3.4, every: 4 },
    ],
  },
  // Net out from the end of the landing stage, the catch gutted on the
  // board, the net mended on the rack ashore (fisher.ts).
  fisher: {
    fixtures: [{ gear: 'board', at: [0.1, 2.75, PI / 2] }],
    steps: [
      { at: [0.12, 4.42, 0], act: 'cast', for: 3.2 },
      { at: [0.12, 4.42, 0], act: 'look', for: 4 },
      { at: [0.12, 4.42, 0], act: 'haul', for: 6.4, carry: Load.fish },
      { at: [-0.25, 2.75, PI / 2], act: 'gut', for: 7 },
      by(0, 1.3),
      { at: [-0.85, 0.95, -PI / 2], act: 'mesh', for: 6, every: 2 },
      by(0, 1.3),
    ],
  },
  // Hearth and anvil before the house, the tub by the anvil (houses.ts forge).
  smithy: smithing([-1.28, 1.54]),
  // Dough on the counter at the front, the clay oven and the wood behind.
  bakery: {
    hours: 'early',
    fixtures: [
      { gear: 'oven', at: [0.45, -2.0, PI] },
      { gear: 'trough', at: [-1.0, 1.98, 0] },
    ],
    steps: [
      { at: [-1.0, 2.3, PI], act: 'knead', for: 8 },
      by(1.75, 1.4),
      by(1.75, -1.6),
      { at: [-0.5, -1.75, 0], act: 'lift', for: 1.5, carry: Load.wood },
      { at: [0.45, -2.62, 0], act: 'stack', for: 1.6 },
      { at: [0.45, -2.62, 0], act: 'set', for: 3.4 },
      { at: [0.45, -2.62, 0], act: 'rest', for: 2, every: 2 },
      { at: [0.45, -2.62, 0], act: 'draw', for: 3.4, carry: Load.bread },
      by(1.75, -1.6, Load.bread),
      by(1.75, 1.4, Load.bread),
      { at: [-0.3, 2.0, PI], act: 'stack', for: 1.8 },
    ],
  },
  // Sacks by the door, the miller looking up at the sails between.
  mill: {
    steps: [
      { at: [1.05, 1.75, PI], act: 'lift', for: 1.4, carry: Load.grain },
      { at: [0, 1.62, PI], act: 'stack', for: 1.6 },
      { at: [0.35, 2.35, PI], act: 'look', for: 3.4 },
      { at: [0.62, 2.0, PI], act: 'lift', for: 1.4, carry: Load.flour },
      { at: [1.45, 1.6, PI / 2], act: 'stack', for: 1.8 },
    ],
  },
  // The face behind, the block on its wedges, the rollers with the dressed stone (pits.ts).
  quarry: {
    steps: [
      { at: [0.3, -0.45, PI], act: 'hew', for: 7.8 },
      { at: [0.35, 1.05, PI], act: 'lift', for: 1.4, carry: Load.stone },
      { at: [1.25, 1.72, PI], act: 'stack', for: 1.8 },
      { at: [-0.28, 1.35, PI], act: 'dress', for: 6.2 },
      { at: [-0.28, 1.35, PI], act: 'rest', for: 2.2, every: 3 },
    ],
  },
  // The adit, the hutch on its rails, the ore sorted out of the spoil.
  mine: {
    steps: [
      { at: [0, 0.25, PI], act: 'hew', for: 7.2 },
      { at: [0.45, 1.6, -PI / 2], act: 'shovel', for: 5.2 },
      { at: [1.06, 1.95, PI], act: 'pick', for: 2.2 },
      { at: [1.06, 1.95, PI], act: 'pick', for: 2.0 },
      { at: [0.45, 1.6, -PI / 2], act: 'rest', for: 2.2, every: 3 },
    ],
  },
  // The banker, the stacks of rough and dressed stone, the shear legs (crafts.ts).
  mason: {
    steps: [
      { at: [-0.25, 0.02, PI], act: 'dress', for: 9 },
      { at: [-0.25, 0.02, PI], act: 'look', for: 2 },
      { at: [-0.25, 0.02, PI], act: 'lift', for: 1.4, carry: Load.block },
      { at: [-0.35, 1.62, PI], act: 'stack', for: 1.8 },
      { at: [-1.05, 1.4, PI], act: 'lift', for: 1.4, carry: Load.block },
      { at: [-0.25, 0.02, PI], act: 'stack', for: 1.6 },
      { at: [1.15, 1.18, PI], act: 'haul', for: 4, every: 2 },
    ],
  },
  // The mound of the charcoal burner and its stack of billets.
  kiln: {
    hours: 'always',
    steps: [
      { at: [-0.25, 0.95, PI], act: 'poke', for: 4.4 },
      { at: [0.75, 0.55, -2.21], act: 'shovel', for: 6 },
      { at: [0.1, -1.55, -PI / 2], act: 'lift', for: 1.4, carry: Load.wood },
      { at: [-1.3, -0.2, PI / 2], act: 'stack', for: 2 },
      { at: [-1.3, -0.2, PI / 2], act: 'look', for: 3, every: 2 },
    ],
  },
  // Ore heap, basket, the bellows lever, the tap arch of the furnace.
  smelter: {
    hours: 'always',
    steps: [
      { at: [-1.25, 1.3, PI], act: 'shovel', for: 4, carry: Load.ore },
      { at: [0.3, 1.15, PI], act: 'stack', for: 1.5 },
      { at: [1.2, 0.15, PI], act: 'bellows', for: 7 },
      { at: [-0.45, 0.85, PI], act: 'poke', for: 4.4 },
      { at: [1.2, -0.98, PI], act: 'shovel', for: 3.4, every: 2, carry: Load.coal },
      { at: [0.3, 1.15, PI], act: 'stack', for: 1.5, every: 2 },
    ],
  },
  // On the raised floor: hearth at the back, anvil at the front; the grindstone outside.
  armoury: {
    roofed: true,
    steps: [
      { at: [-0.45, -0.02, PI], act: 'heat', for: 4, floor: 0.42 },
      { at: [0.35, 0.37, PI], act: 'forge', for: 6.6, floor: 0.42 },
      { at: [-0.45, -0.02, PI], act: 'heat', for: 3, floor: 0.42 },
      { at: [0.35, 0.37, PI], act: 'forge', for: 5.2, floor: 0.42 },
      { at: [0.35, 0.37, PI], act: 'rest', for: 2, floor: 0.42, every: 2 },
      { at: [1.0, 1.82, PI + 0.3], act: 'grind', for: 5.4, every: 2 },
    ],
  },
}
/** The blows that can be heard: seconds from one to the next and the moment of
 * the swing in which they land, as the postures above swing them. */
const strokes: Record<string, readonly [number, number]> = {
  chop: [1.35, 0.58],
  forge: [0.62, 0.62],
  hew: [1.3, 0.6],
  dress: [0.5, 0.6],
}
/** What a worker does at a moment, for the ear (hearing.ts): `next` seconds
 * until the blow lands, one every `every`, for another `left` seconds. */
export function doing(shop: Workshop, t: number, seed: number) {
  const m = follow(shop.steps, t, seed),
    step = shop.steps[m.i]
  const act = m.walk >= 0 ? 'by' : step.act,
    left = step.for - m.since
  const stroke = strokes[act]
  if (!stroke) return { act, left }
  const [every, moment] = stroke
  return { act, left, every, next: ((moment - wave(t + seed, every) + 1) % 1) * every }
}
/** The trades that work in front of the house towards the road. */
const yard = (k: Kind, w: (r: number) => Omit<Workshop, 'door'>): Workshop => ({ door: true, ...w(radius(k)) })
const rows = (r: number, act: string, carry?: number) =>
  [-0.6, 0, 0.6].map((a, i): Step => ({
    at: [Math.sin(a) * r * 0.8, Math.cos(a) * r * 0.8, a + 0.6],
    act,
    for: 4.6,
    carry: i === 2 ? carry : undefined,
  }))
Object.assign(rounds, {
  // The trestle, the stack of boards beside it.
  sawmill: yard('sawmill', r => ({
    fixtures: [
      { gear: 'horse', at: [0.95, r + 0.8, 0] },
      { gear: 'boards', at: [2.05, r + 0.95, 0.2], y: 0.02 },
    ],
    steps: [
      { at: [1.25, r + 1.35, PI], act: 'saw', for: 9 },
      { at: [1.25, r + 1.35, PI], act: 'lift', for: 1.4, carry: Load.boards },
      { at: [2.05, r + 1.42, PI], act: 'stack', for: 1.8 },
      { at: [2.05, r + 1.42, PI], act: 'rest', for: 2, every: 3 },
    ],
  })),
  // The mash tun, the malt sacks and the water butt.
  brewery: yard('brewery', r => ({
    fixtures: [
      { gear: 'vat', at: [-0.85, r + 0.75, 0] },
      { gear: 'sack', at: [0.3, r + 0.42, 0.4] },
      { gear: 'cask', at: [-1.75, r + 0.4, 0] },
    ],
    steps: [
      { at: [-0.85, r + 1.37, PI], act: 'stir', for: 8 },
      { at: [0.3, r + 0.9, PI], act: 'lift', for: 1.4, carry: Load.grain },
      { at: [-0.25, r + 0.75, -PI / 2], act: 'stack', for: 1.6 },
      { at: [-1.75, r + 0.85, PI], act: 'draw_water', for: 2.2 },
      { at: [-0.25, r + 0.75, -PI / 2], act: 'pour', for: 2.4 },
      { at: [-0.85, r + 1.37, PI], act: 'stir', for: 6 },
    ],
  })),
  // The fleshing beam and the tan pit.
  tannery: yard('tannery', r => ({
    fixtures: [
      { gear: 'beam', at: [0.9, r + 0.65, PI / 2] },
      { gear: 'vat', at: [-0.75, r + 0.7, 0] },
    ],
    steps: [
      { at: [0.6, r + 0.65, PI / 2], act: 'scrape', for: 8 },
      { at: [-0.75, r + 1.32, PI], act: 'stir', for: 5 },
      { at: [-0.75, r + 1.32, PI], act: 'lift', for: 1.4, carry: Load.hides },
      { at: [0.6, r + 0.65, PI / 2], act: 'stack', for: 1.4 },
      { at: [0.6, r + 0.65, PI / 2], act: 'scrape', for: 6 },
    ],
  })),
  // The bench before the door and the skeins on their frame.
  weaver: yard('weaver', r => ({
    fixtures: [
      { gear: 'bench', at: [-0.9, r + 0.5, 0] },
      { gear: 'skeins', at: [-0.28, r + 0.55, 0] },
    ],
    steps: [
      { at: [-1.11, r + 0.52, 0], act: 'wind', for: 11 },
      { at: [-0.28, r + 1.02, PI], act: 'stack', for: 1.8 },
      { at: [-0.28, r + 1.02, PI], act: 'look', for: 1.6, every: 2 },
    ],
  })),
  vineyard: yard('vineyard', r => ({ steps: rows(r, 'snip', Load.grapes) })),
  hops: yard('hops', r => ({ steps: rows(r, 'snip', Load.hops) })),
  // Along the fold, the crook in hand; the dog follows (crowd/daily.ts).
  sheepfold: yard('sheepfold', r => ({
    steps: [
      { at: [0.4, r + 0.7, 0.2], act: 'watch', for: 7 },
      { at: [-1.3, r + 0.45, -0.5], act: 'watch', for: 5 },
      { at: [-1.3, r + 0.45, -0.5], act: 'look', for: 2.4 },
      { at: [1.6, r + 0.3, 0.7], act: 'watch', for: 6 },
    ],
  })),
} satisfies Partial<Record<Kind, Workshop>>)
