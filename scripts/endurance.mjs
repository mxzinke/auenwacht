// Real Vite app, real Rust/WASM commands, isolated Chromium storage.
// Usage and interpretation of the counters in docs/LEISTUNG.md.
import { chromium } from 'playwright'
import { createServer } from 'vite'
import { existsSync } from 'node:fs'
import { dirname } from 'node:path'
import { readFile, writeFile, mkdir } from 'node:fs/promises'
import assert from 'node:assert/strict'

const mode = process.argv[2] || 'years'
const modes = ['years', 'old', 'input', 'context', 'reload', 'wear', 'dense', 'pace']
if (!modes.includes(mode)) throw Error(modes.join(' | '))
const read = name => readFile(name + '.auen', 'utf8')
const initial =
  mode === 'old'
    ? 'docs/chroniken/Die-fuenf-Siegel'
    : mode === 'years' || mode === 'pace'
      ? 'docs/chroniken/Die-letzte-Saat'
      : 'tests/chroniken/Linde'
const save = await read(process.env.SAVE || initial)
const rows = [],
  errors = []
const out = process.argv[3] || '.local/endurance-' + mode + '.json'
await mkdir(dirname(out), { recursive: true })
const record = completed => writeFile(out, JSON.stringify({ mode, completed, rows, errors }, null, 2))
const report = async row => {
  console.log(JSON.stringify(row))
  rows.push(row)
  await record(false)
}
const server = await createServer({
  server: { host: '127.0.0.1', port: 5328, strictPort: false, hmr: false },
  logLevel: 'error',
})
await server.listen()
let browser
try {
  browser = await chromium.launch({
    executablePath: process.env.CHROMIUM || (existsSync('/usr/bin/chromium') ? '/usr/bin/chromium' : undefined),
    args: [
      '--enable-unsafe-swiftshader',
      '--use-angle=swiftshader',
      '--ignore-gpu-blocklist',
      '--disable-gpu-compositing',
      '--enable-precise-memory-info',
    ],
  })
  const page = await browser.newPage({
    viewport:
      mode === 'dense'
        ? { width: 900, height: 600 }
        : { width: mode === 'context' ? 640 : 1280, height: mode === 'context' ? 360 : 800 },
  })
  const client = await page.context().newCDPSession(page)
  const browserSession = await browser.newBrowserCDPSession()
  page.setDefaultTimeout(150000)
  page.on('pageerror', e => {
    errors.push(e.stack || e.message)
    console.error(e)
  })
  page.on('console', m => {
    if (m.type() === 'error') console.error(m.text().slice(0, 320))
  })
  page.on('crash', () => errors.push('Chromium crash'))
  await page.addInitScript(
    ({ save, quality, raster }) => {
      if (!localStorage.getItem('auenwacht.auto.1')) localStorage.setItem('auenwacht.auto.1', save)
      localStorage.setItem(
        'auenwacht.settings.1',
        JSON.stringify({ auto: false, quality, sound: false, music: false, mix: { voices: 0 } })
      )
      const p = WebGL2RenderingContext.prototype,
        get = p.getParameter
      p.getParameter = function (id) {
        return id === this.RENDERER ? 'Endurance' : get.call(this, id)
      }
      if (!raster)
        for (const key of [
          'clear',
          'blitFramebuffer',
          'drawArrays',
          'drawElements',
          'drawArraysInstanced',
          'drawElementsInstanced',
        ])
          p[key] = () => {}
      // A missing deleteBuffer alone does not prove a leak. Count surviving
      // WebGL wrappers after GC separately from explicit creates minus deletes.
      const counts = (window.counts = { buffers: 0, textures: 0, programs: 0, frames: 0 })
      const handles = {}
      window.reachable = () => Object.fromEntries(Object.entries(handles).map(([k, read]) => [k, read()]))
      for (const [what, key] of [
        ['Buffer', 'buffers'],
        ['Texture', 'textures'],
        ['Program', 'programs'],
        ['Framebuffer', 'frames'],
      ]) {
        const create = p['create' + what],
          destroy = p['delete' + what],
          live = new WeakSet()
        let refs = []
        handles[key] = () => {
          refs = refs.filter(ref => live.has(ref.deref()))
          return refs.length
        }
        p['create' + what] = function (...args) {
          const result = create.apply(this, args)
          if (result) {
            counts[key]++
            live.add(result)
            refs.push(new WeakRef(result))
          }
          return result
        }
        p['delete' + what] = function (object) {
          if (live.delete(object)) counts[key]--
          return destroy.call(this, object)
        }
      }
      window.tasks = { max: 0, n: 0 }
      new PerformanceObserver(list => {
        for (const t of list.getEntries()) {
          tasks.max = Math.max(tasks.max, t.duration)
          tasks.n++
        }
      }).observe({ type: 'longtask' })
      window.events = { rain: 0, fire: 0, raid: 0, dialogs: 0, seasons: [], hidden: 0 }
      document.addEventListener('visibilitychange', () => {
        if (document.hidden) events.hidden++
      })
    },
    { save, quality: process.env.Q || 'low', raster: process.env.RASTER === '1' }
  )
  const used = async session => {
    await session('HeapProfiler.collectGarbage')
    const m = await session('Runtime.getHeapUsage')
    return { heap: Math.round(m.usedSize / 1024), backing: Math.round(m.backingStorageSize / 1024) }
  }
  // Workers have their own V8 isolates. Query the worker target directly.
  async function workerUsage() {
    const { targetInfos } = await browserSession.send('Target.getTargets')
    const targets = targetInfos.filter(t => t.type === 'worker' && t.url.includes('groundskeeper'))
    assert.equal(targets.length, 1, 'Landschaftsworker')
    const { sessionId } = await browserSession.send('Target.attachToTarget', {
      targetId: targets[0].targetId,
      flatten: false,
    })
    let id = 0
    try {
      return await used(
        method =>
          new Promise((resolve, reject) => {
            const request = ++id
            const finish = (error, result) => {
              browserSession.off('Target.receivedMessageFromTarget', listener)
              clearTimeout(timer)
              if (error) reject(Error(JSON.stringify(error)))
              else resolve(result)
            }
            const listener = e => {
              if (e.sessionId !== sessionId) return
              const m = JSON.parse(e.message)
              if (m.id === request) finish(m.error, m.result)
            }
            const timer = setTimeout(() => finish('Worker timeout'), 30000)
            browserSession.on('Target.receivedMessageFromTarget', listener)
            browserSession
              .send('Target.sendMessageToTarget', { sessionId, message: JSON.stringify({ id: request, method }) })
              .catch(e => finish(e.message))
          })
      )
    } finally {
      await browserSession.send('Target.detachFromTarget', { sessionId })
    }
  }
  const settle = async () => {
    await page.waitForFunction(() => !game.busy && !world.planting && !world.waiting)
    await page.evaluate(() => new Promise(r => requestAnimationFrame(() => requestAnimationFrame(() => r()))))
    assert.equal(errors.length, 0, errors[0])
  }
  const sample = async (label, extra = {}) => {
    await settle()
    const main = await used(method => client.send(method))
    const worker = await workerUsage()
    const dom = await client.send('Memory.getDOMCounters')
    const stats = await page.evaluate(() => {
      const { info } = world.renderer
      const row = {
        tick: game.state.tick,
        walls: game.town.walls.length,
        // Resident renderer objects include models first seen on this trip.
        // Compare with the live scene and actor inventory after each circuit.
        models: world.models.size,
        actors: world.people.group.children.length,
        troops: game.state.squads.length,
        retired: window.previousWorlds.filter(w => w.deref()).length,
        ...info.memory,
        programs: info.programs.length,
        gl: counts,
        reachable: reachable(),
        nodes: document.querySelectorAll('*').length,
        events,
        tasks,
      }
      window.tasks = { max: 0, n: 0 }
      if (!world.gardener || world.pass.software || world.renderer.getContext().isContextLost())
        throw Error('Grafikpfad')
      return row
    })
    await report({ label, main, worker, dom, ...stats, ...extra })
  }
  const profile = process.env.PROFILE === '1'
  if (profile) {
    await client.send('Profiler.enable')
    await client.send('Profiler.start')
    await page.addInitScript(() => {
      window.startup = { gl: {}, long: [], progress: [] }
      new PerformanceObserver(list => {
        for (const t of list.getEntries()) startup.long.push([Math.round(t.startTime), Math.round(t.duration)])
      }).observe({ type: 'longtask' })
      const gl = WebGL2RenderingContext.prototype
      for (const name of [
        'compileShader',
        'linkProgram',
        'getProgramParameter',
        'getShaderParameter',
        'getUniformLocation',
        'texImage2D',
        'texSubImage2D',
        'bufferData',
        'bufferSubData',
        'generateMipmap',
        'texStorage2D',
      ]) {
        const original = gl[name]
        gl[name] = function (...args) {
          const start = performance.now()
          const value = original.apply(this, args)
          const item = (startup.gl[name] ??= { n: 0, ms: 0, max: 0 })
          const time = performance.now() - start
          item.n++
          item.ms += time
          item.max = Math.max(item.max, time)
          return value
        }
      }
      addEventListener('DOMContentLoaded', () => {
        new MutationObserver(() =>
          startup.progress.push([Math.round(performance.now()), document.querySelector('#loading').textContent])
        ).observe(document.querySelector('#loading'), { childList: true })
      })
    })
  }
  async function stopProfile(stage) {
    if (!profile) return
    const sample = await client.send('Profiler.stop')
    await writeFile(out + '.' + stage + '.cpuprofile', JSON.stringify(sample.profile))
    const timings = await page.evaluate(() => {
      const previous = window.startup
      previous.end = performance.now()
      previous.parallel = !!world.renderer.getContext().getExtension('KHR_parallel_shader_compile')
      window.startup = { gl: {}, long: [], progress: [] }
      return previous
    })
    await writeFile(out + '.' + stage + '.json', JSON.stringify(timings, null, 2))
  }
  await page.goto(server.resolvedUrls.local[0])
  await page.waitForFunction(() => window.game && !game.busy)
  await page.evaluate(async tick => {
    if (!game.hasChronicle || game.state.tick !== tick) throw Error('Falsche Chronik')
    await game.act('enter')
    game.paused = true
    game.hud.draw()
    window.previousWorlds = []
    const observe = () => {
      const r = game.state.realm
      if (world.climate.rain > 0.01 || ['rain', 'thunder'].includes(r.sky.kind)) events.rain++
      if (r.plots.blazes.length) events.fire++
      if (r.attack?.attackers.length || r.feuds.current?.attackers?.length) events.raid++
      const season = Math.floor((game.state.tick * 4) / game.catalog.march.year) % 4
      if (!events.seasons.includes(season)) events.seasons.push(season)
      const d = document.querySelector('#shade.visible #dialog')
      if (game.modal) {
        if (!d?.getClientRects().length || !d.textContent.trim()) throw Error('Unsichtbarer Dialog ' + game.modal)
        events.dialogs++
      }
    }
    const accept = game.accept.bind(game)
    game.accept = s => {
      accept(s)
      observe()
    }
    window.advance = async ticks => {
      const start = game.state.tick
      if (game.modal) game.dismiss()
      const s = await game.local.frame(ticks)
      game.accept(s)
      if (s.tick !== start + ticks) throw Error('Uhr steht bei ' + s.tick + ' ' + s.ending)
      if (game.modal) game.dismiss()
    }
    observe()
    window.tasks = { max: 0, n: 0 }
  }, JSON.parse(save).tick)
  await stopProfile('boot')
  if (profile) await client.send('Profiler.start')
  console.log('Start', mode)
  const year = await page.evaluate(() => game.catalog.march.year)
  async function advance(ticks) {
    await page.evaluate(async ticks => {
      while (ticks > 0) {
        const step = Math.min(400, ticks)
        await window.advance(step)
        ticks -= step
        // Revisit the same 24 camera positions and LODs each year.
        const t = ((game.state.tick % game.catalog.march.year) * 2 * Math.PI) / game.catalog.march.year
        Object.assign(world.goal, {
          x: -6 + 10 * Math.sin(t),
          z: -5 + 9 * Math.cos(t),
          yaw: t,
          distance: 32 + 18 * Math.cos(t * 2),
        })
        world.updateCamera(0, true)
        await new Promise(r => requestAnimationFrame(() => r()))
      }
    }, ticks)
  }
  async function load(raw) {
    await page.evaluate(async raw => {
      window.previousWorlds.push(new WeakRef(world))
      const previousGeneration = game.generation
      await game.changeChapter('realm', raw)
      if (game.generation !== previousGeneration + 1) throw Error('Kein Wechsel der Welt')
      game.paused = true
      game.hud.draw()
      if (game.state.tick !== JSON.parse(raw).tick) throw Error('Laden misslungen')
    }, raw)
  }
  if (mode === 'years') {
    await sample('Start')
    const years = Number(process.env.YEARS || 4)
    for (let i = 1; i <= years; i++) {
      await page.evaluate(async () => {
        if (game.modal) game.dismiss()
        if (!(await game.command({ type: 'ring', kind: 'timber', points: [] }))) throw Error('Mauerauftrag')
      })
      await advance(1200)
      await settle()
      const pick = await page.evaluate(() => {
        const walls = game.town.walls.filter(w => w.kind !== 'gate')
        for (const w of walls) {
          const x = (w.a[0] + w.b[0]) / 2,
            z = (w.a[1] + w.b[1]) / 2
          Object.assign(world.goal, { x, z, distance: 11, tilt: 1, yaw: 0.2 })
          world.updateCamera(0, true)
          const [u, v] = world.screen([x, z], 1, world.landscape.y(x, z))
          if (world.pick(u, v)?.id === w.id && document.elementFromPoint(u, v) === world.canvas)
            return { u, v, id: w.id, built: game.town.walls.length }
        }
        throw Error('Mauer fehlt, Stücke ' + walls.length)
      })
      await page.mouse.click(pick.u, pick.v)
      await page.evaluate(async id => {
        if (game.selected?.type !== 'wall' || game.selected.id !== id)
          throw Error('Klick ' + id + ' / ' + JSON.stringify(game.selected))
        if (game.town.survey?.stakes.length) await game.command({ type: 'halt' })
        if (!(await game.command({ type: 'raze', id })) || game.town.walls.some(w => w.id === id))
          throw Error('Abriss')
        // Cliffs and water can split a ring into disconnected sections.
        while (game.town.walls.length) {
          const count = game.town.walls.length
          if (!(await game.command({ type: 'raze', id: game.town.walls[0].id })) || game.town.walls.length >= count)
            throw Error('Restmauer')
        }
      }, pick.id)
      await settle()
      await page.evaluate(id => {
        if (world.pickables.some(m => m.userData.hit?.type === 'wall' && m.userData.hit.id === id))
          throw Error('Alte Auswahlbox')
      }, pick.id)
      await advance(year - 1200)
      await sample('Jahr ' + i, { built: pick.built, clicked: pick.id })
    }
    if (!process.env.SAVE && years >= 4) {
      const e = rows.at(-1).events
      assert.ok(e.rain && e.fire && e.raid && e.seasons.length === 4, 'Wetter, Brand, Angriff oder Jahreszeit fehlt')
    }
  } else if (mode === 'wear') {
    await page.evaluate(() => {
      // Render-only fixture. Keep a gate in the middle of the affected 13 lengths.
      const town = game.town,
        c = town.buildings[0].at
      const pt = i => [
        c[0] + 20 * Math.sin(((i % 60) * Math.PI) / 30),
        c[1] + 20 * Math.cos(((i % 60) * Math.PI) / 30),
      ]
      town.walls = Array.from({ length: 60 }, (_, i) => ({
        id: 9000 + i,
        kind: i === 30 ? 'gate' : 'stone',
        a: pt(i),
        b: pt(i + 1),
        hp: i === 30 ? 110 : 170,
        open: false,
        iron: false,
        cauldron: false,
        quiet_after: 0,
      }))
      world.refresh(game.state, true)
    })
    await settle()
    const fallback = process.env.FALLBACK === '1'
    await page.evaluate(fallback => {
      if (fallback) world.stopGardener()
      const accept = world.receive.bind(world)
      world.receive = (packet, changes) => {
        if ('ground' in packet) throw Error('Treffer hat die Landschaft verändert')
        const start = performance.now()
        accept(packet, changes)
        window.swapped = performance.now() - start
      }
    }, fallback)
    for (const fraction of [0.55, 0.22, 1]) {
      const posted = await page.evaluate(f => {
        for (const [i, w] of game.town.walls.entries())
          if (Math.abs(i - 30) <= 6) w.hp = Math.round((i === 30 ? 110 : 170) * f)
        window.previousKey = world.rampartKey
        window.swapped = null
        const start = performance.now()
        world.refresh(game.state, true)
        const elapsed = performance.now() - start
        if (!world.planting || world.rampartKey !== previousKey) throw Error('Mauer zu früh ersetzt')
        return elapsed
      }, fraction)
      await settle()
      const done = await page.evaluate(fallback => {
        if (Boolean(world.gardener) === fallback || world.rampartKey === previousKey || swapped === null)
          throw Error('Mauer nicht ersetzt')
        const boxes = world.pickables.filter(m => m.userData.hit?.type === 'wall')
        if (new Set(boxes.map(m => m.userData.hit.id)).size !== 60) throw Error('Mauerstücke fehlen')
        return { swapped, craft: world.detail.craft, fallback }
      }, fallback)
      await report({ fraction, posted, ...done })
    }
  } else if (mode === 'old') {
    await advance(year)
    await sample('Die fünf Siegel')
    await load(await read('docs/chroniken/Die-letzte-Saat'))
    await advance(year)
    await sample('Die letzte Saat')
    assert.equal(rows.at(-1).retired, 0)
  } else if (mode === 'reload') {
    // Let observers see the outgoing world before replacing it. The next
    // chapter may sit paused indefinitely before accepting a new frame.
    await advance(1)
    await sample('Start')
    for (let i = 1; i <= Number(process.env.LOADS || 20); i++) {
      await load(save)
      await sample('Laden ' + i)
      assert.equal(rows.at(-1).retired, 0, 'Alte Welt noch erreichbar')
      await advance(1)
    }
  } else if (mode === 'context') {
    async function picture(stage) {
      if (process.env.RASTER !== '1') return
      const png = await page.evaluate(
        () =>
          new Promise((resolve, reject) => {
            const draw = world.render
            world.render = function (...args) {
              world.render = draw
              draw.apply(this, args)
              const gl = this.renderer.getContext()
              const pixels = new Uint8Array(64 * 64 * 4)
              gl.readPixels(
                (gl.drawingBufferWidth - 64) >> 1,
                (gl.drawingBufferHeight - 64) >> 1,
                64,
                64,
                gl.RGBA,
                gl.UNSIGNED_BYTE,
                pixels
              )
              const green = pixels.filter((_, i) => i % 4 === 1)
              if (Math.max(...green) - Math.min(...green) < 8) return reject(Error('Leeres Bild'))
              resolve(this.canvas.toDataURL().split(',')[1])
            }
            game.stillLife = ''
          })
      )
      await writeFile(out + '.' + stage + '.png', Buffer.from(png, 'base64'))
    }
    // The injected save already exists. Move beyond its tick so a missing
    // checkpoint cannot pass just by reading our input file back.
    await page.evaluate(() => window.advance(25))
    await settle()
    await picture('before')
    const tick = await page.evaluate(() => {
      const ext = world.renderer.getContext().getExtension('WEBGL_lose_context')
      if (!ext) throw Error('WEBGL_lose_context fehlt')
      window.loss = ext
      loss.loseContext()
      return game.state.tick
    })
    await page.waitForFunction(() => game.graphicsLost && !document.querySelector('#splash').hidden)
    await page.evaluate(tick => {
      if (JSON.parse(localStorage.getItem('auenwacht.auto.1')).tick !== tick) throw Error('Sicherung fehlt')
    }, tick)
    if (process.env.RELOAD === '1') {
      await page.waitForFunction(() => !window.loss && window.game && !game.busy)
      await page.evaluate(async tick => {
        if (!game.hasChronicle || game.state.tick !== tick) throw Error('Stand nach Neustart fehlt')
        await game.act('enter')
        game.paused = true
        game.accept(await game.local.frame(10))
      }, tick)
    } else {
      await page.evaluate(() => loss.restoreContext())
      await settle()
      await page.evaluate(async tick => {
        if (!window.loss || game.state.tick !== tick || !document.querySelector('#splash').hidden)
          throw Error('Kontext nicht wiederhergestellt')
        await advance(10)
      }, tick)
    }
    await settle()
    // The first frames let go of handles from the lost context. That does
    // nothing but raise the error flag. Anything after them is a real fault.
    await page.evaluate(() => {
      const gl = world.renderer.getContext()
      while (gl.getError() && !gl.isContextLost());
      game.stillLife = ''
    })
    await settle()
    await picture('after')
    await report(
      await page.evaluate(() => ({
        tick: game.state.tick,
        gl: world.renderer.getContext().getError(),
        calls: world.renderer.info.render.calls,
        programs: world.renderer.info.programs.length,
      }))
    )
    assert.equal(rows.at(-1).tick, tick + 10)
    assert.equal(rows.at(-1).gl, 0)
    assert.ok(rows.at(-1).calls > 0)
  } else if (mode === 'pace') {
    // Advance only the setup. The actual season boundary, save and frames
    // use the ordinary timer. Exclude Three's entire renderer traversal.
    for (const speed of [1, 4]) {
      const until = await page.evaluate(step => step - 1 - (game.state.tick % step), year / 4)
      await advance(until)
      await settle()
      const result = await page.evaluate(async speed => {
        const measurements = {},
          undo = []
        let render = 0
        function watch(obj, key) {
          const original = obj[key]
          obj[key] = function (...args) {
            const start = performance.now(),
              prior = render
            try {
              return original.apply(this, args)
            } finally {
              const dt = performance.now() - start
              if (key === 'render') render += dt
              else (measurements[key] ??= []).push(Math.max(0, dt - (render - prior)))
            }
          }
          undo.push(() => (obj[key] = original))
        }
        watch(world.renderer, 'render')
        for (const key of ['draw', 'autosave', 'accept']) watch(game, key)
        watch(game.local, 'frame')
        watch(world, 'receive')
        const start = game.state.tick
        await game.act('speed:' + speed)
        game.scheduleSave()
        const now = performance.now()
        while (
          (measurements.draw?.length ?? 0) < 60 ||
          !measurements.autosave?.length ||
          game.state.tick <= start ||
          world.planting ||
          world.waiting
        ) {
          if (game.modal) game.dismiss()
          if (performance.now() - now > 60000) throw Error('Uhr oder Veröffentlichung steht')
          await new Promise(requestAnimationFrame)
        }
        game.paused = true
        for (const restore of undo) restore()
        const values = {}
        for (const [key, a] of Object.entries(measurements)) {
          a.sort((x, y) => x - y)
          values[key] = { n: a.length, p95: a[Math.ceil(0.95 * a.length) - 1], max: a.at(-1) }
        }
        return {
          speed,
          start,
          end: game.state.tick,
          values,
          saved: JSON.parse(localStorage.getItem('auenwacht.auto.1')).tick,
        }
      }, speed)
      assert.ok(result.saved >= result.start)
      await report(result)
    }
  } else if (mode === 'dense') {
    for (const seed of [941, 1789, 28117]) {
      await page.evaluate(async seed => {
        if (game.modal) game.dismiss()
        game.paused = true
        if (!(await game.command({ type: 'ring', kind: 'timber', points: [] }))) throw Error('Mauerauftrag')
        for (let i = 0; i < 3; i++) await advance(400)
        if (game.town.survey?.stakes.length) await game.command({ type: 'halt' })
        const id = game.town.walls.find(w => w.kind !== 'gate')?.id
        if (!id) throw Error('Mauer fehlt')
        await game.act('raze:' + id)
        if (game.town.walls.some(w => w.id === id)) throw Error('Abriss')
        if (seed === 941) {
          await game.act('quality:normal')
          await game.act('quality:low')
        }
        let state = seed
        const random = () => (state = (Math.imul(state, 1664525) + 1013904223) >>> 0) / 4294967296
        const choose = list => list[Math.floor(random() * list.length)]
        window.actions = { click: 0, key: 0, wheel: 0, pace: 0, dialog: 0 }
        window.batch = async () => {
          for (let n = 0; n < 19; n++) {
            const r = random()
            if (game.modal) {
              const d = document.querySelector('#shade.visible #dialog')
              if (!d?.getClientRects().length || !d.textContent.trim()) throw Error('Dialog fehlt')
              actions.dialog++
            }
            if (r < 0.21) {
              const buttons = [
                ...document.querySelectorAll((game.modal ? '#dialog' : '#hud') + ' button[data-do]:enabled'),
              ].filter(
                b =>
                  /^(door:|shelf:|panel:|dialog:(menu|map|help|view|about|journal|post)$|dismiss$|pause$|date$|stores$|focus:|almanac$|leaf:|close$|back$)/.test(
                    b.dataset.do
                  ) && b.getClientRects().length
              )
              if (buttons.length) {
                choose(buttons).click()
                actions.click++
                continue
              }
            }
            if (!game.modal && r > 0.47) {
              if (r > 0.95) {
                await game.act('pace')
                actions.pace++
              } else {
                world.canvas.dispatchEvent(
                  new WheelEvent('wheel', {
                    clientX: 440,
                    clientY: 270,
                    deltaY: r > 0.71 ? 70 : -70,
                    bubbles: true,
                    cancelable: true,
                  })
                )
                actions.wheel++
              }
            } else {
              const code = game.modal
                ? 'Escape'
                : choose([
                    'KeyB',
                    'F1',
                    'KeyM',
                    'KeyN',
                    'Home',
                    'Minus',
                    'Equal',
                    'Space',
                    'KeyL',
                    'PageDown',
                    'KeyG',
                    'PageUp',
                  ])
              for (const type of ['keydown', 'keyup'])
                window.dispatchEvent(new KeyboardEvent(type, { code, key: code, bubbles: true, cancelable: true }))
              actions.key++
            }
          }
          if (!game.running && !game.paused && !game.modal) throw Error('Uhr ohne Pause oder Dialog')
          if (game.modal) game.dismiss()
          game.paused = false
          const start = performance.now(),
            tick = game.state.tick
          while (game.running && game.state.tick === tick) {
            if (performance.now() - start > 15000) throw Error('Uhr steht bei ' + tick)
            await new Promise(requestAnimationFrame)
          }
          return { x: 270 + random() * 260, y: 180 + random() * 145 }
        }
        game.paused = false
        game.hud.draw()
      }, seed)
      for (let i = 0; i < 36; i++) {
        const { x, y } = await page.evaluate(() => window.batch())
        await page.mouse.click(x, y)
        assert.deepEqual(errors, [])
      }
      const result = await page.evaluate(async () => {
        if (game.modal) game.dismiss()
        game.paused = true
        await game.act('save')
        const tick = game.state.tick,
          gen = game.generation
        if (JSON.parse(localStorage.getItem('auenwacht.game.1')).tick !== tick) throw Error('Speichern')
        await game.act('load:0')
        game.paused = true
        if (game.generation !== gen + 1 || tick !== game.state.tick) throw Error('Laden')
        return { counts: actions, tick, loaded: true }
      })
      await report({ seed, mouse: 36, ...result })
      if (seed !== 28117) await load(save)
    }
  } else if (mode === 'input') {
    await randomInput(page, client, report, errors)
  }
  await stopProfile(mode)
  assert.deepEqual(errors, [])
  await record(true)
} catch (error) {
  errors.push(error.stack || String(error))
  await record(false)
  throw error
} finally {
  await browser?.close()
  await server.close()
}

async function randomInput(page, client, report, errors) {
  const initialSeed = Number(process.env.SEED || 941)
  let seed = initialSeed
  const random = () => (seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0) / 4294967296
  const choose = a => a[Math.floor(random() * a.length)]
  const start = await page.evaluate(() => {
    game.paused = false
    game.hud.draw()
    // Keep the real game pump and pause logic. Accelerate only time steps,
    // never commands or UI events.
    // Only feed extra elapsed ticks when the game clock should be running.
    const frame = game.local.frame.bind(game.local)
    game.local.frame = (ticks, cmd) => frame(ticks === 100 && !cmd ? 400 : ticks, cmd)
    window.fast = setInterval(() => {
      if (game.running) game.fractional = Math.max(100, game.fractional)
    }, 20)
    return game.state.tick
  })
  const { hz, year } = await page.evaluate(() => ({ hz: game.catalog.hz, year: game.catalog.march.year }))
  const ticks = Number(process.env.GAME_SECONDS || 7200) * hz
  let last = start,
    since = Date.now(),
    next = start + year
  const count = { hud: 0, canvas: 0, dialog: 0, keys: 0, wheel: 0, resize: 0, hide: 0 }
  for (let i = 0; ; i++) {
    assert.equal(errors.length, 0, errors[0])
    const state = await page.evaluate(() => {
      const shown = node =>
        node && node.getClientRects().length && node.checkVisibility({ checkOpacity: true, checkVisibilityCSS: true })
      const dialog = document.querySelector('#shade.visible #dialog')
      if (game.modal && (!dialog?.textContent.trim() || !dialog.getClientRects().length))
        throw Error('Unsichtbar ' + game.modal)
      if (game.paused && !game.modal && ![...document.querySelectorAll('[data-do="pause"]')].some(shown))
        throw Error('Pause unsichtbar')
      const buttons = [...document.querySelectorAll(game.modal ? '#dialog button[data-do]' : '#hud button[data-do]')]
        .filter(
          b =>
            !b.disabled &&
            shown(b) &&
            /^(door:|shelf:|panel:|dialog:(menu|map|help|view|about|journal|post)$|dismiss$|pause$|date$|stores$|focus:|almanac$|leaf:|close$|back$)/.test(
              b.dataset.do
            )
        )
        .map(b => {
          const r = b.getBoundingClientRect(),
            x = r.x + r.width / 2,
            y = r.y + r.height / 2
          return b.contains(document.elementFromPoint(x, y)) ? [x, y] : null
        })
        .filter(Boolean)
      return {
        buttons,
        tick: game.state.tick,
        paused: game.paused,
        dialog: game.modal,
        running: game.running,
        hidden: document.hidden,
        events,
      }
    })
    if (state.tick !== last) {
      last = state.tick
      since = Date.now()
    }
    if (!state.running && !state.paused && !state.dialog)
      throw Error('Uhr ohne Pause oder Dialog ' + JSON.stringify(state))
    if (Date.now() - since > 15000) throw Error('Stillstand ' + JSON.stringify(state))
    if (last >= next || last - start >= ticks) {
      await report({
        tick: last,
        seconds: (last - start) / hz,
        initialSeed,
        seed,
        count: { ...count },
        events: state.events,
      })
      next = last + year
    }
    if (last - start >= ticks) {
      if (ticks >= 7200 * hz) assert.ok(Object.values(count).every(n => n > 0) && state.events.hidden)
      break
    }
    if (state.paused && !state.dialog) {
      await page.keyboard.press('Space')
      count.keys++
      continue
    }
    if (state.dialog) {
      if (state.buttons.length && (!count.dialog || random() < 0.6)) {
        await page.mouse.click(...choose(state.buttons))
        count.dialog++
      } else {
        await page.keyboard.press('Escape')
        count.keys++
      }
      continue
    }
    const action = random()
    if (i === 0) {
      await page.keyboard.press('Escape')
      count.keys++
      // Allow the menu transition to finish before looking for valid hits.
      const close = page.locator('#shade.visible #dialog button[data-do="dismiss"]').first()
      if (await close.count()) {
        await close.click()
        count.dialog++
      }
    } else if (i === 2 || (!count.hide && i > 8) || i % 101 === 100) {
      await client.send('Page.setWebLifecycleState', { state: 'frozen' })
      await client.send('Page.setWebLifecycleState', { state: 'active' })
      await page.bringToFront()
      // Headless Chromium can freeze the target without changing visibility.
      // In that case explicitly exercise the visibility and save handlers too.
      await page.evaluate(async before => {
        if (events.hidden > before) return
        Object.defineProperties(document, {
          hidden: { value: true, configurable: true },
          visibilityState: { value: 'hidden', configurable: true },
        })
        document.dispatchEvent(new Event('visibilitychange'))
        const tick = game.state.tick
        await new Promise(resolve => setTimeout(resolve, 125))
        if (game.state.tick !== tick || JSON.parse(localStorage.getItem('auenwacht.auto.1')).tick !== tick)
          throw Error('Uhr oder Sicherung im Hintergrund')
        delete document.hidden
        delete document.visibilityState
        document.dispatchEvent(new Event('visibilitychange'))
      }, state.events.hidden)
      count.hide++
    } else if (action < 0.08) {
      await page.setViewportSize(
        choose([
          { width: 1280, height: 800 },
          { width: 1024, height: 768 },
          { width: 1366, height: 768 },
        ])
      )
      count.resize++
    } else if (action < 0.28) {
      await page.keyboard.press(
        choose(['Escape', 'Space', 'KeyM', 'KeyB', 'KeyN', 'KeyL', 'ArrowLeft', 'KeyG', 'KeyQ'])
      )
      count.keys++
    } else if (action < 0.43) {
      await page.mouse.move(510, 410)
      await page.mouse.wheel(0, choose([-100, 100, 200]))
      count.wheel++
    } else if (state.buttons.length && action < 0.75) {
      await page.mouse.click(...choose(state.buttons))
      count.hud++
    } else {
      const { width, height } = page.viewportSize()
      await page.mouse.click(width * (0.35 + 0.4 * random()), height * (0.25 + 0.43 * random()))
      count.canvas++
    }
  }
  await page.evaluate(() => {
    clearInterval(window.fast)
    game.paused = true
  })
}
