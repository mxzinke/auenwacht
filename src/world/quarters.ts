import * as T from 'three'
import { distance, levels, mirrored, reach } from './distance'
import { bodyLayer, ghostLayer, occluderLayer } from './visibility'
import type { Level } from './quality'

/** Houses and walls far from the eye are drawn by quarters: one mesh for a
 * whole neighbourhood, with the coarse models only. A town of a hundred
 * houses then asks the processor for a dozen drawings instead of hundreds.
 * Each house keeps its own mesh for the pointer and for the view nearby. */

/** Metres a quarter spans, and where a house joins it and leaves it again. */
const span = 26,
  join = 60,
  leave = 56,
  /** Milliseconds a new house stands on its own. */
  settle = 20000

/** The coarse shapes of one house, in the world, over vertices of their own. */
interface Packed {
  at: Float32Array
  normal: Int8Array
  colour: Float32Array
  uv: Float32Array
  base: Float32Array
  /** Levels 2, 3 and 4 of distance.ts. */
  index: Uint32Array[]
}
const packs = new WeakMap<T.Mesh, Packed>()
const spot = new T.Vector3(),
  turned = new T.Matrix3(),
  ball = new T.Sphere()

/** Only models with all levels, that is with a shape for every distance. */
const eligible = (mesh: T.Mesh) => levels.get(mesh.geometry)?.length === 6

function pack(mesh: T.Mesh): Packed {
  const g = mesh.geometry,
    ranges = levels.get(g)!,
    source = g.index!.array
  const { position, normal, color, uv } = g.attributes
  const place = new Int32Array(position.count).fill(-1),
    order: number[] = []
  const index = [2, 3, 4].map(level => {
    const list = new Uint32Array(ranges[level + 1] - ranges[level])
    for (let i = 0; i < list.length; i++) {
      const v = source[ranges[level] + i]
      if (place[v] < 0) place[v] = order.push(v) - 1
      list[i] = place[v]
    }
    return list
  })
  const n = order.length
  const p: Packed = {
    at: new Float32Array(n * 3),
    normal: new Int8Array(n * 4),
    colour: new Float32Array(n * 3),
    uv: new Float32Array(n * 2),
    base: new Float32Array(n),
    index,
  }
  turned.getNormalMatrix(mesh.matrixWorld)
  for (let i = 0; i < n; i++) {
    const v = order[i]
    spot.fromBufferAttribute(position, v)
    p.base[i] = spot.y
    spot.applyMatrix4(mesh.matrixWorld).toArray(p.at, i * 3)
    spot.fromBufferAttribute(normal, v).applyMatrix3(turned).normalize()
    p.normal[i * 4] = Math.round(spot.x * 127)
    p.normal[i * 4 + 1] = Math.round(spot.y * 127)
    p.normal[i * 4 + 2] = Math.round(spot.z * 127)
    p.colour[i * 3] = color.getX(v)
    p.colour[i * 3 + 1] = color.getY(v)
    p.colour[i * 3 + 2] = color.getZ(v)
    p.uv[i * 2] = uv.getX(v)
    p.uv[i * 2 + 1] = uv.getY(v)
  }
  packs.set(mesh, p)
  return p
}

interface Home {
  mesh: T.Mesh
  /** When it was built. A house under construction changes every few seconds. */
  since: number
  /** Drawn by the quarter: 0 not at all, else 1 for the coarse and 2 for the faint shape. */
  shown: number
  /** First vertex in the shared buffers, -1 before the house is part of them. */
  from: number
}

class Quarter {
  readonly homes = new Map<T.Mesh, Home>()
  mesh?: T.Mesh
  private key = ''
  /** Join all houses that are packed. Returns false while some are not. */
  build(material: T.Material) {
    const homes = [...this.homes.values()].filter(h => packs.has(h.mesh))
    const list = homes.map(h => packs.get(h.mesh)!)
    const total = list.reduce((n, p) => n + p.base.length, 0)
    const at = new Float32Array(total * 3),
      normal = new Int8Array(total * 4),
      colour = new Float32Array(total * 3),
      uv = new Float32Array(total * 2),
      base = new Float32Array(total)
    const bounds = new T.Sphere()
    let from = 0,
      room = 0
    list.forEach((p, i) => {
      at.set(p.at, from * 3)
      normal.set(p.normal, from * 4)
      colour.set(p.colour, from * 3)
      uv.set(p.uv, from * 2)
      base.set(p.base, from)
      homes[i].from = from
      from += p.base.length
      room += Math.max(p.index[0].length, p.index[2].length) + p.index[1].length
      const { mesh } = homes[i]
      if (!mesh.geometry.boundingSphere) mesh.geometry.computeBoundingSphere()
      ball.copy(mesh.geometry.boundingSphere!).applyMatrix4(mesh.matrixWorld)
      if (i) bounds.union(ball)
      else bounds.copy(ball)
    })
    const g = new T.BufferGeometry()
    g.setAttribute('position', new T.BufferAttribute(at, 3))
    g.setAttribute('normal', new T.BufferAttribute(normal, 4, true))
    g.setAttribute('color', new T.BufferAttribute(colour, 3))
    g.setAttribute('uv', new T.BufferAttribute(uv, 2))
    g.setAttribute('aBase', new T.BufferAttribute(base, 1))
    g.setIndex(new T.BufferAttribute(new Uint32Array(room), 1).setUsage(T.DynamicDrawUsage))
    g.boundingSphere = bounds
    this.mesh?.geometry.dispose()
    if (this.mesh) this.mesh.geometry = g
    else {
      const m = (this.mesh = new T.Mesh(g, material))
      m.name = 'quarter'
      m.castShadow = m.receiveShadow = true
      m.matrixAutoUpdate = false
      m.layers.enable(occluderLayer)
      m.layers.enable(bodyLayer)
      m.onBeforeRender = (_, __, camera) => {
        const { mask } = camera.layers
        this.range(!(camera instanceof T.OrthographicCamera) && (mask === 1 << occluderLayer || mirrored(mask)))
      }
      m.onBeforeShadow = () => this.range(true)
    }
    this.key = ''
  }
  private readonly near = { start: 0, count: 0 }
  private readonly plain = { start: 0, count: 0 }
  /** The plainest shapes serve the shadow, the lake and hidden soldiers. */
  private range(plain: boolean) {
    const { start, count } = plain ? this.plain : this.near
    this.mesh!.geometry.setDrawRange(start, count)
  }
  /** List the shapes of all houses that stand far enough. */
  arrange() {
    const { mesh } = this
    if (!mesh) return
    const homes = [...this.homes.values()].filter(h => h.from >= 0 && h.shown)
    const key = homes.map(h => h.from + ':' + h.shown).join()
    if (key === this.key) return
    this.key = key
    mesh.visible = homes.length > 0
    const a = mesh.geometry.index!,
      into = a.array
    let size = 0
    const add = (h: Home, list: Uint32Array) => {
      for (let i = 0; i < list.length; i++) into[size++] = list[i] + h.from
    }
    for (const h of homes) add(h, packs.get(h.mesh)!.index[h.shown === 2 ? 2 : 0])
    this.near.count = this.plain.start = size
    for (const h of homes) add(h, packs.get(h.mesh)!.index[1])
    this.plain.count = size - this.plain.start
    this.range(false)
    a.clearUpdateRanges()
    a.addUpdateRange(0, size)
    a.needsUpdate = true
  }
  dispose() {
    this.mesh?.geometry.dispose()
    this.mesh?.removeFromParent()
  }
}

export class Quarters extends T.Group {
  private readonly cells = new Map<string, Quarter>()
  private readonly cellOf = new Map<T.Mesh, Quarter>()
  private first = true
  constructor(
    private readonly plain: T.Material,
    private readonly material: T.Material
  ) {
    super()
    this.matrixAutoUpdate = false
  }
  /** Houses have been built, changed or torn down. */
  sync(meshes: Iterable<T.Mesh>) {
    const now = new Set<T.Mesh>(),
      since = this.first ? -Infinity : performance.now()
    this.first = false
    for (const mesh of meshes) if (eligible(mesh)) now.add(mesh)
    for (const [mesh, cell] of this.cellOf) {
      if (now.has(mesh)) continue
      cell.homes.delete(mesh)
      this.cellOf.delete(mesh)
      cell.arrange()
    }
    for (const mesh of now) {
      if (this.cellOf.has(mesh)) continue
      const g = mesh.geometry
      if (!g.boundingSphere) g.computeBoundingSphere()
      spot.copy(g.boundingSphere!.center).applyMatrix4(mesh.matrixWorld)
      const key = Math.floor(spot.x / span) + ':' + Math.floor(spot.z / span)
      let cell = this.cells.get(key)
      if (!cell) this.cells.set(key, (cell = new Quarter()))
      cell.homes.set(mesh, { mesh, since, shown: 0, from: -1 })
      this.cellOf.set(mesh, cell)
    }
    for (const [key, cell] of this.cells)
      if (!cell.homes.size) {
        cell.dispose()
        this.cells.delete(key)
      }
  }
  /** Prepare all shapes at once, under a loading screen or for a measurement. */
  *ready() {
    for (const cell of this.cells.values())
      for (const h of cell.homes.values()) {
        h.since = -Infinity
        if (packs.has(h.mesh)) continue
        pack(h.mesh)
        yield
      }
  }
  /** Hand houses over between their own mesh and their quarter. The two look
   * the same from here, so neither the picture nor the shadow has to follow.
   * New shapes are prepared a little in every picture. */
  update(eye: T.Vector3, craft: Level) {
    const start = performance.now(),
      faint = reach[craft][2]
    for (const cell of this.cells.values()) {
      let fresh = false,
        wanted = 0
      for (const h of cell.homes.values()) {
        const { mesh } = h
        const d = mesh.material === this.plain ? distance(mesh, eye) : 0
        const far = d > (h.shown ? leave : join)
        if (far) wanted++
        if (h.from < 0) {
          if (start - h.since < settle) continue
          if (packs.has(mesh)) fresh = true
          else if (performance.now() - start < 1.5) pack(mesh)
          continue
        }
        const shown = far ? (d > faint - (h.shown === 2 ? 3 : 0) ? 2 : 1) : 0
        if (!shown !== !h.shown) {
          if (shown) mesh.layers.set(ghostLayer)
          else {
            mesh.layers.set(0)
            // The view may jump right behind a house that is cut away there.
            // Its depth alone would leave a pale block in the picture.
            if (!mesh.userData.lowered) {
              mesh.layers.enable(occluderLayer)
              mesh.layers.enable(bodyLayer)
            }
          }
        }
        h.shown = shown
      }
      // A single house is no quarter. Wait until all that will join are ready.
      if (fresh && wanted > 1 && [...cell.homes.values()].every(h => packs.has(h.mesh) || start - h.since < settle)) {
        cell.build(this.material)
        this.add(cell.mesh!)
      }
      cell.arrange()
    }
  }
  dispose() {
    for (const cell of this.cells.values()) cell.dispose()
    this.cells.clear()
    this.cellOf.clear()
  }
}
