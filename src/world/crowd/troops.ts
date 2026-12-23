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
import { CASTLE_GATE, type Hands, type V3, type Wield, axis, flight, into, lerp3, spot, threatened } from './common'
import { Raids } from './raids'

/** Companies in the field: formation, drill, blows and missiles, the gun
 * crews, the pitch cauldrons and the camp of a feuding host. */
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
      const thrust = u.last > 0 ? clamp(1 - (t * 10 - u.last - 2) / 6) : 0
      pose.couch += (Math.max(thrust, clamp((u.charge - 210) / 390)) - pose.couch) * (1 - Math.exp(-dt * 12.7))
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
    // Men lost since the last picture fall where they stood.
    const spot = (i: number): Point => {
      const s = i === 0 ? 0 : i === 1 ? -1 : 1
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
      return place(x, z)
    }
    if (pose.men > size && !mounted && !lift && !u.entrance)
      for (let i = size; i < pose.men && this.fallen.length < 24; i++)
        this.fallen.push({
          at: spot(i),
          yaw: pose.yaw,
          born: this.clock,
          u: { ...u, routed: false, last: 0 },
          l,
          n: u.id * 3 + i,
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
    for (let i = 0; i < size; i++) {
      let p = spot(i),
        face = pose.yaw,
        pace = walking ? 1 : 0.013,
        blow = strike,
        role = i,
        beat = since
      this.who = personKey(Group.soldier, u.id, i)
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
        this.rider(u, p, pose.yaw, t, i, pose.walk, walking ? 1 : 0, pose.couch, l)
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
      const stoop = (u.routed ? 0.34 : 0) - 0.14 * flinch
      this.stoop = stoop
      if (fire && !walking) {
        // Close to a burning roof the men throw water instead.
        face = Math.atan2(fire.cx - p[0], fire.cz - p[1])
        this.wield = this.douse(fire, u.id * 3 + i)
      } else this.wield = this.arms(u, l, i, role, beat, fight, walking, stoop)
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
    if (kind === 'gun') {
      if (role === 3) this.stoop = stoop + 0.26
      return (_, breathing) => this.gunner(role, since, fight, breathing)
    }
    return (_, __, ___, ____, _____, far) => {
      extras(far)
      return undefined
    }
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
    if (!ball && age >= 0 && age < 4)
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
