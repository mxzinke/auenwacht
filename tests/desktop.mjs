// Smoke test of the desktop app on Linux, run after scripts/linux-bundle.sh or
// npm run package:  xvfb-run -a node tests/desktop.mjs [path/to/auenwacht]
// First the herald's seal, then the real program: play, save, leave, return,
// come back like a Tauri player without local storage, host a duel for a
// second browser, and lose the main process while the room is open.
import { chromium, expect } from '@playwright/test'
import { execFileSync, spawn } from 'node:child_process'
import { generateKeyPairSync, randomBytes } from 'node:crypto'
import { once } from 'node:events'
import { existsSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { createServer } from 'node:http'
import { tmpdir } from 'node:os'
import { extname, join, normalize, sep } from 'node:path'
import assert from 'node:assert/strict'
import { publicKeyText, signText } from '../desktop/minisign.mjs'
import { Edition, FILES, RELEASES, compare, pick, verifyFile } from '../desktop/update.mjs'
import { software } from '../scripts/browser.mjs'

const program = process.argv[2] || 'target/desktop/linux-x64/auenwacht/auenwacht'
const work = mkdtempSync(join(tmpdir(), 'auenwacht-desktop-'))
const opts = { timeout: 90000 }
const chrome =
  process.env.CHROMIUM || (existsSync('/usr/bin/chromium') ? '/usr/bin/chromium' : chromium.executablePath())
const running = new Set()
const button = (page, id) => page.locator('[data-do="' + id + '"]:visible').first()

// --- The seal, with a key made for this test only.

function keypair() {
  const { privateKey } = generateKeyPairSync('ed25519')
  const pub = privateKey.export({ format: 'jwk' })
  return {
    id: randomBytes(8),
    key: privateKey,
    pub: Buffer.from(pub.x, 'base64url'),
  }
}
async function seal() {
  const own = keypair(),
    stranger = keypair()
  const key = publicKeyText(own)
  const deb = join(work, 'package.deb')
  writeFileSync(deb, Buffer.concat([Buffer.from('!<arch>\ndebian-binary'), randomBytes(300000)]))
  const signed = (secret, version, file = 'Auenwacht-Linux-amd64.deb') =>
    signText(secret, readFileSync(deb), `timestamp:1\tfile:${file}\tversion:${version}`)
  const item = (version, signature) => ({ version, url: RELEASES + 'v' + version + '/' + FILES.deb, signature })
  await verifyFile(deb, item('9.1.0', signed(own, '9.1.0')), key)
  const refused = async (what, entry, path = deb) =>
    assert.rejects(verifyFile(path, entry, key), /sicher übernehmen/, what)
  await refused('fremder Schlüssel', item('9.1.0', signed(stranger, '9.1.0')))
  await refused('falsche Version', item('9.1.1', signed(own, '9.1.0')))
  const cut = join(work, 'cut.deb')
  writeFileSync(cut, readFileSync(deb).subarray(0, 200000))
  await refused('abgeschnitten', item('9.1.0', signed(own, '9.1.0')), cut)
  const forged = Buffer.from(signed(own, '9.1.0'), 'base64').toString().replace('version:9.1.0', 'version:9.2.0')
  await refused('veränderter Kommentar', item('9.2.0', Buffer.from(forged).toString('base64')))
  // The real minisign accepts what we sign, if it is installed.
  try {
    writeFileSync(join(work, 'k.pub'), Buffer.from(key, 'base64'))
    writeFileSync(join(work, 'p.sig'), Buffer.from(signed(own, '9.1.0'), 'base64'))
    execFileSync('minisign', ['-Vq', '-p', join(work, 'k.pub'), '-x', join(work, 'p.sig'), '-m', deb])
    console.log('minisign bestätigt das Siegel.')
  } catch (e) {
    if (e.code !== 'ENOENT') throw e
  }
  // The feed: only newer editions, only the expected address.
  const feed = (version, url = RELEASES + 'v' + version + '/' + FILES.deb) => ({
    version,
    platforms: { 'linux-x86_64-deb': { url, signature: signed(own, version) } },
  })
  const here = { version: '0.5.2', kind: 'deb', arch: 'x64' }
  assert.equal(pick(feed('0.5.2'), here), null)
  assert.equal(pick(feed('0.6.0-beta.1'), { ...here, version: '0.6.0' }), null)
  assert(compare('0.6.0', '0.6.0-beta.2') > 0 && compare('0.10.0', '0.9.9') > 0)
  assert.throws(() => pick(feed('0.6.0', 'https://example.org/evil.deb'), here), /sicher übernehmen/)
  // Download, keep, find again without a network, refuse a spoilt cache.
  const server = createServer((req, res) => {
    if (req.url === '/latest.json') return res.end(JSON.stringify(feed('0.6.0')))
    if (req.url.endsWith(FILES.deb)) return res.end(readFileSync(deb))
    res.writeHead(404).end()
  }).listen(0, '127.0.0.1')
  await once(server, 'listening')
  const local = 'http://127.0.0.1:' + server.address().port
  const net = { fetch: (url, o) => fetch(url.startsWith(RELEASES) ? local + '/' + url.split('/').pop() : url, o) }
  const options = { net, key, version: '0.5.2', kind: 'deb', arch: 'x64', dir: join(work, 'edition') }
  assert.equal(await new Edition({ ...options, feed: local + '/latest.json' }).check(), true)
  server.close()
  const offline = new Edition({ ...options, feed: local + '/latest.json' })
  assert.equal(await offline.check(), true)
  writeFileSync(join(work, 'edition/package'), 'verdorben')
  await assert.rejects(new Edition({ ...options, feed: local + '/latest.json' }).check(), /sicher übernehmen/)
  console.log('Siegel geprüft: gut, fremd, falsche Version, abgeschnitten, Kommentar, Feed und Zwischenspeicher.')
}

// --- The game's https page, here from localhost, which is a secure origin too.

const TYPES = { '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.wasm': 'application/wasm' }
const site = createServer((req, res) => {
  const root = join(process.cwd(), 'dist')
  const path = decodeURIComponent(new URL(req.url, 'http://x').pathname)
  const file = normalize(join(root, path.endsWith('/') ? path + 'index.html' : path))
  if (!file.startsWith(root + sep) || !existsSync(file)) return res.writeHead(404).end()
  res.writeHead(200, { 'Content-Type': TYPES[extname(file)] ?? 'application/octet-stream' })
  res.end(readFileSync(file))
}).listen(0, '127.0.0.1')
await once(site, 'listening')
const pages = 'http://127.0.0.1:' + site.address().port + '/'

// --- The program itself.

const env = {
  AUENWACHT_SEITE: pages,
  ...process.env,
  HOME: join(work, 'home'),
  XDG_DATA_HOME: join(work, 'share'),
  XDG_CONFIG_HOME: join(work, 'config'),
  XDG_CACHE_HOME: join(work, 'cache'),
}
const shelf = join(env.XDG_DATA_HOME, 'io.github.mxzinke.auenwacht', 'Chroniken')
const hosts = () => {
  try {
    return execFileSync('pgrep', ['-f', 'auenwacht-lan.*--json'], { encoding: 'utf8' }).trim()
  } catch {
    return ''
  }
}

async function launch() {
  const child = spawn(program, [...software, '--remote-debugging-port=0'], {
    env,
    stdio: ['ignore', 'ignore', 'pipe'],
  })
  running.add(child)
  child.once('exit', () => running.delete(child))
  let text = ''
  const address = await new Promise((done, fail) => {
    child.stderr.on('data', d => {
      text += d
      const found = text.match(/DevTools listening on (ws:\S+)/)
      if (found) done(found[1])
    })
    child.once('exit', code => fail(Error('Die App endete vorzeitig mit ' + code + '\n' + text)))
  })
  const browser = await chromium.connectOverCDP(address.replace(/^ws/, 'http').replace(/\/devtools.*/, ''))
  const context = browser.contexts()[0]
  const page = context.pages().find(p => p.url().startsWith('app://')) ?? (await context.waitForEvent('page'))
  page.setDefaultTimeout(opts.timeout)
  // Nothing is painted, so the first picture does not take minutes.
  if (!(await page.evaluate(() => localStorage.getItem('auenwacht.blind')))) {
    await page.evaluate(() => {
      localStorage.setItem('auenwacht.blind', '1')
      localStorage.setItem('auenwacht.settings.1', JSON.stringify({ quality: 'low' }))
    })
    await page.reload()
  }
  await expect(page.locator('#splash')).toBeHidden(opts)
  return { child, browser, page }
}
const auto = page => page.evaluate(() => JSON.parse(localStorage.getItem('auenwacht.auto.1') ?? 'null'))

async function play() {
  const { child, page } = await launch()
  assert.equal(await page.evaluate(() => typeof window.auenwacht?.invoke), 'function')
  assert.equal(await page.evaluate(() => typeof window.require), 'undefined')
  await button(page, 'dialog:new').click()
  await button(page, 'start:campaign').click()
  await expect(page.locator('#arrival')).toBeHidden(opts)
  await expect(page.locator('#dock .door')).toHaveCount(4)
  await page.waitForTimeout(4000)
  await button(page, 'dialog:menu').click()
  await button(page, 'quit').click()
  const [code] = await once(child, 'exit')
  assert.equal(code, 0)
  const files = readdirSync(shelf).filter(f => f.endsWith('.auen'))
  assert.equal(files.length, 1)
  const book = JSON.parse(readFileSync(join(shelf, files[0]), 'utf8'))
  assert(book.tick > 0 && files[0] === book.volume + '.auen')
  console.log('Gesichert und beendet ·', files[0], '· Tick', book.tick)
  return book
}

async function duel(book) {
  const { child, page } = await launch()
  await expect(page.locator('#arrival [data-do="enter"]')).toContainText('Weiterspielen')
  const kept = await auto(page)
  assert.equal(kept.volume, book.volume)
  assert(kept.tick >= book.tick)
  console.log('Neu geöffnet, der Stand ist da · Tick', kept.tick)
  assert.equal(hosts(), '')
  await button(page, 'dialog:lan').click()
  await button(page, 'truce:0').click()
  await button(page, 'host').click()
  await expect(page.locator('#dialog')).toContainText('Einladungsbrief', opts)
  const short = (await page.locator('#dialog .address b').first().textContent()).trim()
  const link = await page.locator('#dialog .cipher.wide').getAttribute('data-link')
  const code = (await page.locator('#dialog .password b').textContent()).trim()
  assert.match(short, /^[\d.]+:\d+$/)
  assert(link.startsWith(pages + '#gast='), link)
  assert.notEqual(hosts(), '')
  // The guest types the short address, names the code and continues on the
  // https page, from where the data channel leads back to the host.
  const guest = await chromium.launch({ executablePath: chrome, args: [...software, '--disable-dev-shm-usage'] })
  try {
    const red = await guest.newPage({ viewport: { width: 960, height: 620 } })
    await red.addInitScript(() => localStorage.setItem('auenwacht.blind', '1'))
    await red.goto('http://' + short + '/')
    await red.getByLabel('Losung', { exact: true }).fill(code)
    await red.getByRole('button', { name: 'Eintritt erbitten' }).click()
    await red.waitForURL(pages, opts)
    await expect(red.locator('#splash')).toBeHidden(opts)
    await expect(red.locator('#dialog')).toBeHidden(opts)
    await expect(page.locator('#dialog')).toBeHidden(opts)
    await expect(red.locator('#realm')).toContainText('Rot')
    await expect(page.locator('#realm')).toContainText('Blau')
    await button(red, 'door:guard').click()
    await button(red, 'troops').click()
    await button(red, 'form:shield').click()
    await expect(button(red, 'form:shield')).toHaveClass(/lit/, opts)
    console.log('Zweikampf über', short, '· der Gast kam über die https-Seite und den Datenkanal.')
  } finally {
    await guest.close()
  }
  // Even a crash of the app takes the host down with it.
  child.kill('SIGKILL')
  await once(child, 'exit')
  await expect.poll(hosts, { timeout: 5000 }).toBe('')
  console.log('Hauptprozess beendet, der Gastgeber ist mit ihm gegangen.')
}

/** A Tauri player brings files but no Chromium storage. */
async function tauri(book) {
  rmSync(join(env.XDG_DATA_HOME, 'io.github.mxzinke.auenwacht', 'Electron'), { recursive: true })
  const { child, page } = await launch()
  await expect(page.locator('#arrival [data-do="enter"]')).toContainText('Weiterspielen')
  assert.equal((await auto(page)).volume, book.volume)
  console.log('Ohne Speicher des Fensters findet der Schreiber die Chronik als Datei wieder.')
  await page.evaluate(() => window.auenwacht.invoke('leave'))
  assert.equal((await once(child, 'exit'))[0], 0)
}

try {
  await seal()
  const book = await play()
  await duel(book)
  await tauri(book)
  console.log('Die Fassung für daheim hat alle Proben bestanden.')
} finally {
  site.close()
  for (const child of running) child.kill('SIGKILL')
  rmSync(work, { recursive: true, force: true })
}
