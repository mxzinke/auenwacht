import { dist, type Point, type State } from './state'
import type { World } from './world/world'

// Both the offline census and the on-device run use the same camera paths.
// The large city exists only in a renderer snapshot. Never send it to Rust.
export const views = [
  { name: 'Dorf', x: -7, z: -7, distance: 23, yaw: 0.4, tilt: 0.52 },
  { name: 'Stadt', x: -6, z: -5, distance: 78, yaw: -0.23, tilt: 0.86 },
  { name: 'Gasse', x: -6, z: 3, distance: 13, yaw: 0.5, tilt: 0.42 },
  { name: 'Wald', x: 34, z: -30, distance: 18, yaw: 0.8, tilt: 0.42 },
  { name: 'See', x: 4, z: -15, distance: 17, yaw: 0.6, tilt: 0.36 },
  { name: 'Angriff', x: -6, z: 26, distance: 26, yaw: 0.25, tilt: 0.6 },
  { name: 'Regen', x: -6, z: 13, distance: 46, yaw: 0.35, tilt: 0.53 },
  { name: 'Tiefschnee', x: -6, z: 3, distance: 13, yaw: 0.5, tilt: 0.42 },
]
export function village(s: State): State {
  const small = structuredClone(s)
  small.towns[0].buildings = small.towns[0].buildings.slice(0, 5)
  small.squads = []
  return small
}
export function city(s: State, world: World) {
  const t = s.towns[0]
  const house = t.buildings.find(b => b?.kind === 'house')!
  let n = t.buildings.filter(Boolean).length
  for (let row = 0; row < 15 && n < 150; row++)
    for (let col = 0; col < 15 && n < 150; col++) {
      const at: Point = [-34 + 4 * col, 22 - row * 4]
      if (
        t.buildings.some(b => b && dist(b.at, at) < 3.9) ||
        world.landscape.y(...at) < 0.4 ||
        dist(at, [4, -15]) < 8
      )
        continue
      const [x, z] = at
      t.buildings.push({
        ...house,
        at,
        bearing: 0,
        path: [[x - 3, z + 2], [x, z + 2], at],
        travel: 100,
        phase: 'returning',
        left: 20 + ((n * 13) % 70),
        duration: 100,
      })
      n++
    }
  if (n !== 150) throw new Error('Zu wenig Bauplätze')
  t.residents = t.homes = 200
  const corners: Point[] = [
    [-36, -34],
    [24, -34],
    [24, 26],
    [-36, 26],
  ]
  for (let i = 0; i < 200; i++) {
    const j = Math.floor(i / 50)
    const [x, z] = corners[j],
      [u, v] = corners[(j + 1) % 4]
    const at = (a: number): Point => [x + ((u - x) * a) / 50, z + ((v - z) * a) / 50]
    t.walls.push({
      id: 1000 + i,
      kind: i % 50 === 25 ? 'gate' : 'stone',
      a: at(i % 50),
      b: at((i % 50) + 1),
      hp: 100,
      iron: false,
      open: false,
      cauldron: false,
      quiet_after: 0,
    })
  }
  return s
}

export function attack(s: State): State {
  const unit = s.squads[0]
  return {
    ...s,
    squads: Array.from({ length: 16 }, (_, i) => {
      const side = i >> 3,
        x = -16 + (i % 8) * 3,
        z = 24 + side * 4
      return {
        ...unit,
        id: 100 + i,
        side,
        at: [x, z],
        facing: [0, 1 - 2 * side],
        target: { kind: 'squad', id: 100 + (i ^ 8) },
        last: s.tick,
        hp: 100,
      }
    }),
  }
}

export function winter(s: State): State {
  const realm = s.realm!
  return {
    ...s,
    realm: {
      ...realm,
      sky: { ...realm.sky!, kind: 'snow', snow: 90, wet: 0, since: s.tick - 1100, until: s.tick + 1500 },
    },
  }
}

export function prepare(world: World, index: number) {
  const { name, ...camera } = views[index]
  Object.assign(world.goal, camera)
  world.updateCamera(0, true)
  for (const _ of world.quarters.ready());
  if (name === 'Tiefschnee') {
    // Start with snow already settled, without the studio forecast that
    // bypasses the chronicle's sky. Otherwise it takes 22 s to accumulate.
    world.forecast = undefined
    world.climate.depth = 0.9
    return
  }
  world.forecast = name === 'Regen' ? { cloud: 1, rain: 1, wet: 1 } : { cloud: 0.1, rain: 0, wet: 0 }
}

export function frame(world: World, s: State, index: number, t: number, dt: number) {
  world.goal.yaw = views[index].yaw + 0.1 * Math.sin(t * 0.8)
  world.actors(s, s.tick + t * 10, dt)
  world.render(7 + t, dt, 0, null, false, 0.45 + t * 0.01)
}
