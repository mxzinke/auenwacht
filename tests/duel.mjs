// Full length, entirely local match. The shell harness only gives these
// processes a private virtual Ethernet pair. Commands go through the UI.
import { chromium, expect } from '@playwright/test'
import { spawn, execFileSync } from 'node:child_process'
import { existsSync } from 'node:fs'
import { once } from 'node:events'
import assert from 'node:assert/strict'

assert(process.env.GUEST_EXEC && process.env.GUEST_PID, 'Use scripts/test-duel.sh')
const binary =
  process.env.CHROMIUM || (existsSync('/usr/bin/chromium') ? '/usr/bin/chromium' : chromium.executablePath())
const flags = ['--disable-dev-shm-usage', '--enable-unsafe-swiftshader', '--use-angle=swiftshader']
const instance = spawn(process.env.AUENWACHT_HOST, ['--karte', 'forst', '--modus', 'banner', '--ruhe', '0'], {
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
  const page = await app.newPage({ viewport: { width: 960, height: 620 } })
  page.setDefaultTimeout(45000)
  page.on('pageerror', e => errors.push(e.message))
  page.on('response', async reply => {
    if (!reply.ok() || !reply.url().endsWith('/api/frame')) return
    const f = await reply.json().catch(() => null)
    if (f) frames[i] = f
  })
  await page.addInitScript(() => localStorage.setItem('auenwacht.settings.1', JSON.stringify({ quality: 'low' })))
  await page.goto(url)
  await expect(page.locator('#splash')).toBeHidden(opts)
  return page
}
try {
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
  await expect(red.locator('#dialog')).toBeHidden(opts)
  await expect(blue.locator('#dialog')).toBeHidden(opts)
  assert.equal(frames[0].side, 0)
  assert.equal(frames[1].side, 1)
  console.log('Beide Burgen sind besetzt. Die Tore nach draußen sind geschlossen.')
  await button(red, 'panel:army').click()
  await button(red, 'troops').click()
  await button(red, 'form:shield').click()
  await expect
    .poll(() => frames[0].state.squads.filter(u => u.side === 1).every(u => u.formation === 'shield'), opts)
    .toBe(true)
  for (const [id, banner] of [
    [1, 0],
    [2, 2],
  ]) {
    await button(blue, 'panel:army').click()
    await button(blue, 'unit:' + id).click()
    await button(blue, 'form:wedge').click()
    await button(blue, 'take:' + banner).click()
    await button(blue, 'close').click()
  }
  await expect.poll(() => frames[1].state.banners.held[0], { timeout: 100000 }).toBeGreaterThan(0)
  console.log('Rot sieht die beiden blauen Banner. Die Brücke zwischen den Parteien wird kurz unterbrochen.')
  execFileSync('ip', ['link', 'set', 'auenwacht', 'down'])
  try {
    await expect(blue.locator('#status')).toContainText('Der Gegner fehlt', opts)
    const stopped = frames[0].state.tick
    await expect.poll(() => frames[0].status, opts).toBe('paused')
    await blue.waitForTimeout(1400)
    assert.equal(frames[0].state.tick, stopped)
  } finally {
    execFileSync('ip', ['link', 'set', 'auenwacht', 'up'])
  }
  await expect.poll(() => frames[0].status, opts).toBe('playing')
  await expect.poll(() => frames[1].state.banners.held[0], opts).toBeGreaterThan(35)
  console.log('Beide Burgen haben die Waffenruhe beendet. Die Bannerwacht geht weiter.')
  await Promise.all([
    expect(blue.locator('#dialog h2')).toHaveText('Sieg', { timeout: 155000 }),
    expect(red.locator('#dialog h2')).toHaveText('Niederlage', { timeout: 155000 }),
  ])
  await expect.poll(() => frames[1]?.state?.winner, opts).toBe(0)
  assert.equal(frames[0].state.ending, 'banners')
  assert.deepEqual(frames[0].state, frames[1].state)
  assert.deepEqual(errors, [])
  console.log(
    'Die Chroniken beider Burgen stimmen überein. Auenwacht siegt nach',
    frames[0].state.tick / 10,
    'Sekunden.'
  )
} finally {
  await Promise.all(browsers.map(b => b.close()))
  if (instance.exitCode === null && instance.signalCode === null) {
    const ended = once(instance, 'exit')
    instance.kill('SIGINT')
    await ended
  }
}
