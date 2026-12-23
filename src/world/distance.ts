import * as T from 'three'
import { MeshoptSimplifier } from 'three/addons/libs/meshopt_simplifier.module.js'
import { actorLayer, eyeLayer, mirrorLayer, occluderLayer } from './visibility'
import type { Level } from './quality'

let ready = false
export const simplifier = MeshoptSimplifier.ready.then(() => {
  ready = true
})
const flags = ['Prune', 'Permissive', 'ErrorAbsolute']

// Keep normals, paint, atlas coordinates and the original shape for picking.
// The additional index lists share all vertex buffers with that shape.
type Indices = Uint16Array | Uint32Array
function reduce(g: T.BufferGeometry, fraction: number, error: number, indices = g.index!.array as Indices) {
  const pos = g.attributes.position.array as Float32Array
  const count = 3 * Math.max(4, Math.round((indices.length * fraction) / 3))
  const small = MeshoptSimplifier.simplify(indices, pos, 3, Math.min(count, indices.length), error, flags)[0]
  return small.length ? small : indices
}

// Do not weld the coincident edges of different widths of striped cloth.
// These are small panels (20 triangles per stripe), so keep them intact.
function separateCloth(g: T.BufferGeometry, shell: Indices) {
  const uv = g.attributes.uv?.array
  if (!uv) return
  let sorted: Indices | undefined
  let end = shell.length
  for (let i = 0; i < end;) {
    const j = 2 * (sorted ?? shell)[i]
    // Skin.Fabric is the last cell of the second atlas row.
    if (uv[j] < 0.75 || uv[j + 1] < 0.25 || uv[j + 1] >= 0.5) {
      i += 3
      continue
    }
    sorted ??= shell.slice()
    end -= 3
    for (let k = 0; k < 3; k++) {
      const t = sorted[i + k]
      sorted[i + k] = sorted[end + k]
      sorted[end + k] = t
    }
  }
  if (sorted) return { shell: sorted.subarray(0, end), cloth: sorted.subarray(end) }
}
export function outcrop(g: T.BufferGeometry, fraction: number, error: number) {
  if (ready) {
    const small = reduce(g, fraction, error)
    if (small.length) g.setIndex(new T.BufferAttribute(small, 1))
  }
  return g
}
const center = new T.Vector3()
function distance(mesh: T.Mesh, eye: T.Vector3) {
  const g = mesh.geometry
  if (!g.boundingSphere) g.computeBoundingSphere()
  const d = center.copy(g.boundingSphere!.center).applyMatrix4(mesh.matrixWorld).distanceTo(eye)
  // A run spans up to 16 lengths. Keep the end next to the camera intact,
  // and count large halls from their near side as well.
  const r = g.boundingSphere!.radius
  return mesh.name === 'wall' ? d - r : d - Math.max(0, r - 2.4)
}
/** Metres up to which a house shows all of its faces, and about half. A
 * step must stay below the size of a drawn pixel. */
const reach = [
  [24, 41],
  [28, 47],
  [32, 54],
  [38, 64],
]
const scheduled = new WeakMap<T.Mesh, Level>()
export const levels = new WeakMap<T.BufferGeometry, number[]>()
export function detail(g: T.BufferGeometry, part: boolean) {
  if (!ready || !g.index || g.index.count < 120) return
  let ranges = levels.get(g)
  if (ranges) return ranges
  const indices = g.index.array as Indices
  const [body, pane] = g.groups
  // Only the two contiguous groups produced by Kit.geometry(Skin.Glass).
  if (
    body &&
    (g.groups.length !== 2 ||
      body.start !== 0 ||
      body.count !== pane.start ||
      pane.start + pane.count !== indices.length ||
      body.materialIndex !== 0 ||
      pane.materialIndex !== 1)
  )
    return
  const shell = indices.subarray(0, pane?.start ?? indices.length)
  if (shell.length < 120) return
  const glass = indices.subarray(shell.length)
  const panels = !part ? separateCloth(g, shell) : undefined
  const source = panels?.shell ?? shell
  if (!source.length) return
  const medium = reduce(g, part ? 0.48 : 0.55, part ? 0.009 : 0.022, source)
  const far = reduce(g, part ? 0.14 : 0.24, part ? 0.021 : 0.049, source)
  const chunks = [indices]
  ranges = [0, indices.length]
  for (const list of [medium, far]) {
    if (panels) chunks.push(list, panels.cloth)
    else chunks.push(list)
    chunks.push(glass)
    ranges.push(ranges.at(-1)! + list.length + (panels?.cloth.length ?? 0) + glass.length)
  }
  if (!part) {
    const shadow = reduce(g, 0.075, 0.19, shell)
    chunks.push(shadow, glass)
    ranges.push(ranges.at(-1)! + shadow.length + glass.length)
  }
  const all = indices instanceof Uint16Array ? new Uint16Array(ranges.at(-1)!) : new Uint32Array(ranges.at(-1)!)
  let start = 0
  for (const chunk of chunks) {
    all.set(chunk, start)
    start += chunk.length
  }
  g.setIndex(new T.BufferAttribute(all, 1))
  g.setDrawRange(0, indices.length)
  levels.set(g, ranges)
  return ranges
}
export function distanceModel(mesh: T.Mesh, craft: Level, part = false) {
  const g = mesh.geometry
  if (scheduled.has(mesh)) {
    scheduled.set(mesh, craft)
    return
  }
  const ranges = detail(g, part)
  if (!ranges) return
  scheduled.set(mesh, craft)
  const [body, pane] = g.groups
  const draw = (level: number) => {
    const start = ranges[level],
      end = ranges[level + 1]
    g.setDrawRange(start, end - start)
    // Render lists hold references to these groups. Keep them valid for
    // both render items and restore the full shape for CPU raycasts.
    if (pane) {
      body.start = start
      pane.start = end - pane.count
      body.count = pane.start - start
    }
  }
  // Stagger the small changes across the street instead of switching an
  // entire row at once. The eye still sees every face at short range.
  const bias = ((mesh.id * 0.61803398875) % 1) * 3
  mesh.onBeforeRender = (_, __, camera) => {
    const grade = scheduled.get(mesh)!
    if (camera instanceof T.OrthographicCamera) return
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
      d = distance(mesh, eye)
    }
    d -= bias
    const { mask } = camera.layers
    const behind = mask === 1 << occluderLayer
    // Ripples and a small picture hide the rest in the lake.
    const mirrored = (mask & (1 << mirrorLayer)) !== 0 && !(mask & (1 << eyeLayer))
    const [near, far] = reach[grade]
    draw(part ? (d > far ? 2 : d > near ? 1 : 0) : behind ? 3 : mirrored ? (d > near ? 3 : 2) : d > far ? 2 : d > near ? 1 : 0)
  }
  mesh.onAfterRender = () => draw(0)
  if (!part) {
    mesh.onBeforeShadow = (_, __, camera) => {
      const d = distance(mesh, camera.position)
      draw(d > (craft ? 32 : 24) ? 3 : d > (craft ? 18 : 14) ? 2 : d > 9 ? 1 : 0)
    }
    mesh.onAfterShadow = () => draw(0)
  }
}

// Only legacy rigid, painted parts. Skinned actors own their own LODs.
export function rigidParts(
  group: T.Group,
  material: T.Material,
  craft: Level,
  start = 0,
  end = group.children.length
) {
  for (let i = start; i < end; i++) {
    const m = group.children[i]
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
}
