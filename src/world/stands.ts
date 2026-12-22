import * as T from 'three'
import type { Point } from '../state'
import type { Level } from './quality'
import { eyeLayer, mirrorLayer, occluderLayer, sunLayer } from './visibility'

export type Instance = {
  tile: number | string
  x: number
  y: number
  z: number
  yaw: number
  scale: number
  sy: number
  color: number
}
export interface Planting {
  items: Instance[]
  geometry: T.BufferGeometry
  distant?: T.BufferGeometry
  nearby?: number
  material: T.Material
  casts: boolean
}
export interface Aperture {
  eye: T.Vector3
  view: T.Frustum
  sunlight: T.Frustum
  reflected?: T.Frustum
  far: number
  level: Level
  focal: Point
  plot?: { point: Point; sin: number; cos: number; span: number }
}

const down = new T.Vector3(),
  object = new T.Object3D(),
  pigment = new T.Color()
const sphere = new T.Sphere()
const near = (x: number, y: number, z: number, r: number, volume: T.Frustum) => {
  for (let i = 0; i < 6; i++) {
    const p = volume.planes[i]
    if (x * p.normal.x + y * p.normal.y + z * p.normal.z + p.constant < -r) return false
  }
  return true
}

/** One draw per visible species/detail, independent of the number of
 * landscape sectors. Idle views reuse the uploaded instance list. */
class Batch {
  private used = 0
  private changed = false
  private indices: number[] = []
  private blocks: Float32Array[] = []
  private readonly mesh: T.InstancedMesh
  constructor(
    parent: T.Group,
    geo: T.BufferGeometry,
    mat: T.Material,
    layer: number,
    depth?: T.Material,
    solid = false
  ) {
    const shadow = layer === sunLayer
    this.mesh = new T.InstancedMesh(geo, mat, 0)
    this.mesh.visible = false
    this.mesh.castShadow = shadow
    this.mesh.receiveShadow = !shadow
    this.mesh.layers.set(layer)
    if (solid) this.mesh.layers.enable(occluderLayer)
    this.mesh.frustumCulled = false
    if (shadow && depth) this.mesh.customDepthMaterial = depth
    parent.add(this.mesh)
  }
  add(block: Float32Array, i: number) {
    if (this.indices[this.used] !== i || this.blocks[this.used] !== block) {
      this.blocks[this.used] = block
      this.indices[this.used] = i
      this.changed = true
    }
    this.used++
  }
  upload() {
    const n = this.used
    this.used = 0
    const m = this.mesh
    if (!this.changed && m.count === n) return
    this.changed = false
    m.visible = n > 0
    m.count = n
    this.blocks.length = n
    if (!n) return
    if (m.instanceMatrix.count < n) {
      // Release the two small per-instance buffers before growing. The
      // underlying geometry is shared by the sun and the main camera.
      m.dispose()
      const capacity = Math.max(16, 2 ** Math.ceil(Math.log2(n)))
      m.instanceMatrix = new T.InstancedBufferAttribute(new Float32Array(capacity * 16), 16).setUsage(
        T.DynamicDrawUsage
      )
      m.instanceColor = new T.InstancedBufferAttribute(new Float32Array(capacity * 3), 3).setUsage(T.DynamicDrawUsage)
    }
    const a = m.instanceMatrix,
      b = m.instanceColor!
    for (let i = 0; i < n; i++) {
      const source = this.blocks[i],
        index = this.indices[i] * 19
      for (let j = 0; j < 16; j++) a.array[i * 16 + j] = source[index + j]
      b.setXYZ(i, source[index + 16], source[index + 17], source[index + 18])
    }
    for (const attr of [a, b]) {
      attr.clearUpdateRanges()
      attr.addUpdateRange(0, n * attr.itemSize)
      attr.needsUpdate = true
    }
  }
}

interface Cell {
  source: Float32Array
  volumes: Float32Array
  detail: Uint8Array
  sphere: T.Sphere
}

/** The broad phase uses small spatial cells. Then test the actual crown
 * against the view and the shadow frustum separately. A tree behind the
 * eye may still throw its shadow into the scene. */
export class Stand {
  private readonly cells = new Map<number | string, Cell>()
  private readonly bounds: T.Sphere
  private readonly trees: boolean
  private readonly nearby?: number
  private readonly near: Batch
  private readonly far?: Batch
  private readonly sun?: Batch
  private readonly penumbra?: Batch
  private readonly reflection: Batch
  private readonly diffuse?: Batch
  private readonly proxy?: Batch
  constructor(
    parent: T.Group,
    batch: Planting,
    private cutoff: number,
    depth?: T.Material,
    crown = false,
    /** Trees and rocks: a company behind them keeps its outline. */
    solid = false
  ) {
    const { geometry, distant, material, casts } = batch
    this.trees = crown
    this.nearby = batch.nearby
    this.near = new Batch(parent, geometry, material, eyeLayer, undefined, solid && !distant)
    // Near trees hide companies with their plain distant model: a fraction
    // of the leaves, drawn only into the solid depth (outline.ts).
    if (solid && distant) this.proxy = new Batch(parent, distant, material, occluderLayer)
    this.reflection = new Batch(parent, geometry, material, mirrorLayer)
    if (distant) {
      this.far = new Batch(parent, distant, material, eyeLayer, undefined, solid)
      this.diffuse = new Batch(parent, distant, material, mirrorLayer)
    }
    if (casts) {
      this.sun = new Batch(parent, geometry, material, sunLayer, depth)
      if (distant) this.penumbra = new Batch(parent, distant, material, sunLayer, depth)
    }
    if (!geometry.boundingSphere) geometry.computeBoundingSphere()
    this.bounds = geometry.boundingSphere!.clone()
    if (distant) {
      if (!distant.boundingSphere) distant.computeBoundingSphere()
      this.bounds.union(distant.boundingSphere!)
    }
  }
  /** Keep every unchanged cell, including the hysteresis of individual trees.
   * Entries from farms and village gardens are rebuilt with their owner. */
  plant(items: Instance[], dirty?: Set<number>) {
    if (dirty)
      for (const key of this.cells.keys()) if (typeof key === 'string' || dirty.has(key)) this.cells.delete(key)
    const cells = new Map<number | string, Instance[]>()
    for (const entry of items) {
      const key = entry.tile
      let cell = cells.get(key)
      if (!cell) cells.set(key, (cell = []))
      cell.push(entry)
    }
    const bounds = this.bounds
    const limit = new T.Box3()
    for (const [key, block] of cells) {
      const source = new Float32Array(block.length * 19)
      const volumes = new Float32Array(block.length * 4)
      let i = 0
      limit.makeEmpty()
      for (const v of block) {
        object.position.set(v.x, v.y, v.z)
        object.rotation.y = v.yaw
        object.scale.set(v.scale, v.sy, v.scale)
        object.updateMatrix()
        object.matrix.toArray(source, i * 19)
        pigment.setHex(v.color).toArray(source, i * 19 + 16)
        down.copy(bounds.center).applyMatrix4(object.matrix)
        down.toArray(volumes, i * 4)
        const r = bounds.radius * Math.max(v.scale, v.sy) + (this.trees ? 0.68 : 0.17)
        volumes[i * 4 + 3] = r
        sphere.center.copy(down)
        sphere.radius = r
        limit.union(sphere.getBoundingBox(cover))
        i++
      }
      this.cells.set(key, {
        source,
        volumes,
        detail: new Uint8Array(i),
        sphere: limit.getBoundingSphere(new T.Sphere()),
      })
    }
  }
  draw(a: Aperture) {
    const { eye, view, sunlight, level, plot, reflected } = a
    const limit = Math.min(a.far, this.cutoff)
    const close = this.nearby ?? [0, 24, 33, 45][level]
    const cast = [0, 13, 16, 22][level]
    for (const c of this.cells.values()) {
      const s = c.sphere
      if (s.center.distanceToSquared(eye) > (limit + s.radius) ** 2) continue
      const direct = view.intersectsSphere(s)
      const mirror = reflected && reflected.intersectsSphere(s)
      const sun = !!this.sun && sunlight.intersectsSphere(s)
      if (!direct && !mirror && !sun) continue
      const { source, volumes: b, detail } = c
      for (let i = 0; i < detail.length; i++) {
        const x = b[4 * i],
          y = b[4 * i + 1],
          z = b[4 * i + 2],
          r = b[4 * i + 3]
        const d = (x - eye.x) ** 2 + (y - eye.y) ** 2 + (z - eye.z) ** 2
        if (d > (limit + r) ** 2) continue
        if (plot && this.trees) {
          const dx = source[i * 19 + 12] - plot.point[0],
            dz = source[i * 19 + 14] - plot.point[1]
          const v = dx * plot.sin + dz * plot.cos
          if (dx * dx + dz * dz < 10.7 || (v > 0 && v < plot.span && Math.abs(dz * plot.sin - dx * plot.cos) < 3.12))
            continue
        }
        const seen = direct && near(x, y, z, r, view)
        if (seen) {
          detail[i] = Number(d < (close + r * 0.19 + 2 * detail[i]) ** 2)
          const draw = this.far && !detail[i] ? this.far : this.near
          draw.add(source, i)
          if (this.proxy && draw === this.near) this.proxy.add(source, i)
        }
        if (mirror && near(x, y, z, r, reflected!)) {
          const batch = this.diffuse && (!seen || !detail[i]) ? this.diffuse : this.reflection
          batch.add(source, i)
        }
        if (sun && near(x, y, z, r, sunlight)) {
          const distant = this.penumbra && (x - a.focal[0]) ** 2 + (z - a.focal[1]) ** 2 > cast * cast
          ;(distant ? this.penumbra! : this.sun!).add(source, i)
        }
      }
    }
    this.near.upload()
    this.far?.upload()
    this.proxy?.upload()
    this.reflection.upload()
    this.diffuse?.upload()
    this.sun?.upload()
    this.penumbra?.upload()
  }
}
const cover = new T.Box3()
