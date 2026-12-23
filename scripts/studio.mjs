// Run from the repository root with Vite running. See docs/LEISTUNG.md.
import { chromium, webkit } from 'playwright'
import { existsSync } from 'node:fs'
import { writeFile, readFile } from 'node:fs/promises'
import { createInterface } from 'node:readline'
import { pathToFileURL } from 'node:url'
import { hardware, software } from './browser.mjs'

const DAY = { angle: 0.45, night: 0 },
  DUSK = { angle: 1.75, night: 0.4 },
  NIGHT = { angle: Math.PI, night: 1 }
const five = 'docs/chroniken/Die-fuenf-Siegel.auen'
export const plates = {
  village: { save: 'docs/chroniken/Die-letzte-Saat.auen', at: [-7, -6], d: 24, yaw: 0.4, tilt: 0.5, ...DAY },
  town: { save: five, at: [-6.3, -4.4], d: 39, yaw: -0.307, tilt: 0.59, ...DAY },
  towndusk: { save: five, at: [-6.3, -4.4], d: 39, yaw: -0.307, tilt: 0.52, ...DUSK },
  townnight: { save: five, at: [-6.3, -4.4], d: 36, yaw: -0.307, tilt: 0.52, ...NIGHT },
  street: { save: five, at: [-6, 3], d: 13, yaw: 0.5, tilt: 0.42, ...DAY },
  people: { save: five, at: [-6, 5], d: 7, yaw: 0.3, tilt: 0.4, ...DAY },
  farm: { save: five, at: [-11, 5], d: 9, yaw: 0.6, tilt: 0.45, ...DAY },
  castle: { save: five, at: [-7.5, -10.9], d: 20, yaw: -0.5, tilt: 0.42, ...DAY },
  wide: { save: five, at: [-6, -6], d: 75, yaw: 0.3, tilt: 0.62, ...DAY },
  horizon: { save: five, at: [-6, -6], d: 34, yaw: 1.9, tilt: 0.36, ...DUSK },
  dawn: { save: five, at: [-6.3, -4.4], d: 24, yaw: 0.9, tilt: 0.36, angle: -1.55, night: 0.02 },
  cliff: { save: five, at: [10, -18], d: 22, yaw: 0.2, tilt: 0.5, ...DAY },
  lake: { save: five, at: [4, -15], d: 17, yaw: 0.6, tilt: 0.36, ...DAY },
  lakedusk: { save: five, at: [4, -15], d: 26, yaw: 2.2, tilt: 0.36, ...DUSK },
  rain: { save: five, at: [-6, 0], d: 21, yaw: -0.3, tilt: 0.42, ...DAY, sky: { cloud: 1, rain: 1, wet: 1 } },
  ...(process.env.PLATES ? JSON.parse(process.env.PLATES) : {}),
}
export async function studio(width, height, work) {
  const start = Date.now()
  // BROWSER=webkit shows the picture as Safari and the Mac window draw it.
  const browser = await (process.env.BROWSER === 'webkit'
    ? webkit.launch()
    : chromium.launch({
        executablePath: process.env.CHROMIUM || (existsSync('/usr/bin/chromium') ? '/usr/bin/chromium' : undefined),
        // GPU=<shared object> draws on the real chip, like scripts/gpu.mjs.
        args: process.env.GPU ? hardware : software,
        env: { ...process.env, ...(process.env.GPU ? { LD_PRELOAD: process.env.GPU } : {}) },
      }))
  try {
    const page = await browser.newPage({ viewport: { width, height } })
    page.on('pageerror', e => console.error(e))
    page.on('console', m => {
      if (m.type() === 'error' || m.type() === 'warning') console.error(m.text().slice(0, 1200))
    })
    // Keep the game's HTML and styles. No boot, autosave, HMR or animation loop.
    await page.route('**/src/main.ts*', route => route.fulfill({ contentType: 'text/javascript', body: '' }))
    await page.routeWebSocket(/.*/, () => {})
    await page.goto('http://localhost:' + (process.env.PORT || 5201) + '/')
    await page.evaluate(async () => {
      await (await import('/src/world/device.ts')).measure()
      const { App } = await import('/src/app.ts')
      window.game = new App()
      window.look = (await import('/src/world/quality.ts')).appearance
      document.getElementById('splash').hidden = true
    })
    console.error('Browser + Module', Date.now() - start, 'ms')
    const load = async (save, quality, clarity) => {
      const then = Date.now()
      const raw = save ? await readFile(save, 'utf8') : undefined
      await page.evaluate(
        async ({ raw, quality, clarity }) => {
          game.settings.quality = quality
          game.settings.detail = look(quality, clarity === undefined ? {} : { clarity })
          await game.solo('realm', raw, 101)
          game.paused = true
          game.busy = false
          game.modal = null
          await world.paints.decoded
          await world.surfaces?.ready
          await world.people.humans.load()
          world.renderer.info.autoReset = false
        },
        { raw, quality, clarity }
      )
      console.error('Welt + Texturen', Date.now() - then, 'ms')
    }
    await work(page, load)
  } finally {
    await browser.close()
  }
}

async function shoot() {
  const [prefix, ...names] = process.argv.slice(2)
  if (!prefix) throw Error('node scripts/studio.mjs <prefix> [street lake ... | -]')
  const draft = process.env.DRAFT === '1'
  const W = +(process.env.W || (draft ? 640 : 1280)),
    H = +(process.env.H || (draft ? 400 : 800))
  const crop = process.env.CROP?.split(',').map(Number)
  const quality = process.env.Q || (draft ? 'normal' : 'royal')
  await studio(W, H, async (page, load) => {
    let loaded
    async function take(name, p) {
      if (!p) throw Error('Unbekanntes Motiv ' + name)
      if (!loaded || (p.save && p.save !== loaded) || p.reload) {
        loaded = p.save || loaded || five
        await load(loaded, quality, 1)
      }
      const start = Date.now()
      const result = await page.evaluate(
        async ({ p, crop }) => {
          if (p.ui) {
            for (const css of [
              'base',
              'hud',
              'sheets',
              'letters',
              'arrival',
              'crafts',
              'linden',
              'granary',
              'weather',
            ])
              await import('/src/ui/' + css + '.css')
            await document.fonts.ready
          }
          for (const s of p.act || [])
            typeof s === 'number'
              ? game.accept(await game.local.frame(s))
              : typeof s === 'string'
                ? await game.act(s)
                : await game.command(s)
          // A snippet that stages the scene in the painter's copy of the state.
          if (p.run) await (0, eval)('(async()=>{' + p.run + '})()')
          if (p.tick !== undefined || p.run) {
            if (p.tick !== undefined) game.state.tick = p.tick
            world.refresh(game.state)
          }
          world.forecast = p.sky ?? { cloud: 0.1, rain: 0, wet: 0 }
          if (p.at) world.lookAt(p.at, p.d)
          if (p.yaw !== undefined) world.goal.yaw = p.yaw
          if (p.tilt !== undefined) world.goal.tilt = p.tilt
          const { camera, renderer, canvas } = world
          if (crop || camera.view?.enabled) {
            world.flora?.invalidate()
            world.glass.facing = ''
          }
          camera.clearViewOffset()
          renderer.setSize(innerWidth, innerHeight, false)
          if (crop) {
            if (p.ui) throw Error('CROP benötigt ein Motiv ohne UI')
            camera.setViewOffset(innerWidth, innerHeight, ...crop)
            renderer.setSize(crop[2], crop[3], false)
          }
          world.updateCamera(0, true)
          world.pass.invalidate()
          world.movingUntil = 0
          renderer.info.reset()
          const start = performance.now()
          world.actors(game.state, game.state.tick + 0.6, 0.1, !!p.ui)
          // On a real chip the picture gathers over some thirty frames.
          const last = world.pass.temporal ? 36 : 0
          for (let i = 0; i <= last; i++)
            world.render(7.2 - (last - i) / 60, last ? 1 / 60 : 0.1, p.night ?? 0, null, false, p.angle ?? 0.45)
          const submitted = performance.now()
          if (p.ui) {
            game.hud.draw()
            game.hud.paint()
          }
          const png = p.ui ? null : canvas.toDataURL('image/png').split(',')[1]
          const { calls, triangles } = renderer.info.render
          return {
            png,
            calls,
            triangles,
            submit: Math.round(submitted - start),
            read: Math.round(performance.now() - submitted),
            programs: renderer.info.programs.length,
          }
        },
        { p, crop: p.crop || crop }
      )
      const { png, ...counts } = result,
        path = prefix + name + '.png'
      if (png) await writeFile(path, Buffer.from(png, 'base64'))
      else await page.screenshot({ path })
      console.log(path, Date.now() - start, 'ms', JSON.stringify(counts))
    }
    if (names[0] !== '-') {
      for (const name of names.length ? names : ['street']) await take(name, plates[name])
      return
    }
    console.error('Motiv oder JSON pro Zeile, Ende mit quit.')
    const input = createInterface({ input: process.stdin })
    for await (const line of input) {
      const name = line.trim()
      if (name === 'quit') break
      if (!name) continue
      try {
        if (name.startsWith('{')) {
          const p = JSON.parse(name)
          await take(p.name || 'shot', p)
        } else await take(name, plates[name])
      } catch (e) {
        console.error(e.message)
      }
    }
  })
}
if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) await shoot()
