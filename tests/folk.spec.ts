import { test, expect, type Page } from '@playwright/test'
import lines from '../src/folk/lines.json' with { type: 'json' }
const patience = Number(process.env.PATIENCE || 1)

const button = (page: Page, id: string) => page.locator('[data-do="' + id + '"]:visible').first()
const spoken = new Map(lines.map(l => [l.text, l]))
const speech = (page: Page) => page.locator('#folk .speech')
const card = (page: Page) => page.locator('#folk .villager')

/** A town full of people, seen from close by. */
async function town(page: Page) {
  await page.goto('./')
  await expect(page.locator('#splash')).toBeHidden({ timeout: 60000 * patience })
  await button(page, 'dialog:restore').click({ timeout: 60000 * patience })
  await page.locator('#book-file').setInputFiles('docs/chroniken/Die-fuenf-Siegel.auen')
  await expect(page.locator('#arrival')).toBeHidden({ timeout: 60000 * patience })
  await expect(page.locator('#splash')).toBeHidden({ timeout: 60000 * patience })
  await page.keyboard.press('Space')
  await page.mouse.move(560, 380)
  for (let i = 0; i < 4; i++) await page.mouse.wheel(0, -260)
}
/** Somebody stands somewhere. Look for the hand cursor, as a player would. */
async function search(page: Page, avoid = ''): Promise<[number, number]> {
  const view = page.locator('#view')
  for (let round = 0; round < 3; round++)
    for (let y = 230; y < 560; y += 23)
      for (let x = 290 + ((y + round * 9) % 31); x < 930; x += 27) {
        await page.mouse.move(x, y)
        await page.evaluate(() => new Promise(r => requestAnimationFrame(() => requestAnimationFrame(r))))
        if (!(await view.getAttribute('data-folk'))) continue
        if (!avoid) return [x, y]
        await page.mouse.click(x, y)
        if (await card(page).locator('button').isVisible()) return [x, y]
      }
  throw Error('Niemand auf der Straße')
}

test('Leute · Anklicken, Sprüche, Karte, Geduld und Begleiten', async ({ page }) => {
  test.slow()
  const faults: string[] = []
  page.on('pageerror', e => faults.push(e.message))
  await town(page)
  const [x, y] = await search(page, 'animals')
  await expect(speech(page)).toBeVisible()
  const text = async () => (await speech(page).locator('p').textContent())!.trim()
  expect(spoken.has(await text())).toBe(true)
  const name = (await card(page).locator('b').textContent())!
  expect(name).toMatch(/^\S+ .+/)
  await expect(card(page).locator('q')).not.toBeEmpty()
  // The fourth knock in a row is one too many.
  for (let i = 0; i < 4; i++) await page.mouse.click(x, y)
  expect(await card(page).locator('b').textContent()).toBe(name)
  expect(spoken.get(await text())?.when).toEqual(['tired'])
  const follow = card(page).getByRole('button')
  if ((await follow.getAttribute('data-do')) === 'folk:follow') {
    await follow.click()
    await page.keyboard.press('Space')
    await expect(page.locator('#status')).toContainText('Bei ' + name)
    await page.keyboard.press('Escape')
    await expect(page.locator('#status')).not.toContainText('Bei ')
  }
  expect(faults).toEqual([])
})

test('Leute · Baupläne haben Vorrang vor Gesprächen', async ({ page }) => {
  test.slow()
  await town(page)
  const [x, y] = await search(page)
  await page.keyboard.press('b')
  await page.locator('#panel [data-do^="tool:"]:enabled').first().click()
  await expect(page.locator('#tools')).toBeVisible()
  await page.mouse.move(x + 1, y)
  await page.waitForTimeout(700)
  await expect(page.locator('#view')).not.toHaveAttribute('data-folk')
  await page.mouse.click(x, y)
  await expect(speech(page)).toBeHidden()
})

test('Leute · Ein Finger genügt', async ({ browser, baseURL }) => {
  test.slow()
  const page = await browser.newPage({ viewport: { width: 1024, height: 768 }, hasTouch: true, baseURL })
  try {
    await town(page)
    const [x, y] = await search(page)
    await page.mouse.move(5, 760)
    await page.touchscreen.tap(x + 6, y + 4)
    await expect(speech(page)).toBeVisible()
  } finally {
    await page.close()
  }
})
