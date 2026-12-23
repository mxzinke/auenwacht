import { type State, type Point, type Building, clamp, dist, mix, built, radius, type Kind } from '../../state'
import { project } from '../streets'
import { heralds } from '../liveries'
import * as S from '../smocks'
import { Group, personKey } from '../../folk/roster'
import { smooth } from '../random'
import { crew, mason, type Pose } from '../masons'
import { plot, progress } from '../rising'
import { facing } from '../buildingPlan'
import { type Wardrobe, frame } from './parts'
import { type Tool, type V3, door, lerp3, shown, stance, trades } from './common'
import { Troops } from './troops'

/** Work at the buildings: craftsmen at their trade, carriers with supplies,
 * the masons on a site and the master builder. */
export abstract class Labour extends Troops {
  /** The enemy's supply cart rolling towards his camp. */
  protected supplies(state: State, t: number) {
    const c = state.realm?.plots?.convoy
    if (!c) {
      this.train = null
      return
    }
    const next = c.road[0]
    let p = this.train
    if (!p)
      p = this.train = {
        at: [c.at[0], c.at[1]],
        yaw: next ? Math.atan2(next[0] - c.at[0], next[1] - c.at[1]) : 0,
        walked: 0,
        speed: 0,
      }
    const d = dist(p.at, c.at),
      k = d > 3 ? 1 : 1 - Math.exp(-this.span * 4)
    const moved = d > 3 ? 0 : d * k
    p.at[0] = mix(p.at[0], c.at[0], k)
    p.at[1] = mix(p.at[1], c.at[1], k)
    p.walked += moved
    p.speed = mix(p.speed, moved / Math.max(this.span, 0.001), 1 - Math.exp(-this.span * 3))
    if (d > 0.02) {
      const aim = Math.atan2(c.at[0] - p.at[0], c.at[1] - p.at[1])
      p.yaw += Math.atan2(Math.sin(aim - p.yaw), Math.cos(aim - p.yaw)) * (1 - Math.exp(-this.span * 5))
    }
    if ((this.eye.x - p.at[0]) ** 2 + (this.eye.z - p.at[1]) ** 2 > this.range) return
    // The guards march where the rules put the convoy. The cart rolls ahead of them.
    const sx = Math.sin(p.yaw),
      sz = Math.cos(p.yaw)
    const at = this.seat
    at[0] = p.at[0] + sx * 2.4
    at[1] = p.at[1] + sz * 2.4
    const gait = clamp(p.speed / 0.5)
    const w = this.oxcart(heralds[2 + c.lord].coat, at, p.yaw, p.walked, gait, t)
    if (!w) return
    w.sacks.emit()
    this.war.sausages.emit()
    this.who = personKey(Group.driver, 9200)
    this.draw([at[0] - 0.643 * sz + 1.693 * sx, at[1] + 0.643 * sx + 1.693 * sz], p.yaw, t, gait, 4)
  }
  /** The workwear of the new trades, whose people work before the house. */
  protected garb(kind: Kind) {
    return trades.has(kind) ? this.workwear : undefined
  }
  /** The work of the new trades in front of their houses: sawing, cutting,
   * stirring, scraping, winding yarn, minding sheep and pouring. */
  protected labour(b: Building, face: number, t: number, n: number, garb: Wardrobe) {
    const c = this.craft,
      r = radius(b.kind),
      beat = t + n * 0.7,
      ground = (p: Point) => this.land.walk(p[0], p[1])
    if ((this.eye.x - b.at[0]) ** 2 + (this.eye.z - b.at[1]) ** 2 > this.range) return
    let at: Point,
      yaw = face + Math.PI
    if (b.kind === 'sawmill') {
      const p = project(b.at, face, 0.95, r + 0.8)
      frame(p[0], ground(p), p[1], face)
      c.horse.emit()
      const stroke = Math.sin(beat * 5.2)
      this.wield = () => {
        const g: V3 = [0.05, 0.6, 0.16 + 0.11 * stroke]
        c.saw.emit(g[0], g[1], g[2], 0.06)
        return [g, [-0.17, 0.56, 0.32]]
      }
      this.stoop = 0.22
      // On the side of the log away from the house.
      const near = project(p, face, 0.3, 0.55),
        far = project(p, face, 0.3, -0.55),
        out = dist(near, b.at) > dist(far, b.at)
      at = out ? near : far
      yaw = out ? face + Math.PI : face
    } else if (b.kind === 'brewery') {
      const p = project(b.at, face, -0.85, r + 0.75)
      frame(p[0], ground(p), p[1], face)
      c.vat.emit()
      const a = beat * 1.6,
        x = 0.02 + 0.07 * Math.cos(a),
        z = 0.34 + 0.06 * Math.sin(a)
      this.wield = () => {
        c.paddle.emit(x, 0.78, z, -0.5, 0, 0.12 * Math.cos(a))
        return [
          [x + 0.03, 0.8, z],
          [x - 0.02, 0.64, z + 0.08],
        ]
      }
      this.stoop = 0.1
      at = project(p, face, 0, 0.62)
    } else if (b.kind === 'tannery') {
      const p = project(b.at, face, 0.9, r + 0.65),
        side = face + Math.PI / 2
      frame(p[0], ground(p), p[1], side)
      c.beam.emit()
      const s = 0.5 + 0.5 * Math.sin(beat * 2.4),
        y = 0.6 - 0.14 * s,
        z = 0.26 + 0.2 * s
      this.wield = () => {
        c.scraper.emit(0, y, z, 0.55)
        return [
          [0.14, y, z],
          [-0.14, y, z],
        ]
      }
      this.stoop = 0.28
      yaw = side
      at = project(p, side, 0, -0.3)
    } else if (b.kind === 'weaver') {
      const p = project(b.at, face, -0.9, r + 0.5)
      frame(p[0], ground(p), p[1], face)
      this.props.bench.emit()
      const q = project(p, face, 0.62, 0.05)
      frame(q[0], ground(q), q[1], face)
      c.skeins.emit()
      const a = beat * 3.1
      this.wield = () => {
        c.yarn.emit(-0.06, 0.48, 0.24)
        return [
          [0.03 + 0.05 * Math.cos(a), 0.5 + 0.05 * Math.sin(a), 0.26],
          [-0.06, 0.48, 0.24],
        ]
      }
      this.seated = true
      // on the bench, wherever the slope puts her feet
      this.perch = ground(p)
      yaw = face
      at = project(p, face, -0.21, 0.02)
    } else if (b.kind === 'vineyard' || b.kind === 'hops') {
      // Along the rows, stopping at every stock.
      const a = face + 0.7 * Math.sin(t * 0.045 + n)
      at = project(b.at, a, 0, r * 0.8)
      yaw = a + 0.6
      const snip = Math.sin(beat * 3.3),
        vine = b.kind === 'vineyard'
      this.wield = () => {
        if (vine) this.goods[S.Load.Grapes - S.Load.Boards].emit()
        const g: V3 = [0.08 + 0.03 * snip, 0.5 + 0.03 * snip, 0.3]
        c.knife.emit(g[0], g[1], g[2], 1.2 + 0.3 * snip)
        return [g, [-0.1, 0.62, 0.33]]
      }
      this.stoop = 0.3
    } else if (b.kind === 'sheepfold') {
      const a = face + 0.5 * Math.sin(t * 0.07 + n)
      at = project(b.at, a, 0.4, r + 0.7)
      yaw = a + 0.4 * Math.sin(t * 0.23 + n)
      this.wield = () => {
        const g: V3 = [0.19, 0.56, 0.2]
        c.crook.emit(g[0], g[1], g[2], 0.08)
        return [g, null]
      }
      this.mime = Math.sin(t * 0.19 + n) > 0.6 ? 'think' : undefined
    } else if (b.kind === 'tavern') {
      // The host waits in the door with a full jug and greets whoever comes.
      at = project(b.at, face, 0.6, r + 0.45)
      yaw = face + 0.3 * Math.sin(t * 0.21 + n)
      if (this.tapping)
        for (let j = 0; j < 3; j++) {
          const v = this.visitor(b, j, t)
          if (!v || dist(v.p, at) > 1.7) continue
          yaw = Math.atan2(v.p[0] - at[0], v.p[1] - at[1])
          this.mime = 'talk'
        }
      const lift = Math.max(0, Math.sin(beat * 0.6)) ** 3
      this.wield = () => {
        const g: V3 = [0.17, 0.42 + 0.2 * lift, 0.12 + 0.18 * lift]
        c.jug.emit(g[0], g[1], g[2])
        return [g, null]
      }
    } else return
    this.draw(at, yaw, t, 0, n, undefined, undefined, 0, garb)
  }
  /** The masons on a building site, each where masons.ts puts him at this
   * moment of the build: body, hands, tool and load from his task. */
  protected builders(b: Building, side: number, i: number, t: number, subtick: number, n0: number) {
    if ((this.eye.x - b.at[0]) ** 2 + (this.eye.z - b.at[1]) ** 2 > this.range) return
    if (b.waits) return
    const done = clamp(progress(b) + subtick / Math.max(1, b.duration))
    const yaw = facing(b, i, side)
    const floor = this.land.y(b.at[0], b.at[1]) + 0.035
    const c = Math.cos(yaw),
      s = Math.sin(yaw)
    // Where the one who walked here came onto the site, in the house's frame.
    const road = this.steps[side]?.[i]
    const end = road?.length ? road[road.length - 1] : undefined
    const entry: [number, number] | undefined = end && [
      c * (end[0] - b.at[0]) - s * (end[1] - b.at[1]),
      s * (end[0] - b.at[0]) + c * (end[1] - b.at[1]),
    ]
    const p = plot(b.kind)
    // The sawhorse with its log stands at the back of every site.
    const horse = project(b.at, yaw, p.horse[0], p.horse[1])
    frame(horse[0], this.land.walk(horse[0], horse[1]), horse[1], yaw)
    this.craft.horse.emit()
    for (let j = 0; j < crew(b.kind); j++) {
      const q = mason(b, i, j, done, entry)
      const at = project(b.at, yaw, q.x, q.z)
      const n = n0 + j * 4
      const height = q.perched ? floor + q.y : this.land.walk(at[0], at[1])
      if (!this.group.figure(at[0], height + 0.55, at[1], 1.6)) continue
      if (q.perched) this.perch = floor + q.y
      this.who = j === 0 ? personKey(Group.worker, side * 1000 + i) : 0
      // The swing follows masons.ts (q.n), so hearing.ts strikes with it.
      const tool = this.work(q, t, q.n)
      this.draw(
        at,
        yaw + q.yaw,
        t,
        q.pace,
        n,
        undefined,
        undefined,
        0,
        undefined,
        1,
        0,
        tool,
        q.task === 'walk' ? q.travelled : undefined
      )
    }
  }
  /** Body and hands for a task. Sets stoop, crouch, gaze and the wield for
   * the next figure; returns a tool the figure code holds by itself. */
  protected work(q: Pose, t: number, n: number): Tool | undefined {
    const T = this.tools!
    const k = smooth(clamp(q.since / 0.35))
    const now = stance(q.task, q, t, n),
      was = k < 1 ? stance(q.before, { ...q, since: 99, length: 1 }, t, n) : now
    this.stoop = mix(was.stoop, now.stoop, k)
    this.crouch = mix(was.crouch, now.crouch, k)
    this.gaze = mix(was.gaze, now.gaze, k)
    if (q.task === 'climb') this.climbing = q.rungs
    if (q.task === 'measure') return 'measure'
    if (q.task === 'look') {
      this.mime = Math.sin(t * 0.3 + n) > 0.2 ? 'hips' : 'think'
      return undefined
    }
    const load = shown(q)
    if (q.task === 'walk' && load === 'none' && q.tool === 'none') return undefined
    const lw = (x: number, y: number, z: number, lean: number, drop: number): V3 => {
      // From the figure's own upright frame into the leaned one the hands use.
      const h = y + drop - 0.458,
        cl = Math.cos(lean),
        sl = Math.sin(lean)
      return [x, h * cl + z * sl + 0.458, -h * sl + z * cl]
    }
    this.wield = (_strike, _breathing, advance, lean, drop) => {
      const target = (v: V3 | null) => v && lw(v[0], v[1], v[2], lean, drop)
      let right = now.right,
        left = now.left
      if (k < 1) {
        right = right && was.right ? lerp3(was.right, right, k) : right
        left = left && was.left ? lerp3(was.left, left, k) : left
      }
      // Walking with nothing but a tool: the arms swing, the tool in the right hand.
      if (q.task === 'walk' && load === 'none') right = [0.173, 0.388, 0.041 - 0.118 * advance]
      const r = target(right),
        l = target(left)
      // Loads sit between the hands or on the shoulder.
      if (load === 'stone' && r && l && (q.task !== 'climb' || !l)) {
        const m = lerp3(r, l, 0.5)
        T.block.emit(m[0], m[1] + 0.02, m[2] + 0.03, -lean)
      } else if (load === 'stone' && l) T.block.emit(l[0] + 0.02, l[1] + 0.08, l[2] - 0.03, -lean)
      if (load === 'beam' && r) {
        const across =
          q.task === 'lift' || q.task === 'set' ? 1 - smooth(clamp(Math.abs(q.since / q.length - 0.5) * 4 - 0.6)) : 0
        T.beam.emit(r[0] - 0.03, r[1] + 0.06, r[2] - 0.08, -lean, (Math.PI / 2) * across)
      }
      if (load === 'shingles' && l) T.shingles.emit(l[0] + 0.03, l[1] + 0.07, l[2] - 0.04, -lean)
      if (load === 'bucket' && r) T.mortar.emit(r[0], r[1], r[2], -lean)
      if (r && load !== 'beam' && load !== 'bucket') {
        const swing = Math.max(0, Math.sin(t * 4.8 + n)) ** 0.45
        const held = q.task === 'climb' ? 'none' : q.tool
        if (held === 'hammer' || held === 'mallet') {
          const striking = q.task === 'tap' || q.task === 'peg' || q.task === 'nail'
          const rx = striking ? (q.task === 'nail' ? 1.35 : 1.75) - 1.9 * swing : 0.35
          ;(held === 'hammer' ? T.hammer : T.mallet).emit(r[0], r[1], r[2], rx - lean)
        } else if (held === 'trowel') T.trowel.emit(r[0], r[1], r[2], 1.2 - lean)
        else if (held === 'axe')
          this.gear.axe.emit(r[0], r[1], r[2], (q.task === 'hew' ? 1.9 - 2.2 * swing : 0.3) - lean)
        else if (held === 'saw') this.craft.saw.emit(r[0], r[1], r[2], 0.06 - lean * 0.3)
        else if (held === 'hoe') this.craft.paddle.emit(r[0], r[1], r[2], -0.75 - lean)
        if (q.task === 'peg' && l) T.peg.emit(l[0], l[1], l[2], -lean)
      }
      return [r, l]
    }
    return undefined
  }
  /** A guest on the way into the tavern or home again, from the time alone.
   * Each of three comes, stays inside for a while and leaves. */
  protected visitor(b: Building, j: number, t: number) {
    const period = 64,
      seed = Math.abs(b.at[0] * 3.1 + b.at[1] * 7.3) % period
    const u = ((t + seed + (j * period) / 3) / period) % 1
    if (u >= 0.16 && u <= 0.84) return null
    const face = door(b),
      r = radius(b.kind)
    const step = project(b.at, face, 0.12 * (j - 1), r + 0.15),
      away = project(b.at, face, (j === 1 ? -1 : 1) * (1.3 + 0.5 * j), r + 4.2)
    const coming = u < 0.16,
      d = coming ? u / 0.16 : (u - 0.84) / 0.16
    const from = coming ? away : step,
      to = coming ? step : away
    return {
      p: [mix(from[0], to[0], d), mix(from[1], to[1], d)] as Point,
      yaw: Math.atan2(to[0] - from[0], to[1] - from[1]),
      walked: d * dist(from, to),
    }
  }
  protected master(state: State, t: number) {
    const r = state.realm!
    if (r.plots?.current?.kind === 'hostage') return
    const who = this.builder(r)
    if (!who) return
    const i = state.towns[0].buildings.findIndex(
      b =>
        b &&
        (b.kind === 'church' || b.kind === 'minster' || b.kind === 'castle') &&
        (!built(b) || b.masons > 0) &&
        (b.kind !== 'castle' || b.masons > 0)
    )
    const b = state.towns[0].buildings[i]
    if (!b) return
    const { n, w } = who
    const face = b.bearing ?? 0
    const at = project(b.at, face, radius(b.kind) * 0.7, radius(b.kind) + 0.9)
    const look = 0.4 * Math.sin(t * 0.21)
    this.who = personKey(Group.worker, 900 + i)
    this.mime = Math.sin(t * 0.17) > 0.55 ? 'think' : undefined
    this.draw(
      at,
      face + Math.PI + look,
      t,
      0,
      n,
      undefined,
      undefined,
      0,
      w,
      1.04,
      0,
      Math.sin(t * 0.05) > 0 ? 'plan' : 'measure'
    )
  }
}
