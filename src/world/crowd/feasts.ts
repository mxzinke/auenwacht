import { type State, type Point, between, clamp, dist, mix, built, radius } from '../../state'
import { project } from '../streets'
import { tau } from '../random'
import { wheelRadius } from '../caravan'
import { growth } from '../linden'
import { Group, personKey } from '../../folk/roster'
import { smooth } from '../random'
import type { Pilgrims, Wagon } from '../../realm'
import { frame } from './parts'
import { type V3, cadence, door, gait } from './common'
import { Labour } from './labour'

/** Gatherings: the inn, the court linden, soup and alms, the wedding or the
 * tourney, the pilgrims and the wagons on the road. */
export abstract class Feasts extends Labour {
  /** Fair weather: at most three drink in front of the tavern. Rain, cold
   * or night: they go in at the door and come out again later. */
  protected inn(state: State, t: number, tick: number) {
    const round = state.realm!.borough.round
    if (!round) return
    const meal = this.land.march?.borough.meal ?? 450
    if (!(this.night > 0.08 && this.night < 0.85) && tick % meal > meal * 0.4) return
    const cup = round === 2 ? this.craft.cup : this.craft.jug
    state.towns[0].buildings.forEach((b, i) => {
      if (b?.kind !== 'tavern' || !built(b) || !b.on || b.disruption) return
      if ((this.eye.x - b.at[0]) ** 2 + (this.eye.z - b.at[1]) ** 2 > this.range) return
      if (this.tapping) {
        for (let j = 0; j < 3; j++) {
          const v = this.visitor(b, j, t)
          if (!v) continue
          this.who = personKey(Group.guest, 7000 + i * 8 + j)
          this.draw(
            v.p,
            v.yaw,
            t,
            1,
            51 + i * 7 + j * 3,
            undefined,
            undefined,
            0,
            undefined,
            1,
            0,
            undefined,
            v.walked
          )
        }
        return
      }
      const face = door(b),
        r = radius(b.kind)
      const bench = project(b.at, face, -0.75, r + 0.75)
      frame(bench[0], this.land.walk(...bench), bench[1], face)
      this.props.bench.emit()
      for (let j = 0; j < 3; j++) {
        const sit = j < 2
        const p = sit ? project(bench, face, j ? 0.24 : -0.24, 0.02) : project(bench, face, 0.05, 0.85)
        const sip = Math.max(0, Math.sin(t * 0.5 + j * 2.1)) ** 6
        this.seated = sit
        if (sit) this.perch = this.land.walk(...bench)
        this.mime = sip < 0.05 && Math.sin(t * 0.3 + j) > 0.3 ? 'talk' : undefined
        this.wield = () => {
          const g: V3 = [0.08 + 0.09 * (1 - sip), mix(0.46, 0.79, sip), mix(0.18, 0.12, sip)]
          cup.emit(g[0], g[1], g[2], -1.3 * sip)
          return [g, null]
        }
        this.who = personKey(Group.guest, 7000 + i * 8 + j)
        this.draw(p, sit ? face : face + Math.PI, t, 0, 51 + i * 7 + j * 3)
      }
    })
  }
  /** Neighbours on the round bench under the court linden and one or two
   * at its stone table, reading the tablets. More as the tree grows. */
  protected court(state: State, t: number) {
    const p = this.linden,
      r = state.realm
    if (!p || !r || this.wet > 0.3 || this.night > 0.7 || state.raid) return
    if ((this.eye.x - p[0]) ** 2 + (this.eye.z - p[1]) ** 2 > this.range) return
    let opened = 0
    for (const o of r.linden.opened) if (o > 0) opened++
    const stage = growth(opened)
    // The same turn and measures as the model in linden.ts.
    const turn = (p[0] * 7 + p[1] * 3) % tau,
      ring = [0.09, 0.16, 0.25, 0.34][stage] + 0.5
    const tx = ring + 0.72,
      tz = 0.5,
      toward = Math.atan2(tx, tz)
    const local = (x: number, z: number) => project(p, turn, x, z)
    // In the evening two or three sit together, whatever the size of the tree.
    const seats = Math.min(3, Math.max(1 + stage, this.night > 0.08 ? 2 + (stage > 1 ? 1 : 0) : 0))
    for (let k = 0; k < seats; k++) {
      const a = toward + (k === 0 ? -0.62 : k === 1 ? 0.66 : Math.PI + 0.3)
      this.seated = true
      // the round bench (linden.ts) stands at 0.36 on the tree's foot, a common one at 0.25
      this.perch = this.land.y(...p) + 0.02
      this.high = 0.11
      this.mime = Math.sin(t * 0.27 + k * 2.3) > 0.25 ? 'talk' : k === 2 ? 'think' : undefined
      this.who = personKey(Group.guest, 7500, k)
      this.draw(local(Math.sin(a) * (ring + 0.06), Math.cos(a) * (ring + 0.06)), a + turn, t, 0, 33 + k * 5)
    }
    // Beyond the table, facing the trunk and the tablets on it.
    const stand = (k: number, side: number) => {
      const x = tx + Math.sin(toward) * 0.62 + Math.cos(toward) * side,
        z = tz + Math.cos(toward) * 0.62 - Math.sin(toward) * side
      this.mime = Math.sin(t * 0.21 + k) > 0.3 ? 'think' : Math.sin(t * 0.33 + k) > 0.5 ? 'talk' : undefined
      this.who = personKey(Group.guest, 7500, 4 + k)
      this.draw(local(x, z), toward + Math.PI + turn - side * 0.6, t, 0, 47 + k * 3)
    }
    stand(0, 0.12)
    if (stage > 0) stand(1, -0.42)
  }
  /** The hungry queue before the castle kitchen. The cook ladles soup into
   * the bowl of the first, the others wait and look towards the kettle. */
  protected soup(state: State, t: number) {
    const q = this.breadline
    if (q.length < 3 || state.raid) return
    if ((this.eye.x - q[0][0]) ** 2 + (this.eye.z - q[0][1]) ** 2 > this.range) return
    // Undo the layout of `soupline` (marks.ts): one metre along the queue,
    // across it, and the kettle at its local origin.
    const lz: Point = [q[2][0] - q[0][0], q[2][1] - q[0][1]]
    const lx: Point = [(q[1][0] - q[0][0] - 0.5 * lz[0]) / 0.15, (q[1][1] - q[0][1] - 0.5 * lz[1]) / 0.15]
    const at = (x: number, z: number): Point => [
      q[0][0] + (x - 0.9) * lx[0] + (z - 0.75) * lz[0],
      q[0][1] + (x - 0.9) * lx[1] + (z - 0.75) * lz[1],
    ]
    const kettle = at(0, 0),
      cook = at(0.3, 0.52),
      front = at(0.82, 0.72)
    const cycle = (t / 4.6) % 1,
      dip = smooth(clamp(1 - Math.abs(cycle - 0.22) / 0.2)),
      pour = smooth(clamp(1 - Math.abs(cycle - 0.7) / 0.2))
    const toKettle = Math.atan2(kettle[0] - cook[0], kettle[1] - cook[1]),
      toBowl = Math.atan2(front[0] - cook[0], front[1] - cook[1])
    let swing = toKettle - toBowl
    swing -= Math.round(swing / tau) * tau
    this.wield = () => {
      const g: V3 = [0.15, 0.78 + 0.04 * pour - 0.05 * dip, 0.26 + 0.04 * dip]
      this.craft.ladle.emit(g[0], g[1], g[2], -0.75 * pour + 0.15 * dip)
      return [g, null]
    }
    this.who = personKey(Group.guest, 7600)
    this.draw(
      cook,
      toBowl + swing * (dip > pour ? dip : (1 - pour) * 0.3),
      t,
      0,
      26,
      undefined,
      undefined,
      0,
      this.workwear
    )
    const filled = cycle > 0.78
    for (let i = 0; i < Math.min(6, q.length); i++) {
      const p = i ? q[i] : front,
        ahead = i ? q[i - 1] : cook
      const yaw = Math.atan2(ahead[0] - p[0], ahead[1] - p[1]) + (i ? 0.25 * Math.sin(t * 0.19 + i * 1.7) : 0)
      const reach = i === 0 ? 0.27 : 0.17,
        high = i === 0 ? 0.52 : 0.45
      const full = i === 0 && filled
      this.wield = () => {
        ;(full ? this.craft.bowl : this.craft.empty).emit(0, high + 0.02, reach)
        return [
          [0.07, high, reach - 0.02],
          [-0.07, high, reach - 0.02],
        ]
      }
      this.mime = i > 1 && Math.sin(t * 0.23 + i * 1.9) > 0.55 ? 'talk' : undefined
      this.who = personKey(Group.guest, 7600, 1 + i)
      // The child beside its mother looks up at the grown-ups and the steam.
      if (i === 3) {
        this.small = true
        this.gaze = 0.38 + 0.08 * Math.sin(t * 0.4)
      }
      this.draw(i === 3 ? [p[0] + lx[0] * 0.28, p[1] + lx[1] * 0.28] : p, yaw, t, 0, i === 3 ? 7 : 40 + i * 3)
    }
    // One has had his share and spoons it beside the table.
    const eater = at(1.55, 0.25),
      spoon = Math.max(0, Math.sin(t * 1.9)) ** 2
    this.wield = () => {
      this.craft.bowl.emit(-0.02, 0.5, 0.2)
      const g: V3 = [0.05, 0.52 + 0.2 * spoon, 0.2 - 0.06 * spoon]
      this.craft.spoon.emit(g[0], g[1], g[2], -0.4 - 0.9 * spoon)
      return [g, [-0.07, 0.49, 0.19]]
    }
    this.gaze = -0.18 * (1 - spoon)
    this.who = personKey(Group.guest, 7600, 8)
    this.draw(eater, Math.atan2(lx[0], lx[1]) + 0.6, t, 0, 52)
  }
  /** The parish hands out bread before the church while its work runs: a
   * table with baskets, two of the parish and a few waiting. No kettle,
   * so it never looks like the hunger kitchen. */
  protected alms(state: State, t: number) {
    const r = state.realm
    if (!r?.parish || r.parish.work !== 0 || r.parish.until <= state.tick || this.night > 0.6 || state.raid) return
    const i = state.towns[0].buildings.findIndex(b => b?.kind === 'church' && built(b))
    const b = state.towns[0].buildings[i]
    if (!b || (this.eye.x - b.at[0]) ** 2 + (this.eye.z - b.at[1]) ** 2 > this.range) return
    // Before the west front, beside the portal: the path may well run out at the side.
    const face = b.bearing ?? door(b),
      table = project(b.at, face, 1.5, radius(b.kind) + 1.0)
    frame(table[0], this.land.walk(...table), table[1], face)
    this.craft.table.emit()
    const cycle = (t / 5.5) % 1,
      offer = smooth(clamp(1 - Math.abs(cycle - 0.55) / 0.25))
    for (let k = 0; k < 2; k++) {
      const giving = k === 0
      this.wield = giving
        ? () => {
            const g: V3 = [0.15, 0.6, 0.2 + 0.22 * offer]
            if (offer > 0.05) this.craft.loaf.emit(g[0], g[1] + 0.03, g[2] + 0.02)
            return [g, null]
          }
        : undefined
      this.mime = !giving && Math.sin(t * 0.3) > 0.4 ? 'talk' : undefined
      this.who = personKey(Group.guest, 7700, k)
      this.draw(
        project(table, face, k ? -0.28 : 0.22, -0.5),
        face,
        t,
        0,
        60 + k,
        undefined,
        undefined,
        0,
        this.pilgrims?.folk[k] ?? this.elders[k]
      )
    }
    for (let k = 0; k < 4; k++) {
      const p = project(table, face, 0.18 + (k % 2 ? 0.22 : -0.12) * Math.min(1, k), 0.62 + k * 0.52)
      const first = k === 0
      this.wield = first
        ? () => {
            const g: V3 = [0.14, 0.58, 0.2 + 0.12 * offer]
            if (cycle > 0.7) this.craft.loaf.emit(g[0], g[1] + 0.03, g[2])
            return [g, null]
          }
        : undefined
      this.mime = k > 1 && Math.sin(t * 0.25 + k) > 0.5 ? 'talk' : undefined
      this.who = personKey(Group.guest, 7700, 2 + k)
      this.draw(p, face + Math.PI + (k ? 0.2 * Math.sin(t * 0.17 + k) : 0), t, 0, 70 + k * 3)
    }
  }
  protected celebrate(s: State, tick: number) {
    const c = this.ceremony,
      f = this.land.fair,
      feast = s.realm?.feast
    if (!c || !f || !feast || !this.land.march) return
    const t = tick * 0.1,
      r = f.size
    const at = (x: number, z: number): Point => [f.center[0] + x * r, f.center[1] + z * r]
    const age = clamp(1 - (feast.until - tick) / this.land.march.nobles.duration)
    const x0 = smooth(clamp(age / 0.16)),
      spin = smooth(clamp((age - 0.31) / 0.089))
    const turn = Math.max(0, age - 0.31) * tau * 4.45
    if (f.wedding) {
      // The procession, exchange of vows and the first dance run on
      // the same clock as the feast and resume correctly after loading.
      for (let j = 0; j < 2; j++) {
        const d = j * 2 - 1
        const x = d * (0.342 - 0.067 * x0 + 0.207 * spin) * Math.cos(turn)
        const z = 2.3 - 3.1 * x0 + spin * 1.59 - d * 0.481 * Math.sin(turn)
        const yaw = Math.PI + d * 1.571 * smooth(clamp((age - 0.11) * 12)) + turn
        const pace = age < 0.16 ? 0.683 : spin * 0.52
        this.who = personKey(Group.couple, j)
        this.draw(at(x, z), yaw, t, pace, j, undefined, undefined, 0, c.pair[j], r * 1.082, x0 * 1.097)
      }
      for (let j = 0; j < 34; j++) {
        const q = (t * 0.47 + j * 0.2758) % 1
        const x = Math.cos(5.43 * j) * 1.59 + Math.sin(7 * q + j) * 0.31,
          z = -0.34 + Math.sin(2.94 * j) * 1.48
        const a = at(x, z)
        frame(a[0], this.land.walk(...a) + r * (1 - q) * 2.22, a[1], t * 3 + j, r, 4 * q)
        c.rose.emit()
      }
    } else {
      // Practice blades alternate blows. No company receives damage.
      for (let j = 0; j < 2; j++) {
        const d = j * 2 - 1
        const lunge = Math.max(0, d * Math.sin(t * 3.1))
        const x = d * (0.769 - 0.281 * lunge),
          z = d * 0.47 * Math.sin(t * 1.32)
        const p = at(x, z)
        const yaw = Math.atan2(-x, -z)
        this.who = personKey(Group.knight, j)
        this.draw(p, yaw, t, 0.19, j, undefined, undefined, 0, c.knights[j], r * 1.16, 0.52 + 0.89 * lunge)
      }
    }
    for (let i = 0; i < 10; i++) {
      const side = i % 2 === 0 ? -1 : 1,
        j = Math.floor(i * 0.5)
      const phase = t * 0.486 + (i * tau) / 10
      const dance = f.wedding ? spin : 0
      const x = mix(side * (f.wedding ? 1.374 : 2.016), Math.sin(phase) * 1.594, dance)
      const z = mix(-1.342 + j * 0.789, 0.685 + Math.cos(phase) * 1.59, dance)
      const yaw = mix(-side * 1.571, phase + Math.PI, dance)
      this.who = personKey(Group.guest, i)
      this.draw(
        at(x, z),
        yaw,
        t,
        0.162 + dance * 0.55,
        i,
        undefined,
        undefined,
        0,
        undefined,
        r,
        0.275 + Math.max(0, Math.sin(t * 3.06 + j * 0.52)) * 1.49
      )
    }
  }
  protected walkToChurch(w: Pilgrims, t: number, subtick: number, dt: number) {
    if (!this.pilgrims) return
    const next = w.road[0],
      moving = !w.wait && !!next
    const target = moving ? between(w.at, next, clamp((0.102 * subtick) / Math.max(0.001, dist(w.at, next)))) : w.at
    const yaw = next ? Math.atan2(next[0] - w.at[0], next[1] - w.at[1]) : 0
    if (!this.party || this.party.id !== w.place || dist(this.party.at, target) > 3)
      this.party = { id: w.place, at: target, yaw }
    const q = this.party
    q.at = between(q.at, target, 1 - Math.exp(-dt * 12))
    q.yaw += Math.atan2(Math.sin(yaw - q.yaw), Math.cos(yaw - q.yaw)) * (1 - Math.exp(-dt * 8))
    const dx = Math.cos(q.yaw),
      dz = Math.sin(q.yaw)
    this.pilgrims.folk.forEach((coat, i) => {
      const x = [-0.178, 0.206, -0.152][i],
        z = -i * 0.637
      this.who = personKey(Group.pilgrim, w.place, i)
      this.draw(
        [q.at[0] + x * dx + z * dz, q.at[1] - x * dz + z * dx],
        q.yaw,
        t,
        moving ? 0.81 : 0,
        26 + i,
        undefined,
        undefined,
        0,
        coat,
        1,
        0,
        'staff'
      )
    })
  }
  protected haul(w: Wagon, t: number, subtick: number, dt: number) {
    const h = this.hitch
    if (!h || w.quest.task === 'watch') return
    const next = w.road[0],
      moving = !w.wait && !!next
    const target = moving
      ? between(w.at, next, clamp((0.115 * (w.brisk ? 4 / 3 : 1) * subtick) / Math.max(0.001, dist(w.at, next))))
      : w.at
    const angle = next ? Math.atan2(next[0] - w.at[0], next[1] - w.at[1]) : 0
    const pose = this.carriages.get(w.quest.id) ?? { at: target, yaw: angle, distance: 0 }
    const at = between(pose.at, target, dist(pose.at, target) > 2 ? 1 : 1 - Math.exp(-dt * 12))
    pose.distance += dist(pose.at, at)
    if (moving)
      pose.yaw += Math.atan2(Math.sin(angle - pose.yaw), Math.cos(angle - pose.yaw)) * (1 - Math.exp(-dt * 6))
    pose.at = at
    this.carriages.set(w.quest.id, pose)
    // The shafts follow the slope between the axle and the horse. The
    // lower limbs bend on the return stroke of a four-beat walking gait.
    const { yaw, distance } = pose,
      sx = Math.sin(yaw),
      sz = Math.cos(yaw)
    const xy = (x: number, z: number): Point => [at[0] + x * sz + z * sx, at[1] + z * sz - x * sx]
    const p = xy(0, 1.58),
      y = this.land.walk(...at),
      front = this.land.walk(p[0], p[1])
    const pitch = Math.atan2(y - front, 1.58)
    frame(at[0], y + 0.022, at[1], yaw, 1, pitch)
    this.shadow.emit(0, 0.026, 0, 0, 0, 0, 1.66, 1, 1.56)
    h.cart.emit()
    const cargo = w.quest.task === 'beams' ? h.logs : w.quest.task === 'stone' ? h.rocks : h.sacks
    cargo.emit()
    if (w.quest.seal !== undefined) h.canopy.emit()
    for (const i of [-1, 1]) h.rim.emit(0.475 * i, wheelRadius, 0, distance / wheelRadius, i < 0 ? Math.PI : 0)
    const stride = moving ? 1 : 0,
      phase = distance * cadence.walk,
      rise = 0.016 * Math.cos(phase * 2) * stride
    frame(p[0], front + 0.014 + rise, p[1], yaw, 1, pitch)
    this.shadow.emit(0, 0.027, 0, 0, 0, 0, 1.05, 1, 2.1)
    gait(h, this.land, t, phase, stride, 'walk')
    this.who = personKey(Group.driver, w.quest.id)
    this.draw(xy(-0.643, 1.693), yaw, t, stride, 4)
  }
}
