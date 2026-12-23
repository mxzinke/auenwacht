/** The desktop window: the same pages as the browser from app://auenwacht,
 * plus save files, the whole screen, the LAN host and signed editions. */
import { app, BrowserWindow, Menu, ipcMain, net, protocol, session, shell } from 'electron'
import { spawn } from 'node:child_process'
import { existsSync, readFileSync } from 'node:fs'
import { mkdir, open, readFile, readdir, rename, rm, stat } from 'node:fs/promises'
import { request } from 'node:http'
import { homedir } from 'node:os'
import { dirname, extname, isAbsolute, join, normalize, sep } from 'node:path'
import { pathToFileURL } from 'node:url'
import { Edition } from './update.mjs'

const { version, desktop: config } = JSON.parse(readFileSync(join(app.getAppPath(), 'package.json'), 'utf8'))
const ORIGIN = 'app://auenwacht'
const packaged = app.isPackaged
const exe = process.platform === 'win32' ? '.exe' : ''
const web = packaged ? join(process.resourcesPath, 'web') : join(app.getAppPath(), 'dist')
const lan = packaged
  ? join(dirname(process.execPath), 'auenwacht-lan' + exe)
  : process.env.AUENWACHT_HOST || join(app.getAppPath(), 'target/release/auenwacht-lan' + exe)

// Saves stay where the Tauri edition kept them, in the data folder named
// after the identifier. The Chromium profile lives next to them.
const xdg = process.env.XDG_DATA_HOME
const home =
  process.platform !== 'linux'
    ? app.getPath('appData')
    : xdg && isAbsolute(xdg)
      ? xdg
      : join(homedir(), '.local/share')
const data = join(home, config.id)
const shelf = join(data, 'Chroniken')
app.setName(config.name)
app.setPath('userData', join(data, 'Electron'))
if (!app.requestSingleInstanceLock()) app.exit(0)

// Chromium keeps WebGPU on Linux behind switches (scripts/browser.mjs). Given
// switches win, so a machine without a graphics card can ask for SwiftShader.
const flag = (name, value) => app.commandLine.hasSwitch(name) || app.commandLine.appendSwitch(name, value)
flag('force_high_performance_gpu')
if (process.platform === 'linux') {
  flag('enable-unsafe-webgpu')
  flag('enable-features', 'Vulkan')
  flag('use-angle', 'vulkan')
  flag('ignore-gpu-blocklist')
}
app.enableSandbox()
protocol.registerSchemesAsPrivileged([
  {
    scheme: 'app',
    privileges: { standard: true, secure: true, supportFetchAPI: true, stream: true, codeCache: true },
  },
])

const CSP = [
  "default-src 'self'",
  "connect-src 'self'",
  "img-src 'self' data: blob:",
  "style-src 'self' 'unsafe-inline'",
  "font-src 'self' data:",
  "script-src 'self' 'wasm-unsafe-eval'",
  "object-src 'none'",
  "base-uri 'none'",
  "form-action 'none'",
  "frame-ancestors 'none'",
].join('; ')
const TYPES = {
  '.html': 'text/html; charset=utf-8',
  '.js': 'text/javascript',
  '.css': 'text/css',
  '.json': 'application/json',
  '.webmanifest': 'application/manifest+json',
  '.wasm': 'application/wasm',
  '.svg': 'image/svg+xml',
}

/** Files only from the web folder, with the policy of the old window. */
async function page(req) {
  try {
    const url = new URL(req.url)
    const path = decodeURIComponent(url.pathname)
    const file = normalize(join(web, path === '/' ? 'index.html' : path))
    if (url.host !== 'auenwacht' || !file.startsWith(web + sep) || path.includes('\0')) throw Error()
    const res = await net.fetch(pathToFileURL(file).href, { headers: req.headers })
    const headers = new Headers(res.headers)
    const type = TYPES[extname(file)]
    if (type) headers.set('Content-Type', type)
    headers.set('Content-Security-Policy', CSP)
    headers.set('X-Content-Type-Options', 'nosniff')
    headers.set('Cache-Control', 'no-cache')
    return new Response(res.body, { status: res.status, headers })
  } catch {
    return new Response('', { status: 404 })
  }
}

/** Links leave the game only for the system browser, and only over https.
 * A licence opens with the text viewer of the system. */
function outside(href) {
  try {
    const url = new URL(href)
    if (url.protocol === 'https:') void shell.openExternal(url.href)
    else if (url.origin === ORIGIN && /^\/licenses\/[A-Za-z0-9]+\.txt$/.test(url.pathname))
      void shell.openPath(join(web, url.pathname))
  } catch {
    /* not an address */
  }
}

// --- Chronicles: the page names a volume, never a path.

const plain = book => {
  if (typeof book !== 'string' || book.length > 16e6) throw 'Dieses Buch ist unlesbar.'
  let v
  try {
    v = JSON.parse(book)
  } catch {
    throw 'Dieses Buch ist unlesbar.'
  }
  if (!v || !Array.isArray(v.towns) || !Number.isInteger(v.tick)) throw 'Dieses Buch ist unlesbar.'
  return v
}
const volume = name => {
  if (typeof name !== 'string' || !/^[a-z0-9-]{1,48}$/.test(name)) throw 'Dieses Buch hat keinen Namen.'
  return join(shelf, name + '.auen')
}
/** Either the whole new book or the whole old one, never half of each. */
async function replace(path, book) {
  await mkdir(shelf, { recursive: true })
  const draft = path.replace(/\.auen$/, '.neu')
  const file = await open(draft, 'w')
  try {
    await file.writeFile(book)
    await file.sync()
  } finally {
    await file.close()
  }
  await rename(draft, path)
}
/** A copy in Downloads that never replaces another file. */
async function carry(book) {
  const name = String(plain(book).towns[0]?.buildings?.[0]?.name ?? '')
    .replace(/[^\p{L}\p{N}-]+/gu, '-')
    .slice(0, 40)
  const dir = app.getPath('downloads')
  for (let i = 1; i < 1000; i++) {
    const path = join(dir, `Auenwacht-${name}${i > 1 ? '-' + i : ''}.auen`)
    let file
    try {
      file = await open(path, 'wx')
    } catch (e) {
      if (e.code === 'EEXIST') continue
      break
    }
    try {
      await file.writeFile(book)
      await file.sync()
      await file.close()
      return null
    } catch {
      await file.close().catch(() => {})
      await rm(path, { force: true })
      break
    }
  }
  throw 'Der Schreiber konnte keine Abschrift ablegen.'
}
/** Newest first, without anything unreadable. */
async function kept() {
  const names = await readdir(shelf).catch(() => [])
  const found = []
  for (const name of names.filter(n => n.endsWith('.auen'))) {
    const s = await stat(join(shelf, name)).catch(() => null)
    if (s?.isFile()) found.push([s.mtimeMs, name])
  }
  found.sort((a, b) => b[0] - a[0])
  const books = []
  for (const [, name] of found.slice(0, 13)) {
    const book = await readFile(join(shelf, name), 'utf8').catch(() => '')
    try {
      plain(book)
      books.push(book)
    } catch {
      /* spoilt pages stay out */
    }
  }
  return books
}

// --- The host of a duel: auenwacht-lan, only while a room is open.

let room = null
function closeRoom() {
  const child = room?.child
  room = null
  if (!child) return
  child.stdin.end()
  setTimeout(() => child.kill(), 3000).unref()
}
async function openRoom({ land, seconds, banners }) {
  if (!['aue', 'forst', 'march'].includes(land) || !Number.isInteger(seconds) || seconds < 0 || seconds > 1800)
    throw 'Der Herold versteht diese Weisung nicht.'
  closeRoom()
  const rules = ['--karte', land, '--modus', banners === true ? 'banner' : 'burg', '--ruhe', String(seconds)]
  const child = spawn(lan, [...rules, '--seiten', web, '--json'], {
    stdio: ['pipe', 'pipe', 'ignore'],
    windowsHide: true,
  })
  const line = await new Promise((done, fail) => {
    let text = ''
    const timer = setTimeout(fail, 15000)
    child.stdout.on('data', d => {
      text += d
      if (!text.includes('\n')) return
      clearTimeout(timer)
      done(text.slice(0, text.indexOf('\n')))
    })
    child.once('error', fail)
    child.once('exit', fail)
  }).catch(() => {
    child.kill()
    throw 'Der Herold kann den Zweikampf nicht eröffnen.'
  })
  const info = JSON.parse(line)
  if (info.error) throw String(info.error)
  room = { child, port: Number(new URL(info.local).port) }
  child.once('exit', () => room?.child === child && (room = null))
  delete info.local
  return JSON.stringify(info)
}
/** The host's own turn goes over loopback like any guest's. */
function frame({ request: body }) {
  if (!room) throw 'Es liegt keine Einladung vor.'
  if (typeof body !== 'string' || body.length > 65536) throw 'Der Brief ist zu lang.'
  return new Promise((done, fail) => {
    const req = request(
      {
        host: '127.0.0.1',
        port: room.port,
        path: '/api/frame',
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        timeout: 3500,
      },
      res => {
        let text = ''
        res.setEncoding('utf8')
        res.on('data', d => (text += d))
        res.on('end', () => {
          if (res.statusCode === 200) return done(text)
          try {
            fail(String(JSON.parse(text).error))
          } catch {
            fail('Der Bote ist ausgeblieben.')
          }
        })
      }
    )
    req.on('timeout', () => req.destroy())
    req.on('error', () => fail('Der Bote ist ausgeblieben.'))
    req.end(body)
  })
}

// --- The window and its commands.

let win = null
const edition = new Edition({
  net,
  key: config.pubkey,
  feed: config.feed,
  version,
  arch: process.arch,
  dir: join(data, 'Electron', 'Ausgabe'),
  // Like the Tauri edition: the Mac bundle and the Debian package, nothing else.
  kind: !packaged
    ? null
    : process.platform === 'darwin'
      ? 'mac'
      : process.execPath === '/usr/lib/auenwacht/auenwacht' && existsSync('/var/lib/dpkg/info/auenwacht.list')
        ? 'deb'
        : null,
})

const commands = {
  leave: () => void setImmediate(() => app.quit()),
  whole_screen: ({ on }) => {
    if (typeof on !== 'boolean') return win.isFullScreen()
    win.setFullScreen(on)
    return on
  },
  save_chronicle: ({ book }) => carry(book),
  keep_chronicle: ({ volume: name, book }) => (plain(book), replace(volume(name), book)),
  kept_chronicles: () => kept(),
  forget_chronicle: async ({ volume: name }) => void (await rm(volume(name), { force: true }).catch(() => {})),
  host_start: openRoom,
  host_frame: frame,
  host_close: () => void closeRoom(),
  check_edition: () => edition.check(),
  adopt_edition: async () => {
    if (room) throw 'Beendet zuerst den Zweikampf.'
    await edition.adopt()
    app.relaunch()
    app.exit(0)
  },
}

ipcMain.handle('auenwacht', async (event, name, args) => {
  const ours = event.sender === win?.webContents && event.senderFrame?.url.startsWith(ORIGIN + '/')
  if (!ours || !Object.hasOwn(commands, name) || typeof args !== 'object' || args === null)
    return { error: 'Fremde Boten bleiben vor dem Tor.' }
  try {
    return { value: (await commands[name](args)) ?? null }
  } catch (e) {
    return { error: typeof e === 'string' ? e : 'Der Burgvogt ist beschäftigt.' }
  }
})

app.on('web-contents-created', (_, contents) => {
  const stay = (e, url) => {
    if (url.startsWith(ORIGIN + '/')) return
    e.preventDefault()
    outside(url)
  }
  contents.on('will-navigate', stay)
  contents.on('will-redirect', stay)
  contents.on('will-attach-webview', e => e.preventDefault())
  contents.setWindowOpenHandler(({ url }) => (outside(url), { action: 'deny' }))
})

function openWindow() {
  win = new BrowserWindow({
    title: config.name,
    width: 1440,
    height: 900,
    minWidth: 800,
    minHeight: 540,
    center: true,
    show: false,
    backgroundColor: '#112030',
    autoHideMenuBar: true,
    icon: process.platform === 'darwin' ? undefined : join(web, 'icon-512.png'),
    webPreferences: {
      preload: join(import.meta.dirname, 'preload.cjs'),
      contextIsolation: true,
      sandbox: true,
      nodeIntegration: false,
      webSecurity: true,
      spellcheck: false,
      navigateOnDragDrop: false,
      devTools: !packaged,
      // Hidden windows may idle. A visible one paints at the display rate,
      // and src/cadence.ts decides how much of that the valley needs.
      backgroundThrottling: true,
    },
  })
  win.on('page-title-updated', e => e.preventDefault())
  win.once('ready-to-show', () => win.show())
  let crashes = 0
  win.webContents.on('render-process-gone', (_, details) => {
    if (details.reason !== 'clean-exit' && crashes++ < 2) win.reload()
  })
  win.on('closed', () => (win = null))
  void win.loadURL(ORIGIN + '/index.html')
}

app.on('second-instance', () => {
  if (win?.isMinimized()) win.restore()
  win?.focus()
})
app.on('window-all-closed', () => app.quit())
app.on('will-quit', closeRoom)

app.whenReady().then(() => {
  const allowed = new Set(['fullscreen', 'clipboard-sanitized-write'])
  const s = session.defaultSession
  s.setPermissionRequestHandler((_, permission, done, details) =>
    done(allowed.has(permission) && details.requestingUrl.startsWith(ORIGIN + '/'))
  )
  s.setPermissionCheckHandler((_, permission, origin) => allowed.has(permission) && origin === ORIGIN)
  s.setDevicePermissionHandler(() => false)
  s.on('will-download', e => e.preventDefault())
  protocol.handle('app', page)
  Menu.setApplicationMenu(
    process.platform === 'darwin'
      ? Menu.buildFromTemplate([{ role: 'appMenu' }, { role: 'editMenu' }, { role: 'windowMenu' }])
      : null
  )
  openWindow()
})
