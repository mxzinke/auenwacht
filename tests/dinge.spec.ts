import { test, expect } from '@playwright/test'
import { readFile, readdir } from 'node:fs/promises'
import { createServer, type ViteDevServer } from 'vite'
import type { Clash } from '../src/world/clearance'

// Carts, stalls, barrels and fences of every house in the chronicles,
// checked against walls, doors, ways, water and ground (clearance.ts). It
// needs the modules themselves, so it brings its own Vite and draws nothing.
const books = [
  ...(await readdir('docs/chroniken')).map(f => 'docs/chroniken/' + f),
  ...(await readdir('tests/chroniken')).map(f => 'tests/chroniken/' + f),
].filter(f => f.endsWith('.auen'))

let server: ViteDevServer
test.beforeAll(async () => {
  server = await createServer({ server: { host: '127.0.0.1', port: 5207, hmr: false }, logLevel: 'error' })
  await server.listen()
})
test.afterAll(() => server?.close())

test('Dinge im Tal · nichts steht in Wänden, Türen, Wegen, Wasser oder in der Luft', async ({ page }) => {
  test.slow()
  await page.route('**/src/main.ts*', route => route.fulfill({ contentType: 'text/javascript', body: '' }))
  await page.goto(server.resolvedUrls!.local[0])
  const all: (Clash & { book: string })[] = []
  for (const book of books) {
    const raw = await readFile(book, 'utf8')
    const found = await page.evaluate(async raw => {
      const engine = await import('/src/wasm/engine.js' as string)
      await engine.default()
      const { Land } = await import('/src/world/land.ts' as string)
      const { clearance } = await import('/src/world/clearance.ts' as string)
      const game = new engine.Engine('realm', JSON.parse(raw).land, raw, undefined, false)
      const catalog = JSON.parse(game.catalog()),
        state = JSON.parse(game.snapshot())
      game.free()
      const land = new Land(catalog, state, true)
      land.paint(state)
      return clearance(state, land) as Clash[]
    }, raw)
    all.push(...found.map(c => ({ ...c, book: book.replace(/^.*\//, '') })))
  }
  const lines = all.map(
    c =>
      `${c.book} ${c.site} ${c.thing}: ${c.rule} (${c.by} m) bei ${c.at.map(v => v.toFixed(2))} (${c.spot.map(v => v.toFixed(2))})`
  )
  console.log(lines.length ? lines.join('\n') : 'Alle Dinge stehen frei.')
  expect(lines).toEqual([])
})
