import * as T from 'three'
import type { State, Catalog, Point, Town } from '../state'
import {
  type Plan,
  placeKey,
  placeLie,
  raisePlace,
  buildingPlan,
  raise,
  packHouse,
  type PackedHouse,
} from './buildingPlan'
import { waterSeed } from './water'
import { Land, type Pane } from './land'
import { simplifier } from './distance'
import { Kit } from './kit'
import { almanac } from './rising'
import { vegetation, type Flora } from './nature'
import { fairground } from './fair'
import type { Detail } from './quality'
import { strip, type Shape } from './transfer'
import { patchHeights } from './visibility'
import { ramparts } from './rampart'

export interface PlantRequest {
  state: State
  month: number
  detail: Detail
  software: boolean
  catalog?: Catalog
  initial?: boolean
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
// Garden meshes consist of static indexed kits. Keep a mesh already on
// the GPU when its positions, paint, atlas and triangles are identical.
function sameGarden(old: T.Object3D | undefined, mesh: T.Mesh) {
  if (!(old instanceof T.Mesh) || old.castShadow !== mesh.castShadow) return false
  const a = old.geometry as T.BufferGeometry
  const b = mesh.geometry
  function equal(left: T.TypedArray, right: T.TypedArray) {
    if (left.length !== right.length) return false
    for (let i = 0; i < left.length; i++) if (left[i] !== right[i]) return false
    return true
  }
  return (
    equal(a.index!.array, b.index!.array) &&
    Object.keys(b.attributes).every(name => equal(a.attributes[name].array, b.attributes[name].array))
  )
}
let land: Land, flora: Flora
// A hit, an open gate or a newly reinforced length needs no landscape work.
export interface WallRequest {
  runs: { walls: Town['walls']; home: Point; next?: Town['survey']['stakes'][number] }[]
  detail: Detail
  models: Set<string>
}
function wallModels({ runs, detail, models }: WallRequest) {
  Kit.soft = detail.craft > 0
  return runs.map(({ walls, home, next }, side) =>
    ramparts(walls, home, side, (x, z) => land.y(x, z), detail.craft, next).map(part => {
      const { key, gate } = part
      if (models.has(key)) return { key, gate }
      const { kit, picks } = part.build()
      return { key, gate, picks, shape: packHouse({ m: kit, soup: [], yaw: 0 }, detail.craft) }
    })
  )
}
export type WallResult = { walls: ReturnType<typeof wallModels> }
function plant({ catalog, state, detail, month, software, models, base, initial }: PlantRequest) {
  Kit.soft = detail.craft > 0
  if (catalog) land = new Land(catalog, state, software, base)
  if (initial) self.postMessage('ground')
  const before = land.ground()
  const previous = (land.shore.image.data as Uint8Array).slice()
  land.season.value = almanac.season = month
  almanac.crop = state.realm?.diet.crop ?? 0
  land.paint(state)
  land.fair = fairground(land, state, land.fair)
  const gardens = flora?.gardens.children.slice()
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
  if (catalog && !initial) {
    land.heights()
    return
  }
  if (initial) self.postMessage('wood')
  const houses = new Map<string, PackedHouse>()
  const plans = new Map<number, Plan>()
  const places = new Map<number, string>()
  {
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
        const plan = buildingPlan(town, side, i, b, watches, detail.craft, land.y(...b.at), land)
        plans.set(side * 1000 + i, plan)
        if (!models.has(plan.id))
          houses.set(plan.id, packHouse(raise(b, i, side, state, plan, detail.craft), detail.craft))
      })
    })
  }
  if (state.realm && land.march) {
    for (const [i, p] of land.march.places.entries()) {
      const v = state.realm.visits[i]
      if (!v.known || (p.kind === 'ruin' && v.claimed)) continue
      const lie = placeLie(p.at, land),
        key = placeKey(state, i, detail.craft, lie)
      places.set(i, key)
      if (!models.has(key))
        houses.set(
          key,
          packHouse(
            {
              m: raisePlace(p.kind, v.claimed, detail.craft >= 2, p.house, v.burnt > state.tick, lie),
              soup: [],
              yaw: 0,
            },
            detail.craft
          )
        )
    }
  }
  const walls = wallModels({
    runs: state.towns.map(t => ({ walls: t.walls, home: t.buildings[0]?.at ?? [0, 0], next: t.survey?.stakes[0] })),
    models,
    detail,
  })
  const dirty = flora.changed
  const ground = land.changes(before, previous, initial)
  return {
    start: initial
      ? {
          water: waterSeed(land),
          horizon: strip(land.skyline()),
          base: land.seed(),
          terrain: land.terrainSeed(),
          forms: flora.catalogue.map(stand => stand.describe(flora.detail, flora.distant, paint)),
        }
      : undefined,
    ground,
    bounds: ground.field ? patchHeights(land.terrain.geometry) : undefined,
    dirty,
    court: flora.court,
    walls,
    houses,
    plans,
    places,
    herds: land.pastures.herds,
    rooks: land.pastures.rooks,
    stands: flora.catalogue.map((stand, i) => {
      const species = flora.types.bundles[i]
      // The software shadow silhouettes follow the regular species in the
      // catalogue. Replace their crowns together with the trees each season.
      return stand.pack(
        dirty,
        !initial && (!species || species === flora.types.corn || species.material === paint.leaves)
      )
    }),
    gardens: flora.gardens.children.map((child, i) =>
      sameGarden(gardens?.[i], child as T.Mesh)
        ? null
        : {
            cast: child.castShadow,
            meadow: (child as T.Mesh).material === paint.meadow,
            shape: strip((child as T.Mesh).geometry),
          }
    ),
  }
}
export type PlantResult = NonNullable<ReturnType<typeof plant>>
type Job = PlantRequest | WallRequest | { lights: T.Vector3[]; panes: Pane[] }
// The first world can arrive before meshopt has instantiated its WASM.
// Wait here or every building passes through the simplifier on the UI thread.
self.onmessage = ({ data }: MessageEvent<Job>) => {
  simplifier
    .then(() => run(data))
    .catch(error =>
      setTimeout(() => {
        throw error
      })
    )
}
function run(data: Job) {
  if ('lights' in data) {
    const bitmap = land.lightMap(data.lights, data.panes)
    self.postMessage(bitmap, { transfer: [bitmap] })
    return
  }
  const result = 'runs' in data ? undefined : plant(data)
  const walls = 'runs' in data ? wallModels(data) : result?.walls
  // Never detach retained vegetation or garden geometry. Houses and wall
  // runs are built from scratch on a cache miss and have no worker owner.
  const buffers = result ? result.stands.map(s => s.data.buffer) : []
  if (result?.start) {
    const { base, terrain, horizon, water } = result.start
    send(horizon)
    send(water.shape)
    buffers.push(water.waves.buffer)
    buffers.push(base.data.buffer, terrain.pixels.buffer as ArrayBuffer, terrain.fine.buffer as ArrayBuffer)
  }
  if (result?.ground.canopy) buffers.push(result.ground.canopy.data.buffer)
  function send(shape: Shape) {
    for (const a of shape.attributes) buffers.push(a.array.buffer as ArrayBuffer)
    if (shape.index) buffers.push(shape.index.buffer as ArrayBuffer)
  }
  function model(p: PackedHouse) {
    send(p.body)
    if (p.leaves) send(p.leaves)
    if (p.trim) send(p.trim)
    for (const m of p.motors) send(m.shape)
  }
  if (result) {
    for (const house of result.houses.values()) model(house)
  }
  for (const runs of walls ?? []) for (const part of runs) if (part.shape) model(part.shape)
  self.postMessage(result ?? (walls ? { walls } : undefined), { transfer: [...new Set(buffers)] })
}
