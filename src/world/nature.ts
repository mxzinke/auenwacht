import * as T from 'three'
import { outcrop as reduceRock } from './distance'
import type { Level } from './quality'
import { Kit, type Vec } from './kit'
import { Random, noise, tau, hash } from './random'
import { Bark, tint } from './palette'
import { haystack, stook } from './props'
import { dist, mirror, radius, segment, type State, type Point } from '../state'
import { fence, cart } from './details'
import { Land, type Road } from './land'
import { district, Groves } from './groves'
import { boulders, crag } from './crag'
import { lindenSpot } from './linden'
import { almanac } from './rising'
import { leafy, fir, hedgerow, lead, type Broadleaf } from './boughs'
import type { FloraPaint } from './canopy'
import { Stand, type Instance, type Aperture } from './stands'
import { grass, grain, cabbage, flax } from './meadow'
import { farmStrip } from './crofts'
import { FIELD, YEAR, order, stalk } from './fieldyear'
import { project, verge } from './streets'
import { withinCroft, type Croft } from '../realm'
import { Skin } from './materials'

export class Instances {
  items: Instance[] = []
  distant?: T.BufferGeometry
  hull?: T.BufferGeometry
  nearby?: number
  constructor(
    private readonly grove: Groves,
    readonly geometry: T.BufferGeometry,
    readonly material: T.Material,
    readonly casts = true
  ) {}
  add(x: number, y: number, z: number, yaw: number, scale: number, sy = scale, color = 0xffffff) {
    this.items.push({ tile: this.grove.tile ?? 'yard' + district(x, z), x, y, z, yaw, scale, sy, color })
  }
}

function reeds() {
  const k = new Kit(),
    r = new Random(859)
  for (let i = 0; i < 17; i++) {
    const a = r.n(0, tau),
      dx = Math.sin(a),
      dz = Math.cos(a)
    const x = dx * r.n(0.02, 0.24),
      z = dz * r.n(0.02, 0.23),
      h = r.n(0.36, 0.76),
      lean = r.n(0.08, 0.24),
      w = r.n(0.017, 0.028)
    const c = tint(0x8d9a45, r.n(0.72, 1.12))
    // A blade stands up, bows over and narrows to nothing.
    const lo: Vec[] = [-1, 1].map(s => [x - s * w * dz, -0.14, z + s * w * dx]),
      hi: Vec[] = [-1, 1].map(s => [
        x + dx * lean * 0.36 - s * w * 0.8 * dz,
        h * 0.62,
        z + dz * lean * 0.36 + s * w * 0.8 * dx,
      ])
    k.quad(lo[0], lo[1], hi[1], hi[0], tint(c, 0.8))
    k.tri(hi[0], hi[1], [x + dx * lean, h * (i % 3 ? 1 : 0.9), z + dz * lean], tint(c, 1.12))
    if (i % 6 === 0) {
      const top = h + 0.2
      const sway = (t: number): Vec => [x + dx * 0.09 * t * t, -0.1 + (top + 0.1) * t, z + dz * 0.09 * t * t]
      k.tube(sway(0), sway(0.72), 0.008, 0.007, c, Skin.Plain, 3, false)
      // The cob is a velvety roll with rounded ends and a thin spike above.
      const cob: [number, number][] = [
        [0.72, 0.008],
        [0.735, 0.021],
        [0.79, 0.025],
        [0.87, 0.023],
        [0.895, 0.007],
        [1, 0.003],
      ]
      for (let j = 1; j < cob.length; j++)
        k.tube(
          sway(cob[j - 1][0]),
          sway(cob[j][0]),
          cob[j - 1][1],
          cob[j][1],
          j === 5 ? 0xa89458 : tint(0x5f3d26, 0.9 + j * 0.05),
          Skin.Plain,
          5,
          false
        )
    }
  }
  return k.geometry()
}
// Reuse a low-poly fir for the shadow pass and for navigation when
// graphics are software-rendered. Every trunk keeps its exact position.
function silhouette() {
  const b = new Kit()
  b.cylinder(0, -0.08, 0, 0.146, 0.11, 1.9, Bark, 4, Skin.Plain, 0.8, false)
  for (let i = 0; i < 3; i++)
    b.cylinder(
      0,
      0.41 + i * 1.14,
      0,
      1.18 - i * 0.269,
      0.01,
      2.13,
      [0x315832, 0x3c723b, 0x4e8e44][i],
      6,
      Skin.Plain,
      0.54,
      false
    )
  return b.geometry()
}
/** The far shadow of a broadleaf tree: two crossed triangles per bare
 * bough and a twenty-sided crown that fills and empties with the leaves,
 * on the calendar of the crowns themselves (canopy.ts). */
function hull(timing: number) {
  const b = new Kit()
  for (let i = 0; i < 6; i++) {
    const a = i * 2.4,
      r = 1.49 - i * 0.19,
      h = 1.1 + i * 0.13
    const tip: Vec = [r * Math.sin(a), 2.45 + i * 0.32, r * Math.cos(a)]
    b.tri([-0.098, h, 0], [0.098, h, 0], tip, Bark)
    b.tri([0, h, -0.098], [0, h, 0.098], tip, Bark)
  }
  const crown = new T.IcosahedronGeometry(1, 0).getAttribute('position')
  const at = (i: number): Vec => [crown.getX(i) * 1.64, 2.49 + crown.getY(i) * 1.53, crown.getZ(i) * 1.62]
  b.anchor = { at: [0, 2.49, 0], kind: 2 + timing }
  for (let i = 0; i < crown.count; i += 3) b.tri(at(i), at(i + 1), at(i + 2), 0x87a538)
  b.anchor = undefined
  return b.geometry()
}
export class Woodland extends T.Group {
  readonly detail = new T.Group()
  readonly distant = new T.Group()
  readonly catalogue: Stand[] = []
  private plot = ''
  private selection?: Aperture['plot']
  private view = new T.Frustum()
  private signature = ''
  private current?: Aperture
  staged = false
  private combined = new T.Matrix4()
  changed?: Set<number>
  court: Point | null = null
  readonly gardens = new T.Group()
  constructor(
    readonly level: Level,
    public season: number
  ) {
    super()
    this.add(this.detail, this.distant, this.gardens)
  }
  clearView(p: Point | null, yaw: number, tilt: number) {
    const key = p ? [p[0], p[1], Math.round(yaw * 4), Math.round(tilt * 7)].join('/') : ''
    if (key === this.plot) return false
    this.plot = key
    this.selection = p
      ? { point: p, sin: Math.sin(yaw), cos: Math.cos(yaw), span: Math.min(17, 8.5 / Math.tan(tilt) + 1.4) }
      : undefined
    return true
  }
  range(camera: T.PerspectiveCamera, far: number, level: Level, reflected?: T.Frustum) {
    const key =
      this.plot +
      ':' +
      camera.matrixWorld.elements.join(',') +
      ':' +
      camera.fov +
      ':' +
      camera.aspect +
      ':' +
      far +
      ':' +
      Number(!!reflected) +
      ':' +
      Number(this.season === 3)
    const staged = this.staged
    this.staged = false
    if (key === this.signature && this.current) {
      if (!staged) return
      for (const stand of this.catalogue) stand.draw(this.current)
      return this.current
    }
    this.signature = key
    this.view.setFromProjectionMatrix(
      this.combined.multiplyMatrices(camera.projectionMatrix, camera.matrixWorldInverse)
    )
    const visible: Aperture = {
      view: this.view,
      eye: camera.position,
      far,
      level,
      plot: this.selection,
      reflected,
    }
    this.current = visible
    for (const stand of this.catalogue) stand.draw(visible)
    return visible
  }
  /** Lists of the trees that throw a shadow into this light. */
  cast(sunlight: T.Frustum, eye: T.Vector3, far: number, level: Level, focal: Point) {
    for (const stand of this.catalogue) stand.cast({ sunlight, eye, far, level, focal, plot: this.selection })
  }
  invalidate() {
    this.signature = ''
  }
  coarse(on: boolean) {
    this.detail.visible = !on
    // Keep silhouettes in the sun's layer even while the viewer sees the
    // richer mesh. No colour draws occur for unused shadow proxies.
    for (const b of this.distant.children)
      if (!b.castShadow) b.visible = on && b instanceof T.InstancedMesh && b.count > 0
  }
}

// Only local planting needs the random seeds and per-species construction kits.
export class Flora extends Woodland {
  constructor(
    level: Level,
    season: number,
    readonly groves: Groves,
    readonly types: ReturnType<typeof species>
  ) {
    super(level, season)
  }
}
function species(
  groves: Groves,
  level: Level,
  march: boolean,
  software: boolean,
  mat: T.Material,
  paint: Pick<FloraPaint, 'simple' | 'leaves' | 'meadow' | 'depth'>
) {
  const bundles: Instances[] = []
  const { leaves: trees, simple } = paint
  function make(geo: T.BufferGeometry, casts = true, material = mat) {
    const b = new Instances(groves, geo, material, casts)
    bundles.push(b)
    return b
  }
  function treeModels(maker: (level: Level) => T.BufferGeometry, timing = -1) {
    const b = make(maker(level), !software || level >= 2, trees)
    if (level > 0) b.distant = maker(0)
    if (level < 2 && !software)
      b.hull = timing < 0 ? new T.ConeGeometry(1.13, 4.52, 6).translate(0, 2.7, 0) : hull(timing)
    return b
  }
  function rocks(maker: (detail: number) => T.BufferGeometry) {
    const b = make(maker(level > 0 ? 1 : 0))
    if (level < 2) {
      b.distant = reduceRock(maker(0), level ? 0.21 : 0.12, 0.19)
      b.hull = reduceRock(maker(0), 0.052, 0.32)
      b.nearby = level ? 19 : 16
    } else {
      // Keep the full face at the mine and save the small cuts on distant
      // rocks, including the copies in the lake and the shadow map.
      b.distant = reduceRock(maker(0), level === 2 ? 0.39 : 0.62, level === 2 ? 0.12 : 0.085)
      b.nearby = level === 2 ? 19 : 27
    }
    return b
  }
  // Crowns, hedges and firs keep one model all year; leaves, blossom and
  // snow come and go in the shader (canopy.ts), so a new season never
  // swaps a visible tree.
  const pines = [32, 85].map(seed => treeModels(l => fir(seed, l)))
  const oaks = (['oak', 'beech', 'birch', 'oak'] as const).map((kind, i) =>
    treeModels(l => leafy([127, 56, 639, 371][i], l, kind, false, level === 0), lead[kind])
  )
  const clump = make(hedgerow(113, level), !software, trees),
    stones = rocks(d => boulders(38, 0x99917f, d)),
    ledge = rocks(d => crag(816, 'shelf', d)),
    outcrop = rocks(d => crag(22, 'stone', d)),
    ore = [0, 1, 2].map(metal => rocks(d => crag(31, 'lode', d, metal)))
  function stalks(geometry: (fine: boolean) => T.BufferGeometry) {
    const b = make(geometry(level >= 2), false, paint.meadow)
    if (level >= 2) {
      b.distant = geometry(false)
      b.nearby = level > 2 ? 17 : 11
    }
    return b
  }
  const tuft = stalks(d => grass(48, null, d)),
    daisy = stalks(d => grass(49, 'daisy', d)),
    poppy = stalks(d => grass(50, 'poppy', d))
  const corn = stalks(d => grain(43, d)),
    rushes = make(reeds(), false, paint.meadow)
  const fruit = march
    ? [327, 831].map((seed, i) =>
        treeModels(d => leafy(seed, d, (i ? 'beech' : 'oak') as Broadleaf, true, level === 0), 0.25)
      )
    : oaks
  const crops = { grain: corn, cabbage: stalks(cabbage), flax: stalks(flax), trees: fruit, barren: oaks }
  const silhouettes =
    software && level < 2
      ? [new Instances(groves, silhouette(), simple, level < 2), new Instances(groves, hull(0.35), trees, level < 2)]
      : null
  return {
    bundles,
    silhouettes,
    pines,
    oaks,
    clump,
    stones,
    ledge,
    outcrop,
    ore,
    tuft,
    daisy,
    poppy,
    corn,
    rushes,
    crops,
    trees,
  }
}
export function vegetation(
  land: Land,
  state: State,
  mat: T.Material,
  paint: Pick<FloraPaint, 'simple' | 'leaves' | 'meadow' | 'depth'>,
  level: Level = 1,
  software = false,
  previous?: Flora
) {
  const season = land.season.value
  const rnd = new Random(1451),
    g = land.g
  const metal = (x: number, z: number) => {
    let best = 0,
      near = Infinity
    for (const v of g.veins ?? []) {
      const d = (v.at[0] - x) ** 2 + (v.at[1] - z) ** 2
      if (d < near) [near, best] = [d, v.metal]
    }
    return Math.min(2, Math.max(0, best))
  }
  const groves = previous?.groves ?? new Groves(land, level)
  const group =
    previous ?? new Flora(level, season, groves, species(groves, level, !!land.march, software, mat, paint))
  const {
    bundles,
    silhouettes,
    pines,
    oaks,
    clump,
    stones,
    ledge,
    outcrop,
    ore,
    tuft,
    daisy,
    poppy,
    corn,
    rushes,
    crops,
    trees,
  } = group.types
  group.invalidate()
  for (const mesh of group.gardens.children) if (mesh instanceof T.Mesh) mesh.geometry.dispose()
  group.gardens.clear()
  const extras = new Kit()
  for (const lane of land.lanes) group.gardens.add(verge(land, lane, level >= 2).mesh(mat, false))
  const strips = land.march?.crofts ?? []
  if (land.march && state.realm) {
    land.march.places.forEach((place, i) => {
      if (place.kind !== 'hamlet' || !state.realm!.visits[i].known) return
      const x = place.at[0] + 0.13,
        z = place.at[1] - 2.843
      oaks[1].add(x, land.y(x, z) - 0.06, z, 0.37 + i, 0.737, 1.075, 0xf5ebd7)
      land.orchard(x, z, 1.51)
    })
    for (const f of strips) {
      const v = state.realm.visits[f.place]
      if (!v.known) continue
      const { ground, straw } = farmStrip(f, land, crops, level >= 2, v.burnt > state.tick)
      group.gardens.add(ground.mesh(mat))
      if (!straw.empty) group.gardens.add(straw.mesh(paint.meadow, false))
    }
  }
  const areas: { p: Point; r: number; rank?: number }[] = state.towns.flatMap(t =>
    t.buildings.flatMap(b => (b ? [{ p: b.at, r: radius(b.kind), rank: b.rank }] : []))
  )
  const court = (group.court = lindenSpot(state, land))
  if (court) areas.push({ p: court, r: 3 })
  // The landing stage and the skiff stay clear of willows and reeds.
  for (const t of state.towns)
    for (const b of t.buildings)
      if (b?.kind === 'fisher')
        for (const v of [2.3, 3.6, 4.6]) areas.push({ p: project(b.at, b.bearing ?? 0, 0.3, v), r: 1.15 })
  if (land.fair) areas.push({ p: land.fair.center, r: land.fair.size * 5.2 })
  for (const place of land.march?.places ?? [])
    areas.push({ p: place.at, r: place.kind === 'shrine' ? 1.65 : place.kind === 'ruin' ? 5 : 3.34 })
  if (land.march) {
    // Leave room for the wagon turnaround and the battle at a village gate.
    areas.push({ p: [-6, -2.8], r: 3.85 }, { p: [-13.6, -4.8], r: 2.25 })
    for (const place of land.march.places) {
      if (!['shrine', 'quarry'].includes(place.kind)) areas.push({ p: place.door, r: 4.85 })
    }
  }
  if (state.banners) for (const p of land.posts) areas.push({ p, r: 3.85 })
  const walls = state.towns.flatMap(t => t.walls)
  // Partition footprints and fortifications once. A blade of grass in
  // the south never needs to test every distant northern curtain wall.
  const key = district
  const blocks = new Map<
    number,
    { lots: typeof areas; walls: typeof walls; crops: Point[]; strips: Croft[]; roads: Road[]; dense: boolean }
  >()
  type Block = NonNullable<ReturnType<typeof blocks.get>>
  function register(a: Point, b: Point, r: number, update: (block: Block) => void) {
    const x0 = Math.floor((Math.min(a[0], b[0]) - r) / 11),
      x1 = Math.floor((Math.max(a[0], b[0]) + r) / 11)
    const z0 = Math.floor((Math.min(a[1], b[1]) - r) / 11),
      z1 = Math.floor((Math.max(a[1], b[1]) + r) / 11)
    for (let i = x0; i <= x1; i++)
      for (let j = z0; j <= z1; j++) {
        const index = i * 100 + j
        let block = blocks.get(index)
        if (!block) {
          block = { lots: [], walls: [], crops: [], strips: [], roads: [], dense: false }
          blocks.set(index, block)
        }
        update(block)
      }
  }
  for (const a of areas) {
    register(a.p, a.p, a.r + 4, b => b.lots.push(a))
    register(a.p, a.p, 18, b => {
      b.dense = true
    })
  }
  for (const f of strips) register(f.at, f.at, 6.1, b => b.strips.push(f))
  for (const w of walls) register(w.a, w.b, 2.4, b => b.walls.push(w))
  const clear = (x: number, z: number, d: number) => {
    if (land.river && Math.abs(z - 2.5) < 2.06 + d && Math.abs(x - 16) < 5.9 + d) return false
    const block = blocks.get(key(x, z))
    if (!block) return true
    for (const f of block.strips) {
      if (d < 0.4 ? withinCroft(f, [x, z]) : Math.hypot(f.at[0] - x, f.at[1] - z) < 3.54 + d) return false
    }
    for (const a of block.lots) if ((a.p[0] - x) ** 2 + (a.p[1] - z) ** 2 < (a.r + d) ** 2) return false
    for (const w of block.walls) if (segment([x, z], w.a, w.b) < d + 0.4) return false
    return true
  }
  const sides = state.mode === 'duel' || state.mode === 'skirmish' ? [0, 1] : [0]
  // The earth of the cornfields: green with the young corn, gold, stubble
  // and bare under the frost, by the year in the meadow shader.
  const soil = new Kit(),
    straw = new Kit()

  for (const s of sides) {
    for (const f of state.towns[s].buildings) {
      if (f?.kind !== 'farm') continue
      rnd.seed = hash(Math.round(f.at[0] * 2), Math.round(f.at[1] * 2)) * 0xffffffff
      const center = mirror(f.at, s)
      const p = mirror([center[0] + 1.15, center[1] + 4.43], s)
      register(p, p, 5.75, b => b.crops.push(p))
      const [x, z] = p
      const { w: fw, d: fd, step, cells } = FIELD
      // The anchor tells the shader where the field lies (fieldyear.ts).
      soil.anchor = { at: [x, land.y(x, z), z], kind: 13.5 }
      const start = (a: number, b: number): Vec => [x + a, land.y(x + a, z + b), z + b]
      const end = (a: number, b: number): Vec => [x + a, land.y(x + a, z + b) + 0.026, z + b]
      for (let cj = 0; cj < cells[1]; cj++) {
        for (let ci = 0; ci < cells[0]; ci++) {
          const i = -fw + ci * step[0],
            j = -fd + cj * step[1]
          const a = x + i,
            b = z + j,
            y = land.y(a, b)
          if (y < 0.45 || !clear(a, b, 0.12) || land.pathDistance([a, b], 1) < 0.23) continue
          // A lean year leaves gaps and pale, short stalks; a fat one stands
          // dense and golden. The stalks keep their summer height and colour
          // here; the shader lets them grow, ripen and fall to the scythe.
          const crop = almanac.crop
          soil.quad(
            end(i, j),
            end(i + 0.29, j),
            end(i + 0.29, j + 0.29),
            end(i, j + 0.29),
            crop < 0 ? 0x8d7c58 : 0x94783f
          )
          const stand = crop > 0 && rnd.chance(0.45) ? 2 : crop >= 0 || rnd.chance(0.65) ? 1 : 0
          for (let q = 0; q < stand; q++)
            corn.add(
              a + rnd.n(-0.055, 0.052) + q * 0.13,
              y,
              b + rnd.n(-0.043, 0.044) + q * 0.12,
              rnd.n(-0.21, 0.23),
              stalk(ci, cj),
              rnd.n(0.86, 1.32) * (crop < 0 ? 0.6 : crop > 0 ? 1.12 : 1),
              crop < 0
                ? rnd.pick([0xd8d4c0, 0xcfd0b8])
                : crop > 0
                  ? rnd.pick([0xffe09a, 0xffd88a])
                  : rnd.pick([0xfffec3, 0xffeff2, 0xffffef])
            )
        }
      }
      // Fences along the field only: the plough team turns on the headlands.
      for (const q of [-1, 1])
        if (clear(x, z + q * fd, 0.38)) fence(extras, start(-fw, q * fd), start(fw - 0.84, q * fd))
      // Last year's ricks stand beside the field, not in the plough's way.
      for (const a of [-1, 1]) {
        const px = x - 1.1 * a,
          pz = z + fd + 0.78,
          y = land.y(px, pz)
        if (!clear(px, pz, 0.5) || land.pathDistance([px, pz], 1) < 0.5) continue
        haystack(extras, px, y - 0.03, pz, a > 0 ? 0.5 : 0.44, a > 0 ? 0.98 : 0.84, true, 3 + a)
      }
      // The stooks of this year, three to a pass; the shader binds and carts
      // them away in the order of the work.
      const { lanes } = YEAR.bind
      for (let lane = 0; lane < lanes; lane++)
        for (const k of [0.16, 0.5, 0.84]) {
          const u = -fw + 2 * fw * k,
            v = -fd + ((lane + 0.5) * 2 * fd) / lanes
          const sx = x + u,
            sz = z + v,
            y = land.y(sx, sz)
          if (y < 0.45 || !clear(sx, sz, 0.2)) continue
          straw.at(sx, y - 0.02, sz, rnd.n(0, tau), () => {
            straw.anchor = { at: [0, 0, 0], kind: 14.01 + 0.98 * order(u, v, 'bind') }
            stook(straw, 0, 0, 0, 0.82, rnd.n(0, 5))
          })
        }
    }
    const [x, z] = mirror([-4.78, 2.06], s)
    if (!land.march && clear(x, z, 0.13)) cart(extras, x, land.y(x, z), z, -0.178 + s * Math.PI)
  }
  const field = (x: number, z: number) =>
    blocks.get(key(x, z))?.crops.some(([cx, cz]) => Math.abs(cx - x) < 3.15 && Math.abs(cz - z) < 2.33)
  // Leave the foreground of the cornfields and the approach to the mill
  // open on both sides, so the sails and sheaves stay legible.
  const nearCrops = (x: number, z: number) =>
    blocks.get(key(x, z))?.crops.some(([cx, cz]) => Math.abs(cx - x) < 5.2 && Math.abs(cz - z) < 5.75)
  for (const road of land.roads) register(road.a, road.b, 4, b => b.roads.push(road))
  const versions = new Map<number, string>()
  for (const [k, v] of blocks) {
    versions.set(k, JSON.stringify([v.lots, v.dense, v.crops, v.walls.map(w => [w.a, w.b]), v.roads]))
  }
  const dirty = groves.changed(versions)
  group.changed = dirty
  let shade: number[] = []
  const shadow = (x: number, z: number, r: number, h = 0) => shade.push(x, z, r, h)
  function tree(x: number, z: number, scale: number, evergreen: boolean, near: boolean) {
    const y = land.y(x, z),
      angle = rnd.n(0, tau)
    const id = hash(Math.floor(2 * x), Math.floor(z * 2))
    const variant = evergreen ? Number(id < 0.48) : id < 0.16 ? 2 : id < 0.5 ? 1 : id < 0.78 ? 0 : 3
    // The same tint all year: autumn colour and bare winter wood come
    // from the shader, tree by tree.
    const color = evergreen
      ? rnd.pick([0xf3f4ed, 0xc9dfee, 0xe6f3ff, 0xdbe7ca, 0xffffdb])
      : rnd.pick([0xfff3e8, 0xe3f7de, 0xf1ffea, 0xffebce, 0xf6ffd1, 0xc8eed2, 0xd6e8ed])
    const sy = scale * rnd.n(0.953, 1.23)
    ;(evergreen ? pines : oaks)[variant].add(x, y - 0.05, z, angle, scale, sy, color)
    silhouettes?.[evergreen ? 0 : 1].add(x, y - 0.05, z, angle, scale, sy, color)
    // The shade under a crown is drawn at its summer size; the ground
    // shader lets it fade with the leaves (sward.ts).
    if (y < 3.12) shadow(x, z, scale * (evergreen ? 1.31 : 1.75), y + sy * (evergreen || variant === 2 ? 5.26 : 4.65))
    shadow(x, z, scale * (evergreen ? 1.97 : 2.43))
    if (near && rnd.chance(0.41)) clump.add(x + 0.55, y, z - 0.3, angle, 0.93, 0.93, 0xffffff)
  }
  for (const plot of groves.work(dirty)) {
    shade = plot.shade
    for (let j = 0; j < plot.giants.length; j += 3) {
      const x = plot.giants[j],
        z = plot.giants[j + 1]
      rnd.seed = plot.giants[j + 2]
      const zone = land.zone(x, z),
        y = land.y(x, z)
      const close = land.march
        ? !!blocks.get(key(x, z))?.dense
        : sides.some(s => dist(mirror([x, z], s), [0, 0]) < 25)
      const wild = zone === 1 || zone === 6
      const road = land.pathDistance([x, z], 3)
      if (y < 0.32 || road < 0.22 || field(x, z) || !clear(x, z, 0.26)) continue
      const rocky = zone === 2 || zone === 3
      if (rocky || rnd.chance(0.106) || y > 5.47 || (zone === 6 && rnd.chance(0.43))) {
        const size = rocky ? rnd.n(0.49, 1.21) : zone === 6 ? rnd.n(1.13, 3.11) : rnd.n(0.16, 0.494)
        if (clear(x, z, size * 0.5) && road > size * 0.6) {
          const high = zone === 6 || y > 5.47
          const steep = Math.hypot(
            land.y(x + 0.55, z) - land.y(x - 0.55, z),
            land.y(x, z + 0.55) - land.y(x, z - 0.55)
          )
          const strip = high && steep > 0.51
          const vein = zone === 3 ? ore[metal(x, z)] : rocky ? outcrop : strip ? ledge : stones
          const angle = rnd.next() * tau
          const slope = strip
            ? Math.atan2(land.y(x - 1, z) - land.y(x + 1, z), land.y(x, z - 1) - land.y(x, z + 1)) +
              (angle - 3.14) * 0.047
            : angle
          const k = strip && zone !== 6 ? 1.94 : 1
          vein.add(
            x,
            y - (strip ? 0.29 : 0.103) * size,
            z,
            slope,
            size * k,
            size * rnd.n(0.64, strip ? 1.24 : 1.074) * k,
            rnd.pick([0xfff5e1, 0xe6e1d5, 0xf9f3ee])
          )
          shadow(x, z, size * 1.57 * k)
        }
        if (rocky) continue
      }
      const grain = noise(x * 0.127, z * 0.101)
      const inner = wild && land.zone(x + 2, z) === 1 && land.zone(x, z - 2) === 1
      if (wild ? rnd.chance((inner ? 0.294 : 0.448) + grain * 0.29) : rnd.chance(0.047 + grain * 0.114)) {
        const scale = wild ? rnd.n(0.84, inner ? 1.52 : 1.324) : rnd.n(0.611, 0.934)
        if (clear(x, z, scale * 1.14) && road > scale * 0.86 && y < 9.3 && !nearCrops(x, z)) {
          const pine =
            (wild && rnd.chance(0.213 + 0.61 * noise(x * 0.047, z * 0.051))) || (zone === 6 && rnd.chance(0.88))
          tree(x, z, scale, pine, close)
        }
      } else if (rnd.chance(0.22)) {
        const s = rnd.n(0.349, 1.13)
        clump.add(x, y, z, rnd.n(-3, 3), s, s, rnd.pick([0xd8f48f, 0xe9f7bb, 0xffce73, 0xcdffd1]))
        shadow(x, z, s * 1.25)
      }
    }
    for (const i of plot.sward) {
      rnd.seed = hash(i, 1703) * 0xffffffff
      const x = land.march ? rnd.n(g.x0 + 7, g.x0 + g.w - 7) : rnd.n(-32, 64),
        z = land.march ? rnd.n(g.z0 + 7, g.z0 + g.h - 7) : rnd.n(-31, 36),
        zone = land.zone(x, z)
      const y = land.y(x, z)
      if (y < -0.24 || (zone === 7 && (!land.march || y > 0.25)) || field(x, z) || !clear(x, z, 0.021)) continue
      const road = land.pathDistance([x, z], 1.3)
      const a = rnd.n(0, tau),
        s = rnd.n(0.45, 1.13)
      if (y < 0.37 && road > 0.18) {
        const bank = noise(x * 0.38, z * 0.42)
        if (y < 0.25 && bank > 0.49 && rnd.chance(0.83)) {
          rushes.add(x, y, z, a, s * 1.31, s + 0.22)
        } else if (y > -0.085 && bank < 0.43 && rnd.chance(0.48)) {
          stones.add(x, y - 0.033, z, a, s * 0.43, s * 0.23)
          shadow(x, z, s * 0.6)
        } else if (y > 0.04) tuft.add(x, y, z, a, s, s * 2.31)
        continue
      }
      if (road < 0.036 || zone === 6) continue
      // One meadow all year: the shader thins and bleaches it for the
      // winter and opens and closes the flowers (canopy.ts).
      if (road < 0.26 && rnd.chance(0.36)) stones.add(x, y - 0.003, z, a, s * 0.13, s * 0.066)
      else if (rnd.chance(0.19) && zone === 0) (rnd.chance(0.7) ? daisy : poppy).add(x, y, z, a, s, s * 0.86)
      else if (zone !== 1 && rnd.chance(0.71)) tuft.add(x, y, z, a, s, s)
    }
  }
  groves.shadow(land, dirty)
  if (!previous) {
    for (const b of bundles) {
      const fixed =
        b === stones ||
        ore.includes(b) ||
        b === ledge ||
        b === outcrop ||
        (b.material === paint.meadow && b !== tuft && b !== poppy && b !== daisy)
      const small = b === tuft || b === poppy || b === daisy
      const crown = b.material === trees && b !== clump
      const rock = b === stones || ore.includes(b) || b === ledge || b === outcrop
      group.catalogue.push(
        new Stand(
          fixed ? group : group.detail,
          b,
          small ? [21, 32, 42, 55][level] : b === clump ? 66 : Infinity,
          b.material === trees ? paint.depth : undefined,
          crown,
          crown || rock
        )
      )
    }
    // The broadleaf silhouette follows the leaves in the crowns' own depth.
    for (const b of silhouettes ?? [])
      group.catalogue.push(
        new Stand(group.distant, b, Infinity, b.geometry.getAttribute('anchor') ? paint.depth : undefined, true, true)
      )
  }
  let index = 0
  for (const b of [...bundles, ...(silhouettes ?? [])]) {
    group.catalogue[index++].plant(b.items, dirty)
    b.items = []
  }
  group.gardens.add(extras.mesh(mat))
  if (!soil.empty) group.gardens.add(soil.mesh(paint.meadow, false))
  if (!straw.empty) group.gardens.add(straw.mesh(paint.meadow, false))
  return group
}
