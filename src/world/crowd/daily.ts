import * as T from 'three'
import { type Building, type Point, clamp, mix, radius } from '../../state'
import { project } from '../streets'
import { Group, personKey } from '../../folk/roster'
import { smooth } from '../random'
import type { Land } from '../land'
import { tackle } from '../implements'
import { FIELD, YEAR, fieldOf, front, share, type Work } from '../fieldyear'
import { type Gear, type Hold, type Pose, type Workshop, doing, postures, rounds, smithing } from '../labours'
import { type Step, follow, shift } from '../routine'
import { type Part, type Wardrobe, frame } from './parts'
import { type V3, door, lerp3 } from './common'
import { Feasts } from './feasts'

/** The working day by the kit in routine.ts: every trade walks its round of
 * steps, and the farm's people work its field through the year in the same
 * order in which the meadow shader turns the earth and cuts the corn. */

const upright: Pose = { stoop: 0, crouch: 0, gaze: 0, right: null, left: null }
/** Seconds of a year at the speed of the rules. */
const YEAR_SECONDS = 960
/** Ahead of the share: the ox; behind it: the ploughman's feet. */
const OX = 1.95,
  MAN = 1.0
/** A loop on the headland: out beyond the field, round, back into the next pass. */
const OUT = 1.45,
  LOOP = 0.45
/** Hoeing until the corn closes over the rows. */
const HOED = 0.38
const ahead = new T.Vector3()
/** A smithy without an anvil. */
const cold = smithing(null)

export abstract class Daily extends Feasts {
  protected tack: Record<keyof ReturnType<typeof tackle>, Part>
  /** Frost by the season or the sky (people.ts). */
  protected chill = false
  /** Where the anvils of the smithies stand, by the place of the house; null
   * where there was no room for one (world.ts). */
  readonly anvils = new Map<string, readonly number[] | null>()
  private readonly smithies = new WeakMap<object, Workshop>()
  private smithy(b: Building) {
    const at = this.anvils.get(b.at.join())
    if (at === undefined) return rounds.smithy!
    if (at === null) return cold
    let shop = this.smithies.get(at)
    if (!shop) this.smithies.set(at, (shop = smithing([at[0], at[2]])))
    return shop
  }
  constructor(land: Land, mat: T.Material, plume: T.Texture, envoyTicks: number) {
    super(land, mat, plume, envoyTicks)
    this.tack = Object.fromEntries(
      Object.entries(tackle()).map(([k, kit]) => [k, this.make(kit, 12)])
    ) as typeof this.tack
  }
  private part(g: Gear | string): Part {
    switch (g) {
      case 'horse':
      case 'vat':
      case 'beam':
      case 'skeins':
        return this.craft[g]
      case 'bench':
        return this.props.bench
      case 'boards':
        return this.goods[0]
      case 'cask':
        return this.war.cask
      case 'axe':
      case 'hammer':
      case 'pick':
      case 'sickle':
        return this.gear[g]
      case 'saw':
      case 'paddle':
      case 'knife':
      case 'crook':
      case 'scraper':
      case 'jug':
      case 'loaf':
        return this.craft[g]
      case 'mallet':
      case 'trowel':
        return this.tools![g]
      case 'pail':
        return this.war.pail
      default:
        return this.tack[g as keyof typeof this.tack]
    }
  }
  /** Tools and loads of a posture, in the leaned frame of the body. */
  private hold(holds: Hold[] | undefined, r: V3 | null, l: V3 | null, lean: number, convert: (v: V3) => V3) {
    for (const h of holds ?? []) {
      if ('two' in h) {
        const a = h.top === 'r' ? r : l,
          b = h.top === 'r' ? l : r
        if (!a || !b) continue
        ahead.set(b[0] - a[0], b[1] - a[1], b[2] - a[2]).normalize()
        this.part(h.two).joint(a[0], a[1], a[2], a[0] + ahead.x, a[1] + ahead.y, a[2] + ahead.z, 1)
      } else if ('one' in h) {
        const at = h.hand === 'r' ? r : l
        if (at) this.part(h.one).emit(at[0], at[1], at[2], (h.rx ?? 0) - lean, h.ry ?? 0, h.rz ?? 0)
      } else {
        const p = convert(h.at)
        this.part(h.prop).emit(p[0], p[1], p[2], (h.rx ?? 0) - lean, h.ry ?? 0, h.rz ?? 0, h.s ?? 1)
      }
    }
  }
  /** Put a body to work for the next figure: stoop and hands, the tools in
   * them and what flies off the work. Far away only the stoop remains. */
  protected act(pose: Pose, at: Point, yaw: number, near: boolean) {
    this.stoop = pose.stoop
    this.crouch = pose.crouch
    this.gaze = pose.gaze
    this.mime = pose.mime
    if (pose.seated) {
      this.seated = true
      this.perch = this.land.walk(at[0], at[1])
    }
    if (!near) return
    if (pose.spray && this.every(5, at[0])) this.spray(pose.spray, at, yaw, pose.right)
    if (!pose.right && !pose.left && !pose.hold) return
    this.wield = (_strike, _breathing, _advance, lean, drop) => {
      // From the upright frame of the figure into the leaned one the hands use.
      const convert = ([x, y, z]: V3): V3 => {
        const h = y + drop - 0.458,
          c = Math.cos(lean),
          s = Math.sin(lean)
        return [x, h * c + z * s + 0.458, -h * s + z * c]
      }
      const r = pose.right && convert(pose.right),
        l = pose.left && convert(pose.left)
      this.hold(pose.hold, r, l, lean, convert)
      return [r, l]
    }
  }
  /** Seed, chips, sparks, steam or dust from the hand or the work. */
  private spray(kind: NonNullable<Pose['spray']>, at: Point, yaw: number, hand: V3 | null) {
    const s = Math.sin(yaw),
      c = Math.cos(yaw)
    const y = this.land.walk(at[0], at[1])
    const hx = hand ? at[0] + s * hand[2] + c * hand[0] : at[0] + s * 0.4,
      hz = hand ? at[1] + c * hand[2] - s * hand[0] : at[1] + c * 0.4
    if (kind === 'steam') {
      this.fumes.steam(this.clock, hx, y + 0.25, hz)
      return
    }
    if (kind === 'sparks') {
      this.fumes.glow(this.clock, hx, y + (hand?.[1] ?? 0.4), hz, 0.06, 0xffb060, 0.8)
      return
    }
    const n = kind === 'seed' ? 4 : 3
    for (let i = 0; i < n; i++) {
      const a = yaw + (kind === 'seed' ? 1.2 : 0) + (Math.random() - 0.5) * 1.4
      const v = kind === 'seed' ? 1.1 : 0.7
      this.chips.push({
        x: hx,
        y: y + (hand?.[1] ?? 0.3),
        z: hz,
        vx: Math.sin(a) * v,
        vy: kind === 'chips' ? 1.4 : 0.6,
        vz: Math.cos(a) * v,
        born: this.clock,
      })
    }
  }
  /** One worker on the round of a workplace. */
  protected perform(
    origin: Point,
    face: number,
    steps: readonly Step[],
    seed: number,
    t: number,
    n: number,
    costume?: Wardrobe,
    lit = false,
    cold = false
  ): Point {
    const m = follow(steps, t, seed),
      s = steps[m.i],
      c = Math.cos(face),
      q = Math.sin(face)
    const at = (x: number, z: number): Point => project(origin, face, x, z)
    if (m.walk >= 0 || s.act === 'by') {
      const w = steps[m.was],
        k = m.walk >= 0 ? m.walk : 1
      const a = w.at,
        b = s.at
      const p = at(mix(a[0], b[0], k), mix(a[1], b[1], k))
      const dx = b[0] - a[0],
        dz = b[1] - a[1]
      let yaw = Math.atan2(c * dx + q * dz, -q * dx + c * dz)
      // Turn out of the last heading and into the next one over a step or
      // two; corners on the way are passed without stopping.
      const out = smooth(clamp((k * m.way) / 0.3)),
        into = smooth(clamp(((1 - k) * m.way) / 0.3))
      if (w.act !== 'by') yaw = turnTo(face + a[2], yaw, out)
      if (s.act !== 'by') yaw = turnTo(face + b[2], yaw, into)
      const floor = mix(w.floor ?? 0, s.floor ?? 0, k)
      if (floor) this.perch = this.land.walk(p[0], p[1]) + floor
      this.lit = lit
      this.draw(p, yaw, t, 1, n, undefined, w.carry, 0, costume, 1, 0, undefined, k * m.way + seed)
      return p
    }
    const p = at(s.at[0], s.at[1])
    // In the frost a break is for warming the hands.
    let pose = postures[cold && s.act === 'rest' ? 'warm' : s.act](m.u, t + seed)
    if (m.since < 0.4) {
      // Ease out of the step before, or out of walking.
      const w = steps[m.was]
      const before = w.at[0] === s.at[0] && w.at[1] === s.at[1] ? postures[w.act](1, t + seed) : upright
      pose = blend(before, pose, smooth(m.since / 0.4))
    }
    const yaw = face + s.at[2] + (pose.turn ?? 0)
    const y = this.land.walk(p[0], p[1]) + (s.floor ?? 0)
    if (!this.group.figure(p[0], y + 0.55, p[1], 1.6)) return p
    this.act(pose, p, yaw, this.near(p))
    if (s.floor && !pose.seated) this.perch = y
    this.lit = lit
    this.draw(p, yaw, t, 0, n, undefined, undefined, 0, costume)
    return p
  }
  /** What the worker of a house does now, for the ear: null at home, at
   * table or under the eaves, undefined for trades without a round. */
  stint(b: Building, t: number, n: number) {
    const shop = b.kind === 'smithy' ? this.smithy(b) : rounds[b.kind]
    if (!shop) return undefined
    if (shift(t, n, shop.hours) !== 'work' || (this.wet > 0.35 && !shop.roofed)) return null
    return doing(shop, t, n * 0.37)
  }
  protected near(p: Point) {
    return (this.eye.x - p[0]) ** 2 + (this.eye.z - p[1]) ** 2 < this.finery
  }
  /** The round of a trade at its workplace, when the rules have it at work. */
  protected toil(b: Building, face: number, t: number, n: number, garb?: Wardrobe) {
    const shop = b.kind === 'smithy' ? this.smithy(b) : rounds[b.kind]
    if (!shop) return false
    if ((this.eye.x - b.at[0]) ** 2 + (this.eye.z - b.at[1]) ** 2 > this.range) return true
    if (shop.door) face = door(b)
    const when = shift(t, n, shop.hours),
      lit = this.night > 0.55
    // At home after work, in church on Sunday morning.
    if (when === 'off' || when === 'church') return true
    for (const f of shop.fixtures ?? []) {
      const p = project(b.at, face, f.at[0], f.at[1])
      frame(p[0], this.land.walk(p[0], p[1]) + (f.y ?? 0), p[1], face + f.at[2], f.s ?? 1)
      this.part(f.gear).emit()
    }
    let at: Point
    if (when === 'break' || (this.wet > 0.35 && !shop.roofed)) {
      // Bread on the doorstep, or out of the rain under the eaves.
      const eating = when === 'break'
      at = project(b.at, face, 0.55 + (n % 3) * 0.12, radius(b.kind) * (shop.door ? 1 : 0.62) + 0.22)
      this.act(eating ? postures.bread(0, t + n) : postures.look(0, t + n), at, face + 0.4, this.near(at))
      this.lit = lit
      this.draw(at, face + 0.4, t, 0, n, undefined, undefined, 0, garb)
    } else at = this.perform(b.at, face, shop.steps, n * 0.37, t, n, garb, lit, this.chill)
    if (b.kind === 'sheepfold' && this.near(at)) {
      // The dog keeps a little behind and to the side, and catches up in bounds.
      const lag = 0.6 + 0.25 * Math.sin(t * 0.7 + n)
      const yaw = face + Math.sin(t * 0.3 + n) * 1.2
      const x = at[0] - Math.sin(yaw) * lag + Math.cos(yaw) * 0.35,
        z = at[1] - Math.cos(yaw) * lag - Math.sin(yaw) * 0.35
      this.hound(personKey(Group.dog, 7000 + n), x, z, yaw, t, Math.abs(Math.cos(t * 0.7 + n)) * 0.6)
    }
    return true
  }
  protected abstract hound(who: number, x: number, z: number, yaw: number, t: number, pace: number): void

  /** The farm's people on its field: plough, seed, harrow, hoe, scythe,
   * sheaves and the cart, then the flail in the yard and the winter jobs.
   * `farmer` is true while the rules have the farmer himself at work. */
  protected farmstead(b: Building, side: number, i: number, t: number, f: number, n: number, farmer: boolean) {
    const centre = fieldOf(b, side)
    if ((this.eye.x - centre[0]) ** 2 + (this.eye.z - centre[1]) ** 2 > this.range + 60) return
    const owner = side * 1000 + i,
      face = b.bearing ?? side * Math.PI,
      lit = this.night > 0.55
    // Odd seeds dress as women (cast.ts): the farmhand a man, the maid a woman.
    const he = 2 * n + 2,
      she = he + 1
    const hand = personKey(Group.worker, owner, 1),
      maid = personKey(Group.worker, owner, 2),
      boss = personKey(Group.worker, owner)
    const field = (u: number, v: number): Point => [centre[0] + u, centre[1] + v]
    const near = this.near(centre)
    const when = shift(t, owner)
    if (when === 'off' || when === 'church') return
    if (when === 'break') {
      // Bread and the jug at the end of the field.
      for (const [who, k, seed] of [
        [hand, 0, he],
        [maid, 1, she],
        ...(farmer ? [[boss, 2, n] as const] : []),
      ] as const) {
        const at = field(-FIELD.w - 0.4, -0.5 + 0.48 * k)
        const yaw = Math.PI / 2 + 0.3 * (k - 1)
        this.who = who
        this.act(postures.bread(0, t + seed), at, yaw, near)
        this.draw(at, yaw, t, 0, seed, undefined, undefined, 0, who === boss ? undefined : this.workwear)
      }
      return
    }
    const doing = (w: Work) => {
      const k = share(w, f)
      return k >= 0 && k < 1 ? k : -1
    }
    const plough = doing('plough'),
      sow = doing('sow'),
      harrow = doing('harrow'),
      mow = doing('mow'),
      bind = doing('bind'),
      cart = doing('cart')
    if (plough >= 0) {
      const team = this.team(plough)
      const share_ = field(team.plough.u, team.plough.v)
      const ox = field(team.ox.u, team.ox.v),
        man = field(team.man.u, team.man.v)
      const walked = team.walked * 1.0
      const y = this.land.walk(share_[0], share_[1])
      frame(share_[0], y, share_[1], team.plough.yaw, 1, team.lifted ? -0.18 : 0)
      this.tack.plough.emit()
      this.fauna.ox(ox[0], this.land.walk(ox[0], ox[1]) + 0.014, ox[1], team.ox.yaw, walked, 1, near, t)
      // Traces from the yoke along both flanks to the swingletree, a short
      // chain from there to the end of the beam.
      if (near) {
        const oy = this.land.walk(ox[0], ox[1])
        const bar = project(ox, team.ox.yaw, 0, -0.66),
          beam = project(share_, team.plough.yaw, 0, 1.05)
        const line = (a: Point, ay: number, b: Point, by: number) => {
          frame(a[0], ay, a[1], 0)
          this.tack.rope.joint(0, 0, 0, b[0] - a[0], by - ay, b[1] - a[1], 1)
        }
        line(beam, y + 0.55, bar, oy + 0.4)
        for (const s of [-1, 1])
          line(
            project(ox, team.ox.yaw, s * 0.2, -0.66),
            oy + 0.4,
            project(ox, team.ox.yaw, s * 0.19, 0.55),
            oy + 0.68
          )
        frame(bar[0], oy + 0.4, bar[1], team.ox.yaw)
        this.tack.swingle.emit()
      }
      this.who = hand
      this.lit = lit
      if (near) this.act(postures.plough(0, t), man, team.man.yaw, true)
      else this.stoop = 0.34
      this.draw(man, team.man.yaw, t, 1, he, undefined, undefined, 0, this.workwear, 1, 0, undefined, walked)
      if (farmer) {
        const at = project(ox, team.ox.yaw, 0.5, 0.35)
        this.who = boss
        if (near) this.act(postures.lead(0, t), at, team.ox.yaw, true)
        this.draw(at, team.ox.yaw, t, 1, n, undefined, undefined, 0, undefined, 1, 0, undefined, walked + 0.7)
      }
      return
    }
    if (sow >= 0 || harrow >= 0) {
      if (sow >= 0) this.pass(hand, 'sow', sow, centre, t, he, 'sow', 'fill', lit)
      if (harrow >= 0 && near) this.pass(maid, 'harrow', harrow, centre, t, she, 'harrow', 'stand', lit)
      if (farmer && sow >= 0) {
        const w = front(Math.max(0, sow - 0.12), 'sow')
        this.who = boss
        const at = field(w.u * 0.9, w.v - 0.3)
        const k = (t * 0.2 + n) % 1
        const pose = postures.pick(k, t)
        if (near) this.act(pose, at, w.dir * (Math.PI / 2), true)
        this.draw(at, (w.dir * Math.PI) / 2, t, 0, n)
      }
      return
    }
    if (mow >= 0 || bind >= 0) {
      if (mow >= 0) this.pass(hand, 'mow', mow, centre, t, he, 'mow', 'whet', lit)
      if (bind >= 0 && near) this.pass(maid, 'bind', bind, centre, t, she, 'bind', 'rest', lit, -0.32)
      if (farmer && mow >= 0) {
        const w = front(Math.max(0, mow - 0.04), 'mow')
        this.who = boss
        const at = field(w.u - w.dir * 0.4, w.v + 0.2)
        if (near) this.act(postures.rake(0, t + n), at, (w.dir * Math.PI) / 2, true)
        this.draw(at, (w.dir * Math.PI) / 2, t, 0, n)
      }
      return
    }
    if (cart >= 0) {
      this.carting(cart, centre, t, he, hand, maid, lit, near)
      return
    }
    const yard = (f > 0.735 && f < 0.86) || f >= 0.86 || f < YEAR.plough.at[0]
    if (yard) {
      const thresh = f > 0.735 && f < 0.86
      const steps = thresh ? farmRounds.thresh : farmRounds.winter
      this.who = hand
      this.perform(b.at, face, steps, owner * 0.7, t, he, this.workwear, lit, this.chill)
      if (near && thresh) {
        this.who = maid
        this.perform(b.at, face, farmRounds.thresh2, owner * 0.7, t, she, this.workwear, lit)
        // The sheaves spread on the threshing floor.
        for (let k = 0; k < 5; k++) {
          const p = project(b.at, face, -1.85 + (k - 2) * 0.13, 1.05 + 0.05 * Math.sin(k * 2.1))
          frame(p[0], this.land.walk(p[0], p[1]) + 0.04, p[1], face + Math.PI / 2 + 0.2 * Math.sin(k))
          this.tack.sheaf.emit(0, 0, 0, Math.PI / 2)
        }
      }
      if (farmer) {
        this.who = boss
        this.perform(centre, 0, farmRounds.fence, owner * 1.3, t, n, undefined, lit, this.chill)
      }
      return
    }
    // Between seed and harvest. While the corn is young the three hoe the
    // weeds, each a third of the rows, a short step at a time; once it
    // stands high the hand walks the edge to keep the birds off and the
    // farmer looks at the ears.
    if (f < HOED) {
      const k = (f - YEAR.harrow.at[1]) / (HOED - YEAR.harrow.at[1])
      const rows = 8 * (2 * FIELD.w + 0.3)
      for (const [who, i, seed] of [
        [hand, 0, he],
        [maid, 1, she],
        ...(farmer ? [[boss, 2, n] as const] : []),
      ] as const) {
        if (who === maid && !near) continue
        const o = (i + k) / 3
        const w = front(o, 'plough')
        const at = field(w.u, w.v)
        const yaw = (w.dir * Math.PI) / 2
        this.who = who
        this.lit = lit
        if (near) this.act(postures.hoe(0, t + seed), at, yaw, true)
        this.draw(
          at,
          yaw,
          t,
          0.25,
          seed,
          undefined,
          undefined,
          0,
          who === boss ? undefined : this.workwear,
          1,
          0,
          undefined,
          o * rows
        )
      }
      return
    }
    // Up and down the edge at an even pace.
    const reach = FIELD.w - 0.4,
      lap = (t * 0.012 + n * 0.13) % 1,
      along = (lap < 0.5 ? 4 * lap - 1 : 3 - 4 * lap) * reach
    const at = field(along, -FIELD.d - 0.35)
    const yaw = lap < 0.5 ? Math.PI / 2 : -Math.PI / 2
    const crows = Math.sin(t * 0.21 + n) > 0.75
    this.who = hand
    this.lit = lit
    // He shouts and waves at the crows without stopping.
    if (near) this.act(crows ? postures.shoo(0, t + n) : upright, at, yaw, true)
    this.draw(at, yaw, t, 0.6, he, undefined, undefined, 0, this.workwear, 1, 0, undefined, t * 0.048 * reach)
    if (farmer) {
      const corner = field(FIELD.w + 0.3, FIELD.d * 0.4)
      this.who = boss
      if (near) this.act(postures.look(0, t + n), corner, -Math.PI / 2 - 0.3, true)
      this.draw(corner, -Math.PI / 2 - 0.3, t, 0, n)
    }
  }
  /** A worker going along the passes of a piece of field work. At the end of
   * each pass `rest` (whetting, filling) and a short walk into the next. */
  private pass(
    who: number,
    work: Work,
    k: number,
    centre: Point,
    t: number,
    n: number,
    act: string,
    rest: string,
    lit: boolean,
    side = 0
  ) {
    const w = front(k, work)
    let u = w.u - w.dir * (work === 'mow' ? 0.25 : 0),
      v = w.v + side,
      yaw = (w.dir * Math.PI) / 2,
      pace = act === 'sow' || act === 'harrow' ? 1 : 0
    // Binding goes sheaf by sheaf, the other passes in a steady swing.
    let pose = postures[act](act === 'bind' ? ((t + n) / 3.4) % 1 : 0, t + n)
    // The harrow goes straight round; the others stop at the end of the pass.
    const stop = act === 'harrow' ? 0 : 0.6
    if (w.turn > 0) {
      if (w.turn < stop) {
        pose = postures[rest](w.turn / stop, t + n)
        yaw = (-w.dir * Math.PI) / 2
        pace = 0
      } else {
        // Over to the start of the next pass.
        const s = (w.turn - stop) / (1 - stop)
        v = w.v + side + s * w.width
        yaw = 0
        pose = act === 'harrow' ? pose : upright
        pace = 1
      }
    }
    const at: Point = [centre[0] + u, centre[1] + v]
    this.who = who
    this.lit = lit
    const near = this.near(at)
    if (near) this.act(pose, at, yaw, true)
    else this.stoop = pose.stoop
    const walked = (k * YEAR_SECONDS * (YEAR[work].at[1] - YEAR[work].at[0]) * 0.42) % 1000
    this.draw(at, yaw, t, pace, n, undefined, undefined, 0, this.workwear, 1, 0, undefined, pace ? walked : undefined)
    if (!near) return
    if (act === 'harrow') {
      const back = project(at, yaw, 0, -0.75)
      frame(back[0], this.land.walk(back[0], back[1]), back[1], yaw)
      this.tack.harrow.emit()
      const y = this.land.walk(at[0], at[1])
      frame(back[0], y + 0.08, back[1], 0)
      const sh = project(at, yaw, 0.03, 0.17)
      this.tack.rope.joint(0, 0, 0, sh[0] - back[0], 0.5, sh[1] - back[1], 1)
    } else if (act === 'sow' && w.turn > 0) {
      // The seed sack waits on the headland for the cloth to be filled.
      const s = project([centre[0] + w.u, centre[1] + w.v + side], (-w.dir * Math.PI) / 2, 0.05, 0.36)
      frame(s[0], this.land.walk(s[0], s[1]), s[1], 0.4)
      this.part('sack').emit()
    }
  }
  /** Sheaves to the cart: the farmhand forks each stook up as the shader takes
   * it away, the maid draws the hand cart along beside him. */
  private carting(
    k: number,
    centre: Point,
    t: number,
    n: number,
    hand: number,
    maid: number,
    lit: boolean,
    near: boolean
  ) {
    const he = n,
      she = n + 1
    const w = front(k, 'cart')
    const lanes = YEAR.cart.lanes
    // The stooks of this pass and when each goes (nature.ts: three to a pass).
    const span = (YEAR.cart.at[1] - YEAR.cart.at[0]) * YEAR_SECONDS
    let u = -1
    for (const s of [0.16, 0.5, 0.84]) {
      const su = -FIELD.w + 2 * FIELD.w * (w.dir > 0 ? s : 1 - s)
      const a = (su * w.dir + FIELD.w) / (2 * FIELD.w)
      const when = ((w.lane + a * (1 - YEAR.cart.turn)) / lanes) * span
      const now = k * span
      const d = (now - when + 1.1) / 2.2
      if (d >= 0 && d <= 1) u = d
    }
    const pitching = w.turn === 0 && u >= 0
    const yaw = (w.dir * Math.PI) / 2
    const at: Point = [centre[0] + w.u - w.dir * 0.32, centre[1] + w.v - 0.3]
    this.who = hand
    this.lit = lit
    if (near)
      this.act(
        pitching
          ? postures.pitch(u, t)
          : { ...upright, hold: [{ two: 'fork', top: 'r' }], right: [0.12, 0.62, 0.1], left: [0.06, 0.36, 0.2] },
        at,
        yaw,
        true
      )
    this.draw(
      at,
      yaw,
      t,
      pitching ? 0 : 0.6,
      he,
      undefined,
      undefined,
      0,
      this.workwear,
      1,
      0,
      undefined,
      w.u * w.dir
    )
    if (!near) return
    // The cart on the side of the next pass, or of the last one at the far edge.
    const toward = w.lane < lanes - 1 ? 1 : -1
    const cartAt: Point = [centre[0] + w.u + w.dir * 0.1, centre[1] + w.v + toward * 0.5]
    this.who = maid
    this.lit = lit
    this.draw(cartAt, yaw, t, 0.3, she, undefined, 13, 0, this.workwear, 1, 0, undefined, w.u * w.dir)
    const y = this.land.walk(cartAt[0], cartAt[1])
    frame(cartAt[0], y, cartAt[1], yaw)
    this.tack.sheaves.emit(0, 0.36, 0.62, 0, 0, 0, 0.9, 0.3 + 0.9 * clamp(k * lanes - w.lane), 0.36)
  }
  /** The plough team at a share of the ploughing: share, ox and ploughman on
   * the passes, and round a loop on the headland between them. */
  private team(k: number) {
    const { lanes, turn } = YEAR.plough
    const width = (2 * FIELD.d) / lanes,
      pass = 2 * FIELD.w
    const g = width
    const cx = Math.sqrt(Math.max(0.0001, 4 * LOOP * LOOP - (g / 2 + LOOP) ** 2))
    const alpha = Math.atan2(cx, g / 2 + LOOP)
    const bulb = LOOP * (Math.PI + 4 * alpha)
    const loop = 2 * OUT + bulb
    const s0 = Math.min(lanes - 1e-6, Math.max(0, k * lanes))
    const lane = Math.floor(s0),
      s = s0 - lane
    // Distance of the share along this pass and its turn.
    const d = s < 1 - turn ? (s / (1 - turn)) * pass : pass + ((s - (1 - turn)) / turn) * loop
    const at = (d: number) => {
      let l = lane,
        x = d
      if (x > pass + loop) {
        x -= pass + loop
        l++
      }
      const dir = l % 2 ? -1 : 1
      const v = -FIELD.d + (l + 0.5) * width
      if (x <= pass) return { u: dir * (x - FIELD.w), v, yaw: (dir * Math.PI) / 2 }
      const e = x - pass
      if (e <= OUT) return { u: dir * (FIELD.w + e), v, yaw: (dir * Math.PI) / 2 }
      if (e >= OUT + bulb) return { u: dir * (FIELD.w + OUT - (e - OUT - bulb)), v: v + g, yaw: (-dir * Math.PI) / 2 }
      // The bulb: away from the next pass, round, and in.
      const b = (e - OUT) / LOOP
      let bx: number, bz: number, heading: number
      if (b < alpha) {
        bx = LOOP * Math.sin(b)
        bz = -LOOP + LOOP * Math.cos(b)
        heading = -b
      } else if (b < Math.PI + 3 * alpha) {
        const beta = Math.atan2(-Math.cos(alpha), -Math.sin(alpha)) + (b - alpha)
        bx = cx + LOOP * Math.cos(beta)
        bz = g / 2 + LOOP * Math.sin(beta)
        heading = beta + Math.PI / 2
      } else {
        const r = Math.PI + 4 * alpha - b
        bx = LOOP * Math.sin(r)
        bz = g + LOOP - LOOP * Math.cos(r)
        heading = Math.PI + r
      }
      // Heading in the field frame: 0 along +x, turning towards +z.
      const hx = Math.cos(heading) * dir,
        hz = Math.sin(heading)
      return { u: dir * (FIELD.w + OUT + bx), v: v + bz, yaw: Math.atan2(hx, hz) }
    }
    const plough = at(d),
      ox = at(d + OX),
      man = at(d - MAN)
    return { plough, ox, man, walked: lane * (pass + loop) + d, lifted: d > pass + 0.3 && d < pass + loop - 0.3 }
  }
}

/** The farm's own rounds in the frame of the farmhouse: the threshing floor
 * by the door, the chopping block and the fence of the field. */
const farmRounds = {
  thresh: [{ at: [-2.2, 1.05, Math.PI / 2], act: 'thresh', for: 14 }] as Step[],
  thresh2: [
    { at: [-1.5, 1.05, -Math.PI / 2], act: 'thresh', for: 12.4 },
    { at: [-1.5, 1.05, -Math.PI / 2], act: 'rake', for: 3.2 },
  ] as Step[],
  winter: [
    { at: [2.3, 0.2, Math.PI / 2], act: 'chop', for: 9.4 },
    { at: [2.5, -0.7, Math.PI], act: 'stack', for: 2.4 },
    { at: [0.6, 1.5, Math.PI], act: 'stand', for: 1.2, carry: 0 },
    { at: [2.3, 0.2, Math.PI / 2], act: 'rest', for: 2, every: 2 },
  ] as Step[],
  // In the field's frame: posts along both long sides.
  fence: [
    { at: [-2.2, FIELD.d + 0.25, Math.PI], act: 'mend', for: 6 },
    { at: [-0.4, FIELD.d + 0.25, Math.PI], act: 'mend', for: 5 },
    { at: [1.6, FIELD.d + 0.25, Math.PI], act: 'look', for: 2.5 },
    { at: [1.2, -FIELD.d - 0.25, 0], act: 'mend', for: 6 },
    { at: [-1.4, -FIELD.d - 0.25, 0], act: 'mend', for: 5 },
  ] as Step[],
}

/** From heading a towards heading b by k, the short way round. */
function turnTo(a: number, b: number, k: number) {
  return a + Math.atan2(Math.sin(b - a), Math.cos(b - a)) * k
}
function blend(a: Pose, b: Pose, k: number): Pose {
  const hand = (x: V3 | null, y: V3 | null) => (x && y ? lerp3(x, y, k) : k < 0.5 ? x : y)
  return {
    ...b,
    stoop: mix(a.stoop, b.stoop, k),
    crouch: mix(a.crouch, b.crouch, k),
    gaze: mix(a.gaze, b.gaze, k),
    right: hand(a.right, b.right),
    left: hand(a.left, b.left),
    turn: mix(a.turn ?? 0, b.turn ?? 0, k),
  }
}
