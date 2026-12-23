import { patched, type Patch } from './patch'
import type { ChannelError, Gate } from './gate'
import type { State, Catalog, Command, Land, Mode, Building, Goods, Kind, Point, Stake } from './state'

/** The narrow bridge of the desktop app (desktop/preload.cjs). A browser has none. */
const bridge = (globalThis as { auenwacht?: { invoke(command: string, args?: object): Promise<unknown> } }).auenwacht
export const desktop = !!bridge
export const invoke = <T>(command: string, args?: object) => bridge!.invoke(command, args) as Promise<T>
/** The window of the native game. A browser has its own ways for both. */
export const frameOf = {
  shown: false,
  possible: desktop || (typeof document !== 'undefined' && document.fullscreenEnabled),
  leave: () => invoke<void>('leave'),
  async whole(on?: boolean) {
    if (desktop) this.shown = await invoke<boolean>('whole_screen', { on })
    else if (on === undefined) this.shown = !!document.fullscreenElement
    else {
      if (on) await document.documentElement.requestFullscreen()
      else await document.exitFullscreen()
      this.shown = on
    }
    return this.shown
  },
}
export interface Host {
  code: string
  urls: string[]
  hostKey: string
  hint: string
  /** The guest's link to the game's https page, if the host found a network. */
  link?: string | null
}
export interface Frame {
  side: number
  status: 'waiting' | 'playing' | 'paused' | 'closed'
  state: State
  claim_in: number | null
  ack: number
  errors: string[]
}

export interface Estimate {
  slot: number | null
  building: Building | null
  price: Goods
  blocked: number[]
  /** The line of a town wall. */
  stakes?: Stake[] | null
}

/** Authoritative construction checks on a private copy. In a duel every
 * cursor movement stays on the client. Only the confirmed order goes out. */
export async function estimate(snapshot: State, side: number, command: Command): Promise<Estimate> {
  const data = (await import('./wasm/engine')).preview(JSON.stringify(snapshot), side, JSON.stringify(command))
  return JSON.parse(data)
}

/** A place where a house of the asked kind could stand. */
export interface Lot {
  at: Point
  /** The work goes faster here, or as fast as it can. */
  good: boolean
  /** The metal under a mine. */
  vein?: number
  /** The walk to the store, with a surcharge for poor ground. */
  toil: number
}
/** Every such place, the best one first. Without any, the usual reason. */
export async function places(
  snapshot: State,
  side: number,
  kind: Kind,
  facing?: number
): Promise<{ lots: Lot[]; why: string }> {
  const data = (await import('./wasm/engine')).places(JSON.stringify(snapshot), side, JSON.stringify(kind), facing)
  return JSON.parse(data)
}

export class LocalGame {
  private constructor(private wasm: import('./wasm/engine').Engine) {}
  private static init?: Promise<unknown>
  /** Only a new march reads the seed. A chronicle brings its own. */
  static async create(mode: Mode, land: Land, save?: string, seed?: number, calm = false) {
    const module = await import('./wasm/engine')
    await (this.init ??= module.default())
    return new LocalGame(new module.Engine(mode, land, save, seed, calm))
  }

  async catalog(_land: Land, _seed?: number): Promise<Catalog> {
    return JSON.parse(this.wasm.catalog())
  }
  async frame(ticks = 0, command?: Command): Promise<State> {
    if (command) this.wasm.command(0, JSON.stringify(command))
    if (ticks > 0) this.wasm.advance(ticks)
    return JSON.parse(this.wasm.snapshot())
  }
  dispose() {
    this.wasm.free()
  }
}

async function post<T>(route: string, data: unknown): Promise<T> {
  const controller = new AbortController()
  const timer = setTimeout(() => controller.abort(), 3500)
  try {
    const res = await fetch('./api/' + route, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(data),
      signal: controller.signal,
    })
    const parsed = await res.json()
    if (!res.ok) throw Error(parsed.error || res.statusText)
    return parsed
  } finally {
    clearTimeout(timer)
  }
}

/** Only a local host responds here. Pages builds and solo PWAs need no API. */
export async function inRoom() {
  if (desktop || location.protocol !== 'http:' || location.pathname !== '/') return false
  try {
    const r = await fetch('./api/room', { cache: 'no-store' })
    return r.ok && Boolean((await r.json()).lan)
  } catch {
    return false
  }
}

type LanCommand = Command | { type: 'claim' }
type Reply = Omit<Frame, 'state'> & { version: number; state?: State; patch?: Patch }
export interface Match {
  readonly eager?: boolean
  readonly host?: Host
  readonly direct?: boolean
  /** Over the data channel from the game's https page. */
  readonly gated?: boolean
  /** Why the host will not answer this seat again, if it said so. */
  readonly refused?: string
  send(order: LanCommand): void
  poll(): Promise<Frame>
  close(): Promise<void>
}

export class LanGame implements Match {
  private seq = 0
  private pending?: { seq: number; commands: LanCommand[] }
  private queue: LanCommand[] = []
  /** The last state and its number. The host then only tells what changed. */
  private known?: { version: number; state: State }
  /** Orders went down with an old seat key. */
  private dropped = false
  private constructor(
    private key: string,
    readonly host?: Host,
    private gate?: Gate
  ) {}
  static async open(land: Land, seconds: number, banners: boolean) {
    const info: Host = JSON.parse(await invoke<string>('host_start', { land, seconds, banners }))
    return new LanGame(info.hostKey, info)
  }
  static async join(code: string) {
    const { key } = await post<{ key: string }>('join', { code })
    sessionStorage.setItem('auen.room', key)
    return new LanGame(key)
  }
  /** The same requests as over HTTP, through the data channel. The seat key
   * stays in the tab, so a reload returns to the same seat. */
  static async enter(gate: Gate) {
    const key = gate.ticket.key ?? (await LanGame.sit(gate))
    return new LanGame(key, undefined, gate)
  }
  private static async sit(gate: Gate) {
    const { key } = await gate.request<{ key: string }>('join', { code: gate.ticket.pwd })
    gate.keep(key)
    return key
  }
  get gated() {
    return !!this.gate
  }
  get refused() {
    return this.gate?.refused
  }
  static resume() {
    const secret = new URLSearchParams(location.hash.slice(1)).get('host')
    if (secret) {
      sessionStorage.setItem('auen.room', secret)
      history.replaceState(null, '', location.pathname)
    }
    const key = sessionStorage.getItem('auen.room')
    return key ? new LanGame(key) : null
  }
  send(c: LanCommand) {
    if (this.queue.length < 32) this.queue.push(c)
  }
  /** An order waits. It should not wait for the next regular question. */
  get eager() {
    return this.queue.length > 0
  }
  async poll(): Promise<Frame> {
    if (!this.pending && this.queue.length) this.pending = { seq: this.seq + 1, commands: this.queue.splice(0, 8) }
    const request = { key: this.key, have: this.known?.version, ...(this.pending ?? { seq: 0, commands: [] }) }
    const reply: Reply = this.host
      ? JSON.parse(await invoke<string>('host_frame', { request: JSON.stringify(request) }))
      : this.gate
        ? await this.through(this.gate, request)
        : await post<Reply>('frame', request)
    const state = reply.state ?? (reply.patch ? patched(this.known!.state, reply.patch) : this.known!.state)
    this.known = { version: reply.version, state }
    const frame: Frame = { ...reply, state }
    this.seq = frame.ack
    if (this.pending && frame.ack >= this.pending.seq) this.pending = undefined
    else if (!this.pending) frame.errors = []
    if (this.dropped) frame.errors = ['Der letzte Befehl ging mit dem Boten verloren. Gebt ihn neu.']
    this.dropped = false
    return frame
  }
  /** A seat lost after a long absence is taken again with the link's password.
   * Orders sent under the old key may have been carried out already, so they
   * are not sent twice. */
  private async through(gate: Gate, request: object) {
    try {
      return await gate.request<Reply>('frame', request)
    } catch (e) {
      if ((e as ChannelError).status !== 401) throw e
      this.known = undefined
      this.dropped ||= !!this.pending
      this.pending = undefined
      gate.keep(undefined)
      try {
        this.key = await LanGame.sit(gate)
      } catch (taken) {
        if ((taken as ChannelError).status === 409) gate.refuse((taken as Error).message)
        throw taken
      }
      this.seq = 0
      return gate.request<Reply>('frame', { key: this.key, seq: 0, commands: [] })
    }
  }
  async close() {
    if (this.host) await invoke('host_close')
    else if (this.gate) this.gate.close()
    else sessionStorage.removeItem('auen.room')
  }
}
