import * as T from 'three'
import { MeshoptSimplifier } from 'three/addons/libs/meshopt_simplifier.module.js'
import { actorLayer, occluderLayer } from './visibility'
import type { Level } from './quality'

let ready = false
MeshoptSimplifier.ready.then(() => {
  ready = true
})
const flags = ['Prune', 'Permissive', 'ErrorAbsolute']

// Keep normals, paint, atlas coordinates and the original shape for picking.
// The additional index lists share all vertex buffers with that shape.
function reduce(g: T.BufferGeometry, fraction: number, error: number) {
  const pos = g.attributes.position.array as Float32Array
  const indices = g.index!.array as Uint16Array | Uint32Array
  const count = 3 * Math.max(4, Math.round((indices.length * fraction) / 3))
  return MeshoptSimplifier.simplify(indices, pos, 3, Math.min(count, indices.length), error, flags)[0]
}
export function outcrop(g: T.BufferGeometry, fraction: number, error: number) {
  if (ready) {
    const small = reduce(g, fraction, error)
    if (small.length) g.setIndex(new T.BufferAttribute(small, 1))
  }
  return g
}
const light = new T.Vector3()
const scheduled = new WeakMap<T.Mesh, Level>()
export const levels = new WeakMap<T.BufferGeometry, number[]>()
export function detail(g: T.BufferGeometry, part: boolean) {
  if (!ready || !g.index || g.index.count < 120) return
  let ranges = levels.get(g)
  if (ranges) return ranges
  const indices = g.index!.array as Uint16Array | Uint32Array
  const medium = reduce(g, part ? 0.48 : 0.55, part ? 0.009 : 0.022)
  const far = reduce(g, part ? 0.14 : 0.24, part ? 0.021 : 0.049)
  const shadow = part ? far : reduce(g, 0.075, 0.19)
  const all =
    indices instanceof Uint16Array
      ? new Uint16Array(indices.length + medium.length + far.length + (part ? 0 : shadow.length))
      : new Uint32Array(indices.length + medium.length + far.length + (part ? 0 : shadow.length))
  all.set(indices)
  all.set(medium, indices.length)
  all.set(far, indices.length + medium.length)
  if (!part) all.set(shadow, indices.length + medium.length + far.length)
  g.setIndex(new T.BufferAttribute(all, 1))
  g.setDrawRange(0, indices.length)
  ranges = [
    0,
    indices.length,
    indices.length + medium.length,
    indices.length + medium.length + far.length,
    all.length,
  ]
  levels.set(g, ranges)
  return ranges
}
export function distanceModel(mesh: T.Mesh, craft: Level, part = false) {
  const g = mesh.geometry
  if (scheduled.has(mesh)) {
    scheduled.set(mesh, craft)
    return
  }
  if (craft > 1) return
  const ranges = detail(g, part)
  if (!ranges) return
  scheduled.set(mesh, craft)
  const draw = (level: number) => {
    if (ranges[level + 1] === ranges[level]) level = 0
    g.setDrawRange(ranges[level], ranges[level + 1] - ranges[level])
  }
  // Stagger the small changes across the street instead of switching an
  // entire row at once. The eye still sees every face at short range.
  const bias = ((mesh.id * 0.61803398875) % 1) * 3
  mesh.onBeforeRender = (_, __, camera) => {
    const grade = scheduled.get(mesh)!
    if (grade > 1 || camera instanceof T.OrthographicCamera) return
    const eye = camera.position
    let d = Infinity
    if (part && mesh instanceof T.InstancedMesh) {
      const a = mesh.instanceMatrix.array
      for (let j = 12; j < mesh.count * 16; j += 16) {
        const dist = (a[j] - eye.x) ** 2 + (a[j + 1] - eye.y) ** 2 + (a[j + 2] - eye.z) ** 2
        if (dist < d) d = dist
      }
      d = Math.sqrt(d)
    } else {
      d = light.setFromMatrixPosition(mesh.matrixWorld).distanceTo(eye)
    }
    const distance = d - bias
    const behind = camera.layers.mask === 1 << occluderLayer
    draw(behind ? 3 : distance > (grade ? 49 : 41) ? 2 : distance > (grade ? 30 : 24) ? 1 : 0)
  }
  mesh.onAfterRender = () => draw(0)
  if (!part) {
    mesh.onBeforeShadow = (_, __, camera) => {
      const d = light.setFromMatrixPosition(mesh.matrixWorld).distanceTo(camera.position)
      draw(d > (craft ? 32 : 24) ? 3 : d > (craft ? 18 : 14) ? 2 : 0)
    }
    mesh.onAfterShadow = () => draw(0)
  }
}

// Only legacy rigid, painted parts. Skinned actors own their own LODs.
export function rigidParts(group: T.Group, material: T.Material, craft: Level) {
  for (const m of group.children)
    if (
      (m instanceof T.InstancedMesh &&
        m.material === material &&
        m.layers.isEnabled(actorLayer) &&
        m.onBeforeRender === T.Object3D.prototype.onBeforeRender &&
        Object.keys(m.geometry.attributes).length === 4) ||
      (m instanceof T.InstancedMesh && scheduled.has(m))
    )
      distanceModel(m, craft, true)
}
