import { built, clamp, type Point, type State } from './state'
import type { World } from './world/world'
import type { Near, Voice } from './soundings'

/** Sound follows the part of the world the player is looking at. The
 * right-hand direction is the same one as in the camera pan function. */
export function hearing(world: World, s: State) {
  const { x, z, yaw, distance } = world.view
  const side = Math.cos(yaw),
    front = Math.sin(yaw)
  const height = Math.max(0, distance - 18) * 0.293
  const near: Near = {}
  const add = (voice: Voice, p: Point, reach: number, volume = 1) => {
    const a = p[0] - x,
      b = p[1] - z
    const radius = Math.hypot(a, b, height)
    if (radius > reach) return
    const gain = volume * (1 - clamp((radius - 1.6) / (reach - 1.6))) ** 1.44
    if (gain < 0.012 || (near[voice]?.gain ?? 0) >= gain) return
    near[voice] = { gain, pan: clamp((side * a - front * b) / Math.max(4, distance * 0.37), -0.9, 0.9) }
  }
  for (const town of s.towns)
    for (const b of town.buildings) {
      if (!b || !built(b) || b.disruption) continue
      switch (b.kind) {
        case 'market':
          add('market', b.at, 24)
          break
        case 'church':
          add('bell', b.at, 57)
          break
        case 'smithy':
          if (b.on) add('forge', b.at, 21, b.phase === 'working' ? 1 : 0.48)
          break
        case 'mill':
          if (b.on) add('mill', b.at, 23, b.phase === 'working' ? 1 : 0.65)
          break
        case 'stable':
          add('hooves', b.at, 13, 0.266)
          break
      }
    }
  const realm = s.realm,
    places = world.landscape.march?.places
  if (realm && places) {
    for (let i = 0; i < places.length; i++) {
      const p = places[i]
      if (!realm.visits[i]?.known || realm.visits[i].burnt > s.tick) continue
      if (p.kind === 'hamlet' || p.kind === 'port') add('market', p.at, 22, 0.696)
      if (p.kind === 'abbey') add('bell', p.at, 49, 0.837)
    }
    for (const wagon of realm.wagons) if (!wagon.wait) add('cart', wagon.at, 18)
    if (realm.feast && world.landscape.fair) add('fest', world.landscape.fair.center, 33)
  }
  for (const u of s.squads) if (u.kind === 'rider' && u.hp > 0 && u.path.length) add('hooves', u.at, 26)
  // Sample the metre grid on a set of rings. This also covers lakes in
  // the March and ponds in the forest, far from the old bridge.
  const land = world.landscape
  let river = 0
  shore: for (let radius = 0; radius <= 16; radius += 2) {
    const count = Math.max(1, radius * 3)
    for (let i = 0; i < count; i++) {
      const a = (i * 2 * Math.PI) / count
      if (land.zone(x + Math.sin(a) * radius, z + Math.cos(a) * radius) === 4) {
        river = clamp(1 - Math.hypot(radius, height * 0.73) / 19) * (land.river ? 1 : 0.73)
        break shore
      }
    }
  }
  const close = (p: Point) => Math.hypot(p[0] - x, p[1] - z) < 26 + distance * 0.21
  const battle =
    s.strikes.some(hit => close(hit.to)) ||
    s.squads.some(u => u.hp > 0 && u.last > 0 && s.tick - u.last < 55 && close(u.at))
  return { near, river, battle }
}
