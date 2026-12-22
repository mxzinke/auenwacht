import { test, expect, type Page } from '@playwright/test'
const patience = Number(process.env.PATIENCE || 1)

const button = (p: Page, id: string) => p.locator('[data-do="' + id + '"]:visible').first()

test('Zwei Briefe, zwei Burgen und ein gemeinsamer Ausgang ohne Vermittler', async ({ browser, baseURL }) => {
  test.skip(
    test.info().project.use.browserName !== 'chromium',
    'Zwischenablage, Berührung und Dateien nur über Chromium'
  )
  test.slow()
  const blue = await browser.newPage({ viewport: { width: 1060, height: 700 } })
  const red = await browser.newPage({
    viewport: { width: 960, height: 670 },
    permissions: ['clipboard-read', 'clipboard-write'],
  })
  const errors: string[] = []
  const other: string[] = []
  try {
    for (const p of [blue, red]) {
      p.on('pageerror', e => errors.push(e.message))
      p.on('request', r => {
        if (!r.url().startsWith(baseURL!) || r.method() !== 'GET') other.push(r.url())
      })
      await p.addInitScript(() => localStorage.setItem('auenwacht.settings.1', JSON.stringify({ quality: 'low' })))
      await p.goto(baseURL!)
      await expect(p.locator('#splash')).toBeHidden({ timeout: 45000 * patience })
      await button(p, 'dialog:lan').click()
    }
    await button(blue, 'dialog:invite').click()
    await button(blue, 'land:forst').click()
    await button(blue, 'rules:banner').click()
    await button(blue, 'truce:0').click()
    await button(blue, 'brief:write').click()
    await expect(blue.locator('.writ')).toContainText('Königsforst')
    const download = blue.waitForEvent('download')
    await button(blue, 'brief:save').click()
    const file = await download
    expect(file.suggestedFilename()).toEqual('Einladung-Auenwacht.txt')
    await button(red, 'dialog:answer').click()
    await red.getByLabel('Einladung', { exact: true }).fill('ungültig')
    await red.getByRole('button', { name: 'Antwort verfassen' }).click()
    await expect(red.locator('#toast')).toContainText('unleserlich')
    await red.locator('#letter-file').setInputFiles(await file.path())
    await expect(red.locator('.writ')).toContainText('Königsforst')
    await expect(red.locator('.writ')).toContainText('sogleich')
    await button(red, 'brief:copy').click()
    await expect(red.locator('#toast')).toContainText('Abschrift ist bereit')
    const reply = await red.evaluate(() => navigator.clipboard.readText())
    expect(reply.startsWith('Auenwacht:')).toBe(true)
    await blue.getByLabel('Antwort', { exact: true }).fill(reply)
    await blue.getByRole('button', { name: 'Antwort lesen' }).click()
    await Promise.all([blue, red].map(p => expect(p.locator('#dialog')).toBeHidden({ timeout: 45000 * patience })))
    await expect(blue.locator('#realm')).toContainText('Blau')
    await expect(red.locator('#realm')).toContainText('Rot')
    await button(red, 'dialog:menu').click()
    await red.locator('#dialog [data-do="rename:0"]').click()
    await red.locator('#castle-name').fill('Grünstein')
    await red.getByRole('button', { name: 'Namen besiegeln' }).click()
    await expect(red.locator('#stronghold')).toHaveText('Grünstein')
    await button(blue, 'door:court').click()
    await expect(blue.locator('#panel')).toContainText('Grünstein')
    await expect(blue.locator('#stronghold')).toHaveText('Hirschfels')
    for (const p of [red, blue]) {
      await button(p, 'door:guard').click()
      await button(p, 'troops').click()
      const form = p === blue ? 'form:wedge' : 'form:shield'
      await button(p, form).click()
      await expect(button(p, form)).toHaveClass(/lit/)
    }
    await button(blue, 'take:0').click()
    await button(red, 'close').click()
    await button(red, 'door:court').click()
    await button(red, 'surrender').click()
    await button(red, 'confirm-surrender').click()
    await expect(blue.locator('#dialog h2')).toHaveText('Sieg')
    await expect(red.locator('#dialog h2')).toHaveText('Niederlage')
    await button(red, 'leave').click()
    await expect(red.locator('#dialog .menu-top')).toBeVisible()
    await expect(blue.locator('#dialog h2')).toHaveText('Sieg')
    expect(errors).toEqual([])
    expect(other).toEqual([])
  } finally {
    await Promise.all([blue.close(), red.close()])
  }
})
