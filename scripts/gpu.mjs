/** GPU time of every pass on real hardware, by timer queries.
 * node scripts/gpu.mjs <out-prefix>   (Vite running, see docs/LEISTUNG.md)
 * Q=royal VIEWS=Stadt,Gasse W=1920 H=1080 PIXELS=2.07 (megapixels, default: the grade's own)
 * PROFILE=1 lists where the processor spends each frame.
 * SHOT=1 writes pictures, PAN=<metres per second> with a moving camera. GPU=<shared object> is preloaded, RUN=<js> runs in the page first. */
import { chromium } from 'playwright'
import { existsSync } from 'node:fs'
import { readFile, writeFile } from 'node:fs/promises'
const prefix = process.argv[2] || '.local/gpu/lauf-'
const env = process.env
const browser = await chromium.launch({
  executablePath: env.CHROMIUM || (existsSync('/usr/bin/chromium') ? '/usr/bin/chromium' : undefined),
  args: [
    '--use-angle=gl-egl',
    '--ignore-gpu-blocklist',
    '--enable-webgl-developer-extensions',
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
    async ({ save, q, run, draws }) => {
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
      const gl = world.renderer.getContext(),
        ext = gl.getExtension('EXT_disjoint_timer_query_webgl2')
      window.stamps = null
      const r = world.renderer,
        render = r.render.bind(r),
        shadow = r.shadowMap.render.bind(r.shadowMap)
      let open = false
      const timed = (name, work) => {
        if (!window.stamps || open) return work()
        const query = gl.createQuery()
        gl.beginQuery(ext.TIME_ELAPSED_EXT, query)
        open = true
        const start = performance.now(),
          calls = r.info.render.calls,
          tri = r.info.render.triangles
        try {
          return work()
        } finally {
          gl.endQuery(ext.TIME_ELAPSED_EXT)
          open = false
          window.stamps.push({
            name,
            query,
            cpu: performance.now() - start,
            calls: r.info.render.calls - calls,
            tri: r.info.render.triangles - tri,
          })
        }
      }
      const pass = world.pass
      r.render = (s, c) => {
        const target = r.getRenderTarget()
        let name = 'other'
        if (s === pass.scene)
          name = [...pass.passes].find(([, m]) => m === pass.quad.material)?.[0].replace(/\{.*/, '') ?? 'quad'
        else if (target === pass.base)
          name = c.layers.mask & 1 ? 'scene' : c.layers.mask === 256 || c.layers.mask === 512 ? 'prime' : 'actors'
        else if (target === pass.stage) name = 'actors'
        else if (target === pass.solid) name = 'solid'
        else if (target === pass.mask) name = 'mask'
        else if (target) name = 'mirror/roof ' + target.width
        return timed(name, () => render(s, c))
      }
      r.info.autoReset = false
      // DRAWS=1: one query per draw call instead, summed by pass and object.
      if (draws) {
        r.render = (s, c) => {
          const target = r.getRenderTarget()
          window.stage =
            s === pass.scene
              ? 'post'
              : target === pass.base
                ? c.layers.mask & 1
                  ? 'scene'
                  : 'actors'
                : target === pass.solid
                  ? 'solid'
                  : target === pass.mask
                    ? 'mask'
                    : 'mirror'
          return render(s, c)
        }
        r.shadowMap.render = (...a) => {
          const was = window.stage
          window.stage = 'shadow'
          try {
            shadow(...a)
          } finally {
            window.stage = was
          }
        }
        const direct = r.renderBufferDirect.bind(r)
        const label = (o, m) => {
          let p = o,
            names = []
          while (p && names.length < 3) {
            if (
              p.name ||
              (p.constructor.name !== 'Mesh' &&
                p.constructor.name !== 'Group' &&
                p.constructor.name !== 'Object3D' &&
                p.constructor.name !== 'InstancedMesh')
            )
              names.push(p.name || p.constructor.name)
            p = p.parent
          }
          return window.stage + ' · ' + (m.name || m.type) + '#' + m.id + ' · ' + names.join('<')
        }
        r.renderBufferDirect = (c, s, g, m, o, group) =>
          timed(window.stage === 'post' ? 'post' : label(o, m), () => direct(c, s, g, m, o, group))
      } else r.shadowMap.render = (...a) => shadow(...a)
      return {
        gpu: gl.getParameter(gl.getExtension('WEBGL_debug_renderer_info').UNMASKED_RENDERER_WEBGL),
        timer: !!ext,
      }
    },
    { save, q: env.Q || 'royal', run: env.RUN || '', draws: !!env.DRAWS }
  )
  console.log(JSON.stringify(info))
  const all = {}
  for (const name of (env.VIEWS || 'Dorf,Stadt,Gasse,Angriff').split(',')) {
    const result = await page.evaluate(
      async ({ name, pixels, frames }) => {
        const { scenes, states, world } = window,
          r = world.renderer,
          gl = r.getContext(),
          ext = gl.getExtension('EXT_disjoint_timer_query_webgl2')
        const index = Math.max(
            0,
            scenes.views.findIndex(v => v.name === (name === 'Echt' ? 'Gasse' : name))
          ),
          s = states[name]
        world.refresh(s)
        if (pixels) {
          const k = Math.sqrt((pixels * 1e6) / (innerWidth * innerHeight))
          r.setPixelRatio(k)
          world.pass.invalidate()
        }
        scenes.prepare(world, index)
        const draw = k => scenes.frame(world, s, index, k / 60, 1 / 60)
        const tick = () => new Promise(done => setTimeout(done))
        for (let k = 0; k < 40; k++) {
          draw(k)
          if (k % 4 === 3) {
            gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, new Uint8Array(4))
            await tick()
          }
        }
        const sum = {}
        let cpu = 0
        const wall = performance.now()
        for (let k = 40; k < 40 + frames; k++) {
          window.stamps = []
          r.info.reset()
          const t = performance.now()
          draw(k)
          cpu += performance.now() - t
          const stamps = window.stamps
          window.stamps = null
          gl.flush()
          for (const x of stamps) {
            while (!gl.getQueryParameter(x.query, gl.QUERY_RESULT_AVAILABLE)) await tick()
            const e = (sum[x.name] ??= { gpu: 0, cpu: 0, calls: 0, tri: 0 })
            e.gpu += gl.getQueryParameter(x.query, gl.QUERY_RESULT) / 1e6
            e.cpu += x.cpu
            e.calls += x.calls
            e.tri += x.tri / 1000
            gl.deleteQuery(x.query)
          }
        }
        for (const e of Object.values(sum)) for (const k in e) e[k] = +(e[k] / frames).toFixed(2)
        const plain = performance.now()
        for (let k = 0; k < 30; k++) draw(100 + k)
        gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, new Uint8Array(4))
        const frame = (performance.now() - plain) / 30
        return {
          size: r.domElement.width + '×' + r.domElement.height,
          frame: +frame.toFixed(1),
          gpu: +Object.values(sum)
            .reduce((a, e) => a + e.gpu, 0)
            .toFixed(1),
          cpu: +(cpu / frames).toFixed(1),
          sum,
        }
      },
      { name, pixels: +(env.PIXELS || 0), frames: +(env.FRAMES || 24) }
    )
    all[name] = result
    console.log('\n' + name, result.size, 'frame', result.frame, 'ms · GPU', result.gpu, '· CPU', result.cpu)
    for (const [k, e] of Object.entries(result.sum)
      .sort((a, b) => b[1].gpu - a[1].gpu)
      .slice(0, +(env.TOP || 40)))
      console.log('  ' + k.padEnd(16), String(e.gpu).padStart(7), 'ms  cpu', e.cpu, ' calls', e.calls, ' ktri', e.tri)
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
            ),
            gl = world.renderer.getContext()
          for (let k = 0; k < frames; k++) {
            scenes.frame(world, states[name], i, (200 + k) / 60, 1 / 60)
            // Waiting for the graphics chip must not count as work.
            const sync = gl.fenceSync(gl.SYNC_GPU_COMMANDS_COMPLETE, 0)
            gl.flush()
            do await new Promise(done => setTimeout(done, 4))
            while (gl.getSyncParameter(sync, gl.SYNC_STATUS) !== gl.SIGNALED)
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
