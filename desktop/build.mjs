/** Assemble the desktop app from the official Electron release, the built web
 * pages and the LAN host. Works on Linux for every target:
 *
 *   node desktop/build.mjs [linux-x64|darwin-universal|win32-x64] [path/to/auenwacht-lan]
 *
 * Without a path the host is built here, for the Mac only on a Mac. The app
 * lies in target/desktop/<target>/ afterwards, not yet signed or packed. The
 * scripts/*-bundle.sh scripts do that. */
import { downloadArtifact } from '@electron/get'
import { createPackage, getRawHeader } from '@electron/asar'
import { flipFuses, FuseV1Options as F, FuseVersion } from '@electron/fuses'
import { execFileSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import fs from 'node:fs'
import { createRequire } from 'node:module'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'

process.chdir(fileURLToPath(new URL('..', import.meta.url)))
const require = createRequire(import.meta.url)
const { version: electron } = require('electron/package.json')
const checksums = require('electron/checksums.json')
const pkg = JSON.parse(fs.readFileSync('package.json', 'utf8'))
const { id, name } = pkg.desktop
const host = { darwin: 'darwin-universal', win32: 'win32-x64' }[process.platform] ?? 'linux-x64'
const [target = host, given] = process.argv.slice(2)
const out = join('target/desktop', target)

if (!fs.existsSync('dist/index.html')) throw Error('Zuerst die Webausgabe bauen: npm run build')
fs.rmSync(out, { recursive: true, force: true })
fs.mkdirSync(out, { recursive: true })
const lan = given ?? hostProgram()

/** The host without embedded pages: the app gives it its own. */
function hostProgram() {
  const build = triple => {
    const args = [
      'build',
      '--locked',
      '--release',
      '-p',
      'auenwacht-lan',
      '--no-default-features',
      '--target',
      triple,
    ]
    execFileSync('cargo', args, { stdio: 'inherit' })
    return `target/${triple}/release/auenwacht-lan${triple.includes('windows') ? '.exe' : ''}`
  }
  if (target === 'linux-x64') return build('x86_64-unknown-linux-gnu')
  if (target === 'win32-x64') return build('x86_64-pc-windows-gnu')
  const both = ['aarch64-apple-darwin', 'x86_64-apple-darwin'].map(t => fs.readFileSync(build(t)))
  fs.writeFileSync(join(out, '.auenwacht-lan'), fat(...both), { mode: 0o755 })
  return join(out, '.auenwacht-lan')
}

/** The release zip, checked against the checksums of the electron package. */
async function release(platform, arch) {
  const zip = await downloadArtifact({ version: electron, artifactName: 'electron', platform, arch, checksums })
  const dir = join(out, `.${platform}-${arch}`)
  execFileSync('unzip', ['-q', zip, '-d', dir])
  return dir
}

/** Only main, preload and the update code go into the archive. */
async function archive(dest) {
  const stage = join(out, '.asar')
  fs.mkdirSync(stage)
  for (const f of ['main.mjs', 'update.mjs', 'minisign.mjs', 'preload.cjs'])
    fs.copyFileSync('desktop/' + f, join(stage, f))
  const { version, description, license } = pkg
  const app = { name: pkg.name, productName: name, version, description, license, type: 'module', main: 'main.mjs' }
  fs.writeFileSync(join(stage, 'package.json'), JSON.stringify({ ...app, desktop: pkg.desktop }, null, 2))
  await createPackage(stage, dest)
  fs.rmSync(stage, { recursive: true })
  return createHash('sha256').update(getRawHeader(dest).headerString).digest('hex')
}

/** Everything the game itself brings: pages, host, licences. */
async function fill(resources, bin, exe = '') {
  fs.rmSync(join(resources, 'default_app.asar'), { force: true })
  const hash = await archive(join(resources, 'app.asar'))
  fs.cpSync('dist', join(resources, 'web'), { recursive: true })
  fs.copyFileSync(lan, join(bin, 'auenwacht-lan' + exe))
  fs.chmodSync(join(bin, 'auenwacht-lan' + exe), 0o755)
  return hash
}

/** Only German and English: Chromium falls back to English for the rest. */
function languages(dir, keep) {
  for (const entry of fs.readdirSync(dir))
    if (/\.(pak|lproj)$/.test(entry) && !keep.test(entry)) fs.rmSync(join(dir, entry), { recursive: true })
}

const fuses = (binary, integrity) =>
  flipFuses(binary, {
    version: FuseVersion.V1,
    resetAdHocDarwinSignature: false,
    [F.RunAsNode]: false,
    [F.EnableCookieEncryption]: false,
    [F.EnableNodeOptionsEnvironmentVariable]: false,
    [F.EnableNodeCliInspectArguments]: false,
    [F.EnableEmbeddedAsarIntegrityValidation]: integrity,
    [F.OnlyLoadAppFromAsar]: true,
    [F.LoadBrowserProcessSpecificV8Snapshot]: false,
    [F.GrantFileProtocolExtraPrivileges]: false,
    [F.WasmTrapHandlers]: true,
  })

/** Linux and Windows share one layout: a folder with the program in it. */
async function folder(platform, folderName, program, exe) {
  const app = join(out, folderName)
  fs.renameSync(await release(platform, 'x64'), app)
  fs.renameSync(join(app, 'electron' + exe), join(app, program + exe))
  fs.renameSync(join(app, 'LICENSE'), join(app, 'LICENSE.electron.txt'))
  fs.rmSync(join(app, 'version'))
  languages(join(app, 'locales'), /^(de|en-US)\.pak$/)
  await fill(join(app, 'resources'), app, exe)
  await fuses(join(app, program + exe), false)
}

// --- macOS: one bundle for Intel and Apple Silicon, put together without lipo.

const MH_MAGIC_64 = 0xfeedfacf
const isThin = b => b.length > 32 && b.readUInt32LE(0) === MH_MAGIC_64
/** A fat Mach-O from two thin ones, Intel first, as lipo writes it. */
function fat(a, b) {
  const slices = [a, b].sort((x, y) => x.readUInt32LE(4) - y.readUInt32LE(4))
  const header = Buffer.alloc(8 + 20 * slices.length)
  header.writeUInt32BE(0xcafebabe, 0)
  header.writeUInt32BE(slices.length, 4)
  const parts = [header]
  let offset = header.length
  slices.forEach((slice, i) => {
    const cpu = slice.readUInt32LE(4)
    const align = cpu === 0x0100000c ? 14 : 12
    const start = Math.ceil(offset / 2 ** align) * 2 ** align
    parts.push(Buffer.alloc(start - offset), slice)
    header.writeUInt32BE(cpu, 8 + i * 20)
    header.writeUInt32BE(slice.readUInt32LE(8) & 0x00ffffff, 12 + i * 20)
    header.writeUInt32BE(start, 16 + i * 20)
    header.writeUInt32BE(slice.length, 20 + i * 20)
    header.writeUInt32BE(align, 24 + i * 20)
    offset = start + slice.length
  })
  return Buffer.concat(parts)
}
/** Same files stay, two thin binaries become one fat one, anything else that
 * differs is an error. The old signatures go, the bundle is signed anew. */
function merge(a, b, dest) {
  fs.mkdirSync(dest)
  const names = new Set([...fs.readdirSync(a), ...fs.readdirSync(b)])
  for (const entry of [...names].filter(n => n !== '_CodeSignature')) {
    const [x, y, to] = [join(a, entry), join(b, entry), join(dest, entry)]
    if (!fs.existsSync(x) || !fs.existsSync(y)) {
      fs.cpSync(fs.existsSync(x) ? x : y, to, { recursive: true, verbatimSymlinks: true })
      continue
    }
    const [s, t] = [fs.lstatSync(x), fs.lstatSync(y)]
    if (s.isSymbolicLink() && t.isSymbolicLink() && fs.readlinkSync(x) === fs.readlinkSync(y))
      fs.symlinkSync(fs.readlinkSync(x), to)
    else if (s.isDirectory() && t.isDirectory()) merge(x, y, to)
    else if (s.isFile() && t.isFile()) {
      const [p, q] = [fs.readFileSync(x), fs.readFileSync(y)]
      if (p.equals(q)) fs.writeFileSync(to, p)
      else if (isThin(p) && isThin(q)) fs.writeFileSync(to, fat(p, q))
      else throw Error('Unterschiedlich in beiden Fassungen: ' + to)
      fs.chmodSync(to, s.mode & 0o777)
    } else throw Error('Unterschiedlich in beiden Fassungen: ' + to)
  }
}

/** Changes to an XML property list. A key set to null is removed. */
function plist(file, changes) {
  const code = [
    'import json, plistlib, sys',
    'path, changes = sys.argv[1], json.loads(sys.argv[2])',
    'data = plistlib.loads(open(path, "rb").read())',
    'for k, v in changes.items():',
    '    data.pop(k, None) if v is None else data.__setitem__(k, v)',
    'open(path, "wb").write(plistlib.dumps(data))',
  ].join('\n')
  execFileSync('python3', ['-c', code, file, JSON.stringify(changes)])
}

async function mac() {
  const [arm, intel] = [await release('darwin', 'arm64'), await release('darwin', 'x64')]
  const app = join(out, name + '.app')
  merge(join(arm, 'Electron.app'), join(intel, 'Electron.app'), app)
  const contents = join(app, 'Contents')
  const resources = join(contents, 'Resources')
  fs.renameSync(join(contents, 'MacOS/Electron'), join(contents, 'MacOS', name))
  fs.rmSync(join(resources, 'electron.icns'))
  fs.copyFileSync('desktop/icons/icon.icns', join(resources, 'icon.icns'))
  fs.copyFileSync(join(arm, 'LICENSE'), join(resources, 'LICENSE.electron.txt'))
  fs.copyFileSync(join(arm, 'LICENSES.chromium.html'), join(resources, 'LICENSES.chromium.html'))
  const keep = /^(de|en)(_FEMININE|_MASCULINE|_NEUTER)?\.lproj$|\.pak$/
  languages(resources, keep)
  languages(join(contents, 'Frameworks/Electron Framework.framework/Versions/A/Resources'), keep)
  const hash = await fill(resources, join(contents, 'MacOS'))
  plist(join(contents, 'Info.plist'), {
    CFBundleDevelopmentRegion: 'de',
    CFBundleDisplayName: name,
    CFBundleName: name,
    CFBundleExecutable: name,
    CFBundleIconFile: 'icon.icns',
    CFBundleIdentifier: id,
    CFBundleShortVersionString: pkg.version,
    CFBundleVersion: pkg.version,
    LSApplicationCategoryType: 'public.app-category.strategy-games',
    LSMinimumSystemVersion: '13.0',
    LSSupportsGameMode: true,
    GCSupportsGameMode: true,
    ElectronAsarIntegrity: { 'Resources/app.asar': { algorithm: 'SHA256', hash } },
    NSLocalNetworkUsageDescription: 'Auenwacht öffnet auf Euren Wunsch die Tore für einen Gast im selben Haus.',
    // The game asks for none of these, and the window refuses them.
    NSAudioCaptureUsageDescription: null,
    NSBluetoothAlwaysUsageDescription: null,
    NSBluetoothPeripheralUsageDescription: null,
    NSCameraUsageDescription: null,
    NSMicrophoneUsageDescription: null,
    NSAppTransportSecurity: null,
  })
  // Electron finds its helpers under their own names. They get our id and name
  // their program, which Electron leaves out and signing tools look for.
  for (const helper of fs.readdirSync(join(contents, 'Frameworks')).filter(f => f.endsWith('.app'))) {
    const info = join(contents, 'Frameworks', helper, 'Contents/Info.plist')
    plist(info, { CFBundleIdentifier: id + '.helper', CFBundleExecutable: helper.slice(0, -4) })
  }
  await fuses(app, true)
  fs.rmSync(arm, { recursive: true })
  fs.rmSync(intel, { recursive: true })
  fs.rmSync(join(out, '.auenwacht-lan'), { force: true })
}

if (target === 'linux-x64') await folder('linux', 'auenwacht', 'auenwacht', '')
else if (target === 'win32-x64') await folder('win32', name, name, '.exe')
else if (target === 'darwin-universal') await mac()
else throw Error('Unbekanntes Ziel ' + target)
console.log('Zusammengestellt ·', out)
