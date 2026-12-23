// Full length, entirely local match. The shell harness only gives these
// processes a private virtual Ethernet pair. Commands go through the UI.
import { chromium, expect } from '@playwright/test'
import { spawn, execFileSync } from 'node:child_process'
import { existsSync } from 'node:fs'
import { resolve, sep } from 'node:path'
import { once } from 'node:events'
import assert from 'node:assert/strict'
import { patched } from '../src/patch.ts'

assert(process.env.GUEST_EXEC && process.env.GUEST_PID, 'Use scripts/test-duel.sh')
const binary =
  process.env.CHROMIUM || (existsSync('/usr/bin/chromium') ? '/usr/bin/chromium' : chromium.executablePath())
const flags = ['--disable-dev-shm-usage', '--enable-unsafe-swiftshader', '--use-angle=swiftshader']
const letters = process.env.MATCH === 'letters'
const instance = letters
  ? null
  : spawn(process.env.AUENWACHT_HOST, ['--karte', 'forst', '--modus', 'banner', '--ruhe', '0'], {
      stdio: ['ignore', 'pipe', 'inherit'],
    })
const errors = [],
  browsers = []
const frames = [null, null]
const opts = { timeout: 60000 }
const button = (page, id) => page.locator('[data-do="' + id + '"]:visible').first()
async function seat(i, url) {
  const app = await chromium.launch({
    executablePath: i ? process.env.GUEST_EXEC : binary,
    args: flags,
    env: { ...process.env, GUEST_CHROMIUM: binary },
  })
  browsers.push(app)
  const page = await app.newPage({ viewport: { width: 960, height: 620 }, serviceWorkers: 'block' })
  // Both devices already have identical copies of the release, as if opened
  // from offline storage. Only the data channel can cross the isolated link.
  if (letters)
    await page.route('**/*', route => {
      const resource = new URL(route.request().url())
      const file = resolve('dist', resource.pathname.slice(1) || 'index.html')
      if (
        resource.origin !== 'https://auenwacht.test' ||
        !file.startsWith(resolve('dist') + sep) ||
        !existsSync(file) ||
        route.request().method() !== 'GET'
      ) {
        errors.push('Unerwarteter Bote: ' + resource.pathname)
        return route.abort()
      }
      return route.fulfill({ path: file })
    })
  page.setDefaultTimeout(45000)
  page.on('pageerror', e => errors.push(e.message))
  page.on('response', async reply => {
    if (!reply.ok() || !reply.url().endsWith('/api/frame')) return
    const f = await reply.json().catch(() => null)
    if (!f) return
    // The host only sends what has changed since the answer before.
    const state = f.state ?? (f.patch ? patched(frames[i].state, f.patch) : frames[i].state)
    frames[i] = { ...f, state }
  })
  await page.addInitScript(() => localStorage.setItem('auenwacht.settings.1', JSON.stringify({ quality: 'low' })))
  await page.goto(url)
  await expect(page.locator('#splash')).toBeHidden(opts)
  return page
}
async function exchange(from, to) {
  const download = from.waitForEvent('download')
  await button(from, 'brief:save').click()
  const file = await download
  await to.locator('#letter-file').setInputFiles(await file.path())
}
async function startLetters() {
  const url = 'https://auenwacht.test/'
  const blue = await seat(0, url),
    red = await seat(1, url)
  for (const p of [blue, red]) await button(p, 'dialog:lan').click()
  await button(blue, 'dialog:invite').click()
  await button(blue, 'land:forst').click()
  await button(blue, 'rules:banner').click()
  await button(blue, 'truce:0').click()
  await button(blue, 'brief:write').click()
  await button(red, 'dialog:answer').click()
  await exchange(blue, red)
  await exchange(red, blue)
  console.log('Die beiden Briefe sind überbracht.')
  return [blue, red]
}
async function startHost() {
  let text = ''
  for await (const chunk of instance.stdout.iterator({ destroyOnReturn: false })) {
    text += chunk.toString()
    if (text.includes('Strg+C')) break
  }
  instance.stdout.resume()
  const invitation = text.match(/http:\/\/192\.168\.248\.1:\d+\//)?.[0]
  const admin = text.match(/http:\/\/127\.0\.0\.1:\d+\/#host=\S+/)?.[0]
  const word = text.match(/Losung · (\w{6})/)?.[1]
  assert(invitation && admin && word, 'Einladung unvollständig')
  const blue = await seat(0, admin)
  const red = await seat(1, invitation)
  await red.getByLabel('Losung', { exact: true }).fill(word)
  await red.getByRole('button', { name: 'Eintritt erbitten' }).click()
  return [blue, red]
}
try {
  const [blue, red] = await (letters ? startLetters() : startHost())
  await expect(red.locator('#dialog')).toBeHidden(opts)
  await expect(blue.locator('#dialog')).toBeHidden(opts)
  await expect(blue.locator('#realm')).toContainText('Blau')
  await expect(red.locator('#realm')).toContainText('Rot')
  console.log('Beide Burgen sind besetzt. Die Tore nach draußen sind geschlossen.')
  await button(red, 'door:guard').click()
  await button(red, 'troops').click()
  await button(red, 'form:shield').click()
  if (letters) await expect(button(red, 'form:shield')).toHaveClass(/lit/, opts)
  else
    await expect
      .poll(() => frames[0].state.squads.filter(u => u.side === 1).every(u => u.formation === 'shield'), opts)
      .toBe(true)
  for (const [id, banner] of [
    [1, 0],
    [2, 2],
  ]) {
    await button(blue, 'door:guard').click()
    await button(blue, 'unit:' + id).click()
    await button(blue, 'form:wedge').click()
    await button(blue, 'take:' + banner).click()
    await button(blue, 'close').click()
  }
  if (letters) {
    await expect(red.locator('#quest .flag.side-0')).toHaveCount(2, { timeout: 100000 })
  } else await expect.poll(() => frames[1].state.banners.held[0], { timeout: 100000 }).toBeGreaterThan(0)
  console.log('Rot sieht die beiden blauen Banner. Die Brücke zwischen den Parteien wird kurz unterbrochen.')
  execFileSync('ip', ['link', 'set', 'auenwacht', 'down'])
  try {
    await expect(blue.locator('#status')).toContainText('Der Gegner fehlt', opts)
    const stopped = await blue.locator('.network time').textContent()
    if (!letters) await expect.poll(() => frames[0].status, opts).toBe('paused')
    await blue.waitForTimeout(1400)
    assert.equal(await blue.locator('.network time').textContent(), stopped)
  } finally {
    execFileSync('ip', ['link', 'set', 'auenwacht', 'up'])
  }
  await expect(blue.locator('#status')).toBeEmpty(opts)
  await expect(red.locator('#status')).toBeEmpty(opts)
  if (!letters) await expect.poll(() => frames[1].state.banners.held[0], opts).toBeGreaterThan(35)
  console.log('Beide Burgen haben die Waffenruhe beendet. Die Bannerwacht geht weiter.')
  await Promise.all([
    expect(blue.locator('#dialog h2')).toHaveText('Sieg', { timeout: 155000 }),
    expect(red.locator('#dialog h2')).toHaveText('Niederlage', { timeout: 155000 }),
  ])
  assert.deepEqual(errors, [])
  if (letters) {
    const times = await Promise.all([blue, red].map(p => p.locator('.network time').textContent()))
    assert.equal(times[0], times[1])
    console.log('Beide Burgen melden den Sieg von Auenwacht nach', times[0])
  } else {
    await expect.poll(() => frames[1]?.state?.winner, opts).toBe(0)
    assert.equal(frames[0].state.ending, 'banners')
    assert.deepEqual(frames[0].state, frames[1].state)
    assert.deepEqual(errors, [])
    console.log(
      'Die Chroniken beider Burgen stimmen überein. Auenwacht siegt nach',
      frames[0].state.tick / 10,
      'Sekunden.'
    )
  }
} finally {
  await Promise.all(browsers.map(b => b.close()))
  if (instance && instance.exitCode === null && instance.signalCode === null) {
    const ended = once(instance, 'exit')
    instance.kill('SIGINT')
    await ended
  }
}
