import { test, expect, type Page } from '@playwright/test'
const patience = Number(process.env.PATIENCE || 1)

const button = (page: Page, id: string) => page.locator('[data-do="' + id + '"]:visible').first()
// The bar redraws whenever the master builder has done his sums.
const press = (page: Page, id: string) => button(page, id).dispatchEvent('click')
const shown = (page: Page) => expect(page.locator('#splash')).toBeHidden({ timeout: 45000 * patience })
async function open(page: Page, book: string) {
  await page.goto('./')
  await shown(page)
  await button(page, 'dialog:restore').click()
  await page.locator('#book-file').setInputFiles('tests/chroniken/' + book + '.auen')
  await expect(page.locator('#arrival')).toBeHidden({ timeout: 45000 * patience })
}
/** A corner on the field, in parts of the window. */
async function corner(page: Page, x: number, y: number) {
  const size = page.viewportSize()!
  await page.mouse.click(Math.round(size.width * x), Math.round(size.height * y))
}

for (const phone of [false, true])
  test(
    'Stadtmauer' +
      (phone ? ' auf dem Handy' : '') +
      ' · Vorschlag, Holz oder Stein, selbst ziehen, zurück, schließen, bauen, anhalten',
    async ({ browser }) => {
      test.slow()
      const context = await browser.newContext(
        phone ? { viewport: { width: 390, height: 844 }, hasTouch: true, isMobile: true } : {}
      )
      const page = await context.newPage()
      const faults: string[] = []
      page.on('pageerror', err => faults.push(err.message))
      await open(page, 'Linde')
      await button(page, 'pause').click()
      await press(page, 'door:build')
      await press(page, 'shelf:3')
      await press(page, 'tool:ring')
      const bar = page.locator('#tools')
      // The master builder proposes a ring with gates at once.
      await expect(bar).toContainText(/\d+ Tore?/, { timeout: 30000 * patience })
      await expect(bar.locator('[data-do="ring:build"]')).toBeEnabled()
      await press(page, 'ring:stone')
      await expect(bar.locator('.wall-kinds .lit')).toHaveAttribute('aria-label', 'Aus Stein')
      await expect(bar).toContainText(/\d+ Tore?/, { timeout: 30000 * patience })
      await press(page, 'ring:timber')

      // By hand: corner by corner, one back, closed, changed, and back to the proposal.
      await press(page, 'ring:draw')
      await expect(bar).toContainText('Setzt Ecke um Ecke')
      await corner(page, 0.3, 0.3)
      await corner(page, 0.7, 0.3)
      await corner(page, 0.7, 0.62)
      await expect(bar).toContainText('Zurück zur ersten Ecke')
      await page.keyboard.press('Escape')
      await expect(bar).toContainText('Setzt Ecke um Ecke')
      await corner(page, 0.7, 0.6)
      await corner(page, 0.3, 0.6)
      await press(page, 'ring:close')
      await expect(bar.locator('[data-do="ring:open"]')).toBeVisible()
      await expect(bar.locator('[data-do="ring:draw"]')).toHaveCount(0)
      // Whatever the rules answer, the bar keeps inside the window.
      await page.waitForTimeout(3000)
      const box = (await bar.boundingBox())!
      expect(box.x + box.width).toBeLessThanOrEqual(page.viewportSize()!.width + 1)
      const reason = bar.locator('.ring-plan small')
      expect((await reason.boundingBox())!.height).toBeLessThanOrEqual(40)
      await press(page, 'ring:open')
      await expect(bar.locator('[data-do="ring:close"]')).toBeVisible()
      await press(page, 'ring:propose')
      await expect(bar).toContainText(/\d+ Tore?/, { timeout: 30000 * patience })

      await press(page, 'ring:build')
      await expect(bar).toContainText(/Noch \d+ Abschnitte/)
      await press(page, 'ring:halt')
      await expect(bar.locator('[data-do="ring:build"]')).toBeVisible()
      expect(faults).toEqual([])
      await context.close()
    }
  )
