import * as T from 'three'
import type { Rampart } from './rampart'

const box = new T.BoxGeometry(1, 1, 1)
type Pick = ReturnType<Rampart['build']>['picks'][number]

// Picking stays per length even when the renderer draws one simplified run.
export function wallPick(piece: Pick, side: number, material: T.Material) {
  const mesh = new T.Mesh(box, material)
  mesh.visible = false
  mesh.position.set(piece.at[0], piece.y + piece.high / 2, piece.at[1])
  mesh.rotation.y = piece.yaw
  mesh.scale.set(piece.len, piece.high, 0.8)
  mesh.userData.hit = { type: 'wall', side, id: piece.id }
  return mesh
}
