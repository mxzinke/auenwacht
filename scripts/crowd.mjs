/** Processor time of the people (`people.update`: everyone, beasts and their
 * parts) per frame, and the instances they hand to the graphics, near the
 * farm, in a lane and over the whole town. Vite on PORT, see docs/LEISTUNG.md:
 * node scripts/crowd.mjs   FRAMES=60 SAVE=<chronicle> */
import { chromium } from 'playwright'
import { readFile } from 'node:fs/promises'
const env = process.env
const browser = await chromium.launch({
  executablePath: '/usr/bin/chromium',
  args: ['--enable-unsafe-webgpu', '--disable-dev-shm-usage'],
})
const page = await browser.newPage({ viewport: { width: 960, height: 600 } })
page.setDefaultTimeout(600000)
page.on('pageerror', e => console.error(e.message))
await page.route('**/src/main.ts*', r => r.fulfill({ contentType: 'text/javascript', body: '' }))
await page.routeWebSocket(/.*/, () => {})
await page.goto('http://localhost:' + (env.PORT || 5201) + '/')
const save = await readFile(env.SAVE || 'docs/chroniken/Die-fuenf-Siegel.auen', 'utf8')
const out = await page.evaluate(
  async ({ save, frames }) => {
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
    const world = new World(document.querySelector('#view'), catalog, state, 0, appearance('fine'))
    await world.paints.decoded
    await world.people.humans.load()
    await world.people.fauna.beasts.load()
    const city = scenes.city(structuredClone(state), world)
    const res = {}
    for (const [label, s] of [
      ['Echt', state],
      ['Stadt150', city],
    ]) {
      world.refresh(s)
      const farm = s.towns[0].buildings.find(b => b && b.kind === 'farm')
      const views = [
        ['Hof 6 m', { x: farm.at[0] + 1, z: farm.at[1] + 4, distance: 6, yaw: 0.9, tilt: 0.4 }],
        ['Gasse 13 m', { x: -6, z: 3, distance: 13, yaw: 0.5, tilt: 0.42 }],
        ['Stadt 78 m', { x: -6, z: -5, distance: 78, yaw: -0.23, tilt: 0.86 }],
      ]
      for (const [name, cam] of views) {
        Object.assign(world.goal, cam)
        world.updateCamera(0, true)
        // Working hours only (sunlight.ts: 8 o'clock is tick 4337 of a day),
        // over several days and so several moments of the field year.
        const tick0 = (Math.floor(s.tick / 6000) + 1) * 6000 + 4337
        for (let k = 0; k < 10; k++) {
          world.actors(s, tick0 + k * 3, 1 / 60)
          world.render(7 + k / 60, 1 / 60, 0, null, false, 0.45)
        }
        let ms = 0,
          inst = 0
        const people = world.people,
          update = people.update
        people.update = (...a) => {
          const t = performance.now()
          update.apply(people, a)
          ms += performance.now() - t
          for (const p of people.parts) for (const m of p.copies ?? []) inst += m.count
        }
        for (let k = 0; k < frames; k++) {
          world.actors(s, tick0 + (k % 10) * 180 + Math.floor(k / 10) * 6000, 1 / 60)
          world.render(7 + k / 60, 1 / 60, 0, null, false, 0.45)
        }
        people.update = update
        res[label + ' · ' + name] = { cpu: +(ms / frames).toFixed(2), instances: Math.round(inst / frames) }
      }
    }
    return res
  },
  { save, frames: +(env.FRAMES || 60) }
)
console.log(JSON.stringify(out, null, 1))
await browser.close()
