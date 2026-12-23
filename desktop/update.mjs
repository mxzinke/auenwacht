/** New editions from the same latest.json and minisign key as the Tauri
 * updater. Checked and downloaded on its own, installed only on request. No
 * address, path or package comes from the page. */
import { spawn } from 'node:child_process'
import { createReadStream, createWriteStream } from 'node:fs'
import { copyFile, mkdir, mkdtemp, open, readFile, rename, rm, stat, writeFile } from 'node:fs/promises'
import { tmpdir } from 'node:os'
import { dirname, join, resolve } from 'node:path'
import { pipeline } from 'node:stream/promises'
import { check, hasher, signature } from './minisign.mjs'

export const RELEASES = 'https://github.com/mxzinke/auenwacht/releases/download/'
export const FILES = { mac: 'Auenwacht-Mac.app.tar.gz', deb: 'Auenwacht-Linux-amd64.deb' }
const LIMIT = 512 * 1024 * 1024
const MISSED = 'Der Herold konnte die Werkstatt nicht erreichen.'
const REFUSED = 'Der Herold konnte die Ausgabe nicht sicher übernehmen.'
const KEPT = 'Die alte Ausgabe bleibt bestehen. Versucht es später noch einmal.'

const SEMVER = /^v?(\d+)\.(\d+)\.(\d+)(?:-([0-9A-Za-z.-]+))?(?:\+[0-9A-Za-z.-]+)?$/
/** Semantic version order: 1 if a is newer, -1 if older, 0 if equal. */
export function compare(a, b) {
  const [x, y] = [SEMVER.exec(a), SEMVER.exec(b)]
  if (!x || !y) throw REFUSED
  for (let i = 1; i < 4; i++) if (+x[i] !== +y[i]) return Math.sign(x[i] - y[i])
  if (!x[4] || !y[4]) return x[4] ? -1 : y[4] ? 1 : 0
  const [p, q] = [x[4].split('.'), y[4].split('.')]
  for (let i = 0; i < Math.max(p.length, q.length); i++) {
    if (p[i] === undefined || q[i] === undefined) return p[i] === undefined ? -1 : 1
    const n = /^\d+$/.test(p[i]) && /^\d+$/.test(q[i])
    if (p[i] !== q[i]) return n ? Math.sign(p[i] - q[i]) : p[i] < q[i] ? -1 : 1
  }
  return 0
}

/** The entry of latest.json for this machine if it brings a newer edition. The
 * address must be the expected release file, exactly as the Tauri app wanted. */
export function pick(manifest, { version, kind, arch }) {
  if (typeof manifest?.version !== 'string' || !FILES[kind]) throw REFUSED
  const next = manifest.version.replace(/^v/, '')
  if (compare(next, version) <= 0) return null
  const a = kind === 'deb' ? 'x86_64' : arch === 'arm64' ? 'aarch64' : 'x86_64'
  const os = kind === 'deb' ? 'linux' : 'darwin'
  const item = [`${os}-${a}-${kind === 'deb' ? 'deb' : 'app'}`, `${os}-${a}`]
    .map(t => manifest.platforms?.[t])
    .find(Boolean)
  if (item?.url !== RELEASES + 'v' + next + '/' + FILES[kind] || typeof item.signature !== 'string') throw REFUSED
  return { version: next, url: item.url, signature: item.signature }
}

/** Throws unless the file carries the release signature for its version. */
export async function verifyFile(path, item, key) {
  if ((await stat(path)).size > LIMIT) throw REFUSED
  const hash = hasher()
  for await (const chunk of createReadStream(path)) hash.update(chunk)
  try {
    const data = await legacy(path, item)
    check({ key, sig: item.signature, version: item.version, digest: hash.digest(), data })
  } catch {
    throw REFUSED
  }
}
// Signatures before minisign 0.6 cover the bytes themselves.
const legacy = async (path, item) => (signature(item.signature).prehashed ? undefined : readFile(path))

function run(command, args, input) {
  return new Promise((done, fail) => {
    const child = spawn(command, args, { stdio: [input ? 'pipe' : 'ignore', 'pipe', 'ignore'] })
    let out = ''
    child.stdout.on('data', d => (out += d))
    child.on('error', fail)
    child.on('exit', code => (code === 0 ? done(out) : fail(Error(command + ' ' + code))))
    if (input) child.stdin.end(input)
  })
}

/** Swap the whole bundle, as the Tauri updater did. An administrator is asked
 * only if the folder of the app is not ours to write. */
async function installMac(pkg) {
  const bundle = resolve(process.execPath, '../../..')
  if (!bundle.endsWith('.app')) throw KEPT
  const stage = await mkdtemp(join(dirname(bundle), '.Auenwacht-')).catch(() => mkdtemp(join(tmpdir(), 'Auenwacht-')))
  try {
    await run('/usr/bin/tar', ['-xzf', pkg, '-C', stage])
    const fresh = join(stage, 'Auenwacht.app')
    const old = join(stage, 'Vorige.app')
    await stat(join(fresh, 'Contents/Info.plist'))
    try {
      await rename(bundle, old)
      await rename(fresh, bundle).catch(async e => {
        await rename(old, bundle)
        throw e
      })
    } catch (e) {
      if (!['EACCES', 'EPERM', 'EXDEV'].includes(e.code)) throw e
      const q = p => "'" + p.replaceAll("'", "'\\''") + "'"
      const swap = `/bin/mv -f ${q(bundle)} ${q(old)} && { /bin/mv ${q(fresh)} ${q(bundle)} || { /bin/mv ${q(old)} ${q(bundle)}; exit 1; }; }`
      await run('/usr/bin/osascript', ['-e', `do shell script ${JSON.stringify(swap)} with administrator privileges`])
    }
    await run('/usr/bin/touch', [bundle]).catch(() => {})
  } finally {
    // The stage may hold the only copy left if putting it back failed too.
    if (await stat(bundle).catch(() => null)) await rm(stage, { recursive: true, force: true }).catch(() => {})
  }
}

/** dpkg with a graphical password prompt, as the Tauri updater did. */
async function installDeb(pkg) {
  const head = Buffer.alloc(21)
  const file = await open(pkg)
  await file.read(head, 0, 21, 0).finally(() => file.close())
  if (head.toString('latin1') !== '!<arch>\ndebian-binary') throw KEPT
  const dir = await mkdtemp(join(tmpdir(), 'auenwacht-'))
  const deb = join(dir, 'auenwacht.deb')
  try {
    await copyFile(pkg, deb)
    try {
      await run('pkexec', ['dpkg', '-i', deb])
    } catch {
      const ask = 'Passwort für die neue Ausgabe von Auenwacht'
      const password = await run('zenity', ['--password', '--title=Auenwacht']).catch(() =>
        run('kdialog', ['--password', ask])
      )
      await run('sudo', ['-S', '-p', '', 'dpkg', '-i', deb], password.trim() + '\n')
    }
  } finally {
    await rm(dir, { recursive: true, force: true })
  }
}

export class Edition {
  /** A checked and downloaded edition, ready to move in. */
  ready = null
  busy = null
  constructor({ net, key, feed, version, kind, arch, dir }) {
    Object.assign(this, { net, key, feed, version, kind, arch, dir })
    this.package = join(dir, 'package')
    this.note = join(dir, 'edition.json')
  }

  /** True once a newer edition lies ready. Offline, a verified earlier
   * download still counts. */
  check() {
    if (!this.kind) return Promise.resolve(false)
    if (this.ready) return Promise.resolve(true)
    return (this.busy ??= this.look().finally(() => (this.busy = null)))
  }
  async look() {
    let manifest
    try {
      const res = await this.net.fetch(this.feed, { cache: 'no-store', signal: AbortSignal.timeout(14000) })
      if (!res.ok) throw Error()
      manifest = await res.json()
    } catch {
      return this.restore()
    }
    const item = pick(manifest, this)
    if (!item) {
      await this.forget()
      return false
    }
    const known = await readFile(this.note, 'utf8').catch(() => '')
    if (
      known !== JSON.stringify(item) ||
      !(await verifyFile(this.package, item, this.key).then(
        () => true,
        () => false
      ))
    )
      await this.download(item)
    this.ready = item
    return true
  }
  async restore() {
    let kept
    try {
      if ((await stat(this.note)).size > 65536) throw Error()
      kept = JSON.parse(await readFile(this.note, 'utf8'))
    } catch {
      throw MISSED
    }
    if (typeof kept?.version !== 'string' || compare(kept.version, this.version) <= 0) throw MISSED
    if (kept.url !== RELEASES + 'v' + kept.version + '/' + FILES[this.kind]) throw REFUSED
    await verifyFile(this.package, kept, this.key)
    this.ready = kept
    return true
  }
  async download(item) {
    await mkdir(this.dir, { recursive: true })
    await this.forget()
    const res = await this.net.fetch(item.url, { signal: AbortSignal.timeout(1200e3) }).catch(() => null)
    if (!res?.ok || !res.body) throw MISSED
    const part = this.package + '.part'
    let size = 0
    await pipeline(
      res.body,
      async function* (chunks) {
        for await (const chunk of chunks) {
          if ((size += chunk.length) > LIMIT) throw REFUSED
          yield chunk
        }
      },
      createWriteStream(part)
    ).catch(e => {
      throw e === REFUSED ? e : MISSED
    })
    await verifyFile(part, item, this.key)
    await rename(part, this.package)
    await writeFile(this.note, JSON.stringify(item)).catch(() => {})
  }
  forget() {
    return Promise.all(
      [this.note, this.package, this.package + '.part'].map(f => rm(f, { force: true }).catch(() => {}))
    )
  }

  /** Check the signature once more right before the app is touched. */
  async adopt() {
    const item = this.ready
    if (!item) throw MISSED
    this.ready = null
    await verifyFile(this.package, item, this.key)
    try {
      await (this.kind === 'mac' ? installMac : installDeb)(this.package)
    } catch {
      throw KEPT
    }
    await this.forget()
  }
}
