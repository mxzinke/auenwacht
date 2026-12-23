/** GPU time of every pass on real hardware, by timestamps.
 * node scripts/gpu.mjs <out-prefix>   (Vite running, see docs/LEISTUNG.md)
 * Q=royal VIEWS=Stadt,Gasse W=1920 H=1080 PIXELS=2.07 (megapixels, default: the grade's own)
 * PROFILE=1 lists where the processor spends each frame.
 * DAWN=disable_robustness switches toggles of the browser's WebGPU, to find out what they cost.
 * SHOT=1 writes pictures, PAN=<metres per second> with a moving camera. GPU=<shared object> is preloaded, RUN=<js> runs in the page first. */
import { chromium } from 'playwright'
import { existsSync } from 'node:fs'
import { readFile, writeFile } from 'node:fs/promises'
const prefix = process.argv[2] || '.local/gpu/lauf-'
const env = process.env
const browser = await chromium.launch({
  executablePath: env.CHROMIUM || (existsSync('/usr/bin/chromium') ? '/usr/bin/chromium' : undefined),
  args: [
    '--enable-unsafe-webgpu',
    '--enable-features=Vulkan',
    '--use-angle=vulkan',
    '--ignore-gpu-blocklist',
    // Without this, timestamps are rounded to a tenth of a millisecond.
    '--disable-dawn-features=timestamp_quantization',
    ...(env.DAWN ? ['--enable-dawn-features=' + env.DAWN] : []),
    '--disable-gpu-vsync',
    '--disable-frame-rate-limit',
    '--disable-dev-shm-usage',
  ],
  env: { ...env, ...(env.GPU ? { LD_PRELOAD: env.GPU } : {}) },
})
try {
  const page = await browser.newPage({
    viewport: { width: +(env.W || 1920), height: +(env.H || 1080) },
    deviceScaleFactor: +(env.DPR || 1),
  })
  page.setDefaultTimeout(240000)
  page.on('pageerror', e => console.error(e.message))
  page.on('console', m => m.type() === 'error' && console.error(m.text().slice(0, 800)))
  await page.route('**/src/main.ts*', r => r.fulfill({ contentType: 'text/javascript', body: '' }))
  await page.routeWebSocket(/.*/, () => {})
  await page.goto('http://localhost:' + (env.PORT || 5201) + '/')
  const save = await readFile('docs/chroniken/Die-fuenf-Siegel.auen', 'utf8')
  const info = await page.evaluate(
    async ({ save, q, run }) => {
      const { measure } = await import('/src/world/device.ts')
      await measure()
      const [{ LocalGame }, scenes, { World }, { appearance }] = await Promise.all([
        import('/src/engine.ts'),
        import('/src/probeScenes.ts'),
        import('/src/world/world.ts'),
        import('/src/world/quality.ts'),
      ])
      document.getElementById('splash').hidden = true
      const sim = await LocalGame.create('realm', 'march', save),
        state = await sim.frame(),
        catalog = await sim.catalog(state.land, state.seed)
      const world = (window.world = new World(document.querySelector('#view'), catalog, state, 0, appearance(q)))
      world.pace.fixed = true
      const city = scenes.city(structuredClone(state), world),
        battle = scenes.attack(city),
        snow = scenes.winter(battle)
      window.states = {
        Dorf: scenes.village(state),
        Echt: state,
        Stadt: city,
        Gasse: city,
        Wald: city,
        See: city,
        Angriff: battle,
        Regen: battle,
        Tiefschnee: snow,
      }
      window.scenes = scenes
      await world.paints.decoded
      await world.surfaces?.ready
      await world.people.humans.load()
      await world.people.fauna.beasts.load()
      if (run) await (0, eval)('(async()=>{' + run + '})()')
      const { Stopwatch } = await import('/src/gpu/stopwatch.ts')
      const { card, info } = world.renderer
      window.Stopwatch = Stopwatch
      info.autoReset = false
      return { gpu: card.name, timer: card.timed, features: [...card.device.features] }
    },
    { save, q: env.Q || 'royal', run: env.RUN || '' }
  )
  console.log(JSON.stringify(info))
  const all = {}
  for (const name of (env.VIEWS || 'Dorf,Stadt,Gasse,Angriff').split(',')) {
    const result = await page.evaluate(
      async ({ name, pixels, frames }) => {
        const { scenes, states, world } = window,
          r = world.renderer
        const index = Math.max(
            0,
            scenes.views.findIndex(v => v.name === (name === 'Echt' ? 'Gasse' : name))
          ),
          s = states[name]
        world.refresh(s)
        if (pixels) {
          const k = Math.sqrt((pixels * 1e6) / (innerWidth * innerHeight))
          r.setPixelRatio(k)
          r.setSize(innerWidth, innerHeight, false)
          world.pass.invalidate()
        }
        scenes.prepare(world, index)
        const draw = k => scenes.frame(world, s, index, k / 60, 1 / 60)
        for (let k = 0; k < 40; k++) {
          draw(k)
          if (k % 4 === 3) await r.finished()
        }
        const watch = (r.watch = new Stopwatch(r.card))
        let cpu = 0
        r.info.reset()
        for (let k = 40; k < 40 + frames; k++) {
          const t = performance.now()
          draw(k)
          cpu += performance.now() - t
          await r.finished()
          await watch.last
        }
        const { calls, triangles } = r.info.render,
          { passes, splits } = r.info
        r.watch = undefined
        const sum = {}
        for (const [name, times] of watch.times)
          if (name) sum[name] = +(times.reduce((a, b) => a + b, 0) / frames).toFixed(2)
        watch.dispose()
        const plain = performance.now()
        for (let k = 0; k < 30; k++) draw(100 + k)
        await r.finished()
        const frame = (performance.now() - plain) / 30
        return {
          size: r.canvas.width + '×' + r.canvas.height + ' from ' + world.pass.height,
          frame: +frame.toFixed(1),
          gpu: +Object.values(sum)
            .reduce((a, e) => a + e, 0)
            .toFixed(1),
          cpu: +(cpu / frames).toFixed(1),
          calls: Math.round(calls / frames),
          ktri: Math.round(triangles / frames / 1000),
          passes: passes / frames,
          splits: splits / frames,
          mb: Math.round((r.buffers.bytes + r.textures.bytes) / 1e6),
          sum,
        }
      },
      { name, pixels: +(env.PIXELS || 0), frames: +(env.FRAMES || 24) }
    )
    all[name] = result
    const { size, frame, gpu, cpu, sum, ...rest } = result
    console.log('\n' + name, size, 'frame', frame, 'ms · GPU', gpu, '· CPU', cpu, '·', JSON.stringify(rest))
    for (const [k, ms] of Object.entries(sum)
      .sort((a, b) => b[1] - a[1])
      .slice(0, +(env.TOP || 40)))
      console.log('  ' + k.padEnd(16), ms.toFixed(2).padStart(7), 'ms')
    if (env.PROFILE) {
      const cdp = await page.context().newCDPSession(page)
      await cdp.send('Profiler.enable')
      await cdp.send('Profiler.setSamplingInterval', { interval: 250 })
      await cdp.send('Profiler.start')
      const frames = 60
      await page.evaluate(
        async ({ name, frames }) => {
          const i = Math.max(
            0,
            scenes.views.findIndex(v => v.name === (name === 'Echt' ? 'Gasse' : name))
          )
          for (let k = 0; k < frames; k++) {
            scenes.frame(world, states[name], i, (200 + k) / 60, 1 / 60)
            // Waiting for the graphics chip must not count as work.
            await world.renderer.finished()
          }
        },
        { name, frames }
      )
      const { profile } = await cdp.send('Profiler.stop')
      const nodes = new Map(profile.nodes.map(n => [n.id, n])),
        self = new Map()
      profile.samples.forEach((id, i) => self.set(id, (self.get(id) ?? 0) + profile.timeDeltas[i] / 1000 / frames))
      const own = {},
        whole = {}
      const walk = (n, above) => {
        const f = n.callFrame,
          key = (f.functionName || '·') + ' ' + f.url.split('/').pop().split('?')[0] + ':' + f.lineNumber
        let sum = self.get(n.id) ?? 0
        own[key] = (own[key] ?? 0) + sum
        for (const c of n.children ?? []) sum += walk(nodes.get(c), new Set(above).add(key))
        if (!above.has(key)) whole[key] = (whole[key] ?? 0) + sum
        return sum
      }
      walk(profile.nodes[0], new Set())
      for (const [title, list] of [
        ['self', own],
        ['total', whole],
      ])
        console.log(
          title +
            '\n' +
            Object.entries(list)
              .sort((a, b) => b[1] - a[1])
              .slice(0, +(env.TOP || 40))
              .map(([k, v]) => '  ' + v.toFixed(2).padStart(6) + ' ms  ' + k)
              .join('\n')
        )
    }
    if (env.SHOT) {
      const png = await page.evaluate(
        ({ name, pan }) => {
          const i = Math.max(
            0,
            scenes.views.findIndex(v => v.name === (name === 'Echt' ? 'Gasse' : name))
          )
          // Let the gathering settle on continuous motion, or pan with PAN=<metres per second>.
          for (let k = 130; k < 160; k++) {
            if (pan) {
              world.goal.x += pan / 60
              world.view.x += pan / 60
            }
            scenes.frame(world, states[name], i, k / 60, 1 / 60)
          }
          return world.canvas.toDataURL('image/png').split(',')[1]
        },
        { name, pan: +(env.PAN || 0) }
      )
      await writeFile(prefix + name + '.png', Buffer.from(png, 'base64'))
    }
  }
  await writeFile(prefix + 'zeiten.json', JSON.stringify({ info, all }, null, 2))
} finally {
  await browser.close()
}
