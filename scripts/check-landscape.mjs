/** Run after npm run wasm. Compare local edits against a fresh reconstruction
 * of the entire scene, including the complete grid of surface normals. */
import { createServer } from 'vite'
import { chromium } from 'playwright'
import { existsSync } from 'node:fs'
const server = await createServer({ server: { host: '127.0.0.1', hmr: false }, logLevel: 'error' })
await server.listen()
const browser = await chromium.launch({
  executablePath: process.env.CHROMIUM || (existsSync('/usr/bin/chromium') ? '/usr/bin/chromium' : undefined),
  args: ['--disable-dev-shm-usage', '--use-angle=swiftshader', '--enable-unsafe-swiftshader'],
})
try {
  const page = await browser.newPage()
  const faults = []
  page.on('console', m => {
    if (m.type() === 'error') faults.push(m.text())
    if (m.type() === 'log') console.log(m.text())
  })
  page.on('pageerror', m => faults.push(String(m)))
  await page.route('**/src/main.ts', route => route.fulfill({ contentType: 'text/javascript', body: '' }))
  await page.goto(server.resolvedUrls.local[0])
  await page.evaluate(async () => {
    const [{ World }, { LocalGame }, { appearance }] = await Promise.all([
      import('/src/world/world.ts'),
      import('/src/engine.ts'),
      import('/src/world/quality.ts'),
    ])
    const check = (a, b, what) => {
      if (a.length !== b.length) throw Error(what + ' ' + a.length + ' ≠ ' + b.length)
      for (let j = 0; j < a.length; j++) if (a[j] !== b[j]) throw Error(what + ' #' + j + ' ' + a[j] + ' ≠ ' + b[j])
    }
    const compare = (w, q, desc) => {
      q.landscape.terrain.geometry.computeVertexNormals()
      check(w.landscape.shore.image.data, q.landscape.shore.image.data, 'canopy ' + desc)
      check(
        w.landscape.terrain.geometry.attributes.position.array,
        q.landscape.terrain.geometry.attributes.position.array,
        'heights ' + desc
      )
      check(
        w.landscape.terrain.geometry.attributes.normal.array,
        q.landscape.terrain.geometry.attributes.normal.array,
        'normals ' + desc
      )
      const colour = land =>
        land.terrain.material.map.image.data ??
        land.c.getImageData(0, 0, land.c.canvas.width, land.c.canvas.height).data
      check(colour(w.landscape), colour(q.landscape), 'paths ' + desc)
      let n = 0
      w.flora.catalogue.forEach(({ cells }, i) => {
        const other = q.flora.catalogue[i].cells
        if (other.size !== cells.size) throw Error('Sectors ' + desc + ' ' + i)
        for (const [key, c] of cells) {
          if (!other.has(key)) throw Error('Sector missing ' + desc + ' ' + key)
          n += c.detail.length
          check(c.source, other.get(key).source, 'matrix ' + i + ' ' + key + ' ' + desc)
          check(c.volumes, other.get(key).volumes, 'bounds ' + i + ' ' + key + ' ' + desc)
        }
      })
      console.log('OK', desc, n, w.landscape.g.w)
    }
    const sim = await LocalGame.create('realm', 'march')
    const catalog = await sim.catalog('march')
    const s = await sim.frame(0)
    const w = new World(document.querySelector('canvas'), catalog, s, 0, appearance('royal'))
    const step = async cmd => {
      const a = await sim.frame(0, cmd)
      w.refresh(a)
      return a
    }
    const saved = async desc => {
      const copy = await LocalGame.create('realm', 'march', JSON.stringify(await sim.frame(0)))
      const r = await copy.frame(0)
      const q = new World(document.createElement('canvas'), catalog, r, 0, appearance('royal'))
      compare(w, q, desc)
      check([...w.models.keys()].sort(), [...q.models.keys()].sort(), 'buildings ' + desc)
      check(
        w.lights.map(p => p.at.toArray().join(',')).sort(),
        q.lights.map(p => p.at.toArray().join(',')).sort(),
        'windows ' + desc
      )
      q.dispose()
      copy.dispose()
    }
    for (const [kind, at] of [
      ['woodcutter', [-14, -5]],
      ['quarry', [-13, -15]],
      ['house', [-6.5, 0.5]],
      ['farm', [-11, 5]],
      ['mill', [-1, 4]],
      ['bakery', [-1, -8]],
      ['market', [-6, 6]],
      ['mine', [4, -10]],
      ['smithy', [5, 5]],
    ]) {
      await step({ type: 'build', kind, at })
      w.refresh(await sim.frame(300))
      if (kind === 'farm' || kind === 'smithy') await saved(kind)
    }
    await step({ type: 'demolish', site: 9 })
    await step({ type: 'demolish', site: 4 })
    await saved('demolished')
    await step({ type: 'build', kind: 'farm', at: [-11, 5] })
    await step({ type: 'build', kind: 'smithy', at: [5, 5] })
    await saved('rebuilt')
    await step({ type: 'street', at: [-18, -24], facing: 0, count: 3 })
    w.refresh(await sim.frame(400))
    const sideWindows = () => w.lights.filter(l => l.home.faces[0]?.userData.hit?.index === 10).length
    const closed = sideWindows()
    if (!closed) throw Error('House unfinished')
    await saved('joined')
    await step({ type: 'demolish', site: 11 })
    if (sideWindows() <= closed) throw Error('Side windows missing')
    await saved('split')
    await step({ type: 'street', at: [-15.5, -24], facing: 0, count: 1 })
    w.refresh(await sim.frame(400))
    if (sideWindows() !== closed) throw Error('Shared wall still has windows')
    await saved('rejoined')
    w.dispose()
    sim.dispose()
    for (const name of ['aue', 'forst']) {
      const match = await LocalGame.create('free', name)
      const board = await match.catalog(name)
      const pane = new World(document.querySelector('canvas'), board, await match.frame(0), 0, appearance('normal'))
      const state = await match.frame(0, { type: 'build', kind: 'tower', at: [4, -10] })
      pane.refresh(state)
      const fresh = new World(document.createElement('canvas'), board, state, 0, appearance('normal'))
      compare(pane, fresh, name)
      pane.dispose()
      fresh.dispose()
      match.dispose()
    }
  })
  if (faults.length) throw Error(faults.join('\n'))
} finally {
  await browser.close()
  await server.close()
}
