/** The plan of a building site, without any drawing: how far the work is,
 * its steps, the body, stacks and ways, the lifts of the scaffold. The model
 * (rising.ts), the masons (masons.ts) and the sound (hearing.ts) read it. */
import { type Building, type Kind, clamp, radius } from '../state'

/** Steps in which a house rises on its site; 0 is staked out. */
export const STEPS = 6
/** The share of the build spent with pegs, line and the first stones. */
const STAKING = 0.12
/** How far the work in hand is, 0 to 1. */
export function progress(b: Building) {
  if (b.phase !== 'building') return 0
  return clamp(1 - b.left / Math.max(1, b.duration))
}
/** How far the masons are with the house in hand: 0 staked out, 1 to STEPS
 * rising. A church counts its steps within each of its stages. */
export function step(b: Building) {
  if (b.phase !== 'building') return 0
  if (b.waits && b.left <= 1) return 0
  return stepAt(b.kind, progress(b))
}
export function stepAt(kind: Kind, done: number) {
  if (great(kind)) return Math.min(STEPS, 1 + Math.floor(done * STEPS))
  return done < STAKING ? 0 : Math.min(STEPS, 1 + Math.floor(((done - STAKING) / (1 - STAKING)) * STEPS))
}
/** Where in the build the given step begins, the inverse of stepAt. */
export function stepStart(kind: Kind, s: number) {
  if (great(kind)) return Math.max(0, (s - 1) / STEPS)
  return s <= 0 ? 0 : STAKING + ((s - 1) / STEPS) * (1 - STAKING)
}
/** Works with stages: a church or the minster. */
export const great = (k: Kind) => k === 'church' || k === 'minster'
/** Half width, half depth and eave of the body of a house, for fittings added later. */
export function body(kind: Kind): [number, number, number] | null {
  const b = bodies[kind]
  return b ? [b[0], b[1], eaves[kind] ?? 1.55] : null
}

/** Open sheds and yards: their body is only the box of the scaffold. */
export const sheds = new Set<Kind>(['kiln', 'press', 'powder', 'drill', 'quarry', 'mine'])
/** Radius at the ground of a round house; its body is the square around it. */
export const round: Partial<Record<Kind, number>> = { mill: 1.27 }
/** Half sizes of the house body, so the scaffold stands clear of it. */
const bodies: Partial<Record<Kind, [number, number]>> = {
  house: [1.36, 1.1],
  woodcutter: [1.36, 1.1],
  bakery: [1.36, 1.1],
  smithy: [1.55, 1.1],
  farm: [1.6, 1.26],
  gable: [1.24, 1.08],
  mill: [1.3, 1.3],
  stable: [1.75, 1.2],
  church: [1.75, 0.95],
  tower: [0.8, 0.8],
  fisher: [1.05, 0.95],
  mason: [1.2, 0.9],
  kiln: [1.0, 1.0],
  smelter: [1.05, 0.95],
  armoury: [1.42, 1.08],
  powder: [1.0, 0.85],
  sawmill: [1.0, 0.8],
  brewery: [1.2, 0.95],
  tavern: [1.4, 0.95],
  press: [1.2, 0.85],
  sheepfold: [1.6, 1.7],
  barn: [1.15, 0.95],
  hunter: [1.15, 0.85],
  tannery: [1.2, 1.5],
  weaver: [1.2, 1.2],
}
const eaves: Partial<Record<Kind, number>> = {
  farm: 1.87,
  gable: 2.1,
  mill: 2.2,
  stable: 1.7,
  tower: 2.4,
  market: 1.2,
  church: 1.95,
  drill: 0.6,
  kiln: 0.6,
  quarry: 0.9,
  mine: 0.8,
  smelter: 1.3,
  powder: 1.2,
  sawmill: 1.38,
  hops: 0.5,
  brewery: 1.7,
  tavern: 1.4,
  vineyard: 0.5,
  press: 1.55,
  sheepfold: 0.82,
  barn: 2.6,
  hunter: 1.25,
  tannery: 1.05,
  weaver: 1.6,
}

/** The plan of a building site in the house's own frame, +z at the front:
 * the body, the stacks and the ways around them. The model (site) and the
 * people at work (masons.ts) both read it, so nobody walks through a stack. */
export interface Plot {
  kind: Kind
  /** Half width and half depth of the body, and its eave. */
  w: number
  d: number
  eave: number
  /** Walls high enough to need a scaffold. */
  tall: boolean
  /** Squared stone, its long side along z. */
  stones: [number, number]
  /** The mortar tub, long side along z. */
  tub: [number, number]
  /** Squared timber, its long side along x. */
  timber: [number, number]
  /** The sawhorse, its log along x; it is not part of the model. */
  horse: [number, number]
  /** Bundles of shingles for the roof. */
  shingles: [number, number]
  /** Foot of the ladder; it stands against the front scaffold. */
  ladder: [number, number]
  /** The ways around the site: x of the left and right one, z of the front and back one. */
  left: number
  right: number
  front: number
  back: number
}
export function plot(kind: Kind): Plot {
  const [w, d] = bodies[kind] ?? [radius(kind) * 0.72, radius(kind) * 0.58]
  const eave = eaves[kind] ?? 1.55
  return {
    kind,
    w,
    d,
    eave,
    tall: eave >= 1,
    stones: [-w - 0.62, d * 0.5],
    tub: [-w - 0.6, -d * 0.45],
    timber: [0.15, -d - 0.62],
    // At a church, behind the tower, clear of the timber and inside the churchyard wall (church.ts).
    horse: kind === 'church' ? [-1.2, -1.3] : [w + 0.25, -d - 0.57],
    shingles: [-w * 0.75, -d - 0.62],
    ladder: [-w + 0.3, d + 0.74],
    left: -w - 1.02,
    right: w + 0.98,
    front: d + 1.2,
    back: -d - 1.12,
  }
}
/** The height the walls (and then the roof) are cut back to, by step. The
 * finished model's top only matters for the roof. */
export function rise(kind: Kind, stage: number, top = 99) {
  const eave = Math.min(plot(kind).eave, top * 0.62)
  const roof = Math.max(0.3, top - eave)
  return [0.04, 0.14, eave * 0.42, eave * 0.72, eave + 0.04, eave + roof * 0.4, eave + roof * 0.74][
    Math.max(0, Math.min(STEPS, stage))
  ]
}
/** Height between two lifts of boards: a man stands upright on one with
 * room above him. A ledger without boards runs halfway between. */
export const LIFT = 1.24
/** How many lifts of boards the scaffold has at a step, 0 without one. */
export function lifts(kind: Kind, stage: number) {
  const p = plot(kind)
  if (!p.tall || stage < 3) return 0
  const top = Math.min(rise(kind, stage), p.eave) + 0.05
  return Math.max(1, Math.floor((top - 0.15) / LIFT))
}
/** Where feet stand on the boards of lift j: on the ledger at j * LIFT, the
 * middle board a little higher than the outer two. */
export const lift = (j: number) => (j > 0 ? j * LIFT + 0.05 + 0.024 : 0)
