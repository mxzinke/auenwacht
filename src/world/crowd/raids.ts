import { type State, type Point, clamp, dist, mix, built, radius, homes } from '../../state'
import { tau } from '../random'
import { wheelRadius } from '../caravan'
import { night } from '../liveries'
import * as M from '../mischief'
import { Group, personKey } from '../../folk/roster'
import { smooth } from '../random'
import type { Plots } from '../../realm'
import { base, frame } from './parts'
import { type Burn, type V3, type Wield, axis, ember, flames, hull, push, spot } from './common'
import { Crowd } from './cast'

/** Night visitors and their work: thieves, fire-raisers, burning roofs and
 * the bucket lines against them, smugglers' casks and the hostage. */
export abstract class Raids extends Crowd {
  /** The master builder stands at the site he leads, with his plans. */
  /** Night visitors: a torch held high, or a sack, rolled up under the arm
   * on the way in and bulging on the back on the way out. */
  protected prowl(torch: boolean, laden: boolean, busy: boolean, n: number): Wield {
    return (_, breathing, advance) => {
      if (torch) {
        const reach = busy ? 1 : 0,
          sway = 0.04 * Math.sin(this.clock * 2.3 + n)
        const g: V3 = [0.15, mix(0.62, 0.52, reach) + 0.01 * breathing, mix(0.17, 0.3, reach) + sway * 0.5]
        const rx = mix(0.25, 1.05, reach) + sway
        this.war.torch.emit(g[0], g[1], g[2], rx, 0, -0.1)
        const v = axis(rx, 0, -0.1, 0, M.flame, 0)
        spot.set(g[0] + v.x, g[1] + v.y, g[2] + v.z).applyMatrix4(base.matrix)
        this.torchlight(spot.x, spot.y, spot.z, n)
        return [g, [-0.16, 0.44 + 0.02 * advance, 0.18]]
      }
      if (laden) {
        this.war.full.emit(0.07, 0.77, -0.03, 1, 0, -0.15)
        return [
          [0.09, 0.74, 0.07],
          [0, 0.7, 0.1],
        ]
      }
      this.war.empty.emit(-0.17, 0.5, 0.03, 0, 1.4, 0)
      const feel = busy ? 0.05 * Math.sin(this.clock * 6 + n) : 0
      return [
        [0.15, 0.47 + feel, 0.22],
        [-0.16, 0.48, 0.05],
      ]
    }
  }
  /** The flame of a torch, its smoke, and later its light on the ground. */
  protected torchlight(x: number, y: number, z: number, n: number) {
    const f = Math.sin(this.clock * 19 + n) * Math.sin(this.clock * 7.7 + n * 2)
    this.fumes.glow(this.clock, x, y + 0.03, z, 0.1 + 0.025 * f, 0xffb347, 0.95)
    this.fumes.glow(this.clock, x, y + 0.09, z, 0.07 + 0.02 * f, 0xff6a1e, 0.8)
    if (this.night > 0.3) this.fumes.glow(this.clock, x, y, z, 0.6 + 0.08 * f, 0xff8a3a, 0.2 * this.night)
    if (this.every(5, n * 0.13)) {
      push[0] = 0
      push[1] = 0.5
      push[2] = 0
      this.fumes.puff(this.clock, x, y + 0.12, z, push, 1.6, 0.05, 0.3, 0x2b2622, 0.5, false, 0.8, 0.3)
    }
    if (this.glowCount < 16) {
      this.glows.set([x, z, f], this.glowCount * 3)
      this.glowCount++
    }
  }
  /** The fire nearest to a company, if it is close enough to fight. */
  protected burnNear(at: Point) {
    for (const r of this.burns.values()) if (!r.out && (at[0] - r.cx) ** 2 + (at[1] - r.cz) ** 2 < 81) return r
    return undefined
  }
  /** Raise the pail, swing it and throw the water on the roof. */
  protected douse(r: Burn, n: number): Wield {
    return () => {
      const c = (this.clock * 0.7 + n * 0.23) % 1
      const swing = smooth(c < 0.6 ? c / 0.6 : 1 - (c - 0.6) / 0.4)
      const g: V3 = [0.02, mix(0.38, 0.74, swing), mix(0.16, 0.34, swing)]
      this.war.pail.emit(g[0], g[1], g[2], -1.7 * clamp((swing - 0.75) / 0.25) * (c < 0.6 ? 1 : 0))
      if (this.every(0.7, n * 0.23 + 0.4)) this.splash(r)
      return [
        [g[0] + 0.08, g[1], g[2]],
        [g[0] - 0.08, g[1], g[2]],
      ]
    }
  }
  protected splash(r: Burn) {
    this.onRoof(r, 0.15)
    for (let i = 0; i < 5; i++) {
      push[0] = (Math.random() - 0.5) * 0.8
      push[1] = 0.3 + Math.random() * 0.6
      push[2] = (Math.random() - 0.5) * 0.8
      this.fumes.puff(this.clock, ember.x, ember.y, ember.z, push, 0.6, 0.08, 0.3, 0xd6e4ec, 0.6, false, 2.5)
    }
    push[0] = push[2] = 0
    push[1] = 0.4
    const steam = this.night > 0.3 ? 0x8b8580 : 0xf1efe9
    for (let i = 0; i < 2; i++)
      this.fumes.puff(
        this.clock + i * 0.2,
        ember.x,
        ember.y + 0.1,
        ember.z,
        push,
        2.6,
        0.3,
        1.1,
        steam,
        0.45,
        false,
        0.6,
        0.35
      )
  }
  /** A random point on the roof of a burning house, into `ember`. The
   * ridge may run either way, so take the higher of the two gables: the
   * point is never inside the roof. */
  protected onRoof(r: Burn, lift = 0.06, spread = 1) {
    const u = r.u * (1 - spread) + (Math.random() * 2 - 1) * spread,
      v = r.v * (1 - spread) + (Math.random() * 2 - 1) * spread
    const ridge = 1 - Math.min(Math.abs(u), Math.abs(v))
    return ember.set(r.cx + u * r.hx, r.eave + (r.top - r.eave) * ridge + lift, r.cz + v * r.hz)
  }
  /** Fires on roofs, the bucket line and the charred roof that remains. */
  protected blazes(state: State, plots: Plots | undefined, t: number) {
    const town = state.towns[0]
    for (const b of plots?.blazes ?? []) {
      let r = this.burns.get(b.site)
      if (!r || r.at[0] !== b.at[0] || r.at[1] !== b.at[1])
        this.burns.set(b.site, (r = this.kindle(state, b.site, b.at)))
      r.heat = b.heat
      r.lit = this.clock
      r.out = 0
    }
    for (const [site, r] of this.burns) {
      const house = town.buildings[site]
      if (r.lit !== this.clock && !r.out) r.out = this.clock
      if (!house || house.at[0] !== r.at[0] || house.at[1] !== r.at[1] || (r.out && !house.disruption)) {
        this.burns.delete(site)
        continue
      }
      if ((this.eye.x - r.cx) ** 2 + (this.eye.z - r.cz) ** 2 > this.range) continue
      if (r.out) this.charred(r)
      else this.burn(r, t)
    }
  }
  protected kindle(state: State, site: number, at: Point): Burn {
    const house = state.towns[0].buildings[site]!
    const model = this.roofs.get(site)
    const ground = this.land.walk(...at),
      reach = radius(house.kind)
    const box = model ? hull.setFromObject(model) : null
    const top = box ? box.max.y : ground + 2.2
    // The nearest water: the well in the market or the shore.
    let water: Point = [at[0] + (homes[0][0] - at[0]) * 0.3, at[1] + (homes[0][1] - at[1]) * 0.3],
      best = 1e9
    for (const b of state.towns[0].buildings)
      if (b?.kind === 'market' && built(b) && dist(b.at, at) < best) {
        best = dist(b.at, at)
        water = b.at
      }
    for (let d = 2; d < Math.min(best, 16); d += 1) {
      let found = false
      for (let k = 0; k < 6 * d && !found; k++) {
        const a = (k / (6 * d)) * tau
        const p: Point = [at[0] + Math.sin(a) * d, at[1] + Math.cos(a) * d]
        if (this.land.zone(...p) === 4) {
          water = p
          found = true
        }
      }
      if (found) break
    }
    const l = Math.max(0.01, dist(at, water)),
      dx = (water[0] - at[0]) / l,
      dz = (water[1] - at[1]) / l
    const from = reach + 0.5,
      to = Math.max(from + 1.5, Math.min(l - 0.7, from + 6))
    const line = [0, 1, 2, 3].map((i): Point => {
      const k = from + ((to - from) * i) / 3,
        side = (i % 2 ? 0.16 : -0.16) * (i ? 1 : 0)
      return [at[0] + dx * k - dz * side, at[1] + dz * k + dx * side]
    })
    return {
      heat: 0,
      at,
      cx: box ? (box.min.x + box.max.x) / 2 : at[0],
      cz: box ? (box.min.z + box.max.z) / 2 : at[1],
      hx: box ? ((box.max.x - box.min.x) / 2) * 0.62 : reach * 0.6,
      hz: box ? ((box.max.z - box.min.z) / 2) * 0.62 : reach * 0.6,
      top,
      eave: ground + (top - ground) * 0.55,
      ground,
      yaw: model?.rotation.y ?? 0,
      line,
      lit: 0,
      out: 0,
      u: Math.random() - 0.5,
      v: Math.random() - 0.5,
      flame: 0,
      smoke: 0,
      spark: 0,
      steam: 0,
    }
  }
  protected burn(r: Burn, t: number) {
    const h = r.heat / 100,
      c = this.clock,
      dt = this.span
    // Big soft flares overlap into a glowing mass where it caught and
    // spread with the heat; small quick tongues leap out of it.
    const spread = 0.3 + 0.7 * h
    for (r.flame += dt * (26 + 60 * h); r.flame >= 1; r.flame--) {
      this.onRoof(r, 0.1, spread)
      const tongue = Math.random() < 0.35
      push[0] = (Math.random() - 0.5) * 0.15
      push[1] = tongue ? 1.6 + h + Math.random() * 0.5 : 0.7 + 0.5 * h
      push[2] = (Math.random() - 0.5) * 0.15
      const size = tongue ? 0.16 + 0.12 * h : (0.4 + 0.45 * h) * (0.7 + 0.6 * Math.random())
      this.fumes.puff(
        c,
        ember.x,
        ember.y,
        ember.z,
        push,
        tongue ? 0.45 : 0.5 + Math.random() * 0.3,
        size,
        size * (tongue ? 0.2 : 0.45),
        flames[tongue ? 0 : 1 + ((Math.random() * 2) | 0)],
        tongue ? 0.9 : 0.5,
        true,
        1.2
      )
    }
    // Smoke, dark by day and lit from below by the fire at night.
    const lit = this.night > 0.3
    for (r.smoke += dt * (1.5 + 4 * h); r.smoke >= 1; r.smoke--) {
      this.onRoof(r)
      push[0] = push[2] = 0
      push[1] = 0.6 + 0.4 * h
      this.fumes.puff(
        c,
        ember.x,
        r.top + 0.1,
        ember.z,
        push,
        4 + Math.random() * 2,
        0.5 + 0.4 * h,
        1.8 + 1.6 * h,
        lit
          ? [0x6a4a3a, 0x5a4438, 0x4a3a32][(Math.random() * 3) | 0]
          : [0x1c1916, 0x2b2622, 0x3a342e][(Math.random() * 3) | 0],
        lit ? 0.6 : 0.85,
        false,
        0.5,
        0.45,
        lit
      )
    }
    for (r.spark += dt * (3 + 12 * h); r.spark >= 1; r.spark--) {
      this.onRoof(r)
      push[0] = (Math.random() - 0.5) * 1.2
      push[1] = 1.6 + Math.random() * 1.2
      push[2] = (Math.random() - 0.5) * 1.2
      this.fumes.puff(c, ember.x, ember.y + 0.2, ember.z, push, 1.4, 0.035, 0.02, 0xffc56a, 1, true, 0.5, 0.6)
    }
    // The fire lights up the yard, flickering, at night much more.
    const flick = 0.8 + 0.2 * Math.sin(c * 13 + r.cx) * Math.sin(c * 7.3 + r.cz)
    if (this.night > 0.3) {
      this.pool(r.cx, r.cz, (4 + 4 * h) * flick)
    }
    // Neighbours pass pails from the water, the first throws them.
    const [a, , , z] = r.line,
      along = Math.atan2(z[0] - a[0], z[1] - a[1])
    r.line.forEach((p, i) => {
      this.who = personKey(Group.worker, 7000 + i)
      if (i === 0) {
        this.wield = this.douse(r, 91)
        this.draw(p, Math.atan2(r.cx - p[0], r.cz - p[1]), t, 0, 60, undefined, undefined, 0, this.workwear)
        return
      }
      this.wield = () => {
        const ph = c * 2.2 - i * 0.9
        const g: V3 = [0.18 * Math.cos(ph), 0.44 + 0.04 * Math.abs(Math.sin(ph)), 0.2]
        this.war.pail.emit(g[0], g[1], g[2] + 0.02)
        return [
          [g[0] + 0.06, g[1], g[2]],
          [g[0] - 0.06, g[1], g[2]],
        ]
      }
      this.draw(p, along - Math.PI / 2, t, 0, 60 + i * 3, undefined, undefined, 0, this.workwear)
    })
  }
  /** After the fire: black rafters, soot and steam while the work rests. */
  protected charred(r: Burn) {
    const s = clamp(Math.min(r.hx, r.hz) / 0.55, 0.6, 1.8)
    frame(r.cx, r.top - 0.32 * s, r.cz, r.yaw, s)
    this.war.rafters.emit()
    for (r.steam += this.span * 2.5; r.steam >= 1; r.steam--) {
      this.onRoof(r)
      push[0] = push[2] = 0
      push[1] = 0.35
      const soot = Math.random() < 0.3
      this.fumes.puff(
        this.clock,
        ember.x,
        ember.y,
        ember.z,
        push,
        soot ? 4 : 3,
        0.2,
        soot ? 0.7 : 1.1,
        soot ? 0x2a2420 : 0xe8e6e0,
        soot ? 0.5 : 0.45,
        false,
        0.6,
        0.3
      )
    }
  }
  /** An ox cart with its pennon, wheels turning over `walked` metres. */
  protected oxcart(pennon: number, at: Point, yaw: number, walked: number, gait: number, t: number) {
    const h = this.hitch
    if (!h) return undefined
    let w = this.wains.get(pennon)
    if (!w) {
      const k = M.wagon(pennon)
      this.wains.set(
        pennon,
        (w = { cart: this.make(k.cart, 2), sacks: this.make(k.sacks, 2), yoke: this.make(k.yoke, 2) })
      )
    }
    const sx = Math.sin(yaw),
      sz = Math.cos(yaw)
    const front: Point = [at[0] + M.ox * sx, at[1] + M.ox * sz]
    const y = this.land.walk(...at),
      fy = this.land.walk(...front)
    const pitch = Math.atan2(y - fy, M.ox)
    frame(at[0], y + 0.022, at[1], yaw, 1, pitch)
    this.shadow.emit(0, 0.026, 0, 0, 0, 0, 1.66, 1, 1.56)
    w.cart.emit()
    w.yoke.emit()
    for (const i of [-1, 1]) h.rim.emit(0.475 * i, wheelRadius, 0, walked / wheelRadius, i < 0 ? Math.PI : 0)
    const near = (this.eye.x - at[0]) ** 2 + (this.eye.z - at[1]) ** 2 < this.finery
    this.fauna.ox(front[0], fy + 0.014, front[1], yaw, walked, gait, near, t)
    // Leave the frame of the cart for the load.
    frame(at[0], y + 0.022, at[1], yaw, 1, pitch)
    return w
  }
  /** The cask merchant's wagon at the gate, and its lively barrels. */
  protected casks(state: State, t: number) {
    const p = state.realm?.plots?.current
    if (p?.kind === 'casks' && p.step === 'asking') {
      if (this.wain?.id !== p.id)
        this.wain = {
          id: p.id,
          at: this.clear(state, p.at),
          yaw: Math.atan2(-1.4, -3),
          tell: p.clue === 0 || p.clue === 6,
          opened: 0,
        }
    } else if (this.wain) {
      const ours = p?.kind === 'casks' && p.id === this.wain.id
      if (ours && p.step === 'busy' && p.men.length && !this.wain.opened) this.wain.opened = this.clock
      if (!this.wain.opened && !ours) this.wain = null
      else if (this.wain.opened && this.clock - this.wain.opened > 45) this.wain = null
    }
    const w = this.wain
    if (!w || (this.eye.x - w.at[0]) ** 2 + (this.eye.z - w.at[1]) ** 2 > this.range) return
    if (!this.oxcart(0x8a7b5c, w.at, w.yaw, 0, 0, t)) return
    // A barrel rocks now and then. Only when the story gives it away does
    // a lid lift on a pair of eyes, and then more often.
    const period = w.tell ? 4.2 : 17
    const c = (this.clock + w.id * 1.7) / period,
      k = Math.floor(c),
      into = (c - k) * period
    // Eight stand on the bed, four on top of them, where they can be seen.
    const pick = 8 + ((k * 3 + 1) % 4),
      peek = w.tell && k % 2 === 0
    const lip = M.cask
    for (let j = 0; j < 12; j++) {
      const up = j >= 8,
        x = j % 2 ? 0.14 : -0.14,
        z = up ? (j < 10 ? -0.15 : 0.15) : -0.45 + (j >> 1) * 0.3,
        y = 0.42 + (up ? lip : 0)
      if (w.opened) {
        this.war.unshut.emit(x, y, z)
        // The lids fly off one after the other and stay where they fall.
        const a = this.clock - w.opened - j * 0.07,
          f = clamp(a / 0.7),
          side = x > 0 ? 1 : -1
        const gx = x + side * (0.6 + ((j * 0.37) % 0.5)),
          gz = z + (((j * 0.61) % 0.6) - 0.3)
        if (a < 0) this.war.lid.emit(x, y + lip, z)
        else
          this.war.lid.emit(
            mix(x, gx, f),
            mix(y + lip, 0.01, f) + 1.1 * f * (1 - f),
            mix(z, gz, f),
            f * (3 + j),
            0,
            f * (1.4 + j * 0.3) * (f < 1 ? 1 : 0.2)
          )
      } else if (j === pick && into < 1.3) {
        if (peek) {
          const lift = 0.1 * Math.sin(clamp(into / 1.3) * Math.PI)
          this.war.unshut.emit(x, y, z)
          this.war.peek.emit(x, y + lip - 0.01 + lift * 0.6, z)
          this.war.lid.emit(x, y + lip + lift, z, 0.25 * lift * 10)
        } else {
          const rock = 0.1 * Math.sin(into * 14) * (1 - into / 1.3)
          this.war.shut.emit(x, y, z, rock, 0, rock * 0.6)
        }
      } else this.war.shut.emit(x, y, z)
    }
    if (w.opened) return
    const sx = Math.sin(w.yaw),
      sz = Math.cos(w.yaw)
    this.who = personKey(Group.driver, 9100 + w.id)
    this.mime = Math.sin(t * 0.7) > 0.2 ? 'talk' : undefined
    this.draw(
      [w.at[0] + 0.75 * sz + 0.9 * sx, w.at[1] - 0.75 * sx + 0.9 * sz],
      w.yaw,
      t,
      0,
      41,
      undefined,
      undefined,
      0,
      this.workwear
    )
  }
  /** The nearest spot by the gate where a cart fits between the houses. */
  protected clear(state: State, at: Point): Point {
    let best = at,
      room = -1e9
    for (let d = 0; d < 7; d += 0.5)
      for (let k = 0, n = d ? Math.ceil(d * 6) : 1; k < n; k++) {
        const a = (k / n) * tau
        const p: Point = [at[0] + Math.sin(a) * d, at[1] + Math.cos(a) * d]
        if (this.land.zone(...p) === 4) continue
        let gap = 1.2 - d * 0.15
        for (const b of state.towns[0].buildings)
          if (b) gap = Math.min(gap, dist(b.at, p) - radius(b.kind) - (b.kind === 'farm' ? 3 : 0))
        for (const u of state.squads) if (u.hp > 0) gap = Math.min(gap, dist(u.at, p) - 1.6)
        if (gap > room + 0.05) {
          room = gap
          best = p
        }
      }
    return best
  }
  /** The kidnapped master builder, tied to a stump in the robbers' camp. */
  protected hostage(state: State, t: number) {
    const p = state.realm?.plots?.current
    if (p?.kind !== 'hostage') return
    const r = state.realm!
    if ((this.eye.x - p.at[0]) ** 2 + (this.eye.z - p.at[1]) ** 2 > this.range) return
    const who = this.builder(r)
    if (!who) return
    // The guards stand at the fire. He sits a little apart from them.
    let gx = 0,
      gz = 1,
      near = 6
    for (const u of state.squads) {
      const d = dist(u.at, p.at)
      if (u.side !== 0 && u.hp > 0 && d < near) {
        near = d
        gx = d > 0.01 ? (p.at[0] - u.at[0]) / d : 0.6
        gz = d > 0.01 ? (p.at[1] - u.at[1]) / d : 0.8
      }
    }
    const away = near < 6 ? Math.max(0, 2.6 - near) : 0
    const at: Point = this.seat
    at[0] = p.at[0] + gx * away
    at[1] = p.at[1] + gz * away
    const huts = p.place !== null ? (this.land.march?.places[p.place]?.at ?? at) : at
    const face = Math.atan2(huts[0] - at[0], huts[1] - at[1]) + 0.5
    frame(at[0], this.land.walk(...at), at[1], face)
    this.war.stump.emit(0, 0, -0.03)
    // He has opinions about every hut. He points them out with his rule.
    this.seated = true
    this.wield = (_, breathing) => {
      this.war.bonds.emit()
      const wave = Math.sin(t * 2.3),
        g: V3 = [0.17, 0.5 + 0.06 * wave + 0.01 * breathing, 0.24 + 0.04 * Math.sin(t * 1.7)]
      this.war.rule.emit(g[0], g[1], g[2], -0.35 + 0.25 * wave, -0.5, 0)
      return [g, [-0.18, 0.48 + 0.09 * Math.max(0, Math.sin(t * 1.9 + 1)), 0.2]]
    }
    this.who = personKey(Group.worker, 990)
    this.draw(at, face, t, 0, who.n, undefined, undefined, 0, who.w, 1.04)
    // The bandit next to him has heard enough.
    const sx = Math.sin(face),
      sz = Math.cos(face)
    this.wield = () => [
      [0.1, 0.87, 0.01],
      [-0.1, 0.87, 0.01],
    ]
    this.stoop = 0.06
    this.who = personKey(Group.worker, 991)
    this.draw(
      [at[0] - 0.8 * sz - 0.35 * sx, at[1] + 0.8 * sx - 0.35 * sz],
      face + 0.9,
      t,
      0,
      7,
      undefined,
      undefined,
      0,
      this.outfit('spear', night)
    )
  }
}
