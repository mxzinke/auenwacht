import * as T from 'three'
import { mergeGeometries } from 'three/addons/utils/BufferGeometryUtils.js'

// Only the static body of a wall joins a cell. Keep the individual meshes
// for raycasting, and leave all moving flags, gates and fittings alone.
export class WallCells extends T.Group {
  private cells = new Map<string, T.Mesh>()
  update(walls: T.Mesh[]) {
    const groups = new Map<string, T.Mesh[]>()
    for (const mesh of walls) {
      // A guardroom with panes is painted in two materials and stands alone.
      if (Array.isArray(mesh.material)) {
        mesh.visible = true
        continue
      }
      const { x, z } = mesh.parent!.position
      const key = Math.floor(x / 9) + ',' + Math.floor(z / 9)
      const group = groups.get(key)
      if (group) group.push(mesh)
      else groups.set(key, [mesh])
    }
    const next = new Map<string, T.Mesh>()
    for (const group of groups.values()) {
      const first = group[0]
      if (group.length === 1) {
        first.visible = true
        continue
      }
      // A replacement body gets a new id. Edits to another section of
      // wall or to the town need no geometry allocation or GPU upload.
      const key = group.map(m => m.id).join(',')
      let merged = this.cells.get(key)
      if (!merged) {
        const geometry = mergeGeometries(group.map(m => m.geometry.clone().applyMatrix4(m.matrixWorld)))
        merged = new T.Mesh(geometry, first.material)
        merged.name = 'wall'
        merged.layers.mask = first.layers.mask
        merged.castShadow = first.castShadow
        merged.receiveShadow = first.receiveShadow
        this.add(merged)
      }
      next.set(key, merged)
      for (const m of group) m.visible = false
    }
    for (const [key, mesh] of this.cells) {
      if (next.has(key)) continue
      mesh.geometry.dispose()
      this.remove(mesh)
    }
    this.cells = next
  }
}
