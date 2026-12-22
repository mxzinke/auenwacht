// Census of the hardware path without rasterization. Keep Three's culling,
// layers, shaders and buffer uploads, but intercept actual GL draw commands.
import { studio, plates } from './studio.mjs'
import { dirname } from 'node:path'
import { mkdir, writeFile } from 'node:fs/promises'
const prefix = process.argv[2] || '.local/census'
const width = +(process.env.W || 1920),
  height = +(process.env.H || 1080)
const grades = (process.env.Q || 'low,normal,high,royal').split(',')
const frames = +(process.env.FRAMES || 24)

await mkdir(dirname(prefix), { recursive: true })

function count() {
  const r = world.renderer,
    gl = r.getContext()
  let result, pass, kind
  const names = new Map()
  const nameOf = target => {
    if (!target) return 'screen'
    const id = target.texture.uuid
    if (!names.has(id)) names.set(id, 'target' + names.size)
    return names.get(id)
  }
  const draw = r.renderBufferDirect
  r.renderBufferDirect = function (camera, scene, geometry, material, object, group) {
    const target = r.getRenderTarget()
    const p = world.pass
    const name =
      camera === world.sun.shadow.camera
        ? 'shadow'
        : target === world.glass.target
          ? 'mirror'
          : target === world.roofline.target
            ? 'roof'
            : target === p.mask || target === p.solid
              ? 'outline'
              : camera === world.camera
                ? 'scene'
                : 'post'
    pass = result[name] ??= { calls: 0, triangles: 0, vertices: 0, programChanges: 0, targets: {}, parts: {} }
    const size = target ? target.viewport.z * target.viewport.w : world.canvas.width * world.canvas.height
    const key = nameOf(target)
    if (name === 'post') pass.fragments = (pass.fragments || 0) + size
    pass.targets[key] = {
      pixels: size,
      // Estimated bytes including a resolved attachment and MSAA storage.
      bytes: target
        ? target.width *
          target.height *
          ((target.texture.type === 1016 ? 8 : 4) + (target.depthBuffer ? 4 : 0)) *
          (1 + target.samples)
        : 0,
      samples: target?.samples || 1,
      width: target?.width || world.canvas.width,
      height: target?.height || world.canvas.height,
    }
    let top = object
    while (top.parent && top.parent !== world.scene) top = top.parent
    kind =
      top === world.structures
        ? object.userData.hit?.type || object.name || 'detail'
        : top === world.people.group
          ? 'people'
          : top === world.flora
            ? object.material === world.paints.leaves
              ? 'trees'
              : object.material === world.paints.meadow
                ? 'grass'
                : 'nature'
            : object.name || 'other'
    draw.call(r, camera, scene, geometry, material, object, group)
  }
  for (const name of ['drawElements', 'drawArrays', 'drawElementsInstanced', 'drawArraysInstanced']) {
    gl[name] = (...a) => {
      const n = a[name.includes('Elements') ? 1 : 2] * (name.endsWith('Instanced') ? a.at(-1) : 1)
      const t = a[0] === gl.TRIANGLES ? n / 3 : 0
      pass.calls++
      pass.triangles += t
      pass.vertices += n
      pass.parts[kind] = (pass.parts[kind] || 0) + t
    }
  }
  for (const name of ['clear', 'blitFramebuffer']) gl[name] = () => {}
  for (const name of [
    'useProgram',
    'bufferData',
    'bufferSubData',
    'linkProgram',
    'compileShader',
    'getProgramParameter',
    'getProgramInfoLog',
    'getShaderInfoLog',
  ]) {
    const fn = gl[name].bind(gl)
    gl[name] = (...a) => {
      if (name === 'useProgram') {
        if (pass) pass.programChanges++
      } else if (name.startsWith('buffer')) {
        const i = name === 'bufferData' ? 1 : 2
        result.uploads++
        result.bytes += a[i + 2] && i === 2 ? a[i + 2] * a[i].BYTES_PER_ELEMENT : (a[i]?.byteLength ?? 0)
      } else {
        const t = performance.now()
        const v = fn(...a)
        result.shaderMs += performance.now() - t
        return v
      }
      return fn(...a)
    }
  }
  window.measure = (s, index, t) => {
    pass = null
    result = { uploads: 0, bytes: 0, shaderMs: 0 }
    r.info.reset()
    scenes.frame(world, s, index, t, 1 / 60)
    result.triangles = r.info.render.triangles
    result.calls = r.info.render.calls
    result.programs = r.info.programs.length
    result.crowd = world.people.crowd.length / 2
    result.glObjects = { ...r.info.memory }
    result.inkShare = world.pass.masked
      ? (world.pass.ink.uv.z - world.pass.ink.uv.x) * (world.pass.ink.uv.w - world.pass.ink.uv.y)
      : 0
    const passes = Object.values(result).filter(v => v.targets)
    const targets = Object.assign({}, ...passes.map(p => p.targets))
    result.targetBytes = Object.values(targets).reduce((a, t) => a + t.bytes, 0)
    if (passes.reduce((a, p) => a + p.calls, 0) !== result.calls || gl.isContextLost())
      throw Error('Unvollständige Messung')
    return result
  }
  window.cpu = (s, index, frames) => {
    const render = r.render
    const target = r.setRenderTarget
    const clear = r.clear
    r.render = r.setRenderTarget = r.clear = () => {}
    const times = {}
    const undo = []
    for (const [owner, key] of [
      [world.people, 'update'],
      [world.flora, 'range'],
      [world.patches, 'range'],
      [world.glass, 'prepare'],
      [world, 'actors'],
      [world, 'clearRoofs'],
      [world.pass, 'render'],
    ]) {
      const original = owner[key]
      const name = owner.constructor.name + '.' + key
      const samples = (times[name] = [])
      owner[key] = function (...a) {
        const start = performance.now()
        const value = original.apply(this, a)
        samples.push(performance.now() - start)
        return value
      }
      undo.push(() => (owner[key] = original))
    }
    const total = (times.frame = [])
    for (let i = 0; i < frames + 4; i++) {
      const start = performance.now()
      scenes.frame(world, s, index, 0.1 + i / 60, 1 / 60)
      total.push(performance.now() - start)
    }
    for (const reset of undo) reset()
    r.render = render
    r.setRenderTarget = target
    r.clear = clear
    for (const [key, a] of Object.entries(times)) {
      const sample = a.slice(4).sort((a, b) => a - b)
      times[key] = sample[Math.floor(sample.length / 2)] || 0
    }
    return times
  }
}
await studio(width, height, async (page, load) => {
  const cdp = await page.context().newCDPSession(page)
  await cdp.send('Profiler.enable')
  async function profile(name, work) {
    await cdp.send('Profiler.start')
    await work()
    const { profile } = await cdp.send('Profiler.stop')
    await writeFile(prefix + '-' + name + '.cpuprofile', JSON.stringify(profile))
  }
  await page.evaluate(async () => {
    window.scenes = await import('/src/probeScenes.ts')
    const proto = WebGL2RenderingContext.prototype,
      get = proto.getParameter
    proto.getParameter = function (id) {
      return id === this.RENDERER ? 'Census' : get.call(this, id)
    }
  })
  await profile('start', () => load(plates.town.save, grades[0]))
  await page.evaluate(count)
  const countViews = await page.evaluate(() => {
    const s = game.state
    const village = scenes.village(s)
    world.pace.fixed = true
    const city = scenes.city(s, world)
    const battle = scenes.attack(city)
    window.states = [village, city, battle, scenes.winter(battle)]
    window.snapshot = i => states[scenes.views[i].name === 'Tiefschnee' ? 3 : i === 0 ? 0 : i < 5 ? 1 : 2]
    return scenes.views.length
  })
  const results = []
  for (const q of grades) {
    for (let i = 0; i < countViews; i++) {
      const row = await page.evaluate(
        async ({ q, i }) => {
          const s = snapshot(i)
          const start = performance.now()
          if (i === 0 && q !== game.settings.quality) {
            game.settings.quality = q
            world.setQuality(look(q), s)
          } else if (i === 0 || i === 1 || i === 5) world.refresh(s)
          if (i === 0 && q !== 'low') await world.people.humans.load()
          scenes.prepare(world, i)
          const setup = performance.now() - start
          const first = measure(s, i, 0)
          const warm = measure(s, i, 1 / 60)
          return { q, scene: scenes.views[i].name, setup, first, warm }
        },
        { q, i }
      )
      await profile(q + '-' + i, async () => {
        row.cpuMs = await page.evaluate(({ i, frames }) => cpu(snapshot(i), i, frames), {
          i,
          frames,
        })
      })
      if (i === countViews - 1 && process.env.EVENTS === '1') {
        row.eventsMs = await page.evaluate(() => {
          // The context belongs to a fresh, disposable Chromium profile.
          const town = states[2].towns[0]
          const measure = work => {
            const start = performance.now()
            work()
            return performance.now() - start
          }
          const save = measure(() => localStorage.setItem('test-save', game.pack()))
          const house = town.buildings.pop()
          world.refresh(states[2])
          town.buildings.push(house)
          const build = measure(() => world.refresh(states[2]))
          const next = { ...states[2], tick: states[2].tick + Math.ceil(world.landscape.march.year / 4) }
          const season = measure(() => world.refresh(next))
          return { save, build, season }
        })
      }
      results.push(row)
      await writeFile(prefix + '.json', JSON.stringify(results, null, 2))
      console.log(
        q,
        row.scene,
        Math.round(row.setup),
        row.first.calls,
        row.first.triangles,
        row.warm.triangles,
        row.cpuMs.frame.toFixed(2)
      )
    }
  }
})
