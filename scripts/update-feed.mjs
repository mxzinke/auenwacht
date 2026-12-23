/** Sign final packages only, or verify a downloaded release with --verify DIR.
 * The private key never crosses the repository boundary. Same key, signature
 * format and latest.json as the Tauri edition, so installed Tauri and Electron
 * editions both accept the packages. minisign checks them independently.
 */
import { execFileSync } from 'node:child_process'
import { mkdtempSync, rmSync, readFileSync, writeFileSync, statSync, existsSync } from 'node:fs'
import { join, resolve } from 'node:path'
import { homedir, tmpdir } from 'node:os'
import assert from 'node:assert/strict'
import { fileURLToPath } from 'node:url'
import { publicKeyText, secretKey, signText } from '../desktop/minisign.mjs'
import { pick, verifyFile } from '../desktop/update.mjs'

process.chdir(fileURLToPath(new URL('../', import.meta.url)))
const sign = process.argv[2] === '--sign'
assert(sign || process.argv[2] === '--verify', 'Aufruf mit --sign oder --verify [Verzeichnis]')
const contents = path => readFileSync(path, 'utf8').trim()
const { version, desktop } = JSON.parse(contents('package.json'))
const dir = resolve(process.argv[3] || 'target/release-archives')
const manifest = join(dir, 'latest.json')
const tag = 'v' + version
const pubkey = desktop.pubkey
const key = process.env.TAURI_SIGNING_PRIVATE_KEY_PATH || join(homedir(), '.config/auenwacht/updates.key')
const staging = mkdtempSync(join(tmpdir(), 'auenwacht-'))
const release = 'https://github.com/mxzinke/auenwacht/releases/download/' + tag + '/'
const packages = [
  ['Auenwacht-Linux-amd64.deb', ['linux-x86_64-deb'], 'deb'],
  ['Auenwacht-Mac.app.tar.gz', ['darwin-x86_64', 'darwin-aarch64'], 'mac'],
]
const keyLine = base64 => Buffer.from(base64, 'base64').toString().split('\n')[1]
try {
  const pkg = sign
    ? {
        version,
        notes: 'Der Herold bringt eine neue Ausgabe von Auenwacht.',
        pub_date: new Date().toISOString(),
        platforms: {},
      }
    : JSON.parse(contents(manifest))
  assert.equal(pkg.version, version)
  assert(Number.isFinite(Date.parse(pkg.pub_date)))
  let secret
  if (sign) {
    assert.equal(statSync(key).mode & 0o077, 0, 'Den privaten Schlüssel nur für den Besitzer lesbar machen.')
    if (existsSync(key + '.pub'))
      assert(contents(key + '.pub') === pubkey, 'Der Schlüssel gehört nicht zu dieser Ausgabe.')
    secret = await secretKey(contents(key), process.env.TAURI_SIGNING_PRIVATE_KEY_PASSWORD ?? '')
    assert.equal(keyLine(publicKeyText(secret)), keyLine(pubkey), 'Der Schlüssel gehört nicht zu dieser Ausgabe.')
  }
  writeFileSync(join(staging, 'key.pub'), Buffer.from(pubkey, 'base64'))
  for (const [file, targets, kind] of packages) {
    const path = join(dir, file)
    assert(statSync(path).size > 1000000)
    if (kind === 'deb') {
      assert.equal(execFileSync('dpkg-deb', ['-f', path, 'Package'], { encoding: 'utf8' }).trim(), 'auenwacht')
      assert.equal(execFileSync('dpkg-deb', ['-f', path, 'Version'], { encoding: 'utf8' }).trim(), version)
      assert.equal(execFileSync('dpkg-deb', ['-f', path, 'Architecture'], { encoding: 'utf8' }).trim(), 'amd64')
    } else {
      execFileSync('python3', [
        '-c',
        [
          'import tarfile, plistlib, sys',
          'with tarfile.open(sys.argv[1]) as archive:',
          '  app = "Auenwacht.app/Contents/"',
          '  plist = plistlib.load(archive.extractfile(app+"Info.plist"))',
          '  assert plist["CFBundleShortVersionString"] == sys.argv[2]',
          '  assert plist["CFBundleIdentifier"] == "io.github.mxzinke.auenwacht"',
          '  assert archive.getmember(app+"MacOS/"+plist["CFBundleExecutable"]).mode & 0o111',
          '  assert archive.getmember(app+"_CodeSignature/CodeResources").size > 0',
          '  assert all(m.name.startswith("Auenwacht.app/") or m.name=="Auenwacht.app" for m in archive)',
        ].join('\n'),
        path,
        version,
      ])
    }
    if (sign) {
      const trusted = `timestamp:${Math.floor(Date.now() / 1000)}\tfile:${file}\tversion:${version}`
      const signature = signText(secret, readFileSync(path), trusted)
      writeFileSync(path + '.sig', Buffer.from(signature, 'base64'))
      for (const target of targets) pkg.platforms[target] = { url: release + file, signature }
    }
    for (const target of targets) {
      const item = pkg.platforms[target]
      assert.equal(item.url, release + file)
      // What the app itself checks, for both kinds of Mac.
      const arch = target.includes('aarch64') ? 'arm64' : 'x64'
      assert.deepEqual(pick(pkg, { version: '0.0.1', kind, arch }), {
        version,
        url: item.url,
        signature: item.signature,
      })
      await verifyFile(path, { version, url: item.url, signature: item.signature }, pubkey)
      const sig = Buffer.from(item.signature, 'base64')
      writeFileSync(join(staging, 'key.sig'), sig)
      execFileSync('minisign', [
        '-V',
        '-q',
        '-p',
        join(staging, 'key.pub'),
        '-x',
        join(staging, 'key.sig'),
        '-m',
        path,
      ])
      const trusted = sig
        .toString()
        .split('\n')
        .find(row => row.startsWith('trusted comment: '))
      assert(trusted?.split('\t').includes('version:' + version))
      assert(trusted?.split('\t').includes('file:' + file))
      console.log('Siegel geprüft ·', target, version)
    }
  }
  if (sign) writeFileSync(manifest, JSON.stringify(pkg, null, 2) + '\n')
} finally {
  rmSync(staging, { recursive: true, force: true })
}
