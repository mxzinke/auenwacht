import * as T from 'three'
import {
  type State,
  type Point,
  type Building,
  type Squad,
  between,
  clamp,
  length,
  along,
  segment,
  dist,
  mix,
  built,
  radius,
  homes,
  mirror,
  valour,
  engine,
  type Troop,
} from '../state'
import { Kit } from './kit'
import { actorLayer, mirrorLayer, sunLayer } from './visibility'
import type { Aperture } from './stands'
import { furrow } from '../realm'
import { entrance } from './gable'
import { project } from './streets'
import { Land } from './land'
import { Dark, Metal, Wood, Gold, Oak, Straw, Stone, Cream, banner } from './palette'
import { Skin } from './materials'
import { tau } from './random'
import { caravan, wheelRadius } from './caravan'
import { cavalry, LANCE_GRIP } from './cavalry'
import { wheel } from './details'
import { fieldkit, rodLength } from './equipment'
import { Fauna } from './fauna'
import {
  arm,
  fist,
  sleeve,
  thigh,
  gaiter,
  shoe,
  garment,
  visage,
  distantVillager,
  hauberk,
  pike,
  shield,
  longbow,
  hipHeight,
  neckHeight,
  shoulderHeight,
  strideLength,
  humerus,
  radiusBone,
  type Role,
  type Hat,
  type Garb,
  liveries,
  uniform,
} from './figures'
import { heralds, liveryOf } from './liveries'
import * as W from './weapons'
import { Fumes } from './fumes'
import { tourneySword } from './fair'
import { bend, bounce, gesture as pose, Group, personKey, Roster, type Mime } from '../folk/roster'
import { bench, dog, halo, lamp, outfits } from '../folk/props'
import { smooth } from './random'
import type { Pilgrims, Wagon } from '../realm'

const iron = 0xa7adb2
type V3 = [number, number, number]
/** Targets for the right and the left hand; null leaves a hand swinging. */
type Hands = [V3 | null, V3 | null]
type Wield = (
  strike: number,
  breathing: number,
  advance: number,
  lean: number,
  drop: number,
  far: boolean
) => Hands | undefined
type Tool = 'axe' | 'pick' | 'hammer' | 'sickle' | 'staff' | 'rod' | 'plan' | 'measure'
const turn = new T.Euler(),
  spot = new T.Vector3()
const axis = (rx: number, ry: number, rz: number, x: number, y: number, z: number) =>
  spot.set(x, y, z).applyEuler(turn.set(rx, ry, rz))
const lerp3 = (a: V3, b: V3, k: number): V3 => [mix(a[0], b[0], k), mix(a[1], b[1], k), mix(a[2], b[2], k)]
const into = (since: number, a: number, b: number, w = 5) =>
  smooth(clamp((since - a) / w)) * (1 - smooth(clamp((since - b) / w)))
/** Height of the pitch kettle over the castle gate. */
const CASTLE_GATE = 2.6
/** Ticks a missile is in the air. */
const flight = (arm: string) => (arm === 'arrow' ? 6 : arm === 'bolt' ? 4 : arm === 'ball' ? 5 : 1)
const off = new T.Object3D(),
  base = new T.Object3D(),
  matrix = new T.Matrix4()

/** Articulated parts are re-used, one instanced draw per distinct part. */
const down = new T.Vector3(0, -1, 0),
  bone = new T.Vector3()
export class Cast extends T.Group {
  view?: T.Frustum
  sunlight?: T.Frustum
  mirror?: T.Frustum
}
const bounds = new T.Sphere()
export class Part {
  readonly mesh: T.InstancedMesh
  private readonly copies: T.InstancedMesh[] = []
  private readonly casts: boolean
  private sunlight?: T.InstancedMesh
  private reflected?: T.InstancedMesh
  constructor(
    private parent: Cast,
    private geometry: T.BufferGeometry,
    private material: T.Material,
    capacity = 40
  ) {
    this.casts = material instanceof T.MeshLambertMaterial
    if (!geometry.boundingSphere) geometry.computeBoundingSphere()
    this.mesh = this.batch(actorLayer, capacity)
  }
  private batch(layer: number, capacity = 8) {
    const m = new T.InstancedMesh(this.geometry, this.material, capacity)
    m.instanceMatrix.setUsage(T.DynamicDrawUsage)
    m.count = 0
    m.frustumCulled = false
    m.layers.set(layer)
    m.receiveShadow = layer !== sunLayer
    m.castShadow = layer === sunLayer
    this.parent.add(m)
    this.copies.push(m)
    return m
  }
  reset() {
    for (const m of this.copies) m.count = 0
  }
  finish() {
    for (const m of this.copies) {
      m.visible = m.count > 0
      if (!m.visible) continue
      const a = m.instanceMatrix
      a.clearUpdateRanges()
      a.addUpdateRange(0, m.count * 16)
      a.needsUpdate = true
    }
  }
  private insert(m: T.InstancedMesh) {
    if (m.count === m.instanceMatrix.count) {
      const array = new Float32Array(m.count * 32)
      array.set(m.instanceMatrix.array)
      m.dispose()
      m.instanceMatrix = new T.InstancedBufferAttribute(array, 16).setUsage(T.DynamicDrawUsage)
    }
    m.setMatrixAt(m.count++, matrix)
  }
  private put() {
    off.updateMatrix()
    matrix.multiplyMatrices(base.matrix, off.matrix)
    bounds.copy(this.geometry.boundingSphere!).applyMatrix4(matrix)
    const { view, sunlight, mirror } = this.parent
    if (!view || view.intersectsSphere(bounds)) this.insert(this.mesh)
    if (this.casts && sunlight?.intersectsSphere(bounds)) this.insert((this.sunlight ??= this.batch(sunLayer)))
    if (mirror?.intersectsSphere(bounds)) this.insert((this.reflected ??= this.batch(mirrorLayer)))
  }
  emit(x = 0, y = 0, z = 0, rx = 0, ry = 0, rz = 0, s = 1, sy = s, sz = s) {
    off.position.set(x, y, z)
    off.rotation.set(rx, ry, rz)
    off.scale.set(s, sy, sz)
    this.put()
  }
  joint(x: number, y: number, z: number, endX: number, endY: number, endZ: number, length: number) {
    off.position.set(x, y, z)
    const v = bone.set(endX - x, endY - y, endZ - z)
    const d = v.length()
    if (d < 1e-5) return
    off.scale.set(1, d / length, 1)
    off.quaternion.setFromUnitVectors(down, v.multiplyScalar(1 / d))
    this.put()
  }
}
interface Wardrobe {
  role: Role
  body: Part
  heads: Part[]
  distant?: Part
  skirt?: Part
  /** Mail sleeves and gauntlets rather than a shirt and bare hands. */
  armoured?: boolean
}
type Make = (k: Kit, max?: number) => Part
function tailor(make: Make, role: Role, c: number, n: number, herald?: number) {
  const k = new Kit(),
    heads: Part[] = []
  const skirt = new Kit()
  garment(k, role, c, n, skirt, herald)
  const capacity = role === 'guard' ? 40 : role === 'citizen' ? 18 : 1
  const headCount = role === 'guard' ? 3 : 1
  for (let i = 0; i < headCount; i++) {
    const head = new Kit()
    visage(head, role, c, n + i)
    heads.push(make(head, Math.ceil(capacity / headCount)))
  }
  return {
    body: make(k, capacity),
    skirt: skirt.empty ? undefined : make(skirt, capacity),
    heads,
    role,
    distant: role === 'citizen' ? make(distantVillager(c, n), 20) : undefined,
  }
}

export function frame(x: number, y: number, z: number, yaw: number, s = 1, tilt = 0) {
  base.position.set(x, y, z)
  base.rotation.set(tilt, yaw, 0, 'YXZ')
  base.scale.setScalar(s)
  base.updateMatrix()
}

function staff() {
  const k = new Kit()
  k.cylinder(0, -0.485, 0, 0.017, 0.021, 1.142, Wood, 7, Skin.Wood)
  k.blob(0, 0.66, 0, 0.036, 0.038, 0.036, Oak)
  k.cylinder(0, 0.59, 0, 0.024, 0.021, 0.027, Gold, 7)
  k.cylinder(0, -0.49, 0, 0.02, 0.021, 0.074, Metal, 6)
  return k
}
function ram() {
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
function roller() {
  const m = new Kit()
  m.at(0, 0, 0, Math.PI / 2, () => wheel(m, 0, 0, 0, 0.24, 6))
  return m
}
function cargo(kind: number) {
  const k = new Kit()
  const leather = 0x66371f,
    twine = 0xd4a265
  if (kind !== 4 && kind !== 6)
    for (const d of [-1, 1]) {
      k.tube([d * 0.096, 0.536, 0.057], [d * 0.091, 0.718, 0.061], 0.013, 0.014, leather)
      k.tube([d * 0.091, 0.718, 0.061], [d * 0.089, 0.753, -0.016], 0.014, 0.014, leather)
      k.tube([d * 0.089, 0.753, -0.016], [d * 0.116, 0.691, -0.15], 0.014, 0.013, leather)
      k.tube([d * 0.091, 0.576, 0.06], [d * 0.09, 0.597, 0.06], 0.018, 0.017, Gold)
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
      k.box(0.153 * d, 0.535, -0.195, 0.021, 0.185, 0.236, Oak, Skin.Wood)
      k.box(d * 0.106, 0.534, -0.318, 0.023, 0.213, 0.023, Wood, Skin.Wood)
    }
    for (let i = 0; i < 3; i++) k.box(0, 0.466 + i * 0.07, -0.307, 0.303, 0.063, 0.021, Oak, Skin.Wood)
    k.box(0, 0.443, -0.184, 0.321, 0.023, 0.244, Wood, Skin.Board)
    for (let i = 0; i < 4; i++)
      k.blob(
        Math.sin(4.2 * i) * 0.082,
        0.628 + 0.027 * Math.cos(i),
        -0.178 - 0.041 * Math.sin(i),
        0.068,
        0.059,
        0.069,
        kind === 5 ? iron : Stone,
        0.64,
        0.117,
        Skin.Rock
      )
  } else if (kind === 2) {
    for (let i = 0; i < 21; i++) {
      const x = Math.sin(6.7 * i) * 0.107,
        z = -0.153 - 0.061 * Math.cos(i * 3.4)
      const end: [number, number, number] = [x * 1.234, 0.819 + 0.077 * Math.cos(i * 2.7), z - 0.04]
      k.tube([x * 0.81, 0.416, z], end, 0.006, 0.003, Straw, Skin.Plain, 4)
      k.blob(...end, 0.016, 0.047, 0.016, i % 3 ? Straw : Gold)
    }
    for (const h of [0.504, 0.675]) k.cylinder(0, h, -0.175, 0.118, 0.123, 0.032, leather, 12)
  } else if (kind === 4 || kind === 6) {
    // The flat wicker basket fits both palms. Long scoring marks catch
    // the light on the loaves, separate from the woven rim.
    for (let j = 0; j < 4; j++)
      for (let i = 0; i < 14; i++) {
        const p = (n: number): [number, number, number] => {
          const a = (n * tau) / 14
          return [Math.sin(a) * (0.157 + j * 0.011), 0.462 + 0.029 * j, 0.229 + Math.cos(a) * (0.103 + j * 0.007)]
        }
        k.tube(p(i), p(i + 1), 0.015, 0.015, (i + j) % 2 ? Oak : 0xa46531, Skin.Plain, 5, false)
        if (j === 0) k.tube(p(i), [p(i)[0] * 1.2, 0.557, p(i)[2]], 0.006, 0.007, twine, Skin.Plain, 5, false)
      }
    k.box(0, 0.466, 0.229, 0.264, 0.021, 0.149, Wood, Skin.Board)
    if (kind === 6) {
      for (let i = 0; i < 6; i++) {
        const x = 0.085 * Math.sin(i * 2.6),
          z = 0.229 + 0.052 * Math.cos(i * 1.9),
          c = i % 2 ? 0xaab8bd : 0x8fa2a8
        k.blob(x, 0.544 + i * 0.006, z, 0.098, 0.027, 0.037, c, 0.7, 0.03, Skin.Plain, true)
        k.tri([x + 0.085, 0.548, z], [x + 0.152, 0.571, z + 0.034], [x + 0.152, 0.571, z - 0.034], 0x7b8d93)
      }
      return k
    }
    for (const d of [-1, 1]) {
      k.blob(0.076 * d, 0.548, 0.224, 0.081, 0.063, 0.108, 0xe49948, 0.81, 0.01, Skin.Plain, true)
      for (let i = 0; i < 3; i++)
        k.tube(
          [0.076 * d - 0.046, 0.594, 0.181 + i * 0.037],
          [0.076 * d + 0.042, 0.595, 0.198 + i * 0.037],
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
const freight: Partial<Record<Building['kind'], number>> = {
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
}
/** What the crafts of 0.4 work with: the mason's mallet, the charcoal
 * burner's axe, the smelter's poker. */
const labour: Partial<Record<Building['kind'], Tool>> = {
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

/** A delivery is accounted for at the store's centre. Visually the
 * carriers change direction at its threshold, never halfway through a
 * solid wall. Keep the simulation path intact for saves and travel time. */
function doorstep(b: Building): Point[] {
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

type Mounted = Record<keyof ReturnType<typeof cavalry>, Part>
type Mount = Pick<Mounted, 'neck' | 'tail' | 'haunch' | 'fore' | 'horse' | 'leg' | 'hoof'>
type Gait = 'walk' | 'trot' | 'canter'
const cadence = { walk: 5.49, trot: 5.2, canter: 4.12 }
// A four-beat walk, diagonal trot and three-beat canter. During stance a
// hoof travels back by the exact distance that the body travels forwards.
// During swing it lifts, rolls off the toe, and extends for the next step.
function gait(h: Mount, land: Land, t: number, phase: number, stride: number, gait: Gait) {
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
const beardless = [3, 2, 7, 8, 9, 1]
interface Spot {
  kind: 'steward' | 'bench' | 'gossip' | 'trader' | 'abbey' | 'play'
  owner: number
  at: Point
  yaw: number
  look: [number, number]
}
/** The places where people without an errand spend their day. */
function settle(state: State) {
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

export class People {
  group = new Cast()
  readonly colours = new T.Group()
  private parts: Part[] = []
  private bodies: Wardrobe[]
  private kit: Record<
    'thigh' | 'boot' | 'shoe' | 'bow' | 'ram' | 'roller' | 'mail' | 'arrow' | 'spark' | 'distantArm' | 'distantLeg',
    Part
  >
  private guards: Wardrobe[]
  private pikes: Part[]
  private limbs: { sleeve: Part; arm: Part; fist: Part }[]
  private readonly eye = new T.Vector3()
  private range = 90
  private finery = 31
  private obscured: { mark: T.InstancedMesh; part: Part }[] = []
  private form: T.BufferGeometry
  private inks: T.MeshBasicMaterial[]
  private readonly fauna: Fauna
  /** Everyone in view, because beasts shy away from people. */
  private readonly crowd: number[] = []
  private shields: Part[]
  private loads: Part[]
  private shadow: Part
  private readonly shade: T.MeshBasicMaterial
  private readonly poses = new Map<
    number,
    { at: Point; yaw: number; walk: number; couch: number; men: number; routed: boolean }
  >()
  private readonly mounts: Mounted[] = []
  private gear: Record<keyof ReturnType<typeof fieldkit>, Part>
  private readonly carriages = new Map<number, { at: Point; yaw: number; distance: number }>()
  private ceremony?: { pair: Wardrobe[]; knights: Wardrobe[]; sword: Part; rose: Part }
  private hitch?: Record<keyof ReturnType<typeof caravan>, Part>
  private pilgrims?: { folk: Wardrobe[]; staff: Part }
  private party?: { at: Point; yaw: number; id: number }
  private wander: { path: Point[]; distance: number; speed: number; offset: number }[] = []
  private lastPaths = ''
  private steps: Point[][][] = []
  readonly roster = new Roster()
  /** Seconds on the painter's clock. It also runs while the game is paused. */
  clock = 0
  night = 0
  cheering = 0
  hovered = 0
  speaker = 0
  frameNo = 0
  private span = 0
  private pulse = 0
  private lastTick = 0
  // What the next figure is about to be. Cleared again by every draw.
  private who = 0
  private small = false
  private seated = false
  private lit = false
  private mime?: Mime
  private elders: Wardrobe[]
  private vogt: Wardrobe
  private props: { bench: Part; lamp: Part; dog: Part; tail: Part; paw: Part }
  private halo: Part
  private glow: ReturnType<typeof halo>
  private marks: T.Mesh[]
  private spots: Spot[] = []
  private asleep = new Uint8Array(32)
  private make: Make
  private readonly outfits = new Map<string, Wardrobe>()
  private readonly dyed = new Map<string, Part>()
  readonly fumes: Fumes
  private war: Record<string, Part>
  private herald = 0
  private readonly seen = new Map<string, number>()
  private readonly pours = new Map<string, number>()
  private chips: { x: number; y: number; z: number; vx: number; vy: number; vz: number; born: number }[] = []
  private masters: Wardrobe[] = []
  private wield?: Wield
  private crouch = 0
  private stoop = 0
  private fall = 0
  private crest?: Part
  private fallen: { at: Point; yaw: number; born: number; u: Squad; l: number; n: number }[] = []
  private dropped: { at: Point; yaw: number; born: number; l: number }[] = []
  private camps = new Map<
    string,
    {
      fires: Point[]
      tents: { at: Point; yaw: number }[]
      carts: { at: Point; yaw: number }[]
      heart: Point
      yaw: number
    }
  >()

  constructor(
    private land: Land,
    mat: T.Material,
    plume: T.Texture,
    private envoyTicks: number
  ) {
    const make = (k: Kit, max?: number) => {
      const part = new Part(this.group, k.geometry(), mat, max)
      this.parts.push(part)
      return part
    }
    this.make = make
    this.fumes = new Fumes(plume)
    this.group.add(this.fumes)
    this.shade = new T.MeshBasicMaterial({
      map: plume,
      color: 0x171418,
      transparent: true,
      opacity: 0.47,
      depthWrite: false,
    })
    this.shadow = new Part(this.group, new T.PlaneGeometry(1, 1).rotateX(-Math.PI * 0.5), this.shade, 246)
    this.parts.push(this.shadow)
    this.gear = Object.fromEntries(
      Object.entries(fieldkit()).map(([k, part]) => [k, make(part, 250)])
    ) as typeof this.gear
    this.bodies = liveries.map((c, i) => tailor(make, 'citizen', c, i))
    this.elders = [tailor(make, 'citizen', 0x6b5a4a, 104), tailor(make, 'citizen', 0x4c4560, 105)]
    this.vogt = tailor(make, 'citizen', 0x5a2a5c, 108)
    const [body, tail, paw] = dog()
    this.props = {
      bench: make(bench(), 24),
      lamp: make(lamp(), 16),
      dog: make(body, 4),
      tail: make(tail, 4),
      paw: make(paw, 16),
    }
    const glow = halo(plume)
    this.halo = new Part(this.group, glow.disc, glow.paint, 16)
    this.parts.push(this.halo)
    this.marks = [0, 1].map(() => {
      const m = new T.Mesh(glow.ring, glow.gold)
      m.layers.set(actorLayer)
      m.visible = false
      this.group.add(m)
      return m
    })
    this.glow = glow
    if (land.march) {
      const rose = new Kit()
      rose.tri([-0.048, 0, 0.01], [0.057, -0.039, 0.02], [0, 0.076, 0], 0xf76f75)
      rose.tri([-0.012, 0.067, 0], [0.073, 0.022, 0.051], [0.038, 0.009, 0], 0xffcac1)
      this.ceremony = {
        pair: [tailor(make, 'bride', 0xffedd0, 3), tailor(make, 'groom', 0x1d4b77, 0)],
        knights: [tailor(make, 'champion', 0x703778, 0), tailor(make, 'champion', 0xc17b20, 2)],
        sword: make(tourneySword(), 2),
        rose: make(rose, 56),
      }
      this.pilgrims = {
        folk: [0, 1, 2].map(n => tailor(make, 'pilgrim', [0x815439, 0x446982, 0x6a764a][n], n * 2)),
        staff: make(staff(), 3),
      }
      this.hitch = Object.fromEntries(
        Object.entries(caravan()).map(([k, part]) => [k, make(part, 12)])
      ) as NonNullable<typeof this.hitch>
    }
    this.guards = [0, 1].map(s => tailor(make, 'guard', banner(s), s * 3))
    this.pikes = [0, 1].map(s => make(pike(s)))
    this.limbs = [false, true].map(type => ({
      sleeve: make(sleeve(type), 128),
      arm: make(arm(type), 128),
      fist: make(fist(type), 128),
    }))
    // Share each company's poses with a flat heraldic silhouette. The
    // reversed depth test only colours soldiers *behind* the landscape.
    // Draw this before people so it never shows through another soldier.
    this.group.add(this.colours)
    const shape = new Kit()
    shape.cylinder(0, 0.348, 0, 0.129, 0.135, 0.355, Cream, 8)
    shape.blob(0, 0.87, 0, 0.093, 0.119, 0.1, Cream)
    for (const s of [-1, 1]) {
      shape.cylinder(s * 0.061, 0.05, 0, 0.046, 0.054, 0.336, Cream, 7)
      shape.cylinder(s * 0.151, 0.419, 0, 0.038, 0.049, 0.297, Cream, 7)
    }
    this.form = shape.geometry()
    this.inks = [0x65ceff, 0xff7357].map(
      color =>
        new T.MeshBasicMaterial({
          color,
          transparent: true,
          opacity: 0.54,
          fog: false,
          depthWrite: false,
          depthFunc: T.GreaterDepth,
        })
    )
    this.guards.forEach((w, side) => this.ink(w.body, side))
    this.shields = [0, 1].map(s => make(shield(s), 42))
    this.loads = [0, 1, 2, 3, 4, 5, 6].map(i => make(cargo(i), 75))
    const arrow = new Kit()
    arrow.box(0, 0, 0, 0.028, 0.028, 0.776, Dark)
    arrow.box(0, 0, -0.334, 0.071, 0.036, 0.107, Cream)
    this.fauna = new Fauna(land, this.group, this.parts, mat, this.shadow)
    const spark = new Kit()
    spark.blob(0, 0, 0, 0.03, 0.063, 0.038, 0xffce61)
    const longArm = new Kit(),
      longLeg = new Kit()
    longArm.cylinder(0, -0.337, 0, 0.034, 0.054, 0.352, 0xeccba1, 6)
    longLeg.cylinder(0, -0.461, 0, 0.036, 0.048, 0.464, Dark, 6)
    longLeg.blob(0, -0.425, 0.013, 0.047, 0.03, 0.076, Wood)
    this.kit = {
      thigh: make(thigh(), 192),
      boot: make(gaiter(), 192),
      shoe: make(shoe(), 192),
      distantArm: make(longArm, 144),
      distantLeg: make(longLeg, 144),
      bow: make(longbow()),
      ram: make(ram(), 20),
      roller: make(roller(), 16),
      mail: make(hauberk()),
      arrow: make(arrow),
      spark: make(spark, 180),
    }
    const { kettle, bracket } = W.cauldron()
    const { cart, wheel: rim, block } = W.barrow()
    const goods = W.goods()
    const marks = W.badges()
    const chip = new Kit()
    chip.box(0, 0, 0, 0.05, 0.03, 0.04, 0x8a7a66)
    this.war = {
      sword: make(W.sword(), 24),
      buckler: make(W.buckler(), 24),
      crossbow: make(W.crossbow(), 24),
      cord: make(W.cord(), 48),
      bolt: make(W.bolt(), 16),
      ball: make(W.ball(), 8),
      truck: make(W.truck(), 16),
      rammer: make(W.rammer(), 4),
      linstock: make(W.linstock(), 4),
      kettle: make(kettle, 4),
      bracket: make(bracket, 4),
      fire: make(W.campfire(), 4),
      log: make(W.log(), 24),
      pour: make(W.pour(), 4),
      chip: make(chip, 64),
      cart: make(cart, 8),
      block: make(block, 8),
      rim: make(rim, 16),
      pace: make(marks.pace, 8),
      blade: make(marks.blade, 8),
      wall: make(marks.wall, 8),
      ...Object.fromEntries(Object.entries(goods).map(([k, g]) => [k, make(g, 24)])),
    }
  }
  /** A heraldic silhouette that shows the company behind houses and hills. */
  private ink(part: Part, side: number) {
    const mark = new T.InstancedMesh(this.form, this.inks[side ? 1 : 0], part.mesh.instanceMatrix.count)
    mark.instanceMatrix = part.mesh.instanceMatrix
    mark.frustumCulled = false
    mark.layers.set(2)
    this.colours.add(mark)
    this.obscured.push({ mark, part })
  }
  /** Things in a lord's colours, made the first time they are needed. */
  private dye(key: string, kit: () => Kit, max = 16) {
    let part = this.dyed.get(key)
    if (!part) this.dyed.set(key, (part = this.make(kit(), max)))
    return part
  }
  /** The clothes of a company, by its kind and its lord. */
  private outfit(kind: Troop, l: number): Wardrobe {
    const plain = kind === 'spear' || kind === 'bow' || kind === 'ram' || kind === 'rider'
    if (plain && l < 2) return this.guards[l]
    const key = kind + ':' + l
    let w = this.outfits.get(key)
    if (w) return w
    const h = heralds[l],
      n = l * 3
    const garb: Garb | 'guard' = plain
      ? h.ragged
        ? 'robber'
        : 'guard'
      : kind === 'sword'
        ? 'sword'
        : kind === 'halberd'
          ? 'quilt'
          : kind === 'crossbow'
            ? 'jack'
            : 'gunner'
    const hats: (Hat | undefined)[] =
      garb === 'robber'
        ? ['pot', undefined, 'hood']
        : garb === 'guard'
          ? h.iron
            ? ['bascinet', 'kettle']
            : [undefined, undefined, undefined]
          : garb === 'sword'
            ? h.iron
              ? ['bascinet', 'bascinet']
              : ['kettle', 'bascinet']
            : garb === 'quilt'
              ? ['kettle', 'coif']
              : garb === 'jack'
                ? ['hood', 'kettle']
                : ['hood', undefined]
    const k = new Kit()
    if (garb === 'guard') garment(k, 'guard', h.coat, n, k, l)
    else uniform(k, garb, l, n)
    const civil = garb === 'robber' || garb === 'gunner'
    w = {
      role: 'guard',
      body: this.make(k, 40),
      armoured: !civil && garb !== 'jack',
      heads: hats.map((hat, i) => {
        const head = new Kit()
        visage(head, civil && !hat ? 'citizen' : 'guard', h.coat, civil ? n + i * 2 : n + i, hat)
        return this.make(head, 16)
      }),
    }
    this.ink(w.body, l > 0 ? 1 : 0)
    this.outfits.set(key, w)
    return w
  }
  // Solve the elbow from the shoulder and the actual grip. The preferred
  // bend points out and back, then gets projected perpendicular to the arm.
  // This keeps a hand on its shaft or basket even halfway through a blow.
  private armouredLimb(armoured: boolean, d: number, x: number, y: number, z: number) {
    const kit = this.limbs[armoured ? 1 : 0]
    const sx = d * 0.139,
      sy = shoulderHeight,
      sz = 0
    const dx = x - sx,
      dy = y - sy,
      dz = z - sz
    const length = Math.max(0.001, Math.hypot(dx, dy, dz))
    const elbow = 0.5 * (1 + (humerus * humerus - radiusBone * radiusBone) / (length * length))
    const height = Math.sqrt(Math.max(0, humerus * humerus - length * length * elbow * elbow))
    const dot = (dx * d * 0.66 - dy * 0.48 - dz * 0.94) / (length * length)
    const vx = d * 0.66 - dx * dot,
      vy = -0.48 - dy * dot,
      vz = -0.94 - dz * dot
    const h = height / Math.max(0.00001, Math.hypot(vx, vy, vz))
    const ax = sx + dx * elbow + vx * h,
      ay = sy + dy * elbow + vy * h,
      az = sz + dz * elbow + vz * h
    kit.sleeve.joint(sx, sy, sz, ax, ay, az, humerus)
    kit.arm.joint(ax, ay, az, x, y, z, radiusBone)
    kit.fist.emit(x, y, z, -0.11, -d * 0.53)
  }
  private plant(d: number, stride: number, lift: number, drop: number, slant: number, dress: boolean, pitch: number) {
    const x = d * 0.061
    const z = d * stride
    const vertical = 0.047 + lift + drop + slant - hipHeight
    const length = Math.hypot(vertical, z)
    const bend = Math.sqrt(Math.max(0, strideLength ** 2 - length * length * 0.25))
    // The knee is in front of the hip–ankle line. Lift the heel before
    // take-off, lead with the toes through the swing and land on the heel.
    const kneeY = hipHeight + vertical * 0.5 + (z * bend) / length
    const kneeZ = z * 0.5 - (vertical * bend) / length
    if (!dress) this.kit.thigh.joint(x, hipHeight, 0, x, kneeY, kneeZ, strideLength)
    if (!dress) this.kit.boot.joint(x, kneeY, kneeZ, x, hipHeight + vertical, z, 0.199)
    this.kit.shoe.emit(x, hipHeight + vertical, z, -z * lift * 21 + pitch, d * 0.117)
  }
  private draw(
    p: Point,
    yaw: number,
    t: number,
    pace: number,
    n: number,
    soldier?: Squad,
    load?: number,
    strike = 0,
    costume?: Wardrobe,
    size = 1,
    gesture = 0,
    tool?: Tool,
    travelled?: number
  ) {
    const { who, small, seated, lit, wield, crouch, stoop, fall, crest } = this
    let mime = this.mime,
      since = 9
    this.who = 0
    this.small = this.seated = this.lit = false
    this.mime = this.wield = this.crest = undefined
    this.crouch = this.stoop = this.fall = 0
    const guest = who ? this.roster.guest(who) : undefined
    if (guest) {
      guest.seen = this.frameNo
      const talking = this.clock < guest.until
      if (guest.busy || seated) {
        guest.x = p[0]
        guest.z = p[1]
        guest.yaw = yaw
      } else guest.remember(p[0], p[1])
      if (talking) {
        if (!guest.busy && !seated) guest.stand(this.eye.x, this.eye.z, this.span)
        mime = guest.mime
        since = this.clock - guest.since
        if (!guest.busy) t = this.clock
        if (tool !== 'staff') tool = undefined
      } else if (guest.busy || seated || guest.hurry(p[0], p[1], yaw, Math.max(this.span, this.pulse))) guest.key = 0
      if (guest.key && !guest.busy && !seated) {
        p = [guest.x, guest.z]
        yaw = guest.yaw
        pace = guest.pace
        travelled = guest.walked
      }
    }
    const y = soldier?.entrance ? this.land.soldierY(soldier) : this.land.walk(...p)
    const distance = (this.eye.x - p[0]) ** 2 + (this.eye.z - p[1]) ** 2 + (this.eye.y - y - 0.53) ** 2
    if (distance > this.range) return
    this.crowd.push(...p)
    const scale = size * (small ? 0.64 : 1) * (soldier ? 1.071 + 0.021 * (n % 3) : 0.923 + 0.029 * (n % 4))
    if (who) this.roster.add(who, p[0], y, p[1], yaw, scale * (seated ? 0.79 : small ? 1.06 : 1), n)
    if (!mime && !soldier && this.clock < this.cheering && !seated && load === undefined && !tool) {
      mime = 'cheer'
      t = this.clock + n * 0.37
    }
    const clothes = costume ?? (soldier ? this.guards[soldier.side] : this.bodies[n % this.bodies.length])
    const tourney = clothes.role === 'champion'
    const guard = clothes.armoured ?? (!!soldier || tourney)
    const breathing = Math.sin(t * 2.9 + n * 1.72)
    const reach = clothes.skirt ? 0.142 : 0.174
    const phase = (travelled === undefined ? t * 9.85 : (travelled * tau) / (4 * reach * scale)) + n * 2.7
    const step = Math.sin(phase),
      lift = Math.cos(phase)
    const stride = reach * pace * (Math.asin(step) * 0.525 + step * 0.175)
    const drop = 1.169 * stride * stride + crouch
    const swing = tool ? Math.max(0, Math.sin(t * 4.8 + n)) ** 0.45 : 0
    const distant = distance > this.finery && !guest && !seated && clothes.distant
    frame(p[0], y + 0.034, p[1], yaw)
    this.shadow.emit(0, 0, 0, 0, 0, 0, 0.607, 0.6, 0.495)
    const hop = mime ? bounce(mime, t) : 0
    frame(p[0], y - drop * scale + hop * scale - (seated ? 0.187 : 0) + fall * 0.06, p[1], yaw, scale, -fall)
    if (lit) {
      this.halo.emit(0, 0.05, 0.32, 0, 0, 0, 3.4, 1, 3.4)
      this.props.lamp.emit(-0.183, 0.4, 0.08)
    }
    if (distant) {
      distant.emit()
      for (const d of [1, -1]) {
        this.kit.distantArm.emit(0.144 * d, shoulderHeight, 0, -0.139 - d * stride * 1.79)
        this.kit.distantLeg.emit(0.063 * d, hipHeight, 0, -d * stride * (clothes.skirt ? 0.78 : 2.25))
      }
      if (load !== undefined) this.loads[load].emit()
      return
    }
    const walking = Math.min(1, pace)
    if (seated)
      for (const d of [1, -1]) {
        this.kit.thigh.joint(0.064 * d, hipHeight, 0, 0.081 * d, hipHeight - 0.013, 0.199, strideLength)
        this.kit.boot.joint(0.081 * d, hipHeight - 0.013, 0.199, 0.085 * d, hipHeight - 0.208, 0.231, 0.199)
        this.kit.shoe.emit(0.085 * d, hipHeight - 0.208, 0.231, 0, d * 0.21)
      }
    else
      for (const d of [1, -1]) {
        const up = 0.069 * walking * Math.max(0, d * lift) ** 1.39
        let slant = 0,
          pitch = 0
        if (!soldier?.entrance && distance < 22 * 22) {
          const x = p[0] + scale * d * (0.061 * Math.cos(yaw) + stride * Math.sin(yaw))
          const z = p[1] + scale * d * (stride * Math.cos(yaw) - 0.061 * Math.sin(yaw))
          const height = this.land.walk(x, z)
          slant = clamp((height - y) / scale, -0.081, 0.086)
          if (distance < 185) {
            const tip = this.land.walk(x + 0.107 * Math.sin(yaw), z + 0.107 * Math.cos(yaw))
            pitch = clamp(Math.atan2(height - tip, 0.107), -0.54, 0.54)
          }
        }
        this.plant(d, stride, up, drop, slant, !!clothes.skirt, pitch)
      }
    // Swing the hem independently of the blouse. Keep the waistband
    // level, let the leading foot draw cloth over its shin and toe.
    if (clothes.skirt && !seated) {
      const step = Math.abs(stride)
      clothes.skirt.emit(0, drop, 0, -0.074 * step, -stride * 1.35, 0, 1, 1 - drop / 0.533, 1 + step * 1.12)
    }
    const settle = mime ? smooth(clamp(since / 0.3)) : 0
    const lean =
      (mime ? bend(mime, since, t) * settle : 0) +
      (load === undefined
        ? strike * 0.124 +
          (tool === 'sickle'
            ? 0.244 + 0.395 * (1 - swing)
            : tool && tool !== 'staff' && tool !== 'rod'
              ? 0.118 * (1 - swing)
              : 0.039 * walking)
        : load === 4 || load === 6 || load >= 12
          ? 0.013
          : 0.119) +
      stoop
    const sway = 0.036 * walking * step + 0.011 * breathing
    const waist = 0.458
    if (load === 12 || load === 13) {
      // The hand cart rolls on the ground, ahead of the leaning body.
      this.war.cart.emit(0, drop, 0, -lean * 0.4)
      if (load === 12) this.war.block.emit(0, drop, 0, -lean * 0.4)
      for (const s of [-1, 1])
        this.war.rim.emit(s * 0.31, 0.2 + drop, 0.62, (travelled ?? t) / 0.2, s < 0 ? Math.PI : 0)
    }
    base.matrix.multiply(matrix.makeTranslation(0, waist, 0))
    base.matrix.multiply(matrix.makeRotationX(lean))
    base.matrix.multiply(matrix.makeRotationZ(sway))
    base.matrix.multiply(matrix.makeTranslation(0, -waist, 0))
    if (soldier?.kind === 'bow') this.gear.quiver.emit()
    if (!soldier && !costume && this.land.season.value === 3) this.gear.hood.emit()
    clothes.body.emit(0, 0, 0, 0, 0, 0, 1, 1 + breathing * 0.0045, 1 + breathing * 0.006)
    const look = 0.146 * Math.sin(t * 0.86 + n * 4.708) + 0.049 * Math.sin(t * 1.24 + n)
    const nod =
        0.041 * breathing - 0.74 * lean + (tool ? 0.126 : 0) + (mime ? 0.055 * Math.sin(t * 7.1) * settle : 0),
      turn = look * (guard ? 0.79 : 1) * (1 - 0.7 * settle),
      tip = -sway * 0.46 + (mime === 'think' ? 0.13 * settle : 0)
    clothes.heads[n % clothes.heads.length].emit(
      0,
      neckHeight + 0.003 * breathing,
      0.005,
      nod,
      turn,
      tip,
      small ? 1.31 : 1
    )
    crest?.emit(0, neckHeight + 0.003 * breathing, 0.005, nod, turn, tip)
    if (load !== undefined && load < 12) this.burden(load).emit()
    // Whoever carries a weapon or a tool talks with the other hand.
    const free = tool || soldier || lit ? -1 : 1
    if (soldier?.mail) this.kit.mail.emit()
    const hands = wield?.(strike, breathing, step * pace, lean, drop, distance > this.finery)
    for (const d of [1, -1]) {
      const advance = step * pace
      let x = d * 0.173,
        y = 0.388 + 0.024 * advance * advance,
        z = 0.041 - d * 0.118 * advance
      const held = hands?.[d === 1 ? 0 : 1]
      if (held) [x, y, z] = held
      else if (hands) {
        // The other hand is free.
      } else if (d === 1) {
        if (tool === 'plan' || tool === 'measure') {
          x = 0.17
          y = tool === 'plan' ? 0.5 + 0.02 * breathing : 0.47
          z = tool === 'plan' ? 0.2 : 0.16
          if (tool === 'plan') this.war.plan.emit(x - 0.05, y + 0.01, z + 0.02, 0.2, 0, 1.4)
          else this.war.rod.emit(x, y + 0.02, z + 0.02, 0.05 + 0.02 * breathing, 0, -0.06)
        } else if (tool === 'staff') {
          x = 0.193
          y = 0.548 + 0.025 * lift
          z = 0.218 - stride * 0.31
          this.pilgrims!.staff.emit(x, y, z, -0.112 + stride * 0.61, 0, 0, 0.91, 1.08, 0.91)
        } else if (tool === 'rod') {
          // Every now and then the angler strikes and lifts the line.
          const bite = Math.max(0, Math.sin(t * 0.46 + n)) ** 24
          const tilt = 1.02 - 0.42 * bite + 0.024 * breathing
          x = 0.118
          y = 0.482 + 0.05 * bite
          z = 0.236
          this.gear.rod.emit(x, y, z, tilt)
          const reach = y + rodLength * Math.cos(tilt)
          this.gear.line.emit(
            x,
            reach,
            z + rodLength * Math.sin(tilt),
            0.03 * breathing,
            0,
            0,
            1,
            reach + 0.38 - 0.35 * bite
          )
        } else if (tool === 'sickle') {
          x = 0.122 + 0.136 * Math.sin(t * 4.8 + n)
          y = 0.363 + 0.114 * swing
          z = 0.188 + 0.086 * swing
          this.gear.sickle.emit(x, y, z, 1.97 - 0.84 * swing, -0.59 + 0.47 * Math.sin(t * 4.8 + n), 0.33)
        } else if (tool) {
          x = 0.175
          y = 0.487 + 0.327 * swing
          z = 0.216 + 0.041 * swing
          this.gear[tool].emit(x, y, z, 1.94 - swing * 2.33)
        } else if (soldier?.kind === 'spear') {
          x = 0.186
          y = 0.563 + 0.051 * strike + 0.012 * breathing
          z = 0.189 + 0.102 * strike - 0.024 * advance
          this.pikeOf(this.herald).emit(
            x,
            y,
            z,
            0.082 + strike * 1.282 + 0.038 * advance + 0.011 * breathing,
            0,
            -0.029
          )
        } else if (soldier?.kind === 'bow') {
          x = 0.131
          y = 0.593 + 0.114 * strike
          z = 0.237 + 0.09 * strike
          this.kit.bow.emit(x, y, z, -0.19 + 0.23 * strike, 0.216, -0.084)
        } else if (tourney) {
          const lunge = clamp((gesture - 0.52) / 0.89)
          x = 0.182
          y = 0.514 + 0.175 * lunge
          z = 0.216 + 0.109 * lunge
          this.ceremony!.sword.emit(x, y, z, 0.28 + lunge * 1.415, 0, 0.096)
        }
      } else if (tool === 'rod') {
        x = 0.052
        y = 0.446
        z = 0.198
      } else if ((soldier?.shield && !soldier.routed) || tourney) {
        x = -0.136
        y = 0.565 + 0.019 * breathing + 0.061 * strike
        z = 0.179 + 0.039 * strike
        this.shieldOf(soldier ? this.herald : n % 2).emit(
          x - 0.004,
          y,
          z + 0.043,
          0.042 + strike * 0.138,
          -0.264 + 0.066 * advance,
          -0.063
        )
      } else if (soldier?.kind === 'bow') {
        x = -0.029
        y = 0.591 + 0.095 * strike
        z = 0.086 + 0.101 * strike
      }
      if (gesture > 0 && !tourney) {
        x = d * (0.191 + 0.081 * Math.sin(gesture))
        z = (costume ? 0.28 : 0.242) * Math.sin(gesture)
        y = 0.717 - 0.274 * Math.cos(gesture * 1.24)
      } else if (load === 4 || load === 6) {
        x = 0.184 * d
        y = 0.471
        z = 0.225
      } else if (load === 12 || load === 13) {
        x = 0.19 * d
        y = 0.44 + drop
        z = 0.07
      } else if (load === 8 || load === 10 || load === 11) {
        if (d === 1) {
          x = 0.16
          y = 0.7
          z = 0.06
        }
      } else if (soldier?.kind === 'ram') {
        x = 0.168 * d
        y = 0.438
        z = 0.187
      }
      if (mime && !hands && !(d !== free && (tool || soldier || tourney)) && !(d < 0 && soldier?.shield)) {
        const h = pose(mime, d, d === free, t)
        x = mix(x, h.x, settle)
        y = mix(y, h.y, settle)
        z = mix(z, h.z, settle)
      }
      this.armouredLimb(guard, d, x, y, z)
    }
  }

  private walk(
    path: Point[],
    d: number,
    t: number,
    n: number,
    back: boolean,
    load?: number,
    scale = 1,
    costume?: Wardrobe
  ) {
    const p = [...along(path, d)] as Point,
      q = along(path, clamp(d + (back ? -0.024 : 0.024)))
    const yaw = Math.atan2(q[0] - p[0], q[1] - p[1])
    const lane = (n % 2 === 0 ? 0.266 : 0.141) * smooth(clamp((Math.min(d, 1 - d) * length(path)) / 0.869))
    p[0] += Math.cos(yaw) * lane
    p[1] -= Math.sin(yaw) * lane
    this.draw(p, yaw, t, scale, n, undefined, load, 0, costume, 1, 0, undefined, (back ? 1 - d : d) * length(path))
  }
  private rider(
    u: Squad,
    p: Point,
    yaw: number,
    t: number,
    rank: number,
    travel: number,
    stride: number,
    couch: number,
    l: number
  ) {
    // Horses have a substantial mesh. Only assemble the colours actually fielded.
    const h = (this.mounts[l] ??= Object.fromEntries(
      Object.entries(cavalry(l)).map(([key, k]) => {
        const part = new Part(
          this.group,
          k.geometry(),
          this.kit.bow.mesh.material as T.Material,
          ['leg', 'hoof', 'haunch', 'fore'].includes(key) ? 144 : 36
        )
        part.mesh.count = 0
        this.parts.push(part)
        return [key, part]
      })
    ) as Mounted)
    const offset = rank * 1.741 + u.id
    const fast = u.formation === 'wedge'
    const phase = travel * (fast ? cadence.canter : cadence.trot) + offset
    const rise = (fast ? 0.029 * Math.sin(phase) : 0.018 * Math.cos(phase * 2)) * stride
    const f = Math.sin(yaw) * 0.48,
      b = Math.cos(yaw) * 0.48
    const rear = this.land.walk(p[0] - f, p[1] - b),
      nose = this.land.walk(p[0] + f, p[1] + b)
    const pitch = clamp(Math.atan2(rear - nose, 0.96), -0.405, 0.405)
    frame(p[0], (nose + rear) * 0.5 + 0.017 + rise, p[1], yaw, 1, pitch)
    this.shadow.emit(0, 0.025 - rise, 0, 0, 0, 0, 1.08, 1, 1.98)
    gait(h, this.land, t + offset, phase, stride, fast ? 'canter' : 'trot')
    const dy = stride * 0.015 * Math.sin(phase)
    h.rider.emit(0, dy)
    if (u.mail) h.mail.emit(0, dy)
    if (u.shield) h.shield.emit(0, dy)
    h.lance.emit(
      LANCE_GRIP[0],
      LANCE_GRIP[1] + dy,
      LANCE_GRIP[2],
      0.16 + couch * 1.37 + 0.034 * Math.cos(phase),
      0,
      couch * 0.12
    )
    // Lean from the hip, leaving boots in stirrups and both hands on
    // their real grips. Transform targets back through the same rotation.
    const lean = 0.035 + couch * 0.294 + stride * 0.033 * Math.sin(phase + 0.2)
    const hip = 1.183 + dy,
      scale = 1.088,
      waist = 0.453
    base.matrix.multiply(matrix.makeTranslation(0, hip, -0.03))
    base.matrix.multiply(matrix.makeRotationX(lean))
    base.matrix.multiply(matrix.makeScale(scale, scale, scale))
    base.matrix.multiply(matrix.makeTranslation(0, -waist, 0))
    const clothes = this.outfit('rider', l)
    clothes.body.emit()
    const turn = (0.097 * Math.sin(t * 0.86 + offset) + 0.081 * (rank === 1 ? -1 : rank === 2 ? 1 : 0)) * (1 - couch)
    clothes.heads[rank % clothes.heads.length].emit(
      0,
      neckHeight,
      0.005,
      -lean * 0.76 + 0.014 * Math.sin(t + rank),
      turn
    )
    if (u.mail) this.kit.mail.emit()
    const grip = (side: number, x: number, y: number, z: number) => {
      const up = y + dy - hip,
        forward = z + 0.03,
        cos = Math.cos(lean),
        sin = Math.sin(lean)
      this.armouredLimb(
        true,
        side,
        x / scale,
        waist + (up * cos + forward * sin) / scale,
        (forward * cos - up * sin) / scale
      )
    }
    grip(1, ...LANCE_GRIP)
    grip(-1, -0.07, 1.2, 0.2)
  }
  private company(u: Squad, t: number, dt: number, s: State) {
    const pose = this.poses.get(u.id) ?? {
      at: u.at,
      yaw: Math.atan2(...u.facing),
      walk: 0,
      couch: 0,
      men: 0,
      routed: false,
    }
    const yaw = Math.atan2(...u.facing)
    const d = dist(u.at, pose.at)
    let walking = u.path.length > 0 && (!u.cooldown || d > 0.06)
    const previous = pose.at
    pose.at = between(pose.at, u.at, u.entrance || d > 3 ? 1 : 1 - Math.exp(-dt * 13.4))
    pose.yaw += Math.atan2(Math.sin(yaw - pose.yaw), Math.cos(yaw - pose.yaw)) * (1 - Math.exp(-dt * 12.7))
    this.poses.set(u.id, pose)
    const since = u.last > 0 ? t * 10 - u.last : 999
    let strike = since < 6.7 ? Math.sin(clamp(since / 6.7) * Math.PI) : 0
    const size = u.kind === 'ram' ? Math.ceil(u.hp / 50) : Math.ceil(u.hp / 40)
    const lift = u.kind === 'ram'
    const gun = u.kind === 'gun'
    const mounted = u.kind === 'rider'
    const l = liveryOf(s, u)
    this.herald = l
    const fight = !!u.target && !walking
    pose.walk += dist(previous, pose.at)
    if (mounted) {
      const thrust = u.last > 0 ? clamp(1 - (t * 10 - u.last - 2) / 6) : 0
      pose.couch += (Math.max(thrust, clamp((u.charge - 210) / 390)) - pose.couch) * (1 - Math.exp(-dt * 12.7))
    }
    // A blow that lands on the company makes the men flinch.
    let flinch = 0
    for (const h of s.strikes) {
      if (h.hit.kind !== 'squad' || h.hit.id !== u.id) continue
      const age = t * 10 - h.at - flight(h.arm)
      if (age > 0 && age < 3) flinch = Math.max(flinch, Math.sin((age / 3) * Math.PI))
    }
    const recoil = gun
      ? since < 2
        ? (since / 2) * 0.34
        : since < 30
          ? 0.34
          : 0.34 * (1 - smooth(clamp((since - 30) / 14)))
      : 0
    const cos = Math.cos(pose.yaw),
      sin = Math.sin(pose.yaw)
    const place = (x: number, z: number): Point => [pose.at[0] + x * cos + z * sin, pose.at[1] + z * cos - x * sin]
    if (lift) {
      frame(pose.at[0], this.land.walk(...pose.at), pose.at[1], pose.yaw)
      this.kit.ram.emit(0, 0, strike * 0.263)
      for (const s of [-1, 1])
        for (const v of [-1, 1])
          this.kit.roller.emit(
            s * 0.505,
            0.24,
            0.594 * v + strike * 0.263,
            (pose.walk + strike * 0.263) / 0.24,
            s < 0 ? Math.PI : 0
          )
      this.shadow.emit(0, 0.061, 0, 0, 0, 0, 1.67, 1, 2.314)
    }
    if (gun) {
      const at = place(0, -recoil)
      const f = place(0, 0.6 - recoil),
        b = place(0, -0.6 - recoil)
      const pitch = clamp(Math.atan2(this.land.walk(...b) - this.land.walk(...f), 1.2), -0.3, 0.3)
      frame(at[0], this.land.walk(...at), at[1], pose.yaw, 1, pitch)
      this.dye('gun' + l, () => W.bombard(l), 4).emit()
      const roll = (pose.walk - recoil) / 0.13
      for (const x of [-1, 1]) for (const z of [-0.42, 0.42]) this.war.truck.emit(x * 0.29, 0.13, z, roll, 0, 0)
      this.shadow.emit(0, 0.04, 0, 0, 0, 0, 0.95, 1, 1.75)
    }
    // Men lost since the last picture fall where they stood.
    const spot = (i: number): Point => {
      const s = i === 0 ? 0 : i === 1 ? -1 : 1
      const x =
        s *
        (mounted
          ? u.formation === 'shield'
            ? 0.738
            : 1.04
          : u.entrance
            ? 0.52
            : lift
              ? 0.847
              : u.formation === 'shield'
                ? 0.376
                : u.formation === 'wedge'
                  ? 0.463
                  : 0.591)
      const z = mounted
        ? s === 0
          ? 0
          : u.formation === 'wedge'
            ? -1.42
            : -0.13
        : u.entrance
          ? i === 0
            ? 0.285
            : -0.16
          : lift
            ? i === 0
              ? -1.27
              : 0.186
            : s === 0
              ? 0
              : u.formation === 'wedge'
                ? -0.747
                : -0.093
      return place(x, z)
    }
    if (pose.men > size && !mounted && !lift && !u.entrance)
      for (let i = size; i < pose.men && this.fallen.length < 24; i++)
        this.fallen.push({
          at: spot(i),
          yaw: pose.yaw,
          born: this.clock,
          u: { ...u, routed: false, last: 0 },
          l,
          n: u.id * 3 + i,
        })
    if (u.routed && !pose.routed && u.shield && !engine(u.kind))
      this.dropped.push({ at: place(0.3, -0.2), yaw: pose.yaw + 0.7, born: this.clock, l })
    pose.men = size
    pose.routed = u.routed
    // A company at its lessons spreads out round the drill ground.
    const b = u.lesson && !walking ? s.towns[u.side].buildings[u.lesson.site] : null
    const drill = b && b.kind === 'drill' && dist(b.at, u.at) < 4.6 ? u.lesson!.school : undefined
    // In the camp of a feud the men sit by the fires.
    const f = s.realm?.feuds.current
    const camp =
      f?.stage === 'gathered' && f.camp && f.attackers.includes(u.id) && !walking ? this.layout(f.camp, l) : null
    for (let i = 0; i < size; i++) {
      let p = spot(i),
        face = pose.yaw,
        pace = walking ? 1 : 0.013,
        blow = strike,
        role = i,
        beat = since
      this.who = personKey(Group.soldier, u.id, i)
      if (mounted) {
        this.roster.add(this.who, p[0], this.land.walk(...p), p[1], pose.yaw, 2.05, u.id * 3 + i)
        this.who = 0
        this.rider(u, p, pose.yaw, t, i, pose.walk, walking ? 1 : 0, pose.couch, l)
        continue
      }
      if (gun) {
        const crew = this.crew(i, since, fight, walking, recoil)
        p = place(crew.x, crew.z)
        face = pose.yaw + crew.turn
        pace = crew.pace
        role = crew.role
      } else if (drill && b) {
        const ring = b.bearing ?? 0
        if (drill === 'pace') {
          const a = ring + t * 0.42 + (i * tau) / 3
          p = [b.at[0] + Math.sin(a) * 1.35, b.at[1] + Math.cos(a) * 1.35]
          face = a + Math.PI / 2
          pace = 1.25
        } else {
          const a = ring + (i * tau) / 3 + 0.5
          p = [b.at[0] + Math.sin(a) * 1.05, b.at[1] + Math.cos(a) * 1.05]
          face = a + Math.PI
          const c = (t * 10 + i * 13) % 22
          blow = drill === 'blade' ? (c < 6.7 ? Math.sin((c / 6.7) * Math.PI) : 0) : 0.45 + 0.25 * Math.sin(t * 1.4)
          if (drill === 'wall') {
            const step = 0.12 * Math.sin(t * 1.4)
            p = [p[0] - Math.sin(a) * step, p[1] - Math.cos(a) * step]
          }
        }
        walking = drill === 'pace'
        if (drill === 'blade') beat = (t * 10 + i * 13) % 22
      } else if (camp && i > 0) {
        const fire = camp.fires[(u.id + i) % camp.fires.length]
        const a = Math.atan2(p[0] - fire[0], p[1] - fire[1])
        p = [fire[0] + Math.sin(a + i * 0.4) * 0.95, fire[1] + Math.cos(a + i * 0.4) * 0.95]
        face = a + i * 0.4 + Math.PI
        const y = this.land.walk(...p)
        frame(p[0], y, p[1], face + Math.PI / 2)
        this.war.log.emit(0, 0, -0.05)
        this.seated = true
        this.mime = Math.sin(t * 0.37 + u.id + i * 2) > 0.3 ? 'talk' : undefined
        pace = 0
      }
      const stoop = (u.routed ? 0.34 : 0) - 0.14 * flinch
      this.stoop = stoop
      this.wield = this.arms(u, l, i, role, beat, fight, walking, stoop)
      this.draw(
        p,
        face,
        t,
        u.routed ? 1.35 : pace,
        u.id * 3 + i,
        u,
        undefined,
        blow,
        this.outfit(u.kind, l),
        1,
        0,
        undefined,
        gun ? undefined : pose.walk
      )
    }
  }
  /** Where each of the three gunners stands and what he does, from the
   * moment of the shot: swab and ram, load the ball, lay the match. */
  private crew(i: number, since: number, fight: boolean, walking: boolean, recoil: number) {
    if (walking || (!fight && since > 120))
      return walking
        ? { x: [0.22, -0.22, 0.6][i], z: i < 2 ? -1.16 : -0.3, turn: 0, pace: 1, role: i < 2 ? 3 : i }
        : { x: [0.58, -0.6, -0.45][i], z: [-0.45, 0.25, -0.8][i] - recoil, turn: 0, pace: 0.013, role: i }
    const into = (a: number, b: number, w = 5) =>
      smooth(clamp((since - a) / w)) * (1 - smooth(clamp((since - b) / w)))
    if (i === 0) return { x: 0.58, z: -0.45 - recoil, turn: 0, pace: 0.013, role: 0 }
    if (i === 1) {
      const k = into(14, 60)
      return {
        x: mix(-0.6, -0.04, k),
        z: mix(0.25 - recoil, 1.48 - recoil, k),
        turn: k > 0.5 ? Math.PI : 0,
        pace: k > 0.02 && k < 0.98 ? 1 : 0.013,
        role: 1,
      }
    }
    const k = into(38, 58)
    return {
      x: mix(-0.45, -0.38, k),
      z: mix(-0.8 - recoil, 0.95 - recoil, k),
      turn: k > 0.5 ? Math.PI - 0.6 : 0,
      pace: k > 0.02 && k < 0.98 ? 1 : 0.013,
      role: 2,
    }
  }
  /** What a man of the company holds, and where his hands go. Runs inside
   * `draw`, in the frame of the leaning body. */
  private arms(
    u: Squad,
    l: number,
    i: number,
    role: number,
    since: number,
    fight: boolean,
    walking: boolean,
    stoop: number
  ): Wield {
    const marks = i === 0 ? valour(u) : 0
    const school = i === 0 ? u.school : undefined
    if (school === 'pace') this.crest = this.war.pace
    const lord = l > 1 && i === 0
    const extras = (far: boolean) => {
      if (lord) this.dye('flag' + l, () => W.flag(l), 12).emit(0.07, 0.3, -0.13, -0.1, 0, -0.08)
      if (far) return
      if (marks && !lord)
        this.dye('pennant' + l + marks, () => W.pennants(l, marks), 8).emit(-0.075, 0.36, -0.13, -0.12, 0, 0.1)
      if (school === 'blade') this.war.blade.emit()
      else if (school === 'wall') this.war.wall.emit()
    }
    const kind = u.kind
    if (kind === 'sword')
      return (strike, breathing, advance, _, __, far) => {
        extras(far)
        return this.fence(l, u.shield && !u.routed, since, fight, strike, breathing, advance)
      }
    if (kind === 'halberd')
      return (_, breathing, advance, __, ___, far) => {
        extras(far)
        return this.poleaxe(l, since, fight, breathing, advance)
      }
    if (kind === 'crossbow') {
      const lower = smooth(clamp((since - 4) / 6)),
        rise = smooth(clamp((since - 12) / 16))
      const bend = walking || since < 4 ? 0 : since < 12 ? lower : since < 30 ? 1 - rise : 0
      this.crouch = 0.14 * bend
      this.stoop = stoop + 0.6 * bend
      return (_, breathing, advance, lean, drop, far) => {
        extras(far)
        if (!u.routed) this.dye('pavise' + l, () => W.pavise(l), 16).emit(0, 0.27, -0.13, -0.06, Math.PI, 0)
        return this.loose(since, fight, walking, breathing, advance, lean, drop, u.last > 0, far)
      }
    }
    if (kind === 'gun') {
      if (role === 3) this.stoop = stoop + 0.26
      return (_, breathing) => this.gunner(role, since, fight, breathing)
    }
    return (_, __, ___, ____, _____, far) => {
      extras(far)
      return undefined
    }
  }
  private fence(
    l: number,
    shield: boolean,
    since: number,
    fight: boolean,
    strike: number,
    breathing: number,
    advance: number
  ): Hands {
    let h: V3, rx: number, rz: number
    if (since < 6.7) {
      // Up over the right shoulder, a cut down and across, back to guard.
      const c = since / 6.7
      const up = smooth(clamp(c / 0.35)),
        cut = smooth(clamp((c - 0.35) / 0.25)),
        back = smooth(clamp((c - 0.6) / 0.4))
      h = lerp3(
        lerp3(lerp3([0.15, 0.5, 0.22], [0.17, 0.74, 0.04], up), [0.07, 0.52, 0.25], cut),
        [0.15, 0.5, 0.22],
        back
      )
      rx = mix(mix(mix(0.55, -1.5, up), 1.45, cut), 0.55, back)
      rz = -0.3 * up * (1 - cut)
    } else if (fight) {
      h = [0.15, 0.5 + 0.01 * breathing, 0.22]
      rx = 0.55 + 0.03 * breathing
      rz = 0.05
    } else {
      h = [0.165, 0.46 + 0.01 * breathing, 0.13 - 0.02 * advance]
      rx = -0.62
      rz = 0.04
    }
    this.war.sword.emit(h[0], h[1], h[2], rx, 0, rz)
    let left: V3
    if (shield) {
      left = [-0.136, 0.565 + 0.019 * breathing + 0.061 * strike, 0.179 + 0.039 * strike]
      this.shieldOf(l).emit(
        left[0] - 0.004,
        left[1],
        left[2] + 0.043,
        0.042 + strike * 0.138,
        -0.264 + 0.066 * advance,
        -0.063
      )
    } else if (fight || since < 6.7) {
      left = [-0.15, 0.53 + 0.04 * strike, 0.2 + 0.07 * strike]
      this.war.buckler.emit(left[0], left[1], left[2] + 0.02, 0, 0.25, 0)
    } else {
      left = [-0.173, 0.388 + 0.024 * advance * advance, 0.041 + 0.118 * advance]
      this.war.buckler.emit(left[0] - 0.025, left[1], left[2], 0, -Math.PI / 2, 0)
    }
    return [h, left]
  }
  private poleaxe(l: number, since: number, fight: boolean, breathing: number, advance: number): Hands {
    const part = this.dye('halberd' + l, () => W.halberd(l), 24)
    if (!fight && since >= 6.7) {
      const h: V3 = [0.19, 0.56 + 0.012 * breathing, 0.17 - 0.024 * advance]
      part.emit(h[0], h[1], h[2], 0.1 + 0.03 * advance + 0.01 * breathing, 1.25, -0.06)
      return [h, null]
    }
    // Both hands on the shaft: the guard low and forward, the chop from above.
    let r: V3 = [0.1, 0.46, 0.1],
      rx = 0.95,
      rz = 0.5
    if (since < 6.7) {
      const c = since / 6.7
      const up = smooth(clamp(c / 0.4)),
        cut = smooth(clamp((c - 0.4) / 0.2)),
        back = smooth(clamp((c - 0.6) / 0.4))
      r = lerp3(lerp3(lerp3([0.1, 0.46, 0.1], [0.1, 0.6, 0.02], up), [0.06, 0.45, 0.06], cut), [0.1, 0.46, 0.1], back)
      rx = mix(mix(mix(0.95, 0.12, up), 1.5, cut), 0.95, back)
      rz = mix(0.5, 0.3, up * (1 - back))
    }
    r[1] += 0.01 * breathing
    part.emit(r[0], r[1], r[2], rx, 0, rz)
    const v = axis(rx, 0, rz, 0, 0.18, 0)
    return [r, [r[0] + v.x, r[1] + v.y, r[2] + v.z]]
  }
  /** Aim, shoot, then foot in the stirrup, bend down, hook the string on
   * the belt claw and straighten up until the nut catches it. */
  private loose(
    since: number,
    fight: boolean,
    walking: boolean,
    breathing: number,
    advance: number,
    lean: number,
    drop: number,
    shot: boolean,
    far: boolean
  ): Hands {
    const aim = { g: [0.03, 0.625 + 0.006 * breathing, 0.1] as V3, rx: -0.02, ry: -0.05 }
    const carry = { g: [0.16, 0.46, 0.13 - 0.02 * advance] as V3, rx: 0.55, ry: -0.45 }
    const c = Math.cos(lean),
      s = Math.sin(lean)
    const y = drop + 0.444,
      z = 0.216
    const span = {
      g: [0.02, 0.458 + (y - 0.458) * c + z * s, -(y - 0.458) * s + z * c] as V3,
      rx: 1.38 - lean,
      ry: 0,
    }
    const rest = fight ? aim : carry
    let p = rest
    const blend = (a: typeof aim, b: typeof aim, k: number) => ({
      g: lerp3(a.g, b.g, k),
      rx: mix(a.rx, b.rx, k),
      ry: mix(a.ry, b.ry, k),
    })
    if (walking) p = carry
    else if (since < 4)
      p = {
        g: [aim.g[0], aim.g[1], aim.g[2] - 0.03 * (1 - since / 4)],
        rx: aim.rx - 0.1 * (1 - since / 4),
        ry: aim.ry,
      }
    else if (since < 12) p = blend(aim, span, smooth(clamp((since - 4) / 6)))
    else if (since < 30) p = span
    else if (since < 38) p = blend(span, rest, smooth(clamp((since - 30) / 8)))
    this.war.crossbow.emit(p.g[0], p.g[1], p.g[2], p.rx, p.ry, 0)
    const at = (x: number, y: number, z: number) => {
      const v = axis(p.rx, p.ry, 0, x, y, z)
      return [p.g[0] + v.x, p.g[1] + v.y, p.g[2] + v.z] as V3
    }
    const [a, b] = W.prodTips.map(q => at(...q))
    let m = at(...W.nut)
    if (!walking && shot && since < 30) {
      if (since < 12) m = lerp3(a, b, 0.5)
      else {
        // The claw sits on the belt, in front of the buckle.
        const belt: V3 = [0, 0.5, 0.115]
        const reach = (belt[1] - p.g[1]) * Math.cos(p.rx) + (belt[2] - p.g[2]) * Math.sin(p.rx)
        if (reach > 0.075 && reach < 0.3) m = belt
      }
    }
    if (!far)
      for (const [from, to] of [
        [a, m],
        [m, b],
      ])
        this.war.cord.joint(from[0], from[1], from[2], to[0], to[1], to[2], 1)
    const lean2 = !walking && since >= 4 && since < 38
    return [p.g, walking && since >= 38 ? null : lean2 ? at(0, -0.01, 0.1) : at(0, -0.02, 0.17)]
  }
  private gunner(role: number, since: number, fight: boolean, breathing: number): Hands {
    if (role === 3)
      return [
        [0.1, 0.45, 0.24],
        [-0.1, 0.45, 0.24],
      ]
    if (role === 0) {
      let g: V3 = [0.17, 0.5 + 0.01 * breathing, 0.14],
        rx = 0.05,
        rz = 0
      if (fight || since < 30) {
        // The match is laid to the touch hole on his left.
        const ready = since < 5 ? 1 : since > 70 ? smooth(clamp((since - 70) / 10)) : 0
        g = lerp3(g, [0.1, 0.56, 0.17], ready)
        rx = mix(0.05, 0.45, ready)
        rz = mix(0, 1.05, ready)
      }
      this.war.linstock.emit(g[0], g[1], g[2], rx, 0, rz)
      const v = axis(rx, 0, rz, -0.03, 0.66, 0.02)
      spot.set(g[0] + v.x, g[1] + v.y, g[2] + v.z).applyMatrix4(base.matrix)
      this.fumes.glow(this.clock, spot.x, spot.y, spot.z, 0.07 + 0.015 * Math.sin(this.clock * 23), 0xff7a2a, 0.9)
      return [g, null]
    }
    const k = role === 1 ? into(since, 18, 56) : into(since, 42, 56)
    if (role === 1) {
      if (k < 0.5) {
        const g: V3 = [0.17, 0.5 + 0.01 * breathing, 0.14]
        this.war.rammer.emit(g[0], g[1], g[2], 0.04, 0, -0.02)
        return [g, null]
      }
      const push = 0.07 * (0.5 - 0.5 * Math.cos(since * 0.8))
      const g: V3 = [0.05, 0.47, 0.04 + push]
      this.war.rammer.emit(g[0], g[1], g[2], Math.PI / 2 - 0.05, 0, 0)
      return [g, [0.02, 0.47, 0.24 + push]]
    }
    if (k < 0.5) return [null, null]
    this.war.ball.emit(0, 0.55, 0.24)
    return [
      [0.065, 0.55, 0.22],
      [-0.065, 0.55, 0.22],
    ]
  }
  private pikeOf(l: number) {
    return l < 2 ? this.pikes[l] : this.dye('pike' + l, () => pike(l), 40)
  }
  private shieldOf(l: number) {
    return l < 2 ? this.shields[l] : this.dye('shield' + l, () => shield(l), 40)
  }
  /** Loads by number: the old trades from 0, the crafts of 0.4 from 7. */
  private burden(load: number) {
    return load < 7 ? this.loads[load] : this.war[['charcoal', 'cask', 'bars', 'bundle', 'keg'][load - 7]]
  }
  /** Tents at the back of the camp, away from the road to the castle. */
  private layout(camp: Point, l: number) {
    const key = camp.join(',') + ':' + l
    let c = this.camps.get(key)
    if (c) return c
    const yaw = Math.atan2(homes[0][0] - camp[0], homes[0][1] - camp[1])
    const at = (x: number, z: number): Point => project(camp, yaw, x, z)
    c = {
      yaw,
      heart: at(0, -3.6),
      fires: [at(-1.9, -0.6), at(2.1, -0.9), at(0.2, 2.2)],
      tents: [
        { at: at(-3.4, -2.4), yaw: yaw + 0.4 },
        { at: at(3.5, -2.6), yaw: yaw - 0.35 },
        { at: at(-4.6, 0.6), yaw: yaw + 1.3 },
        { at: at(4.8, 0.3), yaw: yaw - 1.2 },
        { at: at(-1.7, -5.2), yaw: yaw + 0.1 },
      ],
      carts: [
        { at: at(2.2, -5.4), yaw: yaw + 2.2 },
        { at: at(-5.6, -3.4), yaw: yaw - 2.4 },
      ],
    }
    this.camps.set(key, c)
    return c
  }
  /** True the first time a key is asked for. */
  private fresh(key: string) {
    if (this.seen.has(key)) return false
    this.seen.set(key, this.clock)
    return true
  }
  /** A shake for the view, the closer the stronger. */
  private shake(x: number, z: number, strength: number) {
    const d = Math.hypot(this.eye.x - x, this.eye.z - z, this.eye.y - this.land.walk(x, z))
    this.fumes.tremor = Math.max(this.fumes.tremor, strength * clamp(1 - d / 22))
  }
  private missile(state: State, s: State['strikes'][number], tick: number) {
    if (s.arm === 'pitch') return
    const fly = flight(s.arm)
    const f = clamp((tick - s.at) / fly)
    let from = s.from
    const ball = s.arm === 'ball'
    const g = ball ? this.poses.get(s.by) : undefined
    if (g) from = project(g.at, g.yaw, 0, 0.62)
    const d = dist(from, s.to),
      p = between(from, s.to, f)
    const yaw = Math.atan2(s.to[0] - from[0], s.to[1] - from[1])
    const archer = state.squads.find(u => u.entrance && u.side === s.side && dist(u.at, s.from) < 0.03)
    const y0 = g
      ? this.land.walk(...from) + 0.36
      : archer
        ? this.land.soldierY(archer) + 0.71
        : this.land.walk(...s.from) +
          (state.towns[s.side].buildings.some(b => b && dist(b.at, s.from) < 0.02) ? 3.9 : 0.72)
    const y1 = this.land.walk(...s.to) + (ball ? 0.25 : 0.54)
    const arc = s.arm === 'bolt' ? Math.min(d * 0.08, 0.5) : ball ? Math.min(d * 0.05, 0.5) : Math.min(d * 0.34, 2.29)
    if (s.ranged && f < 1) {
      frame(p[0], mix(y0, y1, f) + 4 * f * (1 - f) * arc, p[1], yaw)
      const pitch = -Math.atan2(y1 - y0 + 4 * arc * (1 - 2 * f), d)
      if (ball) this.war.ball.emit(0, 0, 0, tick * 2.1, 0, tick * 1.3)
      else if (s.arm === 'bolt') this.war.bolt.emit(0, 0, 0, pitch)
      else this.kit.arrow.emit(0, 0, 0, pitch)
    }
    const key = s.at + ':' + s.by + ':' + s.arm
    if (ball && this.fresh(key)) {
      const dx = Math.sin(yaw),
        dz = Math.cos(yaw)
      this.fumes.shot(this.clock, from[0] + dx * 0.05, y0, from[1] + dz * 0.05, dx, dz)
      this.shake(from[0], from[1], 0.35)
    }
    if (ball && f >= 1 && this.fresh(key + ':' + s.to)) {
      const wall = s.hit.kind !== 'squad'
      this.fumes.impact(this.clock, s.to[0], y1 - 0.15, s.to[1], wall)
      for (let i = 0; i < 9; i++) {
        const a = Math.random() * tau,
          r = 0.6 + Math.random() * 1.6
        this.chips.push({
          x: s.to[0],
          y: y1,
          z: s.to[1],
          vx: Math.cos(a) * r,
          vy: 1.2 + Math.random() * 2,
          vz: Math.sin(a) * r,
          born: this.clock,
        })
      }
      this.shake(s.to[0], s.to[1], 1)
    }
    const age = tick - s.at - (s.ranged ? fly : 1)
    if (!ball && age >= 0 && age < 4)
      for (let j = 0; j < 5; j++) {
        frame(s.to[0], y1, s.to[1], (j * tau) / 5)
        this.kit.spark.emit(0, 0.189 * Math.sin(age * 0.72), age * 0.084, 0.45)
      }
  }
  /** Chips of stone and wood thrown up by a ball. */
  private debris() {
    this.chips = this.chips.filter(c => this.clock - c.born < 2.4)
    for (const c of this.chips) {
      const a = this.clock - c.born
      const ground = this.land.walk(c.x + c.vx * a * 0.5, c.z + c.vz * a * 0.5)
      const fly = Math.min(
        a,
        Math.max(0.05, (c.vy + Math.sqrt(c.vy * c.vy + 2 * 9.8 * Math.max(0, c.y - ground))) / 9.8)
      )
      const x = c.x + c.vx * fly * 0.5,
        z = c.z + c.vz * fly * 0.5
      frame(x, Math.max(ground + 0.015, c.y + c.vy * fly - 4.9 * fly * fly), z, c.vx * 3)
      this.war.chip.emit(0, 0, 0, fly * 9, 0, fly * 6)
    }
  }
  /** Pitch kettles over gates. They tip when a pour is thrown. */
  private cauldrons(state: State) {
    state.towns.forEach((town, side) => {
      const spots: { at: Point; out: Point; h: number }[] = []
      const home = town.buildings[0]?.at ?? homes[side]
      for (const w of town.walls) {
        if (!w.cauldron || w.kind !== 'gate') continue
        const at = between(w.a, w.b, 0.5),
          l = Math.max(0.001, dist(w.a, w.b))
        let out: Point = [(w.b[1] - w.a[1]) / l, -(w.b[0] - w.a[0]) / l]
        if (out[0] * (at[0] - home[0]) + out[1] * (at[1] - home[1]) < 0) out = [-out[0], -out[1]]
        spots.push({ at, out, h: 2.18 })
      }
      if (town.cauldron && town.castle > 0) {
        const at = mirror([-6.6, -5.4], side),
          l = Math.max(0.001, dist(at, home))
        spots.push({ at, out: [(at[0] - home[0]) / l, (at[1] - home[1]) / l], h: CASTLE_GATE })
      }
      for (const { at, out, h } of spots) {
        if ((this.eye.x - at[0]) ** 2 + (this.eye.z - at[1]) ** 2 > this.range) continue
        const key = at.join(',')
        for (const s of state.strikes)
          if (s.arm === 'pitch' && s.side === side && dist(s.from, at) < 0.6) {
            if (this.fresh('pour:' + s.at + ':' + key)) this.pours.set(key, this.clock)
            if (this.fresh('burn:' + s.at + ':' + s.to)) {
              for (let k = 0; k < 5; k++)
                this.fumes.blaze(this.clock + 0.5 + k * 0.45, s.to[0], this.land.walk(...s.to), s.to[1], 1 - k * 0.12)
            }
          }
        const hinge: Point = [at[0] + out[0] * 0.5, at[1] + out[1] * 0.5]
        const y = this.land.walk(...at) + h
        const yaw = Math.atan2(out[0], out[1])
        const age = this.clock - (this.pours.get(key) ?? -9)
        const tilt = 1.95 * smooth(clamp(age / 0.35)) * (1 - smooth(clamp((age - 1.4) / 0.8)))
        frame(hinge[0], y, hinge[1], yaw)
        this.war.bracket.emit()
        this.war.kettle.emit(0, 0, 0, tilt)
        const below = this.land.walk(hinge[0] + out[0] * 0.3, hinge[1] + out[1] * 0.3)
        const lip = axis(tilt, 0, 0, ...W.lip)
        const lx = hinge[0] + out[0] * lip.z,
          lz = hinge[1] + out[1] * lip.z
        if (age > 0.25 && age < 1.5) {
          this.war.pour.joint(0, lip.y, lip.z, 0, below - y, lip.z + 0.25, 1)
          if (this.fresh('pool:' + key + ':' + Math.floor(age * 4)))
            this.fumes.blaze(this.clock, lx + out[0] * 0.3, below, lz + out[1] * 0.3, 1.3)
        }
        // A brazier glows under the kettle and the pitch steams.
        const fire = axis(0, yaw, 0, 0, -0.37, -0.02)
        this.fumes.glow(
          this.clock,
          hinge[0] + fire.x,
          y + fire.y + 0.04,
          hinge[1] + fire.z,
          0.24 + 0.03 * Math.sin(this.clock * 17 + y),
          0xff8a32,
          0.65
        )
        if (this.fresh('steam:' + key + ':' + Math.floor(this.clock * 1.7)))
          this.fumes.steam(this.clock, hinge[0], y + 0.17, hinge[1])
      }
    })
  }
  /** Tents, fires, wagons and the banner of a host waiting to march. */
  private camp(state: State, t: number) {
    const f = state.realm?.feuds.current
    if (!f || f.stage !== 'gathered' || !f.camp) return
    if ((this.eye.x - f.camp[0]) ** 2 + (this.eye.z - f.camp[1]) ** 2 > this.range + 900) return
    const l = 2 + f.lord,
      c = this.layout(f.camp, l)
    const ground = (p: Point) => this.land.walk(...p)
    frame(c.heart[0], ground(c.heart), c.heart[1], c.yaw)
    this.dye('pavilion' + l, () => W.pavilion(l), 2).emit()
    this.dye('standard' + l, () => W.standard(l), 2).emit(1.7, 0, 0.6, 0, 0.6 + 0.08 * Math.sin(t * 0.9), 0)
    const tent = this.dye('tent' + l, () => W.tent(l), 8)
    for (const p of c.tents) {
      frame(p.at[0], ground(p.at) - 0.02, p.at[1], p.yaw)
      tent.emit()
    }
    const roll = this.dye('bedroll' + l, () => W.bedroll(l), 12)
    c.fires.forEach((p, i) => {
      frame(p[0], ground(p), p[1], i)
      this.war.fire.emit()
      roll.emit(1.5, 0, 0.3, 0, 1.2, 0)
      const y = ground(p)
      this.fumes.glow(this.clock, p[0], y + 0.2, p[1], 0.55 + 0.08 * Math.sin(this.clock * 13 + i), 0xff7a2a, 0.7)
      if (this.fresh('flame:' + i + ':' + Math.floor(this.clock * 3)))
        this.fumes.puff(this.clock, p[0], y + 0.12, p[1], [0, 0.4, 0], 0.5, 0.14, 0.26, 0xffb050, 0.85, true, 2)
      if (this.fresh('fire:' + i + ':' + Math.floor(this.clock * 1.2)))
        this.fumes.puff(this.clock, p[0], y + 0.5, p[1], [0, 0.55, 0], 4, 0.25, 1.3, 0x8d8680, 0.4, false, 0.5, 0.25)
    })
    const h = this.hitch
    if (h)
      for (const p of c.carts) {
        frame(p.at[0], ground(p.at) + 0.022, p.at[1], p.yaw)
        h.cart.emit()
        h.sacks.emit()
        for (const i of [-1, 1]) h.rim.emit(0.475 * i, wheelRadius, 0, 0, i < 0 ? Math.PI : 0)
      }
  }
  /** The master builder stands at the site he leads, with his plans. */
  private master(state: State, t: number) {
    const r = state.realm!,
      m = this.land.march
    if (r.works.master === null || !m) return
    const key = m.works.masters[r.works.master]?.key
    const i = state.towns[0].buildings.findIndex(
      b =>
        b &&
        (b.kind === 'church' || b.kind === 'minster' || b.kind === 'castle') &&
        (!built(b) || b.masons > 0) &&
        (b.kind !== 'castle' || b.masons > 0)
    )
    const b = state.towns[0].buildings[i]
    if (!b || !key) return
    const n = key === 'gerlind' ? 3 : key === 'ulrich' ? 104 : 106
    const coat = key === 'gerlind' ? 0x6e2236 : key === 'ulrich' ? 0x3e5434 : 0x26304c
    const w = (this.masters[n] ??= tailor(this.make, 'citizen', coat, n))
    const face = b.bearing ?? 0
    const at = project(b.at, face, radius(b.kind) * 0.7, radius(b.kind) + 0.9)
    const look = 0.4 * Math.sin(t * 0.21)
    this.who = personKey(Group.worker, 900 + i)
    this.mime = Math.sin(t * 0.17) > 0.55 ? 'think' : undefined
    this.draw(
      at,
      face + Math.PI + look,
      t,
      0,
      n,
      undefined,
      undefined,
      0,
      w,
      1.04,
      0,
      Math.sin(t * 0.05) > 0 ? 'plan' : 'measure'
    )
  }
  private refreshPaths(state: State) {
    const key = state.towns
      .map(t => t.buildings.map(b => (b ? [b.kind, b.bearing, built(b), b.path].join(':') : '')).join(';'))
      .join('|')
    if (key === this.lastPaths) return
    this.lastPaths = key
    this.wander = []
    this.spots = settle(state)
    this.steps = state.towns.map(t => t.buildings.map(b => (b ? doorstep(b) : [])))
    for (const [s, t] of state.towns.entries()) {
      if (t.buildings.length < 3) continue
      const paths = t.buildings.flatMap((b, i) =>
        b &&
        b.travel > 0 &&
        b.kind !== 'gable' &&
        b.path.length > 1 &&
        built(b) &&
        (!this.land.march || (b.kind !== 'castle' && length(b.path) < 32))
          ? [this.steps[s][i]]
          : []
      )
      if (paths.length < (this.land.march ? 1 : 3)) continue
      for (let i = 0; i < Math.min(16, paths.length + 3); i++) {
        // Never join paths across different depots or through a castle.
        const route = paths[i % paths.length]
        const peers = paths.filter(p => p !== route && dist(p[0], route[0]) < 0.25)
        const path = peers.length ? [...route].reverse().concat(peers[(i + 2) % peers.length].slice(1)) : route
        if (length(path) < 0.6) continue
        this.wander.push({ path, distance: length(path), speed: 1.04 + (i % 4) * 0.164, offset: i * 0.31248 })
      }
    }
  }
  /** A guest whose house has fallen or whose company has gone. */
  private absent() {
    for (const g of this.roster.guests) if (g.key && g.seen !== this.frameNo) g.key = 0
  }
  private ring() {
    for (let i = 0; i < 2; i++) {
      const m = this.marks[i],
        key = i ? this.speaker : this.hovered
      const p = key && (i || key !== this.speaker) ? this.roster.find(key) : undefined
      m.visible = !!p
      if (!p) continue
      m.position.set(p.x, p.y + 0.05, p.z)
      m.scale.setScalar(p.height * (0.96 + 0.045 * Math.sin(this.clock * 3.1)))
    }
  }
  private hound(who: number, x: number, z: number, yaw: number, t: number, pace: number) {
    const g = this.roster.guest(who)
    if (g) {
      g.seen = this.frameNo
      if (this.clock < g.until) {
        x = g.x
        z = g.z
        pace = 0
        yaw = Math.atan2(this.eye.x - x, this.eye.z - z)
        t = this.clock
      } else g.key = 0
    }
    const y = this.land.walk(x, z),
      leap = g?.key ? 0.09 * Math.abs(Math.sin(t * 9)) : 0
    this.roster.add(who, x, y, z, yaw, 0.42, 0)
    frame(x, y + 0.02, z, yaw)
    this.shadow.emit(0, 0, 0, 0, 0, 0, 0.34, 0.6, 0.72)
    frame(x, y + leap, z, yaw, 0.92, -leap * 2.2)
    this.props.dog.emit()
    this.props.tail.emit(0, 0.317, -0.223, 0.35, 0, 0.62 * Math.sin(t * (g?.key ? 23 : 13)))
    for (const s of [-1, 1])
      for (const e of [-1, 1])
        this.props.paw.emit(s * 0.058, 0.226, e * 0.158, pace * 0.67 * Math.sin(t * 15.5 + (s * e > 0 ? 0 : Math.PI)))
  }
  /** Benches, playing children and neighbours with news. Everything is a
   * pure function of time and the houses, so a reload finds them again. */
  private commons(state: State, t: number) {
    const night = this.night,
      hunted = state.raid || (!!state.realm?.attack && state.realm.attack.arrives <= state.tick)
    for (const s of this.spots) {
      const [x, z] = s.at
      if ((this.eye.x - x) ** 2 + (this.eye.z - z) ** 2 > this.range) continue
      if (s.kind === 'steward') {
        this.who = personKey(Group.steward, s.owner)
        this.lit = night > 0.5
        const look = 0.5 * Math.sin(t * 0.17)
        this.mime = Math.sin(t * 0.13) > 0.1 ? 'think' : undefined
        this.draw(
          s.at,
          s.yaw + look,
          t,
          0,
          8,
          undefined,
          undefined,
          0,
          this.vogt,
          1.07,
          0,
          this.pilgrims ? 'staff' : undefined
        )
      } else if (s.kind === 'bench') {
        frame(x, this.land.walk(x, z), z, s.yaw)
        this.props.bench.emit()
        // The bench fills up when the work is done.
        const evening = night > 0.06 && night < 0.83
        if (hunted || night > 0.83 || !(evening || s.owner % 2 === 0)) continue
        this.who = personKey(Group.elder, s.owner)
        this.seated = true
        this.mime = evening && Math.sin(t * 0.31 + s.owner) > 0 ? 'talk' : undefined
        this.draw(
          project(s.at, s.yaw, -0.21, 0.02),
          s.yaw + 0.13,
          t,
          0,
          4 + s.owner,
          undefined,
          undefined,
          0,
          this.elders[0]
        )
        if (!evening) continue
        this.who = personKey(Group.elder, s.owner, 1)
        this.seated = true
        this.mime = Math.sin(t * 0.31 + s.owner) < 0 ? 'talk' : undefined
        this.draw(
          project(s.at, s.yaw, 0.25, 0.02),
          s.yaw - 0.15,
          t,
          0,
          20 + s.owner * 2,
          undefined,
          undefined,
          0,
          undefined
        )
      } else if (s.kind !== 'play') {
        if (hunted || night > 0.62) continue
        // Two people take turns: one talks, the other nods or laughs.
        for (let j = 0; j < 2; j++) {
          const side = j * 2 - 1,
            turn = Math.sin(t * 0.43 + s.owner) * side > 0
          // The trader and the monk are at home here, the other one is visiting.
          const host = j === 1 && s.kind !== 'gossip'
          this.who = host ? personKey(Group.worker, s.owner) : personKey(Group.gossip, s.owner, j)
          this.mime = turn ? 'talk' : Math.sin(t * 0.29 + s.owner * 2) > 0.62 ? 'laugh' : j ? 'hips' : 'think'
          this.draw(
            project(s.at, s.yaw, side * 0.36, 0),
            s.yaw - side * 1.571,
            t,
            0,
            s.look[j],
            undefined,
            undefined,
            0,
            host && s.kind === 'abbey' ? this.pilgrims?.folk[0] : undefined
          )
        }
      } else {
        if (hunted || night > 0.36) continue
        // Tag: everyone runs round the same loop, the last one is "it".
        const run = (n: number): Point => {
          const a = t * 1.31 - n * 0.83 + 0.42 * Math.sin(t * 0.7 + n * 1.9)
          return project(s.at, s.yaw, 0.94 * Math.sin(a), 0.44 * Math.sin(a * 2))
        }
        for (let j = 0; j < 3; j++) {
          const p = run(j)
          const a = t * 1.31 - j * 0.83 + 0.42 * Math.sin(t * 0.7 + j * 1.9)
          const next = project(s.at, s.yaw, 0.94 * Math.sin(a + 0.04), 0.44 * Math.sin((a + 0.04) * 2))
          this.who = personKey(Group.child, s.owner, j)
          this.small = true
          this.mime = j === 0 && Math.sin(t * 0.9) > 0.3 ? 'cheer' : undefined
          this.draw(p, Math.atan2(next[0] - p[0], next[1] - p[1]), t, 1.16, beardless[(s.owner + j) % 6])
        }
        if (s.look[0]) {
          const p = run(3.4),
            q = run(3.34)
          this.hound(personKey(Group.dog, s.owner), p[0], p[1], Math.atan2(q[0] - p[0], q[1] - p[1]), t, 1)
        }
      }
    }
  }
  private celebrate(s: State, tick: number) {
    const c = this.ceremony,
      f = this.land.fair,
      feast = s.realm?.feast
    if (!c || !f || !feast || !this.land.march) return
    const t = tick * 0.1,
      r = f.size
    const at = (x: number, z: number): Point => [f.center[0] + x * r, f.center[1] + z * r]
    const age = clamp(1 - (feast.until - tick) / this.land.march.nobles.duration)
    const x0 = smooth(clamp(age / 0.16)),
      spin = smooth(clamp((age - 0.31) / 0.089))
    const turn = Math.max(0, age - 0.31) * tau * 4.45
    if (f.wedding) {
      // The procession, exchange of vows and the first dance run on
      // the same clock as the feast and resume correctly after loading.
      for (let j = 0; j < 2; j++) {
        const d = j * 2 - 1
        const x = d * (0.342 - 0.067 * x0 + 0.207 * spin) * Math.cos(turn)
        const z = 2.3 - 3.1 * x0 + spin * 1.59 - d * 0.481 * Math.sin(turn)
        const yaw = Math.PI + d * 1.571 * smooth(clamp((age - 0.11) * 12)) + turn
        const pace = age < 0.16 ? 0.683 : spin * 0.52
        this.who = personKey(Group.couple, j)
        this.draw(at(x, z), yaw, t, pace, j, undefined, undefined, 0, c.pair[j], r * 1.082, x0 * 1.097)
      }
      for (let j = 0; j < 34; j++) {
        const q = (t * 0.47 + j * 0.2758) % 1
        const x = Math.cos(5.43 * j) * 1.59 + Math.sin(7 * q + j) * 0.31,
          z = -0.34 + Math.sin(2.94 * j) * 1.48
        const a = at(x, z)
        frame(a[0], this.land.walk(...a) + r * (1 - q) * 2.22, a[1], t * 3 + j, r, 4 * q)
        c.rose.emit()
      }
    } else {
      // Practice blades alternate blows. No company receives damage.
      for (let j = 0; j < 2; j++) {
        const d = j * 2 - 1
        const lunge = Math.max(0, d * Math.sin(t * 3.1))
        const x = d * (0.769 - 0.281 * lunge),
          z = d * 0.47 * Math.sin(t * 1.32)
        const p = at(x, z)
        const yaw = Math.atan2(-x, -z)
        this.who = personKey(Group.knight, j)
        this.draw(p, yaw, t, 0.19, j, undefined, undefined, 0, c.knights[j], r * 1.16, 0.52 + 0.89 * lunge)
      }
    }
    for (let i = 0; i < 10; i++) {
      const side = i % 2 === 0 ? -1 : 1,
        j = Math.floor(i * 0.5)
      const phase = t * 0.486 + (i * tau) / 10
      const dance = f.wedding ? spin : 0
      const x = mix(side * (f.wedding ? 1.374 : 2.016), Math.sin(phase) * 1.594, dance)
      const z = mix(-1.342 + j * 0.789, 0.685 + Math.cos(phase) * 1.59, dance)
      const yaw = mix(-side * 1.571, phase + Math.PI, dance)
      this.who = personKey(Group.guest, i)
      this.draw(
        at(x, z),
        yaw,
        t,
        0.162 + dance * 0.55,
        i,
        undefined,
        undefined,
        0,
        undefined,
        r,
        0.275 + Math.max(0, Math.sin(t * 3.06 + j * 0.52)) * 1.49
      )
    }
  }
  private walkToChurch(w: Pilgrims, t: number, subtick: number, dt: number) {
    if (!this.pilgrims) return
    const next = w.road[0],
      moving = !w.wait && !!next
    const target = moving ? between(w.at, next, clamp((0.102 * subtick) / Math.max(0.001, dist(w.at, next)))) : w.at
    const yaw = next ? Math.atan2(next[0] - w.at[0], next[1] - w.at[1]) : 0
    if (!this.party || this.party.id !== w.place || dist(this.party.at, target) > 3)
      this.party = { id: w.place, at: target, yaw }
    const q = this.party
    q.at = between(q.at, target, 1 - Math.exp(-dt * 12))
    q.yaw += Math.atan2(Math.sin(yaw - q.yaw), Math.cos(yaw - q.yaw)) * (1 - Math.exp(-dt * 8))
    const dx = Math.cos(q.yaw),
      dz = Math.sin(q.yaw)
    this.pilgrims.folk.forEach((coat, i) => {
      const x = [-0.178, 0.206, -0.152][i],
        z = -i * 0.637
      this.who = personKey(Group.pilgrim, w.place, i)
      this.draw(
        [q.at[0] + x * dx + z * dz, q.at[1] - x * dz + z * dx],
        q.yaw,
        t,
        moving ? 0.81 : 0,
        26 + i,
        undefined,
        undefined,
        0,
        coat,
        1,
        0,
        'staff'
      )
    })
  }
  private haul(w: Wagon, t: number, subtick: number, dt: number) {
    const h = this.hitch
    if (!h || w.quest.task === 'watch') return
    const next = w.road[0],
      moving = !w.wait && !!next
    const target = moving
      ? between(w.at, next, clamp((0.115 * (w.brisk ? 4 / 3 : 1) * subtick) / Math.max(0.001, dist(w.at, next))))
      : w.at
    const angle = next ? Math.atan2(next[0] - w.at[0], next[1] - w.at[1]) : 0
    const pose = this.carriages.get(w.quest.id) ?? { at: target, yaw: angle, distance: 0 }
    const at = between(pose.at, target, dist(pose.at, target) > 2 ? 1 : 1 - Math.exp(-dt * 12))
    pose.distance += dist(pose.at, at)
    if (moving)
      pose.yaw += Math.atan2(Math.sin(angle - pose.yaw), Math.cos(angle - pose.yaw)) * (1 - Math.exp(-dt * 6))
    pose.at = at
    this.carriages.set(w.quest.id, pose)
    // The shafts follow the slope between the axle and the horse. The
    // lower limbs bend on the return stroke of a four-beat walking gait.
    const { yaw, distance } = pose,
      sx = Math.sin(yaw),
      sz = Math.cos(yaw)
    const xy = (x: number, z: number): Point => [at[0] + x * sz + z * sx, at[1] + z * sz - x * sx]
    const p = xy(0, 1.58),
      y = this.land.walk(...at),
      front = this.land.walk(...p)
    const pitch = Math.atan2(y - front, 1.58)
    frame(at[0], y + 0.022, at[1], yaw, 1, pitch)
    this.shadow.emit(0, 0.026, 0, 0, 0, 0, 1.66, 1, 1.56)
    h.cart.emit()
    const cargo = w.quest.task === 'beams' ? h.logs : w.quest.task === 'stone' ? h.rocks : h.sacks
    cargo.emit()
    if (w.quest.seal !== undefined) h.canopy.emit()
    for (const i of [-1, 1]) h.rim.emit(0.475 * i, wheelRadius, 0, distance / wheelRadius, i < 0 ? Math.PI : 0)
    const stride = moving ? 1 : 0,
      phase = distance * cadence.walk,
      rise = 0.016 * Math.cos(phase * 2) * stride
    frame(p[0], front + 0.014 + rise, p[1], yaw, 1, pitch)
    this.shadow.emit(0, 0.027, 0, 0, 0, 0, 1.05, 1, 2.1)
    gait(h, this.land, t, phase, stride, 'walk')
    this.who = personKey(Group.driver, w.quest.id)
    this.draw(xy(-0.643, 1.693), yaw, t, stride, 4)
  }
  private neighbours(state: State, t: number) {
    for (const { a, b, sites, face, side, pitch } of this.land.lanes) {
      if (segment([this.eye.x, this.eye.z], a, b) ** 2 > Math.min(this.range, 58 ** 2)) continue
      const homes = state.towns[side].buildings
      const people = Math.max(1, Math.floor((sites.length + 1) / 2))
      for (let j = 0; j < people; j++) {
        const i = sites[j * 2],
          house = homes[i],
          next = sites[Math.min(j * 2 + 2, sites.length - 1)]
        if (!house || !built(house) || !house.travel) continue
        const x = pitch * j * 2 + entrance(i)
        const end = Math.min(2 * (j + 1), sites.length - 1) * pitch + entrance(next)
        const walking = i !== next && built(homes[next]!) && homes[next]!.travel > 0
        const phase = (t * 0.83 + i * 0.147) % ((Math.abs(x - end) + 1.62) * 2)
        const back = phase > Math.abs(x - end) + 1.62
        const steps = clamp((phase % (Math.abs(x - end) + 1.62)) - 0.67, 0, Math.abs(x - end))
        const moving = walking && steps > 0 && steps < Math.abs(x - end)
        const u = walking ? (back ? end - steps : x + steps) : x
        const out = walking ? clamp(Math.min(steps, Math.abs(x - end) - steps) / 0.64) : 0
        const v =
          -0.205 +
          ((house.guild || homes[next]?.guild ? 0.56 : 0) + (back ? 0.151 : 0.473)) * out * out * (3 - 2 * out)
        const yaw = face + (moving ? (back ? -1 : 1) * Math.PI * 0.5 : Math.PI - 0.144 * Math.sin(t + i))
        const cargo = (i + j) % 3 === 1 && walking && !back ? 4 : undefined
        this.who = personKey(Group.neighbour, side * 1000 + i)
        this.draw(
          project(a, face, u, v),
          yaw,
          t,
          moving ? 0.87 : 0,
          32 + i,
          undefined,
          cargo,
          0,
          undefined,
          0.98,
          !moving && cargo === undefined ? Math.max(0, Math.sin(t * 0.51 + i)) * 1.41 : 0,
          undefined,
          steps
        )
      }
    }
  }
  private villageLife(state: State, t: number) {
    const m = this.land.march,
      r = state.realm
    if (!m || !r) return
    const season = this.land.season.value
    for (const { home } of m.nobles.houses) {
      const v = r.visits[home],
        [x, z] = m.places[home].at
      if (!v.known || (this.eye.x - x) ** 2 + (this.eye.z - z) ** 2 > this.range + 1500) continue
      const danger = r.attack?.place === home && r.attack.arrives <= state.tick
      const burnt = v.burnt > state.tick
      if (!danger) {
        const p: Point = [x + 1.07, z + 1.68]
        const q: Point = [x + 0.09, z + 2.36]
        if (!burnt) {
          this.who = personKey(Group.hamlet, home)
          this.draw(
            p,
            2.38,
            t,
            0,
            home + 7,
            undefined,
            undefined,
            0,
            undefined,
            0.97,
            Math.max(0, Math.sin(0.81 * t + home)) * 1.69
          )
          this.who = personKey(Group.hamlet, home, 1)
          this.draw(q, -0.171, t, 0, home + 3, undefined, 4)
        }
        const walks: Point[] = [
          [x - 1.42, z + 0.74],
          [x - 0.86, z + 0.85],
          [x - 0.78, z + 1.53],
          [x - 0.37, z + 2.37],
          [x + 0.26, z + 3.16],
          [x + 1.84, z + 3.34],
        ]
        const f = (t * 0.193 + home * 0.16) % 2
        this.who = personKey(Group.hamlet, home, 2)
        this.walk(walks, f > 1 ? 2 - f : f, t, home + 41, f > 1, f < 1 ? (burnt ? 0 : 4) : undefined)
        this.who = personKey(Group.hamlet, home, 3)
        if (v.claimed && !burnt) this.draw([x - 1.72, z + 2.23], 1.27, t, 0.046, home + 5)
        this.who = 0
      }
      if (danger || burnt || season === 3) continue
      m.crofts.forEach((f, i) => {
        if (f.place !== home) return
        const cycle = (t * (f.crop === 'apple' ? 0.1 : 0.076) + i * 0.861) % 2
        const sign = cycle > 1 ? -1 : 1
        const pos = furrow(f, ((cycle > 1 ? 2 - cycle : cycle) - 0.5) * 4.37, 0)
        const angle = sign * Math.PI * 0.5 - f.angle
        const harvest = f.crop !== 'apple' && f.crop !== 'cabbage' && season !== 0
        this.who = personKey(Group.croft, i)
        this.draw(
          pos,
          angle,
          t,
          0.402,
          11 + i,
          undefined,
          f.crop === 'apple' && season === 2 ? 4 : undefined,
          0,
          undefined,
          0.978,
          0,
          harvest ? 'sickle' : undefined
        )
      })
    }
  }
  update(
    state: State,
    tick: number,
    dt: number,
    eye: T.Vector3,
    far: number,
    craft: number,
    visibility?: Aperture,
    cast = false
  ) {
    this.group.view = visibility?.view
    this.group.sunlight = cast ? visibility?.sunlight : undefined
    this.group.mirror = visibility?.reflected
    this.eye.copy(eye)
    this.range = (far + 3) ** 2
    this.finery = [17, 26, 38, 53][craft] ** 2
    for (const part of this.parts) part.reset()
    this.crowd.length = 0
    const t = tick * 0.1
    this.frameNo++
    this.span = Math.min(dt, 0.4)
    this.clock += this.span
    this.pulse = clamp((tick - this.lastTick) * 0.1, 0, 0.6)
    this.lastTick = tick
    this.roster.size = 0
    this.refreshPaths(state)
    this.commons(state, t)
    if (this.land.lanes.length) this.neighbours(state, t)
    if (state.realm) this.villageLife(state, t)
    if (state.realm?.feast) this.celebrate(state, tick)
    for (const id of this.carriages.keys())
      if (!state.realm?.wagons.some(w => w.quest.id === id)) this.carriages.delete(id)
    if (state.realm?.parish.people) this.walkToChurch(state.realm.parish.people, t, tick - state.tick, dt)
    else this.party = undefined
    for (const w of state.realm?.wagons ?? []) this.haul(w, t, tick - state.tick, dt)
    this.wander.forEach(({ path, distance, speed, offset }, i) => {
      const phase = ((t * speed) / distance + offset) % 2
      const way = phase < 1 ? phase : 2 - phase
      // One by one they reach a doorstep and stay in. A few carry a lantern.
      const late = i % 4 === 1
      if (way < 0.03 || way > 0.97) this.asleep[i] = Number(!late && this.night > 0.42 + (i % 5) * 0.06)
      const who = personKey(Group.walker, i)
      if (this.asleep[i] && !this.roster.guest(who)) return
      this.who = who
      this.lit = this.night > 0.5
      const old = i % 5 === 3
      this.walk(path, way, t, i, phase > 1, undefined, old ? 0.8 : 1, old ? this.elders[(i >> 2) % 2] : undefined)
    })
    state.towns.forEach((town, side) => {
      town.buildings.forEach((b, i) => {
        if (!b || b.disruption || !b.travel || b.path.length < 2) return
        const n = i * 10 + outfits(b.kind, i)
        const who = personKey(Group.worker, side * 1000 + i)
        this.who = who
        const d = clamp(1 - (b.left + state.tick - tick) / b.duration)
        const goods = b.kind === 'kiln' && b.doing === 1 ? 8 : freight[b.kind]
        if (b.phase === 'delivering') this.walk(this.steps[side][i], 1 - d, t, n, true, goods)
        if (b.phase === 'returning')
          this.walk(
            this.steps[side][i],
            d,
            t,
            n,
            false,
            b.kind === 'mill' ? 2 : b.kind === 'bakery' ? 3 : b.kind === 'mason' ? 13 : undefined
          )
        if (b.phase === 'arriving') this.walk(this.steps[side][i], d, t, n, false, 0)
        const face = b.bearing ?? side * Math.PI
        if (
          b.guild &&
          b.on &&
          town.stock[4] &&
          state.realm &&
          state.realm.guilds.wares[b.guild.trade] < this.land.march!.guilds.limit
        ) {
          this.who = personKey(Group.guild, side * 1000 + i)
          const worker = b.kind === 'gable' ? -entrance(i) : 0.548
          const x = worker - 0.098 * Math.sign(worker)
          const swing = Math.sin(t * 0.732 + n)
          const brewer = b.guild.trade === 0
          this.draw(
            project(b.at, face, x, b.kind === 'gable' ? 1.814 : 1.923),
            face + Math.PI + 0.127 * swing,
            t,
            0,
            n + 3,
            undefined,
            undefined,
            0,
            undefined,
            0.965,
            brewer ? Math.max(0, swing) : 0,
            brewer || swing < -0.48 ? undefined : 'hammer'
          )
        }
        this.who = who
        if (b.phase === 'building') {
          const a = t * 0.95
          if (b.kind === 'gable') {
            const yaw = b.bearing ?? 0
            this.draw(
              project(b.at, yaw, 0.49 * Math.sin(a), 1.52),
              yaw + Math.PI,
              t,
              0.25,
              n,
              undefined,
              undefined,
              0,
              undefined,
              1,
              0,
              'hammer'
            )
          } else this.draw([b.at[0] + Math.cos(a) * 1.851, b.at[1] + Math.sin(a) * 1.84], -a, t, 1, n)
        }
        // Without grain or orders the hands go to the hips.
        const idle = b.phase === 'waiting' || (b.phase === 'working' && !b.on)
        if (idle && b.kind !== 'house' && b.kind !== 'gable') {
          const r = radius(b.kind) + 0.24
          this.mime = Math.sin(t * 0.21 + n) > 0.2 ? 'shrug' : 'hips'
          this.draw(project(b.at, face, 0.76, r), face + 0.3 * Math.sin(t * 0.37 + n), t, 0, n)
        }
        if (b.phase === 'ready' && b.kind === 'smithy') {
          this.draw(
            project(b.at, face, 0.83, 1.63),
            face + 2.4,
            t,
            0,
            n,
            undefined,
            undefined,
            0,
            undefined,
            1,
            0,
            'hammer'
          )
        }
        if (b.phase === 'working' && b.on && b.kind === 'fisher') {
          const yaw = b.bearing ?? 0
          const turn = 0.24 * Math.sin(t * 0.13 + n)
          this.draw(
            project(b.at, yaw, 0.12, 4.47),
            yaw + turn,
            t,
            0,
            n,
            undefined,
            undefined,
            0,
            undefined,
            1,
            0,
            'rod'
          )
        } else if (b.phase === 'working' && b.on && b.kind !== 'house') {
          const a = Math.sin(t * 0.81 + n),
            dx = 0.14 + a * 0.443 + side * Math.PI
          const r = radius(b.kind) * 0.798
          const job = labour[b.kind]
          const bearing = (b.bearing ?? side * Math.PI) + dx - side * Math.PI
          this.draw(
            [b.at[0] + Math.sin(bearing) * r, b.at[1] + Math.cos(bearing) * r],
            bearing + Math.PI,
            t,
            0.37,
            n,
            undefined,
            undefined,
            0,
            undefined,
            1,
            0,
            job
          )
        }
      })
      if (town.envoy > 0) {
        const path: Point[] = [
          [-2, 1.8],
          [5.3, 1.95],
          [11, 2.5],
          [21, 2.5],
          [26.7, 3.05],
          [34, 3.2],
          [38.6, 10.4],
        ]
        for (let i = 0; i < 3; i++) {
          this.who = personKey(Group.envoy, side, i)
          this.walk(path, clamp(1 - town.envoy / this.envoyTicks - i * 0.023), t, 5 + i, false, i)
        }
      }
    })
    for (const id of this.poses.keys()) if (!state.squads.some(q => q.id === id && q.hp)) this.poses.delete(id)
    for (const u of state.squads) if (u.hp > 0) this.company(u, t, dt, state)
    for (const s of state.strikes) this.missile(state, s, tick)
    for (const [key, at] of this.seen) if (this.clock - at > 4) this.seen.delete(key)
    this.debris()
    this.cauldrons(state)
    this.camp(state, t)
    if (state.realm) this.master(state, t)
    this.fallen = this.fallen.filter(f => this.clock - f.born < 6)
    for (const f of this.fallen) {
      // Struck down: he topples backwards and lies still for a while.
      this.fall = 1.42 * smooth(clamp((this.clock - f.born) / 0.7)) ** 1.6
      this.herald = f.l
      this.wield = this.arms(f.u, f.l, 1, 1, 999, false, false, 0)
      this.draw(f.at, f.yaw, t, 0, f.n, f.u, undefined, 0, this.outfit(f.u.kind, f.l))
    }
    this.dropped = this.dropped.filter(f => this.clock - f.born < 30)
    for (const f of this.dropped) {
      frame(f.at[0], this.land.walk(...f.at) + 0.035, f.at[1], f.yaw, 1, -Math.PI / 2)
      this.shieldOf(f.l).emit()
    }
    this.fauna.update(state, t, dt, eye, craft, this.crowd, this)
    this.absent()
    this.ring()
    this.fumes.update(this.clock, this.span, this.group.view)
    for (const part of this.parts) part.finish()
    for (const { mark, part } of this.obscured) {
      mark.instanceMatrix = part.mesh.instanceMatrix
      mark.count = part.mesh.count
      mark.visible = mark.count > 0
    }
  }
  dispose() {
    this.shade.dispose()
    this.glow.dispose()
    for (const ink of this.inks) ink.dispose()
    this.form.dispose()
    this.fumes.dispose()
  }
}
