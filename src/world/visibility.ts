import * as T from 'three'
import type { Land } from './land'

// Shared meshes (buildings) stay on layer 0. Large batches have separate
// lists of instances/triangles for the eye, the sun and the reflected eye.
export const sunLayer = 3,
  mirrorLayer = 4,
  eyeLayer = 5,
  actorLayer = 6,
  /** Solid things a company can hide behind: houses, walls, rocks, trees. */
  occluderLayer = 7,
  /** The bodies of the houses, whose depth is drawn ahead of their colour. */
  bodyLayer = 8,
  /** Crowns: many cards of leaves behind each other. Their depth goes first too. */
  crownLayer = 9,
  /** Never drawn, only met by the pointer: a house shown by its quarter. */
  ghostLayer = 10

/** -1 outside, 0 touching a plane, 1 wholly inside. Only the middle
 * case needs individual tests for the members of a bounded group. */
export function classifySphere(frustum: T.Frustum, x: number, y: number, z: number, r: number) {
  let side = 1
  for (let i = 0; i < 6; i++) {
    const p = frustum.planes[i]
    const d = p.normal.x * x + p.normal.y * y + p.normal.z * z + p.constant
    if (d < -r) return -1
    if (d < r) side = 0
  }
  return side
}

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

// The same grid order is used by the renderer and landscape worker.
// Compute heights there so the first frame after a build just copies Y.
function patchSpan(g: Land['terrain']['geometry']) {
  return g.parameters.width < 160 ? 16 : 8
}
export function patchHeights(g: Land['terrain']['geometry']) {
  const { widthSegments: w, heightSegments: h } = g.parameters
  const span = patchSpan(g)
  const pos = g.attributes.position.array
  const result = new Float32Array(Math.ceil(w / span) * Math.ceil(h / span) * 2)
  let i = 0
  for (let z = 0; z < h; z += span)
    for (let x = 0; x < w; x += span) {
      let low = Infinity,
        high = -Infinity
      for (let row = z; row <= Math.min(h, z + span); row++)
        for (let col = x; col <= Math.min(w, x + span); col++) {
          const y = pos[(row * (w + 1) + col) * 3 + 1]
          low = Math.min(low, y)
          high = Math.max(high, y)
        }
      result[i++] = low
      result[i++] = high
    }
  return result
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
    const span = patchSpan(g)
    const pos = g.attributes.position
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
        const a = this.indices[start],
          b = this.indices[i - 2]
        const limits = new T.Box3(
          new T.Vector3(pos.getX(a), 0, pos.getZ(a)),
          new T.Vector3(pos.getX(b), 0, pos.getZ(b))
        )
        this.list.push({ limits, start, stop: i })
      }
    this.direct = new VisiblePatches(this, terrain, eyeLayer, this.list.length)
    this.shadow = new VisiblePatches(this, terrain, sunLayer, this.list.length)
    this.reflection = new VisiblePatches(this, terrain, mirrorLayer, this.list.length)
  }
  accept(heights: Float32Array) {
    this.version = (this.terrain.geometry.attributes.position as T.BufferAttribute).version
    let i = 0
    for (const p of this.list) {
      p.limits.min.y = heights[i++]
      p.limits.max.y = heights[i++]
    }
  }
  private refresh() {
    const pos = this.terrain.geometry.getAttribute('position') as T.BufferAttribute
    if (this.version !== pos.version) this.accept(patchHeights(this.terrain.geometry))
  }
  cast(sunlight: T.Frustum) {
    this.refresh()
    this.shadow.show(this.list, this.indices, this.terrain.castShadow ? sunlight : undefined)
  }
  range(view: T.Frustum, reflection?: T.Frustum) {
    this.refresh()
    this.direct.show(this.list, this.indices, view)
    this.reflection.show(this.list, this.indices, reflection)
  }
}
