import { CUT } from './humanPose'
import { type State, type Squad, type Point, type Troop, type Arm, clamp, dist, engine } from '../state'

/** Who fights whom, man against man, and what each of them does at this
 * instant. The engine counts one blow per company and period; here every
 * blow becomes one man's cut at one foe, landing on the very tick the
 * damage is counted. Between the counted blows the pairs trade blows that
 * are caught on shield or blade, in bursts with breathing space between.
 * Everything follows from the state and the tick, so a reload and both
 * players in a duel see the same fight. */

/** Ticks between two blows of a company (battle.rs). */
export const period = (k: Troop) =>
  k === 'bow' ? 24 : k === 'crossbow' ? 44 : k === 'gun' ? 90 : k === 'ram' ? 32 : k === 'halberd' ? 20 : 16
/** Reach of a blow in the engine. */
const MELEE = 1.85
/** How far apart two men stand when they fight, by weapon. */
const reach = (k: Troop) => (k === 'halberd' ? 0.98 : k === 'spear' ? 0.95 : k === 'rider' ? 0.8 : 0.8)
/** A full charge, as the engine counts it (battle.rs). */
export const CHARGE = 600
export const melee = (k: Troop) => k === 'sword' || k === 'spear' || k === 'halberd' || k === 'rider'

export function hash(a: number, b = 0, c = 0) {
  let h = Math.imul(a ^ 0x9e3779b9, 0x85ebca6b) ^ Math.imul(b + 0x632be5ab, 0xc2b2ae35)
  h ^= Math.imul(c + 0x27d4eb2f, 0x165667b1)
  h ^= h >>> 15
  h = Math.imul(h, 0x2c1b3c6d)
  h ^= h >>> 12
  h = Math.imul(h, 0x297a2d39)
  h ^= h >>> 15
  return (h >>> 0) / 4294967296
}

export type Act = 'guard' | 'strike' | 'checked' | 'block' | 'parry' | 'evade' | 'wound'
export interface Beat {
  act: Act
  /** ticks since contact, negative before it */
  at: number
  /** where it lands: 0 head, 1 arm, 2 trunk, 3 leg */
  aim: number
  /** 1 a forehand cut, -1 a backhand, 0 a thrust */
  side: number
  seed: number
}
const GUARD: Beat = { act: 'guard', at: 0, aim: 2, side: 0, seed: 0 }

export interface Man {
  slot: number
  /** stance centre and facing */
  at: Point
  yaw: number
  /** the foe's stance centre */
  foe: Point | null
  main: Beat
  /** a counted blow taken, laid over the main beat */
  hurt: Beat | null
  /** blood on the clothes, 0 to 1 */
  blood: number
  /** 0 standing in rank, 1 in the fight */
  engaged: number
}
/** A man struck down: where, from where, and when. */
export interface Death {
  squad: number
  slot: number
  at: Point
  yaw: number
  /** where the blow came from */
  from: Point
  when: number
  arm: Arm
  aim: number
  side: number
  /** the company's kind, side and livery for the body */
  u: Squad
  /** the kind of company that struck, if known */
  by?: Troop
  /** CUT bits: what the blow took off */
  cut: number
}
/** Whether the blow that kills takes off a hand, a forearm or the head:
 * about one death in ten to fifteen, by the weapon. Rarely the head, most
 * often by halberd, from the saddle or by a ball. */
export function severs(by: Troop | undefined, arm: Arm, side: number, h: number) {
  const chance =
    arm === 'ball'
      ? 0.12
      : arm !== 'blade'
        ? 0
        : by === 'halberd'
          ? 0.15
          : by === 'rider'
            ? 0.13
            : by === 'sword'
              ? 0.08
              : 0
  if (h >= chance) return 0
  const k = h / chance
  if (k < (by === 'sword' ? 0.08 : 0.25)) return CUT.head
  // a cut from the weapon side meets the shield arm, a back cut the other
  const off = side > 0 ? k < 0.75 : k > 0.85
  return k % 0.1 < 0.05 ? (off ? CUT.offArm : CUT.arm) : off ? CUT.offHand : CUT.hand
}

interface Blow {
  t: number
  by: number
  slot: number
  victim: number
  vslot: number
  aim: number
  side: number
}

/** The spot of a man in his company's frame: x to the side, z ahead. */
export function rank(u: Squad, i: number): [number, number] {
  const s = i === 0 ? 0 : i === 1 ? -1 : 1
  const mounted = u.kind === 'rider',
    lift = u.kind === 'ram'
  const x =
    s *
    (mounted
      ? u.formation === 'shield'
        ? 0.738
        : 1.04
      : u.entrance
        ? 0.52
        : lift
          ? 0.847
          : u.formation === 'shield'
            ? 0.376
            : u.formation === 'wedge'
              ? 0.463
              : 0.591)
  const z = mounted
    ? s === 0
      ? 0
      : u.formation === 'wedge'
        ? -1.42
        : -0.13
    : u.entrance
      ? i === 0
        ? 0.285
        : -0.16
      : lift
        ? i === 0
          ? -1.27
          : 0.186
        : s === 0
          ? 0
          : u.formation === 'wedge'
            ? -0.747
            : -0.093
  return [x, z]
}
const place = (u: Squad, i: number): Point => {
  const [x, z] = rank(u, i)
  const c = u.facing[1],
    s = u.facing[0]
  return [u.at[0] + x * c + z * s, u.at[1] + z * c - x * s]
}
const turn = (v: Point, a: number): Point => [
  v[0] * Math.cos(a) + v[1] * Math.sin(a),
  v[1] * Math.cos(a) - v[0] * Math.sin(a),
]

export class Melee {
  /** The living men of each company by slot. A dead man's slot stays empty. */
  readonly slots = new Map<number, number[]>()
  /** each company as last seen: the engine drops a company wiped out */
  private readonly kept = new Map<number, Squad>()
  /** Men struck by a missile fall when it arrives, not when it is loosed. */
  readonly doomed = new Map<number, { slot: number; when: number; from: Point; arm: Arm; by?: Troop }[]>()
  readonly men = new Map<number, Man[]>()
  readonly deaths: Death[] = []
  /** The foe of each fighting company. */
  readonly foes = new Map<number, number>()
  private readonly seen = new Set<string>()
  private readonly last = new Map<number, Map<number, { at: Point; yaw: number }>>()

  /** The living slots of a company, for drawing. */
  alive(u: Squad) {
    return this.slots.get(u.id) ?? []
  }
  /** Where a man of the company was last drawn, for his fall. */
  remember(id: number, slot: number, at: Point, yaw: number) {
    let m = this.last.get(id)
    if (!m) this.last.set(id, (m = new Map()))
    const p = m.get(slot)
    if (p) {
      p.at = at
      p.yaw = yaw
    } else m.set(slot, { at, yaw })
  }

  /** the state last planned and the instant the beats stand at */
  private planned?: State
  private shown = 0
  /** Plan once a tick; between ticks the beats only run on. */
  plan(s: State, tick: number) {
    if (s === this.planned) {
      const d = tick - this.shown
      this.shown = tick
      for (const men of this.men.values())
        for (const m of men) {
          if (m.main !== GUARD) m.main.at += d
          if (m.hurt) m.hurt.at += d
        }
      return
    }
    this.planned = s
    this.shown = tick
    this.men.clear()
    this.foes.clear()
    const now = s.tick
    const byId = new Map<number, Squad>()
    for (const u of s.squads) byId.set(u.id, u)
    // Forget companies gone or healed at home.
    for (const id of this.slots.keys()) {
      const u = byId.get(id)
      if (!u || u.hp <= 0) {
        // wiped out: the last men fall; healed at home: they are simply gone
        const gone = u ?? this.kept.get(id)
        if (gone && (u || s.strikes.some(h => h.hit.kind === 'squad' && h.hit.id === id)))
          this.fell(gone, this.slots.get(id)!, s, now)
        this.slots.delete(id)
        this.doomed.delete(id)
        this.last.delete(id)
        this.kept.delete(id)
      }
    }
    for (const key of this.seen) if (now - +key.split(':')[0] > 40) this.seen.delete(key)
    const peace = s.tick < s.truce && (s.mode === 'duel' || s.mode === 'skirmish')
    // Who stands against whom.
    for (const u of s.squads) {
      if (u.hp <= 0 || !melee(u.kind) || u.entrance || u.routed || peace) continue
      let foe: Squad | undefined
      const t = u.target?.kind === 'squad' ? byId.get(u.target.id) : undefined
      if (t && t.hp > 0 && !t.entrance && dist(t.at, u.at) <= MELEE + 0.05) foe = t
      else {
        let best = MELEE + 0.05
        for (const v of s.squads)
          if (v.side !== u.side && v.hp > 0 && !v.entrance && dist(v.at, u.at) < best) {
            best = dist(v.at, u.at)
            foe = v
          }
      }
      if (foe) this.foes.set(u.id, foe.id)
    }
    // Keep the roll of the living; the dead are taken out where they fell.
    for (const u of s.squads) {
      if (u.hp <= 0) continue
      const n = Math.ceil(u.hp / (u.kind === 'ram' ? 50 : 40))
      let slots = this.slots.get(u.id)
      if (!slots) this.slots.set(u.id, (slots = Array.from({ length: n }, (_, i) => i)))
      this.kept.set(u.id, u)
      const doomed = this.doomed.get(u.id) ?? []
      // n counts the living; a man a missile is still flying at is no longer one
      while (slots.length < n) {
        let k = 0
        while (slots.includes(k) || doomed.some(d => d.slot === k)) k++
        slots.push(k)
        slots.sort((a, b) => a - b)
      }
      while (slots.length > n) this.strike(u, slots, doomed, s, now)
      if (doomed.length) this.doomed.set(u.id, doomed)
      for (let i = doomed.length - 1; i >= 0; i--)
        if (tick >= doomed[i].when) {
          const d = doomed[i]
          doomed.splice(i, 1)
          // a bolt finds the neck or the helmet more often than an arrow
          const h = hash(u.id, d.slot, now)
          this.bury(u, d.slot, d.from, now, d.arm, h < (d.arm === 'bolt' ? 0.3 : 0.15) ? 0 : h < 0.6 ? 2 : 1, 1, d.by)
        }
    }
    // Blows counted by the engine, last and next, and who gives and takes them.
    const blows: Blow[] = []
    const out = new Map<number, Blow[]>(),
      into = new Map<number, Blow[]>()
    const key = (id: number, slot: number) => id * 8 + slot
    for (const [id, fid] of this.foes) {
      const u = byId.get(id)!,
        f = byId.get(fid)!
      const P = period(u.kind)
      const times = [u.last]
      if (u.last + P > now) times.push(u.last + P)
      else times.push(now + Math.max(1, u.cooldown))
      for (const t of times) {
        if (t <= 0 || Math.abs(t - tick) > 14) continue
        const slots = this.alive(u)
        if (!slots.length) continue
        const slot = slots[Math.floor(t / P) % slots.length]
        const vslot = this.partner(u, slot, f)
        if (vslot < 0) continue
        const h = hash(id, t)
        const b: Blow = {
          t,
          by: id,
          slot,
          victim: fid,
          vslot,
          aim: h < 0.12 ? 0 : h < 0.5 ? 1 : h < 0.8 ? 2 : 3,
          side:
            u.kind === 'spear' || u.kind === 'halberd'
              ? (h * 7) % 1 < 0.5
                ? 0
                : 1
              : [1, -1, 1, 0][Math.floor(h * 40) % 4],
        }
        blows.push(b)
        const k1 = key(id, slot),
          k2 = key(fid, vslot)
        ;(out.get(k1) ?? memo(out, k1)).push(b)
        ;(into.get(k2) ?? memo(into, k2)).push(b)
      }
    }
    // Every man: his place in the fight, first those who meet a foe face
    // to face, then those who close round a foe already engaged.
    const stand = new Map<number, Man>()
    const later: [Squad, Squad, number, Man][] = []
    for (const u of s.squads) {
      if (u.hp <= 0 || engine(u.kind)) continue
      const slots = [...this.alive(u), ...(this.doomed.get(u.id) ?? []).map(d => d.slot)]
      const fid = this.foes.get(u.id)
      const f = fid !== undefined ? byId.get(fid) : undefined
      const men: Man[] = []
      for (const slot of slots) {
        const blood = this.blood(u, slot)
        const base = place(u, slot)
        const man: Man = {
          slot,
          at: base,
          yaw: Math.atan2(...u.facing),
          foe: null,
          main: GUARD,
          hurt: null,
          blood,
          engaged: 0,
        }
        men.push(man)
        stand.set(key(u.id, slot), man)
        if (!f) continue
        const vslot = this.partner(u, slot, f)
        const fb = place(f, vslot)
        man.engaged = 1
        man.foe = fb
        const mutual = this.foes.get(f.id) === u.id
        if (!mutual || this.partner(f, vslot, u) !== slot) {
          later.push([u, f, vslot, man])
          continue
        }
        const dir = norm([fb[0] - base[0], fb[1] - base[1]])
        const gap = (reach(u.kind) + reach(f.kind)) / 2
        const pair = pairing(u.id * 8 + slot, f.id * 8 + vslot)
        // The line of a pair surges back and forth, a slow drift pushed by
        // whoever has the upper hand, and parts for breath between bursts.
        const sign = u.id < f.id ? 1 : -1
        const drift =
          0.22 * Math.sin(tick * 0.031 + hash(pair) * 6.28) + 0.1 * Math.sin(tick * 0.083 + hash(pair, 1) * 6.28)
        const shift = sign * drift + 0.18 * clamp((u.hp - f.hp) / 120, -1, 1)
        // no breathing space while a counted blow is coming or just fell
        const near = [...(out.get(key(u.id, slot)) ?? []), ...(into.get(key(u.id, slot)) ?? [])]
        let calm = 1
        for (const b of near) calm = Math.min(calm, clamp((Math.abs(b.t - tick) - 7) / 6))
        const g = gap / 2 + breathing(pair, tick) * calm
        const mid: Point = [(base[0] + fb[0]) / 2, (base[1] + fb[1]) / 2]
        man.at = [mid[0] - dir[0] * (g - shift), mid[1] - dir[1] * (g - shift)]
        man.yaw = Math.atan2(dir[0], dir[1])
      }
      this.men.set(u.id, men)
    }
    for (const [u, f, vslot, man] of later) {
      const other = stand.get(key(f.id, vslot))
      const centre = other?.at ?? place(f, vslot)
      man.foe = centre
      const gap = (reach(u.kind) + reach(f.kind)) / 2
      const dir = norm([centre[0] - man.at[0], centre[1] - man.at[1]])
      // more men than foes: they close round him and look for an opening
      const crowd = this.alive(u).filter(k => this.partner(u, k, f) === vslot)
      const j = Math.max(0, crowd.indexOf(man.slot))
      const a = j === 0 && this.foes.get(f.id) !== u.id ? 0 : (j % 2 ? -1 : 1) * (0.9 + 0.35 * Math.floor(j / 2))
      const away = turn([-dir[0], -dir[1]], a + 0.2 * Math.sin(tick * 0.04 + man.slot))
      const g = gap + 0.04 + 0.07 * Math.sin(tick * 0.06 + man.slot * 2)
      man.at = [centre[0] + away[0] * g, centre[1] + away[1] * g]
      man.yaw = Math.atan2(centre[0] - man.at[0], centre[1] - man.at[1])
    }
    // Their beats: a counted blow given or taken, else an exchange.
    for (const u of s.squads) {
      const men = this.men.get(u.id)
      const fid = this.foes.get(u.id)
      const f = fid !== undefined ? byId.get(fid) : undefined
      if (!men || !f) continue
      for (const man of men) {
        const slot = man.slot
        const vslot = this.partner(u, slot, f)
        const mine = out.get(key(u.id, slot)) ?? []
        const theirs = into.get(key(u.id, slot)) ?? []
        for (const b of theirs) {
          const d = tick - b.t
          if (d > -1 && d < 11) man.hurt = { act: 'wound', at: d, aim: b.aim, side: b.side, seed: b.t }
        }
        for (const b of mine) {
          const d = tick - b.t
          if (d > -8 && d < 9) man.main = { act: 'strike', at: d, aim: b.aim, side: b.side, seed: b.t }
        }
        const primary = this.foes.get(f.id) === u.id && this.partner(f, vslot, u) === slot
        if (man.main !== GUARD || !primary) continue
        // exchanges on the pair's own beat, never across a counted blow
        const pair = pairing(u.id * 8 + slot, f.id * 8 + vslot)
        const Q = 12 + Math.floor(hash(pair, 3) * 5),
          o = Math.floor(hash(pair, 4) * Q)
        const near = [...mine, ...theirs, ...(out.get(key(f.id, vslot)) ?? []), ...(into.get(key(f.id, vslot)) ?? [])]
        const k0 = Math.floor((tick - o) / Q)
        for (const k of [k0, k0 + 1]) {
          const x = k * Q + o,
            d = tick - x
          if (d < -8 || d > 9 || near.some(b => Math.abs(b.t - x) < 11)) continue
          if (breathing(pair, x) > 0.02 || hash(pair, k, 5) < 0.2) continue
          const lead = (k + Math.floor(hash(pair, 6) * 2)) % 2 === 0
          const me = u.id * 8 + slot < f.id * 8 + vslot ? lead : !lead
          const h = hash(pair, k)
          const side = [1, -1, 1, 0][Math.floor(h * 4)]
          if (me) man.main = { act: 'checked', at: d, aim: 2, side, seed: x }
          else {
            const shielded = u.shield && u.kind !== 'halberd'
            man.main = {
              act: shielded ? 'block' : u.kind === 'spear' || h > 0.7 ? 'evade' : 'parry',
              at: d,
              aim: 2,
              side: -side,
              seed: x,
            }
          }
        }
      }
    }
    this.spread(s)
  }
  /** Ticks since this man of a shooting company last loosed, negative while
   * his next shot is at most `lead` ticks away: the shots go round the men. */
  cycle(u: Squad, slot: number, tick: number, lead: number) {
    const slots = this.alive(u),
      n = slots.length,
      P = period(u.kind)
    if (!n || u.last <= 0) return 999
    let best = -Infinity
    for (let j = -n; j <= n; j++) {
      const T = u.last + j * P
      if (T <= 0 || T > tick + lead || slots[Math.floor(T / P) % n] !== slot) continue
      // a shot after the last one only while the company keeps shooting
      if (j > 0 && (u.cooldown <= 0 || u.cooldown > P)) continue
      best = Math.max(best, T)
    }
    return best === -Infinity ? 999 : tick - best
  }
  /** Blood on a man's clothes, by what his company has lost. */
  blood(u: Squad, slot: number) {
    return clamp((1 - u.hp / 120) * (0.6 + 0.9 * hash(u.id, slot, 7)) - 0.05)
  }
  /** The man of company f that a man of company u fights. Both companies
   * order their men along the same line, so the pairs agree from both sides. */
  partner(u: Squad, slot: number, f: Squad) {
    const mine = this.alive(u),
      theirs = this.alive(f)
    if (!mine.length || !theirs.length) return -1
    const [a, b] = u.id < f.id ? [u, f] : [f, u]
    const d = norm([b.at[0] - a.at[0], b.at[1] - a.at[1]])
    const across = (q: Squad, k: number) => {
      const p = place(q, k)
      return p[0] * -d[1] + p[1] * d[0]
    }
    const order = (q: Squad, list: number[]) => [...list].sort((x, y) => across(q, x) - across(q, y))
    const m = order(u, mine),
      t = order(f, theirs)
    const i = m.indexOf(slot)
    if (i < 0) return t[0]
    const nU = m.length,
      nF = t.length
    return t[nU >= nF ? Math.floor((i * nF) / nU) : Math.ceil((i * nF) / nU)]
  }
  /** Nobody stands inside anybody else. */
  private spread(s: State) {
    const all: Man[] = []
    for (const m of this.men.values()) for (const x of m) if (x.engaged) all.push(x)
    for (let pass = 0; pass < 3; pass++)
      for (let i = 0; i < all.length; i++)
        for (let j = i + 1; j < all.length; j++) {
          const a = all[i].at,
            b = all[j].at
          const dx = b[0] - a[0],
            dz = b[1] - a[1],
            d = Math.hypot(dx, dz)
          if (d >= 0.44 || d < 1e-6) continue
          const k = (0.44 - d) / d / 2
          all[i].at = [a[0] - dx * k, a[1] - dz * k]
          all[j].at = [b[0] + dx * k, b[1] + dz * k]
        }
    void s
  }
  /** A man of the company dies: the one the last counted blow fell on, or
   * the one a missile is about to reach. */
  private strike(
    u: Squad,
    slots: number[],
    doomed: { slot: number; when: number; from: Point; arm: Arm; by?: Troop }[],
    s: State,
    now: number
  ) {
    let hit = s.strikes.filter(h => h.hit.kind === 'squad' && h.hit.id === u.id).sort((a, b) => b.at - a.at)[0]
    if (hit && this.seen.has(hit.at + ':' + hit.by + ':' + u.id)) hit = undefined as never
    let slot = slots[slots.length - 1]
    const by = hit && s.squads.find(q => q.id === hit.by)
    if (hit) {
      this.seen.add(hit.at + ':' + hit.by + ':' + u.id)
      if (hit.arm === 'blade' && by && this.foes.get(by.id) === u.id) {
        const bs = this.alive(by)
        const striker = bs[Math.floor(hit.at / period(by.kind)) % Math.max(1, bs.length)]
        const v = striker === undefined ? -1 : this.partner(by, striker, u)
        if (slots.includes(v)) slot = v
      } else slot = slots[Math.floor(hash(hit.at, hit.by, u.id) * slots.length)]
    }
    slots.splice(slots.indexOf(slot), 1)
    const from: Point = hit ? hit.from : [u.at[0] + u.facing[0], u.at[1] + u.facing[1]]
    if (hit && hit.ranged) {
      const fly = hit.arm === 'arrow' ? 6 : hit.arm === 'bolt' ? 4 : hit.arm === 'ball' ? 5 : 1
      doomed.push({ slot, when: hit.at + fly, from, arm: hit.arm, by: by?.kind })
      return
    }
    const h = hash(hit?.at ?? now, hit?.by ?? 0)
    const side = [1, -1, 1, 0][Math.floor(h * 40) % 4]
    this.bury(u, slot, from, now, hit?.arm ?? 'blade', h < 0.12 ? 0 : h < 0.5 ? 1 : h < 0.8 ? 2 : 3, side, by?.kind)
  }
  private bury(u: Squad, slot: number, from: Point, when: number, arm: Arm, aim: number, side: number, by?: Troop) {
    const m = this.last.get(u.id)?.get(slot)
    const at = m?.at ?? place(u, slot)
    const cut = severs(by, arm, side, hash(when, u.id, slot + 71))
    if (cut) aim = cut === CUT.head ? 0 : 1
    this.deaths.push({
      squad: u.id,
      slot,
      at,
      yaw: m?.yaw ?? Math.atan2(...u.facing),
      from,
      when,
      arm,
      aim,
      side,
      u,
      by,
      cut,
    })
  }
  /** The last men of a company that has lost its last hit point. */
  private fell(u: Squad, slots: number[], s: State, now: number) {
    const hit = s.strikes.filter(h => h.hit.kind === 'squad' && h.hit.id === u.id).sort((a, b) => b.at - a.at)[0]
    const by = hit && s.squads.find(q => q.id === hit.by)?.kind
    for (const slot of slots) {
      const h = hash(u.id, slot, now)
      this.bury(
        u,
        slot,
        hit?.from ?? [u.at[0] + u.facing[0], u.at[1] + u.facing[1]],
        now,
        hit?.arm ?? 'blade',
        h < 0.12 ? 0 : h < 0.5 ? 1 : h < 0.8 ? 2 : 3,
        h < 0.5 ? 1 : -1,
        by
      )
    }
    for (const d of this.doomed.get(u.id) ?? []) this.bury(u, d.slot, d.from, now, d.arm, 2, 1, d.by)
  }
}
const pairing = (a: number, b: number) => Math.min(a, b) * 977 + Math.max(a, b)
/** Bursts of blows with breathing space between: how far the pair stands apart for it. */
function breathing(pair: number, tick: number) {
  const b = Math.sin(tick * 0.045 + hash(pair, 2) * 6.28)
  return b < -0.55 ? (-0.55 - b) * 0.55 : 0
}
function memo<K>(m: Map<K, Blow[]>, k: K) {
  const v: Blow[] = []
  m.set(k, v)
  return v
}
function norm(v: Point): Point {
  const l = Math.hypot(v[0], v[1]) || 1
  return [v[0] / l, v[1] / l]
}
