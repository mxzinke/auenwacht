import { test, expect, type Page } from '@playwright/test'
import type { State } from '../src/state'

const button = (page: Page, id: string) => page.locator('[data-do="' + id + '"]:visible').first()
const shown = (page: Page) => expect(page.locator('#splash')).toBeHidden({ timeout: 45000 })
async function saved(page: Page) {
  await button(page, 'dialog:menu').click()
  await page.locator('#dialog [data-do="save"]').click()
  await expect(page.locator('#shade')).toBeHidden()
  return page.evaluate(() => JSON.parse(localStorage.getItem('auenwacht.game.1')!) as State)
}

test('Hirschmark · vom unbeschriebenen Lehen bis zur Rettung von Erlenheim', async ({ page }) => {
  test.setTimeout(210000)
  const faults: string[] = []
  page.on('pageerror', err => faults.push(err.message))
  await page.goto('./')
  await shown(page)
  await expect(page.locator('#arrival')).toContainText('Euer erstes Lehen')
  await expect(page.locator('#dock')).toBeHidden()
  expect(await page.evaluate(() => localStorage.getItem('auenwacht.auto.1'))).toBeNull()
  const name = page.locator('#inheritance')
  await button(page, 'inspire:inheritance').click()
  await expect(name).not.toHaveValue('Hirschfels')
  await name.fill('<a>Nebel</a>')
  await button(page, 'enter').click()
  await expect(page.locator('#toast')).toContainText('Buchstaben')
  await expect(page.locator('#arrival')).toBeVisible()
  await name.fill('Bärenfels am See')
  await name.press('Enter')
  await expect(page.locator('#stronghold')).toHaveText('Bärenfels am See')
  await button(page, 'pause').click()
  const first = await saved(page)
  expect(first.mode).toBe('realm')
  expect(first.land).toBe('march')
  expect(first.towns[0].buildings).toMatchObject([{ kind: 'castle', rank: 0, name: 'Bärenfels am See' }])
  expect(first.towns[0].buildings).toHaveLength(1)
  expect(first.squads.filter(u => !u.side)).toHaveLength(1)
  expect(first.realm?.visits).toHaveLength(28)
  await button(page, 'dialog:map').click()
  await expect(page.locator('#chart')).toBeVisible()
  await expect(page.locator('.atlas [data-do="home"]')).toContainText('Bärenfels am See')
  await expect(page.locator('.atlas .rumour').first()).toBeVisible()
  await button(page, 'dismiss').click()
  await button(page, 'suggest').click()
  await expect(page.locator('#tools')).toContainText('Forsthaus')
  await expect(button(page, 'build-here')).toBeEnabled()
  await button(page, 'build-here').click()
  await button(page, 'speed:4').click()
  await expect(page.locator('#quest')).toContainText('Steinbruch', { timeout: 35000 })
  await expect(page.locator('#quest')).toContainText('Erlenheim in Gefahr', { timeout: 60000 })
  await button(page, 'relief').click()
  await expect(page.locator('#quest')).not.toContainText('Erlenheim in Gefahr', { timeout: 84000 })
  await button(page, 'pause').click()
  const result = await saved(page)
  expect(result.realm?.rescued).toBe(1)
  expect(result.realm?.houses[0].trust).toBeGreaterThanOrEqual(2)
  expect(result.realm?.visits[0].visited).toBe(true)
  expect(result.towns[0].buildings[1]).toMatchObject({ kind: 'woodcutter' })
  await button(page, 'panel:castle').click()
  await button(page, 'rename:0').click()
  await page.locator('#castle-name').fill('Rosenhöhe')
  await page.getByRole('button', { name: 'Namen besiegeln' }).click()
  await expect(page.locator('#stronghold')).toHaveText('Rosenhöhe')
  await page.reload()
  await shown(page)
  await expect(page.locator('#arrival')).toContainText('Rosenhöhe')
  await button(page, 'enter').click()
  await expect(page.locator('#stronghold')).toHaveText('Rosenhöhe')
  await button(page, 'dialog:help').click()
  await expect(page.locator('.writ')).toContainText('Gegeben zu Rosenhöhe')
  expect(faults).toEqual([])
})

test('Windrose · Pfeile, Norden, rechte Maustaste, Tasten und zwei Finger', async ({ browser, baseURL }) => {
  const p = await browser.newPage({ viewport: { width: 1024, height: 768 }, hasTouch: true, baseURL })
  const yaw = () => p.locator('#needle').evaluate(el => parseFloat(el.style.transform.slice(7)))
  try {
    await p.goto('./')
    await shown(p)
    await button(p, 'enter').tap()
    await button(p, 'pause').tap()
    await button(p, 'orbit:north').tap()
    await expect.poll(yaw).toBeCloseTo(0, 2)
    await button(p, 'orbit:left').tap()
    await expect.poll(yaw).toBeCloseTo(-Math.PI / 6, 2)
    await button(p, 'orbit:right').tap()
    await expect.poll(yaw).toBeCloseTo(0, 2)
    await p.mouse.move(411, 332)
    await p.mouse.down({ button: 'right' })
    await p.mouse.move(600, 415, { steps: 4 })
    await p.mouse.up({ button: 'right' })
    await expect.poll(yaw).toBeLessThan(-1)
    await p.keyboard.press('n')
    await expect.poll(yaw).toBeCloseTo(0, 2)
    await p.keyboard.down('e')
    await expect.poll(yaw, { intervals: [70, 120, 150] }).toBeGreaterThan(0.1)
    await p.keyboard.up('e')
    await button(p, 'orbit:north').tap()
    await expect.poll(yaw).toBeCloseTo(0, 2)
    const session = await p.context().newCDPSession(p)
    await session.send('Input.dispatchTouchEvent', {
      type: 'touchStart',
      touchPoints: [
        { x: 412, y: 384, id: 1 },
        { x: 612, y: 384, id: 2 },
      ],
    })
    for (let i = 1; i <= 8; i++) {
      const x = Math.cos(i * 0.135) * 100,
        y = Math.sin(i * 0.135) * 100
      await session.send('Input.dispatchTouchEvent', {
        type: 'touchMove',
        touchPoints: [
          { x: 512 - x, y: 384 - y, id: 1 },
          { x: 512 + x, y: 384 + y, id: 2 },
        ],
      })
    }
    await session.send('Input.dispatchTouchEvent', { type: 'touchEnd', touchPoints: [] })
    await expect.poll(yaw).toBeCloseTo(1.08, 2)
    await p.setViewportSize({ width: 820, height: 1180 })
    await expect(button(p, 'orbit:north')).toBeInViewport()
    await button(p, 'orbit:north').tap()
    await expect.poll(yaw).toBeCloseTo(0, 2)
    await expect(p.locator('#panel')).toBeHidden()
  } finally {
    await p.close()
  }
})

test('Das Gewand der Mark · vier Stufen und einzelne Wünsche behalten', async ({ page }) => {
  const faults: string[] = []
  page.on('pageerror', e => faults.push(e.message))
  page.on('console', m => {
    if (m.type() === 'error' && /WebGL|shader/i.test(m.text())) faults.push(m.text())
  })
  await page.setViewportSize({ width: 1024, height: 768 })
  await page.goto('./')
  await shown(page)
  await button(page, 'dialog:menu').click()
  await page.locator('#dialog [data-do="dialog:view"]').click()
  const width = () => page.locator('#view').evaluate((el: HTMLCanvasElement) => el.width)
  await button(page, 'quality:low').click()
  const simple = await width()
  await button(page, 'quality:royal').click()
  await expect.poll(width).toBeGreaterThan(simple * 1.6)
  await button(page, 'detail:flora:2').click()
  await button(page, 'detail:shade:1').click()
  await expect(page.locator('#dialog')).toContainText('Nach Eurem Belieben')
  await page.reload()
  await shown(page)
  await button(page, 'dialog:menu').click()
  await page.locator('#dialog [data-do="dialog:view"]').click()
  for (const [k, v] of Object.entries({ flora: 2, shade: 1, craft: 3, distance: 3, water: 3, clarity: 3 }))
    await expect(button(page, 'detail:' + k + ':' + v)).toHaveClass(/lit/)
  expect(faults).toEqual([])
})
