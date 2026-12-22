import * as T from 'three'
import type { State, Catalog } from '../state'
import { wallKey, type Plan, buildingPlan, raise, packHouse, type PackedHouse } from './buildingPlan'
import { Land } from './land'
import { Kit } from './kit'
import { almanac } from './rising'
import { vegetation, type Flora } from './nature'
import { fairground } from './fair'
import type { Detail } from './quality'
import { strip } from './transfer'

export interface PlantRequest {
  state: State
  month: number
  detail: Detail
  software: boolean
  catalog?: Catalog
  base?: ImageData
  models: Set<string>
}

// Materials only identify groups here. All shader state stays in the renderer.
const material = new T.MeshLambertMaterial()
const paint = {
  simple: new T.MeshLambertMaterial(),
  leaves: new T.MeshLambertMaterial(),
  meadow: new T.MeshLambertMaterial(),
  depth: new T.MeshDepthMaterial(),
}
let land: Land, flora: Flora
function plant({ catalog, state, detail, month, software, models, base }: PlantRequest) {
  Kit.soft = detail.craft > 0
  if (catalog) land = new Land(catalog, state, software, base)
  const before = land.ground()
  const previous = (land.shore.image.data as Uint8Array).slice()
  land.season.value = almanac.season = month
  almanac.crop = state.realm?.diet.crop ?? 0
  land.paint(state)
  land.fair = fairground(land, state, land.fair)
  flora = vegetation(
    land,
    state,
    material,
    paint,
    detail.flora,
    software,
    flora?.season === month ? flora : undefined
  )
  land.finish()
  // The initial message seeds the district cache from the already visible world.
  land.pastures.settle(state)
  if (catalog) {
    land.heights()
    return
  }
  const houses = new Map<string, PackedHouse>()
  const plans = new Map<number, Plan>()
  const wallKeys = state.towns.map((t, side) => t.walls.map(w => wallKey(w, side, (x, z) => land.y(x, z))))
  if (detail.craft < 2) {
    const watches = new Set(
      state.squads.filter(u => u.entrance && u.station !== 0).map(u => u.side + '-' + u.station)
    )
    state.towns.forEach((town, side) => {
      const room = town.space * town.stock.length
      const held = town.stock.reduce((sum, n) => sum + Math.min(n, town.space), 0)
      almanac.fill[side] = room > 0 ? Math.min(2, Math.floor((held / room) * 3)) : 0
      almanac.hunger[side] = town.hunger
      town.buildings.forEach((b, i) => {
        if (!b) return
        const plan = buildingPlan(town, side, i, b, watches, detail.craft, land.y(...b.at))
        plans.set(side * 1000 + i, plan)
        if (!models.has(plan.id)) houses.set(plan.id, packHouse(raise(b, i, side, state, plan, detail.craft)))
      })
    })
  }
  const dirty = flora.changed
  return {
    ground: land.changes(before, previous),
    dirty,
    court: flora.court,
    houses,
    plans,
    wallKeys,
    herds: land.pastures.herds,
    rooks: land.pastures.rooks,
    stands: flora.catalogue.map((stand, i) => {
      const species = flora.types.bundles[i]
      return stand.pack(dirty, species === flora.types.corn || species?.material === paint.leaves)
    }),
    gardens: flora.gardens.children.map(child => ({
      cast: child.castShadow,
      shape: strip((child as T.Mesh).geometry),
    })),
  }
}
export type PlantResult = NonNullable<ReturnType<typeof plant>>
self.onmessage = ({ data }: MessageEvent<PlantRequest | { lights: T.Vector3[] }>) => {
  if ('lights' in data) {
    const bitmap = land.lightMap(data.lights)
    self.postMessage(bitmap, { transfer: [bitmap] })
    return
  }
  const result = plant(data)
  // Geometry is retained for later edits. Only the newly packed cells
  // and shadow data relinquish their backing stores.
  const buffers = result ? result.stands.map(s => s.data.buffer) : []
  if (result?.ground.canopy) buffers.push(result.ground.canopy.data.buffer)
  self.postMessage(result, { transfer: buffers })
}
