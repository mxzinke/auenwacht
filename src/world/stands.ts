import * as T from 'three'
import type { Point } from '../state'
import { strip, restore } from './transfer'
import type { Level } from './quality'
import { classifySphere, crownLayer, eyeLayer, mirrorLayer, occluderLayer, sunLayer } from './visibility'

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
  hull?: T.BufferGeometry
  nearby?: number
  material: T.Material
  casts: boolean
}
export interface Aperture {
  eye: T.Vector3
  view: T.Frustum
  reflected?: T.Frustum
  far: number
  level: Level
  plot?: { point: Point; sin: number; cos: number; span: number }
}
/** What the sun sees. Its lists are only made for a new shadow map. */
export interface Sunbath {
  eye: T.Vector3
  sunlight: T.Frustum
  far: number
  level: Level
  focal: Point
  plot?: Aperture['plot']
}
type Clearing = NonNullable<Aperture['plot']>
/** Trees that step aside for the plot being built on. */
function inTheWay(source: Float32Array, i: number, plot: Clearing) {
  const dx = source[i * 19 + 12] - plot.point[0],
    dz = source[i * 19 + 14] - plot.point[1]
  const v = dx * plot.sin + dz * plot.cos
  return dx * dx + dz * dz < 10.7 || (v > 0 && v < plot.span && Math.abs(dz * plot.sin - dx * plot.cos) < 3.12)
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
  private first = Infinity
  private end = 0
  private indices: number[] = []
  private blocks: Float32Array[] = []
  private readonly mesh: T.InstancedMesh
  constructor(
    parent: T.Group,
    geo: T.BufferGeometry,
    mat: T.Material,
    layer: number,
    depth?: T.Material,
    solid = false,
    crown = false
  ) {
    const shadow = layer === sunLayer
    this.mesh = new T.InstancedMesh(geo, mat, 0)
    this.mesh.visible = false
    this.mesh.castShadow = shadow
    this.mesh.receiveShadow = !shadow
    this.mesh.layers.set(layer)
    if (solid) this.mesh.layers.enable(occluderLayer)
    if (crown) this.mesh.layers.enable(crownLayer)
    this.mesh.frustumCulled = false
    if (shadow && depth) this.mesh.customDepthMaterial = depth
    parent.add(this.mesh)
  }
  replace(geo: T.BufferGeometry) {
    this.mesh.geometry.dispose()
    this.mesh.geometry = geo
  }
  add(block: Float32Array, i: number) {
    if (this.indices[this.used] !== i || this.blocks[this.used] !== block) {
      this.blocks[this.used] = block
      this.indices[this.used] = i
      this.first = Math.min(this.first, this.used)
      this.end = Math.max(this.end, this.used + 1)
    }
    this.used++
  }
  // A camera move can supersede a prepared list before it reaches the GPU.
  // Keep the earliest dirty slot so the replacement uploads every change.
  restart() {
    this.used = 0
  }
  upload() {
    const n = this.used
    this.used = 0
    const m = this.mesh
    let first = this.first,
      end = Math.min(n, this.end)
    this.first = Infinity
    this.end = 0
    this.blocks.length = n
    if (first >= n && m.count === n) return
    m.visible = n > 0
    m.count = n
    if (first >= n) return
    if (m.instanceMatrix.count < n) {
      // Release the two small per-instance buffers before growing. The
      // underlying geometry is shared by the sun and the main camera.
      first = 0
      end = n
      m.dispose()
      const capacity = Math.max(16, 2 ** Math.ceil(Math.log2(n)))
      m.instanceMatrix = new T.InstancedBufferAttribute(new Float32Array(capacity * 16), 16).setUsage(
        T.DynamicDrawUsage
      )
      m.instanceColor = new T.InstancedBufferAttribute(new Float32Array(capacity * 3), 3).setUsage(T.DynamicDrawUsage)
    }
    const a = m.instanceMatrix,
      b = m.instanceColor!
    for (let i = first; i < end; i++) {
      const source = this.blocks[i],
        index = this.indices[i] * 19
      for (let j = 0; j < 16; j++) a.array[i * 16 + j] = source[index + j]
      b.setXYZ(i, source[index + 16], source[index + 17], source[index + 18])
    }
    for (const attr of [a, b]) {
      const pending = attr.updateRanges[0]
      const start = Math.min(first * attr.itemSize, pending?.start ?? Infinity)
      const stop = Math.max(end * attr.itemSize, pending ? pending.start + pending.count : 0)
      attr.clearUpdateRanges()
      attr.addUpdateRange(start, stop - start)
      attr.needsUpdate = true
    }
  }
}

function equalSource(a: Float32Array, b: Float32Array) {
  for (let i = 0; i < a.length; i++) if (a[i] !== b[i]) return false
  return true
}

interface Cell {
  source: Float32Array
  volumes: Float32Array
  detail: Uint8Array
  sphere: T.Sphere
}

/** The broad phase uses small spatial cells. Then test the actual crown
 * against the view, and separately against the frustum of the sun. */
export class Stand {
  private cells = new Map<number | string, Cell>()
  private prepared?: { cells: Map<number | string, Cell>; view: Aperture }
  private readonly bounds: T.Sphere
  private readonly trees: boolean
  private readonly nearby?: number
  private readonly near: Batch
  private readonly far?: Batch
  private readonly sun?: Batch
  private readonly penumbra?: Batch
  private readonly hull?: Batch
  private readonly reflection: Batch
  private readonly diffuse?: Batch
  private readonly proxy?: Batch
  constructor(
    private parent: T.Group,
    private batch: Planting,
    private cutoff: number,
    depth?: T.Material,
    crown = false,
    /** Trees and rocks: a company behind them keeps its outline. */
    private solid = false
  ) {
    const { geometry, distant, material, casts } = batch
    this.trees = crown
    this.nearby = batch.nearby
    this.near = new Batch(parent, geometry, material, eyeLayer, undefined, solid && !distant, !!depth)
    // Near trees hide companies with their plain distant model: a fraction
    // of the leaves, drawn only into the solid depth (outline.ts).
    if (solid && distant) this.proxy = new Batch(parent, distant, material, occluderLayer)
    this.reflection = new Batch(parent, geometry, material, mirrorLayer)
    if (distant) {
      this.far = new Batch(parent, distant, material, eyeLayer, undefined, solid, !!depth)
      this.diffuse = new Batch(parent, distant, material, mirrorLayer)
    }
    if (casts) {
      // A crown hull that follows the year casts with the crowns' own depth.
      if (batch.hull)
        this.hull = new Batch(
          parent,
          batch.hull,
          material,
          sunLayer,
          batch.hull.getAttribute('anchor') ? depth : undefined
        )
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
  // The worker owns species construction. Send the immutable draw settings
  // once so the renderer can create its batches without growing a second forest.
  describe(detail: T.Group, distant: T.Group, paint: { simple: T.Material; leaves: T.Material; meadow: T.Material }) {
    const { geometry, hull, distant: far, material, casts, nearby } = this.batch
    return {
      parent: this.parent === detail ? 'detail' : this.parent === distant ? 'distant' : 'root',
      paint:
        material === paint.simple
          ? 'simple'
          : material === paint.leaves
            ? 'leaves'
            : material === paint.meadow
              ? 'meadow'
              : 'main',
      geometry: strip(geometry),
      hull: hull && strip(hull),
      distant: far && strip(far),
      casts,
      nearby,
      cutoff: this.cutoff,
      crown: this.trees,
      solid: this.solid,
    } as const
  }
  static load(
    form: ReturnType<Stand['describe']>,
    root: T.Group & { detail: T.Group; distant: T.Group },
    main: T.Material,
    paint: { simple: T.Material; leaves: T.Material; meadow: T.Material; depth: T.Material }
  ) {
    const batch: Planting = {
      items: [],
      geometry: restore(form.geometry),
      distant: form.distant && restore(form.distant),
      hull: form.hull && restore(form.hull),
      casts: form.casts,
      nearby: form.nearby,
      material: form.paint === 'main' ? main : paint[form.paint],
    }
    return new Stand(
      form.parent === 'root' ? root : root[form.parent],
      batch,
      form.cutoff,
      form.paint === 'leaves' ? paint.depth : undefined,
      form.crown,
      form.solid
    )
  }
  // One packed array per species, even if an entire season changed.
  // Empty cells are removed by the shared list of changed districts.
  pack(dirty?: Set<number>, seasonal = true) {
    const cells = [...this.cells].filter(([key]) => !dirty || typeof key === 'string' || dirty.has(key))
    const data = new Float32Array(cells.reduce((n, [, c]) => n + 6 + c.source.length + c.volumes.length, 0))
    let i = 0
    for (const [key, c] of cells) {
      data[i++] = typeof key === 'string' ? 100000 + Number(key.slice(4)) : key
      data[i++] = c.detail.length
      c.sphere.center.toArray(data, i)
      i += 3
      data[i++] = c.sphere.radius
      data.set(c.source, i)
      i += c.source.length
      data.set(c.volumes, i)
      i += c.volumes.length
    }
    const { geometry, distant, hull } = this.batch
    return {
      data,
      hull: !dirty && seasonal && hull ? strip(hull) : undefined,
      geometry: dirty || !seasonal ? undefined : strip(geometry),
      distant: !dirty && seasonal && distant ? strip(distant) : undefined,
    }
  }
  stage(packet: ReturnType<Stand['pack']>, dirty?: Set<number>, view?: Aperture) {
    const cells = dirty ? new Map(this.cells) : new Map<number | string, Cell>()
    // Keep insertion order: moving a single updated district to the back
    // would invalidate the packed instance offsets for an entire forest.
    const removed = new Set<number | string>()
    if (dirty) for (const key of cells.keys()) if (typeof key === 'string' || dirty.has(key)) removed.add(key)
    const { data, geometry, distant, hull } = packet
    const h = hull && restore(hull)
    const g = geometry && restore(geometry)
    const d = distant && restore(distant)
    for (let i = 0; i < data.length;) {
      const key = data[i++],
        n = data[i++]
      const sphere = new T.Sphere(new T.Vector3().fromArray(data, i), data[i + 3])
      i += 4
      const source = data.subarray(i, i + n * 19)
      i += n * 19
      const volumes = data.subarray(i, i + n * 4)
      i += n * 4
      const id = key > 50000 ? 'yard' + (key - 100000) : key
      removed.delete(id)
      const old = cells.get(id)
      if (old && old.source.length === source.length && equalSource(old.source, source)) continue
      cells.set(id, { sphere, source, volumes, detail: new Uint8Array(n) })
    }
    for (const key of removed) cells.delete(key)

    // Build the next list in the CPU scratch arrays while the old scene
    // still draws from the instance buffers. Only draw() may publish it.
    if (view && !this.prepared) {
      this.select(view, cells)
      this.prepared = { cells, view }
    }
    return () => {
      this.cells = cells
      if (h) {
        this.batch.hull = h
        this.hull?.replace(h)
      }
      if (g) {
        this.batch.geometry = g
        this.near.replace(g)
        this.reflection.replace(g)
        this.sun?.replace(g)
      }
      if (d) {
        this.batch.distant = d
        this.far?.replace(d)
        this.diffuse?.replace(d)
        this.penumbra?.replace(d)
        this.proxy?.replace(d)
      }
    }
  }
  private select(a: Aperture, cells: Map<number | string, Cell>) {
    const { eye, view, level, plot, reflected } = a
    const limit = Math.min(a.far, this.cutoff)
    const close = this.nearby ?? [0, 24, 33, 45][level]
    for (const c of cells.values()) {
      const s = c.sphere
      if (s.center.distanceToSquared(eye) > (limit + s.radius) ** 2) continue
      const { x, y, z } = s.center
      const direct = classifySphere(view, x, y, z, s.radius)
      const mirror = reflected ? classifySphere(reflected, x, y, z, s.radius) : -1
      if (direct < 0 && mirror < 0) continue
      const { source, volumes: b, detail } = c
      for (let i = 0; i < detail.length; i++) {
        const x = b[4 * i],
          y = b[4 * i + 1],
          z = b[4 * i + 2],
          r = b[4 * i + 3]
        const d = (x - eye.x) ** 2 + (y - eye.y) ** 2 + (z - eye.z) ** 2
        if (d > (limit + r) ** 2) continue
        if (plot && this.trees && inTheWay(source, i, plot)) continue
        const seen = direct > 0 || (direct === 0 && near(x, y, z, r, view))
        if (seen) {
          detail[i] = Number(d < (close + r * 0.19 + 2 * detail[i]) ** 2)
          const draw = this.far && !detail[i] ? this.far : this.near
          draw.add(source, i)
          if (this.proxy && draw === this.near) this.proxy.add(source, i)
        }
        if (mirror > 0 || (mirror === 0 && near(x, y, z, r, reflected!))) {
          const batch = this.diffuse && (!seen || !detail[i]) ? this.diffuse : this.reflection
          batch.add(source, i)
        }
      }
    }
  }
  /** A tree behind the eye may still throw its shadow into the scene. */
  cast({ eye, sunlight, level, plot, focal, far }: Sunbath) {
    if (!this.sun) return
    const limit = Math.min(far, this.cutoff)
    const crisp = [0, 13, 16, 22][level] ** 2
    for (const { sphere: s, source, volumes: b, detail } of this.cells.values()) {
      if (s.center.distanceToSquared(eye) > (limit + s.radius) ** 2) continue
      const sun = classifySphere(sunlight, s.center.x, s.center.y, s.center.z, s.radius)
      if (sun < 0) continue
      for (let i = 0; i < detail.length; i++) {
        const x = b[4 * i],
          y = b[4 * i + 1],
          z = b[4 * i + 2],
          r = b[4 * i + 3]
        const d = (x - eye.x) ** 2 + (y - eye.y) ** 2 + (z - eye.z) ** 2
        if (d > (limit + r) ** 2) continue
        if (plot && this.trees && inTheWay(source, i, plot)) continue
        if (sun === 0 && !near(x, y, z, r, sunlight)) continue
        if (this.hull && d > (level ? 27 : 21) ** 2) this.hull.add(source, i)
        else if (this.penumbra && (x - focal[0]) ** 2 + (z - focal[1]) ** 2 > crisp) this.penumbra.add(source, i)
        else this.sun.add(source, i)
      }
    }
    this.hull?.upload()
    this.sun.upload()
    this.penumbra?.upload()
  }
  draw(a: Aperture) {
    const ready = this.prepared
    this.prepared = undefined
    if (!ready || ready.view !== a || ready.cells !== this.cells) {
      if (ready) {
        this.near.restart()
        this.far?.restart()
        this.proxy?.restart()
        this.reflection.restart()
        this.diffuse?.restart()
      }
      this.select(a, this.cells)
    }
    this.near.upload()
    this.far?.upload()
    this.proxy?.upload()
    this.reflection.upload()
    this.diffuse?.upload()
  }
}
const cover = new T.Box3()
