import { test, expect, type Page } from '@playwright/test'
import type { State } from '../src/state'
const patience = Number(process.env.PATIENCE || 1)
const button = (page: Page, id: string) => page.locator('[data-do="' + id + '"]:visible').first()
/** One button walks through the three paces. */
async function pace(page: Page, to: 1 | 2 | 4) {
  const key = page.locator('[data-do="pace"]')
  for (let i = 0; i < 3 && !(await key.textContent())?.includes(String(to)); i++) await key.click()
  await expect(key).toContainText(String(to))
}
async function readSave(page: Page): Promise<State> {
  await button(page, 'dialog:menu').click()
  await button(page, 'dialog:restore').click()
  await button(page, 'save').click()
  await expect(page.locator('#shade')).toBeHidden()
  return page.evaluate(() => JSON.parse(localStorage.getItem('auenwacht.game.1')!))
}
async function ready(page: Page) {
  await expect(page.locator('#splash')).toBeHidden({ timeout: 45000 * patience })
  if (await page.locator('#arrival').isVisible()) {
    // The scenario tests below use the original river valley. New players
    // start in the much larger march, covered separately in realm.spec.ts.
    if (await page.locator('#arrival [data-do="enter"]').getByText('Weiterspielen').isVisible()) {
      await button(page, 'enter').click()
    } else {
      await button(page, 'dialog:new').click()
      await button(page, 'start:campaign').click()
    }
    await expect(page.locator('#arrival')).toBeHidden({ timeout: 45000 * patience })
    await expect(page.locator('#splash')).toBeHidden({ timeout: 45000 * patience })
  }
  await expect(page.locator('#dock .door')).toHaveCount(4)
}
test('WebAssembly, Bauen, Ausrüstung, Formation, Mauer und Spielstand', async ({ page }) => {
  const errors: string[] = []
  page.on('pageerror', err => errors.push(err.message))
  await page.goto('./')
  await ready(page)
  await button(page, 'door:build').click()
  await button(page, 'shelf:1').click()
  await page.locator('#panel [data-do="tool:smithy"]').click()
  await expect(page.locator('#tools')).toContainText('Schmiede')
  await page.keyboard.press('r')
  // An unoccupied meadow east of the castle, viewed from the opening camera.
  await page.mouse.click(759, 358)
  await expect(page.locator('#quest')).toContainText(/Schmiede im Bau|Wache ausrüsten/)
  await pace(page, 4)
  await expect(page.locator('#quest')).toContainText('Wache ausrüsten')
  await button(page, 'door:guard').click()
  await page.locator('[data-fold="muster"] summary').click()
  await page.locator('#panel [data-do="job:shield"]').click()
  const shield = page.locator('#panel .army-list [aria-label="Schild"]')
  await expect(shield.first()).toBeVisible()
  await shield.first().hover()
  await expect(page.locator('#tip.visible')).toHaveText('Schild')
  await button(page, 'troops').click()
  await button(page, 'form:wedge').click()
  await pace(page, 1)
  await page.mouse.click(840, 553, { button: 'right' })
  await button(page, 'close').click()
  await button(page, 'door:build').click()
  await button(page, 'shelf:3').click()
  await button(page, 'tool:timber').click()
  await page.mouse.move(816, 521)
  await page.mouse.down()
  await page.mouse.move(819, 467, { steps: 4 })
  await page.mouse.up()
  await expect(page.locator('#toast')).toContainText('Befestigung')
  await page.keyboard.press('Escape')
  await page.keyboard.press('Escape')
  const s = await readSave(page)
  expect(s.towns[0].buildings.some(b => b?.kind === 'smithy')).toBeTruthy()
  expect(s.towns[0].buildings.find(b => b?.kind === 'smithy')?.bearing).toBeCloseTo(Math.PI / 4, 4)
  expect(s.towns[0].walls.length).toBeGreaterThan(0)
  expect(s.squads.filter(u => !u.side).every(u => u.formation === 'wedge')).toBeTruthy()
  expect(s.squads.some(u => u.shield)).toBeTruthy()
  await button(page, 'dialog:menu').click()
  await button(page, 'dialog:new').click()
  await button(page, 'land:forst').click()
  await button(page, 'start:free').click()
  await expect(page.locator('#quest')).toContainText('Freies Spiel')
  await expect(page.locator('#realm')).toContainText('Königsforst')
  await button(page, 'dialog:menu').click()
  await button(page, 'dialog:restore').click()
  await button(page, 'load:0').click()
  await expect(page.locator('#realm')).toContainText('Flussaue')
  const restored = await readSave(page)
  expect(restored.towns[0].walls).toEqual(s.towns[0].walls)
  expect(restored.towns[0].buildings.find(b => b?.kind === 'smithy')?.bearing).toBeCloseTo(Math.PI / 4, 4)
  expect(restored.tick).toBeGreaterThanOrEqual(s.tick)
  expect(errors).toEqual([])
})

test('PWA behält Spiel, Engine und Schriften bei einem Offline-Neustart', async ({ page, context }) => {
  const requests: string[] = []
  const failures: string[] = []
  page.on('pageerror', err => failures.push(err.message))
  page.on('response', r => {
    if (r.status() >= 400) failures.push('HTTP ' + r.status() + ' ' + r.url())
  })
  await page.goto('./')
  await ready(page)
  await page.evaluate(async () => {
    await navigator.serviceWorker.ready
  })
  await page.waitForFunction(() => !!navigator.serviceWorker.controller)
  const manifest = await page.evaluate(async () => fetch('./manifest.webmanifest').then(r => r.json()))
  expect(manifest.display).toBe('standalone')
  expect(manifest.icons.some((i: { sizes: string }) => i.sizes === '512x512')).toBeTruthy()
  const s = await readSave(page)
  await context.setOffline(true)
  page.on('response', r => {
    if (r.fromServiceWorker()) requests.push(r.url())
  })
  await page.reload()
  await ready(page)
  await button(page, 'dialog:menu').click()
  await button(page, 'dialog:restore').click()
  await button(page, 'load:0').click()
  await ready(page)
  const next = await readSave(page)
  expect(next.tick).toBeGreaterThanOrEqual(s.tick)
  expect(requests.some(r => r.includes('.wasm'))).toBeTruthy()
  expect(requests.some(r => r.includes('.woff2'))).toBeTruthy()
  expect(failures).toEqual([])
})

test('iPad mit Schreibtischansicht · Wappen, Hochformat, Querformat und Hausbau', async ({
  browser,
  browserName,
  baseURL,
}) => {
  const ctx = await browser.newContext({
    hasTouch: true,
    viewport: { width: 820, height: 1180 },
    userAgent:
      'Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.0 Safari/605.1.15',
    baseURL,
  })
  await ctx.addInitScript(() => Object.defineProperty(navigator, 'platform', { value: 'MacIntel' }))
  try {
    const page = await ctx.newPage()
    await page.goto('./')
    await expect(page.locator('#splash')).toBeHidden({ timeout: 45000 * patience })
    await expect(page.locator('#herald')).toContainText('Auf dem iPad behalten')
    await button(page, 'dialog:install').tap()
    await expect(page.locator('#dialog')).toContainText('Zum Home-Bildschirm')
    await expect(page.locator('#dialog')).toContainText('Als Web-App öffnen')
    await expect(page.locator('#dialog')).not.toContainText('Für Mac laden')
    await button(page, 'dismiss').last().tap()
    await button(page, 'edition:later').tap()
    await expect(page.locator('#herald')).toBeEmpty()
    await ready(page)
    await button(page, 'door:build').tap()
    await expect(page.locator('#panel .tab')).toHaveCount(4)
    await expect(page.locator('#panel .ware')).toHaveCount(7)
    for (const viewport of [
      { width: 820, height: 1180 },
      { width: 1180, height: 820 },
    ]) {
      await page.setViewportSize(viewport)
      const outside = await page.evaluate(() =>
        [...document.querySelectorAll('#head,#dock,#panel,#dock button')].flatMap(e => {
          const r = e.getBoundingClientRect()
          return r.left < 0 || r.right > innerWidth || (e.id !== 'dock' && e.scrollWidth > e.clientWidth + 1)
            ? [[e.id || e.className, r.left, r.right, e.scrollWidth, e.clientWidth, innerWidth]]
            : []
        })
      )
      expect(outside).toEqual([])
    }
    await button(page, 'shelf:2').tap()
    // A long touch explains the plan without selecting it on release.
    const plan = button(page, 'tool:house')
    const box = (await plan.boundingBox())!
    const at = { x: box.x + box.width / 2, y: box.y + 32 }
    // Only Chromium can hold a real finger down.
    const finger = browserName === 'chromium' ? await page.context().newCDPSession(page) : null
    const touch = { pointerType: 'touch', isPrimary: true, bubbles: true, clientX: at.x, clientY: at.y }
    if (finger) await finger.send('Input.dispatchTouchEvent', { type: 'touchStart', touchPoints: [at] })
    else await plan.dispatchEvent('pointerdown', touch)
    await expect(page.locator('#tip.visible')).toHaveText('Vier Wohnplätze.')
    if (finger) await finger.send('Input.dispatchTouchEvent', { type: 'touchEnd', touchPoints: [] })
    else await plan.dispatchEvent('pointerup', touch)
    await expect(page.locator('#tools')).toBeHidden()
    await plan.tap()
    await expect(page.locator('#tools')).toContainText('Wohnhaus')
    // Landscape has the same opening projection scaled by the screen height.
    await page.touchscreen.tap(712, 367)
    await expect(button(page, 'build-here')).toBeVisible()
    await expect(button(page, 'build-here')).toBeInViewport()
    await button(page, 'turn').tap()
    await expect(button(page, 'build-here')).toBeInViewport()
    await button(page, 'build-here').tap()
    await expect(page.locator('#tools')).toBeHidden()
    const saved = await readSave(page)
    expect(saved.towns[0].buildings.at(-1)?.kind).toEqual('house')
    await button(page, 'door:build').tap()
    await button(page, 'shelf:3').tap()
    await button(page, 'tool:tower').tap()
    await button(page, 'close').tap()
    await expect(page.locator('#tools')).toBeHidden()
  } finally {
    await ctx.close()
  }
})

test('Im Königsforst die Banner finden, einen Trupp entsenden und wieder sammeln', async ({ page }) => {
  const faults: string[] = []
  page.on('pageerror', err => faults.push(err.message))
  await page.goto('./')
  await ready(page)
  await button(page, 'dialog:menu').click()
  await button(page, 'dialog:new').click()
  await button(page, 'land:forst').click()
  await button(page, 'start:skirmish').click()
  await expect(page.locator('#quest')).toContainText('Bannerwacht')
  await button(page, 'door:court').click()
  await page.locator('#panel [data-do="banner:0"]').last().click()
  await expect(page.locator('#panel')).toBeHidden()
  await button(page, 'door:guard').click()
  await page.locator('#panel .army-entry').first().click()
  await button(page, 'form:wedge').click()
  await pace(page, 4)
  await expect(button(page, 'take:0')).toBeEnabled({ timeout: 38000 * patience })
  // Orders are taken in a pause as well. Otherwise the company would have
  // arrived, or the match be lost, before a slow machine looks.
  await button(page, 'pause').click()
  await button(page, 'take:0').click()
  const s = await readSave(page)
  expect(s.mode).toBe('skirmish')
  expect(s.banners?.posts).toHaveLength(3)
  expect(s.squads.filter(u => u.side === 0 && u.path.length)).toHaveLength(1)
  await button(page, 'hold').click()
  await expect(button(page, 'hold')).toHaveClass(/lit/)
  await button(page, 'guard').click()
  await expect(button(page, 'guard')).toHaveClass(/lit/)
  expect(faults).toEqual([])
})

test('Schmied, Zinnen, Fallgitter und freier Durchgang', async ({ page }) => {
  const faults: string[] = []
  page.on('pageerror', err => faults.push(err.message))
  await page.goto('./')
  await ready(page)
  await button(page, 'dialog:menu').click()
  await button(page, 'dialog:new').click()
  await button(page, 'start:free').click()
  await expect(page.locator('#quest')).toContainText('Freies Spiel')
  await pace(page, 4)
  await button(page, 'door:build').click()
  await button(page, 'shelf:1').click()
  await button(page, 'tool:smithy').click()
  await page.mouse.click(759, 358)
  await button(page, 'door:court').click()
  await button(page, 'panel:castle').click()
  await button(page, 'job:keep').click()
  await button(page, 'shelf:3').click()
  await button(page, 'tool:timber').click()
  await page.mouse.move(816, 521)
  await page.mouse.down()
  await page.mouse.move(819, 467, { steps: 4 })
  await page.mouse.up()
  await expect(page.locator('#toast')).toContainText('Befestigung')
  await page.keyboard.press('Escape')
  await page.keyboard.press('Escape')
  const wall = page.locator('#panel.p-wall')
  // The palisade is raised off the main thread and stands a moment later.
  await expect(async () => {
    await page.mouse.click(818, 485)
    await expect(wall).toContainText('Palisade', { timeout: 2000 })
  }).toPass()
  await wall.getByRole('button', { name: 'Mit Stein ersetzen' }).click()
  await expect(wall).toContainText('Steinmauer')
  await wall.getByRole('button', { name: 'Tor einsetzen' }).click()
  await wall.getByRole('button', { name: 'Fallgitter' }).click()
  await expect(wall).toContainText('210 / 210')
  await wall.getByRole('button', { name: 'Tor öffnen' }).click()
  await expect(wall).toContainText('Alle dürfen passieren')
  await button(page, 'door:guard').click()
  await button(page, 'unit:3').click()
  await button(page, 'equip:3:mail').click()
  await button(page, 'station:0:3').click()
  await expect(page.locator('#panel')).toContainText('In Deckung')
  await expect(page.locator('#panel .stats [aria-label="Kettenhemd"]')).toBeVisible()
  const s = await readSave(page)
  expect(s.squads[2].station).toEqual(0)
  expect(s.squads[2].entrance).not.toBeNull()
  expect(s.squads[2].mail).toBeTruthy()
  expect(s.towns[0].walls.some(w => w.iron && w.open)).toBeTruthy()
  await button(page, 'withdraw:3').click()
  await expect(button(page, 'station:0:3')).toBeVisible()
  expect(faults).toEqual([])
})

test('Wölfe · Schar mit dem Finger auswählen, Weg verlängern und die Chronik aufschlagen', async ({
  browser,
  baseURL,
}) => {
  const page = await browser.newPage({ viewport: { width: 1180, height: 820 }, hasTouch: true, baseURL })
  try {
    await page.goto('./')
    await ready(page)
    await button(page, 'pause').tap()
    for (const act of ['door:guard', 'gather', 'unit:1', 'unit:2', 'gather:ready']) await button(page, act).tap()
    await page.locator('[data-fold="groups"] summary').tap()
    await button(page, 'assign:0').tap()
    await button(page, 'extend').tap()
    await expect(button(page, 'assign:0')).toHaveClass(/lit/)
    await page.touchscreen.tap(703, 365)
    await page.touchscreen.tap(758, 275)
    await button(page, 'attack').tap()
    await expect(page.locator('#panel h2')).toContainText('2 Trupps')
    const save = await readSave(page)
    for (const u of save.squads.filter(u => u.id === 1 || u.id === 2)) {
      expect(u.trail.length).toEqual(2)
      expect(u.trail[1].target?.kind).toEqual('castle')
      expect(u.trail[1].way.length).toBeGreaterThan(1)
    }
    await button(page, 'dialog:menu').tap()
    await button(page, 'dialog:restore').tap()
    await button(page, 'load:0').tap()
    await ready(page)
    await page.keyboard.press('7')
    await expect(page.locator('#panel h2')).toContainText('2 Trupps')
    await button(page, 'hold').tap()
    const saved = await readSave(page)
    expect(saved.squads.filter(u => u.id <= 2).every(u => u.holding && !u.trail.length)).toBe(true)
  } finally {
    await page.close()
  }
})
