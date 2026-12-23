// The two landscape choices show actual game terrain in the same renderer.
import { software } from './browser.mjs'
import { createServer } from 'vite'
import { chromium } from 'playwright'
import { writeFile } from 'node:fs/promises'
import { existsSync } from 'node:fs'
const server = await createServer({ server: { port: 5193, host: '127.0.0.1' }, logLevel: 'error' })
await server.listen()
const browser = await chromium.launch({
  executablePath: existsSync('/usr/bin/chromium') ? '/usr/bin/chromium' : undefined,
  args: software,
})
try {
  const page = await browser.newPage({ viewport: { width: 720, height: 340 } })
  await page.route('**/src/main.ts', r => r.fulfill({ contentType: 'text/javascript', body: '' }))
  await page.goto(server.resolvedUrls.local[0])
  for (const name of ['aue', 'forst']) {
    const url = await page.evaluate(async land => {
      const [{ World }, { LocalGame }, { appearance }] = await Promise.all([
        import('/src/world/world.ts'),
        import('/src/engine.ts'),
        import('/src/world/quality.ts'),
      ])
      const sim = await LocalGame.create('campaign', land),
        s = await sim.frame(37),
        catalog = await sim.catalog(land)
      const view = document.querySelector('#view')
      const w = new World(view, catalog, s, 0, appearance('royal'))
      w.goal =
        land === 'aue'
          ? { x: 10, z: -1, yaw: -0.31, tilt: 0.69, distance: 49 }
          : { x: 4, z: -7, yaw: 0.91, tilt: 0.61, distance: 61 }
      w.updateCamera(0.1, true)
      w.render(3, 0.016)
      const url = view.toDataURL('image/webp', 0.94)
      w.dispose()
      sim.dispose()
      return url
    }, name)
    await writeFile('src/art/' + name + '.webp', Buffer.from(url.split(',')[1], 'base64'))
  }
} finally {
  await browser.close()
  await server.close()
}
