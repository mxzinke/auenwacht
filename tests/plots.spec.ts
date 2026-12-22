import { test, expect, type Page } from '@playwright/test'
import type { State } from '../src/state'
const patience = Number(process.env.PATIENCE || 1)

const button = (page: Page, id: string) => page.locator('[data-do="' + id + '"]:visible').first()
const shown = (page: Page) => expect(page.locator('#splash')).toBeHidden({ timeout: 45000 * patience })
/** Each chronicle ends a moment before its piece of mischief begins. */
async function open(page: Page, book: string) {
  await page.goto('./')
  await shown(page)
  await button(page, 'dialog:restore').click()
  await page.locator('#book-file').setInputFiles('tests/chroniken/' + book + '.auen')
  await expect(page.locator('#arrival')).toBeHidden({ timeout: 45000 * patience })
}
async function saved(page: Page) {
  await button(page, 'dialog:menu').click()
  await button(page, 'dialog:restore').click()
  await page.locator('#dialog [data-do="save"]').click()
  await expect(page.locator('#shade')).toBeHidden()
  return page.evaluate(() => JSON.parse(localStorage.getItem('auenwacht.game.1')!) as State)
}
const visit = (page: Page, site: number) =>
  page.evaluate(site => {
    const door = document.createElement('button')
    door.dataset.do = 'site:' + site
    document.getElementById('hud')!.append(door)
    door.click()
    door.remove()
  }, site)

test('Fässer · der Händler fragt einmal, verrät nichts und wartet auf eine Antwort', async ({ page }) => {
  test.slow()
  const faults: string[] = []
  page.on('pageerror', err => faults.push(err.message))
  await open(page, 'Fass-am-Tor')
  const letter = page.locator('#dialog .plot-letter')
  await expect(letter).toBeVisible({ timeout: 90000 * patience })
  await expect(letter.locator('.feud-face img')).toHaveAttribute('src', /fass\.webp$/)
  await expect(letter.locator('blockquote')).not.toBeEmpty()
  await expect(letter.locator('.feud-facts')).toContainText('Torwache')
  await expect(letter).not.toContainText(/ehrlich|Schwindler|Räuber/)
  for (const n of [0, 1, 2]) await expect(letter.locator('[data-do="parley:' + n + '"]')).toBeVisible()
  // Enter must not let anybody in by accident.
  await expect(letter.locator('[data-do="dismiss"]')).toBeFocused()
  const look = letter.locator('[data-do="parley:1"]')
  if (await look.isDisabled()) {
    await expect(look).toHaveAttribute('data-tip', 'Kein Trupp steht am Tor.')
    await expect(look.locator('.short')).toHaveText('0/1')
  }
  // The clock stands still while he waits at the table.
  const before = await letter.locator('.feud-facts').innerText()
  await page.waitForTimeout(1500)
  expect(await letter.locator('.feud-facts').innerText()).toBe(before)
  await letter.locator('[data-do="dismiss"]').click()
  await expect(page.locator('#shade')).toBeHidden()
  const chip = page.locator('#quest .plot-chip.plot-casks')
  await expect(chip).toBeVisible()
  await expect(page.locator('#quest .feud-chip')).toHaveCount(1)
  // Later means later: the letter waits behind its chip and does not jump up again.
  await page.waitForTimeout(2000)
  await expect(page.locator('#shade')).toBeHidden()
  await chip.click()
  await expect(letter).toBeVisible()
  await letter.locator('[data-do="parley:2"]').click()
  await expect(page.locator('#shade')).toBeHidden()
  await expect(chip).toHaveCount(0)
  const state = await saved(page)
  expect(state.realm!.plots.current).toBeNull()
  expect(faults).toEqual([])
})

test('Lösegeld · Kunz schreibt, Ihr wartet ab, der Preis fällt und er sagt es selbst', async ({ page }) => {
  test.slow()
  const faults: string[] = []
  page.on('pageerror', err => faults.push(err.message))
  await open(page, 'Kunz-hat-den-Baumeister')
  const letter = page.locator('#dialog .plot-letter')
  await expect(letter).toBeVisible({ timeout: 90000 * patience })
  await expect(letter.locator('.feud-face img')).toHaveAttribute('src', /kunz_droht\.webp$/)
  await expect(letter.locator('.feud-facts')).toContainText('Gefangen')
  await expect(letter.locator('.feud-facts')).toContainText('Lösegeld')
  await expect(letter.locator('[data-do="parley:0"]')).toContainText('Zahlen')
  await expect(letter.locator('[data-do="plot-free"]')).toBeVisible()
  await expect(letter.locator('[data-do="plot-wait"]')).toBeFocused()
  await letter.locator('[data-do="plot-wait"]').click()
  await expect(page.locator('#shade')).toBeHidden()
  await expect(page.locator('#toast')).toContainText('schief')
  const chip = page.locator('#quest .plot-chip.plot-hostage')
  await expect(chip).toContainText('19 Taler')
  await chip.click()
  await expect(letter).toBeVisible()
  await letter.locator('[data-do="plot-free"]').click()
  await expect(page.locator('#shade')).toBeHidden()
  // Four coins less after a while, and Kunz says so in a bubble, recording or not.
  await expect(chip).toContainText('15 Taler', { timeout: 120000 * patience })
  await expect(page.locator('#quest .plot-word')).toContainText('Kunz')
  expect(faults).toEqual([])
})

test('Diebe und Feuer · nichts zeigt sich, bevor jemand sie sieht, dann höchstens zwei Zeichen', async ({ page }) => {
  test.slow()
  const faults: string[] = []
  page.on('pageerror', err => faults.push(err.message))
  await open(page, 'Diebe-am-Werk')
  await page.waitForTimeout(2500)
  await button(page, 'pause').click()
  const quiet = await saved(page)
  if (quiet.realm!.plots.current && !quiet.realm!.plots.current.seen)
    await expect(page.locator('#quest .plot-chip')).toHaveCount(0)
  await button(page, 'pause').click()
  const thieves = page.locator('#quest .plot-chip.plot-thieves')
  await expect(thieves).toBeVisible({ timeout: 120000 * patience })
  await expect(thieves).toContainText('Diebe')
  expect(await page.locator('#quest .feud-chip').count()).toBeLessThanOrEqual(2)
  await thieves.click()

  await open(page, 'Feuer-in-der-Pulvermuehle')
  const fire = page.locator('#quest .plot-chip.plot-fire')
  await expect(fire).toBeVisible({ timeout: 60000 * patience })
  await expect(fire.locator('.heat')).toBeVisible()
  await expect(fire).toHaveAttribute('data-tip', 'Ein Trupp in der Nähe löscht mit.')
  // On a slow machine the roof may be saved, or gone, before the page is read.
  await button(page, 'pause').click()
  // The chip redraws with the heat. A plain click event is enough.
  await fire.dispatchEvent('click')
  await visit(page, 39)
  await expect(page.locator('#panel .spread').first()).toContainText('Es brennt')
  expect(faults).toEqual([])
})
