import * as T from 'three'
import { actorLayer, mirrorLayer, sunLayer, classifySphere } from '../visibility'
import { distanceParts } from '../distance'
import { type Attire } from '../humanAttire'

/** What every figure is drawn with: instanced rigid parts culled per pass,
 * the recorded pose of a distant figure, the outline mask and the frame the
 * parts are placed in. */

// Compose joints directly. Object3D would convert every joint quaternion
// back to Euler angles, although only its matrix goes to the instance.
export const offsetMatrix = new T.Matrix4(),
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
export class Figure {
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
  tool?: string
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
  /** At a matrix of its own, such as a skinned person's head. */
  attach(m: T.Matrix4) {
    matrix.copy(m)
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
export class Mark {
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
/** Who a figure is meant to be, for the attire of the skinned person. */
export const roles = ['citizen', 'elder', 'guard', 'pilgrim', 'bride', 'groom', 'champion', 'vogt', 'master'] as const
type Role = (typeof roles)[number]
export interface Wardrobe {
  role: Role
  /** main colour of the clothes, else that of the person's look */
  coat?: number
  female?: boolean
  /** In armour: the head turns less. */
  armoured?: boolean
  /** The side whose outline the company shows behind walls (outline.ts). */
  ink?: number
}

export function frame(x: number, y: number, z: number, yaw: number, s = 1, tilt = 0, roll = 0) {
  if (!tilt && !roll) {
    const c = Math.cos(yaw) * s,
      a = Math.sin(yaw) * s
    base.matrix.set(c, 0, a, x, 0, s, 0, y, -a, 0, c, z, 0, 0, 0, 1)
    return
  }
  base.position.set(x, y, z)
  base.rotation.set(tilt, yaw, roll, 'YXZ')
  base.scale.setScalar(s)
  base.updateMatrix()
}
