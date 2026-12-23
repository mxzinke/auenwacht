import * as T from 'three'
import { type Catalog, type Point, type State, type Building, built, clamp, mix, radius } from '../state'
import {
  paintKit,
  primer,
  heraldry,
  surfaceLevel,
  surfacesOf,
  glassOf,
  townPaint,
  wardrobe,
  type Cover,
} from './materials'
import { Quarters } from './quarters'
import { Uploads } from './uploads'
import { bridge, boundary } from './castle'
import { ramparts, wearOf, type Rampart } from './rampart'
import { wallPick } from './wallPicks'
import { landmark } from './landmarks'
import { fairground, feastHall } from './fair'
import type { PlantRequest, PlantResult, WallRequest, WallResult } from './groundskeeper'
import { restore } from './transfer'
import {
  heap,
  raise,
  placeKey,
  buildingPlan,
  unpackHouse,
  packHouse,
  type Plan,
  type PackedHouse,
} from './buildingPlan'
import { distanceModel, prepareParts } from './distance'
import { Land, type Pane } from './land'
import { Hearths, type Hearth } from './hearths'
import { GroundPatches, bodyLayer, ghostLayer, occluderLayer, sunLayer } from './visibility'
import { Stand, type Aperture } from './stands'
import { water, WaterMirror } from './water'
import { sails } from './houses'
import { look, busy, almanac } from './rising'
import { growth, linden } from './linden'
import { FloraPaint } from './canopy'
import { vegetation, Flora, Woodland } from './nature'
import { Kit, type FineWork } from './kit'
import { HouseKit, type Motor } from './details'
import { tau, smooth } from './random'
import { Composite } from './composite'
import { People } from './people'
import { prefetchHumans } from './human'
import { Blueprint } from './blueprint'
import { Stakes } from './stakes'
import { LotMarks } from './lotmarks'

import { sunbeam, aim, depthOfShade, grade } from './sunlight'
import { SunShade } from './shade'
import { Air, weather } from './air'
import { Weather } from './weather'
import { Motes } from './motes'
import { Climate, annual, type Forecast } from './climate'
import { Lightning } from './lightning'
import { blocksSight } from './roofSight'
import { Roofline } from './roofline'
import { Ruts } from './sward'
import { Snowfield } from './snowfield'
import { Turf } from './turf'
import { Eaves } from './eaves'
import { furnished, resolution, type Detail } from './quality'
import { Pace } from './pace'
export const nearestView = 4.25
export type Hit =
  | { type: 'place'; side: 0; index: number }
  | { type: 'building'; side: number; index: number }
  | { type: 'wall'; side: number; id: number }
  | { type: 'squad'; side: number; id: number }
  | { type: 'linden'; side: 0 }
export interface View {
  x: number
  z: number
  yaw: number
  tilt: number
  distance: number
}
export const opening = (side = 0): View => ({
  x: side ? 33.0 : -1.0,
  z: side ? 12.4 : -7.4,
  yaw: side ? Math.PI + 0.145 : 0.145,
  tilt: 0.655,
  distance: 54.3,
})
export const realmView = (): View => ({ x: -6.6, z: -7.9, yaw: -0.32, tilt: 0.605, distance: 32 })
const tinge = new T.Color()
const ahead = new T.Vector3(),
  clip = new T.Vector3()
const ndc = new T.Vector2()
const drawing = new T.Vector2()
const ray = new T.Raycaster()
ray.layers.enable(ghostLayer)

function plumeTexture() {
  const c = document.createElement('canvas')
  c.width = c.height = 64
  const p = c.getContext('2d')!
  const a = p.createRadialGradient(32, 32, 1, 32, 32, 32)
  a.addColorStop(0, 'rgba(255,255,255,1)')
  a.addColorStop(0.493, 'rgba(255,255,255,.55)')
  a.addColorStop(1, 'rgba(255,255,255,0)')
  p.fillStyle = a
  p.fillRect(0, 0, 64, 64)
  return new T.CanvasTexture(c)
}
function release(obj: T.Object3D) {
  const unique = new Set<T.BufferGeometry>()
  obj.traverse(node => {
    if (node instanceof T.Mesh) unique.add(node.geometry)
    if (node instanceof T.InstancedMesh) {
      for (const g of node.userData.levels ?? []) unique.add(g)
      node.dispose()
    }
    if (node instanceof T.Sprite) node.material.dispose()
  })
  for (const g of unique) g.dispose()
  obj.removeFromParent()
}
/** When looking down an alley from inside another building, keep its
 * foundations and the shadow of the complete house. The cut is local to
 * that building, so neighbouring façades remain intact. */
function cutaway(shared: T.MeshLambertMaterial) {
  const plinth = shared.clone()
  plinth.customProgramCacheKey = () => 'courtyard'
  plinth.onBeforeCompile = (shader, renderer) => {
    shared.onBeforeCompile(shader, renderer)
    shader.vertexShader =
      'varying float vHeight;\n' +
      shader.vertexShader.replace('#include <begin_vertex>', '#include <begin_vertex>\n vHeight=position.y;')
    shader.fragmentShader =
      'varying float vHeight;\n' +
      shader.fragmentShader.replace(
        '#include <clipping_planes_fragment>',
        '#include <clipping_planes_fragment>\n if(vHeight>.24)discard;'
      )
  }
  return plinth
}
const sight = new T.Ray(),
  obstruction = new T.Vector3(),
  outline = new T.Box3()

class Structure extends T.Group {
  trim?: T.Mesh
  windows?: T.Material[]
  work?: FineWork[] | Kit
  /** The craft inside is at work. */
  busy = true
  /** Where the hungry wait, in world space. Castles only. */
  queue: Point[] = []
  baseRadius = 0
  top = 0
  lowered = false
  readonly boundary = new T.Box3()
  readonly faces: T.Mesh[] = []
  readonly flags: { geo: T.PlaneGeometry; size: number }[] = []
  readonly smoke: T.Vector3[] = []
  readonly lamps: T.Vector3[] = []
  readonly panes: { at: T.Vector3; out: T.Vector3; w: number; strong: boolean }[] = []
  readonly fumes: { p: T.Vector3; size: number }[] = []
  readonly fires: T.Vector3[] = []
  readonly motors: { mesh: T.Mesh; motor: Motor; y: number }[] = []
  readonly sails: T.Mesh[] = []
  /** The leafy part, which steps aside for a chosen house behind it. */
  crown?: T.Object3D
}

export type Progress = (step: number, title: string) => void
const pause = () => new Promise<void>(resolve => setTimeout(resolve, 0))

// Same shader inputs across chapters. Reuse CPU-side artwork, never keep
// the previous scene, WebGL renderer, landscape or people alive.
function palette(air: Air) {
  const lamplight = { value: 0 },
    frost = { value: 0 }
  const candlelight = Array.from({ length: 8 }, () => new T.Vector4(0, 0, 0, 0))
  const material = paintKit(lamplight, frost, candlelight, air)
  return { air, material, lamplight, frost, candlelight }
}
function display(canvas: HTMLCanvasElement, air: Air) {
  const renderer = new T.WebGLRenderer({
    canvas,
    antialias: false,
    alpha: false,
    powerPreference: 'high-performance',
  })
  return { renderer, pass: new Composite(renderer, air) }
}
interface Prepared {
  ink: ReturnType<typeof palette>
  screen: ReturnType<typeof display>
  land: Land
  people: People
  puffs: T.CanvasTexture
  horizon?: NonNullable<PlantResult['start']>['horizon']
  water: ReturnType<typeof water>
}
function gardening() {
  return new Worker(new URL('./groundskeeper.ts', import.meta.url), { type: 'module' })
}
function firstLandscape(state: State, catalog: Catalog, detail: Detail, software: boolean, progress: Progress) {
  if (typeof Worker === 'undefined' || typeof OffscreenCanvas === 'undefined') return
  return new Promise<{ worker: Worker; packet: PlantResult } | undefined>(resolve => {
    const worker = gardening()
    worker.onmessage = ({ data }: MessageEvent<PlantResult | 'ground' | 'wood'>) => {
      if (data === 'ground') progress(3, 'Die Wege werden gezogen')
      else if (data === 'wood') progress(4, 'Die Häuser werden errichtet')
      else resolve({ worker, packet: data })
    }
    worker.onerror = event => {
      event.preventDefault()
      worker.terminate()
      console.warn('Landscape worker unavailable', event.message)
      resolve(undefined)
    }
    const month = state.realm ? Math.floor((state.tick * 4) / catalog.march!.year) % 4 : 0
    worker.postMessage({
      catalog,
      state,
      month,
      detail,
      software,
      initial: true,
      models: new Set<string>(),
    } satisfies PlantRequest)
  }).catch(error => {
    console.warn('Landscape worker unavailable', error)
    return undefined
  })
}
async function slices(work: Iterable<void>, budget = 20) {
  let start = performance.now()
  for (const _ of work) {
    if (performance.now() - start < budget) continue
    await pause()
    start = performance.now()
  }
}
export class World {
  readonly scene = new T.Scene()
  readonly camera = new T.PerspectiveCamera(36, 1, 0.21, 310)
  readonly renderer: T.WebGLRenderer
  readonly canvas: HTMLCanvasElement
  readonly landscape: Land
  private readonly patches: GroundPatches
  private readonly sky = new T.HemisphereLight(0xe1ecff, 0x939397, 1.69)
  private readonly sun = new T.DirectionalLight(0xffebca, 2.38)
  private readonly mist = new T.Fog(0xc3dce3, 44, 106)
  private readonly horizon: ReturnType<Land['horizon']>
  private readonly glass: WaterMirror
  private readonly terrainWater: ReturnType<typeof water>
  private readonly ink: ReturnType<typeof palette>
  private readonly lamplight: { value: number }
  private readonly frost: { value: number }
  private readonly candlelight: T.Vector4[]
  private readonly candleRange = new Float32Array(8)
  readonly air: Air
  readonly material: ReturnType<typeof paintKit>
  private readonly plinth: ReturnType<typeof cutaway>
  private readonly town: T.Material
  readonly quarters: Quarters
  private readonly solidDepth: T.MeshDepthMaterial
  readonly surfaces: ReturnType<typeof surfacesOf>
  private surfaceVersion = 0
  readonly paints: FloraPaint
  private branchState = -1
  readonly puffs: T.CanvasTexture
  readonly pass: Composite
  readonly pace = new Pace()
  private readonly drift = new Weather()
  private readonly motes = new Motes()
  /** The weather as the scene shows it, from the rules' sky and the calendar. */
  readonly climate = new Climate()
  private readonly bolts = new Lightning()
  private readonly roofline = new Roofline()
  private readonly ruts: Ruts
  private readonly snowfield: Snowfield
  /** Not for machines that paint in software. */
  private readonly turf?: Turf
  private readonly eaves = new Eaves()
  private readonly dripShine = new T.Color()
  private roofsDirty = true
  private flashing = false
  private millTurn = 0
  private flagTurn = 0
  private groundKey = ''
  readonly blueprint: Blueprint
  readonly stakes: Stakes
  readonly lots: LotMarks
  readonly people: People
  private poses?: { state: State; tick: number; dt: number }
  private visibility?: Aperture
  private readonly pickables: T.Mesh[] = []
  private readonly structures = new T.Group()
  private readonly models = new Map<string, Structure>()
  private landKey = ''
  private rampartKey = ''
  private flora?: Woodland
  private geometryKey = ''
  private layout = ''
  private readonly flags: { geo: T.PlaneGeometry; size: number }[] = []
  private readonly trails: Hearths
  private readonly halos: Hearths
  private readonly chimneys: Hearth[] = []
  private readonly lights: Hearth[] = []
  private readonly panes: Pane[] = []
  private readonly windmills: T.Mesh[] = []
  private readonly engines: Structure[] = []
  /** Where the court linden stands, for the click. Null before the realm has one. */
  linden: Point | null = null
  private court?: Structure
  private gateClear = 0
  /** Places before the castle kitchen where the hungry queue with their bowls. Empty when all are fed. */
  breadline: Point[] = []
  private readonly ember = new T.MeshBasicMaterial({ vertexColors: true })
  private readonly cloth = [0, 1, 2].map(heraldry)
  private readonly flagPaint = [0, 1, 2, 2, 2].map(
    i => new T.MeshLambertMaterial({ map: this.cloth[i], side: T.DoubleSide })
  )
  private readonly posts: Point[]
  private shadowCenter: Point = [999, 999]
  private shadowAngle = Infinity
  private shadowTime = 0
  private sunAngle = 0
  private readonly struck = new T.Vector3()
  private readonly uploads: Uploads
  private readonly shade: SunShade
  private shadowZoom = 0
  private windFrame = -1
  private lastNight = -1
  private width = 0
  private height = 0
  private pitchBias = 0
  private movingUntil = 0
  private entrance = false
  private haste = 12.7
  private seatRank = 0
  detail: Detail
  /** Calm motion: no shaking of the view when a stone ball lands nearby. */
  calm = typeof matchMedia === 'function' && matchMedia('(prefers-reduced-motion: reduce)').matches
  view: View
  goal: View
  side = 0
  static async load(
    canvas: HTMLCanvasElement,
    catalog: Catalog,
    state: State,
    side: number,
    detail: Detail,
    progress: Progress,
    previous?: World
  ) {
    await pause()
    // the people come with the loading screen, fetched beside the textures
    prefetchHumans()
    const ink = previous?.ink
    const air = ink?.air ?? new Air()
    await pause()
    const screen = display(canvas, air)
    detail = furnished(detail, screen.pass.software)
    progress(2, 'Die Landschaft entsteht')
    const result = firstLandscape(state, catalog, detail, screen.pass.software, progress)
    await pause()
    const paints = ink ?? palette(air)
    const first = await result
    const seed = first?.packet.start
    progress(5, 'Wiesen und Wälder werden gesetzt')
    await pause()
    const land = new Land(catalog, state, screen.pass.software, seed?.base, seed?.terrain)
    const puffs = plumeTexture()
    await pause()
    const surface = water(land, air, seed?.water)
    await pause()
    progress(6, 'Das Gefolge versammelt sich')
    await pause()
    Kit.soft = detail.craft > 0
    const people = new People(land, paints.material, puffs, catalog.envoyTicks)
    await pause()
    const world = new World(canvas, catalog, state, side, detail, {
      ink: paints,
      screen,
      land,
      people,
      puffs,
      water: surface,
      horizon: seed?.horizon,
    })
    const humans = world.people.humans.load()
    await pause()
    await slices(world.parts())
    if (first && seed) {
      const { worker, packet } = first
      const forest = (world.flora = new Woodland(detail.flora, land.season.value))
      world.scene.add(forest)
      world.listen(worker)
      await slices(world.populate(forest, packet, seed.forms))
    }
    progress(7, 'Die Ortschaften werden bezogen')
    await pause()
    await slices(world.rebuild(state, false, first?.packet))
    await slices(world.quarters.ready())
    await Promise.all([world.paints.decoded, world.surfaces.ready])
    // Upload the largest maps before the first full draw. Yield between
    // allocations, especially when the driver emulates mip generation.
    for (const texture of [...world.surfaces.sheets, land.terrain.material.map, land.fine, land.shore]) {
      await pause()
      if (texture) world.renderer.initTexture(texture)
    }
    // Normally long done. On a slow line the valley opens without people
    // rather than with others; they step in once they are here.
    await Promise.race([humans, new Promise(ok => setTimeout(ok, 6000))])
    await pause()
    return world
  }
  private *parts() {
    for (const part of this.people.group.children) {
      prepareParts(part)
      yield
    }
  }
  private *populate(forest: Woodland, packet: PlantResult, forms: NonNullable<PlantResult['start']>['forms']) {
    for (const [i, form] of forms.entries()) {
      const stand = Stand.load(form, forest, this.material, this.paints)
      forest.catalogue.push(stand)
      stand.stage(packet.stands[i])()
      yield
    }
    for (const garden of packet.gardens) {
      if (!garden) continue
      const mesh = new T.Mesh(restore(garden.shape), garden.meadow ? this.paints.meadow : this.material)
      mesh.geometry.computeBoundingSphere()
      mesh.castShadow = garden.cast
      mesh.receiveShadow = true
      forest.gardens.add(mesh)
      yield
    }
  }
  constructor(
    canvas: HTMLCanvasElement,
    catalog: Catalog,
    state: State,
    side: number,
    detail: Detail,
    prepared?: Prepared
  ) {
    this.canvas = canvas
    this.side = side
    this.posts = catalog.posts
    this.ink = prepared?.ink ?? palette(new Air())
    this.air = this.ink.air
    this.lamplight = this.ink.lamplight
    this.frost = this.ink.frost
    this.candlelight = this.ink.candlelight
    this.material = this.ink.material
    this.plinth = cutaway(this.material)
    this.town = townPaint(this.material)
    this.quarters = new Quarters(this.material, this.town)
    this.structures.add(this.quarters)
    this.solidDepth = new T.MeshDepthMaterial({ side: T.DoubleSide, map: this.material.map })
    this.surfaces = surfacesOf(this.material)
    this.paints = new FloraPaint(this.material, this.air.uniforms.uWind)
    this.puffs = prepared?.puffs ?? plumeTexture()
    this.trails = new Hearths(this.puffs)
    this.halos = new Hearths(this.puffs, true)
    const screen = prepared?.screen ?? display(canvas, this.air)
    this.renderer = screen.renderer
    this.pass = screen.pass
    this.detail = furnished(detail, this.pass.software)
    this.renderer.shadowMap.enabled = true
    this.renderer.shadowMap.type = T.PCFShadowMap
    this.renderer.shadowMap.autoUpdate = false
    this.sun.castShadow = true
    this.sun.shadow.normalBias = 0.027
    this.sun.shadow.bias = -0.00019
    this.sun.shadow.radius = 1.42
    this.sun.shadow.intensity = 1
    this.sun.shadow.camera.near = 0.1
    this.sun.shadow.camera.far = 185
    this.scene.background = new T.Color(0xc3dce3)
    this.scene.fog = this.mist
    this.sky.layers.enable(1)
    this.sun.layers.enable(1)
    // The outline mask (layer 2) and the occluder pass draw unlit. Without
    // the lights there, three sees a new light setup twice a picture and
    // looks up the program of every lit material again, with fresh keys.
    for (const layer of [2, occluderLayer]) {
      this.sky.layers.enable(layer)
      this.sun.layers.enable(layer)
    }
    this.pass.first = primer(this.frost)
    this.uploads = new Uploads(this.renderer, this.scene)
    this.shade = new SunShade(this.renderer, this.sun, this.scene, this.uploads.stage)
    this.scene.add(this.sky, this.sun, this.sun.target)
    this.view = state.realm ? realmView() : opening(side)
    this.goal = { ...this.view }
    this.landscape = prepared?.land ?? new Land(catalog, state, this.pass.software)
    this.landscape.air = this.air
    this.ruts = new Ruts(this.pass.software || !detail.flora ? 1024 : 2048)
    this.snowfield = new Snowfield(this.landscape)
    this.scene.add(this.snowfield)
    if (!this.pass.software) this.scene.add((this.turf = new Turf(this.landscape, this.snowfield, this.paints)))
    this.air.uniforms.uRuts.value = this.ruts.texture
    this.air.uniforms.uLanes.value = this.ruts.close
    this.air.uniforms.uClose.value = this.ruts.window
    this.air.uniforms.uField.value.set(this.landscape.g.x0, this.landscape.g.z0, 0, 0)
    this.air.uniforms.uSpan.value.set(1 / (this.landscape.g.w - 1), 1 / (this.landscape.g.h - 1))
    this.patches = new GroundPatches(this.landscape.terrain)
    if (this.pass.software) {
      this.material.map!.anisotropy = 1
      this.landscape.terrain.material.map!.anisotropy = 1
    }
    this.people = prepared?.people ?? new People(this.landscape, this.material, this.puffs, catalog.envoyTicks)
    this.people.humans.lights(this.lamplight, this.candlelight)
    this.people.humans.prepare = () => this.prepareSkinned(this.people.humans)
    this.people.fauna.beasts.lights(this.lamplight, this.candlelight)
    this.people.fauna.beasts.prepare = () => this.prepareSkinned(this.people.fauna.beasts)
    this.blueprint = new Blueprint(this.material, this.landscape, side)
    this.stakes = new Stakes(this.material, this.landscape, side)
    this.scene.add(this.stakes.group)
    this.lots = new LotMarks(this.landscape)
    this.scene.add(this.lots.group)
    this.scene.add(
      this.people.group,
      this.blueprint.group,
      this.trails,
      this.halos,
      this.drift,
      this.bolts,
      this.eaves,
      this.motes
    )
    this.shade.actors = this.people.group
    this.actors(state, state.tick, 0.016)
    this.terrainWater = prepared?.water ?? water(this.landscape, this.air)
    this.glass = new WaterMirror(this.terrainWater, this.landscape)
    this.applyDetail()
    this.terrainWater.layers.set(1)
    this.horizon = this.landscape.horizon(prepared?.horizon)
    this.scene.add(this.patches, this.horizon, this.terrainWater, this.structures)
    this.scene.matrixWorldAutoUpdate = false
    this.pass.bodies = this.structures
    this.pass.leaves = this.paints.first
    if (!prepared) this.refresh(state)
    this.resize()
  }
  private structure(m: HouseKit & { trim?: Kit }, at: Point, y: number, rotation: number, hit?: Hit) {
    const group = new Structure()
    group.position.set(at[0], y, at[1])
    group.rotation.y = rotation
    if (m.trim) group.work = m.trim
    else if (this.detail.craft >= 2 && m.work.length) group.work = m.work
    const model = m.mesh(this.material)
    if (hit?.type === 'building' || hit?.type === 'place') {
      distanceModel(model, this.detail.craft)
      // Both paints have identical defines on low. Keep the panes and
      // their lit atlas texels, without a second submission per house.
      if (Array.isArray(model.material)) {
        if (!this.detail.craft) model.material = this.material
        else group.windows = model.material
      }
    }
    // Companies behind a house or a wall keep a thin outline.
    model.layers.enable(occluderLayer)
    model.layers.enable(bodyLayer)
    if (hit) {
      model.userData.hit = hit
      group.faces.push(model)
    }
    group.add(model)
    if (m.sails) {
      const o = sails().mesh(this.material, false)
      o.position.set(...m.sails)
      if (hit) {
        o.userData.hit = hit
        group.faces.push(o)
      }
      o.layers.set(1)
      o.castShadow = o.userData.moves = true
      group.add(o)
      group.sails.push(o)
    }
    for (const f of m.flags) {
      const geo = new T.PlaneGeometry(1.38 * f.size, 0.711 * f.size, 12, 2)
      geo.translate(0.69 * f.size, -0.356 * f.size, 0)
      const cloth = new T.Mesh(geo, this.flagPaint[f.side])
      cloth.position.set(...f.p)
      cloth.rotation.y = 0.183 - rotation + f.yaw
      cloth.layers.set(1)
      cloth.castShadow = cloth.userData.moves = true
      group.add(cloth)
      group.flags.push({ geo, size: f.size })
    }
    if (m.leaves && !m.leaves.empty) {
      // One instance, so the trees' paint sways it with the wind.
      const o = new T.InstancedMesh(m.leaves.geometry(), this.paints.leaves, 1)
      o.customDepthMaterial = this.paints.depth
      o.castShadow = o.receiveShadow = true
      if (hit) o.userData.hit = hit
      o.layers.set(hit ? 1 : 0)
      group.add(o)
      group.crown = o
    }
    for (const p of m.smoke) group.smoke.push(new T.Vector3(...p))
    for (const p of m.lights) group.lamps.push(new T.Vector3(...p))
    // Boarded houses keep no lamp, and their windows throw no light.
    if (m.lights.length || m.panes.some(p => p.strong))
      for (const p of m.panes)
        group.panes.push({
          at: new T.Vector3(...p.at),
          out: new T.Vector3(...p.out).normalize(),
          w: p.w,
          strong: !!p.strong,
        })
    for (const f of m.fumes) group.fumes.push({ p: new T.Vector3(...f.p), size: f.size })
    for (const p of m.fires) group.fires.push(new T.Vector3(...p))
    for (const motor of m.motors) {
      const glow = motor.motion === 'glow'
      const o = motor.kit.mesh(glow ? this.ember : this.material, !glow, !glow)
      o.position.set(...motor.at)
      o.rotation.order = 'YXZ'
      o.rotation.y = motor.yaw
      o.layers.set(1)
      o.userData.moves = true
      if (hit && !glow) {
        o.userData.hit = hit
        group.faces.push(o)
      }
      group.add(o)
      group.motors.push({ mesh: o, motor, y: motor.at[1] })
    }
    this.structures.add(group)
    return group
  }
  private building(b: Building, i: number, side: number, state: State, plan: Plan, packed?: PackedHouse) {
    const [x, z] = b.at
    const { m, yaw, soup } = packed ? unpackHouse(packed) : raise(b, i, side, state, plan, this.detail.craft)
    const group = this.structure(m, b.at, this.landscape.y(x, z) + 0.035, b.bearing ?? yaw, {
      type: 'building',
      side,
      index: i,
    })
    group.baseRadius = b.kind === 'castle' && state.realm && b.rank < 2 ? 3.2 + b.rank * 0.8 : radius(b.kind)
    if (soup.length) {
      group.updateMatrix()
      group.queue = soup.map(p => {
        const v = new T.Vector3(...p).applyMatrix4(group.matrix)
        return [v.x, v.z] as Point
      })
    }
    if (b.kind === 'castle' && (!state.realm || b.rank === 2)) group.scale.y = 0.902
    return group
  }
  /** Ribbons of guilds with three open leaves, and the guilds holding a letter. */
  private boughs(state: State) {
    const book = this.landscape.march?.linden
    const leaves = state.realm!.linden.opened.map(t => t > 0)
    const ribbons = [0, 1, 2, 3, 4, 5].map(
      g => leaves.filter((o, i) => o && book?.leaves[i]?.guild === g).length >= 3
    )
    const letters = [0, 1, 2, 3, 4, 5].map(g => {
      const c = state.towns[0].charters[g]
      return c !== null && c !== undefined
    })
    return { stage: growth(leaves.filter(Boolean).length), ribbons, letters }
  }
  /** Everything the court linden shows, as part of the model key. */
  private lindenKey(state: State) {
    if (!state.realm?.linden || !this.linden) return ''
    const { stage, ribbons, letters } = this.boughs(state)
    return [
      'linden',
      this.linden?.map(v => v.toFixed(2)),
      stage,
      ribbons.map(Number).join(''),
      letters.map(Number).join(''),
      this.detail.flora,
    ].join(':')
  }
  private lindenTree(state: State) {
    const { stage, ribbons, letters } = this.boughs(state)
    return linden(stage, ribbons, letters, this.detail.flora)
  }
  /** A run of town wall or a gate. The run draws as one, and every length in
   * it keeps a hidden box of its own for the pointer. */
  private rampart(part: Rampart | NonNullable<PlantResult['walls']>[number][number], side: number) {
    // A cached key never calls the factory in refresh().
    const { kit, picks } = 'build' in part ? part.build() : { kit: unpackHouse(part.shape!).m, picks: part.picks! }
    const group = this.structure(
      kit,
      [0, 0],
      0,
      0,
      part.gate === undefined ? undefined : { type: 'wall', side, id: part.gate }
    )
    const body = group.children[0] as T.Mesh
    body.name = 'wall'
    distanceModel(body, this.detail.craft)
    for (const p of picks) {
      const box = wallPick(p, side, this.material)
      group.add(box)
      group.faces.push(box)
    }
    return group
  }
  revision = 0
  private lampKey = ''
  private gardener?: Worker
  private planting?: { state: State; key: string }
  private waiting?: State
  private remote = false
  private primed?: Promise<void>
  private stopGardener() {
    this.gardener?.terminate()
    this.gardener = undefined
    this.landscape.pastures.remote = false
    this.planting = this.waiting = undefined
  }
  private plant(state: State, month: number, catalog?: Catalog) {
    const job: PlantRequest = {
      state,
      month,
      detail: this.detail,
      software: this.pass.software,
      catalog,
      models: new Set(this.models.keys()),
    }
    if (catalog) {
      job.base = this.landscape.seed()
      this.gardener!.postMessage(job, [job.base.data.buffer])
    } else this.gardener!.postMessage(job)
  }
  private beginGardening(state: State, catalog: Catalog) {
    if (this.gardener || typeof Worker === 'undefined' || typeof OffscreenCanvas === 'undefined') return
    let worker: Worker
    try {
      worker = gardening()
    } catch (error) {
      console.warn('Landscape worker unavailable', error)
      return
    }

    return new Promise<void>(ready => {
      this.listen(worker, ready)
      this.plant(state, this.landscape.season.value, catalog)
    })
  }
  private listen(worker: Worker, ready: () => void = () => {}) {
    this.gardener = worker
    worker.onmessage = ({ data }: MessageEvent<PlantResult | WallResult | ImageBitmap | undefined>) => {
      if (this.gardener !== worker) return
      if (!data) {
        ready()
        return
      }
      if (data instanceof ImageBitmap) {
        const map = this.landscape.terrain.material.emissiveMap!
        if (map.image instanceof ImageBitmap) map.image.close()
        map.image = data
        map.needsUpdate = true
        this.revision++
        this.pass.invalidate()
        return
      }
      if ('ground' in data) this.stage(data, worker)
      else this.receive(data, [])
    }
    worker.onerror = event => {
      console.warn('Landscape worker unavailable', event.message)
      const latest = this.waiting ?? this.planting?.state
      this.stopGardener()
      ready()
      if (latest) this.refresh(latest, true)
    }
  }
  // On WebViews without OffscreenCanvas keep the old wall pickable until
  // all its replacements are ready, building at most one run per frame.
  private localRepairs(state: State, key: string) {
    const job = (this.planting = { state, key })
    const walls: WallResult['walls'] = state.towns.map(() => [])
    const work = state.towns.flatMap((t, side) =>
      ramparts(
        t.walls,
        t.buildings[0]?.at ?? [0, 0],
        side,
        (x, z) => this.landscape.y(x, z),
        this.detail.craft,
        t.survey?.stakes[0]
      ).map(part => ({ side, part }))
    )
    let index = 0
    const next = () => {
      if (this.planting !== job) return
      while (index < work.length) {
        const { side, part } = work[index++]
        const { key, gate } = part
        if (this.models.has(key)) {
          walls[side].push({ key, gate })
          continue
        }
        const { kit, picks } = part.build()
        walls[side].push({ key, gate, picks, shape: packHouse({ m: kit, soup: [], yaw: 0 }, this.detail.craft) })
        requestAnimationFrame(next)
        return
      }
      this.receive({ walls }, [])
    }
    requestAnimationFrame(next)
  }
  private stage(packet: PlantResult, worker: Worker) {
    const flora = this.flora!
    const changes: (() => void)[] = []
    const gardens = flora.gardens.children.slice(0, packet.gardens.length)
    let garden = 0
    let index = 0
    const advance = () => {
      if (worker !== this.gardener) return
      const start = performance.now()
      while (index < packet.stands.length) {
        changes.push(flora.catalogue[index].stage(packet.stands[index], packet.dirty, this.visibility))
        index++
        if (performance.now() - start > 2) {
          requestAnimationFrame(advance)
          return
        }
      }
      while (garden < packet.gardens.length) {
        const g = packet.gardens[garden++]
        if (!g) continue
        const mesh = new T.Mesh(restore(g.shape), g.meadow ? this.paints.meadow : this.material)
        mesh.geometry.computeBoundingSphere()
        mesh.castShadow = g.cast
        mesh.receiveShadow = true
        gardens[garden - 1] = mesh
        if (performance.now() - start > 2) {
          requestAnimationFrame(advance)
          return
        }
      }
      changes.push(() => {
        const old = flora.gardens.children
        if (old.length === gardens.length && old.every((mesh, i) => mesh === gardens[i])) return
        // Match the worker order even if a changed strip precedes a reused one.
        for (let i = old.length - 1; i >= 0; i--) if (gardens[i] !== old[i]) release(old[i])
        flora.gardens.clear()
        for (const mesh of gardens) flora.gardens.add(mesh)
      })
      requestAnimationFrame(() => {
        if (worker !== this.gardener) return
        this.receive(packet, changes)
      })
    }
    advance()
  }
  private receive(packet: PlantResult | WallResult, changes: (() => void)[]) {
    for (const apply of changes) apply()
    const next = this.waiting
    const { state, key } = this.planting!
    this.planting = this.waiting = undefined
    this.refresh(state, false, packet, key)
    if (next) {
      const worker = this.gardener
      this.waiting = next
      requestAnimationFrame(() => {
        if (this.gardener !== worker || this.waiting !== next) return
        this.waiting = undefined
        this.refresh(next, true)
      })
    }
  }
  /** Compile the skinned people or beasts against the same linear target
   * and lights as the scene. The batches are still empty. A tiny first use also binds their buffers and
   * exercises the custom depth shader that compileAsync alone misses. */
  private async prepareSkinned(humans: { group: T.Group; prepare?: () => Promise<void> }) {
    const stage = new T.Scene()
    stage.fog = this.mist
    const light = this.sun.clone()
    light.shadow.mapSize.set(4, 4)
    stage.add(this.sky.clone(), light, light.target)
    const textures = new Set<T.Texture>()
    for (const child of humans.group.children) {
      if (!(child instanceof T.Mesh)) continue
      const copy = child.clone()
      copy.visible = true
      copy.customDepthMaterial = child.customDepthMaterial
      stage.add(copy)
      const m = child.material as T.MeshLambertMaterial
      if (m.map) textures.add(m.map)
      if (m.normalMap) textures.add(m.normalMap)
    }
    const camera = new T.PerspectiveCamera()
    camera.layers.enableAll()
    const r = this.renderer
    const target = new T.WebGLRenderTarget(4, 4, { type: T.HalfFloatType })
    // Never leave a temporary render target bound across an await.
    const offscreen = <A>(work: () => A) => {
      const saved = r.getRenderTarget(),
        shadow = r.shadowMap.needsUpdate
      try {
        r.setRenderTarget(target)
        return work()
      } finally {
        r.setRenderTarget(saved)
        r.shadowMap.needsUpdate = shadow
      }
    }
    try {
      await offscreen(() => r.compileAsync(stage, camera))
      for (const texture of textures) {
        await pause()
        if (!humans.prepare) return
        r.initTexture(texture)
      }
      await pause()
      if (!humans.prepare) return
      offscreen(() => {
        r.shadowMap.needsUpdate = this.detail.shade >= 2
        r.render(stage, camera)
      })
    } finally {
      target.dispose()
      light.dispose()
    }
  }
  /** Start once under the loading screen. Compile against a linear target
   * just like the scene pass, including invisible rain and actor meshes. */
  prepare(state: State, catalog: Catalog) {
    if (this.primed) return this.primed
    this.catalog = catalog
    const target = new T.WebGLRenderTarget(1, 1, { type: T.HalfFloatType })
    const saved = this.renderer.getRenderTarget()
    this.renderer.setRenderTarget(target)
    // A shadow refresh immediately after the marker pass sees an empty
    // light list. Prepare both rigid and instanced depth variants as well.
    const empty = new T.Scene()
    const block = new T.BoxGeometry()
    const instanced = new T.InstancedMesh(block, this.solidDepth, 1)
    instanced.setColorAt(0, new T.Color())
    empty.add(new T.Mesh(block, this.solidDepth), instanced)
    const programs = Promise.all([
      this.renderer.compileAsync(this.scene, this.camera),
      this.renderer.compileAsync(empty, this.camera),
      this.rehearse(),
    ])
    block.dispose()
    instanced.dispose()
    this.renderer.setRenderTarget(saved)
    target.dispose()
    return (this.primed = Promise.all([programs, this.beginGardening(state, catalog)]).then(async () => {
      await pause()
      // Exercise the first battle's solid, marker and composite variants on
      // a tiny stage. Nothing is attached to the live scene or its shadow.
      const stage = new T.Scene()
      const camera = new T.PerspectiveCamera(36, 1, 0.21, 310)
      camera.position.z = 3
      camera.updateMatrixWorld()
      stage.fog = this.mist
      const geometry = new T.BoxGeometry()
      const example = this.people.colours.children.find(
        m => m instanceof T.InstancedMesh && m.layers.isEnabled(2)
      ) as T.InstancedMesh | undefined
      if (!example) {
        geometry.dispose()
        return
      }
      const mark = new T.InstancedMesh(geometry, example.material, 1)
      mark.layers.set(2)
      const wall = new T.Mesh(geometry, this.material)
      const tree = new T.InstancedMesh(geometry, this.material, 1)
      wall.layers.set(occluderLayer)
      tree.layers.set(occluderLayer)
      tree.setColorAt(0, new T.Color())
      // Three submits shadows before updating the light list. Right after
      // the mask it is empty, while the new pass already has a shadow map.
      // Exercise that exact pair of depth programs under the loading screen.
      const light = new T.DirectionalLight()
      light.castShadow = wall.castShadow = tree.castShadow = true
      light.shadow.camera.layers.set(occluderLayer)
      light.shadow.mapSize.set(4, 4)
      this.renderer.shadowMap.needsUpdate = true
      stage.add(mark, wall, tree, light)
      this.people.primeInfantry(stage, this.solidDepth)
      const size = this.renderer.getSize(new T.Vector2())
      this.renderer.setSize(32, 32, false)
      this.pass.marks = 1
      this.pass.render(stage, camera, 10, this.detail, false, this.sun)
      this.pass.marks = 0
      this.pass.invalidate()
      this.pass.forget()
      this.renderer.setSize(size.x, size.y, false)
      light.dispose()
      mark.dispose()
      tree.dispose()
      geometry.dispose()
    }))
  }
  private catalog?: Catalog
  refresh(state: State, deferred = false, packet?: PlantResult | WallResult, preparedKey?: string) {
    // During play publish the complete set atomically. Under the loading
    // screen the same work can yield between any two buildings.
    const jobs = this.rebuild(state, deferred, packet, preparedKey)
    while (!jobs.next().done) continue
  }
  private *rebuild(state: State, deferred = false, result?: PlantResult | WallResult, preparedKey?: string) {
    const packet = result && 'ground' in result ? result : undefined
    if (deferred && !this.planting) this.waiting = undefined
    if (this.planting && deferred) {
      this.waiting = state
      return
    }
    this.seatRank = state.towns[0].buildings[0]?.rank ?? 0
    this.stakes.mark(state.towns.flatMap(t => t.survey?.stakes ?? []))
    const month = state.realm ? Math.floor((state.tick * 4) / this.landscape.march!.year) % 4 : 0
    almanac.season = month
    almanac.crop = state.realm?.diet.crop ?? 0
    state.towns.forEach((t, i) => {
      const room = t.space * t.stock.length
      const held = t.stock.reduce((a, n) => a + Math.min(n, t.space), 0)
      almanac.fill[i] = room > 0 ? Math.min(2, Math.floor((held / room) * 3)) : 0
      almanac.hunger[i] = t.hunger
    })
    const landKey =
      preparedKey ??
      month +
        'c' +
        almanac.crop +
        '#' +
        String(this.detail.flora) +
        (state.realm?.feast?.until ?? '') +
        (state.realm?.visits.map(v => Number(v.burnt > state.tick)).join('') ?? '') +
        (this.landscape.march?.nobles.houses
          .map(h => {
            const v = state.realm!.visits[h.home]
            return !v.known ? '?' : v.burnt > state.tick ? '!' : '*'
          })
          .join('') ?? '') +
        state.towns
          .map(t =>
            JSON.stringify([
              t.paving,
              t.buildings.map(b => b && [b.kind, b.at, b.path, b.bearing, b.rank, built(b)]),
              t.walls.map(w => [w.a, w.b]),
            ])
          )
          .join('#')
    const rampartKey = state.towns
      .map(
        t =>
          t.walls.map(w => [w.id, w.kind, w.open, w.iron, wearOf(w)].join(':')).join('|') +
          JSON.stringify(t.survey?.stakes[0] ?? null)
      )
      .join('#')
    if (!this.gardener && deferred && landKey === this.landKey && rampartKey !== this.rampartKey) {
      this.localRepairs(state, landKey)
      return
    }
    if (this.gardener && deferred && (landKey !== this.landKey || rampartKey !== this.rampartKey)) {
      this.planting = { state, key: landKey }
      this.landscape.pastures.remote = true
      // Structured cloning can itself take a couple of milliseconds.
      // Let the input handler return before handing over the snapshot.
      const current = this.planting
      setTimeout(() => {
        if (this.planting !== current) return
        if (landKey !== this.landKey) this.plant(state, month)
        else
          this.gardener!.postMessage({
            runs: state.towns.map(t => ({
              walls: t.walls,
              home: t.buildings[0]?.at ?? [0, 0],
              next: t.survey?.stakes[0],
            })),
            models: new Set(this.models.keys()),
            detail: this.detail,
          } satisfies WallRequest)
      }, 0)
      return
    }
    this.landscape.season.value = month
    const watches = new Set(
      state.squads.filter(u => u.entrance && u.station !== 0).map(u => u.side + '-' + u.station)
    )
    const key =
      landKey +
      this.detail.craft +
      (state.realm?.visits.map(v => (v.claimed ? '2' : v.known ? '1' : '0')).join('') ?? '') +
      [...watches].join('/') +
      '#' +
      this.lindenKey(state) +
      state.towns
        .map(
          (t, s) =>
            t.buildings
              .map(b => b && [built(b), b.rank, b.masons > 0, b.guild?.trade, look(b, s), busy(b)])
              .join('/') +
            '-' +
            heap(t) +
            '-' +
            t.keep +
            t.infirmary
        )
        .join('#') +
      '#' +
      rampartKey
    this.rampartKey = rampartKey
    if (key === this.geometryKey) return
    const layout = landKey.slice(landKey.indexOf('#')) + key.slice(landKey.length)
    const unchanged = packet && layout === this.layout && !state.realm?.feast
    this.layout = layout
    this.pass.invalidate()
    this.glass.invalidate()
    this.geometryKey = key
    this.revision++
    this.frost.value = month === 3 ? 1 : 0
    // Gates, upgrades and newly completed buildings change only their own
    // model. Keep the surrounding forest, shadows on the ground and paths.
    if (landKey !== this.landKey) {
      this.landKey = landKey
      if (packet && this.flora) {
        this.landscape.accept(packet.ground, this.renderer)
        if (packet.bounds) this.patches.accept(packet.bounds)
        this.landscape.pastures.remote = true
        this.landscape.pastures.herds = packet.herds
        this.landscape.pastures.rooks = packet.rooks
        this.flora.staged = true
        this.flora.season = month
        this.flora.court = packet.court

        this.remote = true
      } else {
        if (this.flora && (this.remote || this.flora.level !== this.detail.flora || this.flora.season !== month)) {
          release(this.flora)
          this.flora = undefined
        }
        this.remote = false
        this.landscape.paint(state)
        this.landscape.fair = fairground(this.landscape, state, this.landscape.fair)
        this.flora = vegetation(
          this.landscape,
          state,
          this.material,
          this.paints,
          this.detail.flora,
          this.pass.software,
          this.flora instanceof Flora ? this.flora : undefined
        )
        this.landscape.finish()
        if (!this.flora.parent) this.scene.add(this.flora)
      }
    }
    if (unchanged) {
      this.lastNight = -1
      this.shade.restart()
      return
    }
    this.pickables.length =
      this.flags.length =
      this.chimneys.length =
      this.lights.length =
      this.windmills.length =
      this.panes.length =
        0
    this.engines.length = 0
    const used = new Set<string>()
    const add = (id: string, make: () => Structure) => {
      used.add(id)
      let group = this.models.get(id)
      if (!group) {
        group = make()
        group.matrixAutoUpdate = false
        group.updateMatrix()
        this.models.set(id, group)
      }
      this.pickables.push(...group.faces)
      this.windmills.push(...group.sails)
      this.flags.push(...group.flags)
      for (const p of group.smoke) this.chimneys.push({ at: p.clone().applyMatrix4(group.matrix), home: group })
      for (const p of group.lamps) this.lights.push({ at: p.clone().applyMatrix4(group.matrix), home: group })
      for (const p of group.panes)
        this.panes.push({
          ...p,
          at: p.at.clone().applyMatrix4(group.matrix),
          out: p.out.clone().transformDirection(group.matrix),
        })
      for (const f of group.fumes)
        this.chimneys.push({ at: f.p.clone().applyMatrix4(group.matrix), home: group, work: true, size: f.size })
      for (const p of group.fires)
        this.lights.push({ at: p.clone().applyMatrix4(group.matrix), home: group, work: true })
      if (group.motors.length) this.engines.push(group)
      return group
    }
    this.people.roofs.clear()
    for (const [s, t] of state.towns.entries()) {
      for (const [i, b] of t.buildings.entries()) {
        if (!b) continue
        const plan =
          packet?.plans.get(s * 1000 + i) ??
          buildingPlan(t, s, i, b, watches, this.detail.craft, this.landscape.y(...b.at))
        const group = add(plan.id, () => this.building(b, i, s, state, plan, packet?.houses.get(plan.id)))
        group.busy = busy(b)
        if (b.kind === 'castle' && s === 0) this.breadline = group.queue
        this.people.roofs.set(s * 1000 + i, group)
        yield
      }
      const home = t.buildings[0]?.at ?? [0, 0]
      const next = t.survey?.stakes[0]
      const runs =
        result?.walls[s] ?? ramparts(t.walls, home, s, (x, z) => this.landscape.y(x, z), this.detail.craft, next)
      for (const part of runs) {
        add(part.key, () => this.rampart(part, s))
        yield
      }
    }
    // The court linden, grown by the leaves that have opened.
    this.court = undefined
    this.linden = this.flora?.court ?? null
    if (this.linden && state.realm) {
      const p = this.linden
      this.court = add(this.lindenKey(state), () =>
        this.structure(this.lindenTree(state), p, this.landscape.y(...p) + 0.02, (p[0] * 7 + p[1] * 3) % tau, {
          type: 'linden',
          side: 0,
        })
      )
    }
    if (state.realm && this.landscape.march) {
      const ornate = this.detail.craft >= 2
      const fair = this.landscape.fair
      if (fair) {
        const { center, size, wedding } = fair
        add(['festival', wedding, center, size, ornate].join(':'), () => {
          const s = this.structure(feastHall(wedding, ornate), center, this.landscape.walk(...center) + 0.034, 0)
          s.scale.setScalar(size)
          return s
        })
      }
      for (const [i, place] of this.landscape.march.places.entries()) {
        const v = state.realm!.visits[i]
        if (!v.known || (place.kind === 'ruin' && v.claimed)) continue
        const id = placeKey(state, i, this.detail.craft)
        const packed = packet?.houses.get(id)
        add(id, () =>
          this.structure(
            packed
              ? unpackHouse(packed).m
              : landmark(place.kind, v.claimed, ornate, place.house, v.burnt > state.tick),
            place.at,
            this.landscape.y(...place.at) + 0.018,
            0,
            { type: 'place', side: 0, index: i }
          )
        )
        yield
      }
    }
    if (this.landscape.river) add('bridge', () => this.structure(bridge(), [16, 2.5], 0, 0))
    if (state.banners)
      this.posts.forEach(([x, z], i) => {
        const crossing = this.landscape.river && i === 1
        const p: Point = [x, z + (crossing ? -1.03 : -0.93)]
        add('flag' + i, () => this.structure(boundary(i, crossing), p, this.landscape.walk(...p), 0))
      })
    for (const [id, model] of this.models)
      if (!used.has(id)) {
        release(model)
        this.models.delete(id)
      }
    this.structures.updateMatrixWorld()
    if (!this.pass.software) this.quarters.sync([...this.models.values()].map(m => m.children[0] as T.Mesh))
    // The crown and bole sit in a separate wind-animated mesh above the bench.
    if (this.court?.boundary.isEmpty()) this.court.boundary.setFromObject(this.court)
    for (const group of this.models.values())
      if (group.baseRadius && group.top === 0) {
        const shape = group.faces[0].geometry
        if (!shape.boundingBox) shape.computeBoundingBox()
        group.top = shape.boundingBox!.max.y
        group.boundary.copy(shape.boundingBox!).applyMatrix4(group.matrixWorld)
      }
    this.ruts.draw(this.landscape.roads, this.landscape.ownRoads, this.landscape.g)
    this.snowfield.level()
    const lights = this.lights.map(s => s.at)
    const lampKey = [...lights, ...this.panes.map(p => p.at)].map(v => [v.x, v.y, v.z].join()).join('/')
    if (lampKey !== this.lampKey) {
      this.lampKey = lampKey
      if (this.gardener) this.gardener.postMessage({ lights, panes: this.panes })
      else this.landscape.lanterns(lights, this.panes)
    }
    this.roofsDirty = true
    this.lastNight = -1
    this.shade.touch(true)
  }
  toFeast(state: State) {
    const fair = this.landscape.fair
    this.lookAt(fair?.center ?? [-7, -6.8], fair ? 14.8 * fair.size : 24)
    if (!fair) return
    // Test several views of the aisle. In particular a mill may be clear
    // of the tables while its sails reach far across the spectator's view.
    const { center, size } = fair
    const y = this.landscape.y(...center)
    let best = Infinity
    for (const tilt of [0.447, 0.556, 0.641, 0.731, 0.84])
      for (const yaw of [-0.17, 0.18, 0, 0.371, -0.356, 0.641, -0.637, 0.879, -0.88]) {
        let penalty = Math.abs(yaw + 0.105) * 0.55 + (tilt - 0.447) * 2.1
        for (const b of state.towns[0].buildings) {
          if (!b) continue
          let x = b.at[0] - center[0],
            z = b.at[1] - center[1]
          if (b.kind === 'mill') {
            x += Math.sin(b.bearing ?? 0.194) * 1.44
            z += Math.cos(b.bearing ?? 0.194) * 1.44
          }
          const depth = x * Math.sin(yaw) + z * Math.cos(yaw)
          const lateral = Math.abs(x * Math.cos(yaw) - z * Math.sin(yaw))
          if (depth < 0 || depth > this.goal.distance + 2) continue
          const castle = b.kind === 'castle',
            mill = b.kind === 'mill'
          const r = mill ? 2.16 : castle ? 3.38 : 1.689
          const top = this.landscape.y(...b.at) - y + (mill ? 6.01 : castle ? 7.8 : b.kind === 'tower' ? 4.9 : 3.58)
          const hidden = top - (depth - 0.524 * r) * Math.tan(tilt)
          if (hidden <= -0.45) continue
          const overlap = 3.05 * size + r - lateral
          if (overlap > 0) penalty += overlap * clamp((hidden + 0.45) / 1.61) * 1.98
        }
        if (penalty < best) {
          best = penalty
          this.goal.yaw = yaw
          this.goal.tilt = tilt
        }
      }
  }
  resize(force = false) {
    const w = this.canvas.clientWidth,
      h = this.canvas.clientHeight
    if (!w || !h || (!force && w === this.width && h === this.height)) return
    this.width = w
    this.height = h
    const max = this.renderer.capabilities.maxTextureSize
    const tablet = navigator.maxTouchPoints > 1 && matchMedia('(pointer:coarse)').matches
    const { ratio, scale } = resolution(w, h, this.detail.clarity, this.pass.software, max, tablet)
    // The screen keeps its size. Only the drawn picture shrinks under load.
    this.pass.scale = scale * this.pace.scale
    this.renderer.setPixelRatio(ratio)
    this.renderer.setSize(w, h, false)
    this.flora?.invalidate()
    this.camera.aspect = w / h
    this.camera.fov = 36 + clamp(1.37 - w / h, 0, 0.8) * 14
    this.camera.updateProjectionMatrix()
    this.pitchBias = clamp(1.13 - w / h) * 0.111
    const { shade } = this.detail,
      { software } = this.pass
    const sizes = software ? [1024, 1536, 2048, 3072] : tablet ? [1024, 1536, 2048, 2048] : [1536, 2048, 2048, 2560]
    this.shade.configure(Math.min(max, sizes[shade]), software && shade < 2)
    this.shade.touch()
  }
  private applyDetail() {
    Kit.soft = this.detail.craft > 0
    this.people.humans.plain = this.detail.craft === 0
    this.pace.reset()
    this.terrainWater.material.uniforms.uDetail.value = this.detail.water
    this.renderer.shadowMap.type = this.pass.software && this.detail.shade < 2 ? T.BasicShadowMap : T.PCFShadowMap
    this.shade.layers.set(0)
    this.shade.layers.enable(sunLayer)
    if (this.detail.shade >= 2 || !this.pass.software) this.shade.layers.enable(1)
    this.shade.casting = this.detail.shade >= 2 || !this.pass.software
    this.shade.restless = this.pass.temporal
    this.shade.slices = this.pass.software ? 1 : 6
    this.landscape.terrain.castShadow = this.detail.shade > 1
    this.paints.sway.value = [0, 0.32, 0.71, 1][this.detail.flora]
    this.shade.touch(true)
    this.material.map!.anisotropy = this.pass.software ? 1 : [1, 2, 4, 8][this.detail.craft]
    this.material.map!.needsUpdate = true
    this.landscape.detail.value = this.detail.flora
    this.dress()
    this.landscape.fine.anisotropy = this.pass.software ? 1 : [1, 2, 4, 8][this.detail.flora]
    this.landscape.fine.needsUpdate = true
    this.pass.invalidate()
  }
  private cover: Cover = 0
  private flooded = false
  private dress() {
    this.landscape.dress(this.cover, this.flooded)
    surfaceLevel(this.material, this.detail.craft, this.pass.software, this.cover, this.plinth, this.town)
  }
  private seasons?: T.Group
  private rehearse() {
    this.undress()
    this.seasons = wardrobe(this.material, this.detail.craft, this.pass.software)
    this.seasons.add(...this.landscape.wardrobe())
    return this.renderer.compileAsync(this.seasons, this.camera, this.scene)
  }
  private undress() {
    for (const o of this.seasons?.children ?? []) ((o as T.Mesh).material as T.Material).dispose()
    this.seasons = undefined
  }
  setQuality(q: Detail, state: State) {
    this.stopGardener()
    this.detail = furnished(q, this.pass.software)
    this.applyDetail()
    this.refresh(state)
    if (this.catalog) this.beginGardening(state, this.catalog)
    this.resize(true)
  }
  private lastLight = ''
  /** Fixed weather for pictures and tests. */
  forecast?: Forecast
  /** The season as a continuous number: 0 on the first day of spring, 4 a
   * year later. Light, haze and ground follow it without a step. */
  calendar = 0.5
  setNight(night: number, angle: number) {
    const n = clamp(night)
    const season = this.calendar
    const { cloud, rain, dark, fog, snow, flash, glow, dip, bow, wet } = this.air
    const key = [
      n.toFixed(4),
      angle.toFixed(3),
      season.toFixed(3),
      ...[cloud, rain, dark, fog, snow, flash, glow, dip, bow].map(v => v.toFixed(3)),
      Math.round(wet * 20),
    ].join()
    if (this.lastLight === key && this.lastNight === n) return
    this.lastLight = key
    this.lastNight = n
    this.pass.invalidate()
    const air = this.air
    air.paint(angle, n, season)
    this.sun.color.copy(air.uniforms.uSunlight.value)
    this.sun.intensity = air.power
    this.sky.color.copy(air.sky)
    this.sky.groundColor.copy(air.soil)
    this.sky.intensity = air.ambient
    grade(this.sun, this.sky, n, cloud)
    this.mist.color.copy(air.uniforms.uMist.value)
    ;(this.scene.background as T.Color).copy(this.mist.color)
    this.terrainWater.material.uniforms.uLight.value = mix(1, 0.26, n) * (1 - 0.3 * cloud)
    this.trails.material.color
      .copy(air.sky)
      .multiplyScalar(air.ambient * 0.27)
      .add(tinge.copy(air.uniforms.uSunlight.value).multiplyScalar(air.power * 0.125))
    const { uShade, uGleam, uSunward } = this.people.fumes.light
    uShade.value.copy(air.sky).multiplyScalar(air.ambient * 0.27)
    uGleam.value.copy(tinge)
    uSunward.value.copy(air.uniforms.uSun.value)
    // Windows glow by how dark it is outside, at night or under a storm.
    this.lamplight.value = air.uniforms.uGloom.value
    // The pools of lamplight on the lanes belong to the night.
    this.landscape.terrain.material.emissiveIntensity = Math.max(
      clamp((n - 0.09) * 1.38) * 0.42,
      this.lamplight.value * 0.14
    )
  }
  /** The camera rests where it was sent. */
  get settled() {
    const v = this.view,
      g = this.goal
    return v.x === g.x && v.z === g.z && v.yaw === g.yaw && v.tilt === g.tilt && v.distance === g.distance
  }
  /** Ride down into the valley instead of jumping there. */
  glide() {
    this.haste = 0.4
  }
  arrive(on: boolean) {
    this.entrance = on
    if (!on) this.reset()
    this.updateCamera(0, on)
  }
  private groundFocus(x: number, z: number, distance: number) {
    const land = this.landscape
    const centre = Math.max(0.12, land.walk(x, z))
    const span = distance * 0.162
    const around = (land.y(x - span, z) + land.y(x + span, z) + land.y(x, z + span) + land.y(x, z - span)) * 0.25
    return mix(centre, Math.max(centre - 1.6, around), 0.71 * clamp((distance - 12) / 32))
  }
  private candles(t: number) {
    if (this.lamplight.value < 0.01 || this.detail.craft < 2) return
    const room = this.candleRange
    room.fill(Infinity)
    for (const light of this.lights) {
      if (light.home.lowered || (light.work && !light.home.busy)) continue
      const p = light.at
      const score = p.distanceToSquared(ahead) + 0.48 * p.distanceToSquared(this.camera.position)
      if (score >= room[7]) continue
      let i = 7
      while (i > 0 && score < room[i - 1]) {
        room[i] = room[i - 1]
        this.candlelight[i].copy(this.candlelight[i - 1])
        i--
      }
      this.candlelight[i].set(p.x, p.y, p.z, 1)
      room[i] = score
    }
    for (let i = 0; i < this.candlelight.length; i++) {
      const p = this.candlelight[i]
      const weight = 1 - smooth(clamp((room[i] - 119) / 420))
      p.w = weight * (0.678 + 0.053 * Math.sin(t * 7.31 + p.x * 4.86) + 0.023 * Math.sin(t * 16.72 + p.z * 6.327))
    }
  }
  private focusHeight(x: number, z: number, zoom: number) {
    let target = 0.54
    if (zoom >= 14) return target
    for (const model of this.models.values()) {
      if (!model.baseRadius) continue
      const dx = model.position.x - x,
        dz = model.position.z - z
      const d = (dx * dx + dz * dz) / (model.baseRadius * model.baseRadius)
      if (d >= 0.87) continue
      const h = model.top * model.scale.y
      const rise = smooth(clamp((14 - zoom) / 8)) * smooth(clamp((0.87 - d) / 0.67))
      target = Math.max(target, 0.54 + rise * Math.max(0.2, h * 0.404 - 0.54))
    }
    return target
  }
  private finishBuilding(b: Structure, eye: T.Vector3) {
    if (!b.work) return
    const radius = this.detail.craft === 3 ? 28 : 17
    const distance = b.position.distanceToSquared(eye)
    if (!b.lowered && distance < (radius + (b.trim?.visible ? 3 : 0)) ** 2) {
      if (!b.trim) {
        const k = b.work instanceof Kit ? b.work : new Kit()
        if (Array.isArray(b.work)) for (const detail of b.work) detail(k, this.detail.craft === 3)
        if (k.empty) {
          b.work = undefined
          return
        }
        b.trim = k.mesh(this.material)
        b.trim.userData.hit = b.faces[0]?.userData.hit
        b.add(b.trim)
        b.trim.updateMatrixWorld(true)
        this.pass.invalidate()
        this.shade.touch()
      }
      b.trim.visible = true
      b.trim.layers.set(0)
    } else if (b.trim) {
      b.trim.visible = false
      if (distance > (radius + 26) ** 2) {
        release(b.trim)
        b.trim = undefined
      }
    }
  }
  private clearRoofs(following: boolean) {
    const v = this.view,
      eye = this.camera.position
    const inspect = !this.entrance && v.distance < (following ? 31 : 16.5) && v.tilt < 1.17
    sight.origin.copy(eye)
    this.camera.getWorldDirection(sight.direction)
    const far = Math.min(10.5, v.distance * 0.836)
    for (const b of this.models.values()) {
      if (b.windows && !b.lowered) {
        const body = b.faces[0]
        // A small dead band prevents windows toggling when orbiting.
        const limit = body.material === this.material ? 57 : 61
        const paint = eye.distanceToSquared(b.position) > limit * limit ? this.material : b.windows
        if (body.material !== paint) {
          body.material = paint
          this.pass.invalidate()
        }
      }
      if (!b.baseRadius) {
        this.finishBuilding(b, eye)
        continue
      }
      let cut = false
      if (inspect) {
        const x = b.position.x - v.x,
          z = b.position.z - v.z
        const d = x * Math.sin(v.yaw) + z * Math.cos(v.yaw)
        if (
          d > b.baseRadius * 0.62 &&
          d < v.distance + b.baseRadius &&
          Math.abs(z * Math.sin(v.yaw) - x * Math.cos(v.yaw)) < b.baseRadius * 1.1
        ) {
          const pad = b.lowered ? 0.21 : 0
          outline.copy(b.boundary).expandByScalar(pad)
          if (
            outline.containsPoint(eye) ||
            (sight.intersectBox(outline, obstruction) && obstruction.distanceTo(eye) < far)
          ) {
            // A chimney, bay or overhanging eave can make a building's
            // envelope much wider than its actual walls along the alley.
            cut = blocksSight(b.faces[0], sight, far)
          }
        }
      }
      this.finishBuilding(b, eye)
      if (b.lowered === cut) continue
      b.lowered = cut
      if (b.trim) b.trim.visible = !cut
      const body = b.faces[0]
      body.userData.lowered = cut
      if (cut) body.userData.paint = body.material
      body.material = cut ? this.plinth : body.userData.paint
      for (const layer of [occluderLayer, bodyLayer])
        if (cut) body.layers.disable(layer)
        else body.layers.enable(layer)
      // Hidden above ground in the colour pass only. Shadow casters and
      // the ground underneath still define the line of the street.
      for (const item of b.children) if (item !== body && item !== b.trim) item.layers.set(cut ? 3 : 1)
      this.pass.invalidate()
    }
  }
  /** Bellows, wheels and stamps move while the craft works, fire glows. */
  private turn(g: Structure, t: number) {
    for (const { mesh, motor, y } of g.motors) {
      const { motion, axis, rate, reach, phase } = motor
      const turn = t * rate + phase
      if (motion === 'glow') {
        mesh.visible = g.busy
        mesh.scale.setScalar(1 + 0.07 * Math.sin(turn * 11.3) + 0.04 * Math.sin(turn * 27.1 + 1.3))
      } else if (motion === 'lift') {
        const f = (((turn % 1) + 1) % 1) * 1
        mesh.position.y = y + (g.busy ? reach * (f < 0.72 ? f / 0.72 : (1 - f) / 0.28) : 0)
      } else {
        const a = !g.busy ? (motion === 'rock' ? 0 : null) : motion === 'spin' ? turn : Math.sin(turn) * reach
        if (a === null) continue
        if (axis === 1) mesh.rotation.y = motor.yaw + a
        else mesh.rotation[axis ? 'z' : 'x'] = a
      }
    }
  }
  updateCamera(dt: number, snap = false) {
    this.haste = Math.min(12.7, this.haste * Math.exp(dt * 1.1))
    const dest = this.goal,
      v = this.view
    this.resize()
    if (this.entrance) {
      const aspect = this.camera.aspect,
        portrait = aspect < 0.92
      const yaw = -0.46,
        distance = portrait ? [32, 37, 48][this.seatRank] : [22.3, 25.8, 33][this.seatRank]
      const off = portrait
        ? 0
        : distance * Math.tan((this.camera.fov * Math.PI) / 360) * aspect * (aspect < 1.38 ? 0.435 : 0.37)
      Object.assign(dest, {
        x: -7.5 - Math.cos(yaw) * off,
        z: -10.9 + Math.sin(yaw) * off,
        yaw,
        tilt: portrait ? 0.48 : 0.39,
        distance,
      })
    }
    const { w, h, x0, z0 } = this.landscape.g
    dest.x = clamp(dest.x, x0 + 9, x0 + w - 10)
    dest.z = clamp(dest.z, z0 + 10, z0 + h - 11)
    dest.distance = clamp(dest.distance, nearestView, 91)
    dest.tilt = clamp(dest.tilt, 0.35, 1.34)
    // Reset towards north along the nearer arc, even after many laps.
    v.yaw += tau * Math.round((dest.yaw - v.yaw) / tau)
    const fullTurns = tau * Math.trunc(dest.yaw / tau)
    if (fullTurns) {
      v.yaw -= fullTurns
      dest.yaw -= fullTurns
    }
    for (const k of ['x', 'z', 'yaw', 'tilt', 'distance'] as const) {
      const d = dest[k] - v[k]
      v[k] = snap || Math.abs(d) < 0.0008 ? dest[k] : mix(v[k], dest[k], 1 - Math.exp(-dt * this.haste))
    }
    this.resize()
    const { x, z, yaw, distance } = v,
      tilt = v.tilt + this.pitchBias
    const y = this.entrance
      ? this.camera.aspect < 0.92
        ? 0.65 + this.seatRank * 0.24
        : [5.54, 6.04, 7.65][this.seatRank]
      : this.groundFocus(x, z, distance) + this.focusHeight(x, z, distance)
    ahead.set(x, y, z)
    const r = distance * Math.cos(tilt)
    this.camera.position.set(x + Math.sin(yaw) * r, y + Math.sin(tilt) * distance, z + Math.cos(yaw) * r)
    const eye = this.camera.position
    if (!this.entrance && tilt < 0.81) {
      // Keep the camera above a ridge when orbiting on the downhill side.
      for (let i = 2; i <= 10; i++) {
        const f = i * 0.1
        const floor = this.landscape.y(mix(x, eye.x, f), mix(z, eye.z, f))
        eye.y = Math.max(eye.y, y + (floor + 0.42 + 0.61 * f - y) / f)
      }
    }
    this.camera.lookAt(ahead)
    this.camera.updateMatrixWorld()
    this.mist.near = distance * [1.04, 1.09, 1.16, 1.253][this.detail.distance]
    this.mist.far = distance + [38, 46, 59, 79][this.detail.distance] + distance * 0.276
    // Fog, driving snow and heavy rain draw the far hills in.
    const { fog, snow, rain } = this.climate
    const veil = 1 - 0.42 * fog - 0.3 * snow * snow - 0.12 * rain
    this.mist.near *= veil
    this.mist.far = Math.max(distance + 12, this.mist.far * veil)
    this.air.uniforms.uFogRange.value.set(this.mist.near, this.mist.far)
  }
  private sunshine(t: number, angle: number, night: number) {
    const { x, z, distance } = this.view
    const { shade, flora } = this.detail,
      { software } = this.pass,
      live = this.pass.animated(this.detail)
    const season = this.calendar
    const limit = software ? 0.049 : 0.01
    const winding = flora > 0 && !(software && !live)
    const wind = winding ? Math.floor(t * (live ? 60 : 6)) : 0
    const turn = live ? angle : Math.round(angle / limit) * limit
    this.paints.breeze.value = winding ? wind / (live ? 60 : 6) : 0
    // Without a still picture of the land every frame shows the wind anyway.
    if (!live && (wind !== this.windFrame || turn !== this.sunAngle)) this.pass.invalidate()
    this.windFrame = wind
    this.sunAngle = turn
    aim(this.sun, turn, x, z, season)
    this.sun.shadow.intensity = depthOfShade(night)
    this.lightningShadow()
    if (!this.flashing) {
      const [dx, dz] = [this.shadowCenter[0] - x, this.shadowCenter[1] - z]
      const moved = Math.hypot(dx, dz),
        zoomed = Math.abs(distance - this.shadowZoom)
      // The map reaches a little further than the picture. A leap of the
      // camera leaves it behind and cannot wait for the next one.
      if (moved > 0.3 * Math.max(17, distance) || zoomed > 0.35 * distance + 4) this.shade.touch(true)
      else if (moved > (live ? 1.5 : 6.5) || zoomed > 4 || Math.abs(turn - this.shadowAngle) > (live ? 0.002 : 0.001))
        this.shade.touch()
      // Crowns sway slowly; their shadows follow a few times a second.
      else if (live && flora >= 2 && t - this.shadowTime > 0.1) this.shade.touch()
    }
    if (this.shade.wanting)
      this.bathe(ghost => {
        this.shadowAngle = turn
        this.shadowCenter = [x, z]
        this.shadowZoom = distance
        this.shadowTime = t
        sunbeam(ghost, turn, night, x, z, distance, shade, season)
        if (this.flashing) {
          ghost.position.copy(this.sun.position)
          ghost.target.position.copy(this.sun.target.position)
          ghost.shadow.radius = 0.35
        }
      })
    this.air.uniforms.uTime.value = t
    this.air.uniforms.uSun.value.copy(this.sun.position).sub(this.sun.target.position).normalize()
    this.setNight(live ? night : Math.round(night * 36) / 36, turn)
    if (this.flashing) {
      this.sun.intensity = this.air.power + this.climate.flash * 6
      this.sun.color.setRGB(0.55, 0.66, 1)
      this.sun.shadow.intensity = 1
    }
    this.shade.prepare()
  }
  /** Begin a new map of everything that stands still. */
  private bathe(place: (ghost: T.DirectionalLight) => void) {
    const light = this.shade.begin(place)
    this.flora?.cast(light, this.camera.position, this.mist.far + 4, this.detail.flora, [this.view.x, this.view.z])
    this.patches.cast(light)
    if (!this.pass.animated(this.detail)) this.pass.invalidate()
  }
  /** For an instant the stroke, not the sun, throws the shadows. */
  private lightningShadow() {
    const flash = this.calm ? 0 : this.climate.flash
    if (flash > 0.08) {
      const target = this.sun.target.position,
        from = this.climate.flashAt
      this.sun.position
        .set(from.x - target.x, 46, from.z - target.z)
        .normalize()
        .multiplyScalar(86)
        .add(target)
      if (!this.flashing || !this.struck.equals(from)) this.shade.touch(true)
      this.struck.copy(from)
      this.pass.invalidate()
      this.flashing = true
    } else if (this.flashing) {
      this.flashing = false
      this.lastLight = ''
      this.shade.touch(true)
      this.pass.invalidate()
    }
  }
  lookAt(p: Point, zoom?: number) {
    this.goal.x = p[0]
    this.goal.z = p[1]
    if (zoom !== undefined) this.goal.distance = zoom
  }
  reset() {
    this.goal = this.landscape.march ? realmView() : opening(this.side)
  }
  orbit(turn: number, rise = 0, pivot?: Point) {
    const v = this.goal
    // Pivot about the touch midpoint when the player twists a map
    // off centre. For a mouse drag the pivot is the middle of the view.
    if (pivot) {
      const x = v.x - pivot[0],
        z = v.z - pivot[1],
        c = Math.cos(turn),
        s = Math.sin(turn)
      v.x = pivot[0] + x * c + z * s
      v.z = pivot[1] + z * c - x * s
    }
    v.yaw += turn
    v.tilt = clamp(v.tilt + rise, 0.35, 1.34)
  }
  pan(x: number, y: number) {
    const yaw = this.goal.yaw
    this.goal.x += x * Math.cos(yaw) + y * Math.sin(yaw)
    this.goal.z += y * Math.cos(yaw) - x * Math.sin(yaw)
  }
  private pointRay(x: number, y: number) {
    ndc.set((x / this.width) * 2 - 1, 1 - (y / this.height) * 2)
    ray.setFromCamera(ndc, this.camera)
    return ray
  }
  /** Hidden boxes of the walls do count, a crown that stepped aside does not. */
  private inSight(o: T.Object3D) {
    const home = o.parent as Structure | null
    return !!home && !home.lowered && (home !== this.court || o.visible)
  }
  pick(x: number, y: number): Hit | undefined {
    return this.pointRay(x, y)
      .intersectObjects(this.pickables, false)
      .find(h => this.inSight(h.object))?.object.userData.hit
  }
  /** How far away the first house under the pointer stands. */
  obstacle(x: number, y: number) {
    const hits = this.pointRay(x, y).intersectObjects(this.pickables, false)
    return hits.find(h => this.inSight(h.object))?.distance ?? Infinity
  }
  probe(x: number, y: number, z: number) {
    return clip.set(x, y, z)
  }
  groundAt(x: number, y: number): Point | undefined {
    const r = this.pointRay(x, y).ray
    if (r.direction.y >= -0.025) return
    // Bracket the *first* intersection. Iterating the height at the
    // horizon can converge on the back of a hill at a shallow angle.
    const delta = (d: number) => {
      r.at(d, clip)
      return clip.y - Math.max(0.05, this.landscape.walk(clip.x, clip.z))
    }
    let lo = this.camera.near,
      h = delta(lo)
    const stop = Math.min(this.camera.far, (r.origin.y + 0.45) / -r.direction.y)
    while (lo < stop) {
      const hi = Math.min(stop, lo + clamp(h * 0.238, 0.29, 5.5))
      const q = delta(hi)
      if (q <= 0) {
        let end = hi
        for (let i = 0; i < 11; i++) {
          const mid = (lo + end) * 0.5
          if (delta(mid) > 0) lo = mid
          else end = mid
        }
        r.at(end, clip)
        return [clip.x, clip.z]
      }
      lo = hi
      h = q
    }
  }
  facing(p: Point) {
    const c = this.camera
    return (
      (p[0] - c.position.x) * c.matrixWorld.elements[8] +
        (this.landscape.walk(...p) - c.position.y) * c.matrixWorld.elements[9] +
        (p[1] - c.position.z) * c.matrixWorld.elements[10] <
      -1
    )
  }
  screen(at: Point, dy = 0, level?: number): Point {
    clip.set(at[0], (level ?? Math.max(0.055, this.landscape.walk(...at))) + dy, at[1]).project(this.camera)
    return [(clip.x + 1) * this.width * 0.5, (1 - clip.y) * this.height * 0.5]
  }
  actors(state: State, tick: number, dt: number, colours = true) {
    this.people.colours.visible = colours
    // Evaluate poses after the camera movement, in the same frusta as the land.
    this.poses = { state, tick, dt }
    const season = this.landscape.season.value
    const year = this.landscape.march?.year
    const phase = year ? ((((tick * 4) / year) % 1) + 1) % 1 : 0.5
    const calendar = (this.calendar = season + phase)
    const sky = state.realm?.sky
    const fighting = state.realm
      ? state.realm.feuds.current?.stage === 'marching' || state.realm.attack?.place === null
      : state.raid
    this.gateClear = clamp(this.gateClear + dt * (fighting ? 0.8 : -0.5))
    this.air.uniforms.uGate.value.z = smooth(this.gateClear)
    const c = this.climate
    c.update(
      tick,
      season,
      phase,
      sky,
      this.forecast ?? (sky ? undefined : weather(tick, season, 0)),
      tick / 10,
      this.calm
    )
    Object.assign(this.air, {
      cloud: c.cloud,
      rain: c.rain,
      wet: c.wet,
      dark: c.dark,
      fog: c.fog,
      snow: c.snow,
      flash: c.flash,
      glow: c.glow,
      dip: c.dip,
      bow: c.bow,
    })
    this.air.uniforms.uWind.value.copy(c.breeze)
    this.air.uniforms.uGround.value.set(c.pools, c.depth, c.litter, c.rain)
    this.air.uniforms.uWet.value = c.wet
    this.paints.leaf.value.set(c.year, c.leaves, c.depth, 0)
    this.landscape.year.value.set(
      annual([0, 1, 0, 0], calendar),
      annual([0, 0, 1, 0], calendar),
      annual([0, 0, 0, 1], calendar),
      c.leaves
    )
    this.frost.value = c.depth
    const cover = c.depth > 0.005 ? 2 : c.litter > 0.03 ? 1 : 0
    const flooded = c.pools >= 0.01
    if (cover !== this.cover || flooded !== this.flooded) {
      this.cover = cover
      this.flooded = flooded
      this.dress()
    }
    // A resting picture is only redrawn when leaves, snow or puddles change.
    const ground = [c.year * 1200, c.depth * 120, c.pools * 60, c.litter * 60, c.wet * 40].map(Math.round).join()
    if (ground !== this.groundKey) {
      this.groundKey = ground
      this.pass.invalidate()
      this.shade.touch()
    }
    state.banners?.posts.forEach((post, i) => {
      this.flagPaint[i + 2].map = this.cloth[post.owner ?? 2]
    })
  }
  render(t: number, dt: number, night = 0, plot: Point | null = null, following = false, angle = 0.694) {
    const software = this.pass.software
    if (!software && this.pace.observe(dt)) this.resize(true)
    // A new map of the shadows every tenth of a second, however fast we paint.
    if (!software && dt > 0) this.shade.slices = Math.round(clamp(0.1 / dt, 6, 12))
    const changes = (Object.keys(this.goal) as (keyof View)[]).some(k => this.view[k] !== this.goal[k])
    if (software && changes) this.movingUntil = performance.now() + 118
    this.updateCamera(dt, software)
    const tremor = this.calm ? 0 : this.people.fumes.tremor
    if (tremor > 0.02) {
      const a = t * 61,
        q = tremor * 0.05 * Math.min(1, this.view.distance / 12)
      this.camera.position.x += q * Math.sin(a)
      this.camera.position.y += q * 0.6 * Math.sin(a * 1.37 + 1)
      this.camera.position.z += q * Math.cos(a * 0.83)
      this.camera.updateMatrixWorld()
      this.pass.invalidate()
    }
    this.clearRoofs(following)
    if (this.branchState !== this.paints.ready.value || this.surfaceVersion !== this.surfaces.version) {
      this.branchState = this.paints.ready.value
      this.surfaceVersion = this.surfaces.version
      this.pass.invalidate()
      this.shade.touch()
    }
    this.paints.focus.value = this.entrance ? 0 : following ? -this.view.distance : this.view.distance
    // The court tree is a separate, pickable model outside the forest batches.
    const tree = this.court
    let hidden = false
    if (tree && plot && !this.blueprint.group.visible) {
      const eye = this.camera.position
      sight.origin.set(plot[0], this.landscape.y(...plot) + 1.25, plot[1])
      const distance = sight.direction.subVectors(eye, sight.origin).length()
      sight.direction.normalize()
      hidden = !!sight.intersectBox(tree.boundary, obstruction) && obstruction.distanceTo(sight.origin) < distance
    }
    // Bench, table and a stump stay for the people who sit there.
    const changed = tree?.crown?.visible === hidden
    if (tree?.crown && changed) {
      tree.crown.visible = !hidden
      for (const { mesh } of tree.motors) mesh.visible = !hidden
    }
    if (this.flora?.clearView(plot, this.view.yaw, this.view.tilt) || changed) {
      this.pass.invalidate()
      this.shade.touch()
    }
    // Only between two maps of the shadows, or a house could be missing in one.
    if (!software && !this.shade.busy) this.quarters.update(this.camera.position, this.detail.craft)
    const navigating = software ? changes || performance.now() < this.movingUntil : changes
    this.sunshine(t, angle, night)
    this.candles(t)
    const reflected = this.glass.prepare(this.drawn(), this.camera, this.mist, t, software)
    const visibility = this.flora?.range(this.camera, this.mist.far + 4, this.detail.flora, reflected)
    if (visibility) {
      this.visibility = visibility
      this.patches.range(visibility.view, reflected)
    }
    if (this.poses) {
      const { state, tick, dt: delta } = this.poses
      this.people.night = night
      this.people.rain = this.air.rain
      this.people.linden = this.linden
      this.people.breadline = this.breadline
      this.people.update(
        state,
        tick,
        delta,
        this.camera.position,
        this.mist.far,
        this.detail.craft,
        this.visibility,
        this.shade.casting ? this.shade.frustum : undefined
      )
    }
    this.flora?.coarse(software && navigating && !following && this.detail.flora < 2)
    // Sails and flags follow the wind; a gale drives the mill hard.
    const wind = this.climate.wind
    this.millTurn += clamp(dt, 0, 0.25) * (0.22 + 1.7 * wind * wind + 0.25 * wind)
    this.flagTurn += clamp(dt, 0, 0.25) * (0.55 + 1.3 * wind + 1.6 * wind * wind)
    const flutter = 0.55 + 0.85 * wind
    // In a gale the cloth stands out straight and rattles.
    const rattle = smooth(clamp((wind - 0.5) / 0.4))
    for (let i = 0; i < this.windmills.length; i++) this.windmills[i].rotation.z = 0.528 + this.millTurn + i
    for (const g of this.engines) this.turn(g, t)
    for (let j = 0; j < this.flags.length; j++) {
      const { geo, size } = this.flags[j]
      const p = geo.attributes.position
      for (let i = 0; i < p.count; i++) {
        const u = (i % 13) / 12,
          v = Math.floor(i / 13) / 2
        const f = this.flagTurn
        const wave =
          (Math.sin(-f * 3.1 + u * 5.84 + j * 0.7 + v * 0.54) * 0.17 +
            Math.sin(-f * 6.37 + u * 12.6 + j) * 0.045 +
            Math.sin(-f * 14.3 + u * 23 + v * 3.1 + j) * 0.05 * rattle) *
          flutter
        const notch = 1 - 0.18 * (1 - Math.abs(2 * v - 1)) * Math.pow(u, 4)
        p.setXYZ(
          i,
          u * 1.26 * size * notch,
          (-v * 0.69 - u * u * 0.077 * (1 - rattle) + wave * u * 0.47) * size,
          wave * (0.3 + u) * size
        )
      }
      p.needsUpdate = true
      geo.computeVertexNormals()
    }
    this.trails.smoke(this.chimneys, t, this.paints.sway.value, this.visibility, this.climate.breeze)
    this.halos.light(this.lights, t, this.lamplight.value > 0.05 ? this.lamplight.value : 0, this.visibility)
    // Once for all passes of this picture, not once for each of them.
    this.scene.updateMatrixWorld()
    const level = Math.max(this.detail.flora, this.detail.shade)
    this.snowfield.follow(ahead.x, ahead.z, this.view.distance, this.climate.depth, level)
    this.turf?.follow(this.camera, this.detail.flora, this.pixel(), this.climate.depth)
    // The roof map only pays for splashes and dry eaves on the finer settings.
    if (this.roofsDirty && level >= 2) {
      this.roofsDirty = false
      const g = this.landscape.g
      const hide = [
        this.flora,
        this.people.group,
        this.drift,
        this.motes,
        this.snowfield,
        ...(this.turf ? [this.turf] : []),
        this.bolts,
        this.eaves,
        ...this.windmills,
        ...this.engines,
        this.trails,
        this.halos,
        this.blueprint.group,
        this.horizon,
      ]
      this.roofline.draw(
        this.renderer,
        this.scene,
        hide.filter(o => !!o) as T.Object3D[],
        g.x0,
        g.z0,
        g.w - 1,
        g.h - 1
      )
      this.drift.roofs(this.roofline)
      const u = this.air.uniforms
      u.uTop.value = this.roofline.texture
      u.uTopMatrix.value = this.roofline.matrix
      u.uTopRange.value = this.roofline.range
    }
    this.eaves.read(this.roofline, (x, z) => this.landscape.y(x, z), this.underRoof)
    this.drift.follow(ahead, this.view.distance, t, night, level, this.air, this.climate)
    this.motes.follow(ahead, this.view.distance, t, night, level, this.air, this.climate)
    const pixel = this.pixel()
    this.bolts.update(this.climate.strokes, this.strikeAt, level, pixel)
    this.dripShine
      .copy(this.air.sky)
      .multiplyScalar(this.air.ambient * 0.7)
      .addScalar(this.climate.flash * 0.9)
    if (this.eaves.follow(this.climate, t, level, this.dripShine, pixel)) {
      this.pass.invalidate()
      this.shade.touch()
    }
    for (const o of [this.snowfield, this.drift, this.motes, this.bolts, this.eaves]) o.updateMatrixWorld()
    this.uploads.send()
    if (reflected) {
      const focus = this.paints.focus.value
      this.paints.focus.value = 0
      // Rain and snow are not mirrored in the panes, but must come back.
      this.drift.visible = this.motes.visible = false
      this.glass.render(this.renderer, this.scene)
      this.drift.visible = true
      this.paints.focus.value = focus
    }
    this.pass.crowns = this.flora
    this.pass.marks = this.people.outlined
    this.pass.render(this.scene, this.camera, this.view.distance, this.detail, navigating, this.sun)
  }
  /** Whether a point lies on the shell of a building, not on a crane,
   * a pole or a cart standing about. */
  private readonly underRoof = (x: number, y: number, z: number) => {
    for (const model of this.models.values()) {
      const b = model.boundary
      if (!model.baseRadius || b.isEmpty()) continue
      if (x > b.min.x - 0.3 && x < b.max.x + 0.3 && z > b.min.z - 0.3 && z < b.max.z + 0.3 && y < b.max.y + 0.2)
        return model
    }
    return null
  }
  /** Lightning seeks the highest roof, tower or wall walk close to where
   * the rules let it strike, and otherwise the ground. */
  private readonly strikeAt = (p: Point, into: T.Vector3) => {
    let [x, z] = p
    let y = this.landscape.walk(x, z)
    const top = this.roofline
    for (let i = 0; i < 25; i++) {
      const qx = p[0] + ((i % 5) - 2) * 0.6,
        qz = p[1] + (Math.floor(i / 5) - 2) * 0.6
      const h = top.heightAt(qx, qz)
      if (h > y + 0.05) {
        y = h
        x = qx
        z = qz
      }
    }
    return into.set(x, y, z)
  }
  /** Size of a pixel one metre from the lens. */
  private pixel() {
    return (2 * Math.tan((this.camera.fov * Math.PI) / 360)) / Math.max(1, this.drawn().y)
  }
  /** Size of the picture before it is gathered to that of the screen. */
  drawn() {
    const k = this.pass.temporal ? this.pass.scale : 1
    return this.renderer.getDrawingBufferSize(drawing).multiplyScalar(k).round()
  }
  // Three restores programs and buffers lazily. Cached render targets
  // have lost their contents, even if the camera has not moved at all.
  restoreGraphics() {
    this.pass.invalidate()
    this.pass.forget()
    this.glass.invalidate()
    this.roofsDirty = true
    this.shade.restore()
    this.landscape.reupload()
    this.landscape.shore.needsUpdate = true
    this.revision++
  }
  dispose() {
    this.stopGardener()
    this.blueprint.dispose()
    this.stakes.dispose()
    this.lots.dispose()
    this.paints.dispose()
    release(this.scene)
    this.surfaces.dispose()
    glassOf(this.material)?.dispose()
    this.material.map?.dispose()
    this.undress()
    this.solidDepth.dispose()
    this.plinth.dispose()
    this.town.dispose()
    this.material.dispose()
    this.horizon.material.dispose()
    this.landscape.shore.dispose()
    this.landscape.fine.dispose()
    const glow = this.landscape.terrain.material.emissiveMap?.image
    if (glow instanceof ImageBitmap) glow.close()
    this.landscape.terrain.material.emissiveMap?.dispose()
    this.landscape.terrain.material.map?.dispose()
    this.glass.dispose()
    this.terrainWater.material.dispose()
    this.landscape.terrain.material.dispose()
    this.landscape.terrain.geometry.dispose()
    this.people.dispose()
    this.pass.dispose()
    this.uploads.dispose()
    this.drift.dispose()
    this.motes.dispose()
    this.bolts.dispose()
    this.roofline.dispose()
    this.ruts.dispose()
    this.snowfield.dispose()
    this.turf?.dispose()
    this.eaves.dispose()
    this.air.dispose()
    this.shade.dispose()
    this.trails.material.dispose()
    this.halos.material.dispose()
    this.puffs.dispose()
    for (const m of this.flagPaint) m.dispose()
    for (const m of this.cloth) m.dispose()
    // A replacement world reuses the same WebGL context. A previous 2D
    // sprite upload may leave these flags set, which is invalid for 3D maps.
    const gl = this.renderer.getContext()
    gl.pixelStorei(gl.UNPACK_FLIP_Y_WEBGL, false)
    gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, false)
    this.renderer.resetState()
    this.renderer.dispose()
  }
}
