import * as T from 'three'
import type { Level } from './quality'
import { Kit, type Vec } from './kit'
import { Random, noise, tau, hash } from './random'
import { Bark, Wood, Straw, Gold, Stone, Leaf, tint } from './palette'
import { dist, mirror, radius, segment, type State, type Point } from '../state'
import { fence, cart } from './details'
import { Land } from './land'
import { crag } from './crag'
import { bareTree } from './grove'
import { leafy, fir } from './boughs'
import { Skin } from './materials'

type Instance = { x: number; y: number; z: number; yaw: number; scale: number; sy: number; color: number }
export class Instances {
  items: Instance[] = []
  distant?: T.BufferGeometry
  constructor(
    readonly geometry: T.BufferGeometry,
    readonly material: T.Material,
    readonly casts = true
  ) {}
  add(x: number, y: number, z: number, yaw: number, scale: number, sy = scale, color = 0xffffff) {
    this.items.push({ x, y, z, yaw, scale, sy, color })
  }
  // A single forest-sized bounding sphere would make the driver process
  // every leaf in the valley for every camera. Cull compact districts.
  finish(parent: T.Group) {
    const groups = new Map<number, Instance[]>()
    for (const entry of this.items) {
      const width = this.items.length < 200 ? 38 : this.distant ? 18 : 23
      const key = Math.floor(entry.x / width) * 100 + Math.floor(entry.z / width)
      if (!groups.has(key)) groups.set(key, [])
      groups.get(key)!.push(entry)
    }
    for (const batch of groups.values()) parent.add(this.mesh(batch))
  }
  private mesh(items: Instance[]) {
    const obj = new T.InstancedMesh(this.geometry, this.material, items.length)
    const tmp = new T.Object3D()
    const c = new T.Color()
    items.forEach((v, i) => {
      tmp.position.set(v.x, v.y, v.z)
      tmp.rotation.y = v.yaw
      tmp.scale.set(v.scale, v.sy, v.scale)
      tmp.updateMatrix()
      obj.setMatrixAt(i, tmp.matrix)
      obj.setColorAt(i, c.setHex(v.color))
    })
    obj.receiveShadow = true
    obj.castShadow = this.casts
    obj.computeBoundingSphere()
    if (this.distant) obj.userData.levels = [this.distant, this.geometry]
    return obj
  }
}

function bush(seed: number) {
  const k = new Kit(),
    r = new Random(seed)
  for (let i = 0; i < 5; i++) {
    const x = r.n(-0.373, 0.43),
      z = r.n(-0.35, 0.35),
      d = r.n(0.23, 0.443)
    k.blob(x, d * 0.58, z, d, d * r.n(0.77, 1.12), d, tint(Leaf, r.n(0.94, 1.48)), 0.39, 0.22, Skin.Leaves)
  }
  return k.geometry()
}
function rock(seed: number, col = Stone) {
  const k = new Kit(),
    r = new Random(seed)
  k.blob(0, 0, 0, 1.046, 0.925, 0.81, col, 0.51, 0.28, Skin.Rock)
  k.blob(-0.68, 0.016, 0.41, 0.615, 0.54, 0.631, tint(col, r.n(0.72, 1.14)), 0.56, 0.14, Skin.Rock)
  k.blob(0.57, -0.06, 0.5, 0.456, 0.37, 0.627, tint(col, r.n(0.74, 1.12)), 0.48, 0.21, Skin.Rock)
  return k.geometry()
}

function grass(seed: number, flower = false) {
  const k = new Kit(),
    r = new Random(seed)
  for (let i = 0; i < 9; i++) {
    const x = r.n(-0.19, 0.19),
      z = r.n(-0.18, 0.18),
      h = r.n(0.115, 0.27)
    const a = r.n(0, tau),
      s = Math.sin(a),
      c = Math.cos(a)
    k.tri(
      [x - 0.037 * c, -0.035, z + 0.037 * s],
      [x + 0.037 * c, -0.035, z - 0.037 * s],
      [x + s * 0.131, h, z + c * 0.131],
      tint(0x9ab749, r.n(0.85, 1.21)),
      Skin.Plain,
      [0.36, 0.41, 1.28]
    )
    if (flower && i % 3 === 0)
      k.blob(x + s * 0.131, h, z + c * 0.131, 0.046, 0.032, 0.048, [0xffd642, 0xfff9d1, 0xf06133][seed % 3])
  }
  return k.geometry()
}
function reeds() {
  const k = new Kit(),
    r = new Random(859)
  for (let i = 0; i < 13; i++) {
    const a = r.n(0, tau),
      dx = Math.sin(a),
      dz = Math.cos(a)
    const x = dx * r.n(0.03, 0.24),
      z = dz * r.n(0.04, 0.23),
      h = r.n(0.34, 0.71)
    const c = tint(0x9ba543, r.n(0.71, 1.14))
    k.tri(
      [x - 0.056 * dz, -0.14, z + 0.056 * dx],
      [x + 0.056 * dz, -0.14, z - 0.056 * dx],
      [x + dx * 0.27, h, z + dz * 0.27],
      c
    )
    if (i % 5 === 0) {
      k.cylinder(x, -0.1, z, 0.018, 0.014, h + 0.29, c, 4, Skin.Plain, 0.6, false)
      k.cylinder(x, h + 0.064, z, 0.033, 0.026, 0.173, 0x874325, 5)
    }
  }
  return k.geometry()
}
function wheat(seed: number) {
  const k = new Kit(),
    r = new Random(seed)
  for (let i = 0; i < 8; i++) {
    const x = r.n(-0.162, 0.172),
      z = r.n(-0.14, 0.135),
      h = r.n(0.381, 0.574)
    const c = tint(Straw, r.n(0.83, 1.19))
    const lean = r.n(0.075, 0.17)
    k.tri(
      [x - 0.036, -0.052, z - 0.034],
      [x + 0.036, -0.052, z + 0.035],
      [x + lean, h + 0.086, z],
      c,
      Skin.Plain,
      [0.365, 0.355, 1]
    )
    k.tri(
      [x + lean * 0.68, h - 0.14, z + 0.02],
      [x + lean + 0.027, h + 0.026, z + 0.012],
      [x + lean + 0.088, h + 0.19, z - 0.022],
      0xffda73
    )
    k.tri(
      [x + lean * 0.68, h - 0.14, z],
      [x + lean - 0.038, h + 0.012, z - 0.02],
      [x + lean + 0.088, h + 0.19, z],
      0xf7c757
    )
  }
  return k.geometry()
}

// Reuse a low-poly canopy for the shadow pass and for navigation when
// graphics are software-rendered. Every trunk keeps its exact position.
function silhouette(pine: boolean) {
  const b = new Kit()
  b.cylinder(0, -0.08, 0, 0.146, 0.11, 1.9, Bark, 4, Skin.Plain, 0.8, false)
  if (pine) {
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
  } else {
    b.blob(0, 2.17, 0, 1.81, 1.45, 1.72, 0x87a538, 0.44, 0.17)
    b.blob(0.08, 3.01, 0.07, 1.14, 1.05, 1.08, 0x99b144, 0.62, 0.18)
  }
  return b.geometry()
}
// These paints live as long as the valley. Disposing them after every new
// road forces drivers to compile the entire foliage pipeline again.
export class FloraPaint {
  readonly leaves: T.Material
  readonly focus = { value: 0 }
  readonly simple = new T.MeshLambertMaterial({ vertexColors: true, side: T.DoubleSide })
  constructor(mat: T.Material) {
    this.leaves = mat.clone()
    this.leaves.alphaTest = 0.389
    // Exclude only the whole tree crossed by the sight line. An
    // instance-wide vertex decision leaves no stippling in the sky or on
    // the cart. Unaffected trees keep their original silhouettes.
    this.leaves.onBeforeCompile = shader => {
      shader.uniforms.uFocus = this.focus
      shader.vertexShader =
        'uniform float uFocus; varying float vCluster;\n' +
        shader.vertexShader.replace(
          '#include <begin_vertex>',
          `
          #include <begin_vertex>
          vCluster=uv.x>.25 && uv.y>.5 && uv.y<.75?1.:0.;
          #ifdef USE_INSTANCING
          float focus=abs(uFocus);
          if(focus>0. && focus<(uFocus<0.?39.:27.)) {
            mat4 eye=modelViewMatrix*instanceMatrix;
            vec3 root=eye[3].xyz;
            vec3 canopy=root+eye[1].xyz*4.77;
            float r=length(instanceMatrix[0].xyz);
            float reach=(-root.z-.5*eye[1].z)/focus;
            float clear=uFocus<0.?1.05: .48;
            float side=abs(root.x);
            if(reach<(uFocus<0.?.963:.782) && root.y<clear && canopy.y>-.36 && side<clear+1.51*r)
              transformed=vec3(0.);
          }
          #endif
        `
        )
      shader.fragmentShader =
        'varying float vCluster;\n' +
        shader.fragmentShader.replace(
          '#include <normal_fragment_begin>',
          `
          #include <normal_fragment_begin>
          if(vCluster>.5 && !gl_FrontFacing)normal=-normal;
        `
        )
    }
  }
  dispose() {
    this.leaves.dispose()
    this.simple.dispose()
  }
}
export class Flora extends T.Group {
  readonly detail = new T.Group()
  readonly distant = new T.Group()
  proxy?: T.Material
  private readonly screened = new Map<T.InstancedMesh, [number, number][]>()
  private plot = ''
  constructor() {
    super()
    this.add(this.detail, this.distant)
  }
  // Reveal the pinned footprint even under a tall crown. Move only
  // overhanging trees, restoring their exact height when the plan moves.
  clearView(p: Point | null, yaw: number, tilt: number) {
    const key = p ? [p[0], p[1], Math.round(yaw * 4), Math.round(tilt * 7)].join('/') : ''
    if (key === this.plot) return false
    this.plot = key
    let dirty = !!this.screened.size
    for (const [mesh, positions] of this.screened) {
      for (const [i, y] of positions) mesh.instanceMatrix.array[i] = y
      mesh.instanceMatrix.needsUpdate = true
    }
    this.screened.clear()
    if (!p) return dirty
    const span = Math.min(17, 8.5 / Math.tan(tilt) + 1.4)
    for (const group of [this.detail, this.distant]) {
      for (const part of group.children) {
        if (!(part instanceof T.InstancedMesh) || !part.userData.crown) continue
        const bounds = part.boundingSphere
        if (bounds && Math.hypot(bounds.center.x - p[0], bounds.center.z - p[1]) > bounds.radius + span + 4) continue
        const a = part.instanceMatrix.array
        const positions: [number, number][] = []
        for (let i = 12; i < a.length; i += 16) {
          const x = a[i] - p[0],
            z = a[i + 2] - p[1]
          const d = x * Math.sin(yaw) + z * Math.cos(yaw)
          if (
            Math.hypot(x, z) < 3.27 ||
            (d > 0 && d < span && Math.abs(z * Math.sin(yaw) - x * Math.cos(yaw)) < 3.12)
          ) {
            positions.push([i + 1, a[i + 1]])
            a[i + 1] = -68
          }
        }
        if (positions.length) {
          dirty = true
          this.screened.set(part, positions)
          part.instanceMatrix.needsUpdate = true
        }
      }
    }
    return dirty
  }
  // Three does frustum checks, but a tree that is fully behind the far
  // mist still consumes vertex work. Skip whole districts beyond it.
  private lastView: number[] = []
  range(eye: T.Vector3, far: number, level: Level) {
    const { x, y, z } = eye
    const a = this.lastView
    if (
      a.length &&
      Math.abs(a[0] - x) + Math.abs(a[1] - y) + Math.abs(a[2] - z) + Math.abs(a[3] - far) < 0.63 &&
      a[4] === level
    )
      return
    this.lastView = [x, y, z, far, level]
    for (const group of [this, this.detail, this.distant]) {
      for (const part of group.children) {
        if (part instanceof T.InstancedMesh && part.boundingSphere) {
          const b = part.boundingSphere
          const extent = far + b.radius
          const d2 = (b.center.x - x) ** 2 + (b.center.z - z) ** 2 + (b.center.y - y) ** 2
          part.visible = d2 < extent * extent
          const levels = part.userData.levels
          if (part.visible && levels) {
            // A whole draw changes detail together. Use a little hysteresis
            // around the boundary to avoid toggling while orbiting a tree.
            const cutoff = [14, 31, 46, 68][level] + b.radius * 0.52 + (part.geometry === levels[1] ? 3 : 0)
            part.geometry = levels[Number(d2 < cutoff * cutoff)]
          }
        }
      }
    }
  }
  coarse(on: boolean) {
    this.detail.visible = !on
    if (this.proxy) this.proxy.colorWrite = this.proxy.depthWrite = on
  }
}

export function vegetation(
  land: Land,
  state: State,
  mat: T.Material,
  paint: FloraPaint,
  level: Level = 1,
  software = false
) {
  const group = new Flora()
  const season = land.season.value,
    winter = season === 3
  const rnd = new Random(1451),
    g = land.g
  const bundles: Instances[] = []
  const { leaves: trees, simple } = paint
  function make(geo: T.BufferGeometry, casts = true, material = mat) {
    const b = new Instances(geo, material, casts)
    bundles.push(b)
    return b
  }
  function treeModels(maker: (level: Level) => T.BufferGeometry) {
    const b = make(maker(level), !software, trees)
    if (level > 0) b.distant = maker(0)
    return b
  }
  const pines = [32, 85].map(seed => treeModels(l => fir(seed, l, winter)))
  const oaks = (['oak', 'beech', 'birch'] as const).map((kind, i) =>
    treeModels(l => {
      const seed = [127, 56, 639][i]
      return winter ? bareTree(seed, l > 0, i === 2) : leafy(seed, l, season, kind)
    })
  )
  const clump = make(bush(113), !software),
    stones = make(rock(38, 0x928e7e)),
    ledge = make(crag(816, 'shelf')),
    outcrop = make(crag(22, 'stone')),
    ore = make(crag(31, 'lode'))
  const tuft = make(grass(48), false),
    daisy = make(grass(49, true), false),
    poppy = make(grass(50, true), false)
  const corn = make(wheat(43), false),
    rushes = make(reeds(), false)
  const extras = new Kit()
  if (software) group.proxy = simple
  const silhouettes = software
    ? [new Instances(silhouette(true), simple, true), new Instances(silhouette(false), simple, true)]
    : null
  const areas = state.towns.flatMap(t => t.buildings.flatMap(b => (b ? [{ p: b.at, r: radius(b.kind) }] : [])))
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
  const key = (x: number, z: number) => Math.floor(x / 11) * 100 + Math.floor(z / 11)
  const blocks = new Map<number, { lots: typeof areas; walls: typeof walls; crops: Point[]; dense: boolean }>()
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
          block = { lots: [], walls: [], crops: [], dense: false }
          blocks.set(index, block)
        }
        update(block)
      }
  }
  for (const a of areas) {
    register(a.p, a.p, a.r + 2, b => b.lots.push(a))
    register(a.p, a.p, 18, b => {
      b.dense = true
    })
  }
  for (const w of walls) register(w.a, w.b, 2.4, b => b.walls.push(w))
  const clear = (x: number, z: number, d: number) => {
    if (land.river && Math.abs(z - 2.5) < 2.06 + d && Math.abs(x - 16) < 5.9 + d) return false
    const block = blocks.get(key(x, z))
    if (!block) return true
    for (const a of block.lots) if ((a.p[0] - x) ** 2 + (a.p[1] - z) ** 2 < (a.r + d) ** 2) return false
    for (const w of block.walls) if (segment([x, z], w.a, w.b) < d + 0.4) return false
    return true
  }
  const sides = state.mode === 'duel' || state.mode === 'skirmish' ? [0, 1] : [0]

  for (const s of sides) {
    for (const f of state.towns[s].buildings) {
      if (f?.kind !== 'farm') continue
      rnd.seed = hash(Math.round(f.at[0] * 2), Math.round(f.at[1] * 2)) * 0xffffffff
      const center = mirror(f.at, s)
      const p = mirror([center[0] + 1.15, center[1] + 4.43], s)
      register(p, p, 5.75, b => b.crops.push(p))
      const [x, z] = p
      const fw = 2.868,
        fd = 1.996
      const start = (a: number, b: number): Vec => [x + a, land.y(x + a, z + b), z + b]
      const end = (a: number, b: number): Vec => [x + a, land.y(x + a, z + b) + 0.026, z + b]
      for (let j = -fd; j < fd; j += 0.289) {
        for (let i = -fw; i < fw; i += 0.29) {
          const a = x + i,
            b = z + j,
            y = land.y(a, b)
          if (y < 0.45 || !clear(a, b, 0.12) || land.pathDistance([a, b], 1) < 0.23) continue
          extras.quad(
            end(i, j),
            end(i + 0.29, j),
            end(i + 0.29, j + 0.29),
            end(i, j + 0.29),
            winter ? 0xa89885 : season === 0 ? 0x7d9835 : 0xbd922e
          )
          corn.add(
            a + rnd.n(-0.055, 0.052),
            y,
            b + rnd.n(-0.043, 0.044),
            rnd.n(-0.21, 0.23),
            1.04,
            rnd.n(0.86, 1.32) * (winter ? 0.143 : season === 0 ? 0.71 : 1),
            winter ? 0xb5b7c9 : season === 0 ? 0xb9fa9f : rnd.pick([0xfffec3, 0xffeff2, 0xffffef])
          )
        }
      }
      for (const q of [-1, 1]) {
        if (clear(x + fw * q, z, 0.38)) fence(extras, start(q * fw, -fd), start(q * fw, fd))
        if (clear(x, z + q * fd, 0.38)) fence(extras, start(-fw, q * fd), start(fw - 0.84, q * fd))
      }
      for (const a of [-1, 1]) {
        const px = x - 0.62 * a,
          pz = z + 1.26,
          y = land.y(px, pz)
        if (!clear(px, pz, 0.5)) continue
        extras.cylinder(px, y, pz, 0.47, 0.36, 0.778, Gold, 9, Skin.Straw)
        extras.cylinder(px, y + 0.765, pz, 0.384, 0.041, 0.38, 0xffcf56, 8, Skin.Straw)
        extras.cylinder(px, y + 0.396, pz, 0.454, 0.434, 0.059, Wood, 9)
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
  const shadow = (x: number, z: number, r: number) => land.crown(x, z, r)
  function tree(x: number, z: number, scale: number, evergreen: boolean, near: boolean) {
    const y = land.y(x, z),
      angle = rnd.n(0, tau)
    const id = hash(Math.floor(2 * x), Math.floor(z * 2))
    const variant = evergreen ? Number(id < 0.48) : id < 0.18 ? 2 : id < 0.56 ? 1 : 0
    const color = winter
      ? rnd.pick([0xf5ebdf, 0xe5f2fb, 0xfffcf5])
      : !evergreen && season === 2
        ? rnd.pick([0xfffdb5, 0xfff3ca, 0xffce98, 0xf3cb87, 0xfffbde, 0xf2aca1, 0xd4e1b5])
        : evergreen
          ? rnd.pick([0xf3f4ed, 0xc9dfee, 0xe6f3ff, 0xdbe7ca, 0xffffdb])
          : rnd.pick([0xfff3e8, 0xe3f7de, 0xf1ffea, 0xffebce, 0xf6ffd1, 0xc8eed2, 0xd6e8ed])
    const sy = scale * rnd.n(0.953, 1.23)
    ;(evergreen ? pines : oaks)[variant].add(x, y - 0.05, z, angle, scale, sy, color)
    silhouettes?.[evergreen ? 0 : 1].add(x, y - 0.05, z, angle, scale, sy, color)
    if (y < 3.12)
      land.crown(x, z, scale * (evergreen ? 1.31 : 1.75), y + sy * (evergreen || variant === 2 ? 5.26 : 4.65))
    shadow(x, z, scale * (evergreen ? 1.97 : 2.43))
    if (near && rnd.chance(0.41))
      clump.add(
        x + 0.55,
        y,
        z - 0.3,
        angle,
        0.93,
        winter ? 0.56 : 0.93,
        winter ? 0x8c949d : season === 2 ? 0xffbc70 : 0xffffff
      )
  }
  // Poisson-like jitter. A tree's roots always respect roads, houses and walls.
  const span = 1.72
  for (let iz = g.z0 + 0.4; iz < g.z0 + g.h - 1; iz += span) {
    for (let ix = g.x0 + 0.5; ix < g.x0 + g.w - 1; ix += span) {
      // A building removes overlapping plants only. Later candidates
      // retain their shape and position, including after loading a save.
      rnd.seed = hash(Math.round(ix * 10) + 87, Math.round(iz * 10)) * 0xffffffff
      const x = ix + rnd.n(-0.67, 0.67),
        z = iz + rnd.n(-0.693, 0.693)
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
          const vein = zone === 3 ? ore : rocky ? outcrop : strip ? ledge : stones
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
            size * rnd.n(0.64, strip ? 1.56 : 1.074) * k,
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
        clump.add(
          x,
          y,
          z,
          rnd.n(-3, 3),
          s,
          winter ? s * 0.581 : s,
          winter ? 0x98b3b8 : season === 2 ? 0xe99d65 : rnd.pick([0xd8f48f, 0xe9f7bb, 0xffce73, 0xcdffd1])
        )
        shadow(x, z, s * 1.25)
      }
    }
  }
  // Lots of scale cues in the playable part of the valley.
  const count = (land.march ? [34000, 93700, 168000, 296000] : [6500, 17400, 31500, 56400])[level]
  for (let i = 0; i < count; i++) {
    rnd.seed = hash(i, 1703) * 0xffffffff
    const x = land.march ? rnd.n(g.x0 + 7, g.x0 + g.w - 7) : rnd.n(-32, 64),
      z = land.march ? rnd.n(g.z0 + 7, g.z0 + g.h - 7) : rnd.n(-31, 36),
      zone = land.zone(x, z)
    const y = land.y(x, z)
    if (y < -0.19 || zone === 7 || field(x, z) || !clear(x, z, 0.021)) continue
    const road = land.pathDistance([x, z], 1.3)
    const a = rnd.n(0, tau),
      s = rnd.n(0.45, 1.13)
    if (y < 0.37 && road > 0.18) {
      if (y < 0.24 && noise(x * 0.51, z * 0.57) > 0.416 && rnd.chance(0.79)) {
        rushes.add(x, y, z, a, s * 1.12, 1.13 * s + 0.18)
      } else if (rnd.chance(0.42)) {
        stones.add(x, y - 0.062, z, a, s * 0.39, s * 0.33)
        shadow(x, z, s * 0.6)
      } else tuft.add(x, y, z, a, s, s * 2.31)
      continue
    }
    if (road < 0.036 || zone === 6) continue
    if (winter) {
      if (rnd.chance(0.263)) tuft.add(x, y, z, a, s * 0.69, s * 0.51, 0xefaf7d)
      continue
    }
    if (road < 0.26 && rnd.chance(0.36)) stones.add(x, y - 0.003, z, a, s * 0.13, s * 0.066)
    else if (rnd.chance(season === 2 ? 0.046 : 0.19) && zone === 0)
      (rnd.chance(0.7) ? daisy : poppy).add(x, y, z, a, s, s * 0.86)
    else if (zone !== 1 && rnd.chance(0.71)) tuft.add(x, y, z, a, s, s)
  }
  for (const b of bundles)
    if (b.items.length) {
      const fixed = b === stones || b === ore || b === ledge || b === outcrop || b === corn
      b.finish(fixed ? group : group.detail)
    }
  if (silhouettes) for (const b of silhouettes) b.finish(group.distant)
  for (const branch of [group.detail, group.distant])
    for (const part of branch.children) {
      if (part instanceof T.InstancedMesh && (part.material === trees || part.material === simple))
        part.userData.crown = true
    }
  group.add(extras.mesh(mat))
  return group
}
