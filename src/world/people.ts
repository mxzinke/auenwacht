import * as T from 'three'
import { type State, type Point, clamp, length, segment, dist, built, radius } from '../state'
import type { Aperture } from './stands'
import { furrow } from '../realm'
import { entrance } from './gable'
import { project } from './streets'
import * as S from './smocks'
import { Group, personKey } from '../folk/roster'
import { outfits } from '../folk/outfits'
import { smooth } from './random'
import { frame } from './crowd/parts'
import { beardless, door, doorstep, fetches, freight, labour, settle } from './crowd/common'
import { Daily } from './crowd/daily'
import { yearAt } from './fieldyear'

/** Everyone in the valley, frame by frame: the common day of the townsfolk,
 * neighbours and village life on top of the scenes below (crowd/). */
export class People extends Daily {
  /** Rain from the painter, snow and storms by the rules (`realm.sky`). */
  protected weather(state: State) {
    const r = state.realm,
      sky = r?.sky?.kind
    const falling = sky === 'rain' || sky === 'thunder' || sky === 'snow' || sky === 'blizzard'
    const storm = sky === 'gale' || sky === 'thunder' || sky === 'blizzard'
    this.wet = Math.max(this.rain, falling ? 0.8 : 0, storm ? 0.5 : 0)
    const season = this.land.season.value,
      m = this.land.march
    // Out of doors in spring, summer and early autumn only.
    const late = season === 3 || (season === 2 && !!m && (state.tick % (m.year / 4)) / (m.year / 4) > 0.5)
    const cold = late || sky === 'snow' || sky === 'blizzard'
    this.frost = season === 3 || sky === 'snow' || sky === 'blizzard'
    this.indoors = this.wet > 0.15 || storm || cold || this.night > 0.35
    const meal = m?.borough.meal ?? 450
    this.tapping =
      !!r?.borough.round &&
      this.indoors &&
      ((this.night > 0.08 && this.night < 0.85) || state.tick % meal <= meal * 0.4)
  }
  protected refreshPaths(state: State) {
    // A snapshot is presented several times between simulation ticks.
    if (this.lastSnapshot === state) return
    this.lastSnapshot = state
    const key = state.towns
      .map(t => t.buildings.map(b => (b ? [b.kind, b.bearing, built(b), b.path].join(':') : '')).join(';'))
      .join('|')
    if (key === this.lastPaths) return
    this.lastPaths = key
    this.folk.clear()
    this.dressed.clear()
    this.figures.clear()
    this.wander = []
    this.spots = settle(state)
    this.steps = state.towns.map(t => t.buildings.map(b => (b ? doorstep(b) : [])))
    for (const [s, t] of state.towns.entries()) {
      if (t.buildings.length < 3) continue
      const paths = t.buildings.flatMap((b, i) =>
        b &&
        b.travel > 0 &&
        b.kind !== 'gable' &&
        b.path.length > 1 &&
        built(b) &&
        (!this.land.march || (b.kind !== 'castle' && length(b.path) < 32))
          ? [this.steps[s][i]]
          : []
      )
      if (paths.length < (this.land.march ? 1 : 3)) continue
      for (let i = 0; i < Math.min(16, paths.length + 3); i++) {
        // Never join paths across different depots or through a castle.
        const route = paths[i % paths.length]
        const peers = paths.filter(p => p !== route && dist(p[0], route[0]) < 0.25)
        const path = peers.length ? [...route].reverse().concat(peers[(i + 2) % peers.length].slice(1)) : route
        if (length(path) < 0.6) continue
        this.wander.push({ path, distance: length(path), speed: 1.04 + (i % 4) * 0.164, offset: i * 0.31248 })
      }
    }
  }
  /** A guest whose house has fallen or whose company has gone. */
  protected absent() {
    for (const g of this.roster.guests) if (g.key && g.seen !== this.frameNo) g.key = 0
  }
  protected ring() {
    for (let i = 0; i < 2; i++) {
      const m = this.marks[i],
        key = i ? this.speaker : this.hovered
      const p = key && (i || key !== this.speaker) ? this.roster.find(key) : undefined
      m.visible = !!p
      if (!p) continue
      m.position.set(p.x, p.y + 0.05, p.z)
      m.scale.setScalar(p.height * (0.96 + 0.045 * Math.sin(this.clock * 3.1)))
    }
  }
  protected hound(who: number, x: number, z: number, yaw: number, t: number, pace: number) {
    const g = this.roster.guest(who)
    if (g) {
      g.seen = this.frameNo
      if (this.clock < g.until) {
        x = g.x
        z = g.z
        pace = 0
        yaw = Math.atan2(this.eye.x - x, this.eye.z - z)
        t = this.clock
      } else g.key = 0
    }
    const y = this.land.walk(x, z),
      leap = g?.key ? 0.09 * Math.abs(Math.sin(t * 9)) : 0
    this.roster.add(who, x, y, z, yaw, 0.42, 0)
    if (!this.group.figure(x, y + 0.22, z, 1)) return
    frame(x, y + 0.02, z, yaw)
    this.shadow.emit(0, 0, 0, 0, 0, 0, 0.34, 0.6, 0.72)
    frame(x, y + leap, z, yaw, 0.92, -leap * 2.2)
    this.props.dog.emit()
    this.props.tail.emit(0, 0.317, -0.223, 0.35, 0, 0.62 * Math.sin(t * (g?.key ? 23 : 13)))
    for (const s of [-1, 1])
      for (const e of [-1, 1])
        this.props.paw.emit(s * 0.058, 0.226, e * 0.158, pace * 0.67 * Math.sin(t * 15.5 + (s * e > 0 ? 0 : Math.PI)))
    this.group.endFigure()
  }
  /** Benches, playing children and neighbours with news. Everything is a
   * pure function of time and the houses, so a reload finds them again. */
  protected commons(state: State, t: number) {
    const night = this.night,
      hunted = state.raid || (!!state.realm?.attack && state.realm.attack.arrives <= state.tick)
    for (const s of this.spots) {
      const [x, z] = s.at
      if ((this.eye.x - x) ** 2 + (this.eye.z - z) ** 2 > this.range) continue
      if (s.kind === 'steward') {
        this.who = personKey(Group.steward, s.owner)
        this.lit = night > 0.5
        const look = 0.5 * Math.sin(t * 0.17)
        this.mime = Math.sin(t * 0.13) > 0.1 ? 'think' : undefined
        this.draw(
          s.at,
          s.yaw + look,
          t,
          0,
          8,
          undefined,
          undefined,
          0,
          this.vogt,
          1.07,
          0,
          this.pilgrims ? 'staff' : undefined
        )
      } else if (s.kind === 'bench') {
        frame(x, this.land.walk(x, z), z, s.yaw)
        this.props.bench.emit()
        // The bench fills up when the work is done.
        const evening = night > 0.06 && night < 0.83
        if (hunted || night > 0.83 || this.wet > 0.35 || !(evening || s.owner % 2 === 0)) continue
        this.who = personKey(Group.elder, s.owner)
        this.seated = true
        this.perch = this.land.walk(x, z)
        this.mime = evening && Math.sin(t * 0.31 + s.owner) > 0 ? 'talk' : undefined
        this.draw(
          project(s.at, s.yaw, -0.21, 0.02),
          s.yaw + 0.13,
          t,
          0,
          4 + s.owner,
          undefined,
          undefined,
          0,
          this.elders[0]
        )
        if (!evening) continue
        this.who = personKey(Group.elder, s.owner, 1)
        this.seated = true
        this.perch = this.land.walk(x, z)
        this.mime = Math.sin(t * 0.31 + s.owner) < 0 ? 'talk' : undefined
        this.draw(
          project(s.at, s.yaw, 0.25, 0.02),
          s.yaw - 0.15,
          t,
          0,
          20 + s.owner * 2,
          undefined,
          undefined,
          0,
          undefined
        )
      } else if (s.kind !== 'play') {
        if (hunted || night > 0.62 || (this.wet > 0.35 && s.kind !== 'trader')) continue
        // In the rain the trader keeps under the awning of the first stall.
        const market =
          this.wet > 0.35 && s.kind === 'trader'
            ? state.towns[Math.floor(s.owner / 1000)]?.buildings[s.owner % 1000]
            : undefined
        // Two people take turns: one talks, the other nods or laughs.
        for (let j = 0; j < 2; j++) {
          const side = j * 2 - 1,
            turn = Math.sin(t * 0.43 + s.owner) * side > 0
          // The trader and the monk are at home here, the other one is visiting.
          const host = j === 1 && s.kind !== 'gossip'
          this.who = host ? personKey(Group.worker, s.owner) : personKey(Group.gossip, s.owner, j)
          this.mime = turn ? 'talk' : Math.sin(t * 0.29 + s.owner * 2) > 0.62 ? 'laugh' : j ? 'hips' : 'think'
          let at = project(s.at, s.yaw, side * 0.36, 0),
            yaw = s.yaw - side * 1.571
          if (market) {
            // Behind the counter and just in front of it (see `stall` in houses.ts).
            const face = market.bearing ?? Math.floor(s.owner / 1000) * Math.PI,
              a = -0.54,
              k = host ? 1.92 : 1.12
            at = project(market.at, face, Math.sin(a) * k, Math.cos(a) * k)
            yaw = face + a + (host ? Math.PI : 0)
          }
          this.draw(
            at,
            yaw,
            t,
            0,
            s.look[j],
            undefined,
            undefined,
            0,
            host && s.kind === 'abbey' ? this.pilgrims?.folk[0] : undefined
          )
        }
      } else {
        if (hunted || night > 0.36 || this.wet > 0.35) continue
        // Tag: everyone runs round the same loop, the last one is "it".
        const run = (n: number): Point => {
          const a = t * 1.31 - n * 0.83 + 0.42 * Math.sin(t * 0.7 + n * 1.9)
          return project(s.at, s.yaw, 0.94 * Math.sin(a), 0.44 * Math.sin(a * 2))
        }
        for (let j = 0; j < 3; j++) {
          const a = t * 1.31 - j * 0.83 + 0.42 * Math.sin(t * 0.7 + j * 1.9)
          const p = project(s.at, s.yaw, 0.94 * Math.sin(a), 0.44 * Math.sin(a * 2))
          const dx = 0.94 * (Math.sin(a + 0.04) - Math.sin(a))
          const dz = 0.44 * (Math.sin((a + 0.04) * 2) - Math.sin(a * 2))
          this.who = personKey(Group.child, s.owner, j)
          this.small = true
          this.mime = j === 0 && Math.sin(t * 0.9) > 0.3 ? 'cheer' : undefined
          this.draw(p, s.yaw + Math.atan2(dx, dz), t, 1.16, beardless[(s.owner + j) % 6])
        }
        if (s.look[0]) {
          const p = run(3.4),
            q = run(3.34)
          this.hound(personKey(Group.dog, s.owner), p[0], p[1], Math.atan2(q[0] - p[0], q[1] - p[1]), t, 1)
        }
      }
    }
  }
  protected neighbours(state: State, t: number) {
    for (const { a, b, sites, face, side, pitch } of this.land.lanes) {
      if (segment([this.eye.x, this.eye.z], a, b) ** 2 > Math.min(this.range, 58 ** 2)) continue
      const homes = state.towns[side].buildings
      const people = Math.max(1, Math.floor((sites.length + 1) / 2))
      for (let j = 0; j < people; j++) {
        const i = sites[j * 2],
          house = homes[i],
          next = sites[Math.min(j * 2 + 2, sites.length - 1)]
        if (!house || !built(house) || !house.travel) continue
        const x = pitch * j * 2 + entrance(i)
        const end = Math.min(2 * (j + 1), sites.length - 1) * pitch + entrance(next)
        const walking = i !== next && built(homes[next]!) && homes[next]!.travel > 0
        const phase = (t * 0.83 + i * 0.147) % ((Math.abs(x - end) + 1.62) * 2)
        const back = phase > Math.abs(x - end) + 1.62
        const steps = clamp((phase % (Math.abs(x - end) + 1.62)) - 0.67, 0, Math.abs(x - end))
        const moving = walking && steps > 0 && steps < Math.abs(x - end)
        const u = walking ? (back ? end - steps : x + steps) : x
        const out = walking ? clamp(Math.min(steps, Math.abs(x - end) - steps) / 0.64) : 0
        const v =
          -0.205 +
          ((house.guild || homes[next]?.guild ? 0.56 : 0) + (back ? 0.151 : 0.473)) * out * out * (3 - 2 * out)
        const yaw = face + (moving ? (back ? -1 : 1) * Math.PI * 0.5 : Math.PI - 0.144 * Math.sin(t + i))
        const cargo = (i + j) % 3 === 1 && walking && !back ? 4 : undefined
        this.who = personKey(Group.neighbour, side * 1000 + i)
        this.draw(
          project(a, face, u, v),
          yaw,
          t,
          moving ? 0.87 : 0,
          32 + i,
          undefined,
          cargo,
          0,
          undefined,
          0.98,
          !moving && cargo === undefined ? Math.max(0, Math.sin(t * 0.51 + i)) * 1.41 : 0,
          undefined,
          steps
        )
      }
    }
  }
  protected villageLife(state: State, t: number) {
    const m = this.land.march,
      r = state.realm
    if (!m || !r) return
    const season = this.land.season.value
    for (const { home } of m.nobles.houses) {
      const v = r.visits[home],
        [x, z] = m.places[home].at
      if (!v.known || (this.eye.x - x) ** 2 + (this.eye.z - z) ** 2 > this.range + 1500) continue
      const danger = r.attack?.place === home && r.attack.arrives <= state.tick
      const burnt = v.burnt > state.tick
      if (!danger) {
        const p: Point = [x + 1.07, z + 1.68]
        // beside the path of the walker below, not on it
        const q: Point = [x + 0.42, z + 2.12]
        if (!burnt) {
          this.who = personKey(Group.hamlet, home)
          this.draw(
            p,
            2.38,
            t,
            0,
            home + 7,
            undefined,
            undefined,
            0,
            undefined,
            0.97,
            Math.max(0, Math.sin(0.81 * t + home)) * 1.69
          )
          this.who = personKey(Group.hamlet, home, 1)
          this.draw(q, -0.171, t, 0, home + 3, undefined, 4)
        }
        const walks: Point[] = [
          [x - 1.42, z + 0.74],
          [x - 0.86, z + 0.85],
          [x - 0.78, z + 1.53],
          [x - 0.37, z + 2.37],
          [x + 0.26, z + 3.16],
          [x + 1.84, z + 3.34],
        ]
        const f = (t * 0.193 + home * 0.16) % 2
        this.who = personKey(Group.hamlet, home, 2)
        this.walk(walks, f > 1 ? 2 - f : f, t, home + 41, f > 1, f < 1 ? (burnt ? 0 : 4) : undefined)
        this.who = personKey(Group.hamlet, home, 3)
        if (v.claimed && !burnt) this.draw([x - 1.72, z + 2.23], 1.27, t, 0.046, home + 5)
        this.who = 0
      }
      if (danger || burnt || season === 3) continue
      m.crofts.forEach((f, i) => {
        if (f.place !== home) return
        const cycle = (t * (f.crop === 'apple' ? 0.1 : 0.076) + i * 0.861) % 2
        const sign = cycle > 1 ? -1 : 1
        const pos = furrow(f, ((cycle > 1 ? 2 - cycle : cycle) - 0.5) * 4.37, 0)
        const angle = sign * Math.PI * 0.5 - f.angle
        const harvest = f.crop !== 'apple' && f.crop !== 'cabbage' && season !== 0
        this.who = personKey(Group.croft, i)
        this.draw(
          pos,
          angle,
          t,
          0.402,
          11 + i,
          undefined,
          f.crop === 'apple' && season === 2 ? 4 : undefined,
          0,
          undefined,
          0.978,
          0,
          harvest ? 'sickle' : undefined
        )
      })
    }
  }
  update(
    state: State,
    tick: number,
    dt: number,
    eye: T.Vector3,
    far: number,
    craft: number,
    visibility?: Aperture,
    sunlight?: T.Frustum
  ) {
    this.group.view = visibility?.view
    this.group.sunlight = sunlight
    this.group.mirror = visibility?.reflected
    this.eye.copy(eye)
    this.group.eye.copy(eye)
    this.range = (far + 3) ** 2
    this.finery = [17, 26, 38, 53][craft] ** 2
    this.sparse = [12, 16, 16, 16][craft] ** 2
    for (const part of this.parts) part.reset()
    // World.load asks for the pack under the loading screen; this is for
    // anything else that makes a world
    if (!this.humansAsked) {
      this.humansAsked = true
      void this.humans.load()
    }
    this.humans.plain = craft === 0
    this.card = { state, march: this.land.march ?? null, side: 0, homeName: '', night: 0 }
    this.humans.view = visibility?.view
    this.humans.sunlight = sunlight
    this.humans.mirror = visibility?.reflected
    this.poseClock += Math.max(dt, Math.abs(tick - this.lastTick) * 0.1)
    if (this.frameNo % 120 === 0)
      for (const [key, f] of this.figures) if (f.frame < this.frameNo - 1) this.figures.delete(key)
    this.humans.begin()
    for (const m of this.outlines) m.mesh.count = 0
    this.crowd.length = 0
    const t = tick * 0.1
    this.frameNo++
    this.span = Math.min(dt, 0.4)
    this.clock += this.span
    this.pulse = clamp((tick - this.lastTick) * 0.1, 0, 0.6)
    this.lastTick = tick
    this.coats = this.land.season.value === 3 && !!state.realm?.borough.coats
    this.weather(state)
    this.roster.size = 0
    this.refreshPaths(state)
    this.commons(state, t)
    if (this.land.lanes.length) this.neighbours(state, t)
    if (state.realm) this.villageLife(state, t)
    if (state.realm?.feast) this.celebrate(state, tick)
    for (const id of this.carriages.keys())
      if (!state.realm?.wagons.some(w => w.quest.id === id)) this.carriages.delete(id)
    if (state.realm?.parish.people) this.walkToChurch(state.realm.parish.people, t, tick - state.tick, dt)
    else this.party = undefined
    for (const w of state.realm?.wagons ?? []) this.haul(w, t, tick - state.tick, dt)
    this.wander.forEach(({ path, distance, speed, offset }, i) => {
      const phase = ((t * speed) / distance + offset) % 2
      const way = phase < 1 ? phase : 2 - phase
      // One by one they reach a doorstep and stay in. A few carry a lantern.
      const late = i % 4 === 1
      if (way < 0.03 || way > 0.97) this.asleep[i] = Number(!late && this.night > 0.42 + (i % 5) * 0.06)
      const who = personKey(Group.walker, i)
      if (this.asleep[i] && !this.roster.guest(who)) return
      this.who = who
      this.lit = this.night > 0.5
      const old = i % 5 === 3
      this.walk(path, way, t, i, phase > 1, undefined, old ? 0.8 : 1, old ? this.elders[(i >> 2) % 2] : undefined)
    })
    const year = yearAt(tick, this.land.march?.year, this.land.season.value)
    state.towns.forEach((town, side) => {
      town.buildings.forEach((b, i) => {
        if (!b || b.disruption || !b.travel || b.path.length < 2) return
        const toiling = b.phase === 'working' && b.on
        if (b.kind === 'farm' && !b.gone) this.farmstead(b, side, i, t, year, i * 10 + outfits(b.kind, i), toiling)
        const n = i * 10 + outfits(b.kind, i)
        const who = personKey(Group.worker, side * 1000 + i)
        this.who = who
        const d = clamp(1 - (b.left + state.tick - tick) / b.duration)
        const goods =
          b.kind === 'kiln' && b.doing === 1
            ? 8
            : b.kind === 'sheepfold' && b.doing === 1
              ? S.Load.Hides
              : freight[b.kind]
        const garb = this.garb(b.kind)
        const fetch =
          b.kind === 'tavern' ? (state.realm?.borough.round === 2 ? S.Load.Wine : S.Load.Beer) : fetches[b.kind]
        if (b.phase === 'delivering') this.walk(this.steps[side][i], 1 - d, t, n, true, goods, 1, garb)
        if (b.phase === 'returning') this.walk(this.steps[side][i], d, t, n, false, fetch, 1, garb)
        if (b.phase === 'arriving') this.walk(this.steps[side][i], d, t, n, false, 0, 1, garb)
        const face = b.bearing ?? side * Math.PI
        if (
          b.guild &&
          b.on &&
          town.stock[4] &&
          state.realm &&
          state.realm.guilds.wares[b.guild.trade] < this.land.march!.guilds.limit
        ) {
          this.who = personKey(Group.guild, side * 1000 + i)
          const worker = b.kind === 'gable' ? -entrance(i) : 0.548
          const x = worker - 0.098 * Math.sign(worker)
          const swing = Math.sin(t * 0.732 + n)
          const brewer = b.guild.trade === 0
          this.draw(
            project(b.at, face, x, b.kind === 'gable' ? 1.814 : 1.923),
            face + Math.PI + 0.127 * swing,
            t,
            0,
            n + 3,
            undefined,
            undefined,
            0,
            undefined,
            0.965,
            brewer ? Math.max(0, swing) : 0,
            brewer || swing < -0.48 ? undefined : 'hammer'
          )
        }
        this.who = who
        if (b.phase === 'building' && b.kind === 'gable') {
          const yaw = b.bearing ?? 0
          this.draw(
            project(b.at, yaw, 0.49 * Math.sin(t * 0.95), 1.52),
            yaw + Math.PI,
            t,
            0.25,
            n,
            undefined,
            undefined,
            0,
            undefined,
            1,
            0,
            'hammer'
          )
        } else if (b.phase === 'building') this.builders(b, side, i, t, tick - state.tick, n)
        // Without grain or orders the hands go to the hips.
        const idle = b.phase === 'waiting' || (b.phase === 'working' && !b.on)
        if (idle && b.kind !== 'house' && b.kind !== 'gable') {
          const r = radius(b.kind) + 0.24
          this.mime = Math.sin(t * 0.21 + n) > 0.2 ? 'shrug' : 'hips'
          this.draw(
            project(b.at, face, 0.76, r),
            face + 0.3 * Math.sin(t * 0.37 + n),
            t,
            0,
            n,
            undefined,
            undefined,
            0,
            garb
          )
        }
        if (b.phase === 'ready' && b.kind === 'smithy') {
          this.draw(
            project(b.at, face, 0.83, 1.63),
            face + 2.4,
            t,
            0,
            n,
            undefined,
            undefined,
            0,
            undefined,
            1,
            0,
            'hammer'
          )
        }
        if (toiling && (b.kind === 'farm' || this.toil(b, face, t, n, garb))) {
          // At the round of the trade (crowd/daily.ts), the farmer on his field.
        } else if ((b.phase === 'working' || (b.phase === 'ready' && b.kind === 'tavern')) && b.on && garb) {
          this.labour(b, door(b), t, n, garb)
        } else if (b.phase === 'working' && b.on && b.kind !== 'house') {
          const a = Math.sin(t * 0.81 + n),
            dx = 0.14 + a * 0.443 + side * Math.PI
          const r = radius(b.kind) * 0.798
          const job = labour[b.kind]
          const bearing = (b.bearing ?? side * Math.PI) + dx - side * Math.PI
          this.draw(
            [b.at[0] + Math.sin(bearing) * r, b.at[1] + Math.cos(bearing) * r],
            bearing + Math.PI,
            t,
            0.37,
            n,
            undefined,
            undefined,
            0,
            undefined,
            1,
            0,
            job
          )
        }
      })
      if (town.envoy > 0) {
        const path: Point[] = [
          [-2, 1.8],
          [5.3, 1.95],
          [11, 2.5],
          [21, 2.5],
          [26.7, 3.05],
          [34, 3.2],
          [38.6, 10.4],
        ]
        for (let i = 0; i < 3; i++) {
          this.who = personKey(Group.envoy, side, i)
          this.walk(path, clamp(1 - town.envoy / this.envoyTicks - i * 0.023), t, 5 + i, false, i)
        }
      }
    })
    for (const id of this.poses.keys()) if (!state.squads.some(q => q.id === id && q.hp)) this.poses.delete(id)
    for (const u of state.squads) if (u.hp > 0) this.company(u, t, dt, state)
    for (const s of state.strikes) this.missile(state, s, tick)
    for (const [key, at] of this.seen) if (this.clock - at > 4) this.seen.delete(key)
    this.debris()
    this.cauldrons(state)
    this.camp(state, t)
    if (state.realm) {
      this.master(state, t)
      this.blazes(state, state.realm.plots, t)
      this.casks(state, t)
      this.hostage(state, t)
      this.supplies(state, t)
      this.inn(state, t, tick)
      this.court(state, t)
      this.soup(state, t)
      this.alms(state, t)
    }
    // Torches light the ground under them at night.
    for (let i = 0; i < this.glowCount; i++) {
      if (this.night < 0.3) break
      const x = this.glows[i * 3],
        z = this.glows[i * 3 + 1],
        g = 2.2 + 0.25 * this.glows[i * 3 + 2]
      this.pool(x, z, g)
    }
    this.glowCount = 0
    this.fallen = this.fallen.filter(f => this.clock - f.born < 6)
    for (const f of this.fallen) {
      // Struck down: he topples backwards and lies still for a while.
      this.fall = 1.42 * smooth(clamp((this.clock - f.born) / 0.7)) ** 1.6
      this.herald = f.l
      this.wield = this.arms(f.u, f.l, 1, 1, 999, false, false, 0)
      this.draw(f.at, f.yaw, t, 0, f.n, f.u, undefined, 0, this.outfit(f.u.kind, f.l))
    }
    this.dropped = this.dropped.filter(f => this.clock - f.born < 30)
    for (const f of this.dropped) {
      frame(f.at[0], this.land.walk(...f.at) + 0.035, f.at[1], f.yaw, 1, -Math.PI / 2)
      this.shieldOf(f.l).emit()
    }
    this.fauna.update(state, t, dt, eye, craft, this.crowd, this)
    this.absent()
    this.ring()
    this.fumes.update(this.clock, this.span, this.group.view)
    for (const part of this.parts) part.finish()
    this.shine()
    this.humans.finish()
    for (const m of this.outlines) m.finish()
  }
  dispose() {
    this.shade.dispose()
    this.glow.dispose()
    this.flame.dispose()
    for (const m of this.outlines) (m.mesh.material as T.Material).dispose()
    this.form.dispose()
    this.humans.dispose()
    this.fumes.dispose()
  }
}
