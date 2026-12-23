import { test, expect, type Page } from '@playwright/test'
import type { State } from '../src/state'
const patience = Number(process.env.PATIENCE || 1)

const button = (page: Page, id: string) => page.locator('[data-do="' + id + '"]:visible').first()
const shown = (page: Page) => expect(page.locator('#splash')).toBeHidden({ timeout: 45000 * patience })
/** One button walks through the three paces. */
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

test('Hirschmark · vom unbeschriebenen Lehen bis zur Rettung von Erlenheim', async ({ page }) => {
  test.slow()
  const faults: string[] = []
  page.on('pageerror', err => faults.push(err.message))
  await page.goto('./?land=0')
  await shown(page)
  await expect(page.locator('#arrival')).toContainText('Der Winter ist vorüber')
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
  // Only what already matters is on the table.
  await expect(page.locator('#dock .door')).toHaveCount(1)
  await expect(page.locator('#quest')).toContainText('Willkommen auf Bärenfels am See')
  await expect(page.locator('#day')).toContainText(/[12]\. März 1404/)
  await page.keyboard.press('m')
  await expect(page.locator('#chart')).toBeVisible()
  await expect(page.locator('.atlas [data-do="home"]')).toContainText('Bärenfels am See')
  await expect(page.locator('.atlas .rumour').first()).toBeVisible()
  await button(page, 'dismiss').click()
  await button(page, 'suggest').click()
  await expect(page.locator('#tools')).toContainText('Forsthaus')
  await expect(button(page, 'build-here')).toBeEnabled()
  await button(page, 'build-here').click()
  await pace(page, 4)
  await expect(page.locator('#quest')).toContainText('Steinbruch', { timeout: 35000 * patience })
  await expect(page.locator('#quest')).toContainText('Erlenheim in Gefahr', { timeout: 110000 * patience })
  // The steward has already called the watch.
  await expect(page.locator('#quest')).toContainText(/Die Wache ist unterwegs|Der Vogt ruft die Wache/)
  await expect(page.locator('#quest')).not.toContainText('Erlenheim in Gefahr', { timeout: 84000 * patience })
  await button(page, 'pause').click()
  const result = await saved(page)
  expect(result.realm?.rescued).toBe(1)
  expect(result.realm?.houses[0].trust).toBeGreaterThanOrEqual(2)
  expect(result.realm?.visits[0].visited).toBe(true)
  expect(result.towns[0].buildings[1]).toMatchObject({ kind: 'woodcutter' })
  await expect(button(page, 'door:guard')).toBeVisible()
  await button(page, 'door:court').click()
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
  await page.keyboard.press('F1')
  await expect(page.locator('.writ')).toContainText('Gegeben zu Rosenhöhe')
  expect(faults).toEqual([])
})

test('Anderes Land · erkunden, eine Nummer eintragen und im selben Land weiterspielen', async ({ page }) => {
  test.slow()
  const faults: string[] = []
  page.on('pageerror', err => faults.push(err.message))
  await page.goto('./?land=4711')
  await shown(page)
  const number = page.locator('#land-number')
  const name = page.locator('#inheritance')
  await expect(number).toHaveValue('4 711')
  expect(await page.evaluate(() => location.search)).toBe('')
  const label = await page.locator('.land-choice label').textContent()
  await name.fill('Moorfels')
  await button(page, 'explore').click()
  await expect(number).not.toHaveValue('4 711', { timeout: 45000 * patience })
  await expect(name).toHaveValue('Moorfels')
  await number.fill('4711')
  await number.press('Enter')
  await expect(number).toHaveValue('4 711', { timeout: 45000 * patience })
  await expect(page.locator('.land-choice label')).toHaveText(label!)
  await expect(name).toHaveValue('Moorfels')
  await button(page, 'enter').click()
  await button(page, 'suggest').click()
  await expect(page.locator('#tools')).toContainText('Forsthaus')
  await button(page, 'build-here').click()
  await button(page, 'pause').click()
  const first = await saved(page)
  expect(first.seed).toBe(4711)
  expect(first.towns[0].buildings[1]).toMatchObject({ kind: 'woodcutter', rich: true })
  await button(page, 'dialog:menu').click()
  await expect(page.locator('#dialog')).toContainText('№ 4 711')
  await page.reload()
  await shown(page)
  await expect(number).toBeHidden()
  await button(page, 'enter').click()
  const again = await saved(page)
  expect(again.seed).toBe(4711)
  expect(again.towns[0].buildings).toHaveLength(2)
  expect(again.realm?.visits).toHaveLength(28)
  expect(faults).toEqual([])
})

test('Windrose · Pfeile, Norden, rechte Maustaste, Tasten und zwei Finger', async ({ browser, baseURL }) => {
  test.skip(
    test.info().project.use.browserName !== 'chromium',
    'Zwischenablage, Berührung und Dateien nur über Chromium'
  )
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

test('Das Gewand der Mark · vier Stufen und ein Maler, der mitdenkt', async ({ page }) => {
  const faults: string[] = []
  page.on('pageerror', e => faults.push(e.message))
  page.on('console', m => {
    if (m.type() === 'error' && /WebGPU|WGSL|shader/i.test(m.text())) faults.push(m.text())
  })
  // Small enough for a renderer without a graphics card.
  await page.setViewportSize({ width: 760, height: 560 })
  await page.goto('./')
  await shown(page)
  await button(page, 'dialog:view').click()
  await expect(button(page, 'quality:low')).toHaveClass(/lit/)
  const width = () => page.locator('#view').evaluate((el: HTMLCanvasElement) => el.width)
  const simple = await width()
  await button(page, 'quality:high').click()
  // WebKit hides what draws. Like on a real chip the canvas then always has
  // the size of the screen, and the grades differ in what they gather for it.
  const plain = test.info().project.use.browserName === 'webkit'
  if (plain) expect(await width()).toBe(simple)
  else await expect.poll(width).toBeGreaterThan(simple * 1.5)
  await page.reload()
  await shown(page)
  await button(page, 'dialog:view').click()
  await expect(button(page, 'quality:high')).toHaveClass(/lit/)
  await button(page, 'quality:auto').click()
  await expect(page.locator('#dialog .explain')).toHaveAttribute('data-tip', /richtet sich nach Eurem Gerät/)
  await page.locator('#dialog .explain').click()
  await expect(page.locator('#tip.visible')).toContainText('richtet sich nach Eurem Gerät')
  await button(page, 'dismiss').click()
  await button(page, 'enter').click()
  // A software renderer is never asked for the richer pictures.
  await expect.poll(width).toBeLessThan(simple * 1.45)
  expect(faults).toEqual([])
})

test('Chronik · mit einer Abschrift weiterspielen und das frühere Lehen wiederfinden', async ({
  page,
  browser,
  baseURL,
}) => {
  test.slow()
  const faults: string[] = []
  page.on('pageerror', err => faults.push(err.message))
  await page.goto('./')
  await shown(page)
  await page.locator('#inheritance').fill('Schwanenblick')
  await button(page, 'enter').click()
  await button(page, 'pause').click()
  await page.keyboard.press('e', { delay: 300 })
  await page.keyboard.press('Equal')
  const state = await saved(page)
  await button(page, 'dialog:menu').click()
  await button(page, 'dialog:restore').click()
  const download = page.waitForEvent('download')
  await button(page, 'copy-book:0').click()
  const file = await download
  expect(file.suggestedFilename()).toBe('Auenwacht-Schwanenblick.auen')
  await button(page, 'dismiss').click()
  await button(page, 'dialog:menu').click()
  await button(page, 'dialog:new').click()
  await button(page, 'start:free').click()
  await expect(page.locator('#quest')).toContainText('Freies Spiel')
  await page.reload()
  await shown(page)
  await expect(button(page, 'start:realm')).toBeVisible()
  await button(page, 'start:realm').click()
  await expect(page.locator('#inheritance')).toBeVisible({ timeout: 45000 * patience })
  await page.locator('#inheritance').fill('Silbersee')
  await button(page, 'enter').click()
  await button(page, 'dialog:menu').click()
  await button(page, 'dialog:restore').click()
  await expect(button(page, 'load:0')).toContainText('Schwanenblick')
  await expect(button(page, 'load:1')).toContainText('Silbersee')
  await expect(button(page, 'load:2')).toContainText('Freies Spiel')
  await expect(button(page, 'load:3')).toContainText('Schwanenblick')
  // Throwing a book away takes two taps, and the first can be taken back.
  await button(page, 'drop-book:2').click()
  await button(page, 'drop-book:-1').click()
  await expect(button(page, 'load:2')).toContainText('Freies Spiel')
  await button(page, 'drop-book:2').click()
  await button(page, 'drop-book:2').click()
  await expect(button(page, 'load:2')).toContainText('Schwanenblick')
  await expect(button(page, 'load:3')).toHaveCount(0)
  await button(page, 'load:2').click()
  await expect(page.locator('#stronghold')).toHaveText('Schwanenblick', { timeout: 45000 * patience })
  const restored = await saved(page)
  expect(restored.towns[0].buildings).toEqual(state.towns[0].buildings)
  // The download belongs to the context. Release its page's scene
  // before importing the same file in an independent tablet context.
  const path = await file.path()
  await page.close()
  const other = await browser.newPage({ baseURL, viewport: { width: 820, height: 1180 }, hasTouch: true })
  try {
    other.on('pageerror', err => faults.push(err.message))
    await other.goto('./')
    await shown(other)
    await button(other, 'dialog:restore').tap()
    await other
      .locator('#book-file')
      .setInputFiles({ name: 'alt.auen', mimeType: 'application/octet-stream', buffer: Buffer.from('{}') })
    await expect(other.locator('#toast')).toContainText('verblasst')
    expect(await other.evaluate(() => localStorage.getItem('auenwacht.auto.1'))).toBeNull()
    await other.locator('#book-file').setInputFiles(path)
    await expect(other.locator('#arrival')).toBeHidden({ timeout: 45000 * patience })
    await expect(other.locator('#stronghold')).toHaveText('Schwanenblick')
    const copy = await saved(other)
    expect(copy.towns[0].buildings).toEqual(state.towns[0].buildings)
    expect(copy.realm?.tracks).toEqual(state.realm?.tracks)
    const pose = (s: State) => (s as State & { view: { yaw: number; distance: number } }).view
    expect(pose(copy).yaw).toBeCloseTo(pose(state).yaw, 3)
    expect(pose(copy).distance).toBeCloseTo(pose(state).distance, 3)
  } finally {
    await other.close()
  }
  expect(faults).toEqual([])
})

test('Die Abschrift ersetzt eine vollständig verlorene Chronik, ein anderer Schreiber bleibt unberührt', async ({
  page,
}) => {
  test.skip(
    test.info().project.use.browserName !== 'chromium',
    'Zwischenablage, Berührung und Dateien nur über Chromium'
  )
  test.slow()
  const faults: string[] = []
  page.on('pageerror', err => faults.push(err.message))
  // Supply an actual writable handle in place of the system file picker.
  // Downloads still use the ordinary browser path, including the keyboard shortcut.
  await page.addInitScript(() => {
    if (location.protocol === 'http:') localStorage.setItem('auenwacht.blind', '1')
    Object.defineProperty(window, 'showSaveFilePicker', {
      value: async () => {
        const dir = await navigator.storage.getDirectory()
        return dir.getFileHandle('Rabenburg.auen', { create: true })
      },
    })
  })
  const readFile = () =>
    page.evaluate(async () => {
      const dir = await navigator.storage.getDirectory()
      const file = await dir.getFileHandle('Rabenburg.auen')
      return (await file.getFile()).text()
    })
  await page.goto('./')
  await shown(page)
  await page.locator('#inheritance').fill('Rabenburg')
  await button(page, 'enter').click()
  await button(page, 'dialog:menu').click()
  await button(page, 'dialog:restore').click()
  const download = page.waitForEvent('download')
  await button(page, 'copy-book:-1').click()
  const file = await download
  expect(file.suggestedFilename()).toBe('Auenwacht-Rabenburg.auen')
  await button(page, 'bind-book').click()
  await expect(button(page, 'bind-book')).toContainText('beenden')
  const s = JSON.parse(await readFile()) as State
  expect(s.towns[0].buildings[0]?.name).toBe('Rabenburg')
  await button(page, 'dismiss').click()
  await expect
    .poll(async () => JSON.parse(await readFile()).tick, { timeout: 30000 * patience })
    .toBeGreaterThan(s.tick)
  // Whichever backup comes first notices the other hand.
  const warning = page.waitForFunction(
    () => document.getElementById('toast')!.textContent!.includes('nicht fortführen'),
    null,
    { timeout: 45000 * patience }
  )
  await page.evaluate(async () => {
    const dir = await navigator.storage.getDirectory()
    const file = await dir.getFileHandle('Rabenburg.auen')
    const writer = await file.createWritable()
    await writer.write('Die andere Handschrift.')
    await writer.close()
  })
  await button(page, 'dialog:menu').click()
  await warning
  await button(page, 'dismiss').click()
  expect(await readFile()).toBe('Die andere Handschrift.')
  const ctrl = page.waitForEvent('download')
  await page.keyboard.press('Control+s')
  const path = await (await ctrl).path()
  await page.goto('about:blank')
  const session = await page.context().newCDPSession(page)
  await session.send('Storage.clearDataForOrigin', {
    origin: new URL(test.info().project.use.baseURL!).origin,
    storageTypes: 'all',
  })
  await session.detach()
  await page.goBack()
  await shown(page)
  await expect(page.locator('#inheritance')).toBeVisible()
  expect(await page.evaluate(() => localStorage.getItem('auenwacht.auto.1'))).toBeNull()
  await button(page, 'dialog:restore').click()
  await page.locator('#book-file').setInputFiles(path)
  await expect(page.locator('#stronghold')).toHaveText('Rabenburg', { timeout: 45000 * patience })
  const restored = await saved(page)
  expect(restored.tick).toBeGreaterThan(s.tick)
  expect(restored.towns[0].buildings[0]?.name).toBe('Rabenburg')
  expect(faults).toEqual([])
})

test('Spielmann · In den Einstellungen haben Dorf, Saiten und Gefechte ihre eigene Lautstärke', async ({ page }) => {
  const faults: string[] = []
  page.on('pageerror', err => faults.push(err.message))
  await page.addInitScript(() => {
    AudioNode.prototype.connect = new Proxy(AudioNode.prototype.connect, {
      apply(connect, source: AudioNode, args: unknown[]) {
        const result = Reflect.apply(connect, source, args)
        if (args[0] === source.context.destination) {
          const meter = source.context.createAnalyser()
          Reflect.apply(connect, source, [meter])
          const samples = new Float32Array(meter.fftSize)
          Object.defineProperty(window, 'level', {
            configurable: true,
            get() {
              meter.getFloatTimeDomainData(samples)
              return Math.max(...samples.map(Math.abs))
            },
          })
        }
        return result
      },
    })
  })
  const volume = () => page.evaluate(() => (window as Window & { level?: number }).level ?? -1)
  await page.goto('./')
  await shown(page)
  const mix = (name: string) => page.locator('[data-tune="' + name + '"]')
  await button(page, 'dialog:view').click()
  await expect.poll(volume).toBeGreaterThan(0.0001)
  await button(page, 'sound').click()
  await expect(mix('song')).toBeDisabled()
  await button(page, 'sound').click()
  for (const name of await page.locator('[data-tune]').evaluateAll(all => all.map(e => e.getAttribute('data-tune')!)))
    await mix(name).fill('0')
  await expect.poll(volume).toBeLessThan(0.00001)
  await mix('land').fill('87')
  await expect.poll(volume).toBeGreaterThan(0.0001)
  await mix('song').fill('31')
  await mix('signals').fill('62')
  await page.reload()
  await shown(page)
  await button(page, 'dialog:view').click()
  await expect(mix('land')).toHaveValue('87')
  await expect(mix('song')).toHaveValue('31')
  await expect(mix('signals')).toHaveValue('62')
  expect(faults).toEqual([])
})

test('Gasse · im Hochformat bauen und bei fehlendem Stein den Anbau verwehren', async ({ browser, baseURL }) => {
  const page = await browser.newPage({ viewport: { width: 820, height: 1180 }, hasTouch: true, baseURL })
  const tap = (id: string) => button(page, id).tap()
  const tools = page.locator('#tools')
  const faults: string[] = []
  page.on('pageerror', err => faults.push(err.message))
  try {
    await page.goto('./?land=0')
    await shown(page)
    await tap('enter')
    await tap('pause')
    // The carpenters introduce their gables much later. Bring the news forward.
    const early = await saved(page)
    early.realm!.known.push('gable', 'farm', 'mill', 'market')
    await tap('dialog:menu')
    await tap('dialog:restore')
    await page.locator('#book-file').setInputFiles({
      name: 'giebel.auen',
      mimeType: 'application/octet-stream',
      buffer: Buffer.from(JSON.stringify(early)),
    })
    await expect(page.locator('#dialog')).toBeHidden({ timeout: 45000 * patience })
    await expect(page.locator('#splash')).toBeHidden({ timeout: 45000 * patience })
    if (!(await page.locator('#status').textContent())?.includes('ruht')) await tap('pause')
    await tap('door:build')
    // Houses stand on the town shelf of the march.
    await tap('shelf:4')
    await tap('tool:gable')
    await tap('houses:1')
    // After leaving the prologue the view settles over the first castle.
    await page.waitForTimeout(5000)
    await page.touchscreen.tap(189, 912)
    await expect(tools).toContainText('14 Holz · 10 Stein')
    await expect(button(page, 'build-here')).toBeEnabled()
    await tap('build-here')
    await expect(tools).toBeHidden()
    const first = (await saved(page)).towns[0]
    expect(first.stock.slice(0, 2)).toEqual([8, 0])
    expect(first.buildings.slice(1)).toMatchObject([
      { kind: 'gable', at: [-13, -2.5] },
      { kind: 'gable', at: [-10.5, -2.5] },
    ])
    await pace(page, 4)
    await expect(page.locator('.stock.residents').first()).toContainText('/22', { timeout: 55000 * patience })
    await tap('pause')
    await page.touchscreen.tap(179, 846)
    await expect(page.locator('#panel')).toContainText('Bezugsfertig')
    await tap('beside-right:1')
    await expect(tools).toContainText('Es fehlen 5 Stein.')
    await expect(button(page, 'build-here')).toBeDisabled()
    await page.setViewportSize({ width: 1180, height: 820 })
    await tap('turn')
    await expect(button(page, 'build-here')).toBeDisabled()
    await tap('close')
    const after = (await saved(page)).towns[0]
    expect(after.homes).toBe(22)
    expect(after.buildings).toHaveLength(3)
    expect(after.stock.slice(0, 2)).toEqual([8, 0])
    expect(faults).toEqual([])
  } finally {
    await page.close()
  }
})

test('Die fünf Siegel · eine Antwort nach Erlenheim und ein Amt auf dem Landtag', async ({ browser, baseURL }) => {
  test.slow()
  const problems: string[] = []
  for (const first of [true, false]) {
    const page = await browser.newPage({
      baseURL,
      viewport: first ? { width: 820, height: 1180 } : { width: 1280, height: 800 },
      hasTouch: first,
    })
    try {
      page.on('pageerror', err => problems.push(err.message))
      const choose = async (id: string) => (first ? button(page, id).tap() : button(page, id).click())
      await page.goto('./')
      await shown(page)
      await choose('dialog:restore')
      const story = first ? 'Die-letzte-Saat' : 'Die-fuenf-Siegel'
      await page.locator('#book-file').setInputFiles('docs/chroniken/' + story + '.auen')
      await expect(page.locator('#arrival')).toBeHidden({ timeout: 45000 * patience })
      await choose('pause')
      const panel = page.locator('#panel')
      if (first) {
        // The letter waits at the edge until the lord breaks its seal.
        const letter = page.locator('.parchment'),
          post = page.locator('.post')
        await post.tap()
        // A slow machine crosses into the next season, and the court has mail as well.
        while (!(await letter.textContent())!.includes('Jutta')) {
          await letter.locator('[data-do="dismiss"]').tap()
          await post.tap()
        }
        await expect(letter).toContainText('Jutta von Erlenheim')
        await expect(letter.locator('.answer')).toHaveCount(2)
        expect(await letter.evaluate(el => el.scrollWidth - el.clientWidth)).toBeLessThan(2)
        await letter.locator('[data-do="dismiss"]').tap()
        await expect(page.locator('.post')).toHaveCount(0)
        await choose('door:court')
        await panel.locator('.pile .item', { hasText: 'Jutta' }).tap()
        await choose('serve:seal:0:0')
        await expect(letter).toBeHidden()
        await choose('book:houses')
        await choose('seal:0')
        await expect(panel).toContainText('Unterwegs')
        await pace(page, 4)
        await expect(panel).toContainText('Besiegelt · Winterkorn', { timeout: 62000 * patience })
        await choose('pause')
        const game = await saved(page)
        expect(game.realm?.diet.seals).toEqual([0, null, null, null, null])
        // Any other cart on the road belongs to the steward.
        expect(game.realm?.wagons.filter(w => w.quest.seal !== undefined)).toHaveLength(0)
      } else {
        await choose('door:court')
        await panel.locator('.pile .item', { hasText: 'Der Landtag ruft' }).click()
        await choose('serve:pledge:3')
        await choose('book:houses')
        await panel.locator('[data-do="book:estate"]').click()
        await expect(panel).toContainText('Landvogt der Hirschmark')
        await expect(panel).toContainText('Amtsjahr 1')
        await expect(panel).toContainText('Die Spiele der Mark')
        const game = await saved(page)
        expect(game.realm?.diet.charge?.kind).toBe(3)
        expect(game.realm?.diet.seals).toEqual([0, 1, 1, 0, 0])
      }
    } finally {
      await page.close()
    }
  }
  expect(problems).toEqual([])
})

test('Die Einladung ins Buch wahrt die eigene Burg und lässt sich ausschlagen', async ({ page }) => {
  test.slow()
  const faults: string[] = []
  page.on('pageerror', e => faults.push(e.message))
  await page.goto('./?chronik=saat')
  await shown(page)
  const gateway = page.locator('#dialog')
  await expect(gateway).toContainText('Die letzte Saat')
  expect(await page.evaluate(() => location.search)).toBe('')
  await button(page, 'dismiss').click()
  expect(await page.evaluate(() => localStorage.getItem('auenwacht.auto.1'))).toBeNull()
  await page.locator('#inheritance').fill('Glockenfels')
  await button(page, 'enter').click()
  await button(page, 'pause').click()
  const founding = await saved(page)
  await page.goto('./?chronik=siegel')
  await shown(page)
  await expect(gateway).toContainText('Die fünf Siegel')
  await expect(gateway).toContainText('Der Schreiber legt Eure bisherige Partie zu den Chroniken.')
  await button(page, 'story').click()
  await shown(page)
  await expect(page.locator('#panel')).toContainText('Landvogt der Hirschmark')
  await button(page, 'dialog:menu').click()
  await button(page, 'dialog:new').click()
  await expect(gateway).toContainText('Bisherige Partie → Chroniken')
  await button(page, 'excerpt:0').click()
  await button(page, 'story').click()
  await shown(page)
  await expect(page.locator('#panel .missive')).toContainText('Jutta von Erlenheim')
  await button(page, 'dialog:menu').click()
  await button(page, 'dialog:restore').click()
  await expect(button(page, 'load:3')).toContainText('Glockenfels')
  await button(page, 'load:3').click()
  await shown(page)
  await expect(page.locator('#stronghold')).toHaveText('Glockenfels')
  const after = await saved(page)
  expect(after.towns[0].buildings).toEqual(founding.towns[0].buildings)
  await page.reload()
  await shown(page)
  await expect(page.locator('#arrival')).toContainText('Glockenfels')
  await expect(page.locator('#shade')).toBeHidden()
  expect(faults).toEqual([])
})

test('Bauplatz · der Vogt findet das Wasser, und ein ungenauer Klick rastet ein', async ({ page }) => {
  await page.goto('./?land=415397')
  await shown(page)
  await button(page, 'enter').click()
  await button(page, 'pause').click()
  // The hut is not on the shelf yet. The hunger card would offer the same order.
  await page.evaluate(() => {
    const b = document.createElement('button')
    b.dataset.do = 'build-at:fisher'
    b.id = 'probe'
    document.querySelector('#dock')!.append(b)
  })
  await page.locator('#probe').dispatchEvent('click')
  await expect(page.locator('#tools')).toContainText('Fischer')
  await expect(button(page, 'build-here')).toBeEnabled({ timeout: 20000 * patience })
  const plan = await page.locator('#tools').textContent()
  // Another tap goes on to another bank.
  await button(page, 'lead').click()
  await expect(button(page, 'build-here')).toBeEnabled({ timeout: 20000 * patience })
  expect(await page.locator('#tools').textContent()).toBe(plan)
  await button(page, 'build-here').click()
  const s = await saved(page)
  expect(s.towns[0].buildings.map(b => b?.kind)).toEqual(['castle', 'fisher'])
})
