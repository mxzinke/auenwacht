import type { Shot } from './recordings'
import { outfits } from './folk/outfits'
import { built, clamp, type Building, type Point, type State } from './state'
import { seasonIndex } from './realm'
import type { World } from './world/world'
import type { Near, Source, Voice } from './soundings'
import { din, type Task } from './world/masons'
import { progress } from './world/siteplan'
import { ear, relate } from './space'

/** Tools in people.ts swing with sin(t * 4.8 + n) and strike where the sine falls through zero. */
const SWING = 4.8
/** The sound of each task of the masons in masons.ts. */
const BUSY: Partial<Record<Task, Source['work']>> = {
  tap: 'hammer',
  nail: 'hammer',
  peg: 'mallet',
  hew: 'hew',
  saw: 'saw',
}
/** What the camera can hear beyond the single sources. */
export interface Surroundings {
  /** 0 spring to 3 winter; null in the lands without a calendar. */
  season: number | null
  /** Bandits are on their way to a place of this lord. */
  raid: boolean
  feud: boolean
  /** The sun: negative sine before noon, positive after. */
  angle: number
  /** Share of forest around the point in view. */
  wood: number
  /** Still water instead of a running stream. */
  lake: boolean
  /** Rain and snow, both 0 to 1. Snow makes no sound of its own, it takes some away. */
  rain: number
  snow: number
  /** 0 to 1, a gale from about 0.7. Null where the rules know no weather. */
  wind: number | null
  /** 0 with the nose in the grass, 1 up with the hawks. */
  height: number
  /** Snow lies on the ground and swallows the echo. */
  winter: boolean
}

/** Sound follows the part of the world the player is looking at, heard from the ear in space.ts.
 * Each kind of source keeps its loudest member, with its place, so the space can put it there.
 * `tick` includes the fraction since the last step and `pace` is the speed of
 * the game, so that hammers ring when they land. */
export function hearing(world: World, s: State, tick = s.tick, pace = 1, angle = 0.7) {
  const { x, z, distance } = world.view
  const listener = ear(world.view)
  const near: Near = {}
  const now = performance.now()
  const add = (
    voice: Voice | 'fire' | 'lean',
    p: Point,
    reach: number,
    volume = 1,
    worker = -1,
    work?: Source['work'],
    left = Infinity
  ) => {
    const { r, side } = relate(listener, p)
    if (r > reach) return
    const gain = volume * (1 - clamp((r - 1.6) / (reach - 1.6))) ** 1.44
    if (gain < 0.012 || (near[voice]?.gain ?? 0) >= gain) return
    near[voice] = { gain, pan: clamp(side * 1.2, -0.9, 0.9), work, at: p, reach, loud: volume }
    if (worker < 0 || pace <= 0) return
    const turn = 2 * Math.PI
    const phase = (((Math.PI - tick * 0.1 * SWING - worker) % turn) + turn) % turn
    near[voice].beat = { at: now + (phase / SWING / pace) * 1000, every: turn / SWING / pace }
    if (left < Infinity) near[voice].beat.until = now + (left / pace) * 1000
  }
  /** A trade that is heard by its blows: only while its worker strikes, and
   * then with him (labours.ts). The smithy also breathes and hisses. */
  const strike = (voice: Voice, b: Building, reach: number, volume: number, n: number) => {
    const job = world.people?.stint(b, tick * 0.1, n)
    if (job === undefined) return add(voice, b.at, reach, volume, n)
    if (!job) return
    const work = job.act === 'bellows' || job.act === 'quench' ? job.act : undefined
    if (!work && !job.every) return
    const louder = near[voice]?.gain ?? 0
    add(voice, b.at, reach, volume, -1, work)
    const source = near[voice]
    if (job.every && source && source.gain > louder)
      source.beat = {
        at: now + (job.next / pace) * 1000,
        every: job.every / pace,
        until: now + (job.left / pace) * 1000,
      }
  }
  s.towns.forEach((town, owner) =>
    town.buildings.forEach((b, i) => {
      if (!b || b.disruption) return
      const n = i * 10 + outfits(b.kind, i),
        kind: string = b.kind,
        working = pace > 0 && b.phase === 'working' && b.on
      if (b.phase === 'building') {
        if (pace <= 0 || b.waits) return
        if (kind === 'church' || kind === 'minster') return add('crane', b.at, 21)
        // What the masons are doing right now, as people.ts shows them.
        const job = din(b, i, clamp(progress(b) + (tick - s.tick) / Math.max(1, b.duration)))
        const work = job ? BUSY[job.task] : undefined
        const blow = work === 'hammer' || work === 'mallet' || work === 'hew'
        add('site', b.at, 21, 1, blow ? job!.n : -1, work ?? 'still', blow ? job!.left : Infinity)
        return
      }
      if (!built(b)) return
      switch (kind) {
        case 'market':
          add(town.hunger >= 3 ? 'lean' : 'market', b.at, 30)
          break
        case 'church':
        case 'minster':
          add('bell', b.at, 57)
          break
        case 'smithy':
          if (working) strike('forge', b, 21, 1, n)
          break
        case 'mill':
          if (working) add('mill', b.at, 23)
          break
        case 'stable':
          add('hooves', b.at, 13, 0.266)
          break
        case 'woodcutter':
          if (working) strike('axe', b, 20, 1, n)
          break
        case 'quarry':
        case 'mine':
        case 'mason':
        case 'powder':
          if (working) strike(kind, b, 20, kind === 'mine' ? 0.8 : 1, n)
          break
        case 'kiln':
        case 'smelter':
        case 'sheepfold':
          if (working) add(kind, b.at, 16)
          break
        case 'armoury':
        case 'bakery':
        case 'sawmill':
        case 'brewery':
        case 'weaver':
        case 'press':
        case 'tannery':
        case 'fisher':
          if (working && world.people?.stint(b, tick * 0.1, n) !== null) add(kind, b.at, 16)
          break
        case 'hops':
        case 'vineyard':
          if (working && world.people?.stint(b, tick * 0.1, n) !== null) add('harvest', b.at, 12)
          break
        case 'tavern':
          // Like Borough.pour, require a road and a drink in the house.
          if (pace > 0 && b.on && b.travel > 0 && (!s.realm || s.realm.borough?.round)) add('tavern', b.at, 16)
          break
        case 'drill':
          if (pace > 0 && s.squads.some(u => u.side === owner && u.hp > 0 && u.lesson?.site === i))
            add('drill', b.at, 22)
          break
        case 'farm':
          add('hens', b.at, 15)
          add('herd', b.at, 27, 0.5)
          break
        case 'house':
          add('hens', b.at, 9, 0.4)
          break
      }
    })
  )
  const realm = s.realm,
    places = world.landscape.march?.places
  if (realm && places) {
    for (let i = 0; i < places.length; i++) {
      const p = places[i]
      if (!realm.visits[i]?.known || realm.visits[i].burnt > s.tick) continue
      if (p.kind === 'hamlet' || p.kind === 'port') add('market', p.at, 22, 0.696)
      if (p.kind === 'hamlet') {
        add('hens', p.at, 13, 0.7)
        add('herd', p.at, 28, 0.7)
      }
      if (p.kind === 'abbey') add('bell', p.at, 49, 0.837)
    }
    for (const wagon of realm.wagons) if (pace > 0 && !wagon.wait) add('cart', wagon.at, 18)
    if (realm.feast && world.landscape.fair) add('fest', world.landscape.fair.center, 33)
  }
  for (const b of realm?.plots?.blazes ?? []) add('fire', b.at, 34, 0.55 + b.heat / 220)
  const feud = realm?.feuds?.current
  if (feud?.stage === 'gathered' && feud.camp) add('camp', feud.camp, 32)
  if (pace > 0)
    for (const u of s.squads) {
      if (!u.hp || !u.path.length) continue
      if (u.kind === 'rider') add('hooves', u.at, 26)
      else if (u.kind === 'gun' || u.kind === 'ram') add('cart', u.at, 20)
      else add('steps', u.at, 12)
      if (feud?.stage === 'marching' && feud.attackers.includes(u.id)) add('march', u.at, 50)
    }
  // Sample the metre grid on a set of rings. This also covers lakes in
  // the March and ponds in the forest, far from the old bridge.
  const land = world.landscape,
    height = Math.max(0, distance - 18) * 0.293
  let river = 0,
    trees = 0,
    wet = 0,
    samples = 0
  for (let radius = 0; radius <= 16; radius += 2) {
    const count = Math.max(1, radius * 3)
    for (let i = 0; i < count; i++) {
      const a = (i * 2 * Math.PI) / count
      const zone = land.zone(x + Math.sin(a) * radius, z + Math.cos(a) * radius)
      samples++
      if (zone === 1) trees++
      if (zone !== 4) continue
      wet++
      river ||= clamp(1 - Math.hypot(radius, height * 0.73) / 19) * (land.river ? 1 : 0.73)
    }
  }
  const close = (p: Point) => Math.hypot(p[0] - x, p[1] - z) < 26 + distance * 0.21
  const battle =
    s.strikes.some(hit => close(hit.to)) ||
    s.squads.some(u => u.hp > 0 && u.last > 0 && s.tick - u.last < 55 && close(u.at))
  const march = land.march
  const season = march ? seasonIndex(s, march) % 4 : null
  const winter = land.season.value === 3,
    falling = clamp(world.air.rain)
  const around: Surroundings = {
    season,
    raid: !!realm?.attack || feud?.stage === 'marching',
    feud: !!feud,
    angle,
    wood: clamp((trees / samples) * 1.8),
    lake: !land.river && wet / samples > 0.14,
    rain: winter ? 0 : falling,
    snow: winter ? falling : 0,
    wind: realm?.sky ? realm.sky.wind / 100 : null,
    height: clamp((distance - 14) / 70),
    winter,
  }
  return { near, river, battle, around }
}

type Blow = [sound: Shot, gain: number, delay: number, at: Point, reach?: number]

/** The projectile in people.ts travels for six ticks. The hand weapon
 * meets its target after one. Wind the crossbow again after the release. */
export function weapon(hit: State['strikes'][number], tick: number, pace: number) {
  const { from, to } = hit
  const arm = hit.arm ?? (hit.ranged ? 'arrow' : 'blade')
  const gap = arm === 'ball' ? 0.55 : arm === 'pitch' ? 0.75 : 0.13
  const flight = (Math.max(0, (arm === 'blade' ? 1 : 6) - (tick - hit.at)) * 0.1) / Math.max(1, pace)
  const sounds: Blow[] = []
  switch (arm) {
    case 'ball':
      sounds.push(['shot', 0.4, 0, from, 72], ['stone', 0.168, flight, to, 47])
      break
    case 'pitch':
      sounds.push(['boil', 0.116, 0, from], ['pour', 0.235, flight, to])
      break
    case 'bolt':
      sounds.push(['bolt', 0.15, 0, from], ['boltHit', 0.135, flight, to], ['span', 0.043, flight + 0.29, from])
      break
    case 'arrow':
      sounds.push(['arrow', 0.08, 0, from], ['thud', 0.047, flight, to])
      break
    case 'blade': {
      const blow = Math.random()
      sounds.push([blow < 0.5 ? 'thud' : blow < 0.75 ? 'shield' : 'sword', 0.113, flight, to])
    }
  }
  return { arm, gap, sounds }
}

/** What mischief sounds like between two states: sound, gain, place, reach and
 * the seconds until the same thing may be heard again. Nothing here may give
 * away a plot nobody has noticed yet. */
export function mischief(old: State, s: State): [Shot, number, Point, number, number][] {
  const out: ReturnType<typeof mischief> = []
  // Wolves make no secret of it. The dogs answer once they are at the fold.
  const pack = s.realm?.wild?.pack,
    last = old.realm?.wild?.pack
  if (pack && !last) out.push(['howl', 0.13, pack.at, 95, 20])
  else if (pack?.step === 'feeding' && last?.step === 'stalking') out.push(['alarmdog', 0.14, pack.at, 60, 3])
  const now = s.realm?.plots,
    before = old.realm?.plots
  if (!now || !before) return out
  for (const was of before.blazes) {
    const fire = now.blazes.find(b => b.site === was.site)
    const stands = s.towns[0].buildings[was.site]
    if (fire ? fire.heat < was.heat : stands) out.push(['quench', fire ? 0.11 : 0.16, was.at, 36, fire ? 2.6 : 0])
  }
  const p = now.current,
    q = before.current?.id === now.current?.id ? before.current : null
  if (!p) return out
  if (p.kind === 'casks' && p.step === 'asking') {
    // The sneezer cannot sit still either. Whoever comes close can hear him.
    if (p.clue === 0) out.push(['barrel', 0.13, p.at, 20, 7])
  } else if (p.seen && !q?.seen) out.push(['alarmdog', 0.14, p.at, 60, 3])
  return out
}
