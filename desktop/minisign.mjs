/** minisign signatures as the Tauri updater wrote and checked them: Ed25519,
 * usually over a BLAKE2b-512 hash ("ED"), and a global signature that seals
 * the trusted comment with the version. Plain node:crypto, no dependencies. */
import { createHash, createPrivateKey, createPublicKey, scrypt, sign, verify } from 'node:crypto'

const SPKI = Buffer.from('302a300506032b6570032100', 'hex')
const PKCS8 = Buffer.from('302e020100300506032b657004220420', 'hex')

/** The base64 lines of a minisign file, after the untrusted comment. */
function lines(text) {
  const rows = text.replace(/\r/g, '').split('\n')
  if (!rows[0]?.startsWith('untrusted comment:')) throw Error('not a minisign file')
  return rows
}

/** A public key as written in the old tauri.conf.json: base64 of the key file. */
export function publicKey(base64) {
  const raw = Buffer.from(lines(Buffer.from(base64, 'base64').toString())[1], 'base64')
  if (raw.length !== 42 || raw.toString('latin1', 0, 2) !== 'Ed') throw Error('not an Ed25519 key')
  return {
    id: raw.subarray(2, 10),
    key: createPublicKey({ key: Buffer.concat([SPKI, raw.subarray(10)]), format: 'der', type: 'spki' }),
  }
}

/** A signature as found in latest.json: base64 of the whole .sig file. */
export function signature(base64) {
  const rows = lines(Buffer.from(base64, 'base64').toString())
  const raw = Buffer.from(rows[1] ?? '', 'base64')
  const trusted = rows[2]?.startsWith('trusted comment: ') ? rows[2].slice(17) : null
  const global = Buffer.from(rows[3] ?? '', 'base64')
  const algorithm = raw.toString('latin1', 0, 2)
  if (raw.length !== 74 || !['Ed', 'ED'].includes(algorithm) || trusted === null || global.length !== 64)
    throw Error('malformed signature')
  return { prehashed: algorithm === 'ED', id: raw.subarray(2, 10), bytes: raw.subarray(10), trusted, global }
}

export const hasher = () => createHash('blake2b512')

/** Version the release was signed for, from the trusted comment. */
export const signedVersion = trusted =>
  trusted
    .split('\t')
    .find(f => f.startsWith('version:'))
    ?.slice(8) ?? null

/** Throws unless `data` (or its BLAKE2b-512 `digest` for "ED") carries a good
 * signature of `key` whose sealed comment names exactly `version`. */
export function check({ key, sig, version, data, digest }) {
  const k = publicKey(key)
  const s = signature(sig)
  if (!k.id.equals(s.id)) throw Error('signed with another key')
  const message = s.prehashed ? (digest ?? hasher().update(data).digest()) : data
  if (!message || !verify(null, message, k.key, s.bytes)) throw Error('signature does not match')
  if (!verify(null, Buffer.concat([s.bytes, Buffer.from(s.trusted)]), k.key, s.global))
    throw Error('trusted comment was altered')
  if (signedVersion(s.trusted) !== version) throw Error('signed for another version')
}

// libsodium's pickparams for crypto_pwhash_scryptsalsa208sha256.
function scryptParams(ops, mem) {
  ops = Math.max(ops, 32768)
  const r = 8
  const half = max => Math.floor(Math.floor(max) / 2)
  let log2 = 1
  if (ops < Math.floor(mem / 32)) {
    const max = half(ops / (r * 4))
    while (log2 < 63 && 2 ** log2 <= max) log2++
    return { N: 2 ** log2, r, p: 1 }
  }
  const max = half(mem / (r * 128))
  while (log2 < 63 && 2 ** log2 <= max) log2++
  const rp = Math.min(Math.floor(Math.floor(ops / 4) / 2 ** log2), 0x3fffffff)
  return { N: 2 ** log2, r, p: Math.floor(rp / r) }
}

/** A secret key file of minisign or `tauri signer` (then base64 of the file). */
export async function secretKey(text, password = '') {
  if (!text.startsWith('untrusted comment:')) text = Buffer.from(text, 'base64').toString()
  const raw = Buffer.from(lines(text)[1], 'base64')
  if (raw.length !== 158 || raw.toString('latin1', 0, 2) !== 'Ed') throw Error('not an Ed25519 secret key')
  const kdf = raw.toString('latin1', 2, 4)
  const sealed = raw.subarray(54, 158)
  let plain = sealed
  if (kdf === 'Sc') {
    const ops = Number(raw.readBigUInt64LE(38)),
      mem = Number(raw.readBigUInt64LE(46))
    const { N, r, p } = scryptParams(ops, mem)
    const stream = await new Promise((done, fail) =>
      scrypt(password, raw.subarray(6, 38), 104, { N, r, p, maxmem: 256 * N * r + (1 << 20) }, (e, k) =>
        e ? fail(e) : done(k)
      )
    )
    plain = Buffer.from(sealed.map((b, i) => b ^ stream[i]))
  } else if (kdf !== '\0\0') throw Error('unknown key protection')
  const id = plain.subarray(0, 8)
  const key = createPrivateKey({ key: Buffer.concat([PKCS8, plain.subarray(8, 40)]), format: 'der', type: 'pkcs8' })
  const pub = createPublicKey(key).export({ format: 'der', type: 'spki' }).subarray(12)
  if (!pub.equals(plain.subarray(40, 72))) throw Error('wrong password')
  return { id, key, pub }
}

/** The public key in the form of tauri.conf.json, for a fresh secret key. */
export const publicKeyText = ({ id, pub }) =>
  Buffer.from(
    'untrusted comment: minisign public key: ' +
      Buffer.from(id).reverse().toString('hex').toUpperCase() +
      '\n' +
      Buffer.concat([Buffer.from('Ed'), id, pub]).toString('base64') +
      '\n'
  ).toString('base64')

/** A prehashed signature in the base64 form of latest.json. */
export function signText(secret, data, trusted) {
  const bytes = sign(null, hasher().update(data).digest(), secret.key)
  const global = sign(null, Buffer.concat([bytes, Buffer.from(trusted)]), secret.key)
  const text = [
    'untrusted comment: signature from minisign secret key',
    Buffer.concat([Buffer.from('ED'), secret.id, bytes]).toString('base64'),
    'trusted comment: ' + trusted,
    global.toString('base64'),
    '',
  ].join('\n')
  return Buffer.from(text).toString('base64')
}
