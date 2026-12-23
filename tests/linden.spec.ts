import { test, expect, type Page } from '@playwright/test'
const patience = Number(process.env.PATIENCE || 1)

const button = (page: Page, id: string) => page.locator('[data-do="' + id + '"]:visible').first()
// The tree redraws while time runs. A plain click event is enough for the HUD.
const press = (page: Page, id: string) => button(page, id).dispatchEvent('click')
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

test('Linde · ein Ast, große Blätter, ein Siegel mit zwei Briefen und danach die Meisterschilder', async ({
  page,
}) => {
  test.slow()
  const faults: string[] = []
  page.on('pageerror', err => faults.push(err.message))
  await open(page, 'Linde')
  // This chronicle already holds rank 2. The engine refreshes the old
  // title on the first standing update, which can fall after the click.
  await expect(page.locator('#realm')).toHaveText('Freiherr')
  await button(page, 'pause').click()
  // A small door in the bar, with a dot for news. Nothing opens by itself.
  const door = page.locator('#tempo .linden-door')
  await expect(door).toBeVisible()
  await expect(door.locator('.news')).toHaveCount(1)
  await expect(page.locator('#dialog.d-linden')).toHaveCount(0)
  await press(page, 'dialog:linden')
  const tree = page.locator('#dialog.d-linden .linden-tree')
  await expect(tree).toBeVisible()
  await expect(tree.locator('.plaque')).toContainText('Freiherr')
  // Thirty leaves on six boughs, six more on the ground. Hidden ones keep their secret.
  await expect(tree.locator('.leaf')).toHaveCount(36)
  const withered = tree.locator('.leaf.withered')
  expect(await withered.count()).toBe(4)
  await expect(withered.first()).toContainText('?')
  await expect(tree.locator('.leaf.gold')).toHaveCount(5)

  await press(page, 'bough:2')
  const side = page.locator('#dialog .linden-bough')
  await expect(side).toContainText('Berg & Feuer')
  await expect(side).toContainText('3 von 5 Blättern')
  await press(page, 'leaf:13')
  const card = side.locator('.leaf-card')
  await expect(card).toContainText(/\d+ von \d+/)
  await expect(card.locator('[data-do^="site:"], [data-do^="build-at:"]')).toHaveCount(1)

  // Three leaves hang a seal on the bough: two parchments, gain and price.
  await press(page, 'charter:3')
  const charter = page.locator('#dialog.d-charter')
  await expect(charter).toBeVisible()
  await expect(charter.locator('.parchment')).toHaveCount(2)
  await expect(charter.locator('.gain')).toHaveCount(2)
  await expect(charter.locator('.price')).toHaveCount(2)
  await expect(charter).toContainText('2 von 3 Briefen vergeben')
  await expect(charter).toContainText('10 Taler')
  await press(page, 'bestow:3:0')
  await expect(page.locator('#dialog.d-linden')).toBeVisible()
  await expect(side).toContainText('Zunftbrief:')
  const trust = side.locator('[data-do="trust:3"]')
  await expect(trust).toHaveAttribute('aria-checked', 'false')
  await press(page, 'trust:3')
  await expect(side.locator('[data-do="trust:3"]')).toHaveAttribute('aria-checked', 'true')
  // The last letter is given: no seal asks any more, and the dot is gone.
  await expect(tree.locator('.seal.ready')).toHaveCount(0)
  await press(page, 'dismiss')
  await expect(door.locator('.news')).toHaveCount(0)
  expect(faults).toEqual([])
})

test('Meister · Lieferungen bis zum Schild, Preis, Umbau und ein Zeichen am Namen', async ({ page }) => {
  test.slow()
  const faults: string[] = []
  page.on('pageerror', err => faults.push(err.message))
  await open(page, 'Linde')
  await button(page, 'pause').click()
  const panel = page.locator('#panel')
  await visit(page, 19)
  await expect(panel.locator('h2 .master-sign')).toHaveCount(1)
  await visit(page, 36)
  await expect(panel.locator('.master-way')).toContainText('Noch 10 Lieferungen bis zum Meister')
  await visit(page, 46)
  const sign = panel.locator('[data-do="refine:46"]')
  await expect(sign).toHaveAccessibleName('Meisterschild aushängen')
  await expect(sign.locator('.cost')).toBeVisible()
  await sign.dispatchEvent('click')
  await expect(panel.locator('.spread').first()).toContainText('Umbau zum Meisterbetrieb')
  expect(faults).toEqual([])
})

test('Speicher und Hunger · voll ist voll, drei Auswege, und wer fortzog, kommt wieder', async ({ page }) => {
  test.slow()
  const faults: string[] = []
  page.on('pageerror', err => faults.push(err.message))
  await open(page, 'Hunger')
  await button(page, 'pause').click()
  const card = page.locator('#quest .hunger-card')
  await expect(card).toBeVisible()
  await expect(card).toContainText('Not im Ort')
  // Short rations, the market and the lake, later the forest as well.
  await expect(card.locator('button')).toHaveCount((await card.locator('[data-do="build-at:hunter"]').count()) + 3)
  await press(page, 'serve:fare:0')
  await expect(card.locator('[data-do="serve:fare:0"]')).toBeDisabled()
  // The third way goes straight to a good place for the hut.
  const panel = page.locator('#panel')
  await card.locator('[data-do="build-at:fisher"]').dispatchEvent('click')
  await expect(page.locator('#tools')).toContainText('Fischer')
  await page.keyboard.press('Escape')
  await visit(page, 44)
  await expect(panel.locator('.spread').first()).toContainText('Verlassen')
  await expect(panel).toContainText('Mahlzeiten zurück')

  await open(page, 'Voll')
  await button(page, 'pause').click()
  await expect(page.locator('#inventory .stock.full').first()).toBeVisible()
  await press(page, 'stores')
  const stores = page.locator('#stores')
  await expect(stores.locator('.fill.brim').first()).toBeAttached()
  await expect(stores.locator('.room')).toContainText('200 je Ware')
  await press(page, 'stores')
  await visit(page, 9)
  await expect(panel.locator('.spread').first()).toContainText('Lager voll')
  await expect(panel.locator('[data-do="build-at:barn"]')).toBeDisabled()
  await expect(panel.locator('[data-do="panel:trade"]')).toBeEnabled()
  await press(page, 'door:folk')
  await expect(panel.locator('.meals')).toContainText('Mahlzeiten')
  expect(faults).toEqual([])
})
