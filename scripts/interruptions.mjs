import { studio, plates } from './studio.mjs'
import { writeFile } from 'node:fs/promises'

// Trigger edits between real animation callbacks. Suppress rasterization,
// retaining program selection, GL uploads and Three's CPU submission costs.
await studio(1920, 1080, async (page, load) => {
  page.on('console', m => {
    if (m.type() !== 'error') console.log(m.text().slice(0, 800))
  })
  await page.evaluate(async () => {
    window.scenes = await import('/src/probeScenes.ts')
    const proto = WebGL2RenderingContext.prototype,
      get = proto.getParameter
    proto.getParameter = function (id) {
      return id === this.RENDERER ? 'Census' : get.call(this, id)
    }
    for (const name of [
      'clear',
      'blitFramebuffer',
      'drawArrays',
      'drawElements',
      'drawArraysInstanced',
      'drawElementsInstanced',
    ])
      proto[name] = () => {}
  })
  await load(plates.town.save, process.env.Q || 'normal')
  const rows = await page.evaluate(async sync => {
    const city = scenes.city(game.state, world)
    const house = city.towns[0].buildings.pop()
    const unit = city.squads[0]
    city.squads = []
    const attack = scenes.attack({ ...city, squads: [unit] })
    world.refresh(city)
    world.pace.fixed = true
    scenes.prepare(world, 1)
    const now = () => performance.now()
    const frame = () => new Promise(resolve => requestAnimationFrame(resolve))
    const rows = []
    if (!sync) {
      const start = now()
      await world.prepare(city, game.catalog)
      if (!world.gardener) throw Error('Kein Worker')
      console.log('Vorbereitung', now() - start)
    }
    let time = 0
    const render = () => {
      const start = now()
      world.actors(city, city.tick + time * 10, 1 / 60)
      world.render(7 + time, 1 / 60, 0, null, false, 0.45)
      time += 1 / 60
      return now() - start
    }
    let active
    const parts = {}
    function watch(obj, key) {
      const method = obj[key]
      if (!method) return
      obj[key] = function (...args) {
        const start = now()
        const result = method.apply(this, args)
        if (active) {
          const duration = now() - start
          parts[key] = (parts[key] || 0) + duration
          if (key === 'stage') parts.largestStage = Math.max(parts.largestStage || 0, duration)
          if (key === 'accept') {
            parts.groundBytes = args[0].rows.reduce((n, r) => n + r.pixels.byteLength, 0)
            parts.canopyBytes = args[0].canopy?.data.byteLength ?? 0
          }
        }
        return result
      }
    }
    for (const key of ['building', 'lindenTree', 'structure', 'plant', 'receive']) watch(world, key)
    for (const key of ['accept', 'terraces', 'lanterns', 'paint']) watch(world.landscape, key)
    watch(world.flora.catalogue[0].constructor.prototype, 'stage')
    const info = world.renderer.info
    for (let i = 0; i < 5; i++) {
      await frame()
      render()
    }
    async function event(name, work) {
      await frame()
      const programs = info.programs.length
      for (const k in parts) delete parts[k]
      active = true
      const start = now()
      work()
      const request = now() - start
      let frames = 0,
        slow = 0
      while (world.planting || world.waiting) {
        await frame()
        if (now() - start > 30000) throw Error('Worker timeout')
        if (world.planting) {
          slow = Math.max(slow, render())
          frames++
        }
      }
      const elapsed = now() - start
      const extra = {}
      const calls = []
      const gl = world.renderer.getContext()
      for (const [owner, key] of [
        [world.flora, 'range'],
        [world.patches, 'range'],
        [world.people, 'update'],
        [world.pass, 'render'],
        ...[
          'texSubImage2D',
          'texImage2D',
          'generateMipmap',
          'bufferData',
          'bufferSubData',
          'getProgramParameter',
        ].map(key => [gl, key]),
      ]) {
        const original = owner[key]
        owner[key] = function (...args) {
          const start = now()
          const value = original.apply(this, args)
          const section = owner === world.patches ? 'patches' : key
          extra[section] = (extra[section] || 0) + now() - start
          return value
        }
        calls.push(() => (owner[key] = original))
      }
      const next = render()
      for (const revert of calls) revert()
      for (const pr of info.programs.slice(programs)) console.log('New', pr.cacheKey.slice(0, 200))
      active = false
      if (gl.getError() !== gl.NO_ERROR || gl.isContextLost()) throw Error('WebGL-Fehler')
      if (!sync && !world.gardener) throw Error('Worker beendet')
      const row = {
        name,
        request,
        parts: { ...parts },
        elapsed,
        frames,
        slow,
        next,
        extra,
        programs: info.programs.length - programs,
      }
      console.log(JSON.stringify(row))
      rows.push(row)
    }
    const refresh = () => world.refresh(city, !sync)
    await event('Bau', () => {
      city.towns[0].buildings.push(house)
      refresh()
    })
    await event('Jahreszeit', () => {
      city.tick += Math.ceil(world.landscape.march.year / 4)
      refresh()
    })
    await event('Regen', () => {
      world.forecast = { cloud: 1, rain: 1, wet: 1 }
      refresh()
    })
    await event('Angriff', () => {
      city.squads = attack.squads
      refresh()
    })
    await event('Speichern', () => localStorage.setItem('test-save', game.pack()))
    if (!sync) {
      // Two pending revisions must leave exactly the newest snapshot on screen.
      const absent = structuredClone(city)
      absent.towns[0].buildings.pop()
      world.refresh(absent, true)
      world.refresh(city, true)
      const start = now()
      while (world.planting || world.waiting) {
        await frame()
        if (now() - start > 30000) throw Error('Worker timeout')
      }
      const n = city.towns[0].buildings.length - 1
      if (
        !world.people.roofs.has(n) ||
        world.landscape.season.value !== Math.floor((city.tick * 4) / world.landscape.march.year) % 4
      )
        throw Error('Veraltete Landschaft')
      console.log('Folgeaufträge geprüft')
    }
    return rows
  }, process.env.SYNC === '1')
  await writeFile(process.argv[2] || '.local/interruptions.json', JSON.stringify(rows, null, 2))
})
