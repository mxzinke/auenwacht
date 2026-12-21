import { version } from '../package.json'
import type { Frame, Match } from './engine'
import type { Command, Land, State } from './state'
import type { Engine } from './wasm/engine'

export interface Rules {
  land: Land
  truce: number
  banners: boolean
}

interface Invitation extends Rules {
  seal: string
  type: 'offer' | 'answer'
  sdp: string
}

const noPath = 'Der Bote findet keinen Weg. Versucht den Zweikampf mit Losung.'
const badSeal = 'Der Brief ist unleserlich. Lasst Euch eine neue Abschrift geben.'
const oldSeal = 'Die Ausgaben von Auenwacht sind verschieden. Kehrt beide mit der jüngsten Ausgabe zurück.'
const maxSize = 16384
export const canExchange = () => window.isSecureContext && typeof RTCPeerConnection !== 'undefined'

// Signalling is passed by hand. It never becomes a URL, a saved preference
// or a request to a rendezvous server. Encoding is for transport, not secrecy.
function readLetter(text: string, type: Invitation['type']): Invitation {
  try {
    const [crest, edition, body, extra] = text.trim().split(':')
    if (text.length > maxSize || crest !== 'Auenwacht' || extra !== undefined) throw Error()
    if (edition !== version) throw Error(oldSeal)
    const v: Invitation = JSON.parse(atob(body))
    if (v.type !== type)
      throw Error(
        type === 'answer' ? 'Hier fehlt die Antwort des Gastes.' : 'Hier fehlt die Einladung des Gastgebers.'
      )
    if (
      !/^[0-9a-f]{32}$/.test(v.seal) ||
      !['aue', 'forst'].includes(v.land) ||
      ![0, 60, 180, 300].includes(v.truce) ||
      typeof v.banners !== 'boolean' ||
      typeof v.sdp !== 'string'
    )
      throw Error()
    // Only one SCTP data section, no media or relay candidates.
    const sections = v.sdp.split(/\r?\n/).filter(l => l.startsWith('m='))
    if (sections.length !== 1 || !sections[0].startsWith('m=application ') || !localCandidates(v.sdp)) throw Error()
    return v
  } catch (e) {
    if (e instanceof Error && (e.message === oldSeal || e.message.startsWith('Hier fehlt'))) throw e
    throw Error(badSeal)
  }
}

function localCandidates(sdp: string) {
  const paths = sdp.split(/\r?\n/).filter(l => l.startsWith('a=candidate:'))
  return paths.length > 0 && paths.every(line => /\btyp host( |$)/.test(line))
}

async function gather(pc: RTCPeerConnection) {
  await pc.setLocalDescription()
  if (pc.iceGatheringState !== 'complete') {
    await new Promise<void>(resolve => {
      const finish = () => {
        clearTimeout(timer)
        pc.removeEventListener('icegatheringstatechange', check)
        resolve()
      }
      const check = () => {
        if (pc.iceGatheringState === 'complete') finish()
      }
      const timer = window.setTimeout(finish, 8000)
      pc.addEventListener('icegatheringstatechange', check)
      check()
    })
  }
  const sdp = pc.localDescription?.sdp
  if (!sdp || !localCandidates(sdp)) throw Error(noPath)
  return sdp
}

export class Letter {
  readonly side: 0 | 1
  readonly channel: RTCDataChannel
  readonly pc = new RTCPeerConnection({ iceServers: [] })
  paper = ''
  sent = false
  failed = false
  private timer = 0

  private constructor(
    readonly rules: Rules,
    private seal: string,
    guest: boolean
  ) {
    this.side = guest ? 1 : 0
    this.channel = this.pc.createDataChannel('auenwacht', { negotiated: true, id: 0, ordered: true })
  }
  static async prepare(rules: Rules, text?: string) {
    const offer = text === undefined ? undefined : readLetter(text, 'offer')
    let letter: Letter | undefined
    try {
      // Select fields explicitly. Settings and unrelated data stay on this device.
      const { land, truce, banners } = offer ?? rules
      const seal = offer?.seal ?? crypto.randomUUID().replaceAll('-', '')
      letter = new Letter({ land, truce, banners }, seal, !!offer)
      if (offer) await letter.pc.setRemoteDescription({ type: 'offer', sdp: offer.sdp })
      const sdp = await gather(letter.pc)
      const msg: Invitation = { land, truce, banners, seal, type: offer ? 'answer' : 'offer', sdp }
      letter.paper = 'Auenwacht:' + version + ':' + btoa(JSON.stringify(msg))
      if (letter.paper.length > maxSize) throw Error()
      return letter
    } catch {
      letter?.close()
      throw Error(noPath)
    }
  }
  async receive(text: string) {
    if (this.side || this.sent) return
    const reply = readLetter(text, 'answer')
    const { land, truce, banners } = this.rules
    if (reply.seal !== this.seal || land !== reply.land || truce !== reply.truce || banners !== reply.banners)
      throw Error('Diese Antwort gehört zu einer anderen Einladung.')
    try {
      await this.pc.setRemoteDescription({ type: 'answer', sdp: reply.sdp })
      this.sent = true
    } catch {
      throw Error(badSeal)
    }
  }
  save() {
    const a = document.createElement('a')
    a.href = URL.createObjectURL(new Blob([this.paper], { type: 'text/plain' }))
    a.download = this.side ? 'Antwort-Auenwacht.txt' : 'Einladung-Auenwacht.txt'
    a.click()
    setTimeout(() => URL.revokeObjectURL(a.href), 5000)
  }
  watch(start: () => void, change: () => void) {
    const fail = () => {
      this.failed = true
      change()
    }
    this.pc.onconnectionstatechange = () => {
      if (this.pc.connectionState === 'failed') fail()
    }
    this.channel.onopen = () => {
      this.stopWatching()
      start()
    }
    // A guest may still be carrying the reply across the house. The host
    // starts the time limit only once both letters have changed hands.
    if (this.sent) this.timer = window.setTimeout(fail, 25000)
    if (this.channel.readyState === 'open') this.channel.onopen(new Event('open'))
  }
  stopWatching() {
    clearTimeout(this.timer)
    this.pc.onconnectionstatechange = null
    this.channel.onopen = null
  }
  close() {
    this.stopWatching()
    this.channel.close()
    this.pc.close()
  }
}

type Turn = { seq: number; steps: number; blue: string[]; red: string[]; check?: number }
function orders(input: unknown): input is string[] {
  return Array.isArray(input) && input.length <= 8 && input.every(c => typeof c === 'string' && c.length <= 2048)
}

// A cheap drift alarm only. State is never imported from the other player.
function compareKey(state: string) {
  let n = 0
  for (let i = 0; i < state.length; ++i) n = (Math.imul(n, 31) + state.charCodeAt(i)) | 0
  return n
}

/** Ordered, reliable local data channel. Blue supplies the clock. Each
 * browser applies both sets of orders to its own identical WebAssembly
 * simulation. Messages carry no HTML, map, arbitrary state or remote time. */
export class DirectGame implements Match {
  readonly direct = true
  private seq = 0
  private ack = 0
  private local: string[] = []
  private remote: string[] = []
  private errors: string[] = []
  private heard = 0
  private clock = 0
  private state: State
  private waiting = true
  private broken = false

  private constructor(
    private link: Letter,
    private engine: Engine
  ) {
    this.state = JSON.parse(engine.snapshot())
    link.channel.onmessage = event => {
      try {
        this.receive(event.data)
      } catch {
        this.stop()
      }
    }
    link.channel.onerror = () => this.stop()
    link.channel.onclose = () => this.stop()
  }

  static async create(link: Letter) {
    const { Engine } = await import('./wasm/engine')
    const { land, truce, banners } = link.rules
    return new DirectGame(link, Engine.duel(land, truce, banners))
  }

  private receive(data: unknown) {
    if (this.broken || typeof data !== 'string' || data.length > 45056) return this.stop()
    const msg = JSON.parse(data)
    if (this.link.side === 0) {
      // Only orders for Red are accepted. A silent or stalled guest cannot
      // let Blue play indefinitely past the last delivered turn.
      if (
        !Number.isSafeInteger(msg.ack) ||
        msg.ack < this.ack ||
        msg.ack > this.seq ||
        !orders(msg.orders) ||
        this.remote.length + msg.orders.length > 64
      )
        return this.stop()
      this.ack = msg.ack
      this.remote.push(...msg.orders)
    } else if (msg === null) {
      this.waiting = true
    } else {
      if (
        msg.seq !== this.seq + 1 ||
        !Number.isInteger(msg.steps) ||
        msg.steps < 1 ||
        msg.steps > 15 ||
        !orders(msg.blue) ||
        !orders(msg.red)
      )
        return this.stop()
      this.waiting = false
      this.apply(msg)
    }
    this.heard = performance.now()
  }

  private apply(turn: Turn) {
    for (const [side, list] of [turn.blue, turn.red].entries()) {
      for (const order of list) {
        try {
          this.engine.command(side, order)
        } catch (e) {
          if (side === this.link.side && this.errors.length < 8) this.errors.push(String(e))
        }
      }
    }
    this.engine.advance(turn.steps)
    const snapshot = this.engine.snapshot()
    this.seq = turn.seq
    if (this.seq % 32 === 0) {
      const check = compareKey(snapshot)
      if (this.link.side && turn.check !== check) throw Error('Die Chroniken weichen voneinander ab.')
      turn.check = check
    }
    this.state = JSON.parse(snapshot)
  }

  send(cmd: Command | { type: 'claim' }) {
    if (cmd.type !== 'claim' && this.local.length < 32) this.local.push(JSON.stringify(cmd))
  }

  async poll(): Promise<Frame> {
    const { side, channel, pc } = this.link
    const now = performance.now()
    const silent = !this.heard || now - this.heard >= 5000
    if (pc.connectionState === 'failed' || channel.readyState !== 'open') this.stop()
    if (!this.broken && channel.bufferedAmount < 128 * 1024) {
      try {
        if (side) {
          channel.send(JSON.stringify({ ack: this.seq, orders: this.local.splice(0, 8) }))
        } else {
          this.waiting = silent || this.seq - this.ack >= 44
          if (this.waiting || !this.clock) this.clock = now
          const steps = Math.min(15, Math.floor((now - this.clock) / 100))
          if (this.waiting) channel.send('null')
          else if (steps > 0) {
            const turn = { seq: this.seq + 1, steps, blue: this.local.splice(0, 8), red: this.remote.splice(0, 8) }
            this.clock = now - ((now - this.clock) % 100)
            this.apply(turn)
            channel.send(JSON.stringify(turn))
          }
        }
      } catch {
        this.stop()
      }
    }
    const status = this.broken ? 'closed' : this.waiting || silent ? (this.seq ? 'paused' : 'waiting') : 'playing'
    return { side, state: this.state, status, claim_in: null, ack: this.seq, errors: this.errors.splice(0) }
  }
  private stop() {
    if (this.broken) return
    this.broken = true
    this.link.channel.onmessage = this.link.channel.onclose = this.link.channel.onerror = null
    this.link.close()
  }
  async close() {
    this.stop()
    this.engine.free()
  }
}
