/** Every sound with a place in the valley is heard from there. One ear rides the camera ray, each source
 * gets a short chain (tone, level, panner) and a share of one common room. Only the nearest and most
 * important sources sound at once, and only a few of those through the costly head model. */

import type { Kind, Point, State } from './state'

/** What the camera looks at, as in World.view. */
export interface Stance {
  x: number
  z: number
  yaw: number
  tilt?: number
  distance: number
}
export type Vec = [number, number, number]
export interface Ear {
  at: Vec
  forward: Vec
  up: Vec
  right: Vec
  lift: number
}

/** Height of a mouth, a hammer or a hoof above the ground, in metres. */
export const MOUTH = 1.3
/** At most this many placed sources sound at once; the rest wait in silence. */
export const CAP = 16
/** Of those, at most this many go through the head model when the player wears headphones. */
export const SHARP = 4
/** A crowd of the same sound in one place within this time and radius is heard as one. */
const JOIN = 0.35
const CROWD = 6
/** Pooled chains for single blows, calls and impacts. */
const POOL = 12

const clamp = (v: number, lo = 0, hi = 1) => Math.min(hi, Math.max(lo, v))

/** The ear sits `lift` metres up the camera ray from the point in view. About 0.3 of the camera
 * distance keeps what is on screen within ±60° of the nose, so the stereo picture is as wide as the
 * picture, and halving the distance by zooming in brings the ear twice as close (about +6 dB, and
 * brighter). The floor of 2.5 m stops sources right under the camera from swinging across the head. */
export const lift = (distance: number) => 2.5 + 0.3 * Math.max(0, distance - 14)

export function ear(v: Stance): Ear {
  const tilt = v.tilt ?? 0.655,
    l = lift(v.distance)
  const c = Math.cos(tilt),
    s = Math.sin(tilt),
    sy = Math.sin(v.yaw),
    cy = Math.cos(v.yaw)
  return {
    at: [v.x + sy * c * l, s * l, v.z + cy * c * l],
    forward: [-sy * c, -s, -cy * c],
    up: [-s * sy, c, -s * cy],
    right: [cy, 0, -sy],
    lift: l,
  }
}

/** Distance from the ear, and the direction as side (-1 left … 1 right) and front (-1 behind … 1 ahead). */
export function relate(e: Ear, p: Point, height = MOUTH) {
  const dx = p[0] - e.at[0],
    dy = height - e.at[1],
    dz = p[1] - e.at[2]
  const r = Math.max(0.3, Math.hypot(dx, dy, dz))
  return {
    r,
    side: (dx * e.right[0] + dz * e.right[2]) / r,
    front: (dx * e.forward[0] + dy * e.forward[1] + dz * e.forward[2]) / r,
  }
}

/** Level over distance: full inside a fifth of the reach, then the inverse law of a point source
 * (−6 dB per doubling), and a smooth fade over the last third so nothing stops at a hard edge. */
export function fall(r: number, reach: number) {
  const g = Math.min(1, (reach * 0.18) / r)
  const edge = clamp((reach - r) / (reach * 0.35))
  return g * edge * edge * (3 - 2 * edge)
}

/** Air takes the highs: cutoff in Hz over distance. Real air (ISO 9613-1) loses about 1 dB per 10 m at
 * 8 kHz. The valley is a model of a smaller scale and the camera is far, so the loss is roughly six
 * times stronger: 16 kHz close by, 5 kHz at 25 m, under 2 kHz at 90 m. */
export const air = (r: number) => 700 + 17000 / (1 + (r / 12) ** 1.4)

/** Behind the nose a source loses about 3 dB and part of its highs, as behind a head. */
const REAR = { gain: 0.3, tone: 0.45 }

/** Footprint radius and roof height in metres of what stands in the way. */
const SIZE: Partial<Record<Kind, [number, number]>> = {
  castle: [7, 14],
  church: [4.5, 11],
  minster: [6, 16],
  tower: [2.4, 10],
  house: [2.1, 5],
  gable: [2.6, 7],
  market: [3.5, 3],
  farm: [3.4, 5],
  hops: [3, 2],
  vineyard: [3, 1.5],
  barn: [3.2, 6],
  mill: [2.6, 9],
}
const WALL = { stone: 6, timber: 4, gate: 6 }
const CELL = 8

interface House {
  x: number
  z: number
  r: number
  h: number
  castle: boolean
}
interface Wall {
  a: Point
  b: Point
  h: number
}

/** A place that can sound. Its owner plays into `input`; the space does the rest. */
export class Emitter {
  readonly input: GainNode
  private readonly tone: BiquadFilterNode
  private readonly level: GainNode
  readonly panner: PannerNode
  private readonly send: GainNode
  at: Point | null = null
  height = MOUTH
  /** Sounding until this time on the audio clock. */
  until = 0
  /** For crowds of one-shots: key, first start and how many joined. */
  key = ''
  started = -Infinity
  count = 0
  readonly sources = new Set<AudioScheduledSourceNode>()
  /** Distance gain at the last update, and whether the cap let it through. */
  heard = 0
  open = true
  score = 0
  muffle = 0
  room = 0
  private shelterAt: Point | null = null
  private shelterEar: Vec | null = null
  private lastGain = -1
  private lastCut = -1
  private lastWet = -1
  private x = NaN
  private y = NaN
  private z = NaN

  constructor(
    readonly space: Space,
    public out: AudioNode,
    public reach: number,
    public weight: number,
    readonly pooled = false
  ) {
    const ctx = space.ctx
    this.input = new GainNode(ctx, { gain: 1 })
    // One mono signal into the panner: cheaper, and the head model wants a point.
    this.tone = new BiquadFilterNode(ctx, {
      type: 'lowpass',
      frequency: 16000,
      Q: 0.5,
      channelCount: 1,
      channelCountMode: 'explicit',
    })
    this.level = new GainNode(ctx, { gain: 0 })
    this.panner = new PannerNode(ctx, {
      panningModel: 'equalpower',
      distanceModel: 'linear',
      rolloffFactor: 0,
      refDistance: 1,
      maxDistance: 10000,
    })
    // The cutoff glides; new filter coefficients once per block of 128 samples are enough.
    blockwise(this.tone.frequency)
    this.send = new GainNode(ctx, { gain: 0 })
    this.input.connect(this.tone).connect(this.level).connect(this.panner).connect(out)
    this.level.connect(this.send).connect(space.roomFor(out))
  }

  /** Where the source is now. A walker or a rider calls this as often as it moves. */
  move(at: Point | null, height = this.height) {
    this.at = at
    this.height = height
  }
  /** The source plays until `end`. Before it starts again, it may change its panning model. */
  hold(end: number, when = this.space.ctx.currentTime) {
    if (this.until <= when) this.space.wake(this, when, end)
    this.until = Math.max(this.until, end)
  }
  /** Lets a looping source fall silent. */
  release() {
    this.until = 0
  }
  retarget(out: AudioNode) {
    if (out === this.out) return
    this.panner.disconnect()
    this.panner.connect(out)
    this.send.disconnect()
    this.send.connect(this.space.roomFor(out))
    this.out = out
  }

  /** Apply distance, direction, shelter and room. `jump` sets values at once, for a chain that was silent. */
  aim(e: Ear, when: number, jump: boolean) {
    const s = this.space
    const at = this.at ?? s.ahead(e, this.reach)
    const { r, front } = relate(e, at, this.height)
    const was = this.shelterAt,
      heard = this.shelterEar
    const moved = !was || Math.hypot(at[0] - was[0], at[1] - was[1]) > 1.5
    if (moved || !heard || Math.hypot(heard[0] - e.at[0], heard[1] - e.at[1], heard[2] - e.at[2]) > 1.5) {
      // Shelter is the only costly part; it waits for real movement of ear or source.
      if (moved) this.room = this.at ? s.enclosure(at) : 0
      this.muffle = this.at ? s.muffle(at, this.height, e) : 0
      this.shelterAt = [at[0], at[1]]
      this.shelterEar = [...e.at]
    }
    const behind = clamp(-front)
    this.heard = fall(r, this.reach)
    const gain = this.open ? this.heard * (1 - REAR.gain * behind) * (1 - 0.5 * this.muffle) : 0
    const cut = Math.max(240, air(r) * (1 - REAR.tone * behind) * (1 - 0.8 * this.muffle))
    // The room grows relative to the direct sound with distance: a cue for far as strong as the level.
    const wet = this.open ? this.room * s.wet * 0.7 * Math.sqrt(this.heard) : 0
    const tau = jump ? 0 : this.open ? 0.05 : 0.04
    if (jump || Math.abs(gain - this.lastGain) > 0.01 * Math.max(gain, this.lastGain, 0.02)) {
      ramp(this.level.gain, gain, when, tau)
      this.lastGain = gain
    }
    if (jump || Math.abs(cut / this.lastCut - 1) > 0.04) {
      ramp(this.tone.frequency, cut, when, jump ? 0 : 0.08)
      this.lastCut = cut
    }
    if (jump || Math.abs(wet - this.lastWet) > 0.01) {
      ramp(this.send.gain, wet, when, jump ? 0 : 0.1)
      this.lastWet = wet
    }
    if (jump || !(Math.hypot(at[0] - this.x, at[1] - this.z, this.height - this.y) <= 0.04)) {
      place(this.panner, at[0], this.height, at[1], when)
      this.x = at[0]
      this.y = this.height
      this.z = at[1]
    }
  }

  /** Fade out and stop whatever plays here, without a click. */
  silence(when: number) {
    this.level.gain.setTargetAtTime(0, when, 0.012)
    this.lastGain = 0
    for (const source of this.sources)
      try {
        source.stop(when + 0.07)
      } catch {
        // already over
      }
    this.until = Math.min(this.until, when + 0.07)
  }
  sharp(on: boolean) {
    const model = on ? 'HRTF' : 'equalpower'
    if (this.panner.panningModel !== model) this.panner.panningModel = model
  }
  get isSharp() {
    return this.panner.panningModel === 'HRTF'
  }
}

export interface Burst {
  at: Point
  /** Start on the audio clock. */
  when: number
  gain: number
  reach: number
  out: AudioNode
  rate?: number
  height?: number
  /** Importance against other sources at the same loudness. */
  weight?: number
}

export class Space {
  readonly roomIn: GainNode
  private readonly room: ConvolverNode
  private readonly doors = new Map<AudioNode, GainNode>()
  private readonly emitters = new Set<Emitter>()
  private readonly pool: Emitter[] = []
  private houses: House[] = []
  private walls: Wall[] = []
  private grid = new Map<number, number[]>()
  private stamp: Uint32Array = new Uint32Array(0)
  private visit = 0
  private laid = -Infinity
  private heard: Ear
  private written: number[] = []
  /** Headphones: the nearest few go through the head model. On speakers everything pans by level. */
  phones = false
  /** Snow on the ground swallows the room. */
  wet = 1
  readonly stats = { started: 0, joined: 0, dropped: 0, stolen: 0, sharp: 0, muted: 0 }

  constructor(
    readonly ctx: BaseAudioContext,
    roomOut: AudioNode
  ) {
    this.roomIn = new GainNode(ctx, { gain: 1, channelCount: 1, channelCountMode: 'explicit' })
    this.room = new ConvolverNode(ctx, { buffer: impulse(ctx) })
    this.roomIn.connect(this.room).connect(roomOut)
    this.heard = ear({ x: 0, z: 0, yaw: 0, distance: 40 })
  }

  /** The way into the room from sources that play into `out`. Its gain mirrors the slider of that
   * output, so a slider at nought silences the echo too. */
  roomFor(out: AudioNode) {
    let door = this.doors.get(out)
    if (!door) {
      door = new GainNode(this.ctx, { gain: 1 })
      door.connect(this.roomIn)
      this.doors.set(out, door)
    }
    return door
  }

  /** A lasting source, like the forge or a villager. */
  emitter(out: AudioNode, reach: number, weight = 1): Emitter {
    const e = new Emitter(this, out, reach, weight)
    this.emitters.add(e)
    return e
  }
  drop(e: Emitter) {
    this.emitters.delete(e)
    e.input.disconnect()
    e.panner.disconnect()
  }

  get ear() {
    return this.heard
  }
  /** Follow the camera; call every frame. */
  hear(v: Stance, when = this.ctx.currentTime) {
    const e = (this.heard = ear(v))
    const values = [...e.at, ...e.forward, ...e.up]
    const l = this.ctx.listener
    if (!values.some((v, i) => Math.abs(v - (this.written[i] ?? Infinity)) > 0.005)) return this.update(when)
    this.written = values
    if (l.positionX) {
      const params = [l.positionX, l.positionY, l.positionZ, l.forwardX, l.forwardY, l.forwardZ, l.upX, l.upY, l.upZ]
      params.forEach((p, i) => step(p, values[i], when, this.ctx.currentTime))
    } else {
      // Safari before 14.1 and Firefox know only the old calls.
      l.setPosition(e.at[0], e.at[1], e.at[2])
      l.setOrientation(...e.forward, ...e.up)
    }
    this.update(when)
  }

  /** A point straight ahead for sources without a place, like a bell tolled out of sight. */
  ahead(e: Ear, reach: number): Point {
    const d = reach * 0.4
    return [e.at[0] + e.forward[0] * d, e.at[2] + e.forward[2] * d]
  }

  /** Rank the sounding sources and let the cap decide who is heard. */
  update(when = this.ctx.currentTime) {
    const e = this.heard
    const live: Emitter[] = []
    for (const em of this.emitters) if (em.until > when) live.push(em)
    for (const em of this.pool) if (em.until > when) live.push(em)
    for (const em of live) {
      const at = em.at ?? this.ahead(e, em.reach)
      em.score = em.weight * fall(relate(e, at, em.height).r, em.reach)
    }
    live.sort((a, b) => b.score - a.score)
    live.forEach((em, i) => {
      const open = i < CAP && em.score > 0
      if (open !== em.open) {
        em.open = open
        if (!open) this.stats.muted++
        // A single blow that loses its place is over; a lasting source only waits.
        if (!open && em.pooled) em.silence(when)
      }
      em.aim(e, when, false)
    })
  }

  /** How many placed sources are heard just now. */
  sounding(when = this.ctx.currentTime) {
    return this.playing(when).length
  }

  /** The sources that are heard just now. */
  playing(when = this.ctx.currentTime) {
    return [...this.emitters, ...this.pool].filter(em => em.until > when && em.open)
  }
  /** How many sources go through the head model just now. */
  heads(when = this.ctx.currentTime, except?: Emitter) {
    let n = 0
    for (const list of [this.emitters, this.pool])
      for (const em of list) if (em !== except && em.until > when && em.isSharp) n++
    return n
  }

  /** Called before an idle chain sounds again: the right panning model and the right level at once. */
  wake(em: Emitter, when: number, end: number) {
    const e = this.heard
    const at = em.at ?? this.ahead(e, em.reach)
    em.score = em.weight * fall(relate(e, at, em.height).r, em.reach)
    const sharp = this.heads(when, em)
    // Only a silent chain changes its model, so the switch is never heard. Loops that never end and
    // distant sources stay with the cheap panner; a free head slot goes to the next near one.
    const head = this.phones && sharp < SHARP && end < Infinity && em.score > 0.2
    // A stolen chain may still fade out its last blow; then it keeps its model.
    if (!em.sources.size) em.sharp(head)
    if (em.isSharp) this.stats.sharp++
    // The next update closes it again if the cap is full of louder ones.
    em.open = true
    em.aim(e, when, true)
  }

  /** One blow, call or impact at a place. Crowds of the same sound in one spot become one source with
   * at most three voices; the quietest give way when all chains are busy. Returns whether it is heard. */
  shot(key: string, buffer: AudioBuffer, s: Burst): boolean {
    const e = this.heard
    const height = s.height ?? MOUTH
    const heard = fall(relate(e, s.at, height).r, s.reach)
    if (heard * s.gain < 0.0005) {
      this.stats.dropped++
      return false
    }
    const rate = s.rate ?? 1
    for (const em of this.pool) {
      if (em.key !== key || em.until <= s.when || s.when - em.started > JOIN || !em.at) continue
      if (Math.hypot(em.at[0] - s.at[0], em.at[1] - s.at[1]) > CROWD) continue
      em.count++
      this.stats.joined++
      if (em.count > 3) return true
      // The crowd sits where its members are.
      const k = 1 / em.count
      em.move([em.at[0] + (s.at[0] - em.at[0]) * k, em.at[1] + (s.at[1] - em.at[1]) * k], height)
      this.start(em, buffer, s.when, s.gain * 0.7 ** (em.count - 1), rate)
      return true
    }
    const score = (s.weight ?? 1) * heard
    // A chain still ringing out may take a later blow, but only on the same output: rewiring is heard.
    let em = this.pool.find(p => p.until <= s.when && (!p.sources.size || p.out === s.out))
    if (!em && this.pool.length < POOL) {
      em = new Emitter(this, s.out, s.reach, s.weight ?? 1, true)
      this.pool.push(em)
    }
    if (!em) {
      const same = this.pool.filter(p => p.out === s.out)
      const weakest = same.reduce<Emitter | null>((a, b) => (!a || b.score < a.score ? b : a), null)
      if (!weakest || weakest.score >= score) {
        this.stats.dropped++
        return false
      }
      weakest.silence(Math.max(s.when, this.ctx.currentTime))
      this.stats.stolen++
      em = weakest
      em.until = 0
    }
    em.retarget(s.out)
    em.reach = s.reach
    em.weight = s.weight ?? 1
    em.key = key
    em.started = s.when
    em.count = 1
    em.move(s.at, height)
    // A stolen chain fades first; the new blow starts once it is quiet.
    const when = em.sources.size ? Math.max(s.when, this.ctx.currentTime) + 0.08 : s.when
    em.hold(when + buffer.duration / rate, when)
    this.start(em, buffer, when, s.gain, rate)
    this.stats.started++
    return true
  }

  private start(em: Emitter, buffer: AudioBuffer, when: number, gain: number, rate: number) {
    const source = new AudioBufferSourceNode(this.ctx, { buffer, playbackRate: rate })
    const level = new GainNode(this.ctx, { gain })
    source.connect(level).connect(em.input)
    em.sources.add(source)
    em.until = Math.max(em.until, when + buffer.duration / rate)
    source.onended = () => {
      em.sources.delete(source)
      level.disconnect()
    }
    source.start(when)
  }

  /** Houses and walls that stand between sources and the ear. At most once a second. */
  layout(s: State, force = false) {
    const now = this.ctx.currentTime
    if (!force && now - this.laid < 1) return
    this.laid = now
    const houses: House[] = [],
      walls: Wall[] = []
    for (const town of s.towns) {
      for (const b of town.buildings) {
        if (!b || b.phase === 'arriving') continue
        const [r, h] = SIZE[b.kind] ?? [2.5, 5.5]
        houses.push({
          x: b.at[0],
          z: b.at[1],
          r,
          h: b.phase === 'building' ? h * 0.5 : h,
          castle: b.kind === 'castle',
        })
      }
      for (const w of town.walls) if (!w.open || w.kind !== 'gate') walls.push({ a: w.a, b: w.b, h: WALL[w.kind] })
    }
    this.houses = houses
    this.walls = walls
    this.grid.clear()
    houses.forEach((h, i) => {
      for (let cx = Math.floor((h.x - h.r) / CELL); cx <= Math.floor((h.x + h.r) / CELL); cx++)
        for (let cz = Math.floor((h.z - h.r) / CELL); cz <= Math.floor((h.z + h.r) / CELL); cz++) {
          const key = cx * 4096 + cz
          const list = this.grid.get(key)
          if (list) list.push(i)
          else this.grid.set(key, [i])
        }
    })
    if (this.stamp.length < houses.length) this.stamp = new Uint32Array(houses.length * 2)
  }
  /** Snow on the ground (0 to 1) and falling snow make the valley drier. */
  weather(cover: number, falling: number) {
    this.wet = clamp(1 - 0.55 * cover - 0.25 * falling)
  }

  private near(x0: number, z0: number, x1: number, z1: number, each: (h: House) => void) {
    const v = ++this.visit
    for (let cx = Math.floor(Math.min(x0, x1) / CELL); cx <= Math.floor(Math.max(x0, x1) / CELL); cx++)
      for (let cz = Math.floor(Math.min(z0, z1) / CELL); cz <= Math.floor(Math.max(z0, z1) / CELL); cz++)
        for (const i of this.grid.get(cx * 4096 + cz) ?? []) {
          if (this.stamp[i] === v) continue
          this.stamp[i] = v
          each(this.houses[i])
        }
  }

  /** How closed in a place is, 0 on the meadow to 1 in a narrow lane or the castle yard. */
  enclosure(p: Point) {
    let sum = 0
    this.near(p[0] - 16, p[1] - 16, p[0] + 16, p[1] + 16, h => {
      const d = Math.max(0, Math.hypot(h.x - p[0], h.z - p[1]) - h.r)
      if (h.castle) sum += 2.5 * clamp(1 - d / 12)
      else sum += (h.h / 6) * clamp(1 - d / 7)
    })
    for (const w of this.walls) sum += 0.9 * clamp(1 - segmentDistance(p, w.a, w.b) / 8)
    return clamp(sum / 3)
  }

  /** How much stands between a source and the ear, 0 to about 1. Houses are columns, walls are fences;
   * the ray climbs from the source to the ear and passes over whatever is lower. */
  muffle(p: Point, height: number, e: Ear) {
    const ex = e.at[0],
      ez = e.at[2],
      ey = e.at[1]
    const dx = ex - p[0],
      dz = ez - p[1]
    const span = dx * dx + dz * dz
    if (span < 1) return 0
    let sum = 0
    this.near(p[0], p[1], ex, ez, h => {
      const t = ((h.x - p[0]) * dx + (h.z - p[1]) * dz) / span
      if (t <= 0 || t >= 1) return
      // The house the source stands in does not hide it.
      if (Math.hypot(h.x - p[0], h.z - p[1]) < h.r + 0.6) return
      const d = Math.hypot(p[0] + dx * t - h.x, p[1] + dz * t - h.z)
      if (d >= h.r || height + (ey - height) * t >= h.h) return
      sum += 0.45 + 0.55 * (1 - d / h.r)
    })
    for (const w of this.walls) {
      const t = crossing(p, [ex, ez], w.a, w.b)
      if (t !== null && height + (ey - height) * t < w.h) sum += 0.8
    }
    return 1 - Math.exp(-1.1 * sum)
  }
}

function blockwise(...params: AudioParam[]) {
  for (const param of params)
    try {
      param.automationRate = 'k-rate'
    } catch {
      // Older Safari knows no automation rate; it then works per sample.
    }
}

/** Glide without steps; `tau` 0 sets the value at once. */
function ramp(param: AudioParam, value: number, when: number, tau: number) {
  if (tau <= 0) {
    param.cancelScheduledValues(when)
    param.setValueAtTime(value, when)
  } else param.setTargetAtTime(value, when, tau)
}

function place(p: PannerNode, x: number, y: number, z: number, when: number) {
  const now = p.context.currentTime
  if (p.positionX) {
    step(p.positionX, x, when, now)
    step(p.positionY, y, when, now)
    step(p.positionZ, z, when, now)
  } else p.setPosition(x, y, z)
}
/** Places move in steps, once a frame. Anything waiting in the timeline of a panner or the listener,
 * a glide or a later value, puts every panner on its per-sample path, which costs about three times
 * as much (see `cost` in tests/klang/stage.ts). Only a scene planned ahead, as in the tests, queues. */
function step(param: AudioParam, value: number, when: number, now: number) {
  if (when > now + 0.003) param.setValueAtTime(value, when)
  else param.value = value
}

function segmentDistance(p: Point, a: Point, b: Point) {
  const dx = b[0] - a[0],
    dz = b[1] - a[1]
  const t = clamp(((p[0] - a[0]) * dx + (p[1] - a[1]) * dz) / (dx * dx + dz * dz || 1))
  return Math.hypot(a[0] + dx * t - p[0], a[1] + dz * t - p[1])
}
/** Where along p→q the segment a→b is crossed, or null. */
function crossing(p: Point, q: Point, a: Point, b: Point) {
  const rx = q[0] - p[0],
    rz = q[1] - p[1],
    sx = b[0] - a[0],
    sz = b[1] - a[1]
  const d = rx * sz - rz * sx
  if (Math.abs(d) < 1e-9) return null
  const t = ((a[0] - p[0]) * sz - (a[1] - p[1]) * sx) / d
  const u = ((a[0] - p[0]) * rz - (a[1] - p[1]) * rx) / d
  return t > 0 && t < 1 && u >= 0 && u <= 1 ? t : null
}

/** The common room: early reflections from walls a few metres away, then a short dark tail.
 * Both ears get their own taps, so the room is wide even for a single source in the middle. */
export function impulse(ctx: BaseAudioContext): AudioBuffer {
  const rate = ctx.sampleRate
  const length = Math.floor(rate * 0.75)
  const buffer = ctx.createBuffer(2, length, rate)
  let seed = 7
  const noise = () => ((seed = (seed * 16807) % 2147483647) / 2147483647) * 2 - 1
  const taps = [
    [0.0071, 0.7],
    [0.0113, -0.55],
    [0.0167, 0.46],
    [0.0229, -0.38],
    [0.0302, 0.3],
    [0.0391, -0.24],
    [0.0497, 0.18],
  ]
  for (let channel = 0; channel < 2; channel++) {
    const data = buffer.getChannelData(channel)
    for (const [at, gain] of taps) {
      const i = Math.floor((at + channel * 0.0017 * (gain > 0 ? 1 : -0.6)) * rate)
      data[i] += gain * (channel ? 0.85 : 1)
    }
    const start = Math.floor(rate * 0.012)
    let low = 0
    for (let i = start; i < length; i++) {
      const t = i / rate
      // Darker with time: the one-pole low pass closes.
      low += (0.7 - (0.55 * i) / length) * (noise() - low)
      data[i] += low * 0.32 * Math.exp(-t / 0.1) * Math.min(1, (t - 0.012) / 0.01)
    }
  }
  return buffer
}
