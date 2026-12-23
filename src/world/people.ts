import * as T from 'three'
import {
  type State,
  type Point,
  type Building,
  type Squad,
  between,
  clamp,
  length,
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
  type Kind,
} from '../state'
import { Kit } from './kit'
import { actorLayer, mirrorLayer, sunLayer, classifySphere } from './visibility'
import type { Aperture } from './stands'
import { distanceParts } from './distance'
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
import { heralds, liveryOf, night } from './liveries'
import * as M from './mischief'
import * as W from './weapons'
import * as S from './smocks'
import { marker } from './outline'
import { Fumes } from './fumes'
import { Humans } from './human'
import type { Stance } from './humanPose'
import { attire, type Attire } from './humanAttire'
import { identify } from '../folk/identity'
import { growth } from './linden'
import { tourneySword } from './fair'
import { bend, bounce, gesture as pose, Group, personKey, Roster, type Mime } from '../folk/roster'
import { outfits } from '../folk/outfits'
import { bench, dog, halo, lamp, lampGlass } from '../folk/props'
import { smooth } from './random'
import type { Pilgrims, Plots, Realm, Wagon } from '../realm'
import { crew, mason, type Pose, type Task } from './masons'
import { plot, progress } from './rising'
import { facing } from './buildingPlan'
import * as K from './sitekit'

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
  spot = new T.Vector3(),
  ember = new T.Vector3(),
  hull = new T.Box3(),
  push: [number, number, number] = [0, 0, 0]
const flames = [0xffc65a, 0xff9a3a, 0xff7424]
/** A burning roof, with what the painter needs to know about the house. */
interface Burn {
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
interface Wain {
  cart: Part
  sacks: Part
  yoke: Part
}
const axis = (rx: number, ry: number, rz: number, x: number, y: number, z: number) =>
  spot.set(x, y, z).applyEuler(turn.set(rx, ry, rz))
const lerp3 = (a: V3, b: V3, k: number): V3 => [mix(a[0], b[0], k), mix(a[1], b[1], k), mix(a[2], b[2], k)]
const into = (since: number, a: number, b: number, w = 5) =>
  smooth(clamp((since - a) / w)) * (1 - smooth(clamp((since - b) / w)))
/** Height of the pitch kettle over the castle gate. */
const CASTLE_GATE = 2.6
/** Ticks a missile is in the air. */
const flight = (arm: string) => (arm === 'arrow' ? 6 : arm === 'bolt' ? 4 : arm === 'ball' ? 5 : 1)
// Compose joints directly. Object3D would convert every joint quaternion
// back to Euler angles, although only its matrix goes to the instance.
const offsetMatrix = new T.Matrix4(),
  offsetPosition = new T.Vector3(),
  offsetScale = new T.Vector3(),
  offsetRotation = new T.Quaternion(),
  offsetAngles = new T.Euler(),
  base = new T.Object3D(),
  matrix = new T.Matrix4(),
  seat = new T.Vector3()

/** Articulated parts are re-used, one instanced draw per distinct part. */
const down = new T.Vector3(0, -1, 0),
  bone = new T.Vector3()
/** Distant figures keep the whole pose together, including hands, armour
 * and weapons. Capture before culling so a newly visible pass has all parts. */
class Figure {
  x = 0
  y = 0
  z = 0
  yaw = 0
  scale = 1
  drop = 0
  frame = -1
  phase = -1
  valid = false
  skin?: Float32Array
  clothes?: Wardrobe
  dress?: Attire
  load?: number
  seated = false
  far = false
  flags = 0
  count = 0
  readonly delta = new T.Matrix4()
  readonly parts: Part[] = []
  readonly transforms: T.Matrix4[] = []
  save(part: Part) {
    const i = this.count++
    this.parts[i] = part
    ;(this.transforms[i] ??= new T.Matrix4()).copy(matrix)
  }
  play(x: number, y: number, z: number, yaw: number) {
    if (yaw !== this.yaw) {
      // Moving children and a turning column keep their current heading.
      const turn = this.delta.makeRotationY(yaw - this.yaw)
      turn.setPosition(
        offsetPosition
          .set(-this.x, -this.y, -this.z)
          .applyMatrix4(turn)
          .add(offsetScale.set(x, y, z))
      )
      for (let i = 0; i < this.count; i++) {
        matrix.multiplyMatrices(turn, this.transforms[i])
        this.parts[i].submit()
      }
      return
    }
    const dx = x - this.x,
      dy = y - this.y,
      dz = z - this.z
    this.delta.makeTranslation(dx, dy, dz)
    for (let i = 0; i < this.count; i++) {
      const e = matrix.copy(this.transforms[i]).elements
      e[12] += dx
      e[13] += dy
      e[14] += dz
      this.parts[i].submit()
    }
  }
}

export class Cast extends T.Group {
  recording?: Figure
  direct = 0
  shade = 0
  reflected = 0

  figure(x: number, y: number, z: number, r: number) {
    this.direct = this.view ? classifySphere(this.view, x, y, z, r) : 1
    this.shade = this.sunlight ? classifySphere(this.sunlight, x, y, z, r) : -1
    // Far off nobody makes out a figure in the ripples.
    this.reflected =
      this.mirror && (x - this.eye.x) ** 2 + (z - this.eye.z) ** 2 < 900
        ? classifySphere(this.mirror, x, y, z, r)
        : -1
    if (this.direct >= 0 || this.shade >= 0 || this.reflected >= 0) return true
    this.endFigure()
    return false
  }
  endFigure() {
    this.recording = undefined
    this.direct = this.shade = this.reflected = 0
  }

  view?: T.Frustum
  sunlight?: T.Frustum
  mirror?: T.Frustum
  readonly eye = new T.Vector3()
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
    if (this.casts) distanceParts(m)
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
    offsetMatrix.compose(offsetPosition, offsetRotation, offsetScale)
    this.place()
  }
  private place() {
    matrix.multiplyMatrices(base.matrix, offsetMatrix)
    this.parent.recording?.save(this)
    this.submit()
  }
  submit() {
    const { view, sunlight, mirror, direct, shade, reflected } = this.parent
    if (direct === 0 || shade === 0 || reflected === 0)
      bounds.copy(this.geometry.boundingSphere!).applyMatrix4(matrix)
    if (direct > 0 || (direct === 0 && (!view || view.intersectsSphere(bounds)))) this.insert(this.mesh)
    if (this.casts && (shade > 0 || (shade === 0 && sunlight?.intersectsSphere(bounds))))
      this.insert((this.sunlight ??= this.batch(sunLayer)))
    if (reflected > 0 || (reflected === 0 && mirror?.intersectsSphere(bounds)))
      this.insert((this.reflected ??= this.batch(mirrorLayer)))
  }
  emit(x = 0, y = 0, z = 0, rx = 0, ry = 0, rz = 0, s = 1, sy = s, sz = s) {
    if (!ry && !rz) {
      const c = rx ? Math.cos(rx) : 1,
        a = rx ? Math.sin(rx) : 0
      offsetMatrix.set(s, 0, 0, x, 0, sy * c, -sz * a, y, 0, sy * a, sz * c, z, 0, 0, 0, 1)
      this.place()
      return
    }
    offsetPosition.set(x, y, z)
    offsetRotation.setFromEuler(offsetAngles.set(rx, ry, rz))
    offsetScale.set(s, sy, sz)
    this.put()
  }
  joint(x: number, y: number, z: number, endX: number, endY: number, endZ: number, length: number) {
    offsetPosition.set(x, y, z)
    const v = bone.set(endX - x, endY - y, endZ - z)
    const d = v.length()
    if (d < 1e-5) return
    offsetScale.set(1, d / length, 1)
    offsetRotation.setFromUnitVectors(down, v.multiplyScalar(1 / d))
    this.put()
  }
}
/** A company's figure for the outline mask (outline.ts), never in the picture itself. */
class Mark {
  readonly mesh: T.InstancedMesh
  constructor(
    parent: T.Object3D,
    private readonly view: Cast,
    geometry: T.BufferGeometry,
    material: T.Material
  ) {
    if (!geometry.boundingSphere) geometry.computeBoundingSphere()
    this.mesh = new T.InstancedMesh(geometry, material, 32)
    this.mesh.instanceMatrix.setUsage(T.DynamicDrawUsage)
    this.mesh.count = 0
    this.mesh.frustumCulled = false
    this.mesh.visible = false
    this.mesh.layers.set(2)
    parent.add(this.mesh)
  }
  emit() {
    const m = this.mesh
    bounds.copy(m.geometry.boundingSphere!).applyMatrix4(base.matrix)
    if (this.view.view && !this.view.view.intersectsSphere(bounds)) return
    if (m.count === m.instanceMatrix.count) {
      const array = new Float32Array(m.count * 32)
      array.set(m.instanceMatrix.array)
      m.dispose()
      m.instanceMatrix = new T.InstancedBufferAttribute(array, 16).setUsage(T.DynamicDrawUsage)
    }
    m.setMatrixAt(m.count++, base.matrix)
  }
  finish() {
    const m = this.mesh
    m.visible = m.count > 0
    if (!m.visible) return
    m.instanceMatrix.clearUpdateRanges()
    m.instanceMatrix.addUpdateRange(0, m.count * 16)
    m.instanceMatrix.needsUpdate = true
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
  if (!tilt) {
    const c = Math.cos(yaw) * s,
      a = Math.sin(yaw) * s
    base.matrix.set(c, 0, a, x, 0, s, 0, y, -a, 0, c, z, 0, 0, 0, 1)
    return
  }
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
const fetches: Partial<Record<Building['kind'], number>> = {
  mill: 2,
  bakery: 3,
  mason: 13,
  brewery: 2,
  press: S.Load.Grapes,
  tannery: S.Load.Hides,
  weaver: S.Load.Wool,
}
/** Coat, face and apron of the new trades: two of each, the second often a woman. */
const smocks: Partial<Record<Kind, { c: number; n: [number, number]; apron?: number; head?: Role }>> = {
  sawmill: { c: 0x6b5a45, n: [2, 4] },
  hops: { c: 0x5d6b3a, n: [0, 6] },
  brewery: { c: 0x7a5a3a, n: [3, 8], apron: 0xe9dfc8 },
  tavern: { c: 0x7a2e2a, n: [8, 1], apron: 0xf1e6cc },
  vineyard: { c: 0x5e4660, n: [6, 0] },
  sheepfold: { c: 0x8a7b64, n: [2, 4], head: 'pilgrim' },
  hunter: { c: 0x3f5232, n: [2, 0] },
  tannery: { c: 0x5f5446, n: [2, 8], apron: 0x5a3520 },
  weaver: { c: 0x3e5a7a, n: [1, 7] },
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

/** Which way the door looks: towards the last bend of the road outside. */
function door(b: Building) {
  const road = b.path,
    r = radius(b.kind)
  for (let i = road.length - 1; i >= 0; i--)
    if (dist(road[i], b.at) > r) return Math.atan2(road[i][0] - b.at[0], road[i][1] - b.at[1])
  return b.bearing ?? 0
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

/** What a mason has in his arms at this moment of his task. */
function shown(q: Pose) {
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
function stance(task: Task, q: Pose, t: number, n: number): Body {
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

/** Skinned people posed per frame by quality; past it only the near ones. */
const HUMAN_BUDGET = [0, 60, 110, 160]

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
  private form: T.BufferGeometry
  /** Side 0, side 1, then the same for chosen companies. */
  private outlines: Mark[]
  /** Bodies of companies that show their outline behind solid things. */
  private readonly inked = new Map<Part, number>()
  /** The selected companies, set by the app before every update. */
  chosen: readonly number[] = []
  readonly fauna: Fauna
  /** Everyone in view, because beasts shy away from people. */
  private readonly crowd: number[] = []
  private shields: Part[]
  private loads: Part[]
  private goods: Part[]
  private craft: Record<
    | 'saw'
    | 'paddle'
    | 'jug'
    | 'cup'
    | 'knife'
    | 'crook'
    | 'scraper'
    | 'yarn'
    | 'horse'
    | 'vat'
    | 'beam'
    | 'skeins'
    | 'bowl'
    | 'spoon'
    | 'empty'
    | 'ladle'
    | 'loaf'
    | 'table',
    Part
  > & { shawls: Part[] }
  private cloaks: Part[]
  private readonly garbs = new Map<string, Wardrobe>()
  private coats = false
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
  private lastSnapshot?: State
  private steps: Point[][][] = []
  readonly roster = new Roster()
  /** Seconds on the painter's clock. It also runs while the game is paused. */
  clock = 0
  night = 0
  /** Rain from the sky painter (`air.rain`), 0 to 1. */
  rain = 0
  /** Where the court linden stands, and the queue before the castle kitchen. */
  linden: Point | null = null
  breadline: readonly Point[] = []
  /** How much people shelter: rain, or snow by the rules. */
  private wet = 0
  /** Too wet, too cold or too dark to sit outside. */
  private indoors = false
  /** The tavern is open while everybody drinks inside. */
  private tapping = false
  cheering = 0
  hovered = 0
  speaker = 0
  frameNo = 0
  private span = 0
  private pulse = 0
  private lastTick = 0
  private poseClock = 0
  private readonly figures = new Map<number, Figure>()
  // What the next figure is about to be. Cleared again by every draw.
  private who = 0
  private small = false
  private seated = false
  private lit = false
  private mime?: Mime
  private elders: Wardrobe[]
  private vogt: Wardrobe
  private props: { bench: Part; lamp: Part; glass: Part; dog: Part; tail: Part; paw: Part }
  private glow: ReturnType<typeof halo>
  private flame = new T.MeshBasicMaterial({ color: new T.Color(2.3, 1.2, 0.36) })
  private marks: T.Mesh[]
  private spots: Spot[] = []
  private asleep = new Uint8Array(32)
  private make: Make
  private readonly outfits = new Map<string, Wardrobe>()
  private readonly dyed = new Map<string, Part>()
  readonly fumes: Fumes
  /** Skinned people from scripts/people, once loaded; the parts below stay for
   * the lowest quality and until then. */
  readonly humans: Humans
  private rec?: Stance
  private useHumans = false
  private humansAsked = false
  private humanBudget = 0
  /** on the plainer qualities only the near become skinned people */
  private humansFar = false
  private readonly folk = new Map<number, Attire | null>()
  private card?: Parameters<typeof identify>[2]
  private war: Record<string, Part>
  /** The models of the houses, by town * 1000 + site, for roofs on fire. */
  readonly roofs = new Map<number, T.Object3D>()
  private readonly seat: Point = [0, 0]
  private readonly burns = new Map<number, Burn>()
  private readonly wains = new Map<number, Wain>()
  private wain: { id: number; at: Point; yaw: number; tell: boolean; opened: number } | null = null
  private train: { at: Point; yaw: number; walked: number; speed: number } | null = null
  private readonly glows = new Float32Array(48)
  private glowCount = 0
  private helpers?: Wardrobe[]
  private merchant?: Wardrobe
  private herald = 0
  private readonly seen = new Map<string, number>()
  private readonly pours = new Map<string, number>()
  private chips: { x: number; y: number; z: number; vx: number; vy: number; vz: number; born: number }[] = []
  private masters: Wardrobe[] = []
  private wield?: Wield
  private crouch = 0
  private stoop = 0
  /** Feet on boards or a ladder at this height instead of the ground, for the next figure only. */
  private perch = NaN
  /** Rungs climbed: both feet on the ladder, lifted in turn. Negative on the ground. */
  private climbing = -1
  private tools?: Record<'hammer' | 'mallet' | 'trowel' | 'peg' | 'block' | 'beam' | 'shingles' | 'mortar', Part>
  /** Head raised (positive) or lowered for the next figure only. */
  private gaze = 0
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
    this.humans = new Humans(this.group)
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
      glass: new Part(this.group, lampGlass().geometry(), this.flame, 16),
      dog: make(body, 4),
      tail: make(tail, 4),
      paw: make(paw, 16),
    }
    this.parts.push(this.props.glass)
    const glow = halo()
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
    // Each company also goes into the outline mask, as one plain figure
    // per soldier. Only its hidden part gets a thin line (outline.ts).
    this.group.add(this.colours)
    const shape = new Kit()
    shape.cylinder(0, 0.348, 0, 0.129, 0.135, 0.355, Cream, 8)
    shape.blob(0, 0.87, 0, 0.093, 0.119, 0.1, Cream)
    for (const s of [-1, 1]) {
      shape.cylinder(s * 0.061, 0.05, 0, 0.046, 0.054, 0.336, Cream, 7)
      shape.cylinder(s * 0.151, 0.419, 0, 0.038, 0.049, 0.297, Cream, 7)
    }
    this.form = shape.geometry()
    this.outlines = [0, 1, 2, 3].map(i => new Mark(this.colours, this.group, this.form, marker(i % 2, i > 1)))
    this.guards.forEach((w, side) => this.inked.set(w.body, side))
    this.shields = [0, 1].map(s => make(shield(s), 42))
    this.loads = [0, 1, 2, 3, 4, 5, 6].map(i => make(cargo(i), 75))
    this.goods = Array.from({ length: S.loads }, (_, i) => make(S.load(S.Load.Boards + i), 40))
    this.craft = {
      saw: make(S.saw(), 8),
      paddle: make(S.paddle(), 8),
      jug: make(S.jug(), 32),
      cup: make(S.jug(true), 32),
      knife: make(S.knife(), 8),
      crook: make(S.crook(), 8),
      scraper: make(S.scraper(), 8),
      yarn: make(S.yarn(), 8),
      horse: make(S.bench('horse'), 8),
      vat: make(S.bench('vat'), 8),
      beam: make(S.bench('beam'), 8),
      skeins: make(S.bench('skeins'), 8),
      shawls: [0x6b5a48, 0x4e5a66, 0x7a6a50].map(c => make(S.shawl(c), 64)),
      bowl: make(S.bowl(), 16),
      spoon: make(S.spoon(), 4),
      empty: make(S.bowl(false), 16),
      ladle: make(S.ladle(), 4),
      loaf: make(S.loaf(), 12),
      table: make(S.breadTable(), 2),
    }
    this.cloaks = [0x7a2e2a, 0x3e5a7a, 0x6b5a3a].map(c => make(S.cloak(c), 80))
    this.tools = {
      hammer: make(K.hammer(), 16),
      mallet: make(K.mallet(), 8),
      trowel: make(K.trowel(), 16),
      peg: make(K.peg(), 8),
      block: make(K.block(), 16),
      beam: make(K.beam(), 16),
      shingles: make(K.shingles(), 16),
      mortar: make(K.mortar(), 16),
    }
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
    const sacks = M.loot(),
      barrels = M.casks(),
      tied = M.stump()
    Object.assign(this.war, {
      torch: make(M.torch(), 8),
      empty: make(sacks.empty, 8),
      full: make(sacks.full, 8),
      shut: make(barrels.shut, 12),
      unshut: make(barrels.open, 12),
      lid: make(barrels.lid, 12),
      peek: make(barrels.peek, 2),
      rule: make(M.rule(), 2),
      stump: make(tied.stump, 2),
      bonds: make(tied.bonds, 2),
      pail: make(M.pail(), 16),
      rafters: make(M.rafters(), 4),
      sausages: make(M.sausages(), 2),
    })
  }
  /** Upload shared geometry on the loading stage. Keep all live instance
   * buffers untouched and clip these temporary meshes before rasterization. */
  primeInfantry(stage: T.Scene, depth: T.Material) {
    const parts = [
      ...this.guards.flatMap(g => [g.body, ...g.heads]),
      ...this.pikes,
      ...this.shields,
      ...Object.values(this.limbs[1]),
    ]
    for (const geometry of [this.form, ...parts.map(p => p.mesh.geometry)]) {
      const mesh = new T.Mesh(geometry, depth)
      mesh.frustumCulled = false
      mesh.position.y = -20
      stage.add(mesh)
    }
  }
  /** How many soldiers went into the outline mask this frame. */
  get outlined() {
    let n = 0
    for (const m of this.outlines) n += m.mesh.count
    return n
  }
  /** Lamplight that moves: where, and how wide it falls. */
  private readonly torches: [number, number, number][] = []
  private pool(x: number, z: number, size: number) {
    this.torches.push([x, z, size])
  }
  /** The ground takes the nearest of them into its own paint. */
  private shine() {
    const { torches: lit, eye } = this,
      { pools } = this.land
    const far = ([x, z]: [number, number, number]) => (x - eye.x) ** 2 + (z - eye.z) ** 2
    if (lit.length > pools.value.length) lit.sort((a, b) => far(a) - far(b))
    pools.value.forEach((p, i) => {
      const l = lit[i]
      if (l) p.set(l[0], l[1], 4 / l[2] ** 2)
      else p.set(0, 0, 0)
    })
    lit.length = 0
  }
  /** A company's soldier into the outline mask, in the current frame. */
  private outline(u: Squad, body: Part) {
    const side = this.inked.get(body)
    if (side !== undefined) this.outlines[side + (this.chosen.includes(u.id) ? 2 : 0)].emit()
  }
  /** Things in a lord's colours, made the first time they are needed. */
  private dye(key: string, kit: () => Kit, max = 16) {
    let part = this.dyed.get(key)
    if (!part) this.dyed.set(key, (part = this.make(kit(), max)))
    return part
  }
  /** The clothes of a company, by its kind and its lord. */
  private outfit(kind: Troop, l: number, marked = true): Wardrobe {
    const plain = kind === 'spear' || kind === 'bow' || kind === 'ram' || kind === 'rider'
    if (plain && l < 2) return this.guards[l]
    const key = kind + ':' + l + (marked ? '' : '~')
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
        ? h.dark
          ? ['hood', 'hood', 'hood']
          : ['pot', undefined, 'hood']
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
    // Nobody has noticed the night visitors yet: no outline through walls.
    if (marked) this.inked.set(w.body, l > 0 ? 1 : 0)
    this.outfits.set(key, w)
    return w
  }
  // Solve the elbow from the shoulder and the actual grip. The preferred
  // bend points out and back, then gets projected perpendicular to the arm.
  // This keeps a hand on its shaft or basket even halfway through a blow.
  private armouredLimb(armoured: boolean, d: number, x: number, y: number, z: number) {
    if (this.rec) return this.rec.hand(d, x, y, z)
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
    if (this.rec) return this.rec.foot(d, x, hipHeight + vertical, z, -z * lift * 21 + pitch, lift)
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
    travelled?: number,
    infantry = false
  ) {
    const { who, small, seated, lit, wield, crouch, stoop, fall, crest, gaze, perch, climbing } = this
    let mime = this.mime,
      since = 9
    this.who = 0
    this.small = this.seated = this.lit = false
    this.mime = this.wield = this.crest = undefined
    this.crouch = this.stoop = this.fall = this.gaze = 0
    this.perch = NaN
    this.climbing = -1
    const perched = !Number.isNaN(perch)
    const guest = who && this.roster.guests.length ? this.roster.guest(who) : undefined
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
    const y = perched ? perch : soldier?.entrance ? this.land.soldierY(soldier) : this.land.walk(p[0], p[1])
    const distance = (this.eye.x - p[0]) ** 2 + (this.eye.z - p[1]) ** 2 + (this.eye.y - y - 0.53) ** 2
    if (distance > this.range) return
    this.crowd.push(p[0], p[1])
    const scale = size * (small ? 0.64 : 1) * (soldier ? 1.071 + 0.021 * (n % 3) : 0.923 + 0.029 * (n % 4))
    if (who) this.roster.add(who, p[0], y, p[1], yaw, scale * (seated ? 0.79 : small ? 1.06 : 1), n)
    // Keep selection and avoidance live. Cull before choosing attire,
    // solving limbs or building even the shadow disc. A wield callback
    // may also emit particles at a distant fire and must still run.
    if ((!wield || infantry) && !lit && !tool) {
      if (!this.group.figure(p[0], y + 0.55, p[1], 3.5 * Math.max(1, scale))) return
    }
    if (!mime && !soldier && this.clock < this.cheering && !seated && load === undefined && !tool) {
      mime = 'cheer'
      t = this.clock + n * 0.37
    }
    const clothes = costume ?? (soldier ? this.guards[soldier.side] : this.bodies[n % this.bodies.length])
    const tourney = clothes.role === 'champion'
    const guard = clothes.armoured ?? (!!soldier || tourney)
    const rec = this.humane(who, n, clothes, soldier, costume, small, distance)
    let sample: Figure | undefined
    if (
      distance >= 20 ** 2 &&
      who &&
      who !== this.humans.focus &&
      !guest &&
      !fall &&
      !tool &&
      !lit &&
      (!wield || infantry)
    ) {
      sample = this.figures.get(who)
      if (!sample) this.figures.set(who, (sample = new Figure()))
      // Fast beats and weapon swings retain the higher rate. At rest
      // breathing and gestures need fewer fresh poses than a running gait.
      const rate = soldier || pace > 0 ? (distance < 32 ** 2 ? 20 : distance < 48 ** 2 ? 15 : 12) : 10
      const phase = Math.floor(this.poseClock * rate + ((who * 17) % 31) / 31)
      const far = distance > this.finery
      const flags = soldier ? (soldier.mail ? 1 : 0) | (soldier.shield ? 2 : 0) | (soldier.routed ? 4 : 0) : 0
      const previous = sample.frame
      sample.frame = this.frameNo
      if (
        sample.valid &&
        previous === this.frameNo - 1 &&
        sample.phase === phase &&
        sample.scale === scale &&
        sample.clothes === clothes &&
        sample.dress === rec?.attire &&
        sample.load === load &&
        sample.seated === seated &&
        sample.far === far &&
        sample.flags === flags
      ) {
        sample.play(p[0], y, p[1], yaw)
        this.group.endFigure()
        if (soldier) {
          frame(p[0], y - sample.drop * scale, p[1], yaw, scale)
          this.outline(soldier, clothes.body)
        }
        if (rec) {
          rec.x = p[0]
          rec.y = y
          rec.z = p[1]
          rec.scale = scale
          this.humans.commit(this.eye, sample)
        }
        return
      }
      sample.valid = !rec
      sample.phase = phase
      sample.x = p[0]
      sample.y = y
      sample.z = p[1]
      sample.yaw = yaw
      sample.scale = scale
      sample.clothes = clothes
      sample.dress = rec?.attire
      sample.load = load
      sample.seated = seated
      sample.far = far
      sample.flags = flags
      sample.count = 0
      this.group.recording = sample
    }
    const breathing = Math.sin(t * 2.9 + n * 1.72)
    // In rain and storm people hurry: shorter, quicker steps, head down.
    const hurry = this.wet > 0.35 && !soldier && !seated && pace > 0.3 && clothes.role !== 'guard' ? 1 : 0
    const reach = (clothes.skirt ? 0.142 : 0.174) * (1 - 0.24 * hurry)
    const phase = (travelled === undefined ? t * 9.85 : (travelled * tau) / (4 * reach * scale)) + n * 2.7
    const step = Math.sin(phase),
      lift = Math.cos(phase)
    const stride = reach * pace * (Math.asin(step) * 0.525 + step * 0.175)
    const drop = 1.169 * stride * stride + crouch
    const swing = tool ? Math.max(0, Math.sin(t * 4.8 + n)) ** 0.45 : 0
    this.rec = rec
    if (sample) sample.drop = drop
    const distant = !rec && distance > this.finery && !guest && !seated && clothes.distant
    frame(p[0], y + 0.034, p[1], yaw)
    this.shadow.emit(0, 0, 0, 0, 0, 0, 0.607, 0.6, 0.495)
    const hop = mime ? bounce(mime, t) : 0
    frame(p[0], y - drop * scale + hop * scale - (seated ? 0.187 : 0) + fall * 0.06, p[1], yaw, scale, -fall)
    if (rec) Object.assign(rec, { x: p[0], y, z: p[1], yaw, scale, fall, hop, look: n, seated, distance })
    if (soldier) this.outline(soldier, clothes.body)
    if (lit) {
      this.pool(p[0], p[1], 3.4)
      this.props.lamp.emit(-0.183, 0.4, 0.08)
      this.props.glass.emit(-0.183, 0.4, 0.08)
    }
    if (distant) {
      distant.emit()
      for (const d of [1, -1]) {
        this.kit.distantArm.emit(0.144 * d, shoulderHeight, 0, -0.139 - d * stride * 1.79)
        this.kit.distantLeg.emit(0.063 * d, hipHeight, 0, -d * stride * (clothes.skirt ? 0.78 : 2.25))
      }
      // From afar the hand cart does without its turning wheels.
      if (load === 12 || load === 13) {
        this.war.cart.emit()
        if (load === 12) this.war.block.emit()
      } else if (load !== undefined) this.burden(load).emit()
      this.group.endFigure()
      return
    }
    const walking = Math.min(1, pace)
    if (seated && rec) for (const d of [1, -1]) rec.foot(d, 0.085 * d, 0.047 + drop, 0.231, 0, 0)
    else if (seated)
      for (const d of [1, -1]) {
        this.kit.thigh.joint(0.064 * d, hipHeight, 0, 0.081 * d, hipHeight - 0.013, 0.199, strideLength)
        this.kit.boot.joint(0.081 * d, hipHeight - 0.013, 0.199, 0.085 * d, hipHeight - 0.208, 0.231, 0.199)
        this.kit.shoe.emit(0.085 * d, hipHeight - 0.208, 0.231, 0, d * 0.21)
      }
    else if (climbing >= 0)
      // On the rungs: both feet ahead, lifted one after the other.
      for (const d of [1, -1])
        this.plant(
          d,
          d * 0.085,
          0.1 * (0.5 + 0.5 * Math.sin(climbing * Math.PI + (d > 0 ? 0 : Math.PI))),
          drop,
          0,
          !!clothes.skirt,
          0
        )
    else
      for (const d of [1, -1]) {
        const up = 0.069 * walking * Math.max(0, d * lift) ** 1.39
        let slant = 0,
          pitch = 0
        if (!soldier?.entrance && !perched && distance < 22 * 22) {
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
    if (clothes.skirt && !seated && !rec) {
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
        : load === 12 || load === 13 || load === S.Load.Cloth
          ? 0.013
          : load === S.Load.Boards || load === S.Load.Wool || load === S.Load.Leather
            ? 0.06
            : 0.119) +
      stoop +
      0.085 * hurry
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
    // A hood or a cloth over the head against rain and snow. The new people
    // bring their own.
    const sheltered = this.wet > 0.35 && !soldier && (!costume || costume.role === 'citizen')
    if (!rec) {
      if (!soldier && !costume && (this.land.season.value === 3 || (sheltered && n % 2 === 0))) this.gear.hood.emit()
      else if (sheltered) this.craft.shawls[n % 3].emit()
      if (this.coats && !soldier && (!costume || costume.role === 'citizen')) this.cloaks[n % 3].emit()
      clothes.body.emit(0, 0, 0, 0, 0, 0, 1, 1 + breathing * 0.0045, 1 + breathing * 0.006)
    }
    const look = 0.146 * Math.sin(t * 0.86 + n * 4.708) + 0.049 * Math.sin(t * 1.24 + n)
    const nod =
        0.041 * breathing - 0.74 * lean + (tool ? 0.126 : 0) + (mime ? 0.055 * Math.sin(t * 7.1) * settle : 0) - gaze,
      turn = look * (guard ? 0.79 : 1) * (1 - 0.7 * settle),
      tip = -sway * 0.46 + (mime === 'think' ? 0.13 * settle : 0)
    if (rec) Object.assign(rec, { nod, turn, tip, lean, sway, breathing, drop, walking })
    else
      clothes.heads[n % clothes.heads.length].emit(
        0,
        neckHeight + 0.003 * breathing,
        0.005,
        nod,
        turn,
        tip,
        small ? 1.31 : 1
      )
    if (!rec) crest?.emit(0, neckHeight + 0.003 * breathing, 0.005, nod, turn, tip)
    if (load !== undefined && load !== 12 && load !== 13) this.burden(load).emit()
    // Whoever carries a weapon or a tool talks with the other hand.
    const free = tool || soldier || lit ? -1 : 1
    if (soldier?.mail && !rec) this.kit.mail.emit()
    const hands = wield?.(strike, breathing, step * pace, lean, drop, distance > this.finery)
    for (const d of [1, -1]) {
      const advance = step * pace
      let x = d * 0.173,
        y = 0.388 + 0.024 * advance * advance,
        z = 0.041 - d * 0.118 * advance
      const x0 = x,
        y0 = y,
        z0 = z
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
      // a hand sent somewhere by a tool, weapon or shield grips
      const grip = x !== x0 || y !== y0 || z !== z0
      if (gesture > 0 && !tourney) {
        x = d * (0.191 + 0.081 * Math.sin(gesture))
        z = (costume ? 0.28 : 0.242) * Math.sin(gesture)
        y = 0.717 - 0.274 * Math.cos(gesture * 1.24)
      } else if (load === 4 || load === 6) {
        x = 0.096 * d
        y = 0.605
        z = 0.092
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
      } else if (load === S.Load.Boards || load === S.Load.Wool || load === S.Load.Leather) {
        if (d === 1) {
          x = 0.15
          y = 0.75
          z = load === S.Load.Boards ? 0.08 : -0.02
        }
      } else if (load === S.Load.Cloth) {
        x = 0.17 * d
        y = 0.5
        z = 0.2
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
      if (rec) rec.held[d > 0 ? 0 : 1] = !!(held || load !== undefined || (d === 1 && (tool || lit)) || grip)
      this.armouredLimb(guard, d, x, y, z)
    }
    this.group.endFigure()
    if (rec) {
      this.humans.commit(this.eye, sample)
      this.rec = undefined
    }
  }
  /** Ordinary grown townsfolk become skinned people: the card decides
   * whether it is a man or a woman, children and the old stay as they were. */
  private humane(
    who: number,
    n: number,
    clothes: Wardrobe,
    soldier?: Squad,
    costume?: Wardrobe,
    small = false,
    distance = 0
  ) {
    if (!this.useHumans) return undefined
    // a whole army far off would cost too much: past the budget the distant
    // stay the old small figures (docs/LEISTUNG.md)
    if (distance > this.finery && (!this.humansFar || this.humans.used >= this.humanBudget)) return undefined
    if (this.humans.used >= this.humanBudget && distance > 144) return undefined
    const vogt = !!costume && costume === this.vogt,
      master = !!costume && this.masters.includes(costume)
    if (!soldier && !vogt && !master && (clothes.role !== 'citizen' || clothes.armoured)) return undefined
    // soldiers by livery and place in the company, not by the townsfolk's key
    const id = soldier ? -100000 - this.herald * 1000 - n : who || -1 - n
    let dress = this.folk.get(id)
    if (dress === undefined && soldier) {
      const h = heralds[this.herald]
      // robbers and night visitors in what they have, the rest in padded coats
      dress = attire(n, false, '', id, 'grown', h.ragged || h.dark ? undefined : 'soldier', h.coat)
      this.folk.set(id, dress)
    } else if (dress === undefined && (vogt || master)) {
      const female = master && this.masters.indexOf(costume!) === 3
      dress = attire(n, female, '', who || n, 'grown', vogt ? 'vogt' : 'master', vogt ? 0x5a2a5c : undefined)
      this.folk.set(id, dress)
    } else if (dress === undefined) {
      let p: ReturnType<typeof identify> | undefined
      try {
        p = who && this.card ? identify(who, n, this.card) : undefined
      } catch {
        p = undefined
      }
      const age =
        small || p?.age === 'child' ? 'child' : p?.age === 'old' || this.elders.includes(costume!) ? 'old' : 'grown'
      dress = attire(n, p ? p.female : n % 2 === 1, p?.craft, who, age)
      this.folk.set(id, dress)
    }
    if (!dress) return undefined
    const s = this.humans.stance
    s.reset()
    s.kind = dress.female ? 1 : 0
    s.attire = dress
    s.key = who
    return s
  }

  // These are the painter's routes, replaced by refreshPaths after a build.
  // Position, facing, lane offset and step phase share the same distances.
  private readonly routes = new WeakMap<Point[], number[]>()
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
    let lengths = this.routes.get(path)
    if (!lengths) {
      lengths = [0]
      for (let i = 1; i < path.length; i++) lengths.push(lengths[i - 1] + dist(path[i - 1], path[i]))
      this.routes.set(path, lengths)
    }
    const distance = lengths[lengths.length - 1]
    const point = (t: number): Point => {
      const u = clamp(t) * distance
      for (let i = 1; i < path.length; i++) {
        if (u <= lengths[i])
          return between(path[i - 1], path[i], (u - lengths[i - 1]) / Math.max(0.0001, lengths[i] - lengths[i - 1]))
      }
      return [...path[path.length - 1]]
    }
    const p = point(d),
      q = point(d + (back ? -0.024 : 0.024))
    const yaw = Math.atan2(q[0] - p[0], q[1] - p[1])
    // Keep back loads on the outside of the lane, tapering into each doorway.
    const offset = load !== undefined && load < 7 ? 0.36 : n % 2 === 0 ? 0.266 : 0.141
    const lane = offset * smooth(clamp((Math.min(d, 1 - d) * distance) / 0.869))
    p[0] += Math.cos(yaw) * lane
    p[1] -= Math.sin(yaw) * lane
    this.draw(p, yaw, t, scale, n, undefined, load, 0, costume, 1, 0, undefined, (back ? 1 - d : d) * distance)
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
    const dy = stride * 0.015 * Math.sin(phase)
    // the rider as a skinned person: pelvis in the saddle, his own legs
    const ground = (nose + rear) * 0.5 + 0.017 + rise
    const distance = (this.eye.x - p[0]) ** 2 + (this.eye.z - p[1]) ** 2 + (this.eye.y - ground - 1.2) ** 2
    const rec = this.humane(0, rank, this.outfit('rider', l), u, undefined, false, distance)
    const sc = 1.088,
      pelvis = 0.5,
      root = 1.19 + dy - pelvis * sc
    if (rec) seat.set(0, root, 0).applyMatrix4(base.matrix)
    this.shadow.emit(0, 0.025 - rise, 0, 0, 0, 0, 1.08, 1, 1.98)
    gait(h, this.land, t + offset, phase, stride, fast ? 'canter' : 'trot')
    h.rider.emit(0, dy)
    if (!rec) h.legs.emit(0, dy)
    if (u.mail && !rec) h.mail.emit(0, dy)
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
    const turn = (0.097 * Math.sin(t * 0.86 + offset) + 0.081 * (rank === 1 ? -1 : rank === 2 ? 1 : 0)) * (1 - couch)
    if (rec) {
      Object.assign(rec, { x: seat.x, y: seat.y + pitch * 0.06, z: seat.z, yaw, scale: sc, fall: -pitch, look: rank })
      Object.assign(rec, { mount: pelvis, lean, turn, nod: -lean * 0.76, walking: 0, drop: 0, distance })
      // boots in the stirrups, the lance fist and the rein hand, in the
      // rider's own frame
      for (const d of [1, -1]) rec.foot(d, (d * 0.35) / sc, (0.82 - root) / sc, 0.04 / sc, 0, 0)
      rec.hand(1, LANCE_GRIP[0] / sc, (LANCE_GRIP[1] + dy - root) / sc, LANCE_GRIP[2] / sc)
      rec.hand(-1, -0.07 / sc, (1.2 + dy - root) / sc, 0.2 / sc)
      rec.held[0] = rec.held[1] = true
      this.humans.commit(this.eye)
    }
    const hip = 1.183 + dy,
      scale = 1.088,
      waist = 0.453
    base.matrix.multiply(matrix.makeTranslation(0, hip, -0.03))
    base.matrix.multiply(matrix.makeRotationX(lean))
    base.matrix.multiply(matrix.makeScale(scale, scale, scale))
    base.matrix.multiply(matrix.makeTranslation(0, -waist, 0))
    const clothes = this.outfit('rider', l)
    this.outline(u, clothes.body)
    if (rec) return
    clothes.body.emit()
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
    // Thieves and fire-raisers come as companies of the enemy.
    const plot = s.realm?.plots?.current
    const rogue =
      plot && (plot.kind === 'thieves' || plot.kind === 'torches') && plot.men.includes(u.id) ? plot : undefined
    const l = rogue ? night : liveryOf(s, u)
    this.herald = l
    const fight = !!u.target && !walking
    let laden = false
    if (rogue?.step === 'fleeing') for (const n of rogue.sack) laden ||= n > 0
    const fire = u.side === 0 && !fight && !rogue && !engine(u.kind) ? this.burnNear(u.at) : undefined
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
      if (rogue && !mounted) {
        const fleeing = rogue.step === 'fleeing'
        this.stoop = laden ? 0.2 : fleeing ? 0.1 : 0.38
        this.wield = this.prowl(rogue.kind === 'torches', laden, rogue.step === 'busy', u.id * 3 + i)
        this.draw(
          p,
          face,
          t,
          walking ? (fleeing ? 1.35 : 0.8) : 0.013,
          u.id * 3 + i,
          u,
          undefined,
          0,
          this.outfit('spear', night, rogue.seen),
          1,
          0,
          undefined,
          pose.walk
        )
        continue
      }
      if (mounted) {
        this.roster.add(this.who, p[0], this.land.walk(p[0], p[1]), p[1], pose.yaw, 2.05, u.id * 3 + i)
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
        const y = this.land.walk(p[0], p[1])
        frame(p[0], y, p[1], face + Math.PI / 2)
        this.war.log.emit(0, 0, -0.05)
        this.seated = true
        this.mime = Math.sin(t * 0.37 + u.id + i * 2) > 0.3 ? 'talk' : undefined
        pace = 0
      }
      const stoop = (u.routed ? 0.34 : 0) - 0.14 * flinch
      this.stoop = stoop
      if (fire && !walking) {
        // Close to a burning roof the men throw water instead.
        face = Math.atan2(fire.cx - p[0], fire.cz - p[1])
        this.wield = this.douse(fire, u.id * 3 + i)
      } else this.wield = this.arms(u, l, i, role, beat, fight, walking, stoop)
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
        gun ? undefined : pose.walk,
        !fire && !camp && !drill && !gun && !lift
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
    if (load >= S.Load.Boards) return this.goods[load - S.Load.Boards]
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
  /** True in the frame the painter's clock passes a beat of `rate` per second. */
  private every(rate: number, phase = 0) {
    return Math.floor(this.clock * rate + phase) !== Math.floor((this.clock - this.span) * rate + phase)
  }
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
        if (this.every(1.7, h)) this.fumes.steam(this.clock, hinge[0], y + 0.17, hinge[1])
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
    const ground = (p: Point) => this.land.walk(p[0], p[1])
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
      if (this.every(3, i * 0.37))
        this.fumes.puff(this.clock, p[0], y + 0.12, p[1], [0, 0.4, 0], 0.5, 0.14, 0.26, 0xffb050, 0.85, true, 2)
      if (this.every(1.2, i * 0.29))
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
  /** Night visitors: a torch held high, or a sack, rolled up under the arm
   * on the way in and bulging on the back on the way out. */
  private prowl(torch: boolean, laden: boolean, busy: boolean, n: number): Wield {
    return (_, breathing, advance) => {
      if (torch) {
        const reach = busy ? 1 : 0,
          sway = 0.04 * Math.sin(this.clock * 2.3 + n)
        const g: V3 = [0.15, mix(0.62, 0.52, reach) + 0.01 * breathing, mix(0.17, 0.3, reach) + sway * 0.5]
        const rx = mix(0.25, 1.05, reach) + sway
        this.war.torch.emit(g[0], g[1], g[2], rx, 0, -0.1)
        const v = axis(rx, 0, -0.1, 0, M.flame, 0)
        spot.set(g[0] + v.x, g[1] + v.y, g[2] + v.z).applyMatrix4(base.matrix)
        this.torchlight(spot.x, spot.y, spot.z, n)
        return [g, [-0.16, 0.44 + 0.02 * advance, 0.18]]
      }
      if (laden) {
        this.war.full.emit(0.07, 0.77, -0.03, 1, 0, -0.15)
        return [
          [0.09, 0.74, 0.07],
          [0, 0.7, 0.1],
        ]
      }
      this.war.empty.emit(-0.17, 0.5, 0.03, 0, 1.4, 0)
      const feel = busy ? 0.05 * Math.sin(this.clock * 6 + n) : 0
      return [
        [0.15, 0.47 + feel, 0.22],
        [-0.16, 0.48, 0.05],
      ]
    }
  }
  /** The flame of a torch, its smoke, and later its light on the ground. */
  private torchlight(x: number, y: number, z: number, n: number) {
    const f = Math.sin(this.clock * 19 + n) * Math.sin(this.clock * 7.7 + n * 2)
    this.fumes.glow(this.clock, x, y + 0.03, z, 0.1 + 0.025 * f, 0xffb347, 0.95)
    this.fumes.glow(this.clock, x, y + 0.09, z, 0.07 + 0.02 * f, 0xff6a1e, 0.8)
    if (this.night > 0.3) this.fumes.glow(this.clock, x, y, z, 0.6 + 0.08 * f, 0xff8a3a, 0.2 * this.night)
    if (this.every(5, n * 0.13)) {
      push[0] = 0
      push[1] = 0.5
      push[2] = 0
      this.fumes.puff(this.clock, x, y + 0.12, z, push, 1.6, 0.05, 0.3, 0x2b2622, 0.5, false, 0.8, 0.3)
    }
    if (this.glowCount < 16) {
      this.glows.set([x, z, f], this.glowCount * 3)
      this.glowCount++
    }
  }
  /** The fire nearest to a company, if it is close enough to fight. */
  private burnNear(at: Point) {
    for (const r of this.burns.values()) if (!r.out && (at[0] - r.cx) ** 2 + (at[1] - r.cz) ** 2 < 81) return r
    return undefined
  }
  /** Raise the pail, swing it and throw the water on the roof. */
  private douse(r: Burn, n: number): Wield {
    return () => {
      const c = (this.clock * 0.7 + n * 0.23) % 1
      const swing = smooth(c < 0.6 ? c / 0.6 : 1 - (c - 0.6) / 0.4)
      const g: V3 = [0.02, mix(0.38, 0.74, swing), mix(0.16, 0.34, swing)]
      this.war.pail.emit(g[0], g[1], g[2], -1.7 * clamp((swing - 0.75) / 0.25) * (c < 0.6 ? 1 : 0))
      if (this.every(0.7, n * 0.23 + 0.4)) this.splash(r)
      return [
        [g[0] + 0.08, g[1], g[2]],
        [g[0] - 0.08, g[1], g[2]],
      ]
    }
  }
  private splash(r: Burn) {
    this.onRoof(r, 0.15)
    for (let i = 0; i < 5; i++) {
      push[0] = (Math.random() - 0.5) * 0.8
      push[1] = 0.3 + Math.random() * 0.6
      push[2] = (Math.random() - 0.5) * 0.8
      this.fumes.puff(this.clock, ember.x, ember.y, ember.z, push, 0.6, 0.08, 0.3, 0xd6e4ec, 0.6, false, 2.5)
    }
    push[0] = push[2] = 0
    push[1] = 0.4
    const steam = this.night > 0.3 ? 0x8b8580 : 0xf1efe9
    for (let i = 0; i < 2; i++)
      this.fumes.puff(
        this.clock + i * 0.2,
        ember.x,
        ember.y + 0.1,
        ember.z,
        push,
        2.6,
        0.3,
        1.1,
        steam,
        0.45,
        false,
        0.6,
        0.35
      )
  }
  /** A random point on the roof of a burning house, into `ember`. The
   * ridge may run either way, so take the higher of the two gables: the
   * point is never inside the roof. */
  private onRoof(r: Burn, lift = 0.06, spread = 1) {
    const u = r.u * (1 - spread) + (Math.random() * 2 - 1) * spread,
      v = r.v * (1 - spread) + (Math.random() * 2 - 1) * spread
    const ridge = 1 - Math.min(Math.abs(u), Math.abs(v))
    return ember.set(r.cx + u * r.hx, r.eave + (r.top - r.eave) * ridge + lift, r.cz + v * r.hz)
  }
  /** Fires on roofs, the bucket line and the charred roof that remains. */
  private blazes(state: State, plots: Plots | undefined, t: number) {
    const town = state.towns[0]
    for (const b of plots?.blazes ?? []) {
      let r = this.burns.get(b.site)
      if (!r || r.at[0] !== b.at[0] || r.at[1] !== b.at[1])
        this.burns.set(b.site, (r = this.kindle(state, b.site, b.at)))
      r.heat = b.heat
      r.lit = this.clock
      r.out = 0
    }
    for (const [site, r] of this.burns) {
      const house = town.buildings[site]
      if (r.lit !== this.clock && !r.out) r.out = this.clock
      if (!house || house.at[0] !== r.at[0] || house.at[1] !== r.at[1] || (r.out && !house.disruption)) {
        this.burns.delete(site)
        continue
      }
      if ((this.eye.x - r.cx) ** 2 + (this.eye.z - r.cz) ** 2 > this.range) continue
      if (r.out) this.charred(r)
      else this.burn(r, t)
    }
  }
  private kindle(state: State, site: number, at: Point): Burn {
    const house = state.towns[0].buildings[site]!
    const model = this.roofs.get(site)
    const ground = this.land.walk(...at),
      reach = radius(house.kind)
    const box = model ? hull.setFromObject(model) : null
    const top = box ? box.max.y : ground + 2.2
    // The nearest water: the well in the market or the shore.
    let water: Point = [at[0] + (homes[0][0] - at[0]) * 0.3, at[1] + (homes[0][1] - at[1]) * 0.3],
      best = 1e9
    for (const b of state.towns[0].buildings)
      if (b?.kind === 'market' && built(b) && dist(b.at, at) < best) {
        best = dist(b.at, at)
        water = b.at
      }
    for (let d = 2; d < Math.min(best, 16); d += 1) {
      let found = false
      for (let k = 0; k < 6 * d && !found; k++) {
        const a = (k / (6 * d)) * tau
        const p: Point = [at[0] + Math.sin(a) * d, at[1] + Math.cos(a) * d]
        if (this.land.zone(...p) === 4) {
          water = p
          found = true
        }
      }
      if (found) break
    }
    const l = Math.max(0.01, dist(at, water)),
      dx = (water[0] - at[0]) / l,
      dz = (water[1] - at[1]) / l
    const from = reach + 0.5,
      to = Math.max(from + 1.5, Math.min(l - 0.7, from + 6))
    const line = [0, 1, 2, 3].map((i): Point => {
      const k = from + ((to - from) * i) / 3,
        side = (i % 2 ? 0.16 : -0.16) * (i ? 1 : 0)
      return [at[0] + dx * k - dz * side, at[1] + dz * k + dx * side]
    })
    return {
      heat: 0,
      at,
      cx: box ? (box.min.x + box.max.x) / 2 : at[0],
      cz: box ? (box.min.z + box.max.z) / 2 : at[1],
      hx: box ? ((box.max.x - box.min.x) / 2) * 0.62 : reach * 0.6,
      hz: box ? ((box.max.z - box.min.z) / 2) * 0.62 : reach * 0.6,
      top,
      eave: ground + (top - ground) * 0.55,
      ground,
      yaw: model?.rotation.y ?? 0,
      line,
      lit: 0,
      out: 0,
      u: Math.random() - 0.5,
      v: Math.random() - 0.5,
      flame: 0,
      smoke: 0,
      spark: 0,
      steam: 0,
    }
  }
  private burn(r: Burn, t: number) {
    const h = r.heat / 100,
      c = this.clock,
      dt = this.span
    // Big soft flares overlap into a glowing mass where it caught and
    // spread with the heat; small quick tongues leap out of it.
    const spread = 0.3 + 0.7 * h
    for (r.flame += dt * (26 + 60 * h); r.flame >= 1; r.flame--) {
      this.onRoof(r, 0.1, spread)
      const tongue = Math.random() < 0.35
      push[0] = (Math.random() - 0.5) * 0.15
      push[1] = tongue ? 1.6 + h + Math.random() * 0.5 : 0.7 + 0.5 * h
      push[2] = (Math.random() - 0.5) * 0.15
      const size = tongue ? 0.16 + 0.12 * h : (0.4 + 0.45 * h) * (0.7 + 0.6 * Math.random())
      this.fumes.puff(
        c,
        ember.x,
        ember.y,
        ember.z,
        push,
        tongue ? 0.45 : 0.5 + Math.random() * 0.3,
        size,
        size * (tongue ? 0.2 : 0.45),
        flames[tongue ? 0 : 1 + ((Math.random() * 2) | 0)],
        tongue ? 0.9 : 0.5,
        true,
        1.2
      )
    }
    // Smoke, dark by day and lit from below by the fire at night.
    const lit = this.night > 0.3
    for (r.smoke += dt * (1.5 + 4 * h); r.smoke >= 1; r.smoke--) {
      this.onRoof(r)
      push[0] = push[2] = 0
      push[1] = 0.6 + 0.4 * h
      this.fumes.puff(
        c,
        ember.x,
        r.top + 0.1,
        ember.z,
        push,
        4 + Math.random() * 2,
        0.5 + 0.4 * h,
        1.8 + 1.6 * h,
        lit
          ? [0x6a4a3a, 0x5a4438, 0x4a3a32][(Math.random() * 3) | 0]
          : [0x1c1916, 0x2b2622, 0x3a342e][(Math.random() * 3) | 0],
        lit ? 0.6 : 0.85,
        false,
        0.5,
        0.45
      )
    }
    for (r.spark += dt * (3 + 12 * h); r.spark >= 1; r.spark--) {
      this.onRoof(r)
      push[0] = (Math.random() - 0.5) * 1.2
      push[1] = 1.6 + Math.random() * 1.2
      push[2] = (Math.random() - 0.5) * 1.2
      this.fumes.puff(c, ember.x, ember.y + 0.2, ember.z, push, 1.4, 0.035, 0.02, 0xffc56a, 1, true, 0.5, 0.6)
    }
    // The fire lights up the yard, flickering, at night much more.
    const flick = 0.8 + 0.2 * Math.sin(c * 13 + r.cx) * Math.sin(c * 7.3 + r.cz)
    if (this.night > 0.3) {
      this.pool(r.cx, r.cz, (4 + 4 * h) * flick)
    }
    // Neighbours pass pails from the water, the first throws them.
    const helpers = (this.helpers ??= [0x6a5a3a, 0x7b3f2a, 0x4f5d6b, 0x8a6f3f].map((k, i) =>
      tailor(this.make, 'citizen', k, 60 + i * 3)
    ))
    const [a, , , z] = r.line,
      along = Math.atan2(z[0] - a[0], z[1] - a[1])
    r.line.forEach((p, i) => {
      this.who = personKey(Group.worker, 7000 + i)
      if (i === 0) {
        this.wield = this.douse(r, 91)
        this.draw(p, Math.atan2(r.cx - p[0], r.cz - p[1]), t, 0, 60, undefined, undefined, 0, helpers[0])
        return
      }
      this.wield = () => {
        const ph = c * 2.2 - i * 0.9
        const g: V3 = [0.18 * Math.cos(ph), 0.44 + 0.04 * Math.abs(Math.sin(ph)), 0.2]
        this.war.pail.emit(g[0], g[1], g[2] + 0.02)
        return [
          [g[0] + 0.06, g[1], g[2]],
          [g[0] - 0.06, g[1], g[2]],
        ]
      }
      this.draw(p, along - Math.PI / 2, t, 0, 60 + i * 3, undefined, undefined, 0, helpers[i])
    })
  }
  /** After the fire: black rafters, soot and steam while the work rests. */
  private charred(r: Burn) {
    const s = clamp(Math.min(r.hx, r.hz) / 0.55, 0.6, 1.8)
    frame(r.cx, r.top - 0.32 * s, r.cz, r.yaw, s)
    this.war.rafters.emit()
    for (r.steam += this.span * 2.5; r.steam >= 1; r.steam--) {
      this.onRoof(r)
      push[0] = push[2] = 0
      push[1] = 0.35
      const soot = Math.random() < 0.3
      this.fumes.puff(
        this.clock,
        ember.x,
        ember.y,
        ember.z,
        push,
        soot ? 4 : 3,
        0.2,
        soot ? 0.7 : 1.1,
        soot ? 0x2a2420 : this.night > 0.3 ? 0x86817c : 0xe8e6e0,
        soot ? 0.5 : 0.45,
        false,
        0.6,
        0.3
      )
    }
  }
  /** An ox cart with its pennon, wheels turning over `walked` metres. */
  private oxcart(pennon: number, at: Point, yaw: number, walked: number, gait: number, t: number) {
    const h = this.hitch
    if (!h) return undefined
    let w = this.wains.get(pennon)
    if (!w) {
      const k = M.wagon(pennon)
      this.wains.set(
        pennon,
        (w = { cart: this.make(k.cart, 2), sacks: this.make(k.sacks, 2), yoke: this.make(k.yoke, 2) })
      )
    }
    const sx = Math.sin(yaw),
      sz = Math.cos(yaw)
    const front: Point = [at[0] + M.ox * sx, at[1] + M.ox * sz]
    const y = this.land.walk(...at),
      fy = this.land.walk(...front)
    const pitch = Math.atan2(y - fy, M.ox)
    frame(at[0], y + 0.022, at[1], yaw, 1, pitch)
    this.shadow.emit(0, 0.026, 0, 0, 0, 0, 1.66, 1, 1.56)
    w.cart.emit()
    w.yoke.emit()
    for (const i of [-1, 1]) h.rim.emit(0.475 * i, wheelRadius, 0, walked / wheelRadius, i < 0 ? Math.PI : 0)
    const near = (this.eye.x - at[0]) ** 2 + (this.eye.z - at[1]) ** 2 < this.finery
    this.fauna.ox(front[0], fy + 0.014, front[1], yaw, walked, gait, near, t)
    // Leave the frame of the cart for the load.
    frame(at[0], y + 0.022, at[1], yaw, 1, pitch)
    return w
  }
  /** The cask merchant's wagon at the gate, and its lively barrels. */
  private casks(state: State, t: number) {
    const p = state.realm?.plots?.current
    if (p?.kind === 'casks' && p.step === 'asking') {
      if (this.wain?.id !== p.id)
        this.wain = {
          id: p.id,
          at: this.clear(state, p.at),
          yaw: Math.atan2(-1.4, -3),
          tell: p.clue === 0 || p.clue === 6,
          opened: 0,
        }
    } else if (this.wain) {
      const ours = p?.kind === 'casks' && p.id === this.wain.id
      if (ours && p.step === 'busy' && p.men.length && !this.wain.opened) this.wain.opened = this.clock
      if (!this.wain.opened && !ours) this.wain = null
      else if (this.wain.opened && this.clock - this.wain.opened > 45) this.wain = null
    }
    const w = this.wain
    if (!w || (this.eye.x - w.at[0]) ** 2 + (this.eye.z - w.at[1]) ** 2 > this.range) return
    if (!this.oxcart(0x8a7b5c, w.at, w.yaw, 0, 0, t)) return
    // A barrel rocks now and then. Only when the story gives it away does
    // a lid lift on a pair of eyes, and then more often.
    const period = w.tell ? 4.2 : 17
    const c = (this.clock + w.id * 1.7) / period,
      k = Math.floor(c),
      into = (c - k) * period
    // Eight stand on the bed, four on top of them, where they can be seen.
    const pick = 8 + ((k * 3 + 1) % 4),
      peek = w.tell && k % 2 === 0
    const lip = M.cask
    for (let j = 0; j < 12; j++) {
      const up = j >= 8,
        x = j % 2 ? 0.14 : -0.14,
        z = up ? (j < 10 ? -0.15 : 0.15) : -0.45 + (j >> 1) * 0.3,
        y = 0.42 + (up ? lip : 0)
      if (w.opened) {
        this.war.unshut.emit(x, y, z)
        // The lids fly off one after the other and stay where they fall.
        const a = this.clock - w.opened - j * 0.07,
          f = clamp(a / 0.7),
          side = x > 0 ? 1 : -1
        const gx = x + side * (0.6 + ((j * 0.37) % 0.5)),
          gz = z + (((j * 0.61) % 0.6) - 0.3)
        if (a < 0) this.war.lid.emit(x, y + lip, z)
        else
          this.war.lid.emit(
            mix(x, gx, f),
            mix(y + lip, 0.01, f) + 1.1 * f * (1 - f),
            mix(z, gz, f),
            f * (3 + j),
            0,
            f * (1.4 + j * 0.3) * (f < 1 ? 1 : 0.2)
          )
      } else if (j === pick && into < 1.3) {
        if (peek) {
          const lift = 0.1 * Math.sin(clamp(into / 1.3) * Math.PI)
          this.war.unshut.emit(x, y, z)
          this.war.peek.emit(x, y + lip - 0.01 + lift * 0.6, z)
          this.war.lid.emit(x, y + lip + lift, z, 0.25 * lift * 10)
        } else {
          const rock = 0.1 * Math.sin(into * 14) * (1 - into / 1.3)
          this.war.shut.emit(x, y, z, rock, 0, rock * 0.6)
        }
      } else this.war.shut.emit(x, y, z)
    }
    if (w.opened) return
    const sx = Math.sin(w.yaw),
      sz = Math.cos(w.yaw)
    this.who = personKey(Group.driver, 9100 + w.id)
    this.mime = Math.sin(t * 0.7) > 0.2 ? 'talk' : undefined
    this.draw(
      [w.at[0] + 0.75 * sz + 0.9 * sx, w.at[1] - 0.75 * sx + 0.9 * sz],
      w.yaw,
      t,
      0,
      41,
      undefined,
      undefined,
      0,
      (this.merchant ??= tailor(this.make, 'citizen', 0x7a4f2a, 41))
    )
  }
  /** The nearest spot by the gate where a cart fits between the houses. */
  private clear(state: State, at: Point): Point {
    let best = at,
      room = -1e9
    for (let d = 0; d < 7; d += 0.5)
      for (let k = 0, n = d ? Math.ceil(d * 6) : 1; k < n; k++) {
        const a = (k / n) * tau
        const p: Point = [at[0] + Math.sin(a) * d, at[1] + Math.cos(a) * d]
        if (this.land.zone(...p) === 4) continue
        let gap = 1.2 - d * 0.15
        for (const b of state.towns[0].buildings)
          if (b) gap = Math.min(gap, dist(b.at, p) - radius(b.kind) - (b.kind === 'farm' ? 3 : 0))
        for (const u of state.squads) if (u.hp > 0) gap = Math.min(gap, dist(u.at, p) - 1.6)
        if (gap > room + 0.05) {
          room = gap
          best = p
        }
      }
    return best
  }
  /** The kidnapped master builder, tied to a stump in the robbers' camp. */
  private hostage(state: State, t: number) {
    const p = state.realm?.plots?.current
    if (p?.kind !== 'hostage') return
    const r = state.realm!
    if ((this.eye.x - p.at[0]) ** 2 + (this.eye.z - p.at[1]) ** 2 > this.range) return
    const who = this.builder(r)
    if (!who) return
    // The guards stand at the fire. He sits a little apart from them.
    let gx = 0,
      gz = 1,
      near = 6
    for (const u of state.squads) {
      const d = dist(u.at, p.at)
      if (u.side !== 0 && u.hp > 0 && d < near) {
        near = d
        gx = d > 0.01 ? (p.at[0] - u.at[0]) / d : 0.6
        gz = d > 0.01 ? (p.at[1] - u.at[1]) / d : 0.8
      }
    }
    const away = near < 6 ? Math.max(0, 2.6 - near) : 0
    const at: Point = this.seat
    at[0] = p.at[0] + gx * away
    at[1] = p.at[1] + gz * away
    const huts = p.place !== null ? (this.land.march?.places[p.place]?.at ?? at) : at
    const face = Math.atan2(huts[0] - at[0], huts[1] - at[1]) + 0.5
    frame(at[0], this.land.walk(...at), at[1], face)
    this.war.stump.emit(0, 0, -0.03)
    // He has opinions about every hut. He points them out with his rule.
    this.seated = true
    this.wield = (_, breathing) => {
      this.war.bonds.emit()
      const wave = Math.sin(t * 2.3),
        g: V3 = [0.17, 0.5 + 0.06 * wave + 0.01 * breathing, 0.24 + 0.04 * Math.sin(t * 1.7)]
      this.war.rule.emit(g[0], g[1], g[2], -0.35 + 0.25 * wave, -0.5, 0)
      return [g, [-0.18, 0.48 + 0.09 * Math.max(0, Math.sin(t * 1.9 + 1)), 0.2]]
    }
    this.who = personKey(Group.worker, 990)
    this.draw(at, face, t, 0, who.n, undefined, undefined, 0, who.w, 1.04)
    // The bandit next to him has heard enough.
    const sx = Math.sin(face),
      sz = Math.cos(face)
    this.wield = () => [
      [0.1, 0.87, 0.01],
      [-0.1, 0.87, 0.01],
    ]
    this.stoop = 0.06
    this.who = personKey(Group.worker, 991)
    this.draw(
      [at[0] - 0.8 * sz - 0.35 * sx, at[1] + 0.8 * sx - 0.35 * sz],
      face + 0.9,
      t,
      0,
      7,
      undefined,
      undefined,
      0,
      this.outfit('spear', night)
    )
  }
  /** The enemy's supply cart rolling towards his camp. */
  private supplies(state: State, t: number) {
    const c = state.realm?.plots?.convoy
    if (!c) {
      this.train = null
      return
    }
    const next = c.road[0]
    let p = this.train
    if (!p)
      p = this.train = {
        at: [c.at[0], c.at[1]],
        yaw: next ? Math.atan2(next[0] - c.at[0], next[1] - c.at[1]) : 0,
        walked: 0,
        speed: 0,
      }
    const d = dist(p.at, c.at),
      k = d > 3 ? 1 : 1 - Math.exp(-this.span * 4)
    const moved = d > 3 ? 0 : d * k
    p.at[0] = mix(p.at[0], c.at[0], k)
    p.at[1] = mix(p.at[1], c.at[1], k)
    p.walked += moved
    p.speed = mix(p.speed, moved / Math.max(this.span, 0.001), 1 - Math.exp(-this.span * 3))
    if (d > 0.02) {
      const aim = Math.atan2(c.at[0] - p.at[0], c.at[1] - p.at[1])
      p.yaw += Math.atan2(Math.sin(aim - p.yaw), Math.cos(aim - p.yaw)) * (1 - Math.exp(-this.span * 5))
    }
    if ((this.eye.x - p.at[0]) ** 2 + (this.eye.z - p.at[1]) ** 2 > this.range) return
    // The guards march where the rules put the convoy. The cart rolls ahead of them.
    const sx = Math.sin(p.yaw),
      sz = Math.cos(p.yaw)
    const at = this.seat
    at[0] = p.at[0] + sx * 2.4
    at[1] = p.at[1] + sz * 2.4
    const gait = clamp(p.speed / 0.5)
    const w = this.oxcart(heralds[2 + c.lord].coat, at, p.yaw, p.walked, gait, t)
    if (!w) return
    w.sacks.emit()
    this.war.sausages.emit()
    this.who = personKey(Group.driver, 9200)
    this.draw([at[0] - 0.643 * sz + 1.693 * sx, at[1] + 0.643 * sx + 1.693 * sz], p.yaw, t, gait, 4)
  }
  /** Coat, apron and hat of a worker of the new trades. */
  private garb(kind: Kind, i: number) {
    const g = smocks[kind]
    if (!g) return undefined
    const j = i % 2,
      key = kind + j
    let w = this.garbs.get(key)
    if (!w) {
      const n = g.n[j],
        k = new Kit(),
        skirt = new Kit(),
        head = new Kit()
      garment(k, 'citizen', g.c, n, skirt)
      if (g.apron !== undefined && n % 2 === 0) S.apron(k, g.apron, false)
      visage(head, g.head ?? 'citizen', g.c, n)
      w = {
        role: 'citizen',
        body: this.make(k, 12),
        skirt: skirt.empty ? undefined : this.make(skirt, 12),
        heads: [this.make(head, 12)],
        distant: this.make(distantVillager(g.c, n), 12),
      }
      this.garbs.set(key, w)
    }
    return w
  }
  /** The work of the new trades in front of their houses: sawing, cutting,
   * stirring, scraping, winding yarn, minding sheep and pouring. */
  private labour(b: Building, face: number, t: number, n: number, garb: Wardrobe) {
    const c = this.craft,
      r = radius(b.kind),
      beat = t + n * 0.7,
      ground = (p: Point) => this.land.walk(p[0], p[1])
    if ((this.eye.x - b.at[0]) ** 2 + (this.eye.z - b.at[1]) ** 2 > this.range) return
    let at: Point,
      yaw = face + Math.PI
    if (b.kind === 'sawmill') {
      const p = project(b.at, face, 0.95, r + 0.8)
      frame(p[0], ground(p), p[1], face)
      c.horse.emit()
      const stroke = Math.sin(beat * 5.2)
      this.wield = () => {
        const g: V3 = [0.05, 0.6, 0.16 + 0.11 * stroke]
        c.saw.emit(g[0], g[1], g[2], 0.06)
        return [g, [-0.17, 0.56, 0.32]]
      }
      this.stoop = 0.22
      // On the side of the log away from the house.
      const near = project(p, face, 0.3, 0.55),
        far = project(p, face, 0.3, -0.55),
        out = dist(near, b.at) > dist(far, b.at)
      at = out ? near : far
      yaw = out ? face + Math.PI : face
    } else if (b.kind === 'brewery') {
      const p = project(b.at, face, -0.85, r + 0.75)
      frame(p[0], ground(p), p[1], face)
      c.vat.emit()
      const a = beat * 1.6,
        x = 0.02 + 0.07 * Math.cos(a),
        z = 0.34 + 0.06 * Math.sin(a)
      this.wield = () => {
        c.paddle.emit(x, 0.78, z, -0.5, 0, 0.12 * Math.cos(a))
        return [
          [x + 0.03, 0.8, z],
          [x - 0.02, 0.64, z + 0.08],
        ]
      }
      this.stoop = 0.1
      at = project(p, face, 0, 0.62)
    } else if (b.kind === 'tannery') {
      const p = project(b.at, face, 0.9, r + 0.65),
        side = face + Math.PI / 2
      frame(p[0], ground(p), p[1], side)
      c.beam.emit()
      const s = 0.5 + 0.5 * Math.sin(beat * 2.4),
        y = 0.6 - 0.14 * s,
        z = 0.26 + 0.2 * s
      this.wield = () => {
        c.scraper.emit(0, y, z, 0.55)
        return [
          [0.14, y, z],
          [-0.14, y, z],
        ]
      }
      this.stoop = 0.28
      yaw = side
      at = project(p, side, 0, -0.3)
    } else if (b.kind === 'weaver') {
      const p = project(b.at, face, -0.9, r + 0.5)
      frame(p[0], ground(p), p[1], face)
      this.props.bench.emit()
      const q = project(p, face, 0.62, 0.05)
      frame(q[0], ground(q), q[1], face)
      c.skeins.emit()
      const a = beat * 3.1
      this.wield = () => {
        c.yarn.emit(-0.06, 0.48, 0.24)
        return [
          [0.03 + 0.05 * Math.cos(a), 0.5 + 0.05 * Math.sin(a), 0.26],
          [-0.06, 0.48, 0.24],
        ]
      }
      this.seated = true
      yaw = face
      at = project(p, face, -0.21, 0.02)
    } else if (b.kind === 'vineyard' || b.kind === 'hops') {
      // Along the rows, stopping at every stock.
      const a = face + 0.7 * Math.sin(t * 0.045 + n)
      at = project(b.at, a, 0, r * 0.8)
      yaw = a + 0.6
      const snip = Math.sin(beat * 3.3),
        vine = b.kind === 'vineyard'
      this.wield = () => {
        if (vine) this.goods[S.Load.Grapes - S.Load.Boards].emit()
        const g: V3 = [0.08 + 0.03 * snip, 0.5 + 0.03 * snip, 0.3]
        c.knife.emit(g[0], g[1], g[2], 1.2 + 0.3 * snip)
        return [g, [-0.1, 0.62, 0.33]]
      }
      this.stoop = 0.3
    } else if (b.kind === 'sheepfold') {
      const a = face + 0.5 * Math.sin(t * 0.07 + n)
      at = project(b.at, a, 0.4, r + 0.7)
      yaw = a + 0.4 * Math.sin(t * 0.23 + n)
      this.wield = () => {
        const g: V3 = [0.19, 0.56, 0.2]
        c.crook.emit(g[0], g[1], g[2], 0.08)
        return [g, null]
      }
      this.mime = Math.sin(t * 0.19 + n) > 0.6 ? 'think' : undefined
    } else if (b.kind === 'tavern') {
      // The host waits in the door with a full jug and greets whoever comes.
      at = project(b.at, face, 0.6, r + 0.45)
      yaw = face + 0.3 * Math.sin(t * 0.21 + n)
      if (this.tapping)
        for (let j = 0; j < 3; j++) {
          const v = this.visitor(b, j, t)
          if (!v || dist(v.p, at) > 1.7) continue
          yaw = Math.atan2(v.p[0] - at[0], v.p[1] - at[1])
          this.mime = 'talk'
        }
      const lift = Math.max(0, Math.sin(beat * 0.6)) ** 3
      this.wield = () => {
        const g: V3 = [0.17, 0.42 + 0.2 * lift, 0.12 + 0.18 * lift]
        c.jug.emit(g[0], g[1], g[2])
        return [g, null]
      }
    } else return
    this.draw(at, yaw, t, 0, n, undefined, undefined, 0, garb)
  }
  /** The masons on a building site, each where masons.ts puts him at this
   * moment of the build: body, hands, tool and load from his task. */
  private builders(b: Building, side: number, i: number, t: number, subtick: number, n0: number) {
    if ((this.eye.x - b.at[0]) ** 2 + (this.eye.z - b.at[1]) ** 2 > this.range) return
    if (b.waits) return
    const done = clamp(progress(b) + subtick / Math.max(1, b.duration))
    const yaw = facing(b, i, side)
    const floor = this.land.y(b.at[0], b.at[1]) + 0.035
    const c = Math.cos(yaw),
      s = Math.sin(yaw)
    // Where the one who walked here came onto the site, in the house's frame.
    const road = this.steps[side]?.[i]
    const end = road?.length ? road[road.length - 1] : undefined
    const entry: [number, number] | undefined = end && [
      c * (end[0] - b.at[0]) - s * (end[1] - b.at[1]),
      s * (end[0] - b.at[0]) + c * (end[1] - b.at[1]),
    ]
    const p = plot(b.kind)
    // The sawhorse with its log stands at the back of every site.
    const horse = project(b.at, yaw, p.horse[0], p.horse[1])
    frame(horse[0], this.land.walk(horse[0], horse[1]), horse[1], yaw)
    this.craft.horse.emit()
    for (let j = 0; j < crew(b.kind); j++) {
      const q = mason(b, i, j, done, entry)
      const at = project(b.at, yaw, q.x, q.z)
      const n = n0 + j * 4
      const height = q.perched ? floor + q.y : this.land.walk(at[0], at[1])
      if (!this.group.figure(at[0], height + 0.55, at[1], 1.6)) continue
      if (q.perched) this.perch = floor + q.y
      this.who = j === 0 ? personKey(Group.worker, side * 1000 + i) : 0
      // The swing follows masons.ts (q.n), so hearing.ts strikes with it.
      const tool = this.work(q, t, q.n)
      this.draw(
        at,
        yaw + q.yaw,
        t,
        q.pace,
        n,
        undefined,
        undefined,
        0,
        this.garb('mason', i + j) ?? undefined,
        1,
        0,
        tool,
        q.task === 'walk' ? q.travelled : undefined
      )
    }
  }
  /** Body and hands for a task. Sets stoop, crouch, gaze and the wield for
   * the next figure; returns a tool the figure code holds by itself. */
  private work(q: Pose, t: number, n: number): Tool | undefined {
    const T = this.tools!
    const k = smooth(clamp(q.since / 0.35))
    const now = stance(q.task, q, t, n),
      was = k < 1 ? stance(q.before, { ...q, since: 99, length: 1 }, t, n) : now
    this.stoop = mix(was.stoop, now.stoop, k)
    this.crouch = mix(was.crouch, now.crouch, k)
    this.gaze = mix(was.gaze, now.gaze, k)
    if (q.task === 'climb') this.climbing = q.rungs
    if (q.task === 'measure') return 'measure'
    if (q.task === 'look') {
      this.mime = Math.sin(t * 0.3 + n) > 0.2 ? 'hips' : 'think'
      return undefined
    }
    const load = shown(q)
    if (q.task === 'walk' && load === 'none' && q.tool === 'none') return undefined
    const lw = (x: number, y: number, z: number, lean: number, drop: number): V3 => {
      // From the figure's own upright frame into the leaned one the hands use.
      const h = y + drop - 0.458,
        cl = Math.cos(lean),
        sl = Math.sin(lean)
      return [x, h * cl + z * sl + 0.458, -h * sl + z * cl]
    }
    this.wield = (_strike, _breathing, advance, lean, drop) => {
      const target = (v: V3 | null) => v && lw(v[0], v[1], v[2], lean, drop)
      let right = now.right,
        left = now.left
      if (k < 1) {
        right = right && was.right ? lerp3(was.right, right, k) : right
        left = left && was.left ? lerp3(was.left, left, k) : left
      }
      // Walking with nothing but a tool: the arms swing, the tool in the right hand.
      if (q.task === 'walk' && load === 'none') right = [0.173, 0.388, 0.041 - 0.118 * advance]
      const r = target(right),
        l = target(left)
      // Loads sit between the hands or on the shoulder.
      if (load === 'stone' && r && l && (q.task !== 'climb' || !l)) {
        const m = lerp3(r, l, 0.5)
        T.block.emit(m[0], m[1] + 0.02, m[2] + 0.03, -lean)
      } else if (load === 'stone' && l) T.block.emit(l[0] + 0.02, l[1] + 0.08, l[2] - 0.03, -lean)
      if (load === 'beam' && r) {
        const across =
          q.task === 'lift' || q.task === 'set' ? 1 - smooth(clamp(Math.abs(q.since / q.length - 0.5) * 4 - 0.6)) : 0
        T.beam.emit(r[0] - 0.03, r[1] + 0.06, r[2] - 0.08, -lean, (Math.PI / 2) * across)
      }
      if (load === 'shingles' && l) T.shingles.emit(l[0] + 0.03, l[1] + 0.07, l[2] - 0.04, -lean)
      if (load === 'bucket' && r) T.mortar.emit(r[0], r[1], r[2], -lean)
      if (r && load !== 'beam' && load !== 'bucket') {
        const swing = Math.max(0, Math.sin(t * 4.8 + n)) ** 0.45
        const held = q.task === 'climb' ? 'none' : q.tool
        if (held === 'hammer' || held === 'mallet') {
          const striking = q.task === 'tap' || q.task === 'peg' || q.task === 'nail'
          const rx = striking ? (q.task === 'nail' ? 1.35 : 1.75) - 1.9 * swing : 0.35
          ;(held === 'hammer' ? T.hammer : T.mallet).emit(r[0], r[1], r[2], rx - lean)
        } else if (held === 'trowel') T.trowel.emit(r[0], r[1], r[2], 1.2 - lean)
        else if (held === 'axe')
          this.gear.axe.emit(r[0], r[1], r[2], (q.task === 'hew' ? 1.9 - 2.2 * swing : 0.3) - lean)
        else if (held === 'saw') this.craft.saw.emit(r[0], r[1], r[2], 0.06 - lean * 0.3)
        else if (held === 'hoe') this.craft.paddle.emit(r[0], r[1], r[2], -0.75 - lean)
        if (q.task === 'peg' && l) T.peg.emit(l[0], l[1], l[2], -lean)
      }
      return [r, l]
    }
    return undefined
  }
  /** Rain from the painter, snow and storms by the rules (`realm.sky`). */
  private weather(state: State) {
    const r = state.realm,
      sky = r?.sky?.kind
    const falling = sky === 'rain' || sky === 'thunder' || sky === 'snow' || sky === 'blizzard'
    const storm = sky === 'gale' || sky === 'thunder' || sky === 'blizzard'
    this.wet = Math.max(this.rain, falling ? 0.8 : 0, storm ? 0.5 : 0)
    const season = this.land.season.value,
      m = this.land.march
    // Out of doors in spring, summer and early autumn only.
    const late = season === 3 || (season === 2 && !!m && (state.tick % (m.year / 4)) / (m.year / 4) > 0.5)
    const cold = late || sky === 'snow' || sky === 'blizzard'
    this.indoors = this.wet > 0.15 || storm || cold || this.night > 0.35
    const meal = m?.borough.meal ?? 450
    this.tapping =
      !!r?.borough.round &&
      this.indoors &&
      ((this.night > 0.08 && this.night < 0.85) || state.tick % meal <= meal * 0.4)
  }
  /** A guest on the way into the tavern or home again, from the time alone.
   * Each of three comes, stays inside for a while and leaves. */
  private visitor(b: Building, j: number, t: number) {
    const period = 64,
      seed = Math.abs(b.at[0] * 3.1 + b.at[1] * 7.3) % period
    const u = ((t + seed + (j * period) / 3) / period) % 1
    if (u >= 0.16 && u <= 0.84) return null
    const face = door(b),
      r = radius(b.kind)
    const step = project(b.at, face, 0.12 * (j - 1), r + 0.15),
      away = project(b.at, face, (j === 1 ? -1 : 1) * (1.3 + 0.5 * j), r + 4.2)
    const coming = u < 0.16,
      d = coming ? u / 0.16 : (u - 0.84) / 0.16
    const from = coming ? away : step,
      to = coming ? step : away
    return {
      p: [mix(from[0], to[0], d), mix(from[1], to[1], d)] as Point,
      yaw: Math.atan2(to[0] - from[0], to[1] - from[1]),
      walked: d * dist(from, to),
    }
  }
  /** Fair weather: at most three drink in front of the tavern. Rain, cold
   * or night: they go in at the door and come out again later. */
  private inn(state: State, t: number, tick: number) {
    const round = state.realm!.borough.round
    if (!round) return
    const meal = this.land.march?.borough.meal ?? 450
    if (!(this.night > 0.08 && this.night < 0.85) && tick % meal > meal * 0.4) return
    const cup = round === 2 ? this.craft.cup : this.craft.jug
    state.towns[0].buildings.forEach((b, i) => {
      if (b?.kind !== 'tavern' || !built(b) || !b.on || b.disruption) return
      if ((this.eye.x - b.at[0]) ** 2 + (this.eye.z - b.at[1]) ** 2 > this.range) return
      if (this.tapping) {
        for (let j = 0; j < 3; j++) {
          const v = this.visitor(b, j, t)
          if (!v) continue
          this.who = personKey(Group.guest, 7000 + i * 8 + j)
          this.draw(
            v.p,
            v.yaw,
            t,
            1,
            51 + i * 7 + j * 3,
            undefined,
            undefined,
            0,
            undefined,
            1,
            0,
            undefined,
            v.walked
          )
        }
        return
      }
      const face = door(b),
        r = radius(b.kind)
      const bench = project(b.at, face, -0.75, r + 0.75)
      frame(bench[0], this.land.walk(...bench), bench[1], face)
      this.props.bench.emit()
      for (let j = 0; j < 3; j++) {
        const sit = j < 2
        const p = sit ? project(bench, face, j ? 0.24 : -0.24, 0.02) : project(bench, face, 0.05, 0.85)
        const sip = Math.max(0, Math.sin(t * 0.5 + j * 2.1)) ** 6
        this.seated = sit
        this.mime = sip < 0.05 && Math.sin(t * 0.3 + j) > 0.3 ? 'talk' : undefined
        this.wield = () => {
          const g: V3 = [0.08 + 0.09 * (1 - sip), mix(0.46, 0.79, sip), mix(0.18, 0.12, sip)]
          cup.emit(g[0], g[1], g[2], -1.3 * sip)
          return [g, null]
        }
        this.who = personKey(Group.guest, 7000 + i * 8 + j)
        this.draw(p, sit ? face : face + Math.PI, t, 0, 51 + i * 7 + j * 3)
      }
    })
  }
  /** Neighbours on the round bench under the court linden and one or two
   * at its stone table, reading the tablets. More as the tree grows. */
  private court(state: State, t: number) {
    const p = this.linden,
      r = state.realm
    if (!p || !r || this.wet > 0.3 || this.night > 0.7 || state.raid) return
    if ((this.eye.x - p[0]) ** 2 + (this.eye.z - p[1]) ** 2 > this.range) return
    let opened = 0
    for (const o of r.linden.opened) if (o > 0) opened++
    const stage = growth(opened)
    // The same turn and measures as the model in linden.ts.
    const turn = (p[0] * 7 + p[1] * 3) % tau,
      ring = [0.09, 0.16, 0.25, 0.34][stage] + 0.5
    const tx = ring + 0.72,
      tz = 0.5,
      toward = Math.atan2(tx, tz)
    const local = (x: number, z: number) => project(p, turn, x, z)
    // In the evening two or three sit together, whatever the size of the tree.
    const seats = Math.min(3, Math.max(1 + stage, this.night > 0.08 ? 2 + (stage > 1 ? 1 : 0) : 0))
    for (let k = 0; k < seats; k++) {
      const a = toward + (k === 0 ? -0.62 : k === 1 ? 0.66 : Math.PI + 0.3)
      this.seated = true
      this.mime = Math.sin(t * 0.27 + k * 2.3) > 0.25 ? 'talk' : k === 2 ? 'think' : undefined
      this.who = personKey(Group.guest, 7500, k)
      this.draw(local(Math.sin(a) * (ring + 0.06), Math.cos(a) * (ring + 0.06)), a + turn, t, 0, 33 + k * 5)
    }
    // Beyond the table, facing the trunk and the tablets on it.
    const stand = (k: number, side: number) => {
      const x = tx + Math.sin(toward) * 0.62 + Math.cos(toward) * side,
        z = tz + Math.cos(toward) * 0.62 - Math.sin(toward) * side
      this.mime = Math.sin(t * 0.21 + k) > 0.3 ? 'think' : Math.sin(t * 0.33 + k) > 0.5 ? 'talk' : undefined
      this.who = personKey(Group.guest, 7500, 4 + k)
      this.draw(local(x, z), toward + Math.PI + turn - side * 0.6, t, 0, 47 + k * 3)
    }
    stand(0, 0.12)
    if (stage > 0) stand(1, -0.42)
  }
  /** The hungry queue before the castle kitchen. The cook ladles soup into
   * the bowl of the first, the others wait and look towards the kettle. */
  private soup(state: State, t: number) {
    const q = this.breadline
    if (q.length < 3 || state.raid) return
    if ((this.eye.x - q[0][0]) ** 2 + (this.eye.z - q[0][1]) ** 2 > this.range) return
    // Undo the layout of `soupline` (marks.ts): one metre along the queue,
    // across it, and the kettle at its local origin.
    const lz: Point = [q[2][0] - q[0][0], q[2][1] - q[0][1]]
    const lx: Point = [(q[1][0] - q[0][0] - 0.5 * lz[0]) / 0.15, (q[1][1] - q[0][1] - 0.5 * lz[1]) / 0.15]
    const at = (x: number, z: number): Point => [
      q[0][0] + (x - 0.9) * lx[0] + (z - 0.75) * lz[0],
      q[0][1] + (x - 0.9) * lx[1] + (z - 0.75) * lz[1],
    ]
    const kettle = at(0, 0),
      cook = at(0.3, 0.52),
      front = at(0.82, 0.72)
    const cycle = (t / 4.6) % 1,
      dip = smooth(clamp(1 - Math.abs(cycle - 0.22) / 0.2)),
      pour = smooth(clamp(1 - Math.abs(cycle - 0.7) / 0.2))
    const toKettle = Math.atan2(kettle[0] - cook[0], kettle[1] - cook[1]),
      toBowl = Math.atan2(front[0] - cook[0], front[1] - cook[1])
    let swing = toKettle - toBowl
    swing -= Math.round(swing / tau) * tau
    this.wield = () => {
      const g: V3 = [0.15, 0.78 + 0.04 * pour - 0.05 * dip, 0.26 + 0.04 * dip]
      this.craft.ladle.emit(g[0], g[1], g[2], -0.75 * pour + 0.15 * dip)
      return [g, null]
    }
    this.who = personKey(Group.guest, 7600)
    this.draw(
      cook,
      toBowl + swing * (dip > pour ? dip : (1 - pour) * 0.3),
      t,
      0,
      26,
      undefined,
      undefined,
      0,
      this.garb('brewery', 0)
    )
    const filled = cycle > 0.78
    for (let i = 0; i < Math.min(6, q.length); i++) {
      const p = i ? q[i] : front,
        ahead = i ? q[i - 1] : cook
      const yaw = Math.atan2(ahead[0] - p[0], ahead[1] - p[1]) + (i ? 0.25 * Math.sin(t * 0.19 + i * 1.7) : 0)
      const reach = i === 0 ? 0.27 : 0.17,
        high = i === 0 ? 0.52 : 0.45
      const full = i === 0 && filled
      this.wield = () => {
        ;(full ? this.craft.bowl : this.craft.empty).emit(0, high + 0.02, reach)
        return [
          [0.07, high, reach - 0.02],
          [-0.07, high, reach - 0.02],
        ]
      }
      this.mime = i > 1 && Math.sin(t * 0.23 + i * 1.9) > 0.55 ? 'talk' : undefined
      this.who = personKey(Group.guest, 7600, 1 + i)
      // The child beside its mother looks up at the grown-ups and the steam.
      if (i === 3) {
        this.small = true
        this.gaze = 0.38 + 0.08 * Math.sin(t * 0.4)
      }
      this.draw(i === 3 ? [p[0] + lx[0] * 0.28, p[1] + lx[1] * 0.28] : p, yaw, t, 0, i === 3 ? 7 : 40 + i * 3)
    }
    // One has had his share and spoons it beside the table.
    const eater = at(1.55, 0.25),
      spoon = Math.max(0, Math.sin(t * 1.9)) ** 2
    this.wield = () => {
      this.craft.bowl.emit(-0.02, 0.5, 0.2)
      const g: V3 = [0.05, 0.52 + 0.2 * spoon, 0.2 - 0.06 * spoon]
      this.craft.spoon.emit(g[0], g[1], g[2], -0.4 - 0.9 * spoon)
      return [g, [-0.07, 0.49, 0.19]]
    }
    this.gaze = -0.18 * (1 - spoon)
    this.who = personKey(Group.guest, 7600, 8)
    this.draw(eater, Math.atan2(lx[0], lx[1]) + 0.6, t, 0, 52)
  }
  /** The parish hands out bread before the church while its work runs: a
   * table with baskets, two of the parish and a few waiting. No kettle,
   * so it never looks like the hunger kitchen. */
  private alms(state: State, t: number) {
    const r = state.realm
    if (!r?.parish || r.parish.work !== 0 || r.parish.until <= state.tick || this.night > 0.6 || state.raid) return
    const i = state.towns[0].buildings.findIndex(b => b?.kind === 'church' && built(b))
    const b = state.towns[0].buildings[i]
    if (!b || (this.eye.x - b.at[0]) ** 2 + (this.eye.z - b.at[1]) ** 2 > this.range) return
    // Before the west front, beside the portal: the path may well run out at the side.
    const face = b.bearing ?? door(b),
      table = project(b.at, face, 1.5, radius(b.kind) + 1.0)
    frame(table[0], this.land.walk(...table), table[1], face)
    this.craft.table.emit()
    const cycle = (t / 5.5) % 1,
      offer = smooth(clamp(1 - Math.abs(cycle - 0.55) / 0.25))
    for (let k = 0; k < 2; k++) {
      const giving = k === 0
      this.wield = giving
        ? () => {
            const g: V3 = [0.15, 0.6, 0.2 + 0.22 * offer]
            if (offer > 0.05) this.craft.loaf.emit(g[0], g[1] + 0.03, g[2] + 0.02)
            return [g, null]
          }
        : undefined
      this.mime = !giving && Math.sin(t * 0.3) > 0.4 ? 'talk' : undefined
      this.who = personKey(Group.guest, 7700, k)
      this.draw(
        project(table, face, k ? -0.28 : 0.22, -0.5),
        face,
        t,
        0,
        60 + k,
        undefined,
        undefined,
        0,
        this.pilgrims?.folk[k] ?? this.elders[k]
      )
    }
    for (let k = 0; k < 4; k++) {
      const p = project(table, face, 0.18 + (k % 2 ? 0.22 : -0.12) * Math.min(1, k), 0.62 + k * 0.52)
      const first = k === 0
      this.wield = first
        ? () => {
            const g: V3 = [0.14, 0.58, 0.2 + 0.12 * offer]
            if (cycle > 0.7) this.craft.loaf.emit(g[0], g[1] + 0.03, g[2])
            return [g, null]
          }
        : undefined
      this.mime = k > 1 && Math.sin(t * 0.25 + k) > 0.5 ? 'talk' : undefined
      this.who = personKey(Group.guest, 7700, 2 + k)
      this.draw(p, face + Math.PI + (k ? 0.2 * Math.sin(t * 0.17 + k) : 0), t, 0, 70 + k * 3)
    }
  }
  /** Who the master builder is, by the one the realm has engaged. */
  private builder(r: Realm) {
    const m = this.land.march
    if (r.works.master === null || !m) return undefined
    const key = m.works.masters[r.works.master]?.key
    if (!key) return undefined
    const n = key === 'gerlind' ? 3 : key === 'ulrich' ? 104 : 106
    const coat = key === 'gerlind' ? 0x6e2236 : key === 'ulrich' ? 0x3e5434 : 0x26304c
    return { n, w: (this.masters[n] ??= tailor(this.make, 'citizen', coat, n)) }
  }
  private master(state: State, t: number) {
    const r = state.realm!
    if (r.plots?.current?.kind === 'hostage') return
    const who = this.builder(r)
    if (!who) return
    const i = state.towns[0].buildings.findIndex(
      b =>
        b &&
        (b.kind === 'church' || b.kind === 'minster' || b.kind === 'castle') &&
        (!built(b) || b.masons > 0) &&
        (b.kind !== 'castle' || b.masons > 0)
    )
    const b = state.towns[0].buildings[i]
    if (!b) return
    const { n, w } = who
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
    // A snapshot is presented several times between simulation ticks.
    if (this.lastSnapshot === state) return
    this.lastSnapshot = state
    const key = state.towns
      .map(t => t.buildings.map(b => (b ? [b.kind, b.bearing, built(b), b.path].join(':') : '')).join(';'))
      .join('|')
    if (key === this.lastPaths) return
    this.lastPaths = key
    this.folk.clear()
    this.figures.clear()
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
    if (!this.group.figure(x, y + 0.22, z, 1)) return
    frame(x, y + 0.02, z, yaw)
    this.shadow.emit(0, 0, 0, 0, 0, 0, 0.34, 0.6, 0.72)
    frame(x, y + leap, z, yaw, 0.92, -leap * 2.2)
    this.props.dog.emit()
    this.props.tail.emit(0, 0.317, -0.223, 0.35, 0, 0.62 * Math.sin(t * (g?.key ? 23 : 13)))
    for (const s of [-1, 1])
      for (const e of [-1, 1])
        this.props.paw.emit(s * 0.058, 0.226, e * 0.158, pace * 0.67 * Math.sin(t * 15.5 + (s * e > 0 ? 0 : Math.PI)))
    this.group.endFigure()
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
        if (hunted || night > 0.83 || this.wet > 0.35 || !(evening || s.owner % 2 === 0)) continue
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
        if (hunted || night > 0.62 || (this.wet > 0.35 && s.kind !== 'trader')) continue
        // In the rain the trader keeps under the awning of the first stall.
        const market =
          this.wet > 0.35 && s.kind === 'trader'
            ? state.towns[Math.floor(s.owner / 1000)]?.buildings[s.owner % 1000]
            : undefined
        // Two people take turns: one talks, the other nods or laughs.
        for (let j = 0; j < 2; j++) {
          const side = j * 2 - 1,
            turn = Math.sin(t * 0.43 + s.owner) * side > 0
          // The trader and the monk are at home here, the other one is visiting.
          const host = j === 1 && s.kind !== 'gossip'
          this.who = host ? personKey(Group.worker, s.owner) : personKey(Group.gossip, s.owner, j)
          this.mime = turn ? 'talk' : Math.sin(t * 0.29 + s.owner * 2) > 0.62 ? 'laugh' : j ? 'hips' : 'think'
          let at = project(s.at, s.yaw, side * 0.36, 0),
            yaw = s.yaw - side * 1.571
          if (market) {
            // Behind the counter and just in front of it (see `stall` in houses.ts).
            const face = market.bearing ?? Math.floor(s.owner / 1000) * Math.PI,
              a = -0.54,
              k = host ? 1.92 : 1.12
            at = project(market.at, face, Math.sin(a) * k, Math.cos(a) * k)
            yaw = face + a + (host ? Math.PI : 0)
          }
          this.draw(
            at,
            yaw,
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
        if (hunted || night > 0.36 || this.wet > 0.35) continue
        // Tag: everyone runs round the same loop, the last one is "it".
        const run = (n: number): Point => {
          const a = t * 1.31 - n * 0.83 + 0.42 * Math.sin(t * 0.7 + n * 1.9)
          return project(s.at, s.yaw, 0.94 * Math.sin(a), 0.44 * Math.sin(a * 2))
        }
        for (let j = 0; j < 3; j++) {
          const a = t * 1.31 - j * 0.83 + 0.42 * Math.sin(t * 0.7 + j * 1.9)
          const p = project(s.at, s.yaw, 0.94 * Math.sin(a), 0.44 * Math.sin(a * 2))
          const dx = 0.94 * (Math.sin(a + 0.04) - Math.sin(a))
          const dz = 0.44 * (Math.sin((a + 0.04) * 2) - Math.sin(a * 2))
          this.who = personKey(Group.child, s.owner, j)
          this.small = true
          this.mime = j === 0 && Math.sin(t * 0.9) > 0.3 ? 'cheer' : undefined
          this.draw(p, s.yaw + Math.atan2(dx, dz), t, 1.16, beardless[(s.owner + j) % 6])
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
      front = this.land.walk(p[0], p[1])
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
    sunlight?: T.Frustum
  ) {
    this.group.view = visibility?.view
    this.group.sunlight = sunlight
    this.group.mirror = visibility?.reflected
    this.eye.copy(eye)
    this.group.eye.copy(eye)
    this.range = (far + 3) ** 2
    this.finery = [17, 26, 38, 53][craft] ** 2
    for (const part of this.parts) part.reset()
    this.useHumans = craft > 0 && this.humans.active
    // the people's pack only once a quality shows them, and when idle, so
    // the cold start is no longer and the plainest quality never loads it
    if (craft > 0 && !this.humansAsked) {
      this.humansAsked = true
      const go = () => void this.humans.load().catch(e => console.warn('people', e))
      setTimeout(() => ('requestIdleCallback' in window ? requestIdleCallback(go, { timeout: 4000 }) : go()), 1500)
    }
    this.humanBudget = HUMAN_BUDGET[craft]
    this.humansFar = craft >= 2
    this.card = { state, march: this.land.march ?? null, side: 0, homeName: '', night: 0 }
    this.humans.view = visibility?.view
    this.humans.sunlight = sunlight
    this.humans.mirror = visibility?.reflected
    this.poseClock += Math.max(dt, Math.abs(tick - this.lastTick) * 0.1)
    if (this.frameNo % 120 === 0)
      for (const [key, f] of this.figures) if (f.frame < this.frameNo - 1) this.figures.delete(key)
    this.humans.begin()
    for (const m of this.outlines) m.mesh.count = 0
    this.crowd.length = 0
    const t = tick * 0.1
    this.frameNo++
    this.span = Math.min(dt, 0.4)
    this.clock += this.span
    this.pulse = clamp((tick - this.lastTick) * 0.1, 0, 0.6)
    this.lastTick = tick
    this.coats = this.land.season.value === 3 && !!state.realm?.borough.coats
    this.weather(state)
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
        const goods =
          b.kind === 'kiln' && b.doing === 1
            ? 8
            : b.kind === 'sheepfold' && b.doing === 1
              ? S.Load.Hides
              : freight[b.kind]
        const garb = this.garb(b.kind, i)
        const fetch =
          b.kind === 'tavern' ? (state.realm?.borough.round === 2 ? S.Load.Wine : S.Load.Beer) : fetches[b.kind]
        if (b.phase === 'delivering') this.walk(this.steps[side][i], 1 - d, t, n, true, goods, 1, garb)
        if (b.phase === 'returning') this.walk(this.steps[side][i], d, t, n, false, fetch, 1, garb)
        if (b.phase === 'arriving') this.walk(this.steps[side][i], d, t, n, false, 0, 1, garb)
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
        if (b.phase === 'building' && b.kind === 'gable') {
          const yaw = b.bearing ?? 0
          this.draw(
            project(b.at, yaw, 0.49 * Math.sin(t * 0.95), 1.52),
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
        } else if (b.phase === 'building') this.builders(b, side, i, t, tick - state.tick, n)
        // Without grain or orders the hands go to the hips.
        const idle = b.phase === 'waiting' || (b.phase === 'working' && !b.on)
        if (idle && b.kind !== 'house' && b.kind !== 'gable') {
          const r = radius(b.kind) + 0.24
          this.mime = Math.sin(t * 0.21 + n) > 0.2 ? 'shrug' : 'hips'
          this.draw(
            project(b.at, face, 0.76, r),
            face + 0.3 * Math.sin(t * 0.37 + n),
            t,
            0,
            n,
            undefined,
            undefined,
            0,
            garb
          )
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
        } else if ((b.phase === 'working' || (b.phase === 'ready' && b.kind === 'tavern')) && b.on && garb) {
          this.labour(b, door(b), t, n, garb)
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
    if (state.realm) {
      this.master(state, t)
      this.blazes(state, state.realm.plots, t)
      this.casks(state, t)
      this.hostage(state, t)
      this.supplies(state, t)
      this.inn(state, t, tick)
      this.court(state, t)
      this.soup(state, t)
      this.alms(state, t)
    }
    // Torches light the ground under them at night.
    for (let i = 0; i < this.glowCount; i++) {
      if (this.night < 0.3) break
      const x = this.glows[i * 3],
        z = this.glows[i * 3 + 1],
        g = 2.2 + 0.25 * this.glows[i * 3 + 2]
      this.pool(x, z, g)
    }
    this.glowCount = 0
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
    this.shine()
    this.humans.finish()
    for (const m of this.outlines) m.finish()
  }
  dispose() {
    this.shade.dispose()
    this.glow.dispose()
    this.flame.dispose()
    for (const m of this.outlines) (m.mesh.material as T.Material).dispose()
    this.form.dispose()
    this.humans.dispose()
    this.fumes.dispose()
  }
}
