import {
  type State,
  type Point,
  type Squad,
  between,
  clamp,
  dist,
  mix,
  homes,
  mirror,
  valour,
  engine,
} from '../../state'
import { project } from '../streets'
import { tau } from '../random'
import { wheelRadius } from '../caravan'
import { liveryOf, night } from '../liveries'
import * as W from '../weapons'
import { Group, personKey } from '../../folk/roster'
import { smooth } from '../random'
import { base, frame } from './parts'
import {
  CASTLE_GATE,
  type Hands,
  type V3,
  type Wield,
  axis,
  cadence,
  flight,
  gait,
  into,
  lerp3,
  spot,
  threatened,
} from './common'
import { Raids } from './raids'
import { CHARGE, Melee, hash, rank, type Death, type Man } from '../combat'
import { CUT } from '../humanPose'
import { Posture, posture, wound, aim, front, archer, drawn, nocked, saddle, brace, cheer, bang } from '../combatPose'
import { Gore } from '../combatGore'
import type { Body, Saddle } from './cast'

/** Bent by a rout, or flinching from blows. */
const stoop0 = (u: Squad, flinch: number) => (u.routed ? 0.34 : 0) - 0.14 * flinch
const held = new Posture()

/** Companies in the field: formation, drill, blows and missiles, the gun
 * crews, the pitch cauldrons and the camp of a feuding host. */
/** A fighting man as last drawn. */
type Stand = {
  at: Point
  yaw: number
  walk: number
  red: boolean
  frame: number
  marks: [number, number, number]
  ahead: number
}
export abstract class Troops extends Raids {
  /** Where a company stands. Companies resting on one spot stand side by
   * side in a ring around the first, not inside each other. */
  protected aside(u: Squad, s: State): Point {
    const resting = (q: Squad) => !q.path.length && !q.entrance && q.station === null && !q.garrison
    if (!resting(u)) return u.at
    let k = 0
    for (const q of s.squads) {
      if (q === u) break
      if (q.hp > 0 && q.side === u.side && resting(q) && dist(q.at, u.at) < 0.3) k++
    }
    if (!k) return u.at
    const ring = Math.ceil(k / 6),
      a = Math.atan2(...u.facing) + ((k - 1) % 6) * (Math.PI / 3) + ring * 0.5
    return [u.at[0] + Math.sin(a) * 1.5 * ring, u.at[1] + Math.cos(a) * 1.5 * ring]
  }
  /** Where a company is seen right now. */
  stand(u: Squad): Point {
    return this.poses.get(u.id)?.at ?? u.at
  }
  protected company(u: Squad, t: number, dt: number, s: State) {
    const pose = this.poses.get(u.id) ?? {
      at: u.at,
      yaw: Math.atan2(...u.facing),
      walk: 0,
      couch: 0,
      men: 0,
      routed: false,
    }
    const yaw = Math.atan2(...u.facing)
    const goal = this.aside(u, s)
    const d = dist(goal, pose.at)
    let walking = u.path.length > 0 && (!u.cooldown || d > 0.06)
    const previous = pose.at
    pose.at = between(pose.at, goal, u.entrance || d > 3 ? 1 : 1 - Math.exp(-dt * 13.4))
    pose.yaw += Math.atan2(Math.sin(yaw - pose.yaw), Math.cos(yaw - pose.yaw)) * (1 - Math.exp(-dt * 12.7))
    this.poses.set(u.id, pose)
    const since = u.last > 0 ? t * 10 - u.last : 999
    let strike = since < 6.7 ? Math.sin(clamp(since / 6.7) * Math.PI) : 0
    const size = u.kind === 'ram' ? Math.ceil(u.hp / 50) : Math.ceil(u.hp / 40)
    const lift = u.kind === 'ram'
    const gun = u.kind === 'gun'
    const mounted = u.kind === 'rider'
    // Thieves and fire-raisers come as companies of the enemy.
    const plot = s.realm?.plots?.current
    const rogue =
      plot && (plot.kind === 'thieves' || plot.kind === 'torches') && plot.men.includes(u.id) ? plot : undefined
    const l = rogue ? night : liveryOf(s, u)
    this.herald = l
    this.alert = this.chosen.includes(u.id) || !!u.target || since < 40 || threatened(s, u)
    const fight = !!u.target && !walking
    let laden = false
    if (rogue?.step === 'fleeing') for (const n of rogue.sack) laden ||= n > 0
    const fire = u.side === 0 && !fight && !rogue && !engine(u.kind) ? this.burnNear(u.at) : undefined
    pose.walk += dist(previous, pose.at)
    if (mounted) {
      // the blow just counted came at the end of a full charge
      if (pose.charged && u.last > (pose.impact ?? 0)) {
        pose.impact = u.last
        this.shatter(u, pose)
      }
      pose.charged = u.charge >= CHARGE
      // the lance comes down late, in the last strides before the foe
      const foe =
        u.target?.kind === 'squad' ? s.squads.find(q => q.id === (u.target as { id: number }).id) : undefined
      const close = foe && u.charge > 100 ? clamp((3 - dist(u.at, foe.at)) / 1.1) : 0
      const thrust = u.last > 0 && u.last !== pose.impact ? clamp(1 - (t * 10 - u.last - 2) / 6) : 0
      pose.couch += (Math.max(thrust, close) - pose.couch) * (1 - Math.exp(-dt * 9))
    }
    // A blow that lands on the company makes the men flinch.
    let flinch = 0
    for (const h of s.strikes) {
      if (h.hit.kind !== 'squad' || h.hit.id !== u.id) continue
      const age = t * 10 - h.at - flight(h.arm)
      if (age > 0 && age < 3) flinch = Math.max(flinch, Math.sin((age / 3) * Math.PI))
    }
    const recoil = gun
      ? since < 2
        ? (since / 2) * 0.34
        : since < 30
          ? 0.34
          : 0.34 * (1 - smooth(clamp((since - 30) / 14)))
      : 0
    const cos = Math.cos(pose.yaw),
      sin = Math.sin(pose.yaw)
    const place = (x: number, z: number): Point => [pose.at[0] + x * cos + z * sin, pose.at[1] + z * cos - x * sin]
    if (lift) {
      frame(pose.at[0], this.land.walk(...pose.at), pose.at[1], pose.yaw)
      this.kit.ram.emit(0, 0, strike * 0.263)
      for (const s of [-1, 1])
        for (const v of [-1, 1])
          this.kit.roller.emit(
            s * 0.505,
            0.24,
            0.594 * v + strike * 0.263,
            (pose.walk + strike * 0.263) / 0.24,
            s < 0 ? Math.PI : 0
          )
      this.shadow.emit(0, 0.061, 0, 0, 0, 0, 1.67, 1, 2.314)
    }
    if (gun) {
      const at = place(0, -recoil)
      const f = place(0, 0.6 - recoil),
        b = place(0, -0.6 - recoil)
      const pitch = clamp(Math.atan2(this.land.walk(...b) - this.land.walk(...f), 1.2), -0.3, 0.3)
      frame(at[0], this.land.walk(...at), at[1], pose.yaw, 1, pitch)
      this.dye('gun' + l, () => W.bombard(l), 4).emit()
      const roll = (pose.walk - recoil) / 0.13
      for (const x of [-1, 1]) for (const z of [-0.42, 0.42]) this.war.truck.emit(x * 0.29, 0.13, z, roll, 0, 0)
      this.shadow.emit(0, 0.04, 0, 0, 0, 0, 0.95, 1, 1.75)
    }
    const spot = (i: number): Point => place(...rank(u, i))
    // A gun crew has no fight of its own: the men lost fall where they stood.
    if (gun && pose.men > size)
      for (let i = size; i < pose.men && this.fallen.length < 24; i++)
        this.fallen.push({
          at: spot(i),
          yaw: pose.yaw,
          born: this.clock,
          u: { ...u, routed: false, last: 0 },
          l,
          n: u.id * 3 + i,
          from: place(0, 2),
          aim: 2,
          side: 0,
        })
    if (u.routed && !pose.routed && u.shield && !engine(u.kind))
      this.dropped.push({ at: place(0.3, -0.2), yaw: pose.yaw + 0.7, born: this.clock, l })
    pose.men = size
    pose.routed = u.routed
    // A company at its lessons spreads out round the drill ground.
    const b = u.lesson && !walking ? s.towns[u.side].buildings[u.lesson.site] : null
    const drill = b && b.kind === 'drill' && dist(b.at, u.at) < 4.6 ? u.lesson!.school : undefined
    // In the camp of a feud the men sit by the fires.
    const f = s.realm?.feuds.current
    const camp =
      f?.stage === 'gathered' && f.camp && f.attackers.includes(u.id) && !walking ? this.layout(f.camp, l) : null
    // how close the nearest foe stands, how close a charge has come
    if (s !== this.measured) {
      this.measured = s
      this.foeRange.clear()
    }
    let reach = this.foeRange.get(u.id)
    if (!reach) {
      reach = [99, 0]
      for (const q of s.squads)
        if (q.side !== u.side && q.hp > 0 && !engine(q.kind)) {
          const d = dist(q.at, u.at)
          reach[0] = Math.min(reach[0], d)
          if (q.kind === 'rider' && q.charge > 200) reach[1] = Math.max(reach[1], clamp((5.5 - d) / 2.5))
        }
      this.foeRange.set(u.id, reach)
    }
    ;[this.nearest, this.onrush] = reach
    const plan = this.melee.men.get(u.id)
    const fighting =
      !rogue && !drill && !camp && !fire && (u.kind === 'sword' || u.kind === 'spear' || u.kind === 'halberd')
    const slots = plan && !gun && !lift ? plan.map(m => m.slot) : Array.from({ length: size }, (_, i) => i)
    for (const [k, i] of slots.entries()) {
      if (fighting && plan) {
        this.fighter(u, plan[k], l, t, dt, s, walking, stoop0(u, flinch))
        continue
      }
      let p = spot(i),
        face = pose.yaw,
        pace = walking ? 1 : 0.013,
        blow = strike,
        role = i,
        beat = since
      this.who = personKey(Group.soldier, u.id, i)
      // the shots of a company go round its men, each on his own beat
      if (u.kind === 'bow' || u.kind === 'crossbow') beat = this.melee.cycle(u, i, t * 10, u.kind === 'bow' ? 17 : 0)
      if (rogue && !mounted) {
        const fleeing = rogue.step === 'fleeing'
        this.stoop = laden ? 0.2 : fleeing ? 0.1 : 0.38
        this.wield = this.prowl(rogue.kind === 'torches', laden, rogue.step === 'busy', u.id * 3 + i)
        this.draw(
          p,
          face,
          t,
          walking ? (fleeing ? 1.35 : 0.8) : 0.013,
          u.id * 3 + i,
          u,
          undefined,
          0,
          this.outfit('spear', night, rogue.seen),
          1,
          0,
          undefined,
          pose.walk
        )
        continue
      }
      if (mounted) {
        if (this.humans.active)
          this.roster.add(this.who, p[0], this.land.walk(p[0], p[1]), p[1], pose.yaw, 2.05, u.id * 3 + i)
        this.who = 0
        this.cavalier(u, plan?.[k], i, p, pose, t, dt, s, walking, l)
        continue
      }
      if (gun) {
        const crew = this.crew(i, since, fight, walking, recoil)
        p = place(crew.x, crew.z)
        face = pose.yaw + crew.turn
        pace = crew.pace
        role = crew.role
      } else if (drill && b) {
        const ring = b.bearing ?? 0
        if (drill === 'pace') {
          const a = ring + t * 0.42 + (i * tau) / 3
          p = [b.at[0] + Math.sin(a) * 1.35, b.at[1] + Math.cos(a) * 1.35]
          face = a + Math.PI / 2
          pace = 1.25
        } else {
          const a = ring + (i * tau) / 3 + 0.5
          p = [b.at[0] + Math.sin(a) * 1.05, b.at[1] + Math.cos(a) * 1.05]
          face = a + Math.PI
          const c = (t * 10 + i * 13) % 22
          blow = drill === 'blade' ? (c < 6.7 ? Math.sin((c / 6.7) * Math.PI) : 0) : 0.45 + 0.25 * Math.sin(t * 1.4)
          if (drill === 'wall') {
            const step = 0.12 * Math.sin(t * 1.4)
            p = [p[0] - Math.sin(a) * step, p[1] - Math.cos(a) * step]
          }
        }
        walking = drill === 'pace'
        if (drill === 'blade') beat = (t * 10 + i * 13) % 22
      } else if (camp && i > 0) {
        const fire = camp.fires[(u.id + i) % camp.fires.length]
        const a = Math.atan2(p[0] - fire[0], p[1] - fire[1])
        p = [fire[0] + Math.sin(a + i * 0.4) * 0.95, fire[1] + Math.cos(a + i * 0.4) * 0.95]
        face = a + i * 0.4 + Math.PI
        const y = this.land.walk(p[0], p[1])
        frame(p[0], y, p[1], face + Math.PI / 2)
        this.war.log.emit(0, 0, -0.05)
        this.seated = true
        this.mime = Math.sin(t * 0.37 + u.id + i * 2) > 0.3 ? 'talk' : undefined
        pace = 0
      }
      const stoop = stoop0(u, flinch)
      this.stoop = stoop
      if (fire && !walking) {
        // Close to a burning roof the men throw water instead.
        face = Math.atan2(fire.cx - p[0], fire.cz - p[1])
        this.wield = this.douse(fire, u.id * 3 + i)
      } else this.wield = this.arms(u, l, i, role, beat, fight || beat < 160, walking, stoop)
      this.melee.remember(u.id, i, p, face)
      this.draw(
        p,
        face,
        t,
        u.routed ? 1.35 : pace,
        u.id * 3 + i,
        u,
        undefined,
        blow,
        this.outfit(u.kind, l),
        1,
        0,
        undefined,
        gun ? undefined : pose.walk,
        !fire && !camp && !drill && !gun && !lift
      )
    }
  }
  /** Snow lying on the ground, 0 to 1, from the climate. */
  frost = 0
  protected readonly melee = new Melee()
  /** for the company being drawn: the nearest foe, a charge coming on (0 to 1) */
  private nearest = 99
  private onrush = 0
  /** both of these by company, worked out once for each state */
  private readonly foeRange = new Map<number, [number, number]>()
  private measured?: State
  protected readonly gore = new Gore(this.make, this.land, this.fumes)
  /** Each fighting man as last drawn, by company * 8 + slot: where he
   * stands, how far he has walked, whether his blade has drawn blood. */
  protected readonly fighters = new Map<number, Stand>()
  /** A man in the fight: his place by the choreography (combat.ts), his
   * pose by the moves of his weapon (combatPose.ts). */
  protected fighter(
    u: Squad,
    man: Man,
    l: number,
    t: number,
    dt: number,
    s: State,
    marching: boolean,
    stoop: number
  ) {
    const key = u.id * 8 + man.slot
    const pose = this.poses.get(u.id)!
    const c = Math.cos(pose.yaw),
      sn = Math.sin(pose.yaw)
    const [rx, rz] = rank(u, man.slot)
    const home: Point = [pose.at[0] + rx * c + rz * sn, pose.at[1] + rz * c - rx * sn]
    const goal = man.engaged ? man.at : home
    let m = this.fighters.get(key)
    if (!m || m.frame < this.frameNo - 30) {
      m = {
        at: [...goal],
        yaw: man.engaged ? man.yaw : pose.yaw,
        walk: pose.walk,
        red: false,
        frame: 0,
        marks: [-1, -1, -1],
        ahead: 0,
      }
      this.fighters.set(key, m)
    }
    m.frame = this.frameNo
    const before = m.at
    const far = dist(goal, m.at)
    m.at = far > 2.5 || (marching && !man.engaged) ? [...goal] : between(m.at, goal, 1 - Math.exp(-dt * 4.5))
    if (marching && !man.engaged) m.walk = pose.walk
    else m.walk += dist(before, m.at)
    const want = man.engaged ? man.yaw : pose.yaw
    m.yaw += Math.atan2(Math.sin(want - m.yaw), Math.cos(want - m.yaw)) * (1 - Math.exp(-dt * 7))
    const speed = dt > 0 ? dist(before, m.at) / dt : 0
    const stepping = marching && !man.engaged ? 1 : clamp((speed - 0.1) / 0.45)
    const n = u.id * 3 + man.slot
    this.who = personKey(Group.soldier, u.id, man.slot)
    this.herald = l
    const armed = man.engaged || (this.alert && !marching)
    if (!armed) {
      // at ease or on the march: the weapons carried as always
      this.stoop = stoop
      this.wield = this.arms(u, l, man.slot, man.slot, 999, false, marching, stoop)
      this.body = { twist: 0, hips: 0, bank: 0, blood: man.blood, roll: 0 }
      this.melee.remember(u.id, man.slot, m.at, m.yaw)
      this.draw(
        m.at,
        m.yaw,
        t,
        u.routed ? 1.35 : marching ? 1 : 0.013,
        n,
        u,
        undefined,
        0,
        this.outfit(u.kind, l),
        1,
        0,
        undefined,
        m.walk,
        true
      )
      return
    }
    const shield = u.shield && !u.routed
    // far off, between fresh poses, the last one is played again
    const ground = this.land.walk(m.at[0], m.at[1])
    if (
      this.replays(
        this.who,
        (this.eye.x - m.at[0]) ** 2 + (this.eye.z - m.at[1]) ** 2 + (this.eye.y - ground - 0.53) ** 2
      )
    ) {
      const p: Point = [m.at[0] + Math.sin(m.yaw) * m.ahead, m.at[1] + Math.cos(m.yaw) * m.ahead]
      this.melee.remember(u.id, man.slot, p, m.yaw)
      this.draw(p, m.yaw, t, 0, n, u, undefined, 0, this.outfit(u.kind, l), 1, 0, undefined, m.walk, true)
      this.traces(u, man, m, p, ground)
      return
    }
    posture(held, u.kind, shield, man.main, Math.sin(t * 2.9 + n * 1.72), key)
    // a formed wall of shafts kneels to a charge coming at it
    if ((u.kind === 'spear' || u.kind === 'halberd') && u.formation === 'shield')
      brace(held, shield, smooth(this.onrush))
    if (man.hurt) wound(held, man.hurt)
    const since = u.last > 0 ? t * 10 - u.last : 999
    if (!man.engaged && !u.routed) {
      // the foe beaten: a cheer; the foe coming on: shields beaten in time
      if (!u.target && since > 5 && since < 90)
        cheer(held, t, n, smooth(clamp((since - 5) / 4)) * (1 - smooth(clamp((since - 70) / 20))))
      else if (u.kind === 'sword' && shield) {
        const near = this.nearest
        bang(held, t + (n % 3) * 0.04, clamp((8 - near) / 2) * clamp((near - 2.6) / 0.8))
      }
    }
    const sc = 1.071 + 0.021 * (n % 3)
    const ahead = (m.ahead = held.ahead * sc)
    const p: Point = [m.at[0] + Math.sin(m.yaw) * ahead, m.at[1] + Math.cos(m.yaw) * ahead]
    this.crouch = held.drop
    this.stoop = held.lean + stoop
    this.gaze = -held.nod
    const body: Body = {
      feet:
        stepping > 0.3
          ? undefined
          : [
              [0.085, held.liftBack, held.back - held.ahead],
              [-0.075, held.liftFront, held.front - held.ahead],
            ],
      twist: held.twist,
      hips: held.hips,
      bank: held.bank,
      blood: man.blood,
      roll: 0,
    }
    this.body = body
    this.wield = this.wieldFight(u, l, shield, m.red && this.blood)
    this.melee.remember(u.id, man.slot, p, m.yaw)
    this.draw(
      p,
      m.yaw,
      t,
      stepping > 0.3 ? stepping : 0,
      n,
      u,
      undefined,
      0,
      this.outfit(u.kind, l),
      1,
      0,
      undefined,
      m.walk,
      true
    )
    this.traces(u, man, m, p, this.land.walk(p[0], p[1]))
    void s
  }
  /** What a fighter's beats leave: blood the way the counted blow went,
   * a red blade, sparks from a parry. Once each. */
  private traces(u: Squad, man: Man, m: Stand, p: Point, y: number) {
    const sc = 1.071 + 0.021 * ((u.id * 3 + man.slot) % 3)
    const hurt = man.hurt
    // the beats that have left their mark already: wound, blade, clash
    const marks = m.marks
    if (hurt && hurt.at >= 0 && hurt.at < 3 && marks[0] !== hurt.seed) {
      marks[0] = hurt.seed
      const away = m.yaw + Math.PI + 0.6 * hurt.side
      const h = hurt.aim === 0 ? 0.84 : hurt.aim === 3 ? 0.3 : hurt.aim === 1 ? 0.62 : 0.55
      this.gore.spray(
        this.clock,
        p[0] + Math.sin(m.yaw) * 0.06,
        y + h * sc,
        p[1] + Math.cos(m.yaw) * 0.06,
        Math.sin(away),
        Math.cos(away),
        1
      )
    }
    const main = man.main
    if (main.act === 'strike' && main.at >= 0 && marks[1] !== main.seed) {
      marks[1] = main.seed
      m.red = true
    }
    if (main.act === 'parry' && main.at >= 0 && main.at < 2 && man.foe && marks[2] !== main.seed) {
      marks[2] = main.seed
      const q = between(p, man.foe, 0.45)
      this.gore.clash(this.clock, q[0], y + 0.66 * sc, q[1])
    }
  }
  /** Sword, halberd or spear, shield or buckler, as the fight holds them. */
  protected wieldFight(u: Squad, l: number, shield: boolean, red: boolean): Wield {
    return () => {
      const h = held.hand,
        ax = held.axis
      const [ex, ey, ez] = aim(ax, held.roll)
      let off: V3 | null = held.off
      if (u.kind === 'sword') (red ? this.war.gory : this.war.sword).emit(h[0], h[1], h[2], ex, ey, ez)
      else {
        // the hand holds the haft some way up from the grip of the model
        const g = u.kind === 'halberd' ? -0.2 : -0.12
        const part = u.kind === 'halberd' ? this.dye('halberd' + l, () => W.halberd(l), 24) : this.pikeOf(l)
        part.emit(h[0] + ax[0] * g, h[1] + ax[1] * g, h[2] + ax[2] * g, ex, ey, ez)
        if (u.kind === 'halberd' || !shield) {
          const o = off[0]
          off = [h[0] + ax[0] * o, h[1] + ax[1] * o, h[2] + ax[2] * o]
        }
      }
      if (shield && u.kind !== 'halberd') {
        const f = held.face
        const [a, b, c] = front(f)
        this.shieldOf(l).emit(off[0] + f[0] * 0.035, off[1] + f[1] * 0.035, off[2] + f[2] * 0.035, a, b, c)
      } else if (u.kind === 'sword') {
        const f = held.face
        const [a, b, c] = front(f)
        this.war.buckler.emit(off[0] + f[0] * 0.02, off[1], off[2] + f[2] * 0.02, a, b, c)
      }
      return [h, off]
    }
  }
  /** The lances of a company splinter on the foe it charged. */
  protected shatter(u: Squad, pose: NonNullable<ReturnType<Troops['poses']['get']>>) {
    const c = Math.sin(pose.yaw),
      d = Math.cos(pose.yaw)
    for (const m of this.melee.men.get(u.id) ?? []) {
      const [x, z] = rank(u, m.slot)
      const at: Point = [pose.at[0] + x * d + z * c, pose.at[1] + z * d - x * c]
      const y = this.land.walk(at[0], at[1]) + 0.98
      this.gore.shatter(this.clock, at[0] + c * 1.35 + d * 0.3, y, at[1] + d * 1.35 - c * 0.3, c, d)
    }
    this.shake(pose.at[0], pose.at[1], 0.3)
  }
  /** A rider: at the trot, then the gallop with the lance lowered late, the
   * jolt of the impact, the lance broken, then the sword to either side
   * from a horse that turns and steps; up on its hind legs when the pikes
   * of a formed wall meet it. */
  protected cavalier(
    u: Squad,
    man: Man | undefined,
    i: number,
    spot: Point,
    pose: NonNullable<ReturnType<Troops['poses']['get']>>,
    t: number,
    dt: number,
    s: State,
    walking: boolean,
    l: number
  ) {
    const now = t * 10
    const since = pose.impact ? now - pose.impact : 999
    const charging = u.charge > 250
    // in the press once the charge is spent, by the pairs of the fight
    const press = !!man?.engaged && !charging && (since < 300 || !walking)
    const key = u.id * 8 + i
    let m = this.fighters.get(key)
    const goal = press && man ? man.at : spot
    if (!m || m.frame < this.frameNo - 30) {
      m = { at: [...goal], yaw: pose.yaw, walk: pose.walk, red: false, frame: 0, marks: [-1, -1, -1], ahead: 0 }
      this.fighters.set(key, m)
    }
    m.frame = this.frameNo
    const before = m.at
    m.at = !press || dist(goal, m.at) > 3 ? [...goal] : between(m.at, goal, 1 - Math.exp(-dt * 2.5))
    // the foe on the sword side, the horse turning to keep him there
    const want = press && man ? man.yaw - 0.7 : pose.yaw
    m.yaw += Math.atan2(Math.sin(want - m.yaw), Math.cos(want - m.yaw)) * (1 - Math.exp(-dt * (press ? 3 : 12)))
    const moved = dist(before, m.at)
    m.walk = press ? m.walk + moved : pose.walk
    const stride = press ? clamp(moved / Math.max(dt, 1e-3) / 0.5) : walking ? 1 : 0
    // a formed wall of pikes or halberds struck back: the horses rear
    let rear = 0
    for (const h of s.strikes)
      if (h.hit.kind === 'squad' && h.hit.id === u.id && hash(h.at, u.id, i) < 0.75) {
        const by = s.squads.find(q => q.id === h.by)
        if (by && (by.kind === 'spear' || by.kind === 'halberd') && by.formation === 'shield') {
          const a = now - h.at
          if (a > 0 && a < 16) rear = Math.max(rear, Math.sin((a / 16) * Math.PI))
        }
      }
    // now and then a horse in the press throws its head and rises a little
    const fret = press ? Math.max(0, Math.sin(now * 0.07 + key * 2.1) - 0.93) * 6 : 0
    rear = Math.max(rear, fret * 0.4)
    const jolt = since >= 0 && since < 7 ? Math.sin((since / 7) * Math.PI) : 0
    const act: Saddle = {
      lance: since < 8 ? 0.25 : press || since < 300 ? 0 : 1,
      jolt,
      rear: smooth(rear),
      gallop: u.formation === 'wedge' || charging,
    }
    if (act.lance === 0 && man) {
      saddle(held, man.main)
      act.hand = held.hand
      act.axis = held.axis
      act.roll = held.roll
    }
    this.rider(u, m.at, m.yaw, t, i, m.walk, stride, act.lance === 1 ? pose.couch : 0.3, l, act)
    this.melee.remember(u.id, i, m.at, m.yaw)
  }
  /** The fallen, from the blow to lying still: knocked back, the knees
   * give, down backwards, sideways or on the face, and a pool spreads.
   * Some of the wounded drag themselves away or sit up holding the wound. */
  protected bodies(state: State, t: number) {
    for (const d of this.melee.deaths.splice(0)) {
      if (this.fallen.length >= 32) this.fallen.shift()
      const l = liveryOf(state, d.u)
      if (d.u.kind === 'rider') {
        this.unhorse(d, l)
        continue
      }
      this.fallen.push({
        at: d.at,
        yaw: d.yaw,
        born: this.clock,
        u: { ...d.u, routed: false, last: 0 },
        l,
        n: d.u.id * 3 + d.slot,
        from: d.from,
        aim: d.aim,
        side: d.side,
        arm: d.arm,
        by: d.by,
        cut: d.cut,
      })
      const away = Math.atan2(d.at[0] - d.from[0], d.at[1] - d.from[1])
      const y = this.land.walk(d.at[0], d.at[1])
      // what the blow took off flies on with it
      if (d.cut && this.blood) {
        const head = d.cut === CUT.head,
          x = head ? 0 : d.cut & (CUT.hand | CUT.arm) ? 0.2 : -0.2
        const p = project(d.at, d.yaw, x, 0.12)
        this.gore.sever(
          this.clock,
          head ? 2 : d.cut & (CUT.arm | CUT.offArm) ? 1 : 0,
          p[0],
          y + (head ? 0.82 : 0.55),
          p[1],
          Math.sin(away),
          Math.cos(away)
        )
      }
      this.gore.spray(
        this.clock,
        d.at[0],
        y + (d.aim === 0 ? 0.85 : 0.58),
        d.at[1],
        Math.sin(away),
        Math.cos(away),
        d.arm === 'ball' ? 2 : 1.3
      )
      if (d.u.shield && hash(d.u.id, d.slot) < 0.6)
        this.dropped.push({
          at: project(d.at, away, 0.35 * Math.sign(hash(d.slot, d.u.id) - 0.5), 0.25),
          yaw: away + 1.2,
          born: this.clock,
          l,
        })
    }
    this.fallen = this.fallen.filter(f => this.clock - f.born < 75)
    if (this.lying.size > this.fallen.length * 2 + 8) this.lying.clear()
    for (const f of this.fallen) this.corpse(f, t)
    // ravens only come to the long dead
    const old = this.fallen.filter(f => this.clock - f.born > 25)
    if (old.length)
      this.gore.ravens(
        this.clock,
        old.map(f => ({
          x: f.at[0],
          z: f.at[1],
          still: this.clock - f.born,
          near: state.squads.some(q => q.hp > 0 && (dist(q.at, f.at) < 1.3 || (!!q.target && dist(q.at, f.at) < 3))),
          n: f.n,
        }))
      )
    this.horses = this.horses.filter(f => this.clock - f.born < 75)
    for (const f of this.horses) this.steed(f, t)
  }
  /** Horses whose riders are down: fallen on their side, or loose. */
  protected horses: {
    at: Point
    yaw: number
    born: number
    l: number
    n: number
    side: number
    loose: boolean
    pooled?: boolean
  }[] = []
  /** A rider killed: most often the horse goes down with him and buries
   * him, else he is pulled or thrown from the saddle (always by a halberd's
   * hook) and the horse bolts. */
  protected unhorse(d: Death, l: number) {
    const n = d.u.id * 3 + d.slot,
      h = hash(n, d.when, 4)
    const loose = d.by === 'halberd' || h < 0.4
    const side = hash(n, 7) < 0.5 ? -1 : 1
    if (this.horses.length >= 16) this.horses.shift()
    this.horses.push({ at: d.at, yaw: d.yaw, born: this.clock, l, n, side, loose })
    const away = Math.atan2(d.at[0] - d.from[0], d.at[1] - d.from[1])
    const at = loose ? project(d.at, d.yaw, 0.35 * side, -0.1) : project(d.at, d.yaw, 0.42 * side, -0.15)
    this.fallen.push({
      at,
      yaw: loose ? away + Math.PI : d.yaw,
      // pinned, he is down as the horse lands; pulled off, he drops from the saddle
      born: this.clock - (loose ? 0.25 : 1.1),
      u: { ...d.u, routed: false, last: 0 },
      l,
      n,
      from: loose ? d.from : project(d.at, d.yaw, -side, 0),
      aim: loose ? 1 : 3,
      side: d.side,
      arm: d.arm,
      by: d.by,
      cut: d.cut,
    })
    const y = this.land.walk(d.at[0], d.at[1])
    this.gore.spray(this.clock, d.at[0], y + 1.1, d.at[1], Math.sin(away), Math.cos(away), 1.5)
  }
  /** The horse of a fallen rider: down on its side, legs thrashing, then
   * still; or bolting away riderless and standing off. */
  protected steed(f: Troops['horses'][number], t: number) {
    const h = this.mounts[f.l]
    if (!h) return
    const age = this.clock - f.born
    if (f.loose) {
      // away at the canter, slowing to a stand
      const run = Math.max(0, Math.min(age, 5) - 1) * 1.4 - Math.max(0, Math.min(age, 5) - 3.5) ** 2 * 0.45
      // wheels round away from the fight and bolts
      const heading = f.yaw + f.side * 2.6 * smooth(clamp(age / 1.4))
      const at = project(f.at, heading, 0, run)
      const y = this.land.walk(at[0], at[1])
      frame(at[0], y + 0.017, at[1], heading)
      const stride = age < 5 ? 1 : 0
      gait(h, this.land, t, (age < 1 ? age * 0.6 : run) * cadence.canter + f.n, stride, age < 3.5 ? 'canter' : 'trot')
      this.shadow.emit(0, 0.025, 0, 0, 0, 0, 1.08, 1, 1.98)
      return
    }
    // stumbles nose first, goes over on its side, the legs thrash a while
    const over = smooth(clamp((age - 0.25) / 0.7))
    const nose = Math.sin(clamp(age / 0.8) * Math.PI) * 0.3
    const at = project(f.at, f.yaw, 0, 0.45 * smooth(clamp(age / 0.6)))
    const y = this.land.walk(at[0], at[1])
    const thrash = age < 6 ? (1 - age / 6) * 0.8 : 0
    frame(at[0], y + 0.017 + 0.2 * over, at[1], f.yaw, 1, nose * (1 - over), -f.side * 1.42 * over)
    gait(h, this.land, t, age * 7 + f.n, thrash, 'trot')
    if (age > 1.5 && !f.pooled) {
      f.pooled = true
      this.gore.pool(
        this.clock,
        at[0] - Math.cos(f.yaw) * 0.3 * f.side,
        at[1] + Math.sin(f.yaw) * 0.3 * f.side,
        0.3,
        12
      )
    }
  }
  protected corpse(f: Troops['fallen'][number], t: number) {
    const h = hash(f.n, f.u.id, 3),
      h2 = hash(f.n, f.u.id, 9)
    const cut = this.blood ? (f.cut ?? 0) : 0
    let bearing = Math.atan2(f.from[0] - f.at[0], f.from[1] - f.at[1]) - f.yaw
    bearing = Math.atan2(Math.sin(bearing), Math.cos(bearing))
    const away = f.yaw + bearing + Math.PI
    // Dying takes time: a man cut through the body or robbed of his hand
    // sinks to his knees and holds the wound before he goes over.
    const kneel = cut === CUT.head ? 0 : cut ? 2.2 + 1.5 * h2 : f.aim === 2 && h2 < 0.3 ? 2.5 + 8 * h2 : 0
    const since = this.clock - f.born
    if (kneel && since < kneel + 0.35) {
      const k = smooth(clamp((since - 0.15) / 0.5))
      const sway = 0.03 * Math.sin(since * 2.3 + h * 6)
      const at: Point = [
        f.at[0] + Math.sin(away) * 0.1 * smooth(clamp(since / 0.3)),
        f.at[1] + Math.cos(away) * 0.1 * smooth(clamp(since / 0.3)),
      ]
      // the knees give, the free hand presses the wound or the stump
      const stump = cut & (CUT.hand | CUT.arm) ? 1 : cut & (CUT.offHand | CUT.offArm) ? -1 : 0
      const wound: V3 = stump ? [stump * 0.16, 0.52, 0.16] : [0.03, 0.47 + 0.05 * h, 0.13]
      this.crouch = 0.36 * k
      this.stoop = 0.28 * k + sway
      this.gaze = -0.25 * k
      this.herald = f.l
      this.body = {
        feet: [
          [0.1, 0, mix(0.04, -0.2, k)],
          [-0.09, 0, mix(-0.04, 0.1, k)],
        ],
        twist: 0.2 * stump,
        hips: 0,
        bank: 0.1 * stump + sway,
        blood: 0.5 + 0.4 * k,
        roll: 0,
        cut,
      }
      this.wield = () =>
        stump > 0
          ? [
              [0.2, 0.46, 0.12],
              [wound[0] - 0.26, wound[1] + 0.02, wound[2]],
            ]
          : stump < 0
            ? [
                [wound[0] + 0.26, wound[1] + 0.02, wound[2]],
                [-0.2, 0.46, 0.12],
              ]
            : [
                [0.07, wound[1], wound[2]],
                [-0.06, wound[1] + 0.03, wound[2] + 0.01],
              ]
      this.stir(f, since > 0.8)
      this.draw(at, f.yaw, t, 0, f.n, f.u, undefined, 0, this.outfit(f.u.kind, f.l), 1, 0, undefined, undefined, true)
      this.stumps(f, cut, since, away)
      if (this.every(1.5, f.n)) this.gore.pool(this.clock, at[0], at[1], 0.05, 0.6)
      return
    }
    const age = since - (kneel ? kneel + 0.35 : 0)
    // ridden down: thrown back off his feet by the horse
    const ridden = f.by === 'rider' && f.u.kind !== 'rider' && !kneel
    const forward =
      !ridden && (kneel ? h2 < 0.2 || !cut : f.aim === 3 || (f.aim === 2 && h < 0.4) || Math.abs(bearing) > 2.3)
    const sideways = !forward && !ridden && Math.abs(bearing) > 0.8
    // stagger back from the blow, then the knees give and he goes down;
    // without his head he drops where he stood
    const stagger = kneel || cut === CUT.head ? 1 : smooth(clamp(age / (ridden ? 0.5 : 0.3)))
    const drop = clamp((age - (cut === CUT.head ? 0.1 : forward ? 0.45 : 0.2)) / 0.55)
    const down = drop * drop
    const settle = age > 1 && age < 1.3 ? 0.05 * Math.sin(((age - 1) / 0.3) * Math.PI) : 0
    let at: Point = [
      f.at[0] + Math.sin(away) * (kneel ? 0.1 : (ridden ? 0.7 : 0.14) * stagger),
      f.at[1] + Math.cos(away) * (kneel ? 0.1 : (ridden ? 0.7 : 0.14) * stagger),
    ]
    let fall = (forward ? -1.5 : sideways ? 0.3 : 1.47) * down - settle * Math.sign(forward ? -1 : 1)
    let roll = sideways ? Math.sign(bearing) * 1.47 * down : 0
    let crouch = kneel
      ? 0.36 * (1 - down)
      : forward
        ? 0.3 * smooth(clamp(age / 0.45)) * (1 - down * 0.6)
        : 0.14 * smooth(clamp((age - 0.1) / 0.4))
    let hands: [V3, V3] = forward
      ? [
          [0.2, 0.55 + 0.2 * down, 0.3],
          [-0.2, 0.5 + 0.25 * down, 0.28],
        ]
      : [
          [0.3, 0.62 + 0.14 * h, -0.05 + 0.15 * down],
          [-0.27, 0.52 + 0.2 * down, 0.12],
        ]
    let feet: [V3, V3] = [
      [0.1 + 0.05 * h, 0, forward ? -0.1 : 0.06],
      [-0.09, 0, forward ? 0.05 : -0.14 * h],
    ]
    // The wounded: on the face, one drags himself back towards his own
    // lines, one hand reaching ahead; on the back, another sits up and
    // holds his wound.
    const crawl = forward && h > 0.55 && cut !== CUT.head && age > 2.4
    const sit = !forward && !sideways && h > 0.62 && cut !== CUT.head && age > 2.6
    if (crawl) {
      const k = Math.min(age - 2.4, 22)
      const pace = 0.045 * k - 0.004 * Math.sin(k * 2.2)
      at = [at[0] + Math.sin(away) * pace, at[1] + Math.cos(away) * pace]
      const arm = Math.sin(k * 2.2)
      hands = [
        [0.17, 0.85 + 0.08 * arm, 0.12],
        [-0.17, 0.85 - 0.08 * arm, 0.12],
      ]
      if (k >= 22) hands[h2 < 0.5 ? 0 : 1] = [h2 < 0.5 ? 0.12 : -0.12, 0.98, 0.1]
      if (age < 24 && this.every(0.6, f.n))
        this.gore.pool(this.clock, at[0] + Math.sin(f.yaw) * -0.15, at[1] + Math.cos(f.yaw) * -0.15, 0.05, 0.5)
    } else if (sit) {
      const k = smooth(clamp((age - 2.6) / 1.4))
      fall = mix(1.47, 0.42, k)
      crouch = mix(crouch, 0.42, k)
      feet = [
        [0.11, 0, mix(0.06, 0.32, k)],
        [-0.1, 0, mix(-0.1, 0.2, k)],
      ]
      hands = [
        [0.13, mix(0.62, 0.3, k), mix(0.1, 0.32, k)],
        [-0.22, mix(0.52, 0.08, k), mix(0.12, -0.18, k)],
      ]
    }
    if (age > 1.4 && !f.pooled) {
      f.pooled = true
      const lie = f.yaw + (forward ? 0 : Math.PI)
      this.gore.pool(
        this.clock,
        at[0] + Math.sin(lie) * 0.4 + Math.cos(f.yaw) * roll * 0.25,
        at[1] + Math.cos(lie) * 0.4,
        (0.17 + 0.12 * h) * (cut ? 1.5 : 1),
        9
      )
    }
    this.fall = fall
    this.crouch = crouch
    this.herald = f.l
    this.stir(f, age > 1.9, !cut && age > (crawl ? 24.5 : sit ? 4.1 : 1.9))
    this.body = { feet, twist: 0.3 * (h - 0.5), hips: 0, bank: 0, blood: 0.6 + 0.4 * h, roll, cut }
    this.wield = () => {
      if (f.u.kind === 'sword' && h < 0.7 && !(cut & (CUT.hand | CUT.arm)) && this.blood)
        this.war.gory.emit(hands[0][0], hands[0][1], hands[0][2], -1.3, 0.4, 0.3)
      this.stuck(f, h)
      return hands
    }
    this.draw(at, f.yaw, t, 0, f.n, f.u, undefined, 0, this.outfit(f.u.kind, f.l), 1, 0, undefined, undefined, true)
    this.stumps(f, cut, since, away)
  }
  /** How often a fallen man is posed afresh. Falling, every frame, far off
   * as often as other soldiers there; once down he stirs slowly and is
   * posed ten times a second, far off six; lying still, his last pose is
   * played again. */
  protected stir(f: Troops['fallen'][number], down: boolean, still = false) {
    const far =
      (this.eye.x - f.at[0]) ** 2 +
        (this.eye.z - f.at[1]) ** 2 +
        (this.eye.y - this.land.walk(f.at[0], f.at[1])) ** 2 >=
      this.sparse * 1.2
    if (!down && !far) return
    this.still = f.n * 64 + (Math.round(f.born * 10) % 64)
    this.lull = still ? 0 : !down ? 20 : far ? 6 : 10
  }
  /** What stays in a body: arrows, a bolt in the neck, the broken shaft of
   * a spear or a lance. In the frame of the leaning body. */
  protected stuck(f: Troops['fallen'][number], h: number) {
    const n = f.arm === 'arrow' ? 1 + Math.floor(h * 3) : f.arm === 'bolt' ? 1 : 0
    for (let i = 0; i < n; i++) {
      const a = hash(f.n, i, 5)
      const y = f.aim === 0 && i === 0 ? 0.78 : 0.5 + 0.18 * a
      // the head in the body, the fletchings out in front
      this.war.shaft.emit(
        -0.08 + 0.16 * hash(f.n, i, 6),
        y,
        0.07 + 0.1,
        Math.PI - 0.2 + 0.4 * a,
        Math.PI + 0.3 * (a - 0.5),
        0
      )
    }
    if (f.arm === 'blade' && (f.by === 'spear' || f.by === 'rider') && hash(f.n, f.u.id, 9) < 0.5) {
      const lance = f.by === 'rider'
      this.gore.stake.emit(
        0.02,
        0.56 + 0.06 * h,
        0.06,
        -0.3 + 0.5 * h,
        0.2 * (h - 0.5),
        0,
        lance ? 1.8 : 1,
        lance ? 1.8 : 1,
        lance ? 1.6 : 1
      )
    }
  }
  /** The raw ends where a hand, an arm or the head was cut off. */
  protected stumps(f: Troops['fallen'][number], cut: number, age: number, away: number) {
    if (!cut) return
    // between fresh poses the stumps stay where they were last
    if (this.humans.stumps.length) f.ends = [...this.humans.stumps]
    for (const v of f.ends ?? []) this.gore.stump(this.clock, age, v.x, v.y, v.z, Math.sin(away), Math.cos(away))
  }
  /** Where each of the three gunners stands and what he does, from the
   * moment of the shot: swab and ram, load the ball, lay the match. */
  protected crew(i: number, since: number, fight: boolean, walking: boolean, recoil: number) {
    if (walking || (!fight && since > 120))
      return walking
        ? { x: [0.22, -0.22, 0.6][i], z: i < 2 ? -1.16 : -0.3, turn: 0, pace: 1, role: i < 2 ? 3 : i }
        : { x: [0.58, -0.6, -0.45][i], z: [-0.45, 0.25, -0.8][i] - recoil, turn: 0, pace: 0.013, role: i }
    const into = (a: number, b: number, w = 5) =>
      smooth(clamp((since - a) / w)) * (1 - smooth(clamp((since - b) / w)))
    if (i === 0) return { x: 0.58, z: -0.45 - recoil, turn: 0, pace: 0.013, role: 0 }
    if (i === 1) {
      const k = into(14, 60)
      return {
        x: mix(-0.6, -0.04, k),
        z: mix(0.25 - recoil, 1.48 - recoil, k),
        turn: k > 0.5 ? Math.PI : 0,
        pace: k > 0.02 && k < 0.98 ? 1 : 0.013,
        role: 1,
      }
    }
    const k = into(38, 58)
    return {
      x: mix(-0.45, -0.38, k),
      z: mix(-0.8 - recoil, 0.95 - recoil, k),
      turn: k > 0.5 ? Math.PI - 0.6 : 0,
      pace: k > 0.02 && k < 0.98 ? 1 : 0.013,
      role: 2,
    }
  }
  /** What a man of the company holds, and where his hands go. Runs inside
   * `draw`, in the frame of the leaning body. */
  protected arms(
    u: Squad,
    l: number,
    i: number,
    role: number,
    since: number,
    fight: boolean,
    walking: boolean,
    stoop: number
  ): Wield {
    const marks = i === 0 ? valour(u) : 0
    const school = i === 0 ? u.school : undefined
    if (school === 'pace') this.crest = this.war.pace
    const lord = l > 1 && i === 0
    const extras = (far: boolean) => {
      if (lord) this.dye('flag' + l, () => W.flag(l), 12).emit(0.07, 0.3, -0.13, -0.1, 0, -0.08)
      if (far) return
      if (marks && !lord)
        this.dye('pennant' + l + marks, () => W.pennants(l, marks), 8).emit(-0.075, 0.36, -0.13, -0.12, 0, 0.1)
      if (school === 'blade') this.war.blade.emit()
      else if (school === 'wall') this.war.wall.emit()
    }
    const kind = u.kind
    if (kind === 'sword')
      return (strike, breathing, advance, _, __, far) => {
        extras(far)
        return this.fence(l, u.shield && !u.routed, since, fight, strike, breathing, advance)
      }
    if (kind === 'halberd')
      return (_, breathing, advance, __, ___, far) => {
        extras(far)
        return this.poleaxe(l, since, fight, breathing, advance)
      }
    if (kind === 'crossbow') {
      const lower = smooth(clamp((since - 4) / 6)),
        rise = smooth(clamp((since - 12) / 16))
      const bend = walking || since < 4 ? 0 : since < 12 ? lower : since < 30 ? 1 - rise : 0
      this.crouch = 0.14 * bend
      this.stoop = stoop + 0.6 * bend
      return (_, breathing, advance, lean, drop, far) => {
        extras(far)
        if (!u.routed) this.dye('pavise' + l, () => W.pavise(l), 16).emit(0, 0.27, -0.13, -0.06, Math.PI, 0)
        return this.loose(since, fight, walking, breathing, advance, lean, drop, u.last > 0, far)
      }
    }
    if (kind === 'bow') {
      const t = walking || (!fight && since > 7) || u.routed ? 99 : since
      archer(held, t)
      this.body = { twist: held.twist, hips: held.hips, bank: held.bank, blood: this.melee.blood(u, i), roll: 0 }
      this.crouch = held.drop
      return (_, __, ___, ____, _____, far) => {
        extras(far)
        return this.bowman(l, t, far)
      }
    }
    if (kind === 'gun') {
      if (role === 3) this.stoop = stoop + 0.26
      return (_, breathing) => this.gunner(role, since, fight, breathing)
    }
    return (_, __, ___, ____, _____, far) => {
      extras(far)
      return undefined
    }
  }
  /** The bow, its string drawn to the hand, the arrow on it. */
  protected bowman(l: number, t: number, far: boolean): Hands {
    const bow = held.off,
      [a, b, c] = aim(held.axis, 0)
    this.war.stave.emit(bow[0], bow[1], bow[2], a, b, c)
    const at = (p: V3): V3 => {
      const v = axis(a, b, c, p[0], p[1], p[2])
      return [bow[0] + v.x, bow[1] + v.y, bow[2] + v.z]
    }
    const [t1, t2] = W.bowTips.map(at)
    const rest = at([0, 0, -0.165])
    const k = drawn(t)
    const hand = held.hand
    const nock = lerp3(rest, hand, k)
    if (!far)
      for (const [from, to] of [
        [t1, nock],
        [nock, t2],
      ])
        this.war.cord.joint(from[0], from[1], from[2], to[0], to[1], to[2], 1)
    if (nocked(t)) {
      const tip = k > 0.05 ? bow : at([0, 0, 0.3])
      const from = k > 0.05 ? nock : hand
      const d: V3 = [tip[0] - from[0], tip[1] - from[1], tip[2] - from[2]]
      const n = Math.hypot(d[0], d[1], d[2]) || 1
      const [x, y, z] = front([d[0] / n, d[1] / n, d[2] / n])
      this.war.shaft.emit(from[0] + (d[0] / n) * 0.2, from[1] + (d[1] / n) * 0.2, from[2] + (d[2] / n) * 0.2, x, y, z)
    }
    void l
    return [hand, bow]
  }
  protected fence(
    l: number,
    shield: boolean,
    since: number,
    fight: boolean,
    strike: number,
    breathing: number,
    advance: number
  ): Hands {
    let h: V3, rx: number, rz: number
    if (since < 6.7) {
      // Up over the right shoulder, a cut down and across, back to guard.
      const c = since / 6.7
      const up = smooth(clamp(c / 0.35)),
        cut = smooth(clamp((c - 0.35) / 0.25)),
        back = smooth(clamp((c - 0.6) / 0.4))
      h = lerp3(
        lerp3(lerp3([0.15, 0.5, 0.22], [0.17, 0.74, 0.04], up), [0.07, 0.52, 0.25], cut),
        [0.15, 0.5, 0.22],
        back
      )
      rx = mix(mix(mix(0.55, -1.5, up), 1.45, cut), 0.55, back)
      rz = -0.3 * up * (1 - cut)
    } else if (fight) {
      h = [0.15, 0.5 + 0.01 * breathing, 0.22]
      rx = 0.55 + 0.03 * breathing
      rz = 0.05
    } else {
      h = [0.165, 0.46 + 0.01 * breathing, 0.13 - 0.02 * advance]
      rx = -0.62
      rz = 0.04
    }
    this.war.sword.emit(h[0], h[1], h[2], rx, 0, rz)
    let left: V3
    if (shield) {
      left = [-0.136, 0.565 + 0.019 * breathing + 0.061 * strike, 0.179 + 0.039 * strike]
      this.shieldOf(l).emit(
        left[0] - 0.004,
        left[1],
        left[2] + 0.043,
        0.042 + strike * 0.138,
        -0.264 + 0.066 * advance,
        -0.063
      )
    } else if (fight || since < 6.7) {
      left = [-0.15, 0.53 + 0.04 * strike, 0.2 + 0.07 * strike]
      this.war.buckler.emit(left[0], left[1], left[2] + 0.02, 0, 0.25, 0)
    } else {
      left = [-0.173, 0.388 + 0.024 * advance * advance, 0.041 + 0.118 * advance]
      this.war.buckler.emit(left[0] - 0.025, left[1], left[2], 0, -Math.PI / 2, 0)
    }
    return [h, left]
  }
  protected poleaxe(l: number, since: number, fight: boolean, breathing: number, advance: number): Hands {
    const part = this.dye('halberd' + l, () => W.halberd(l), 24)
    if (!fight && since >= 6.7) {
      const h: V3 = [0.19, 0.56 + 0.012 * breathing, 0.17 - 0.024 * advance]
      part.emit(h[0], h[1], h[2], 0.1 + 0.03 * advance + 0.01 * breathing, 1.25, -0.06)
      return [h, null]
    }
    // Both hands on the shaft: the guard low and forward, the chop from above.
    let r: V3 = [0.1, 0.46, 0.1],
      rx = 0.95,
      rz = 0.5
    if (since < 6.7) {
      const c = since / 6.7
      const up = smooth(clamp(c / 0.4)),
        cut = smooth(clamp((c - 0.4) / 0.2)),
        back = smooth(clamp((c - 0.6) / 0.4))
      r = lerp3(lerp3(lerp3([0.1, 0.46, 0.1], [0.1, 0.6, 0.02], up), [0.06, 0.45, 0.06], cut), [0.1, 0.46, 0.1], back)
      rx = mix(mix(mix(0.95, 0.12, up), 1.5, cut), 0.95, back)
      rz = mix(0.5, 0.3, up * (1 - back))
    }
    r[1] += 0.01 * breathing
    part.emit(r[0], r[1], r[2], rx, 0, rz)
    const v = axis(rx, 0, rz, 0, 0.18, 0)
    return [r, [r[0] + v.x, r[1] + v.y, r[2] + v.z]]
  }
  /** Aim, shoot, then foot in the stirrup, bend down, hook the string on
   * the belt claw and straighten up until the nut catches it. */
  protected loose(
    since: number,
    fight: boolean,
    walking: boolean,
    breathing: number,
    advance: number,
    lean: number,
    drop: number,
    shot: boolean,
    far: boolean
  ): Hands {
    const aim = { g: [0.03, 0.625 + 0.006 * breathing, 0.1] as V3, rx: -0.02, ry: -0.05 }
    const carry = { g: [0.16, 0.46, 0.13 - 0.02 * advance] as V3, rx: 0.55, ry: -0.45 }
    const c = Math.cos(lean),
      s = Math.sin(lean)
    const y = drop + 0.444,
      z = 0.216
    const span = {
      g: [0.02, 0.458 + (y - 0.458) * c + z * s, -(y - 0.458) * s + z * c] as V3,
      rx: 1.38 - lean,
      ry: 0,
    }
    const rest = fight ? aim : carry
    let p = rest
    const blend = (a: typeof aim, b: typeof aim, k: number) => ({
      g: lerp3(a.g, b.g, k),
      rx: mix(a.rx, b.rx, k),
      ry: mix(a.ry, b.ry, k),
    })
    if (walking) p = carry
    else if (since < 4)
      p = {
        g: [aim.g[0], aim.g[1], aim.g[2] - 0.03 * (1 - since / 4)],
        rx: aim.rx - 0.1 * (1 - since / 4),
        ry: aim.ry,
      }
    else if (since < 12) p = blend(aim, span, smooth(clamp((since - 4) / 6)))
    else if (since < 30) p = span
    else if (since < 38) p = blend(span, rest, smooth(clamp((since - 30) / 8)))
    this.war.crossbow.emit(p.g[0], p.g[1], p.g[2], p.rx, p.ry, 0)
    const at = (x: number, y: number, z: number) => {
      const v = axis(p.rx, p.ry, 0, x, y, z)
      return [p.g[0] + v.x, p.g[1] + v.y, p.g[2] + v.z] as V3
    }
    const [a, b] = W.prodTips.map(q => at(...q))
    let m = at(...W.nut)
    if (!walking && shot && since < 30) {
      if (since < 12) m = lerp3(a, b, 0.5)
      else {
        // The claw sits on the belt, in front of the buckle.
        const belt: V3 = [0, 0.5, 0.115]
        const reach = (belt[1] - p.g[1]) * Math.cos(p.rx) + (belt[2] - p.g[2]) * Math.sin(p.rx)
        if (reach > 0.075 && reach < 0.3) m = belt
      }
    }
    if (!far)
      for (const [from, to] of [
        [a, m],
        [m, b],
      ])
        this.war.cord.joint(from[0], from[1], from[2], to[0], to[1], to[2], 1)
    const lean2 = !walking && since >= 4 && since < 38
    return [p.g, walking && since >= 38 ? null : lean2 ? at(0, -0.01, 0.1) : at(0, -0.02, 0.17)]
  }
  protected gunner(role: number, since: number, fight: boolean, breathing: number): Hands {
    if (role === 3)
      return [
        [0.1, 0.45, 0.24],
        [-0.1, 0.45, 0.24],
      ]
    if (role === 0) {
      let g: V3 = [0.17, 0.5 + 0.01 * breathing, 0.14],
        rx = 0.05,
        rz = 0
      if (fight || since < 30) {
        // The match is laid to the touch hole on his left.
        const ready = since < 5 ? 1 : since > 70 ? smooth(clamp((since - 70) / 10)) : 0
        g = lerp3(g, [0.1, 0.56, 0.17], ready)
        rx = mix(0.05, 0.45, ready)
        rz = mix(0, 1.05, ready)
      }
      this.war.linstock.emit(g[0], g[1], g[2], rx, 0, rz)
      const v = axis(rx, 0, rz, -0.03, 0.66, 0.02)
      spot.set(g[0] + v.x, g[1] + v.y, g[2] + v.z).applyMatrix4(base.matrix)
      this.fumes.glow(this.clock, spot.x, spot.y, spot.z, 0.07 + 0.015 * Math.sin(this.clock * 23), 0xff7a2a, 0.9)
      return [g, null]
    }
    const k = role === 1 ? into(since, 18, 56) : into(since, 42, 56)
    if (role === 1) {
      if (k < 0.5) {
        const g: V3 = [0.17, 0.5 + 0.01 * breathing, 0.14]
        this.war.rammer.emit(g[0], g[1], g[2], 0.04, 0, -0.02)
        return [g, null]
      }
      const push = 0.07 * (0.5 - 0.5 * Math.cos(since * 0.8))
      const g: V3 = [0.05, 0.47, 0.04 + push]
      this.war.rammer.emit(g[0], g[1], g[2], Math.PI / 2 - 0.05, 0, 0)
      return [g, [0.02, 0.47, 0.24 + push]]
    }
    if (k < 0.5) return [null, null]
    this.war.ball.emit(0, 0.55, 0.24)
    return [
      [0.065, 0.55, 0.22],
      [-0.065, 0.55, 0.22],
    ]
  }
  /** Tents at the back of the camp, away from the road to the castle. */
  protected layout(camp: Point, l: number) {
    const key = camp.join(',') + ':' + l
    let c = this.camps.get(key)
    if (c) return c
    const yaw = Math.atan2(homes[0][0] - camp[0], homes[0][1] - camp[1])
    const at = (x: number, z: number): Point => project(camp, yaw, x, z)
    c = {
      yaw,
      heart: at(0, -3.6),
      fires: [at(-1.9, -0.6), at(2.1, -0.9), at(0.2, 2.2)],
      tents: [
        { at: at(-3.4, -2.4), yaw: yaw + 0.4 },
        { at: at(3.5, -2.6), yaw: yaw - 0.35 },
        { at: at(-4.6, 0.6), yaw: yaw + 1.3 },
        { at: at(4.8, 0.3), yaw: yaw - 1.2 },
        { at: at(-1.7, -5.2), yaw: yaw + 0.1 },
      ],
      carts: [
        { at: at(2.2, -5.4), yaw: yaw + 2.2 },
        { at: at(-5.6, -3.4), yaw: yaw - 2.4 },
      ],
    }
    this.camps.set(key, c)
    return c
  }
  protected fresh(key: string) {
    if (this.seen.has(key)) return false
    this.seen.set(key, this.clock)
    return true
  }
  /** A shake for the view, the closer the stronger. */
  protected shake(x: number, z: number, strength: number) {
    const d = Math.hypot(this.eye.x - x, this.eye.z - z, this.eye.y - this.land.walk(x, z))
    this.fumes.tremor = Math.max(this.fumes.tremor, strength * clamp(1 - d / 22))
  }
  protected missile(state: State, s: State['strikes'][number], tick: number) {
    if (s.arm === 'pitch') return
    const fly = flight(s.arm)
    const f = clamp((tick - s.at) / fly)
    let from = s.from
    const ball = s.arm === 'ball'
    const g = ball ? this.poses.get(s.by) : undefined
    if (g) from = project(g.at, g.yaw, 0, 0.62)
    const d = dist(from, s.to),
      p = between(from, s.to, f)
    const yaw = Math.atan2(s.to[0] - from[0], s.to[1] - from[1])
    const archer = state.squads.find(u => u.entrance && u.side === s.side && dist(u.at, s.from) < 0.03)
    const y0 = g
      ? this.land.walk(...from) + 0.36
      : archer
        ? this.land.soldierY(archer) + 0.71
        : this.land.walk(...s.from) +
          (state.towns[s.side].buildings.some(b => b && dist(b.at, s.from) < 0.02) ? 3.9 : 0.72)
    const y1 = this.land.walk(...s.to) + (ball ? 0.25 : 0.54)
    const arc = s.arm === 'bolt' ? Math.min(d * 0.08, 0.5) : ball ? Math.min(d * 0.05, 0.5) : Math.min(d * 0.34, 2.29)
    if (s.ranged && f < 1) {
      frame(p[0], mix(y0, y1, f) + 4 * f * (1 - f) * arc, p[1], yaw)
      const pitch = -Math.atan2(y1 - y0 + 4 * arc * (1 - 2 * f), d)
      if (ball) this.war.ball.emit(0, 0, 0, tick * 2.1, 0, tick * 1.3)
      else if (s.arm === 'bolt') this.war.bolt.emit(0, 0, 0, pitch)
      else this.kit.arrow.emit(0, 0, 0, pitch)
    }
    const key = s.at + ':' + s.by + ':' + s.arm
    if (ball && this.fresh(key)) {
      const dx = Math.sin(yaw),
        dz = Math.cos(yaw)
      this.fumes.shot(this.clock, from[0] + dx * 0.05, y0, from[1] + dz * 0.05, dx, dz)
      this.shake(from[0], from[1], 0.35)
    }
    if (ball && f >= 1 && this.fresh(key + ':' + s.to)) {
      const wall = s.hit.kind !== 'squad'
      this.fumes.impact(this.clock, s.to[0], y1 - 0.15, s.to[1], wall)
      for (let i = 0; i < 9; i++) {
        const a = Math.random() * tau,
          r = 0.6 + Math.random() * 1.6
        this.chips.push({
          x: s.to[0],
          y: y1,
          z: s.to[1],
          vx: Math.cos(a) * r,
          vy: 1.2 + Math.random() * 2,
          vz: Math.sin(a) * r,
          born: this.clock,
        })
      }
      this.shake(s.to[0], s.to[1], 1)
    }
    const age = tick - s.at - (s.ranged ? fly : 1)
    if (!ball && s.arm !== 'blade' && age >= 0 && age < 4)
      for (let j = 0; j < 5; j++) {
        frame(s.to[0], y1, s.to[1], (j * tau) / 5)
        this.kit.spark.emit(0, 0.189 * Math.sin(age * 0.72), age * 0.084, 0.45)
      }
  }
  /** Chips of stone and wood thrown up by a ball. */
  protected debris() {
    this.chips = this.chips.filter(c => this.clock - c.born < 2.4)
    for (const c of this.chips) {
      const a = this.clock - c.born
      const ground = this.land.walk(c.x + c.vx * a * 0.5, c.z + c.vz * a * 0.5)
      const fly = Math.min(
        a,
        Math.max(0.05, (c.vy + Math.sqrt(c.vy * c.vy + 2 * 9.8 * Math.max(0, c.y - ground))) / 9.8)
      )
      const x = c.x + c.vx * fly * 0.5,
        z = c.z + c.vz * fly * 0.5
      frame(x, Math.max(ground + 0.015, c.y + c.vy * fly - 4.9 * fly * fly), z, c.vx * 3)
      this.war.chip.emit(0, 0, 0, fly * 9, 0, fly * 6)
    }
  }
  /** Pitch kettles over gates. They tip when a pour is thrown. */
  protected cauldrons(state: State) {
    state.towns.forEach((town, side) => {
      const spots: { at: Point; out: Point; h: number }[] = []
      const home = town.buildings[0]?.at ?? homes[side]
      for (const w of town.walls) {
        if (!w.cauldron || w.kind !== 'gate') continue
        const at = between(w.a, w.b, 0.5),
          l = Math.max(0.001, dist(w.a, w.b))
        let out: Point = [(w.b[1] - w.a[1]) / l, -(w.b[0] - w.a[0]) / l]
        if (out[0] * (at[0] - home[0]) + out[1] * (at[1] - home[1]) < 0) out = [-out[0], -out[1]]
        spots.push({ at, out, h: 2.18 })
      }
      if (town.cauldron && town.castle > 0) {
        const at = mirror([-6.6, -5.4], side),
          l = Math.max(0.001, dist(at, home))
        spots.push({ at, out: [(at[0] - home[0]) / l, (at[1] - home[1]) / l], h: CASTLE_GATE })
      }
      for (const { at, out, h } of spots) {
        if ((this.eye.x - at[0]) ** 2 + (this.eye.z - at[1]) ** 2 > this.range) continue
        const key = at.join(',')
        for (const s of state.strikes)
          if (s.arm === 'pitch' && s.side === side && dist(s.from, at) < 0.6) {
            if (this.fresh('pour:' + s.at + ':' + key)) this.pours.set(key, this.clock)
            if (this.fresh('burn:' + s.at + ':' + s.to)) {
              for (let k = 0; k < 5; k++)
                this.fumes.blaze(this.clock + 0.5 + k * 0.45, s.to[0], this.land.walk(...s.to), s.to[1], 1 - k * 0.12)
            }
          }
        const hinge: Point = [at[0] + out[0] * 0.5, at[1] + out[1] * 0.5]
        const y = this.land.walk(...at) + h
        const yaw = Math.atan2(out[0], out[1])
        const age = this.clock - (this.pours.get(key) ?? -9)
        const tilt = 1.95 * smooth(clamp(age / 0.35)) * (1 - smooth(clamp((age - 1.4) / 0.8)))
        frame(hinge[0], y, hinge[1], yaw)
        this.war.bracket.emit()
        this.war.kettle.emit(0, 0, 0, tilt)
        const below = this.land.walk(hinge[0] + out[0] * 0.3, hinge[1] + out[1] * 0.3)
        const lip = axis(tilt, 0, 0, ...W.lip)
        const lx = hinge[0] + out[0] * lip.z,
          lz = hinge[1] + out[1] * lip.z
        if (age > 0.25 && age < 1.5) {
          this.war.pour.joint(0, lip.y, lip.z, 0, below - y, lip.z + 0.25, 1)
          if (this.fresh('pool:' + key + ':' + Math.floor(age * 4)))
            this.fumes.blaze(this.clock, lx + out[0] * 0.3, below, lz + out[1] * 0.3, 1.3)
        }
        // A brazier glows under the kettle and the pitch steams.
        const fire = axis(0, yaw, 0, 0, -0.37, -0.02)
        this.fumes.glow(
          this.clock,
          hinge[0] + fire.x,
          y + fire.y + 0.04,
          hinge[1] + fire.z,
          0.24 + 0.03 * Math.sin(this.clock * 17 + y),
          0xff8a32,
          0.65
        )
        if (this.every(1.7, h)) this.fumes.steam(this.clock, hinge[0], y + 0.17, hinge[1])
      }
    })
  }
  /** Tents, fires, wagons and the banner of a host waiting to march. */
  protected camp(state: State, t: number) {
    const f = state.realm?.feuds.current
    if (!f || f.stage !== 'gathered' || !f.camp) return
    if ((this.eye.x - f.camp[0]) ** 2 + (this.eye.z - f.camp[1]) ** 2 > this.range + 900) return
    const l = 2 + f.lord,
      c = this.layout(f.camp, l)
    const ground = (p: Point) => this.land.walk(p[0], p[1])
    frame(c.heart[0], ground(c.heart), c.heart[1], c.yaw)
    this.dye('pavilion' + l, () => W.pavilion(l), 2).emit()
    this.dye('standard' + l, () => W.standard(l), 2).emit(1.7, 0, 0.6, 0, 0.6 + 0.08 * Math.sin(t * 0.9), 0)
    const tent = this.dye('tent' + l, () => W.tent(l), 8)
    for (const p of c.tents) {
      frame(p.at[0], ground(p.at) - 0.02, p.at[1], p.yaw)
      tent.emit()
    }
    const roll = this.dye('bedroll' + l, () => W.bedroll(l), 12)
    c.fires.forEach((p, i) => {
      frame(p[0], ground(p), p[1], i)
      this.war.fire.emit()
      roll.emit(1.5, 0, 0.3, 0, 1.2, 0)
      const y = ground(p)
      this.fumes.glow(this.clock, p[0], y + 0.2, p[1], 0.55 + 0.08 * Math.sin(this.clock * 13 + i), 0xff7a2a, 0.7)
      if (this.every(3, i * 0.37))
        this.fumes.puff(this.clock, p[0], y + 0.12, p[1], [0, 0.4, 0], 0.5, 0.14, 0.26, 0xffb050, 0.85, true, 2)
      if (this.every(1.2, i * 0.29))
        this.fumes.puff(this.clock, p[0], y + 0.5, p[1], [0, 0.55, 0], 4, 0.25, 1.3, 0x8d8680, 0.4, false, 0.5, 0.25)
    })
    const h = this.hitch
    if (h)
      for (const p of c.carts) {
        frame(p.at[0], ground(p.at) + 0.022, p.at[1], p.yaw)
        h.cart.emit()
        h.sacks.emit()
        for (const i of [-1, 1]) h.rim.emit(0.475 * i, wheelRadius, 0, 0, i < 0 ? Math.PI : 0)
      }
  }
}
