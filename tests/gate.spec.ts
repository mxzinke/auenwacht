import { test, expect, type Page } from '@playwright/test'
import { spawn, type ChildProcessWithoutNullStreams } from 'node:child_process'
import { existsSync } from 'node:fs'
import { once } from 'node:events'

// Both seats over the data channel: the pages come from this machine's
// localhost (a secure origin like GitHub Pages), the host listens on the LAN
// address. No HTTP request reaches the host.
const patience = Number(process.env.PATIENCE || 1)
const bin = process.env.AUENWACHT_HOST || 'target/release/auenwacht-lan'
const button = (page: Page, id: string) => page.locator('[data-do="' + id + '"]:visible').first()
const ready = async (page: Page) => {
  await expect(page.locator('#splash')).toBeHidden({ timeout: 45000 * patience })
  await expect(page.locator('#dock')).toBeVisible()
}

type Host = { child: ChildProcessWithoutNullStreams; own?: string; guest?: string }
const hosts: Host['child'][] = []

/** Starts the standalone host and reads both links from its letter. */
async function open(pages: string, env: Record<string, string> = {}): Promise<Host> {
  const child = spawn(bin, ['--ruhe', '0'], {
    env: { ...process.env, AUENWACHT_SEITE: pages, ...env },
    stdio: ['pipe', 'pipe', 'inherit'],
  })
  hosts.push(child)
  let output = ''
  for await (const part of child.stdout.iterator({ destroyOnReturn: false })) {
    output += part.toString()
    if (output.includes('Strg+C')) break
  }
  child.stdout.resume()
  const links = output.match(/\S+#gast=\S+/g) ?? []
  const fields = (link: string) => link.split('#gast=')[1].split(':').length
  return { child, own: links.find(l => fields(l) === 5), guest: links.find(l => fields(l) === 4) }
}

test.afterEach(async () => {
  for (const child of hosts.splice(0)) {
    if (child.exitCode !== null) continue
    const ended = once(child, 'exit')
    child.kill('SIGINT')
    await ended
  }
})

test('Beide Burgen spielen über den Datenkanal von der https-Seite aus', async ({ browser, baseURL }) => {
  test.skip(!existsSync(bin), 'Zuerst npm run build und cargo build --release -p auenwacht-lan')
  const host = await open(baseURL!)
  test.skip(!host.guest, 'Dieser Rechner hat keine Adresse im lokalen Netz.')
  expect(host.guest!.startsWith(baseURL + '#gast=')).toBe(true)
  const options = { viewport: { width: 960, height: 620 } }
  const one = await browser.newContext(options),
    two = await browser.newContext(options)
  const blue = await one.newPage(),
    red = await two.newPage()
  const errors: string[] = []
  const toHost: string[] = []
  for (const p of [blue, red]) {
    p.on('pageerror', err => errors.push(err.message))
    p.on('request', r => !r.url().startsWith(baseURL!) && toHost.push(r.url()))
    await p.addInitScript(() => {
      localStorage.setItem('auenwacht.settings.1', JSON.stringify({ quality: 'low' }))
      localStorage.setItem('auenwacht.blind', '1')
    })
  }
  try {
    await blue.goto(host.own!)
    await ready(blue)
    // The link leaves the address bar and the history at once.
    expect(blue.url()).toEqual(baseURL)
    await expect(blue.locator('#dialog')).toContainText('Einladungsbrief')
    await red.goto(host.guest!)
    await ready(red)
    expect(red.url()).toEqual(baseURL)
    await expect(red.locator('#dialog')).toBeHidden({ timeout: 40000 * patience })
    await expect(blue.locator('#dialog')).toBeHidden({ timeout: 40000 * patience })
    await expect(red.locator('#realm')).toContainText('Rot')
    await expect(blue.locator('#realm')).toContainText('Blau')
    for (const p of [red, blue]) {
      await button(p, 'door:guard').click()
      await button(p, 'troops').click()
      await button(p, 'form:shield').click()
      await expect(button(p, 'form:shield')).toHaveClass(/lit/)
    }
    // The network goes away and comes back.
    await two.setOffline(true)
    await expect(blue.locator('#status')).toContainText('Der Gegner fehlt')
    await two.setOffline(false)
    await expect(blue.locator('#status')).toBeEmpty({ timeout: 30000 * patience })
    // A reload finds the way and the seat in the tab's storage.
    await red.reload()
    await ready(red)
    await expect(red.locator('#realm')).toContainText('Rot')
    await button(red, 'door:guard').click()
    await button(red, 'troops').click()
    await expect(button(red, 'form:shield')).toHaveClass(/lit/)
    await button(red, 'close').click()
    await button(red, 'door:court').click()
    await button(red, 'surrender').click()
    await button(red, 'confirm-surrender').click()
    await expect(blue.locator('#dialog h2')).toHaveText('Sieg')
    await expect(red.locator('#dialog h2')).toHaveText('Niederlage')
    expect(errors).toEqual([])
    expect(toHost).toEqual([])
  } finally {
    await Promise.all([one.close(), two.close()])
  }
})

test('Ein Gast erfährt in einem Satz, warum er nicht eintreten kann', async ({ browser, baseURL }) => {
  test.skip(!existsSync(bin), 'Zuerst npm run build und cargo build --release -p auenwacht-lan')
  const context = await browser.newContext({ viewport: { width: 960, height: 620 } })
  await context.addInitScript(() => localStorage.setItem('auenwacht.blind', '1'))
  const refused = async (link: string, sentence: string, init?: () => void) => {
    const page = await context.newPage()
    if (init) await page.addInitScript(init)
    const started = Date.now()
    await page.goto(link)
    await expect(page.locator('#dialog')).toContainText('Der Bote kehrt um', { timeout: 30000 * patience })
    await expect(page.locator('#dialog')).toContainText(sentence)
    return { page, seconds: (Date.now() - started) / 1000 }
  }
  try {
    const old = await open(baseURL!, { AUENWACHT_AUSGABE: '0.0.1' })
    test.skip(!old.guest, 'Dieser Rechner hat keine Adresse im lokalen Netz.')
    await refused(old.guest!, 'Ausgabe 0.0.1. Er muss Auenwacht aktualisieren.')
    const young = await open(baseURL!, { AUENWACHT_AUSGABE: '99.0.0' })
    await refused(young.guest!, 'Ladet diese Seite neu.')
    await refused(young.guest!, 'verbietet direkte Verbindungen', () => {
      delete (window as { RTCPeerConnection?: unknown }).RTCPeerConnection
    })
    // Nobody listens there: a sentence after a few seconds, not endless loading.
    const port = Number(young.guest!.split('#gast=')[1].split(':')[1])
    const closed = young.guest!.replace(':' + port + ':', ':' + (port === 9 ? 10 : 9) + ':')
    const silent = await refused(closed, 'Firewall')
    expect(silent.seconds).toBeLessThan(20 * patience)
    await Promise.all([silent.page.waitForEvent('load'), button(silent.page, 'gate:home').click()])
    await expect(silent.page.locator('#dialog')).not.toContainText('Der Bote kehrt um', { timeout: 30000 * patience })
    expect(await silent.page.evaluate(() => sessionStorage.getItem('auen.gate'))).toBeNull()
    // A torn link says so instead of loading forever.
    const page = await context.newPage()
    await page.goto(old.guest!.replace(/#.*/, '') + '#gast=' + 'kaputt')
    await expect(page.locator('#dialog')).toContainText('unvollständig', { timeout: 30000 * patience })
    await expect(page.locator('[data-do="gate:retry"]')).toHaveCount(0)
    // An invitation pasted into the running game opens it. One that leads out
    // of the house or to this very machine is turned down.
    const [, port2, print, word] = old.guest!.split('#gast=')[1].split(':')
    for (const place of ['127.0.0.1', '8.8.8.8', '192.168.010.1', '172.32.0.1']) {
      const loaded = page.waitForEvent('load')
      await page.evaluate(hash => void (location.hash = hash), 'gast=' + [place, port2, print, word].join(':'))
      await loaded
      await expect(page.locator('#dialog')).toContainText('unvollständig', { timeout: 30000 * patience })
      expect(page.url()).not.toContain('gast')
    }
    // Without WebGPU nothing starts, but the key is out of the address bar.
    const plain = await context.newPage()
    await plain.addInitScript(() => Object.defineProperty(navigator, 'gpu', { value: undefined }))
    await plain.goto(old.guest!)
    await expect(plain.locator('#retry')).toBeVisible({ timeout: 30000 * patience })
    expect(plain.url()).not.toContain('gast')
  } finally {
    await context.close()
  }
})

test('Ein vergebener Platz und ein verschwundener Gastgeber werden erklärt', async ({ browser, baseURL }) => {
  test.skip(!existsSync(bin), 'Zuerst npm run build und cargo build --release -p auenwacht-lan')
  const host = await open(baseURL!)
  test.skip(!host.guest, 'Dieser Rechner hat keine Adresse im lokalen Netz.')
  const options = { viewport: { width: 960, height: 620 } }
  const contexts = await Promise.all([0, 1, 2].map(() => browser.newContext(options)))
  try {
    const [blue, first, second] = await Promise.all(contexts.map(c => c.newPage()))
    for (const p of [blue, first, second])
      await p.addInitScript(() => {
        localStorage.setItem('auenwacht.settings.1', JSON.stringify({ quality: 'low' }))
        localStorage.setItem('auenwacht.blind', '1')
      })
    await blue.goto(host.own!)
    await ready(blue)
    await first.goto(host.guest!)
    await ready(first)
    await expect(first.locator('#dialog')).toBeHidden({ timeout: 40000 * patience })
    // The first guest drops out, another device takes the seat.
    await contexts[1].setOffline(true)
    await expect(blue.locator('#status')).toContainText('Der Gegner fehlt', { timeout: 30000 * patience })
    await second.goto(host.guest!)
    await ready(second)
    await expect(second.locator('#realm')).toContainText('Rot')
    await contexts[1].setOffline(false)
    await expect(first.locator('#dialog')).toContainText('hat bereits einen Herrn', { timeout: 60000 * patience })
    await expect(button(first, 'gate:retry')).toBeVisible()
    await expect(second.locator('#dialog')).toBeHidden({ timeout: 40000 * patience })
    // The host closes the castle for good.
    const ended = once(host.child, 'exit')
    host.child.kill('SIGINT')
    await ended
    await expect(second.locator('#dialog')).toContainText('antwortet nicht mehr', { timeout: 90000 * patience })
    await button(second, 'dialog:exit').click()
    await expect(button(second, 'leave')).toBeVisible()
  } finally {
    await Promise.all(contexts.map(c => c.close()))
  }
})
