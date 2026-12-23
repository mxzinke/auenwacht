import { test, expect, type Page } from '@playwright/test'
import type { State } from '../src/state'
const patience = Number(process.env.PATIENCE || 1)

const button = (page: Page, id: string) => page.locator('[data-do="' + id + '"]:visible').first()
const shown = (page: Page) => expect(page.locator('#splash')).toBeHidden({ timeout: 45000 * patience })
async function pace(page: Page, to: 1 | 2 | 4) {
  const key = page.locator('[data-do="pace"]')
  for (let i = 0; i < 3 && !(await key.textContent())?.includes(String(to)); i++) await key.click()
  await expect(key).toContainText(String(to))
}
async function saved(page: Page) {
  await button(page, 'dialog:menu').click()
  await button(page, 'dialog:restore').click()
  await page.locator('#dialog [data-do="save"]').click()
  await expect(page.locator('#shade')).toBeHidden()
  return page.evaluate(() => JSON.parse(localStorage.getItem('auenwacht.game.1')!) as State)
}
/** Chronicles written for these tests, a few minutes into the march. */
async function open(page: Page, book: string) {
  await page.goto('./')
  await shown(page)
  await button(page, 'dialog:restore').click()
  await page.locator('#book-file').setInputFiles('tests/chroniken/' + book + '.auen')
  await expect(page.locator('#arrival')).toBeHidden({ timeout: 45000 * patience })
}
/** Houses are chosen in the landscape. The tests take the same door as the
 * buttons of the guide and the letters. */
const visit = (page: Page, site: number) =>
  page.evaluate(site => {
    const door = document.createElement('button')
    door.dataset.do = 'site:' + site
    document.getElementById('hud')!.append(door)
    door.click()
    door.remove()
  }, site)

test('Stille Mark · in Ruhe bauen wählen, im selben Land bleiben und es sich später anders überlegen', async ({
  page,
}) => {
  test.slow()
  const faults: string[] = []
  page.on('pageerror', err => faults.push(err.message))
  await page.goto('./?land=4711')
  await shown(page)
  const choice = page.locator('.temper-choice')
  await expect(choice.locator('[aria-checked="true"]')).toHaveText('Burg und Fehde')
  await page.locator('#inheritance').fill('Lindenruh')
  await button(page, 'temper:1').click()
  await expect(choice.locator('[aria-checked="true"]')).toHaveText('In Ruhe bauen', { timeout: 45000 * patience })
  await expect(page.locator('#land-number')).toHaveValue('4 711')
  await expect(page.locator('#inheritance')).toHaveValue('Lindenruh')
  await button(page, 'enter').click()
  await button(page, 'pause').click()
  const state = await saved(page)
  expect(state.calm).toBe(true)
  expect(state.seed).toBe(4711)
  await button(page, 'dialog:menu').click()
  await expect(page.locator('#dialog')).toContainText('№ 4 711 · Stille Mark')
  // The book has never left the browser, and the menu says so.
  await expect(button(page, 'copy-book:-1')).toContainText('Noch keine Datei')
  const book = page.waitForEvent('download')
  await button(page, 'copy-book:-1').click()
  expect((await book).suggestedFilename()).toBe('Auenwacht-Lindenruh.auen')
  await expect(button(page, 'copy-book:-1')).toContainText('Zuletzt')
  await button(page, 'dialog:view').click()
  await button(page, 'ease').click()
  await expect(button(page, 'ease')).toHaveAttribute('aria-checked', 'false')
  await button(page, 'dismiss').click()
  expect((await saved(page)).calm).toBe(false)
  expect(faults).toEqual([])
})

test('Fehdebrief · Bildnis, Spruch, Forderung und eine kurze Antwort', async ({ page }) => {
  test.slow()
  const faults: string[] = []
  page.on('pageerror', err => faults.push(err.message))
  // The chronicle ends a few seconds before the messenger arrives.
  await open(page, 'Vor-der-Fehde')
  const letter = page.locator('#dialog .feud-letter')
  await expect(letter).toBeVisible({ timeout: 90000 * patience })
  await expect(letter.locator('.feud-face img')).toHaveAttribute('src', /_droht\.webp$/)
  await expect(letter.locator('blockquote')).not.toBeEmpty()
  await expect(letter.locator('.feud-facts')).toContainText('Ankunft')
  await expect(letter.locator('.feud-facts')).toContainText('Forderung')
  await expect(letter.locator('.feud-facts')).toContainText('Heer')
  await expect(letter.locator('[data-do="answer:pay"]')).toBeVisible()
  // An open letter stops the clock like any other.
  const facts = await letter.locator('.feud-facts').innerText()
  await page.waitForTimeout(1500)
  expect(await letter.locator('.feud-facts').innerText()).toBe(facts)
  expect(await letter.evaluate(el => el.scrollWidth - el.clientWidth)).toBeLessThan(2)
  await expect(letter.locator('.feud-facts')).toContainText('Wache')
  await letter.locator('[data-do="answer:gate"]').click()
  await expect(letter).toBeHidden()
  const chip = page.locator('.feud-chip')
  await expect(chip).toBeVisible()
  await expect(chip).toContainText(/rüstet zur Fehde|lagert an der Straße/)
  await button(page, 'pause').click()
  const state = await saved(page)
  expect(state.realm?.feuds.current?.defied).toBe(true)
  expect(state.realm?.feuds.current?.plan).toBe('gate')
  // The deadline stays in view beside an open page.
  await button(page, 'door:guard').click()
  await expect(chip).toBeInViewport()
  const [card, sheet] = [await chip.boundingBox(), await page.locator('#panel').boundingBox()]
  expect(card!.x).toBeGreaterThan(sheet!.x + sheet!.width)
  expect(faults).toEqual([])
})

test('Baumeister · drei Bildnisse, eine Ernennung und der Bau in Stufen', async ({ page }) => {
  test.slow()
  const faults: string[] = []
  page.on('pageerror', err => faults.push(err.message))
  await open(page, 'Glocken-ueber-dem-Tal')
  await button(page, 'pause').click()
  await button(page, 'door:court').click()
  await button(page, 'book:guide').click()
  await expect(page.locator('#panel')).toContainText('Glocken über dem Tal')
  await button(page, 'dialog:masters').click()
  const dialog = page.locator('#dialog')
  await expect(dialog.locator('article.master')).toHaveCount(3)
  await expect(dialog.locator('article.master img').first()).toHaveAttribute('src', /ulrich\.webp$/)
  await expect(dialog.locator('[data-do="appoint:0"] .stat')).toHaveAttribute('aria-label', 'Handgeld · 6 Taler')
  await dialog.locator('[data-do="appoint:0"]').click()
  await expect(dialog).toBeHidden()
  const state = await saved(page)
  expect(state.realm?.works.master).toBe(0)
  // With a master in service the guide offers a site again.
  await expect(page.locator('#panel [data-do="suggest"]')).toBeVisible()
  expect(faults).toEqual([])
})

test('Werkstatt · der Köhler brennt, was der Herr will, oder was der Meister meint', async ({ page }) => {
  test.slow()
  const faults: string[] = []
  page.on('pageerror', err => faults.push(err.message))
  await open(page, 'Glocken-ueber-dem-Tal')
  await button(page, 'pause').click()
  const before = await saved(page)
  const kiln = before.towns[0].buildings.findIndex(b => b?.kind === 'kiln')
  expect(kiln).toBeGreaterThan(0)
  await visit(page, kiln)
  const panel = page.locator('#panel')
  await expect(panel.locator('.recipes')).toBeVisible()
  await expect(button(page, 'craft:' + kiln + ':-1')).toHaveAccessibleName('Der Meister entscheidet')
  await expect(panel.locator('.recipe.automatic')).toContainText('bis')
  await button(page, 'craft:' + kiln + ':1').click()
  await expect(button(page, 'craft:' + kiln + ':1')).toHaveClass(/lit/)
  let state = await saved(page)
  expect(state.towns[0].buildings[kiln]?.craft).toBe(1)
  await visit(page, kiln)
  await button(page, 'craft:' + kiln + ':-1').click()
  await expect(button(page, 'craft:' + kiln + ':-1')).toHaveClass(/lit/)
  state = await saved(page)
  expect(state.towns[0].buildings[kiln]?.craft ?? null).toBeNull()
  expect(faults).toEqual([])
})

test('Vogt · für das Eisen schlägt er in jedem Land eine Eisenader vor', async ({ page }) => {
  test.slow()
  const faults: string[] = []
  page.on('pageerror', err => faults.push(err.message))
  // In this land copper lies nearer to the castle than iron.
  await page.goto('./?land=479183')
  await shown(page)
  await page.locator('#inheritance').fill('Erzfels')
  await button(page, 'enter').click()
  await button(page, 'pause').click()
  const state = await saved(page)
  state.realm!.chapter = 8
  state.towns[0].homes = 40
  state.towns[0].stock = state.towns[0].stock.map(() => 60)
  await button(page, 'dialog:menu').click()
  await button(page, 'dialog:restore').click()
  await page
    .locator('#book-file')
    .setInputFiles({ name: 'erz.auen', mimeType: 'text/plain', buffer: Buffer.from(JSON.stringify(state)) })
  await expect(page.locator('#shade')).toBeHidden({ timeout: 45000 * patience })
  await button(page, 'suggest').click()
  await expect(page.locator('#tools')).toContainText('Eisenbergwerk', { timeout: 20000 * patience })
  await expect(page.locator('#tools [data-do="build-here"]')).toBeEnabled()
  expect(faults).toEqual([])
})
