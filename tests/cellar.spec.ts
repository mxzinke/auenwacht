import { test, expect, type Page } from '@playwright/test'
const patience = Number(process.env.PATIENCE || 1)

const button = (page: Page, id: string) => page.locator('[data-do="' + id + '"]:visible').first()
const shown = (page: Page) => expect(page.locator('#splash')).toBeHidden({ timeout: 45000 * patience })
async function open(page: Page, book: string) {
  await page.goto('./')
  await shown(page)
  await button(page, 'dialog:restore').click()
  await page.locator('#book-file').setInputFiles('tests/chroniken/' + book + '.auen')
  await expect(page.locator('#arrival')).toBeHidden({ timeout: 45000 * patience })
}
const visit = (page: Page, site: number) =>
  page.evaluate(site => {
    const door = document.createElement('button')
    door.dataset.do = 'site:' + site
    document.getElementById('hud')!.append(door)
    door.click()
    door.remove()
  }, site)

test('Keller & Tuch · ein eigenes Fach, Hopfen und Wein nach der Jahreszeit, Schenke und Gestank', async ({
  page,
}) => {
  test.slow()
  const faults: string[] = []
  page.on('pageerror', err => faults.push(err.message))
  await open(page, 'Zunft')
  await button(page, 'pause').click()
  await button(page, 'door:build').click()
  await button(page, 'shelf:5').click()
  const tabs = page.locator('.shelf-top .tabs')
  await expect(tabs.locator('.active')).toHaveText('Keller & Tuch')
  // Each chain together: from the hop garden to the tap, from the sheep to the cloth.
  const names = await page.locator('.shelf .ware b').allInnerTexts()
  expect(names.slice(0, 3)).toEqual(['Hopfengarten', 'Brauhaus', 'Schenke'])
  expect(names).toContain('Weberei')
  await button(page, 'shelf:1').click()
  expect(await page.locator('.shelf .ware').count()).toBeLessThanOrEqual(6)
  await button(page, 'close').click()

  const panel = page.locator('#panel')
  await visit(page, 47)
  await expect(panel).toContainText('Ruht bis zum Sommer')
  await expect(panel).toContainText('Sommer 1 · Herbst 5')
  await expect(panel).toContainText('Südhang')
  await visit(page, 43)
  await expect(panel).toContainText('Jetzt je Fuhre')
  await visit(page, 45)
  await expect(panel).toContainText(/Heute (fließt|bleibt)/)
  await expect(panel).toContainText('Gäste')
  await visit(page, 46)
  await expect(panel).toContainText('zu nah')
  await visit(page, 40)
  await expect(panel).toContainText(/Am Wasser|Fern vom Wasser/)
  expect(faults).toEqual([])
})

test('Umtrunk · zwanzig Fass Bier ins Lager, das Heer ist danach angeheitert', async ({ page }) => {
  test.slow()
  const faults: string[] = []
  page.on('pageerror', err => faults.push(err.message))
  await open(page, 'Fehde-mit-Bier')
  const letter = page.locator('#dialog .feud-letter')
  await expect(letter).toBeVisible({ timeout: 90000 * patience })
  const toast = letter.locator('[data-do="answer:toast:beer"]')
  await expect(toast).toContainText('20 Fass Bier schicken')
  await expect(toast).toBeEnabled()
  await toast.click()
  // A present is no answer: the letter stays and the host is merry.
  await expect(letter.locator('.feud-facts')).toContainText('angeheitert')
  await expect(letter.locator('[data-do^="answer:toast"]')).toHaveCount(0)
  await expect(letter.locator('[data-do="answer:defy"]')).toBeVisible()
  await letter.locator('[data-do="answer:defy"]').click()
  await expect(page.locator('#quest .feud-chip')).toContainText('angeheitert')
  expect(faults).toEqual([])
})
