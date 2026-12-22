import * as T from 'three'
import { levels } from './distance'

// Kit geometry has a small, fixed layout. Pass the typed arrays directly,
// without JSON, cloning Three objects or sending materials to the worker.
export function strip(g: T.BufferGeometry) {
  return {
    attributes: Object.entries(g.attributes).map(([name, a]) => ({
      name,
      array: a.array,
      size: a.itemSize,
      normalized: a.normalized,
    })),
    index: g.index?.array,
    ranges: levels.get(g),
    groups: g.groups.map(group => ({ ...group })),
  }
}
export type Shape = ReturnType<typeof strip>
export function restore(shape: Shape) {
  const g = new T.BufferGeometry()
  for (const a of shape.attributes) g.setAttribute(a.name, new T.BufferAttribute(a.array, a.size, a.normalized))
  if (shape.index) g.setIndex(new T.BufferAttribute(shape.index, 1))
  for (const { start, count, materialIndex } of shape.groups) g.addGroup(start, count, materialIndex)
  if (shape.ranges) {
    levels.set(g, shape.ranges)
    g.setDrawRange(0, shape.ranges[1])
  }
  return g
}
