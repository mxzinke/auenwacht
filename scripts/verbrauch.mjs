// Main-thread and process CPU of the running game per situation: playing,
// fast, panning, paused, dialog, idle, hidden tab and the start screen.
// Real Vite app and Rust/WASM. GL draw commands are intercepted, so the
// numbers describe JavaScript, DOM and WebGL submission, not rasterization.
// Usage: PORT=4273 node scripts/verbrauch.mjs [out.json]
// SAVE, Q, SECONDS, STATES, ALLOC=1 (allocation sampling, separate run).
import { chromium } from 'playwright'
import { createServer } from 'vite'
import { existsSync, readFileSync, readdirSync } from 'node:fs'
import { dirname } from 'node:path'
import { readFile, writeFile, mkdir } from 'node:fs/promises'

const out = process.argv[2] || '.local/verbrauch.json'
const seconds = +(process.env.SECONDS || 8)
const quality = process.env.Q || 'normal'
const states = (process.env.STATES || 'play,fast,pan,paused,dialog,idle,hidden,intro').split(',')
const alloc = process.env.ALLOC === '1'
const profile = process.env.PROFILE === '1'
const save = await readFile((process.env.SAVE || 'tests/chroniken/Voll') + '.auen', 'utf8')
await mkdir(dirname(out), { recursive: true })

const server = await createServer({
  server: { host: '127.0.0.1', port: +(process.env.PORT || 4273), strictPort: true, hmr: false },
  logLevel: 'error',
})
await server.listen()
const url = server.resolvedUrls.local[0]

// CPU ticks of the browser and all of its child processes (renderer, GPU, audio).
const hz = 100
function tree(root) {
  const children = new Map()
  for (const pid of readdirSync('/proc').filter(n => /^\d+$/.test(n))) {
    try {
      const stat = readFileSync(`/proc/${pid}/stat`, 'utf8')
      const parent = +stat.slice(stat.lastIndexOf(')') + 2).split(' ')[1]
      if (!children.has(parent)) children.set(parent, [])
      children.get(parent).push(+pid)
    } catch {}
  }
  const all = [root]
  for (let i = 0; i < all.length; i++) all.push(...(children.get(all[i]) ?? []))
  return all
}
function ticks(root) {
  let sum = 0
  for (const pid of tree(root).slice(1))
    try {
      const stat = readFileSync(`/proc/${pid}/stat`, 'utf8')
      const f = stat.slice(stat.lastIndexOf(')') + 2).split(' ')
      sum += +f[11] + +f[12]
    } catch {}
  return sum
}

const browser = await chromium.launch({
  executablePath: process.env.CHROMIUM || (existsSync('/usr/bin/chromium') ? '/usr/bin/chromium' : undefined),
  args: [
    '--enable-unsafe-swiftshader',
    '--use-angle=swiftshader',
    '--ignore-gpu-blocklist',
    '--disable-gpu-compositing',
  ],
})
// Chromium runs as a child of this Node process. Node itself (Vite) is left out.
const root = process.pid
const rows = []
const errors = []

async function open(withSave) {
  const context = await browser.newContext({ viewport: { width: 1280, height: 800 } })
  const page = await context.newPage()
  page.setDefaultTimeout(180000)
  page.on('pageerror', e => errors.push(e.stack || e.message))
  await page.addInitScript(
    ({ save, quality }) => {
      if (save && !localStorage.getItem('auenwacht.auto.1')) localStorage.setItem('auenwacht.auto.1', save)
      localStorage.setItem(
        'auenwacht.settings.1',
        JSON.stringify({ auto: false, quality, sound: false, music: false, mix: { voices: 0 } })
      )
      const p = WebGL2RenderingContext.prototype
      for (const key of [
        'clear',
        'blitFramebuffer',
        'drawArrays',
        'drawElements',
        'drawArraysInstanced',
        'drawElementsInstanced',
      ])
        p[key] = () => {}
      const m = (window.meter = { rafs: 0, mutations: 0 })
      const count = () => {
        m.rafs++
        requestAnimationFrame(count)
      }
      requestAnimationFrame(count)
      addEventListener('DOMContentLoaded', () =>
        new MutationObserver(list => (m.mutations += list.length)).observe(document.body, {
          subtree: true,
          childList: true,
          attributes: true,
          characterData: true,
        })
      )
    },
    { save: withSave ? save : null, quality }
  )
  const client = await context.newCDPSession(page)
  await client.send('Performance.enable')
  await page.goto(url)
  await page.waitForFunction(() => window.game && !game.busy && window.world && !world.planting && !world.waiting)
  // The skinned people and beasts arrive after the start. Their upload is
  // a one-off and does not belong to any of the measured situations.
  await page.waitForFunction(() =>
    [world.people.humans, world.people.fauna?.beasts].every(pack => !pack?.enabled || pack.ready)
  )
  await page.waitForTimeout(1000)
  // Hooks around the parts of a frame and a simulation step.
  await page.evaluate(() => {
    const m = window.meter
    const clock = (target, name, key) => {
      const original = target[name]
      if (typeof original !== 'function') return
      target[name] = function (...args) {
        const start = performance.now()
        try {
          return original.apply(this, args)
        } finally {
          const t = performance.now() - start
          m[key] = (m[key] ?? 0) + t
          m[key + 'N'] = (m[key + 'N'] ?? 0) + 1
          m[key + 'Max'] = Math.max(m[key + 'Max'] ?? 0, t)
        }
      }
    }
    clock(game, 'draw', 'draw')
    clock(world, 'render', 'world')
    clock(world, 'actors', 'actors')
    clock(world.renderer, 'render', 'three')
    clock(game.hud, 'draw', 'hud')
    clock(game.hud, 'paint', 'paint')
    clock(game, 'accept', 'accept')
    clock(world, 'refresh', 'refresh')
    clock(JSON, 'parse', 'parse')
    clock(JSON, 'stringify', 'stringify')
    const wasm = game.local?.wasm
    if (wasm) {
      clock(wasm, 'advance', 'advance')
      const snapshot = wasm.snapshot
      wasm.snapshot = function () {
        const start = performance.now()
        const s = snapshot.call(this)
        m.snapshot = (m.snapshot ?? 0) + performance.now() - start
        m.snapshotN = (m.snapshotN ?? 0) + 1
        m.snapshotBytes = s.length
        return s
      }
    }
    if (world.people?.update) clock(world.people, 'update', 'people')
    if (world.fauna?.update) clock(world.fauna, 'update', 'fauna')
    const s = game.state
    m.scene = {
      tick: s.tick,
      buildings: s.towns[0].buildings.filter(Boolean).length,
      squads: s.squads.length,
      actors: world.people?.group?.children.length,
    }
  })
  return { context, page, client }
}

async function measure(page, client, label, prepare) {
  await page.evaluate(prepare)
  await page.waitForTimeout(1500)
  if (alloc)
    await client.send('HeapProfiler.startSampling', {
      samplingInterval: 8192,
      includeObjectsCollectedByMinorGC: true,
      includeObjectsCollectedByMajorGC: true,
    })
  if (profile) {
    await client.send('Profiler.enable')
    await client.send('Profiler.setSamplingInterval', { interval: 250 })
    await client.send('Profiler.start')
  }
  const metrics = async () =>
    Object.fromEntries((await client.send('Performance.getMetrics')).metrics.map(x => [x.name, x.value]))
  const before = await metrics()
  const cpu0 = ticks(root)
  const t0 = Date.now()
  await page.evaluate(() => {
    const m = window.meter
    for (const k of Object.keys(m)) if (typeof m[k] === 'number') m[k] = 0
    m.startTick = game.state.tick
  })
  await page.waitForTimeout(seconds * 1000)
  const m = await page.evaluate(() => ({ ...window.meter, tick: game.state.tick }))
  const wall = (Date.now() - t0) / 1000
  const cpu = (ticks(root) - cpu0) / hz
  const after = await metrics()
  const d = k => (after[k] - before[k]) / wall
  let allocation
  if (alloc) {
    const { profile } = await client.send('HeapProfiler.stopSampling')
    const by = new Map()
    let total = 0
    const walk = n => {
      const key = `${n.callFrame.functionName || '(anon)'} ${n.callFrame.url.split('/').pop()}:${n.callFrame.lineNumber + 1}`
      by.set(key, (by.get(key) ?? 0) + n.selfSize)
      total += n.selfSize
      n.children.forEach(walk)
    }
    walk(profile.head)
    const frames = Math.max(1, m.worldN)
    allocation = {
      kBperSecond: Math.round(total / 1024 / wall),
      kBperFrame: +(total / 1024 / frames).toFixed(1),
      top: [...by]
        .sort((a, b) => b[1] - a[1])
        .slice(0, 14)
        .map(([k, v]) => [k, Math.round(v / 1024 / wall)]),
    }
  }
  let hot
  if (profile) {
    const { profile: p } = await client.send('Profiler.stop')
    await writeFile(out.replace(/\.json$/, '') + '.' + label + '.cpuprofile', JSON.stringify(p))
    const self = new Map(p.nodes.map(n => [n.id, 0]))
    const dts = p.timeDeltas
    p.samples.forEach((id, i) => self.set(id, self.get(id) + (dts[i + 1] ?? 0)))
    const by = new Map()
    for (const n of p.nodes) {
      const f = n.callFrame
      const key = `${f.functionName || '(anon)'} ${f.url.split('/').pop().split('?')[0]}:${f.lineNumber + 1}`
      by.set(key, (by.get(key) ?? 0) + self.get(n.id))
    }
    // Inclusive time per function, each function once per stack.
    const parent = new Map()
    for (const n of p.nodes) for (const c of n.children ?? []) parent.set(c, n.id)
    const node = new Map(p.nodes.map(n => [n.id, n]))
    const keyOf = n =>
      `${n.callFrame.functionName || '(anon)'} ${n.callFrame.url.split('/').pop().split('?')[0]}:${n.callFrame.lineNumber + 1}`
    const inclusive = new Map()
    p.samples.forEach((id, i) => {
      const seen = new Set()
      for (let at = id; at !== undefined; at = parent.get(at)) seen.add(keyOf(node.get(at)))
      for (const k of seen) inclusive.set(k, (inclusive.get(k) ?? 0) + (dts[i + 1] ?? 0))
    })
    const total = [...by.values()].reduce((a, b) => a + b, 0)
    var deep = [...inclusive]
      .filter(([k]) => /\.ts:|three/.test(k))
      .sort((a, b) => b[1] - a[1])
      .slice(0, 40)
      .map(([k, v]) => [k, +(v / 1000 / wall).toFixed(1)])
    hot = [...by]
      .sort((a, b) => b[1] - a[1])
      .slice(0, 25)
      .map(([k, v]) => [k, +((100 * v) / total).toFixed(1)])
  }
  const per = (k, n = k + 'N') => (m[n] ? +(m[k] / m[n]).toFixed(2) : 0)
  const row = {
    label,
    wall: +wall.toFixed(1),
    // Share of one core: all Chromium processes, and the renderer main thread.
    processCpu: +(cpu / wall).toFixed(3),
    mainTask: +d('TaskDuration').toFixed(3),
    script: +d('ScriptDuration').toFixed(3),
    layout: +(d('LayoutDuration') + d('RecalcStyleDuration')).toFixed(3),
    recalcPerFrame: +((after.RecalcStyleCount - before.RecalcStyleCount) / Math.max(1, m.worldN ?? 0)).toFixed(2),
    layoutPerFrame: +((after.LayoutCount - before.LayoutCount) / Math.max(1, m.worldN ?? 0)).toFixed(2),
    rafPerSecond: +(m.rafs / wall).toFixed(1),
    framesPerSecond: +((m.worldN ?? 0) / wall).toFixed(1),
    drawMs: per('draw', 'worldN'),
    drawMax: +(m.drawMax ?? 0).toFixed(1),
    threeMs: per('three', 'worldN'),
    peopleMs: per('people', 'worldN'),
    hudPerSecond: +((m.hudN ?? 0) / wall).toFixed(1),
    hudMs: per('hud'),
    paintMs: per('paint'),
    mutationsPerSecond: Math.round(m.mutations / wall),
    simPerSecond: +((m.snapshotN ?? 0) / wall).toFixed(1),
    advanceMs: per('advance'),
    snapshotMs: per('snapshot'),
    snapshotKB: +((m.snapshotBytes ?? 0) / 1024).toFixed(1),
    parseMsPerSecond: +((m.parse ?? 0) / wall).toFixed(2),
    stringifyMsPerSecond: +((m.stringify ?? 0) / wall).toFixed(2),
    acceptMs: per('accept'),
    refreshMs: per('refresh'),
    ticksPerSecond: +((m.tick - m.startTick) / wall).toFixed(1),
    heapMB: +(after.JSHeapUsedSize / 1048576).toFixed(1),
    scene: m.scene,
    allocation,
    hot,
    // ms per second of wall time, inclusive.
    deep: typeof deep === 'undefined' ? undefined : deep,
  }
  console.log(JSON.stringify(row))
  rows.push(row)
  await writeFile(out, JSON.stringify({ quality, seconds, rows, errors }, null, 2))
}

try {
  const playing = states.filter(s => s !== 'intro')
  if (playing.length) {
    const { context, page, client } = await open(true)
    // Leave the arrival and every letter behind. The settled game runs at 1x.
    await page.evaluate(() => {
      game.intro = false
      game.modal = null
      game.paused = false
      game.speed = 1
      game.hud.draw()
    })
    // Someone playing moves the pointer now and then. Nobody touches a paused game.
    const hand = on => {
      clearInterval(window.touching)
      if (on) window.touching = setInterval(() => dispatchEvent(new PointerEvent('pointermove')), 500)
    }
    await page.evaluate(hand => (window.hand = eval(hand)), hand.toString())
    const steps = {
      play: () => {
        hand(true)
        game.modal = null
        game.paused = false
        game.speed = 1
        game.hud.draw()
      },
      fast: () => {
        hand(true)
        game.modal = null
        game.paused = false
        game.speed = 4
        game.hud.draw()
      },
      pan: () => {
        hand(true)
        game.modal = null
        game.paused = false
        game.speed = 1
        game.hud.draw()
        clearInterval(window.panning)
        window.panning = setInterval(() => (world.goal.yaw += 0.01), 16)
      },
      paused: () => {
        hand(false)
        clearInterval(window.panning)
        game.modal = null
        game.speed = 1
        game.paused = true
        game.hud.draw()
      },
      dialog: () => {
        hand(false)
        game.paused = false
        game.act('dialog:menu')
      },
      idle: () => {
        hand(false)
        game.modal = null
        game.paused = false
        game.hud.draw()
        // Pretend the last touch was long ago where the game keeps such a clock.
        if (game.cadence) game.cadence.touched = performance.now() - 600000
      },
      hidden: () => {
        hand(false)
        game.modal = null
        Object.defineProperties(document, {
          hidden: { value: true, configurable: true },
          visibilityState: { value: 'hidden', configurable: true },
        })
        document.dispatchEvent(new Event('visibilitychange'))
      },
    }
    for (const s of playing) await measure(page, client, s, steps[s])
    await context.close()
  }
  if (states.includes('intro')) {
    const { context, page, client } = await open(false)
    await measure(page, client, 'intro', () => {})
    await context.close()
  }
} finally {
  await writeFile(out, JSON.stringify({ quality, seconds, rows, errors }, null, 2))
  await browser.close()
  await server.close()
  if (errors.length) console.error(errors.slice(0, 3))
}
