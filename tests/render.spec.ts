import { test, expect } from '@playwright/test'
import * as T from 'three'
import { InkWindow } from '../src/world/inkWindow'
import { blocksSight } from '../src/world/roofSight'
import { occluderLayer, patchHeights } from '../src/world/visibility'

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

test('Fernmodelle teilen die Vertices und geben die volle Auswahlgeometrie zurück', async () => {
  const { MeshoptSimplifier } = await import('three/addons/libs/meshopt_simplifier.module.js')
  const { distanceModel, distanceParts } = await import('../src/world/distance')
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
  // The nearest copy decides for all of them.
  distanceParts(part)
  expect(draw(part, 78)).toEqual(n)
  part.count = 1
  expect(draw(part, 78)).toBeLessThan(n)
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
  const view = {
    eye: new T.Vector3(),
    view: volume,
    sunlight: volume,
    far: 100,
    level: 0 as const,
    focal: [0, 0] as [number, number],
  }
  const draw = () => {
    to.draw(view)
    return (group.children[0] as T.InstancedMesh).count
  }
  from.plant([plant(0, 0), plant(-1, 1)])
  to.stage(structuredClone(from.pack()))()
  expect(draw()).toBe(2)
  const dirty = new Set([0])
  from.plant([], dirty)
  const change = to.stage(structuredClone(from.pack(dirty)), dirty, view)
  expect(draw()).toBe(2)
  change()
  expect(draw()).toBe(1)
  from.plant([plant(1, -1)])
  const next = to.stage(structuredClone(from.pack()), undefined, view)
  // Moving the camera before commit must discard the pending selection.
  to.draw({ ...view, far: 0 })
  expect((group.children[0] as T.InstancedMesh).count).toBe(0)
  next()
  expect(draw()).toBe(2)
  const ready = to.stage(structuredClone(from.pack()), undefined, view)
  ready()
  expect(draw()).toBe(2)
  const matrix = (group.children[0] as T.InstancedMesh).instanceMatrix
  matrix.clearUpdateRanges()
  const changed = new Set([-1])
  from.plant([plant(-1, 0.8)], changed)
  to.stage(structuredClone(from.pack(changed)), changed, view)()
  expect(draw()).toBe(2)
  expect(matrix.updateRanges).toEqual([{ start: 0, count: 16 }])
})

test('Geländegrenzen berücksichtigen gemeinsame Kanten und unvollständige Randbezirke', () => {
  const g = new T.PlaneGeometry(19, 17, 19, 17)
  const positions = g.attributes.position
  for (let i = 0; i < positions.count; i++) positions.setY(i, 0)
  positions.setY(16 * 20 + 16, -3)
  positions.setY(17 * 20 + 19, 7)
  expect(Array.from(patchHeights(g))).toEqual([-3, 0, -3, 0, -3, 0, -3, 7])
})

test('Hülle und alle Scheiben bleiben im selben Bereich, direkt und über den Worker', async () => {
  const { MeshoptSimplifier } = await import('three/addons/libs/meshopt_simplifier.module.js')
  const { distanceModel, detail, levels } = await import('../src/world/distance')
  const { strip, restore } = await import('../src/world/transfer')
  await MeshoptSimplifier.ready
  const scene = new T.Scene()
  const camera = new T.PerspectiveCamera()
  const renderer = {} as T.WebGLRenderer
  for (const worker of [false, true]) {
    const g = new T.SphereGeometry(3, 32, 24)
    const n = g.index!.count
    const windows = Array.from(g.index!.array.slice(-24))
    const fabric = new Set<string>()
    for (let i = 0; i < n - 24; i += 3) {
      const v = g.index!.getX(i)
      const u = g.attributes.uv.getX(v),
        t = g.attributes.uv.getY(v)
      if (u >= 0.75 && t >= 0.25 && t < 0.5) fabric.add(g.index!.array.slice(i, i + 3).join())
    }
    expect(fabric.size).toBeGreaterThan(0)
    g.addGroup(0, n - windows.length, 0)
    g.addGroup(n - windows.length, windows.length, 1)
    if (worker) detail(g, false)
    const shape = worker ? restore(structuredClone(strip(g))) : g
    const paint = [0, 1].map(() => new T.MeshBasicMaterial({ side: T.DoubleSide }))
    const mesh = new T.Mesh(shape, paint)
    distanceModel(mesh, 1)
    const [shell, pane] = shape.groups
    const offsets = levels.get(shape)!
    expect(offsets).toHaveLength(6)
    const check = (level: number) => {
      const start = offsets[level],
        end = offsets[level + 1]
      expect(shape.drawRange).toEqual({ start, count: end - start })
      expect(shell.start).toBe(start)
      expect(shell.count).toBeGreaterThan(0)
      expect(shell.start + shell.count).toBe(pane.start)
      expect(pane.start + pane.count).toBe(end)
      expect(Array.from(shape.index!.array.slice(pane.start, end))).toEqual(windows)
      if (level === 1 || level === 2) {
        const missing = new Set(fabric)
        for (let i = start; i < pane.start; i += 3) missing.delete(shape.index!.array.slice(i, i + 3).join())
        expect(missing.size).toBe(0)
      }
      expect(shape.groups[0]).toBe(shell)
      expect(shape.groups[1]).toBe(pane)
    }
    const original = new T.Mesh(new T.SphereGeometry(3, 32, 24), paint[0])
    for (const [level, z] of [15, 39, 65, 75].entries()) {
      camera.position.z = z
      camera.layers.set(level === 3 ? occluderLayer : 0)
      for (const group of shape.groups) {
        const args = [renderer, scene, camera, shape, paint[group.materialIndex!], group] as const
        mesh.onBeforeRender(...args)
        check(level)
        mesh.onAfterRender(...args)
        check(0)
      }
      const ray = new T.Raycaster(camera.position, new T.Vector3(0, 0, -1), 0, z)
      expect(blocksSight(mesh, ray.ray, z)).toBe(true)
      expect(ray.intersectObject(mesh)[0].distance).toBeCloseTo(ray.intersectObject(original)[0].distance)
    }
    const sun = new T.OrthographicCamera()
    for (const group of shape.groups) {
      const args = [renderer, mesh, camera, sun, shape, new T.MeshDepthMaterial(), group] as const
      mesh.onBeforeShadow(...args)
      check(3)
      mesh.onAfterShadow(...args)
      check(0)
    }
    // A cutaway uses one material, as does each house on low.
    ;(mesh as T.Mesh).material = paint[0]
    camera.layers.set(0)
    const args = [renderer, scene, camera, shape, paint[0], null] as const
    mesh.onBeforeRender(...args)
    check(2)
    mesh.onAfterRender(...args)
    check(0)
  }
})

test('Fernstufe und Schatten folgen dem Mittelpunkt einer versetzten Geometrie', async () => {
  const { MeshoptSimplifier } = await import('three/addons/libs/meshopt_simplifier.module.js')
  const { distanceModel, levels } = await import('../src/world/distance')
  await MeshoptSimplifier.ready
  const g = new T.SphereGeometry(3, 32, 24).translate(60, 0, 0)
  const mesh = new T.Mesh(g)
  mesh.rotation.y = Math.PI / 2
  mesh.updateMatrixWorld()
  const camera = new T.PerspectiveCamera()
  const renderer = {} as T.WebGLRenderer
  distanceModel(mesh, 1)
  const offsets = levels.get(g)!
  for (const z of [0, -60]) {
    camera.position.z = z
    const args = [renderer, new T.Scene(), camera, g, mesh.material, null] as const
    mesh.onBeforeRender(...args)
    expect(g.drawRange.start).toBe(offsets[z === 0 ? 2 : 0])
    mesh.onAfterRender(...args)
    const sun = [renderer, mesh, camera, new T.OrthographicCamera(), g, new T.MeshDepthMaterial(), null] as const
    mesh.onBeforeShadow(...sun)
    expect(g.drawRange.start).toBe(offsets[z === 0 ? 3 : 0])
    mesh.onAfterShadow(...sun)
  }
})

test('Einzelne Mauerstücke bleiben unter einem gemeinsamen Fernmodell anwählbar', async () => {
  const { wallPick } = await import('../src/world/wallPicks')
  const mat = new T.MeshBasicMaterial({ side: T.DoubleSide })
  const run = new T.Group()
  const pieces = [41, 42, 43].map((id, i) =>
    wallPick({ id, at: [0, 2 * i], high: 2, len: 2, yaw: Math.PI / 2, y: 1 }, 1, mat)
  )
  run.add(...pieces)
  run.updateMatrixWorld()
  const ray = new T.Raycaster(new T.Vector3(10, 2, 2), new T.Vector3(-1, 0, 0))
  expect(ray.intersectObject(run)[0].object.userData.hit).toEqual({ type: 'wall', side: 1, id: 42 })
  run.remove(pieces[1])
  expect(ray.intersectObject(run)).toHaveLength(0)
})

test('Ein aufgeschnittenes Haus hinterlässt nach einem Sprung aus der Ferne keine Tiefe', async () => {
  const { Quarters } = await import('../src/world/quarters')
  const { levels } = await import('../src/world/distance')
  const { bodyLayer, ghostLayer } = await import('../src/world/visibility')
  const plain = new T.MeshBasicMaterial(),
    plinth = new T.MeshBasicMaterial()
  const houses = [0, 4, 8].map(x => {
    const g = new T.BoxGeometry(3, 4, 3)
    const n = g.attributes.position.count
    g.setAttribute('color', new T.BufferAttribute(new Float32Array(n * 3), 3))
    // Every level of distance is the same box here.
    levels.set(g, [0, 0, 0, 36, 36, 36])
    const mesh = new T.Mesh(g, plain)
    mesh.position.x = x
    mesh.updateMatrixWorld()
    mesh.layers.enable(bodyLayer)
    return mesh
  })
  const quarters = new Quarters(plain, plain)
  quarters.sync(houses)
  for (const _ of quarters.ready());
  const far = new T.Vector3(0, 20, 120)
  for (let i = 0; i < 3; i++) quarters.update(far, 3)
  expect(houses.every(h => h.layers.isEnabled(ghostLayer))).toBe(true)
  // The world cuts the house before its quarter gives it back.
  houses[1].userData.lowered = true
  houses[1].material = plinth
  houses[1].layers.disable(bodyLayer)
  quarters.update(new T.Vector3(0, 5, 6), 3)
  expect(houses.map(h => h.layers.isEnabled(0))).toEqual([true, true, true])
  expect(houses.map(h => h.layers.isEnabled(bodyLayer))).toEqual([true, false, true])
})

test('Prächtig zeichnet die Schneedecke der nahen Stadt ohne Shaderfehler', async ({ page }) => {
  test.slow()
  const { readFile } = await import('node:fs/promises')
  const s = JSON.parse(await readFile('docs/chroniken/Die-fuenf-Siegel.auen', 'utf8'))
  s.realm.sky = { kind: 'snow', snow: 90, since: s.tick - 1100, until: s.tick + 1500, wind: 25 }
  const faults: string[] = []
  page.on('pageerror', e => faults.push(e.message))
  page.on('console', m => {
    if (m.type() === 'error') faults.push(m.text())
  })
  await page.setViewportSize({ width: 544, height: 306 })
  await page.addInitScript(save => {
    localStorage.setItem('auenwacht.auto.1', save)
    localStorage.setItem('auenwacht.settings.1', JSON.stringify({ quality: 'high', auto: false }))
    // Observe actual draws even on a production build without window.world.
    const gl = WebGL2RenderingContext.prototype
    const source = gl.shaderSource,
      attach = gl.attachShader,
      use = gl.useProgram,
      draw = gl.drawElements
    const shaders = new WeakSet<WebGLShader>(),
      programs = new WeakSet<WebGLProgram>()
    let active = false
    gl.shaderSource = function (shader, code) {
      if (code.includes('uHeights') && code.includes('vSnow')) shaders.add(shader)
      source.call(this, shader, code)
    }
    gl.attachShader = function (program, shader) {
      if (shaders.has(shader)) programs.add(program)
      attach.call(this, program, shader)
    }
    gl.useProgram = function (program) {
      active = !!program && programs.has(program)
      use.call(this, program)
    }
    gl.drawElements = function (mode, count, type, offset) {
      draw.call(this, mode, count, type, offset)
      if (active && count > 0) document.documentElement.dataset.snow = 'drawn'
    }
  }, JSON.stringify(s))
  await page.goto('./')
  await expect(page.locator('#splash')).toBeHidden({ timeout: 150000 })
  expect(faults).toEqual([])
  await expect(page.locator('html')).toHaveAttribute('data-snow', 'drawn')
  expect(faults).toEqual([])
})

test('Ein einzelner Ladehänger bleibt folgenlos, dauernde Überlast senkt die Stufe', async () => {
  const { Pace } = await import('../src/world/pace')
  const pace = new Pace()
  const run = (n: number, dt: number) => {
    for (let i = 0; i < n; i++) pace.observe(dt)
  }
  for (const pause of [0.2, 0.4]) {
    pace.observe(pause)
    run(120, 1 / 60)
    expect(pace.scale).toBe(1)
  }
  for (const dt of [1 / 30, 0.4]) {
    pace.reset()
    run(Math.ceil(0.9 / dt) + 2, dt)
    if (dt < 0.25) expect(pace.scale).toBeLessThan(1)
    run(75, dt)
    expect(pace.exhausted).toBe(true)
  }
  // A display of 120 Hz: a little less is fine, a lot is not, and where it
  // does not help the picture keeps all its pixels.
  pace.reset()
  run(400, 1 / 120)
  expect(pace.scale).toBe(1)
  for (let i = 0; i < 900; i++) pace.observe((pace.scale > 0.9 ? [1, 2] : [1])[i % (pace.scale > 0.9 ? 2 : 1)] / 120)
  expect(pace.scale).toBeGreaterThanOrEqual(0.8)
  expect(pace.scale).toBeLessThan(1)
  pace.reset()
  run(400, 1 / 120)
  run(900, 1 / 65)
  expect(pace.scale).toBe(1)
  pace.reset()
  pace.fixed = true
  run(240, 0.04)
  expect(pace.scale).toBe(1)
  expect(pace.exhausted).toBe(false)
})

test('Bei einer Drehung bleiben die gespeicherten Hände am Griff der Waffe', async () => {
  const { moveBones } = await import('../src/world/humanPose')
  const hand = new T.Matrix4().makeRotationZ(0.65).setPosition(3, 0.6, -7)
  const arm = new T.Matrix4().makeRotationX(0.3).setPosition(3.2, 0.4, -7.1)
  const pack = (m: T.Matrix4) => m.clone().transpose().elements.slice(0, 12)
  const packed = new Float32Array([42, ...pack(arm), ...pack(hand), 37])
  for (const yaw of [0, -0.5, Math.PI]) {
    const delta = new T.Matrix4().makeRotationY(yaw).setPosition(-2, 0.35, 0.4)
    const row = packed.slice()
    moveBones(row, 1, 2, delta)
    const expected = [42, ...pack(arm.clone().premultiply(delta)), ...pack(hand.clone().premultiply(delta)), 37]
    for (let i = 0; i < row.length; i++) expect(row[i]).toBeCloseTo(expected[i], 5)
  }
})

test('Der Sichttest ganzer Gruppen behält Figuren und Bäume am Bildrand', async () => {
  const { classifySphere } = await import('../src/world/visibility')
  const view = new T.Frustum().setFromProjectionMatrix(new T.Matrix4())
  expect(classifySphere(view, 0, 0, 0, 0.5)).toBe(1)
  expect(classifySphere(view, 1, 0, 0, 0.5)).toBe(0)
  expect(classifySphere(view, 0, 0, -1.5, 0.5)).toBe(0)
  expect(classifySphere(view, 0, 1.51, 0, 0.5)).toBe(-1)
})
