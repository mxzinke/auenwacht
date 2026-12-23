import { test, expect, type Page } from '@playwright/test'
import { createServer } from 'node:http'
import { once } from 'node:events'
import { readFile } from 'node:fs/promises'
import { extname, resolve, sep } from 'node:path'
const patience = Number(process.env.PATIENCE || 1)

const action = (p: Page, id: string) => p.locator('[data-do="' + id + '"]:visible').first()
const shown = (p: Page) => expect(p.locator('#splash')).toBeHidden({ timeout: 45000 * patience })

test('Herold empfiehlt die passende Ausgabe und merkt sich die Entscheidung', async ({ page }) => {
  await page.goto('./')
  await shown(page)
  await action(page, 'dialog:install').click()
  const modal = page.locator('#dialog')
  await expect(modal.getByText('Für Linux laden')).toHaveAttribute(
    'href',
    /releases\/latest\/download\/Auenwacht-Linux-amd64.deb$/
  )
  await expect(modal.getByText('Für Mac laden')).toHaveAttribute(
    'href',
    /releases\/latest\/download\/Auenwacht-Mac.zip$/
  )
  await expect(modal).toContainText('kein Siegel von Apple')
  await action(page, 'dismiss').click()
  await action(page, 'edition:later').click()
  await expect(page.locator('#herald')).toBeEmpty()
  await page.reload()
  await shown(page)
  await expect(page.locator('#herald')).toBeEmpty()
  await action(page, 'enter').click()
  await action(page, 'dialog:menu').click()
  await action(page, 'dialog:about').click()
  await expect(modal.locator('[data-do="dialog:install"]')).toBeVisible()
})

test('Auf dem iPad verstummt die Empfehlung nach dem Einzug', async ({ browser, baseURL }) => {
  const page = await browser.newPage({ viewport: { width: 1024, height: 768 }, hasTouch: true, baseURL })
  try {
    await page.addInitScript(() => {
      Object.defineProperty(navigator, 'platform', { value: 'MacIntel' })
      Object.defineProperty(navigator, 'standalone', { value: true })
    })
    await page.goto('./')
    await shown(page)
    await expect(page.locator('#herald')).toBeEmpty()
    await action(page, 'enter').tap()
    await action(page, 'dialog:menu').tap()
    await action(page, 'dialog:about').tap()
    await expect(page.locator('#dialog [data-do="dialog:install"]')).toHaveCount(0)
    await expect(page.locator('#dialog [data-do="dialog:herald"]')).toBeVisible()
  } finally {
    await page.close()
  }
})

// Exercise a real registration at an isolated origin. Change only the build
// identity and entry page to simulate the next release, including a failed
// download and a second open tab. No install or activation events are mocked.
test('Einzug einer neuen Ausgabe erhält Chronik, zweite Tafel und Rückkehr ohne Netz', async ({ page, context }) => {
  test.skip(Boolean(process.env.DEMO_URL), 'Nur an einem eigens dafür errichteten Ort')
  test.slow()
  let edition = 'first'
  const types: Record<string, string> = {
    '.js': 'text/javascript',
    '.wasm': 'application/wasm',
    '.woff2': 'font/woff2',
    '.css': 'text/css',
    '.html': 'text/html; charset=utf-8',
    '.webmanifest': 'application/manifest+json',
    '.png': 'image/png',
    '.webp': 'image/webp',
    '.svg': 'image/svg+xml',
  }
  const server = createServer(async (req, res) => {
    const path = new URL(req.url!, 'http://localhost').pathname
    const name = path.slice('/auenwacht/'.length) || 'index.html'
    const file = resolve('dist', name)
    if (!path.startsWith('/auenwacht/') || !file.startsWith(resolve('dist') + sep)) {
      res.writeHead(404).end()
      return
    }
    if (name === 'second.html') {
      res.writeHead(200, { 'Content-Type': 'text/html' }).end('<!doctype html><p>Rotenfels</p>')
      return
    }
    try {
      if (edition === 'missing' && name === 'icon-192.png') {
        res.writeHead(503).end()
        return
      }
      let body: Buffer | string = await readFile(file)
      if (name === 'index.html')
        body = body.toString().replace('<html lang="de">', '<html lang="de" data-trial="' + edition + '">')
      if (name === 'sw.js')
        body = body.toString().replace('const key=prefix+', "const key=prefix+'" + edition + "-'+")
      res.writeHead(200, { 'Content-Type': types[extname(name)] || 'text/plain', 'Cache-Control': 'no-store' })
      res.end(body)
    } catch {
      res.writeHead(404).end()
    }
  })
  server.listen(0, '127.0.0.1')
  await once(server, 'listening')
  const addr = server.address()
  if (!addr || typeof addr === 'string') throw Error()
  const base = 'http://127.0.0.1:' + addr.port + '/auenwacht/'
  await context.addInitScript(() => localStorage.setItem('auenwacht.blind', '1'))
  try {
    await page.goto(base)
    await shown(page)
    await page.waitForFunction(() => !!navigator.serviceWorker.controller)
    await expect(page.locator('html')).toHaveAttribute('data-trial', 'first')
    await action(page, 'dialog:new').click()
    await action(page, 'land:forst').click()
    await action(page, 'start:free').click()
    await expect(page.locator('#realm')).toContainText('Königsforst')
    await action(page, 'pause').click()
    edition = 'missing'
    // The failed install must leave the active edition alone.
    await page.evaluate(async () => {
      const r = await navigator.serviceWorker.ready
      await r.update()
      const i = r.installing
      if (i && i.state !== 'redundant')
        await new Promise<void>(yes =>
          i.addEventListener('statechange', () => {
            if (i.state === 'redundant') yes()
          })
        )
    })
    await expect(page.locator('html')).toHaveAttribute('data-trial', 'first')
    await expect(page.locator('.crown.tidings')).toHaveCount(0)
    const second = await context.newPage()
    await second.goto(base + 'second.html')
    await page.bringToFront()
    edition = 'second'
    await page.evaluate(() => window.dispatchEvent(new Event('online')))
    await expect(page.locator('.crown.tidings')).toBeVisible({ timeout: 45000 * patience })
    await action(page, 'dialog:menu').click()
    await action(page, 'dialog:herald').click()
    await action(page, 'edition:adopt').click()
    await expect(page.locator('#toast')).toContainText('anderen Fenster')
    await expect(page.locator('html')).toHaveAttribute('data-trial', 'first')
    await second.close()
    await action(page, 'edition:adopt').click()
    await expect(page.locator('html')).toHaveAttribute('data-trial', 'second', { timeout: 45000 * patience })
    await shown(page)
    await expect(action(page, 'enter')).toContainText('Weiterspielen')
    await action(page, 'enter').click()
    await expect(page.locator('#realm')).toContainText('Königsforst')
    await expect(page.locator('#quest')).toContainText('Freies Spiel')
    expect((await page.evaluate(() => caches.keys())).filter(k => k.startsWith('auenwacht:'))).toHaveLength(1)
    await context.setOffline(true)
    await page.reload()
    await shown(page)
    await expect(page.locator('html')).toHaveAttribute('data-trial', 'second')
    await action(page, 'enter').click()
    await expect(page.locator('#realm')).toContainText('Königsforst')
  } finally {
    server.closeAllConnections()
    server.close()
  }
})
