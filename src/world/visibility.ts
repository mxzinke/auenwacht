import * as T from 'three'
import type { Land } from './land'

// Shared meshes (buildings) stay on layer 0. Large batches have separate
// lists of instances/triangles for the eye, the sun and the reflected eye.
export const sunLayer = 3,
  mirrorLayer = 4,
  eyeLayer = 5,
  actorLayer = 6,
  /** Solid things a company can hide behind: houses, walls, rocks, trees. */
  occluderLayer = 7

interface Patch {
  limits: T.Box3
  start: number
  stop: number
}

/** The terrain stays welded across patch boundaries. Only the index list
 * is packed, without duplicating any vertex, normal or texture coordinate. */
class VisiblePatches {
  private readonly mesh: T.Mesh
  private readonly visible: Uint8Array
  private readonly index: T.BufferAttribute
  constructor(parent: T.Group, source: Land['terrain'], layer: number, count: number) {
    const g = new T.BufferGeometry()
    for (const [key, a] of Object.entries(source.geometry.attributes)) g.setAttribute(key, a)
    this.index = new T.BufferAttribute(new Uint32Array(source.geometry.index!.count), 1).setUsage(T.DynamicDrawUsage)
    g.setIndex(this.index)
    this.visible = new Uint8Array(count)
    this.mesh = new T.Mesh(g, source.material)
    this.mesh.name = 'terrain'
    this.mesh.castShadow = layer === sunLayer
    this.mesh.receiveShadow = !this.mesh.castShadow
    this.mesh.frustumCulled = false
    this.mesh.visible = false
    this.mesh.layers.set(layer)
    parent.add(this.mesh)
  }
  show(list: Patch[], indices: Uint32Array, frustum?: T.Frustum) {
    if (!frustum) {
      this.mesh.visible = false
      return
    }
    const a = this.index
    let size = 0,
      first = -1
    for (let i = 0; i < list.length; i++) {
      const p = list[i]
      const draw = Number(frustum.intersectsBox(p.limits))
      if (draw !== this.visible[i]) {
        this.visible[i] = draw
        if (first < 0) first = size
      }
      if (!draw) continue
      if (first >= 0) a.array.set(indices.subarray(p.start, p.stop), size)
      size += p.stop - p.start
    }
    this.mesh.visible = size > 0
    this.mesh.geometry.setDrawRange(0, size)
    if (first >= 0 && first < size) {
      a.clearUpdateRanges()
      a.addUpdateRange(first, size - first)
      a.needsUpdate = true
    }
  }
}

export class GroundPatches extends T.Group {
  private readonly list: Patch[] = []
  private readonly indices: Uint32Array
  private readonly direct: VisiblePatches
  private readonly shadow: VisiblePatches
  private readonly reflection: VisiblePatches
  private version = -1
  constructor(private readonly terrain: Land['terrain']) {
    super()
    const g = terrain.geometry
    const { widthSegments: w, heightSegments: h } = g.parameters
    const src = g.index!.array
    this.indices = new Uint32Array(src.length)
    const span = g.parameters.width < 160 ? 16 : 8
    let i = 0
    for (let z = 0; z < h; z += span)
      for (let x = 0; x < w; x += span) {
        const start = i
        const endX = Math.min(w, x + span)
        for (let j = z; j < Math.min(h, z + span); j++) {
          const row = src.subarray((j * w + x) * 6, (j * w + endX) * 6)
          this.indices.set(row, i)
          i += row.length
        }
        this.list.push({ limits: new T.Box3(), start, stop: i })
      }
    this.direct = new VisiblePatches(this, terrain, eyeLayer, this.list.length)
    this.shadow = new VisiblePatches(this, terrain, sunLayer, this.list.length)
    this.reflection = new VisiblePatches(this, terrain, mirrorLayer, this.list.length)
  }
  range(view: T.Frustum, sunlight: T.Frustum, reflection?: T.Frustum) {
    const pos = this.terrain.geometry.getAttribute('position') as T.BufferAttribute
    if (this.version !== pos.version) {
      this.version = pos.version
      const stride = this.terrain.geometry.parameters.widthSegments + 1
      for (const p of this.list) {
        if (
          !p.limits.isEmpty() &&
          pos.updateRanges.length &&
          !pos.updateRanges.some(
            ({ start, count }) =>
              this.indices[p.start] * 3 < start + count && this.indices[p.stop - 2] * 3 + 3 >= start
          )
        )
          continue
        // The grid remains regular in X/Z. Visit each height once, not
        // four repeated corners for each pair of triangles.
        const a = this.indices[p.start],
          b = this.indices[p.stop - 2]
        let low = Infinity,
          high = -Infinity
        const columns = (b % stride) - (a % stride)
        for (let row = a; row <= b; row += stride) {
          for (let index = row; index <= row + columns; index++) {
            const h = pos.array[index * 3 + 1]
            low = Math.min(low, h)
            high = Math.max(high, h)
          }
        }
        p.limits.min.set(pos.getX(a), low, pos.getZ(a))
        p.limits.max.set(pos.getX(b), high, pos.getZ(b))
      }
    }
    this.direct.show(this.list, this.indices, view)
    this.shadow.show(this.list, this.indices, this.terrain.castShadow ? sunlight : undefined)
    this.reflection.show(this.list, this.indices, reflection)
  }
}
