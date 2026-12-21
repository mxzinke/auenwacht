/** Capture the illustrations in the handbook from a real game.
 * Call after "npm run wasm". There is no separate presentation scene.
 */
import { chromium } from 'playwright'
import { createServer } from 'vite'
import { mkdir } from 'node:fs/promises'
import { join } from 'node:path'
import { existsSync } from 'node:fs'

const folder = process.env.CAPTURES || 'docs'
await mkdir(folder, { recursive: true })
const server = await createServer({ server: { host: '127.0.0.1', port: 5198, hmr: false }, logLevel: 'error' })
await server.listen()
const browser = await chromium.launch({
  executablePath: existsSync('/usr/bin/chromium') ? '/usr/bin/chromium' : undefined,
  args: ['--enable-unsafe-swiftshader'],
})
try {
  const page = await browser.newPage({ viewport: { width: 1600, height: 1000 } })
  page.setDefaultTimeout(90000)
  page.on('pageerror', e => {
    throw e
  })
  await page.addInitScript(() => localStorage.setItem('auenwacht.settings.1', JSON.stringify({ quality: 'high' })))
  await page.goto(server.resolvedUrls.local[0])
  await page.waitForFunction(() => window.game && !game.busy)
  await page.evaluate(() => document.fonts.ready)
  const capture = async (name, view, hidden = true) => {
    await page.evaluate(
      async ({ view, hidden }) => {
        Object.assign(world.goal, view)
        world.updateCamera(0, true)
        if (game.hidden !== hidden) await game.act('hide')
        for (let i = 0; i < 9; i++) await new Promise(resolve => requestAnimationFrame(resolve))
      },
      { view, hidden }
    )
    await page.waitForFunction(() => !document.querySelector('#toast').className)
    await page.screenshot({ path: join(folder, name), ...(name.endsWith('.jpg') && { quality: 94 }) })
    console.log(name)
  }
  await capture('auenwacht.png', {}, false)
  await page.setViewportSize({ width: 1440, height: 900 })
  await page.evaluate(async () => {
    await game.act('light:night')
  })
  await capture('nacht.jpg', { distance: 27, x: -1, z: 1.5, tilt: 0.45 })
  await page.evaluate(async () => {
    await game.act('light:day')
    await game.act('start:free')
    game.paused = true
    const order = async cmd => {
      if (!(await game.command(cmd))) throw Error(JSON.stringify(cmd))
    }
    await order({ type: 'build', kind: 'tower', at: [4, -10] })
    await order({ type: 'order', job: 'keep' })
    game.accept(await game.local.frame(500))
    await order({ type: 'station', id: 3, site: 0 })
    game.accept(await game.local.frame(280))
    if (!game.state.squads.find(u => u.id === 3).entrance) throw Error('Wache fehlt')
  })
  await capture('wehrgang.jpg', { distance: 16.3, z: -12, x: -4.9, yaw: 0.577, tilt: 0.415 })
  await page.evaluate(async () => {
    await game.act('start:campaign')
    game.paused = true
    await game.act('horn')
    game.accept(await game.local.frame(125))
  })
  await capture('bruecke.jpg', { distance: 15.9, z: 2.2, x: 11.5, yaw: 2.49, tilt: 0.72 })
  await page.evaluate(async () => {
    await game.act('land:forst')
    await game.act('start:skirmish')
    await game.act('banner:1')
    for (const ticks of [500, 105]) game.accept(await game.local.frame(ticks))
    await game.act('unit:1')
    await game.act('take:1')
    await game.act('banner:1')
  })
  await capture('koenigsforst.jpg', { distance: 56, tilt: 0.94, yaw: 0.42 }, false)
} finally {
  await browser.close()
  await server.close()
}
