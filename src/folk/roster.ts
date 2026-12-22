import { clamp, type Point } from '../state'

/** Everybody the painter draws carries a number that stays the same after
 * reloading: a group, the house or company they belong to and their place in it. */
export const Group = {
  worker: 1,
  guild: 2,
  neighbour: 3,
  walker: 4,
  hamlet: 5,
  croft: 6,
  guest: 7,
  couple: 8,
  knight: 9,
  pilgrim: 10,
  driver: 11,
  soldier: 12,
  envoy: 13,
  steward: 14,
  child: 15,
  elder: 16,
  gossip: 17,
  hen: 18,
  dog: 19,
  /** Sheep, cows and the other beasts. The owner names the kind. */
  beast: 20,
} as const
export type Group = (typeof Group)[keyof typeof Group]
export const personKey = (group: Group, owner: number, slot = 0) => group * 1e8 + owner * 100 + slot
export const groupOf = (key: number) => Math.floor(key / 1e8) as Group
export const ownerOf = (key: number) => Math.floor((key % 1e8) / 100)
export const slotOf = (key: number) => key % 100

export type Mime =
  'wave' | 'bow' | 'hips' | 'shrug' | 'scold' | 'think' | 'cheer' | 'talk' | 'salute' | 'laugh' | 'hop' | 'away'

export interface Presence {
  key: number
  x: number
  y: number
  z: number
  yaw: number
  height: number
  look: number
}

/** The pose of one arm, relative to the shoulders of a villager. */
export const hand = { x: 0, y: 0, z: 0 }
/** Where a hand wants to be. `main` is the free hand, d is its side. */
export function gesture(m: Mime, d: number, main: boolean, t: number) {
  const beat = Math.sin(t * 5.3)
  const to = (x: number, y: number, z: number) => {
    hand.x = x * d
    hand.y = y
    hand.z = z
  }
  if (m === 'wave' && main) to(0.311 + 0.057 * Math.sin(t * 10.3), 0.932, 0.083)
  else if (m === 'bow') main ? to(0.018, 0.601, 0.134) : to(0.278, 0.466, -0.072)
  else if (m === 'hips' || m === 'away') to(0.143, 0.487, 0.052)
  else if (m === 'shrug') to(0.294, 0.602 + 0.03 * Math.sin(t * 3.7), 0.173)
  else if (m === 'scold') main ? to(0.121, 0.791 + 0.034 * Math.sin(t * 11), 0.247) : to(0.143, 0.487, 0.052)
  else if (m === 'think') main ? to(0.031, 0.781, 0.121) : to(-0.031, 0.553, 0.142)
  else if (m === 'cheer' || m === 'hop') to(0.206, 0.986 + 0.026 * beat, 0.042)
  else if (m === 'talk')
    main
      ? to(0.189 + 0.037 * beat, 0.577 + 0.072 * Math.sin(t * 4.1), 0.215)
      : to(0.202, 0.469 + 0.041 * Math.sin(t * 3.3 + 2), 0.148)
  else if (m === 'salute' && main) to(0.081, 0.873, 0.099)
  else if (m === 'laugh') to(0.061, 0.503 + 0.018 * Math.sin(t * 17), 0.126)
  else to(0.173, 0.388, 0.044)
  return hand
}
export const bend = (m: Mime, age: number, t: number) =>
  m === 'bow'
    ? 0.54 * Math.sin(Math.PI * clamp(age / 1.25))
    : m === 'laugh'
      ? 0.05 * Math.sin(t * 15) - 0.09
      : m === 'scold'
        ? 0.09
        : m === 'think'
          ? 0.045
          : 0
export const bounce = (m: Mime, t: number) =>
  m === 'cheer' || m === 'hop' ? 0.105 * Math.abs(Math.sin(t * (m === 'hop' ? 7.2 : 5.6))) : 0

const crumbs = 72,
  spacing = 0.26
/** Somebody who has stopped for the lord. Their day goes on without them,
 * so they remember the way and hurry after it once the talk is over. */
export class Guest {
  key = 0
  x = 0
  y = 0
  z = 0
  yaw = 0
  pace = 0
  walked = 0
  height = 1
  mime: Mime = 'bow'
  since = 0
  /** Holding still until this second, measured on the painter's own clock. */
  until = 0
  approach = 0
  seen = -1
  away = false
  /** Marching or driving: speaks without leaving the ranks. */
  busy = false
  private readonly trail = new Float32Array(crumbs * 2)
  private head = 0
  private count = 0
  private live: Point = [0, 0]
  reset(p: Presence) {
    this.key = p.key
    this.x = this.live[0] = p.x
    this.z = this.live[1] = p.z
    this.y = p.y
    this.yaw = p.yaw
    this.height = p.height
    this.pace = this.walked = this.approach = this.head = this.count = 0
    this.away = this.busy = false
    this.seen = -1
  }
  /** The place their errand would have taken them to by now. */
  remember(x: number, z: number) {
    const [a, b] = this.live
    const d = Math.hypot(x - a, z - b)
    if (d < spacing) return
    if (d > 4 || this.count === crumbs) this.count = 0
    const i = ((this.head + this.count++) % crumbs) * 2
    this.trail[i] = this.live[0] = x
    this.trail[i + 1] = this.live[1] = z
  }
  stand(eyeX: number, eyeZ: number, dt: number) {
    const turn = Math.atan2(eyeX - this.x, eyeZ - this.z) + (this.away ? Math.PI : 0)
    if (this.approach > 0) {
      const step = Math.min(this.approach, dt * 1.7)
      this.approach -= step
      this.x += Math.sin(turn) * step
      this.z += Math.cos(turn) * step
      this.walked += step
    }
    this.pace += ((this.approach > 0 ? 1.2 : 0) - this.pace) * (1 - Math.exp(-dt * 11))
    this.face(turn, dt, 8.6)
  }
  /** Returns true once they have caught up with their own errand. */
  hurry(x: number, z: number, yaw: number, dt: number) {
    let left = dt * (2.05 + this.count * spacing * 0.31)
    while (left > 0) {
      const i = this.head * 2
      const tx = this.count ? this.trail[i] : x,
        tz = this.count ? this.trail[i + 1] : z
      const dx = tx - this.x,
        dz = tz - this.z,
        d = Math.hypot(dx, dz)
      if (d > 0.012) this.face(Math.atan2(dx, dz), dt, 13)
      const step = Math.min(d, left)
      if (d > 1e-5) {
        this.x += (dx / d) * step
        this.z += (dz / d) * step
        this.walked += step
      }
      left -= step
      if (step < d) break
      if (!this.count) {
        this.pace *= Math.exp(-dt * 11)
        this.face(yaw, dt, 9)
        return Math.cos(yaw - this.yaw) > 0.96
      }
      this.head = (this.head + 1) % crumbs
      this.count--
    }
    this.pace += (1.24 - this.pace) * (1 - Math.exp(-dt * 9))
    return false
  }
  private face(yaw: number, dt: number, speed: number) {
    this.yaw += Math.atan2(Math.sin(yaw - this.yaw), Math.cos(yaw - this.yaw)) * (1 - Math.exp(-dt * speed))
  }
}

/** A reusable list of who was drawn in this frame. */
export class Roster {
  readonly list: Presence[] = []
  size = 0
  readonly guests: Guest[] = []
  add(key: number, x: number, y: number, z: number, yaw: number, height: number, look: number) {
    const p = (this.list[this.size++] ??= { key, x, y, z, yaw, height, look })
    p.key = key
    p.x = x
    p.y = y
    p.z = z
    p.yaw = yaw
    p.height = height
    p.look = look
  }
  find(key: number) {
    for (let i = 0; i < this.size; i++) if (this.list[i].key === key) return this.list[i]
  }
  guest(key: number) {
    for (const g of this.guests) if (g.key === key) return g
  }
  /** Ask a person to stop. The longest forgotten guest gives way. */
  stop(key: number, now: number, seconds: number, mime: Mime) {
    const p = this.find(key)
    let g = this.guest(key)
    if (!g) {
      if (!p) return
      g = this.guests.find(g => !g.key)
      if (!g && this.guests.length < 4) this.guests.push((g = new Guest()))
      g ??= this.guests.reduce((a, b) => (b.until < a.until ? b : a))
      g.reset(p)
    }
    g.until = now + seconds
    g.mime = mime
    g.since = now
    return g
  }
}
