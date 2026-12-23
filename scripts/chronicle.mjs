/** The book of the steward, illustrated by the running game. Run after
 * npm run wasm. No substitute scene, added models or retouched screens.
 * GPU=<shared object> paints on the real chip. CAPTURES sets the destination. Pass individual plate names to select. */
import { hardware, software } from './browser.mjs'
import { chromium } from 'playwright'
import { createServer } from 'vite'
import { mkdir, readFile, writeFile } from 'node:fs/promises'
import { join } from 'node:path'
import { existsSync } from 'node:fs'

const folder = process.env.CAPTURES || 'docs'
const names = process.argv.slice(2)
const include = (...group) => !names.length || group.some(name => names.includes(name))
const story = await readFile('docs/chroniken/Die-letzte-Saat.auen', 'utf8')
await mkdir(folder, { recursive: true })
const server = await createServer({ server: { host: '127.0.0.1', port: 5198, hmr: false }, logLevel: 'error' })
await server.listen()
const browser = await chromium.launch({
  executablePath: existsSync('/usr/bin/chromium') ? '/usr/bin/chromium' : undefined,
  args: process.env.GPU ? hardware : software,
  env: { ...process.env, ...(process.env.GPU ? { LD_PRELOAD: process.env.GPU } : {}) },
})
try {
  const page = await browser.newPage({ viewport: { width: 1440, height: 900 } })
  page.setDefaultTimeout(90000)
  page.on('pageerror', e => {
    throw e
  })
  await page.exposeFunction('savePlate', async (name, data) => {
    await writeFile(join(folder, name + '.jpg'), Buffer.from(data, 'base64'))
    console.log(name)
  })
  await page.goto(server.resolvedUrls.local[0])
  await page.waitForFunction(() => window.game && !game.busy && document.getElementById('splash').hidden)
  await page.evaluate(async names => {
    await document.fonts.ready
    await game.act('enter')
    game.paused = true
    await game.act('quality:royal')
    window.advance = async (...steps) => {
      for (const step of steps) {
        if (typeof step === 'string') await game.act(step)
        else if (typeof step === 'number') game.accept(await game.local.frame(step))
        else if (!(await game.command(step))) throw Error(JSON.stringify(step))
        game.paused = true
      }
    }
    window.plate = async (name, at, distance, yaw, tilt, angle = 0.694, night = 0, t = 7) => {
      if (names.length && !names.includes(name)) return
      await world.paints.decoded
      await world.surfaces?.ready
      await Promise.all([world.people.humans.load(), world.people.fauna.beasts.load()])
      world.lookAt(at, distance)
      Object.assign(world.goal, { yaw, tilt })
      world.updateCamera(0, true)
      const interfaceShown = name === 'auenwacht'
      if (interfaceShown) {
        game.paused = false
        game.hud.draw()
      }
      // Leaves, glass and mirrors need a few frames to arrive.
      for (let k = 0; k < 24; k++) {
        world.actors(game.state, game.state.tick, 0.04, interfaceShown)
        world.render(t, 0.04, night, null, false, angle)
        await new Promise(done => setTimeout(done, 20))
      }
      world.actors(game.state, game.state.tick, 0.38, interfaceShown)
      world.render(t, 0.25, night, null, false, angle)
      if (interfaceShown) {
        game.hud.paint()
        game.busy = true
      } else {
        const image = world.canvas.toDataURL('image/jpeg', 0.946).split(',')[1]
        game.busy = true
        await savePlate(name, image)
        game.busy = false
      }
    }
    window.readStory = async text => {
      await game.act('dialog:restore')
      await game.openBook(new File([text], 'Die-letzte-Saat.auen'))
      game.paused = true
      if (game.state.tick !== JSON.parse(text).tick) throw Error('Die erste Abschrift fehlt')
    }
    game.busy = true
  }, names)
  if (include('auenwacht')) {
    await page.evaluate(async text => {
      game.busy = false
      await readStory(text)
      await advance('serve:raise:0', 380, 'dismiss')
      await plate('auenwacht', [-6.3, -4.4], 39, -0.307, 0.59, 0.127)
    }, story)
    await page.waitForFunction(() => !document.querySelector('#toast').className)
    await page.screenshot({ path: join(folder, 'auenwacht.jpg'), quality: 90 })
    console.log('auenwacht')
  }
  await page.setViewportSize({ width: 900, height: 550 })
  await page.evaluate(async () => {
    game.busy = false
    game.paused = true
    world.resize()
  })
  if (include('erlenheim', 'see', 'hochzeit', 'brief', 'nacht')) {
    await page.evaluate(async text => {
      await readStory(text)
      await plate('erlenheim', [20, 2], 21, -0.679, 0.436, 0.694, 0, 3.12)
      await plate('see', [-99, 26], 39, 0.177, 0.63, 0.711, 0, 12.4)
      await plate(
        'nacht',
        [-6.27, -0.52],
        5.56,
        game.town.buildings.find(b => b?.kind === 'house').bearing + 0.06,
        0.358,
        Math.PI,
        1,
        33
      )
      await advance('serve:raise:0', 'serve:reconcile:0', 380, 'family:0', 'serve:marry:0', 160)
      if (!game.state.realm.feast) throw Error('Hochzeit abgesagt')
      await plate('hochzeit', world.landscape.fair.center, 6.6, 0.138, 0.38, -0.957)
      await readStory(text)
      await advance('seal:0', 'propose:0', 'serve:seal:0:0', 158)
      await plate('brief', game.state.realm.wagons[0].at, 8.05, -0.48, 0.374, 0.69)
    }, story)
  }
  if (include('reiter'))
    await page.evaluate(async () => {
      await advance('start:realm', 'enter')
      const build = ticks => advance('suggest', 'build-here', ticks)
      for (const ticks of [150, 180, 200, 20]) await build(ticks)
      await advance('relief', 200)
      for (const ticks of [250, 350, 250, 280, 320]) await build(ticks)
      await advance(
        { type: 'build', kind: 'stable', at: [-14, 0], facing: 0 },
        300,
        { type: 'build', kind: 'house', at: [-16, 4], facing: 0 },
        280,
        'panel:army',
        'job:rider',
        220,
        'close'
      )
      const rider = () => game.state.squads.find(u => u.kind === 'rider' && !u.side)
      await advance('unit:' + rider().id, 'form:wedge', 20, { type: 'march', ids: [rider().id], at: [22, 5.8] }, 28)
      await plate('reiter', rider().at, 6.9, 1.28, 0.41, 0.29, 0, 5)
    })
  if (include('wehrgang'))
    await page.evaluate(async () => {
      await advance(
        'start:free',
        { type: 'build', kind: 'tower', at: [4, -10] },
        { type: 'order', job: 'keep' },
        500,
        { type: 'station', id: 3, site: 0 },
        280
      )
      if (!game.state.squads.find(u => u.id === 3)?.entrance) throw Error('Wache fehlt')
      await plate('wehrgang', [-4.9, -12], 16.3, 0.577, 0.415)
    })
  if (include('bruecke'))
    await page.evaluate(async () => {
      await advance('start:campaign', 'horn', 111)
      await plate('bruecke', [10.95, 2], 8.3, -0.404, 0.412, 0.277)
    })
  if (include('koenigsforst'))
    await page.evaluate(async () => {
      await advance('land:forst', 'start:skirmish', 'banner:1', 500, 105, 'unit:1', 'take:1', 'banner:1')
      await plate('koenigsforst', [0, 0], 56, 0.42, 0.94)
    })
} finally {
  await browser.close()
  await server.close()
}
