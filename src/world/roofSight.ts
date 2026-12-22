import * as T from 'three'

// House kits are indexed, static and double-sided. The roof cut only needs
// one hit, not a sorted list with normals and texture coordinates. Nearby
// triangles in the index usually belong to the same beam, door or roof.
const boxes = new WeakMap<T.BufferGeometry, T.Box3[]>()
const batch = 96 * 3
const inverse = new T.Matrix4(),
  local = new T.Ray()
const a = new T.Vector3(),
  b = new T.Vector3(),
  c = new T.Vector3(),
  hit = new T.Vector3()

export function blocksSight(mesh: T.Mesh, ray: T.Ray, far: number) {
  const g = mesh.geometry,
    p = g.attributes.position,
    ids = g.index!.array.subarray(0, g.drawRange.count)
  let bounds = boxes.get(g)
  if (!bounds) {
    bounds = []
    for (let i = 0; i < ids.length; i += batch) {
      const box = new T.Box3()
      for (let j = i; j < Math.min(i + batch, ids.length); j++) box.expandByPoint(a.fromBufferAttribute(p, ids[j]))
      bounds.push(box)
    }
    boxes.set(g, bounds)
  }
  local.copy(ray).applyMatrix4(inverse.copy(mesh.matrixWorld).invert())
  for (let i = 0; i < bounds.length; i++) {
    if (!local.intersectsBox(bounds[i])) continue
    for (let j = i * batch; j < Math.min((i + 1) * batch, ids.length); j += 3) {
      a.fromBufferAttribute(p, ids[j])
      b.fromBufferAttribute(p, ids[j + 1])
      c.fromBufferAttribute(p, ids[j + 2])
      if (
        local.intersectTriangle(a, b, c, false, hit) &&
        hit.applyMatrix4(mesh.matrixWorld).distanceToSquared(ray.origin) <= far * far
      )
        return true
    }
  }
  return false
}
