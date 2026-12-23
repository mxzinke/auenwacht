import { version } from '../package.json'

/** The guest's side of the data channel to a host in the same house
 * (crates/lan/src/direct.rs). The link carries everything the answer of the
 * host needs: addresses, port, certificate fingerprint and the ICE password.
 * There is no server in between and nothing leaves the home network. */

/** Layout of the messages. Must match `PROTOCOL` in crates/lan/src/api.rs. */
export const PROTOCOL = 1
const STORE = 'auen.gate'
/** Until the channel is open, then for each answer. */
const OPEN_LIMIT = 8000
const ANSWER_LIMIT = 3500
const MAX_PIECES = 128

const blocked = 'Dieser Browser verbietet direkte Verbindungen. Öffnet den Link ohne Sperre für WebRTC.'
const offline = 'Euer Gerät ist ohne Netz. Verbindet es mit dem Netz daheim.'
const silent =
  'Die Burg des Gastgebers antwortet nicht. Seid Ihr im selben Netz? Sonst lasst Auenwacht durch seine Firewall.'
const lost = 'Der Bote ist ausgeblieben.'
const foreign = 'Dieser Browser versteht den Brief nicht. Chrome, Edge oder Safari öffnen das Tor.'
const torn = 'Der Link ist unvollständig. Lasst Euch den Einladungsbrief neu zeigen.'

export interface Ticket {
  /** As written in the link, for the storage of this tab. */
  text: string
  ips: string[]
  port: number
  /** SHA-256 of the host certificate, as `AB:CD:…` for the SDP. */
  print: string
  ufrag: string
  pwd: string
  /** The seat key once the guest sat down, or the host's own from his link. */
  key?: string
}

/** The ranges a host puts in its links (`Gate::open` in crates/lan). A forged
 * link must not send this browser to its own machine or out of the house. */
function atHome(ip: string) {
  const parts = ip.split('.').map(Number)
  if (parts.length !== 4 || parts.join('.') !== ip || !parts.every(n => Number.isInteger(n) && n >= 0 && n < 256))
    return false
  const [a, b] = parts
  return a === 10 || (a === 172 && b >= 16 && b < 32) || (a === 192 && b === 168) || (a === 100 && b >= 64 && b < 128)
}

/** `ip[,ip]:port:fingerprint:losung[:key]` as crates/lan writes it. */
export function readTicket(text: string): Ticket | null {
  const parts = text.split(':')
  if (text.length > 400 || parts.length < 4 || parts.length > 5) return null
  const [addresses, port, print, losung, key] = parts
  const ips = addresses.split(',')
  const bytes = fromBase64url(print)
  if (
    ips.length > 8 ||
    !ips.every(atHome) ||
    !/^\d{1,5}$/.test(port) ||
    +port < 1 ||
    +port > 65535 ||
    bytes?.length !== 32 ||
    !/^[a-z2-9]{32}$/.test(losung) ||
    (key !== undefined && !/^[0-9a-f]{32}$/.test(key))
  )
    return null
  const hex = Array.from(bytes, b => b.toString(16).padStart(2, '0').toUpperCase()).join(':')
  return { text, ips, port: +port, print: hex, ufrag: losung.slice(0, 8), pwd: losung.slice(8), key }
}

function fromBase64url(text: string) {
  if (!/^[A-Za-z0-9_-]{43}$/.test(text)) return null
  return Uint8Array.from(atob(text.replaceAll('-', '+').replaceAll('_', '/') + '='), c => c.charCodeAt(0))
}

type Invitation = { ticket: Ticket } | { error: string }
let found: Invitation | null = null
/** The invitation of this tab. A link in the address bar is read once and
 * removed from it, so it stays out of the history. A reload finds it here. */
export const invitation = () => (found ??= read())

function read(): Invitation | null {
  const given = new URLSearchParams(location.hash.slice(1)).get('gast')
  if (given !== null) {
    history.replaceState(null, '', location.pathname + location.search)
    const ticket = readTicket(given)
    if (!ticket) return { error: torn }
    sessionStorage.setItem(STORE, JSON.stringify({ text: given }))
    return { ticket }
  }
  try {
    const kept = JSON.parse(sessionStorage.getItem(STORE) ?? 'null')
    const ticket = typeof kept?.text === 'string' ? readTicket(kept.text) : null
    if (ticket && typeof kept.key === 'string' && /^[0-9a-f]{32}$/.test(kept.key)) ticket.key = kept.key
    return ticket ? { ticket } : null
  } catch {
    return null
  }
}

export function forget() {
  sessionStorage.removeItem(STORE)
}

/** The host's answer, written by the guest. The host is ICE-lite and passive. */
export function answer(t: Ticket, mid: string) {
  const lines = [
    'v=0',
    'o=- 1 1 IN IP4 0.0.0.0',
    's=-',
    't=0 0',
    'a=ice-lite',
    'a=group:BUNDLE ' + mid,
    `m=application ${t.port} UDP/DTLS/SCTP webrtc-datachannel`,
    'c=IN IP4 ' + t.ips[0],
    'a=mid:' + mid,
    'a=ice-ufrag:' + t.ufrag,
    'a=ice-pwd:' + t.pwd,
    'a=fingerprint:sha-256 ' + t.print,
    'a=setup:passive',
    'a=sctp-port:5000',
    // MAX_MESSAGE in crates/lan/src/direct.rs.
    'a=max-message-size:66560',
    ...t.ips.map((ip, i) => `a=candidate:${i + 1} 1 udp ${2130706431 - i} ${ip} ${t.port} typ host`),
    'a=end-of-candidates',
  ]
  return lines.join('\r\n') + '\r\n'
}

const editionParts = (v: string) => v.split(/[.-]/).map(n => parseInt(n, 10) || 0)
function newer(a: string, b: string) {
  const [x, y] = [editionParts(a), editionParts(b)]
  for (let i = 0; i < Math.max(x.length, y.length); i++)
    if ((x[i] ?? 0) !== (y[i] ?? 0)) return (x[i] ?? 0) > (y[i] ?? 0)
  return false
}

/** One clear sentence on who has to update. */
export function mismatch(host: { protocol: number; edition: string }) {
  const theirs = String(host.edition).slice(0, 32)
  return host.protocol > PROTOCOL || newer(theirs, version)
    ? `Der Gastgeber spielt schon Ausgabe ${theirs}. Ladet diese Seite neu.`
    : `Der Gastgeber spielt noch Ausgabe ${theirs}. Er muss Auenwacht aktualisieren.`
}

type Waiting = { resolve: (v: unknown) => void; reject: (e: Error) => void; timer: number }
export type ChannelError = Error & { status?: number }

/** Request and answer over one data channel, like fetch to the host. A
 * broken or silent channel is replaced by a new one on the next request. */
export class Gate {
  /** A final answer of the host. No further attempts after it. */
  refused = ''
  private pc?: RTCPeerConnection
  private channel?: RTCDataChannel
  private waiting = new Map<number, Waiting>()
  private pieces = new Map<number, string[]>()
  private next = 1
  private opening?: Promise<void>
  private readonly cut = () => this.drop()

  constructor(readonly ticket: Ticket) {
    // A network that goes away takes the paths with it. Build new ones on return.
    window.addEventListener('offline', this.cut)
  }

  /** The seat went to someone else. Only the player decides to knock again. */
  refuse(reason: string) {
    this.refused = reason
    this.drop()
  }

  keep(key?: string) {
    this.ticket.key = key
    sessionStorage.setItem(STORE, JSON.stringify({ text: this.ticket.text, key }))
  }

  async request<T>(op: 'join' | 'frame', body: unknown): Promise<T> {
    await this.open()
    return this.ask<T>(op, body)
  }

  private open() {
    if (this.refused) return Promise.reject(Error(this.refused))
    if (!navigator.onLine) {
      this.drop()
      return Promise.reject(Error(offline))
    }
    if (this.channel?.readyState === 'open') return Promise.resolve()
    return (this.opening ??= this.connect().finally(() => (this.opening = undefined)))
  }

  private async connect() {
    this.drop()
    if (typeof RTCPeerConnection === 'undefined') throw Error(blocked)
    if (!navigator.onLine) throw Error(offline)
    let pc: RTCPeerConnection, channel: RTCDataChannel
    try {
      pc = new RTCPeerConnection({ iceServers: [] })
      channel = pc.createDataChannel('auenwacht', { ordered: true })
      this.pc = pc
      this.channel = channel
      channel.onmessage = event => this.receive(event.data)
      channel.onclose = () => this.channel === channel && this.drop()
      await pc.setLocalDescription(await pc.createOffer())
      const mid = /^a=mid:(\S+)/m.exec(pc.localDescription?.sdp ?? '')?.[1] ?? '0'
      await pc
        .setRemoteDescription({ type: 'answer', sdp: answer(this.ticket, mid) })
        .catch(() => Promise.reject(Error(foreign)))
    } catch (e) {
      this.drop()
      throw e instanceof Error && e.message === foreign ? e : Error(blocked)
    }
    await new Promise<void>((resolve, reject) => {
      const fail = () => {
        clearTimeout(timer)
        reject(Error(navigator.onLine ? silent : offline))
      }
      const timer = window.setTimeout(fail, OPEN_LIMIT)
      channel.onopen = () => {
        clearTimeout(timer)
        resolve()
      }
      pc.oniceconnectionstatechange = () => pc.iceConnectionState === 'failed' && fail()
      channel.onerror = fail
    }).catch(e => {
      this.drop()
      throw e
    })
    pc.oniceconnectionstatechange = () => pc.iceConnectionState === 'failed' && this.drop()
    const hello = await this.ask<{ protocol: number; edition: string; accepted: boolean }>('hello', {
      protocol: PROTOCOL,
      edition: version,
    })
    if (!hello.accepted) {
      this.refused = mismatch(hello)
      this.drop()
      throw Error(this.refused)
    }
  }

  private ask<T>(op: string, body: unknown) {
    const id = this.next++
    return new Promise<T>((resolve, reject) => {
      // A silent channel is most likely dead. The next request builds a new one.
      const timer = window.setTimeout(() => {
        this.waiting.delete(id)
        reject(Error(lost))
        this.drop()
      }, ANSWER_LIMIT)
      this.waiting.set(id, { resolve: resolve as (v: unknown) => void, reject, timer })
      try {
        this.channel!.send(JSON.stringify({ id, op, body }))
      } catch {
        this.drop()
      }
    })
  }

  /** `{"id","ok"}` or `{"id","error","status"}`. Long answers come in pieces:
   * `+id piece count`, a line break, then text. */
  private receive(data: unknown) {
    if (typeof data !== 'string' || data.length > 70000) return this.drop()
    let text = data
    if (data.startsWith('+')) {
      const end = data.indexOf('\n')
      const [id, piece, count] = data.slice(1, end).split(' ').map(Number)
      if (!this.waiting.has(id) || !(count <= MAX_PIECES) || !(piece >= 0 && piece < count)) return this.drop()
      const list = this.pieces.get(id) ?? []
      list[piece] = data.slice(end + 1)
      this.pieces.set(id, list)
      if (list.filter(p => p !== undefined).length < count) return
      this.pieces.delete(id)
      text = list.join('')
    }
    let msg: { id: number; ok?: unknown; error?: string; status?: number }
    try {
      msg = JSON.parse(text)
    } catch {
      return this.drop()
    }
    const waiting = this.waiting.get(msg.id)
    if (!waiting) return
    this.waiting.delete(msg.id)
    clearTimeout(waiting.timer)
    if ('ok' in msg) waiting.resolve(msg.ok)
    else waiting.reject(Object.assign(Error(String(msg.error ?? lost)), { status: msg.status }))
  }

  drop() {
    const { pc, channel } = this
    this.pc = this.channel = undefined
    if (channel) channel.onmessage = channel.onclose = channel.onopen = channel.onerror = null
    if (pc) pc.oniceconnectionstatechange = null
    channel?.close()
    pc?.close()
    for (const [, waiting] of this.waiting) {
      clearTimeout(waiting.timer)
      waiting.reject(Error(lost))
    }
    this.waiting.clear()
    this.pieces.clear()
  }

  close() {
    window.removeEventListener('offline', this.cut)
    this.refused = lost
    this.drop()
  }
}

/** A typed address leads to http://, where WebGPU is missing. The host
 * trades the short code for the link to the game's https page. */
export async function porch() {
  try {
    const r = await fetch('./api/room', { cache: 'no-store' })
    if (!r.ok || !(await r.json()).lan) return false
  } catch {
    return false
  }
  const splash = document.querySelector<HTMLElement>('#splash')!
  splash.querySelector('progress')?.remove()
  splash.querySelector('#loading')!.textContent = 'Nennt die Losung aus dem Brief des Gastgebers.'
  const form = document.createElement('form')
  form.id = 'porch'
  form.innerHTML =
    '<input id="porch-code" autocomplete="off" autocapitalize="characters" maxlength="6" minlength="6" aria-label="Losung" required placeholder="ABC234"> <button class="choice primary" type="submit">Eintritt erbitten</button><p id="porch-note" role="alert"></p>'
  splash.append(form)
  form.addEventListener('submit', async event => {
    event.preventDefault()
    const note = form.querySelector<HTMLElement>('#porch-note')!
    note.textContent = ''
    try {
      const code = form.querySelector<HTMLInputElement>('#porch-code')!.value
      const res = await fetch('./api/invite', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ code }),
      })
      const reply = await res.json()
      if (!res.ok) throw Error(reply.error)
      const link = new URL(reply.link)
      if (!/^https?:$/.test(link.protocol)) throw Error()
      location.replace(link.href)
    } catch (e) {
      note.textContent = (e instanceof Error && e.message) || lost
    }
  })
  return true
}
