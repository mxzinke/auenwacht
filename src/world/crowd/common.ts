import * as T from 'three'
import {
  type State,
  type Point,
  type Building,
  type Squad,
  between,
  clamp,
  dist,
  mix,
  built,
  radius,
  type Kind,
} from '../../state'
import { Kit } from '../kit'
import { project } from '../streets'
import { Land } from '../land'
import { Metal, Wood, Gold, Oak, Straw, Stone, Cream } from '../palette'
import { Skin } from '../materials'
import { tau } from '../random'
import { cavalry } from '../cavalry'
import { wheel } from '../details'
import * as S from '../smocks'
import { smooth } from '../random'
import { type Pose, type Task } from '../masons'
import { Part, base } from './parts'

/** The lore of the people: who carries what to which building, the props of
 * a trade, the stance of a task, the gait of a horse and the places where
 * idle people spend their day. */

const iron = 0xa7adb2
export type V3 = [number, number, number]
/** Targets for the right and the left hand; null leaves a hand swinging. */
export type Hands = [V3 | null, V3 | null]
export type Wield = (
  strike: number,
  breathing: number,
  advance: number,
  lean: number,
  drop: number,
  far: boolean
) => Hands | undefined
export type Tool = 'axe' | 'pick' | 'hammer' | 'sickle' | 'staff' | 'rod' | 'plan' | 'measure'
export const turn = new T.Euler(),
  spot = new T.Vector3(),
  ember = new T.Vector3(),
  hull = new T.Box3(),
  push: [number, number, number] = [0, 0, 0]
export const flames = [0xffc65a, 0xff9a3a, 0xff7424]
/** A burning roof, with what the painter needs to know about the house. */
export interface Burn {
  heat: number
  at: Point
  cx: number
  cz: number
  hx: number
  hz: number
  top: number
  eave: number
  ground: number
  yaw: number
  /** Where the bucket line stands, from the fire to the water. */
  line: Point[]
  lit: number
  out: number
  /** Where on the roof it caught; it spreads from there with the heat. */
  u: number
  v: number
  flame: number
  smoke: number
  spark: number
  steam: number
}
export interface Wain {
  cart: Part
  sacks: Part
  yoke: Part
}
export const axis = (rx: number, ry: number, rz: number, x: number, y: number, z: number) =>
  spot.set(x, y, z).applyEuler(turn.set(rx, ry, rz))
export const lerp3 = (a: V3, b: V3, k: number): V3 => [mix(a[0], b[0], k), mix(a[1], b[1], k), mix(a[2], b[2], k)]
export const into = (since: number, a: number, b: number, w = 5) =>
  smooth(clamp((since - a) / w)) * (1 - smooth(clamp((since - b) / w)))
/** Height of the pitch kettle over the castle gate. */
export const CASTLE_GATE = 2.6
/** An enemy company within striking distance of this one. */
export const threatened = (s: State, u: Squad) =>
  s.squads.some(q => q.side !== u.side && q.hp > 0 && dist(q.at, u.at) < 9)
/** Ticks a missile is in the air. */
export const flight = (arm: string) => (arm === 'arrow' ? 6 : arm === 'bolt' ? 4 : arm === 'ball' ? 5 : 1)
export function staff() {
  const k = new Kit()
  k.cylinder(0, -0.485, 0, 0.017, 0.021, 1.142, Wood, 7, Skin.Wood)
  k.blob(0, 0.66, 0, 0.036, 0.038, 0.036, Oak)
  k.cylinder(0, 0.59, 0, 0.024, 0.021, 0.027, Gold, 7)
  k.cylinder(0, -0.49, 0, 0.02, 0.021, 0.074, Metal, 6)
  return k
}
export function ram() {
  const m = new Kit()
  for (const s of [-1, 1]) {
    m.box(s * 0.408, 0.31, 0, 0.14, 0.12, 1.78, Wood)
    for (const v of [-1, 1]) {
      m.beam([s * 0.406, 0.236, v * 0.664], [s * 0.23, 1.151, v * 0.681], 0.099, Oak)
      m.beam([0, 0.723, v * 0.5], [s * 0.254, 1.073, v * 0.686], 0.039, Metal)
    }
    m.quad(
      [s * 0.768, 0.983, 0.964],
      [s * 0.768, 0.983, -0.949],
      [0, 1.435, -0.949],
      [0, 1.435, 0.964],
      Oak,
      Skin.Board
    )
  }
  m.box(0, 0.647, 0.157, 0.272, 0.261, 2.573, Wood, Skin.Wood)
  m.box(0, 0.647, 1.43, 0.321, 0.315, 0.38, Metal)
  return m
}
/** Solid disc wheels of the ram, turned by the ground it has covered. */
export function roller() {
  const m = new Kit()
  m.at(0, 0, 0, Math.PI / 2, () => wheel(m, 0, 0, 0, 0.24, 6))
  return m
}
export function cargo(kind: number) {
  const k = new Kit()
  const leather = 0x66371f,
    twine = 0xd4a265
  for (const d of [-1, 1]) {
    k.tube([d * 0.096, 0.536, 0.057], [d * 0.091, 0.718, 0.061], 0.013, 0.014, leather, Skin.Plain, 4, false)
    k.tube([d * 0.091, 0.718, 0.061], [d * 0.089, 0.753, -0.016], 0.014, 0.014, leather, Skin.Plain, 4, false)
    k.tube([d * 0.089, 0.753, -0.016], [d * 0.091, 0.587, -0.121], 0.014, 0.013, leather, Skin.Plain, 4, false)
    k.tube([d * 0.091, 0.576, 0.06], [d * 0.09, 0.597, 0.06], 0.018, 0.017, Gold, Skin.Plain, 4, false)
  }
  if (kind === 0) {
    for (let i = 0; i < 3; i++) {
      const y = 0.473 + i * 0.084,
        z = -0.147 - i * 0.011
      k.box(0, y, z, 0.564 - i * 0.044, 0.08, 0.115, i === 1 ? Oak : Wood, Skin.Wood)
      for (const d of [-1, 1])
        k.tube([d * 0.137, y - 0.045, z - 0.061], [d * 0.137, y + 0.046, z - 0.061], 0.008, 0.009, twine)
    }
    for (const d of [-1, 1]) k.tube([d * 0.137, 0.683, -0.235], [d * 0.136, 0.683, -0.089], 0.01, 0.01, twine)
  } else if (kind === 1 || kind === 5) {
    for (const d of [-1, 1]) {
      k.box(0.117 * d, 0.51, -0.155, 0.018, 0.17, 0.15, Oak, Skin.Wood)
      k.box(d * 0.084, 0.51, -0.243, 0.021, 0.19, 0.023, Wood, Skin.Wood)
    }
    for (let i = 0; i < 3; i++) k.box(0, 0.452 + i * 0.06, -0.23, 0.24, 0.055, 0.021, Oak, Skin.Wood)
    k.box(0, 0.421, -0.156, 0.25, 0.022, 0.162, Wood, Skin.Board)
    for (let i = 0; i < 4; i++)
      k.blob(
        Math.sin(4.2 * i) * 0.063,
        0.59 + 0.027 * Math.cos(i),
        -0.155 - 0.02 * Math.sin(i),
        0.051,
        0.047,
        0.052,
        kind === 5 ? iron : Stone,
        0.64,
        0.117,
        Skin.Rock
      )
  } else if (kind === 2) {
    for (let i = 0; i < 15; i++) {
      const x = Math.sin(6.7 * i) * 0.078,
        z = -0.134 - 0.039 * Math.cos(i * 3.4)
      const end: [number, number, number] = [x * 1.2, 0.667 + 0.038 * Math.cos(i * 2.7), z - 0.019]
      k.tube([x * 0.81, 0.416, z], end, 0.006, 0.003, Straw, Skin.Plain, 4)
      k.blob(...end, 0.014, 0.036, 0.014, i % 3 ? Straw : Gold)
    }
    for (const h of [0.477, 0.595]) k.cylinder(0, h, -0.144, 0.081, 0.084, 0.023, leather, 12)
  } else if (kind === 4 || kind === 6) {
    // The wicker basket hangs from the straps. Long scoring marks catch
    // the light on the loaves, separate from the woven rim.
    for (let j = 0; j < 4; j++)
      for (let i = 0; i < 11; i++) {
        const p = (n: number): [number, number, number] => {
          const a = (n * tau) / 11
          return [Math.sin(a) * (0.12 + j * 0.009), 0.462 + 0.029 * j, -0.163 + Math.cos(a) * (0.064 + j * 0.006)]
        }
        k.tube(p(i), p(i + 1), 0.015, 0.015, (i + j) % 2 ? Oak : 0xa46531, Skin.Plain, 5, false)
        if (j === 0) k.tube(p(i), [p(i)[0] * 1.2, 0.557, p(i)[2]], 0.006, 0.007, twine, Skin.Plain, 5, false)
      }
    k.box(0, 0.466, -0.163, 0.214, 0.021, 0.114, Wood, Skin.Board)
    if (kind === 6) {
      for (let i = 0; i < 6; i++) {
        const x = 0.046 * Math.sin(i * 2.6),
          z = -0.163 + 0.036 * Math.cos(i * 1.9),
          c = i % 2 ? 0xaab8bd : 0x8fa2a8
        k.blob(x, 0.544 + i * 0.006, z, 0.098, 0.027, 0.037, c, 0.7, 0.03, Skin.Plain, true)
        k.tri([x + 0.085, 0.548, z], [x + 0.124, 0.571, z + 0.034], [x + 0.124, 0.571, z - 0.034], 0x7b8d93)
      }
      return k
    }
    for (const d of [-1, 1]) {
      k.blob(0.064 * d, 0.548, -0.163, 0.065, 0.06, 0.074, 0xe49948, 0.81, 0.01, Skin.Plain, true)
      for (let i = 0; i < 3; i++)
        k.tube(
          [0.064 * d - 0.046, 0.594, -0.198 + i * 0.028],
          [0.064 * d + 0.042, 0.595, -0.181 + i * 0.028],
          0.006,
          0.005,
          Cream,
          Skin.Plain,
          4
        )
    }
  } else {
    k.blob(0, 0.566, -0.154, 0.131, 0.163, 0.117, 0xf0cd91, 0.67, 0.085, Skin.Fabric, true)
    k.cylinder(0, 0.695, -0.16, 0.057, 0.032, 0.029, leather, 8)
    k.blob(0, 0.745, -0.171, 0.066, 0.049, 0.048, Cream)
  }
  return k
}
export const freight: Partial<Record<Building['kind'], number>> = {
  woodcutter: 0,
  quarry: 1,
  farm: 2,
  mill: 3,
  bakery: 4,
  fisher: 6,
  mine: 5,
  mason: 12,
  kiln: 7,
  smelter: 9,
  armoury: 10,
  powder: 11,
  sawmill: S.Load.Boards,
  hops: S.Load.Hops,
  brewery: S.Load.Beer,
  vineyard: S.Load.Grapes,
  press: S.Load.Wine,
  sheepfold: S.Load.Wool,
  hunter: S.Load.Hides,
  tannery: S.Load.Leather,
  weaver: S.Load.Cloth,
}
/** What goes back from the store to the workshop. */
export const fetches: Partial<Record<Building['kind'], number>> = {
  mill: 2,
  bakery: 3,
  mason: 13,
  brewery: 2,
  press: S.Load.Grapes,
  tannery: S.Load.Hides,
  weaver: S.Load.Wool,
}
/** The new trades work in front of their houses (labour). */
export const trades = new Set<Kind>([
  'sawmill',
  'hops',
  'brewery',
  'tavern',
  'vineyard',
  'sheepfold',
  'hunter',
  'tannery',
  'weaver',
])
/** What the crafts of 0.4 work with: the mason's mallet, the charcoal
 * burner's axe, the smelter's poker. */
export const labour: Partial<Record<Building['kind'], Tool>> = {
  farm: 'sickle',
  woodcutter: 'axe',
  mine: 'pick',
  quarry: 'pick',
  smithy: 'hammer',
  mason: 'hammer',
  kiln: 'axe',
  smelter: 'pick',
  armoury: 'hammer',
  powder: 'hammer',
  minster: 'hammer',
  drill: 'staff',
}

/** Which way the door looks: towards the last bend of the road outside. */
export function door(b: Building) {
  const road = b.path,
    r = radius(b.kind)
  for (let i = road.length - 1; i >= 0; i--)
    if (dist(road[i], b.at) > r) return Math.atan2(road[i][0] - b.at[0], road[i][1] - b.at[1])
  return b.bearing ?? 0
}
/** A delivery is accounted for at the store's centre. Visually the
 * carriers change direction at its threshold, never halfway through a
 * solid wall. Keep the simulation path intact for saves and travel time. */
export function doorstep(b: Building): Point[] {
  const road = b.path
  if (road.length < 2 || dist(road.at(-1)!, b.at) > 0.65) return road
  const gap = b.kind === 'house' ? 1.502 : b.kind === 'market' ? 1.113 : radius(b.kind) * 0.958
  let i = road.length - 2
  while (i > 0 && dist(road[i], b.at) < gap) i--
  const from = road[i],
    length = dist(from, b.at)
  if (length < 0.35) return road
  const at = between(b.at, from, clamp(gap / length, 0, 0.936))
  const points = road.slice(0, i + 1)
  if (b.bearing != null && (b.kind === 'house' || b.kind === 'woodcutter') && length > gap) {
    const c = Math.cos(b.bearing),
      s = Math.sin(b.bearing)
    const forward = (from[0] - b.at[0]) * s + (from[1] - b.at[1]) * c
    if (forward > length * 0.69) {
      const left = 0.212 * 2.66
      const step: Point = [b.at[0] - c * left + s * 1.382, b.at[1] + s * left + c * 1.382]
      if (dist(at, step) > 0.54) points.push(at)
      points.push(step)
      return points
    }
  }
  points.push(at)
  return points
}

/** What a mason has in his arms at this moment of his task. */
export function shown(q: Pose) {
  const u = q.since / Math.max(0.01, q.length)
  if (q.task === 'lift') return u > 0.5 ? q.load : 'none'
  if (q.task === 'set') return u < 0.5 ? q.load : 'none'
  if (q.task === 'lay') return u > 0.15 && u < 0.6 ? 'stone' : 'none'
  return q.load
}
/** Where the hands carry a load, in the upright frame of the figure, y above the feet. */
function carrying(load: string): [V3 | null, V3 | null] {
  if (load === 'stone')
    return [
      [0.1, 0.47, 0.2],
      [-0.1, 0.47, 0.2],
    ]
  if (load === 'beam') return [[0.13, 0.78, 0.1], null]
  if (load === 'shingles') return [null, [-0.13, 0.8, 0.05]]
  if (load === 'bucket') return [[0.19, 0.33, 0.06], null]
  return [null, null]
}
interface Body {
  stoop: number
  crouch: number
  gaze: number
  right: V3 | null
  left: V3 | null
}
/** The body of a mason at his task: how far he bends and crouches, where he
 * looks and where his hands go, before the lean of the body is applied. */
export function stance(task: Task, q: Pose, t: number, n: number): Body {
  const u = clamp(q.since / Math.max(0.01, q.length))
  const swing = Math.max(0, Math.sin(t * 4.8 + n)) ** 0.45
  // The work is given in the world above his feet; the figure is a little smaller.
  const aim = q.aim / 0.95
  // Low work is done bent and crouched, high work upright with the head back.
  const bend = (a: number) => ({
    stoop: a < 0.5 ? 0.62 - a * 0.9 : a > 0.75 ? -0.06 : 0.12,
    crouch: a < 0.3 ? 0.14 : 0,
    gaze: a > 0.7 ? Math.min(0.45, (a - 0.7) * 1.2) : 0,
  })
  const [cr, cl] = carrying(q.load)
  switch (task) {
    case 'walk': {
      const [r, l] = carrying(shown(q))
      return { stoop: q.load === 'stone' ? -0.05 : 0, crouch: 0, gaze: 0, right: r, left: l }
    }
    case 'climb': {
      const a = q.rungs * Math.PI
      const rail = (d: number, f: number): V3 => [0.13 * d, 0.74 + 0.1 * Math.sin(a + f), 0.15]
      // A load rides on the left shoulder, the right hand keeps to the rails.
      return {
        stoop: 0.05,
        crouch: 0,
        gaze: 0.15,
        right: rail(1, 0),
        left: q.load === 'none' ? rail(-1, Math.PI) : [-0.12, 0.8, 0.05],
      }
    }
    case 'peg':
      return {
        stoop: 0.55,
        crouch: 0.16,
        gaze: 0,
        right: [0.05, 0.2 + 0.2 * swing, 0.14 - 0.06 * swing],
        left: [-0.02, 0.2, 0.3],
      }
    case 'sight':
      return { stoop: 0.3, crouch: 0.18, gaze: -0.05, right: [0.1, 0.27, 0.3], left: [-0.11, 0.33, 0.13] }
    case 'lift':
    case 'set': {
      // Down to the stack or the boards, a moment's hold, and up again.
      const depth = u < 0.42 ? smooth(u / 0.42) : u < 0.58 ? 1 : 1 - smooth((u - 0.58) / 0.42)
      const low: V3 = [0.1, aim + 0.1, 0.32],
        lowL: V3 = [-0.1, aim + 0.1, 0.32]
      const [hr, hl] = carrying(q.load)
      return {
        stoop: 0.72 * depth,
        crouch: 0.13 * depth,
        gaze: 0,
        right: lerp3(hr ?? [0.17, 0.39, 0.04], low, depth),
        left: lerp3(hl ?? [-0.17, 0.39, 0.04], lowL, depth),
      }
    }
    case 'lay': {
      // Takes a stone from the foot of the wall, sets it, then the trowel.
      const b = bend(aim)
      const top: V3 = [0.09, aim + 0.06, 0.34]
      if (u < 0.3) {
        const k = smooth(u / 0.3)
        return {
          ...b,
          stoop: mix(b.stoop, 0.7, Math.sin(k * Math.PI)),
          right: lerp3([0.15, 0.4, 0.15], [0.1, 0.22, 0.3], k),
          left: lerp3([-0.15, 0.4, 0.15], [-0.1, 0.22, 0.3], k),
        }
      }
      if (u < 0.6) {
        const k = smooth((u - 0.3) / 0.3)
        return {
          ...b,
          right: lerp3([0.1, 0.24, 0.3], top, k),
          left: lerp3([-0.1, 0.24, 0.3], [-0.09, aim + 0.06, 0.34], k),
        }
      }
      return {
        ...b,
        right: [0.1 + 0.06 * Math.sin(t * 3.1 + n), aim + 0.07, 0.33],
        left: [-0.08, aim + 0.05, 0.3],
      }
    }
    case 'tap':
      return {
        ...bend(aim),
        right: [0.07, aim + 0.1 + 0.2 * swing, 0.14 - 0.05 * swing],
        left: [-0.08, aim + 0.05, 0.32],
      }
    case 'nail':
      return {
        stoop: -0.08,
        crouch: 0,
        gaze: 0.4,
        right: [0.08, Math.min(0.98, aim + 0.04 + 0.12 * swing), 0.2 - 0.04 * swing],
        left: [-0.09, Math.min(0.95, aim), 0.3],
      }
    case 'stir': {
      const a = t * 1.7 + n
      return {
        stoop: 0.18,
        crouch: 0,
        gaze: 0,
        right: [0.06, 0.66, 0.16 + 0.07 * Math.cos(a)],
        left: [-0.03, 0.52, 0.24 + 0.07 * Math.cos(a)],
      }
    }
    case 'saw': {
      const stroke = Math.sin(t * 5.2 + n)
      return { stoop: 0.24, crouch: 0, gaze: 0, right: [0.05, 0.6, 0.16 + 0.11 * stroke], left: [-0.17, 0.56, 0.32] }
    }
    case 'hew':
      return {
        stoop: 0.22,
        crouch: 0,
        gaze: 0,
        right: [0.06, 0.5 + 0.28 * swing, 0.22 - 0.06 * swing],
        left: [0.0, 0.46 + 0.22 * swing, 0.16],
      }
    default:
      return { stoop: 0, crouch: 0, gaze: aim > 0.8 ? 0.3 : 0, right: cr, left: cl }
  }
}
export type Mounted = Record<keyof ReturnType<typeof cavalry>, Part>
type Mount = Pick<Mounted, 'neck' | 'tail' | 'haunch' | 'fore' | 'horse' | 'leg' | 'hoof'>
type Gait = 'walk' | 'trot' | 'canter'
export const cadence = { walk: 5.49, trot: 5.2, canter: 4.12 }
// A four-beat walk, diagonal trot and three-beat canter. During stance a
// hoof travels back by the exact distance that the body travels forwards.
// During swing it lifts, rolls off the toe, and extends for the next step.
export function gait(h: Mount, land: Land, t: number, phase: number, stride: number, gait: Gait) {
  const fast = gait === 'canter'
  h.horse.emit()
  h.neck.emit(
    0,
    0.79,
    0.3,
    (fast ? 0.082 : 0.048) * Math.cos(phase * (fast ? 1 : 2)) * stride + 0.031 * Math.sin(t * 1.35),
    0.075 * Math.sin(t * 1.91)
  )
  h.tail.emit(
    0,
    0.86,
    -0.55,
    0.09 + 0.093 * Math.sin(phase) + (fast ? 0.24 : 0.04) * stride,
    0,
    0.19 * Math.cos(t * 2.7)
  )
  const stance = fast ? 0.375 : gait === 'walk' ? 0.57 : 0.455,
    tau = Math.PI * 2,
    reach = ((stance * tau) / cadence[gait]) * 0.5,
    m = base.matrix.elements
  for (const s of [-1, 1])
    for (const end of [-1, 1]) {
      const hind = end < 0
      const delay = fast
        ? hind
          ? s < 0
            ? 0
            : 0.21
          : s < 0
            ? 0.21
            : 0.44
        : (s > 0 ? 0.5 : 0) + (hind ? 0 : gait === 'walk' ? 0.25 : 0.5)
      const p = (phase / tau - delay + 1) % 1,
        swing = Math.max(0, (p - stance) / (1 - stance))
      const z = reach * stride * (p < stance ? 1 - (2 * p) / stance : -Math.cos(Math.PI * swing))
      const lift = (fast ? 0.191 : gait === 'walk' ? 0.104 : 0.143) * Math.sin(Math.PI * swing) * stride
      const footAngle = 0.54 * Math.sin(tau * swing) * stride
      const x = 0.153 * s,
        rootZ = end * 0.341 + z * 0.213,
        footZ = end * 0.366 + z
      // Include the axle's slope, the rider's rise and the local cross-slope.
      const wx = m[12] + x * m[0] + footZ * m[8],
        wz = m[14] + x * m[2] + footZ * m[10]
      const ground = clamp((land.walk(wx, wz) - m[13] - x * m[1] - footZ * m[9]) / m[5], -0.125, 0.136)
      const footY = ground + 0.115 + lift + 0.082 * Math.max(0, Math.sin(footAngle))
      const dz = footZ - rootZ,
        dy = 0.62 - footY,
        d = Math.hypot(dy, dz)
      // The carpus folds towards the shoulder, the hock towards the tail.
      // A little motion at the scapula accommodates a long canter stride.
      const up = 0.301,
        lo = 0.229,
        t = clamp((d * d + up * up - lo * lo) / (2 * d * d), 0.42, 0.78)
      const fold = (end * Math.sqrt(Math.max(0.00048, up * up - d * d * t * t))) / d
      const jointY = 0.62 - dy * t + dz * fold,
        jointZ = rootZ + dz * t + dy * fold
      const upper = hind ? h.haunch : h.fore
      upper.joint(x, 0.62, rootZ, x, jointY, jointZ, up)
      h.leg.joint(x, jointY, jointZ, x, footY, footZ, lo)
      h.hoof.emit(x, footY, footZ, footAngle)
    }
}

/** Children of the right age for a wooden sword, that is without a beard. */
export const beardless = [3, 2, 7, 8, 9, 1]
export interface Spot {
  kind: 'steward' | 'bench' | 'gossip' | 'trader' | 'abbey' | 'play'
  owner: number
  at: Point
  yaw: number
  look: [number, number]
}
/** The places where people without an errand spend their day. */
export function settle(state: State) {
  const spots: Spot[] = []
  for (const [side, town] of state.towns.entries()) {
    let castle = false,
      play = 0
    town.buildings.forEach((b, i) => {
      if (!b || !built(b)) return
      const face = b.bearing ?? side * Math.PI,
        owner = side * 1000 + i
      const add = (kind: Spot['kind'], u: number, v: number, turn = 0, look: Spot['look'] = [0, 0]) =>
        spots.push({ kind, owner, at: project(b.at, face, u, v), yaw: face + turn, look })
      if (b.kind === 'castle' && !castle) {
        castle = true
        add('steward', 2.63, 5.42)
      }
      if (b.kind === 'house') {
        add('bench', 0.71, 1.41)
        if (i % 2) add('gossip', -0.9, 2.62, 0.4, [i * 10 + 4, i * 10 + 7])
        if (play++ % 2 === 0) add('play', 2.75, 0.2, 1.57, [1, 0])
      }
      if (b.kind === 'gable' && i % 5 === 0) add('play', 0, 3.1, 0, [i % 2, 0])
      if (b.kind === 'market') add('trader', 2.35, 1.2, 1.1, [i * 10 + 9, i * 10 + 8])
      if (b.kind === 'church') add('abbey', -1.2, 3.3, 0.2, [i * 10 + 5, i * 10 + 4])
    })
  }
  return spots
}
