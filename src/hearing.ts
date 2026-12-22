import { built, clamp, type Point, type State } from './state'
import { seasonIndex } from './realm'
import type { World } from './world/world'
import type { Near, Voice } from './soundings'

/** Tools in people.ts swing with sin(t * 4.8 + n) and strike where the sine falls through zero. */
const SWING = 4.8
/** What the camera can hear beyond the single sources. */
export interface Surroundings {
  /** 0 spring to 3 winter; null in the lands without a calendar. */
  season: number | null
  /** Bandits are on their way to a place of this lord. */
  raid: boolean
  /** The sun: negative sine before noon, positive after. */
  angle: number
  /** Share of forest around the point in view. */
  wood: number
  /** Still water instead of a running stream. */
  lake: boolean
  /** Rain and snow, both 0 to 1. Snow makes no sound of its own, it takes some away. */
  rain: number
  snow: number
  /** 0 with the nose in the grass, 1 up with the hawks. */
  height: number
}

/** Sound follows the part of the world the player is looking at. The
 * right-hand direction is the same one as in the camera pan function.
 * `tick` includes the fraction since the last step and `pace` is the speed of
 * the game, so that hammers ring when they land. */
export function hearing(world: World, s: State, tick = s.tick, pace = 1, angle = 0.7) {
  const { x, z, yaw, distance } = world.view
  const side = Math.cos(yaw),
    front = Math.sin(yaw)
  const height = Math.max(0, distance - 18) * 0.293
  const near: Near = {}
  const now = performance.now()
  const add = (voice: Voice, p: Point, reach: number, volume = 1, worker = -1) => {
    const a = p[0] - x,
      b = p[1] - z
    const radius = Math.hypot(a, b, height)
    if (radius > reach) return
    const gain = volume * (1 - clamp((radius - 1.6) / (reach - 1.6))) ** 1.44
    if (gain < 0.012 || (near[voice]?.gain ?? 0) >= gain) return
    near[voice] = { gain, pan: clamp((side * a - front * b) / Math.max(4, distance * 0.37), -0.9, 0.9) }
    if (worker < 0 || pace <= 0) return
    const turn = 2 * Math.PI
    const phase = (((Math.PI - tick * 0.1 * SWING - worker) % turn) + turn) % turn
    near[voice].beat = { at: now + (phase / SWING / pace) * 1000, every: turn / SWING / pace }
  }
  s.towns.forEach((town, owner) =>
    town.buildings.forEach((b, i) => {
      if (!b || b.disruption) return
      const n = i * 31 + owner + 6,
        kind: string = b.kind,
        working = b.phase === 'working' && b.on
      if (b.phase === 'building') return add('site', b.at, 21)
      if (!built(b)) return
      switch (kind) {
        case 'market':
          add('market', b.at, 24)
          break
        case 'church':
          add('bell', b.at, 57)
          break
        case 'smithy':
          if (b.on) add('forge', b.at, 21, working ? 1 : 0.48, working ? n : -1)
          break
        case 'mill':
          if (b.on) add('mill', b.at, 23, working ? 1 : 0.65)
          break
        case 'stable':
          add('hooves', b.at, 13, 0.266)
          break
        case 'woodcutter':
          if (working) add('axe', b.at, 20, 1, n)
          break
        case 'quarry':
        case 'mine':
          if (working) add('pick', b.at, 20, kind === 'mine' ? 0.7 : 1, n)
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
    for (const wagon of realm.wagons) if (!wagon.wait) add('cart', wagon.at, 18)
    if (realm.feast && world.landscape.fair) add('fest', world.landscape.fair.center, 33)
  }
  for (const u of s.squads) if (u.kind === 'rider' && u.hp > 0 && u.path.length) add('hooves', u.at, 26)
  // Sample the metre grid on a set of rings. This also covers lakes in
  // the March and ponds in the forest, far from the old bridge.
  const land = world.landscape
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
    raid: !!realm?.attack,
    angle,
    wood: clamp((trees / samples) * 1.8),
    lake: !land.river && wet / samples > 0.14,
    rain: winter ? 0 : falling,
    snow: winter ? falling : 0,
    height: clamp((distance - 14) / 70),
  }
  return { near, river, battle, around }
}
