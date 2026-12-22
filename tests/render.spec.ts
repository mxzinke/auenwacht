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

test('Fernmodelle teilen die Vertices und geben die volle Auswahlgeometrie zurück', async () => {
  const { MeshoptSimplifier } = await import('three/addons/libs/meshopt_simplifier.module.js')
  const { distanceModel, rigidParts } = await import('../src/world/distance')
  const { strip, restore } = await import('../src/world/transfer')
  const { actorLayer } = await import('../src/world/visibility')
  await MeshoptSimplifier.ready
  const g = new T.SphereGeometry(1, 36, 24)
  const n = g.index!.count
  const face = new T.Mesh(g)
  distanceModel(face, 0)
  const copy = restore(structuredClone(strip(g)))
  const mesh = new T.Mesh(copy)
  distanceModel(mesh, 0)
  const camera = new T.PerspectiveCamera()
  const draw = (m: T.Mesh, z: number) => {
    camera.position.z = z
    const args = [
      {} as T.WebGLRenderer,
      new T.Scene(),
      camera,
      m.geometry,
      m.material as T.Material,
      new T.Group(),
    ] as const
    m.onBeforeRender(...args)
    const result = m.geometry.drawRange.count
    m.onAfterRender(...args)
    return result
  }
  expect(draw(mesh, 13)).toEqual(n)
  expect(draw(mesh, 78)).toBeLessThan(n)
  expect(copy.drawRange).toEqual({ start: 0, count: n })
  expect(copy.attributes.position.count).toEqual(g.attributes.position.count)
  const group = new T.Group()
  const part = new T.InstancedMesh(new T.SphereGeometry(1, 36, 24), new T.MeshBasicMaterial(), 2)
  part.geometry.setAttribute('color', part.geometry.attributes.normal.clone())
  group.add(part)
  part.layers.set(actorLayer)
  part.setMatrixAt(0, new T.Matrix4())
  part.setMatrixAt(1, new T.Matrix4().makeTranslation(0, 0, 74))
  rigidParts(group, part.material as T.Material, 0)
  expect(draw(part, 78)).toEqual(n)
  part.count = 1
  expect(draw(part, 78)).toBeLessThan(n)
  rigidParts(group, part.material as T.Material, 2)
  expect(draw(part, 78)).toEqual(n)
})

test('Pflanzbezirke wechseln atomar und leere Bezirke verschwinden', async () => {
  const { Stand } = await import('../src/world/stands')
  const group = new T.Group()
  const create = (parent: T.Group) =>
    new Stand(
      parent,
      { items: [], geometry: new T.BoxGeometry(), material: new T.MeshBasicMaterial(), casts: false },
      Infinity
    )
  const from = create(new T.Group()),
    to = create(group)
  const plant = (tile: number, x: number) => ({ tile, x, y: 0, z: -5, yaw: 0, scale: 1, sy: 1, color: 0xffffff })
  const volume = new T.Frustum().setFromProjectionMatrix(new T.PerspectiveCamera(60, 1, 0.1, 100).projectionMatrix)
  const draw = () => {
    to.draw({ eye: new T.Vector3(), view: volume, sunlight: volume, far: 100, level: 0, focal: [0, 0] })
    return (group.children[0] as T.InstancedMesh).count
  }
  from.plant([plant(0, 0), plant(-1, 1)])
  to.stage(structuredClone(from.pack()))()
  expect(draw()).toBe(2)
  const dirty = new Set([0])
  from.plant([], dirty)
  const change = to.stage(structuredClone(from.pack(dirty)), dirty)
  expect(draw()).toBe(2)
  change()
  expect(draw()).toBe(1)
})
