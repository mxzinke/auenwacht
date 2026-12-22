import { test, expect } from '@playwright/test'
import * as T from 'three'
import { InkWindow } from '../src/world/inkWindow'
import { blocksSight } from '../src/world/roofSight'
import { WallCells } from '../src/world/wallCells'
import { occluderLayer } from '../src/world/visibility'

test('Umrisse behalten nur Hindernisse vor den Soldaten und stellen die Ebenen wieder her', () => {
  const scene = new T.Scene()
  const camera = new T.PerspectiveCamera(36, 1, 0.21, 310)
  const body = new T.BoxGeometry(0.4, 1, 0.4)
  const marks = new T.InstancedMesh(body, new T.MeshBasicMaterial(), 1)
  marks.layers.set(2)
  marks.setMatrixAt(0, new T.Matrix4().makeTranslation(0, 0, -12))
  scene.add(marks)
  const boxes = [
    [0, -6],
    [2, -6],
    [0, -18],
  ].map(([x, z]) => {
    const mesh = new T.Mesh(body)
    mesh.position.set(x, 0, z)
    mesh.layers.enable(occluderLayer)
    scene.add(mesh)
    return mesh
  })
  scene.updateMatrixWorld()
  const ink = new InkWindow()
  expect(ink.fit(scene, camera, 800, 800)).toBe(true)
  ink.narrow(scene, camera)
  expect(boxes.map(o => o.layers.isEnabled(occluderLayer))).toEqual([true, false, false])
  expect(boxes.every(o => o.layers.isEnabled(0))).toBe(true)
  ink.restore()
  expect(boxes.every(o => o.layers.isEnabled(occluderLayer))).toBe(true)
  marks.visible = false
  expect(ink.fit(scene, camera, 800, 800)).toBe(false)
})

test('Dachschnitt entspricht dem vollständigen Strahltest auch bei gedrehten und gestauchten Häusern', () => {
  const mesh = new T.Mesh(new T.BoxGeometry(3, 5, 4, 8, 7, 5), new T.MeshBasicMaterial({ side: T.DoubleSide }))
  mesh.position.set(1, 2, -7)
  mesh.rotation.y = 0.56
  mesh.scale.y = 0.8
  mesh.updateMatrixWorld()
  for (const x of [-4, 0, 1.5, 2, 3, 7])
    for (const y of [0.5, 2, 4.2])
      for (const far of [4, 6, 9, 12]) {
        const caster = new T.Raycaster(new T.Vector3(x, y, 0), new T.Vector3(0, 0, -1), 0, far)
        expect(blocksSight(mesh, caster.ray, far)).toBe(caster.intersectObject(mesh).length > 0)
      }
})

test('Mauerzellen überleben lokale Umbauten und die Auswahl trifft den ursprünglichen Stein', () => {
  const cells = new WallCells()
  const walls = [1, 2, 3, 10, 11].map(x => {
    const group = new T.Group()
    group.position.set(x, 0, -5)
    const m = new T.Mesh(new T.BoxGeometry())
    group.add(m)
    group.updateMatrixWorld()
    return m
  })
  cells.update(walls)
  const unchanged = cells.children[1]
  expect(cells.children).toHaveLength(2)
  expect(walls.every(m => !m.visible)).toBe(true)
  const ray = new T.Raycaster(new T.Vector3(2, 0, 0), new T.Vector3(0, 0, -1))
  expect(ray.intersectObjects(walls, false)[0].object).toBe(walls[1])
  cells.update(walls.slice(2))
  expect(cells.children).toEqual([unchanged])
  expect(walls[2].visible).toBe(true)
})
