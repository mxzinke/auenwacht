import * as T from 'three'
import type { Renderer } from '../gpu/renderer'
import {
  gridIndex,
  type Ground,
  type Catalog,
  type Point,
  type State,
  type Squad,
  homes,
  clamp,
  mix,
  mirror,
  dist,
  built,
  radius,
  segment,
} from '../state'
import { Random, noise, smooth, tau } from './random'
import { bridgeY } from './castle'
import { groundDetail, cover, rise, sheen, swardHead } from './sward'
import { snowPars } from './snow'
import { Pastures } from './pastures'
import { strip, restore, type Shape } from './transfer'
import type { Air } from './air'
import { planks, stageEnd, waterline } from './fisher'
import type { Fair } from './fair'
import { furrow } from '../realm'
import { project, streets, type Lane } from './streets'

export interface Road {
  a: Point
  b: Point
  width: number
  paved: boolean
  path: boolean
}
const sizeX = 2048,
  sizeY = 1720
// OffscreenCanvas uses the same 2D calls here as the main document.
function sheet() {
  return typeof document === 'undefined'
    ? (new OffscreenCanvas(1, 1) as unknown as HTMLCanvasElement)
    : document.createElement('canvas')
}
const sq = (a: number) => a * a
export interface TerrainSeed {
  shape: Shape
  parameters: T.PlaneGeometry['parameters']
  ponds: Pastures['ponds']
  pixels: Uint32Array
  fine: Uint8Array
}
/** A lit window on the map: foot of the pane, outward normal, width. */
export interface Pane {
  at: T.Vector3
  out: T.Vector3
  w: number
  strong?: boolean
}
export class Land {
  readonly detail = { value: 1 }
  readonly season = { value: 0 }
  /** Weights of summer, autumn and winter at this point of the year, and
   * the share of the crowns in leaf; they change without a step (sward.ts). */
  readonly year = { value: new T.Vector4(0, 0, 0, 1) }
  readonly fine: T.DataTexture
  fair?: Fair
  readonly posts: Point[]
  readonly march: Catalog['march']
  private sectors = new Map<number, Road[]>()
  readonly g: Ground
  roads: Road[] = []
  lanes: Lane[] = []
  /** Set by the world before the first picture. */
  air?: Air
  private stages: { at: Point; yaw: number }[] = []
  readonly pastures: Pastures
  readonly terrain: T.Mesh<T.PlaneGeometry, T.MeshLambertMaterial>
  private canvas = sheet()
  private glow = sheet()
  /** Lanterns, torches and fires on the move: x, z and one over the reach squared. */
  readonly pools = { value: Array.from({ length: 16 }, () => new T.Vector3()) }
  private readonly canopy = new Uint8Array(1024 * 860 * 2)
  private readonly woodland = new Uint8Array(this.canopy.length)
  private gardens: [number, number, number][] = []
  readonly shore = new T.DataTexture(this.canopy, 1024, 860, T.RGFormat)
  private base = sheet()
  private readonly brush = new Map<string, HTMLCanvasElement>()
  private readonly meadow?: ImageData
  private readonly field: Float32Array
  private readonly original: Float32Array
  private terraceKey?: string
  readonly c: CanvasRenderingContext2D
  private readonly baseRoads: Road[] = []
  /** Where the roads of the towns begin in the list of all. */
  get ownRoads() {
    return this.baseRoads.length
  }
  readonly river: boolean
  constructor(cat: Catalog, state: State, software = false, seed?: ImageData, prepared?: TerrainSeed) {
    this.fine = prepared
      ? groundDetail(prepared.fine)
      : typeof document === 'undefined'
        ? new T.DataTexture()
        : groundDetail()
    this.march = cat.march
    this.posts = cat.posts
    const g = (this.g = cat.ground)
    this.river = state.land === 'aue'
    this.field = Float32Array.from(g.cm, h => h * 0.01)
    // Shingle shelves alternate with deeper inlets. Keep each sample on
    // its original side of the waterline and leave river crossings intact.
    if (this.march) {
      for (let i = 0; i < this.field.length; i++) {
        const h = this.field[i] - 0.05
        if (h >= 0.6 || h <= -1.6) continue
        const x = g.x0 + (i % g.w),
          z = g.z0 + Math.floor(i / g.w)
        const shelf = smooth(clamp((noise(x * 0.27, z * 0.29) - 0.28) * 2.2))
        const weight = 1 - smooth(clamp(h > 0 ? h / 0.6 : -h / 1.6))
        this.field[i] += h * weight * (h > 0 ? 0.36 - 0.91 * shelf : 0.21 - 1.03 * shelf)
      }
    }
    this.original = this.field.slice()
    const { lanes, nodes } = cat.net
    for (const way of g.ways)
      for (let j = 1; j < way.length; j++) {
        this.baseRoads.push({ a: way[j - 1], b: way[j], width: 1.26, paved: false, path: false })
      }
    if (!this.march)
      for (let i = 0; i < lanes.length; i++) {
        const e = lanes[i]
        for (let s = 0; s < 2; s++) {
          if (s && state.mode !== 'duel' && state.mode !== 'skirmish' && i >= 8) continue
          const a = mirror(nodes[e.a], s),
            b = mirror(nodes[e.b], s)
          this.baseRoads.push({
            a,
            b,
            width: i < 8 ? 1.42 : i < 15 || (i >= 23 && i < 28) ? 1.12 : 0.84,
            paved: false,
            path: false,
          })
        }
      }
    this.canvas.width = this.base.width = sizeX
    this.canvas.height = this.base.height = sizeY
    this.c = this.canvas.getContext('2d', { willReadFrequently: true })!
    if (seed) this.base.getContext('2d')!.putImageData(seed, 0, 0)
    else this.grass()
    if (software) {
      this.meadow = this.base.getContext('2d')!.getImageData(0, 0, sizeX, sizeY)
      this.base.width = this.base.height = 1
    }
    const texture = new T.DataTexture(
      prepared ? new Uint8Array(prepared.pixels.buffer as ArrayBuffer) : new Uint8Array(0),
      sizeX,
      sizeY
    )
    if (prepared) {
      texture.needsUpdate = true
      this.shore.needsUpdate = true
    }
    texture.onUpdate = () => {
      this.fullUpload = false
    }
    texture.magFilter = T.LinearFilter
    texture.minFilter = T.LinearMipmapLinearFilter
    texture.generateMipmaps = true
    texture.colorSpace = T.SRGBColorSpace
    texture.flipY = false
    texture.anisotropy = 4
    const geo = prepared
      ? (Object.assign(restore(prepared.shape), { parameters: prepared.parameters }) as T.PlaneGeometry)
      : this.surface(g)
    // The initial WebGL buffer allocation uploads all rows. Do not retain
    // startup ranges and reprocess those rows on the first local edit.
    for (const a of [geo.attributes.position, geo.attributes.normal] as T.BufferAttribute[])
      a.onUpload(() => a.clearUpdateRanges())
    this.shore.minFilter = this.shore.magFilter = T.LinearFilter
    this.glow.width = 1024
    this.glow.height = 860
    const lights = new T.CanvasTexture(this.glow)
    lights.flipY = false
    const mat = new T.MeshLambertMaterial({
      map: texture,
      emissiveMap: lights,
      emissive: 0xffa04a,
      emissiveIntensity: 0,
    })
    mat.defines = this.programs(0, false)
    mat.onBeforeCompile = shader => {
      // Lanterns reveal the underlying path, cobbles and grass.
      shader.uniforms.uFoliage = { value: this.shore }
      shader.uniforms.uSward = { value: this.fine }
      shader.uniforms.uYear = this.year
      shader.uniforms.uPools = this.pools
      if (this.air) Object.assign(shader.uniforms, this.air.uniforms)
      const varying = 'varying vec2 vRelief; varying vec3 vMeadow; varying vec3 vUp;\n'
      shader.vertexShader =
        'attribute vec2 relief; \n' +
        varying +
        shader.vertexShader.replace(
          '#include <begin_vertex>',
          '#include <begin_vertex>\nvMeadow=position;vUp=normal;vRelief=relief;'
        )
      shader.fragmentShader =
        varying +
        'uniform sampler2D uSward,uFoliage,uClouds;uniform vec3 uMist,uZenith;uniform vec3 uPools[16];uniform float uWet;uniform vec4 uYear;float puddle,crag,bluff,snowed;vec3 side;\n#define LOOK(s,p) texture2D(s,p)\n' +
        swardHead +
        snowPars +
        shader.fragmentShader
          .replace('#include <map_fragment>', cover)
          .replace('#include <normal_fragment_begin>', rise)
      shader.fragmentShader = shader.fragmentShader.replace(
        '#include <emissivemap_fragment>',
        `#include <emissivemap_fragment>
        float torch=0.;
        for(int i=0;i<16;i++){
          if(uPools[i].z<=0.)break;
          vec2 off=vMeadow.xz-uPools[i].xy;
          float lit=max(0.,1.-dot(off,off)*uPools[i].z);
          torch+=lit*lit;
        }
        totalEmissiveRadiance+=vec3(1.,.36,.07)*torch*.62/(1.+.55*torch);
        totalEmissiveRadiance *= .095 + diffuseColor.rgb * 1.36;` + sheen
      )
    }
    this.terrain = new T.Mesh(geo, mat)
    this.terrain.receiveShadow = true
    this.pastures = new Pastures(this, prepared?.ponds)
  }
  /** What the ground has to paint today. Leaves, snow and puddles cost
   * nothing while there are none. */
  private programs(cover: number, pools: boolean): Record<string, string | number> {
    return { uRich: this.detail.value.toFixed(1), SEASON: cover, ...(pools ? { POOLS: 1 } : {}) }
  }
  dress(cover: number, pools: boolean) {
    const mat = this.terrain.material,
      want = this.programs(cover, pools)
    if (JSON.stringify(want) === JSON.stringify(mat.defines)) return
    mat.defines = want
    mat.needsUpdate = true
  }
  /** Stand-ins that keep the programs of the other weathers compiled. */
  wardrobe() {
    const { material } = this.terrain,
      block = new T.PlaneGeometry()
    return [0, 1, 2].flatMap(cover =>
      [false, true].map(pools => {
        const copy = material.clone()
        copy.onBeforeCompile = material.onBeforeCompile
        copy.defines = this.programs(cover, pools)
        const mesh = new T.Mesh(block, copy)
        mesh.receiveShadow = true
        return mesh
      })
    )
  }
  // Retain the source grid and ground in the worker for later edits.
  terrainSeed(): TerrainSeed {
    const g = this.terrain.geometry
    return {
      shape: strip(g),
      parameters: g.parameters,
      ponds: this.pastures.ponds,
      pixels: this.ground().slice(),
      fine: groundDetail().image.data as Uint8Array,
    }
  }
  private surface(g: Ground) {
    const density = this.march ? 1 : 2
    const geo = new T.PlaneGeometry(g.w - 1, g.h - 1, (g.w - 1) * density, (g.h - 1) * density)
    geo.rotateX(-Math.PI / 2)
    geo.translate(g.x0 + (g.w - 1) * 0.5, 0, g.z0 + (g.h - 1) * 0.5)
    const p = geo.getAttribute('position'),
      uv = geo.getAttribute('uv')
    const relief = new Float32Array(p.count * 2)
    for (let i = 0; i < p.count; i++) {
      const x = p.getX(i),
        z = p.getZ(i),
        h = this.y(x, z)
      p.setY(i, h)
      // Integrate the horizon in eight directions, including distant hills.
      // Shared vertices interpolate it, so it only runs once per land.
      let shade = 0,
        rising = 0
      for (let j = 0; j < 8; j++) {
        const dx = Math.cos((j * tau) / 8),
          dz = Math.sin((j * tau) / 8)
        const a = (this.y(x + dx * 2.7, z + dz * 2.7) - h) / 2.7
        const b = (this.y(x + dx * 6.6, z + dz * 6.6) - h) / 6.6
        const c = (this.y(x + dx * 14.5, z + dz * 14.5) - h) / 14.5
        shade += Math.max(0, a, b, c)
        rising += a + b
      }
      relief[i * 2] = clamp(shade * 0.255, 0, 1)
      relief[i * 2 + 1] = clamp(-rising * 0.207, -1, 1)
      uv.setY(i, 1 - uv.getY(i))
    }
    geo.setAttribute('relief', new T.BufferAttribute(relief, 2))
    geo.computeVertexNormals()
    return geo
  }
  /** Does a solid ridge hide this entire patch of water? Check slices
   * through the pyramid from the eye to the patch. A positive result
   * requires EVERY terrain vertex under one slice to be higher than its
   * top edge. A single gap keeps the reflection, even at grazing angles. */
  hidesWater(eye: T.Vector3, box: T.Box3) {
    const { w, h, x0, z0 } = this.g
    for (const f of [0.83, 0.65, 0.91, 0.45, 0.96, 0.25]) {
      const top = mix(eye.y, box.max.y, f) + 0.03
      const x = Math.floor(mix(eye.x, box.min.x, f)) - x0
      const z = Math.floor(mix(eye.z, box.min.z, f)) - z0
      const r = Math.ceil(mix(eye.x, box.max.x, f)) - x0
      const b = Math.ceil(mix(eye.z, box.max.z, f)) - z0
      if (x < 0 || z < 0 || r >= w || b >= h) continue
      let blocked = true
      for (let j = z; j <= b && blocked; j++)
        for (let i = x; i <= r; i++)
          if (this.field[j * w + i] <= top) {
            blocked = false
            break
          }
      if (blocked) return true
    }
    return false
  }
  // A single additive field gives the light from every lantern a pool on
  // the uneven ground. There is no hardware light per window.
  lanterns(lights: T.Vector3[], panes: Pane[] = []) {
    const g = this.g,
      c = this.glow.getContext('2d')!
    c.resetTransform()
    c.globalCompositeOperation = 'source-over'
    c.fillStyle = '#000'
    c.fillRect(0, 0, this.glow.width, this.glow.height)
    c.scale(this.glow.width / (g.w - 1), this.glow.height / (g.h - 1))
    c.translate(-g.x0, -g.z0)
    c.globalCompositeOperation = 'lighter'
    for (const light of lights) {
      const { x, y, z } = light,
        h = Math.max(0.4, y - this.y(x, z))
      if (h > 4) continue
      const r = 2.02 + h * 0.47
      const grad = c.createRadialGradient(x, z, 0, x, z, r)
      const core = 0.81 / (1 + h * h * 0.22)
      grad.addColorStop(0, 'rgba(255,255,255,' + core + ')')
      grad.addColorStop(0.51, 'rgba(255,255,255,' + core * 0.39 + ')')
      grad.addColorStop(1, 'rgba(255,255,255,0)')
      c.fillStyle = grad
      c.fillRect(x - r, z - r, 2 * r, 2 * r)
    }
    // Lit windows throw a long, soft trapezoid onto the ground before them,
    // taverns a bright one, homes a faint one.
    for (const { at, out, w, strong } of panes) {
      const ground = this.y(at.x + out.x * 0.3, at.z + out.z * 0.3),
        h = at.y - ground
      if (h < 0 || h > 3.2) continue
      const reach = 0.9 + h * 0.9,
        core = (strong ? 0.62 : 0.2) / (1 + h * h * 0.35)
      c.save()
      c.translate(at.x + out.x * 0.15, at.z + out.z * 0.15)
      c.transform(out.z, -out.x, out.x, out.z, 0, 0)
      c.beginPath()
      c.moveTo(-w * 0.55, 0)
      c.lineTo(w * 0.55, 0)
      c.lineTo(w * 0.55 + reach * 0.45, reach)
      c.lineTo(-w * 0.55 - reach * 0.45, reach)
      c.closePath()
      const fade = c.createLinearGradient(0, 0, 0, reach)
      fade.addColorStop(0, 'rgba(255,255,255,' + core + ')')
      fade.addColorStop(0.45, 'rgba(255,255,255,' + core * 0.5 + ')')
      fade.addColorStop(1, 'rgba(255,255,255,0)')
      c.fillStyle = fade
      c.fill()
      c.restore()
    }
    const texture = this.terrain.material.emissiveMap!
    if (texture.image instanceof ImageBitmap) texture.image.close()
    texture.image = this.glow
    texture.needsUpdate = true
  }
  lightMap(lights: T.Vector3[], panes: Pane[]) {
    this.lanterns(lights, panes)
    return (this.glow as unknown as OffscreenCanvas).transferToImageBitmap()
  }
  zone(x: number, z: number) {
    const g = this.g
    return g.biome[gridIndex([x, z], g)] ?? 6
  }
  y(x: number, z: number) {
    const g = this.g
    const p = clamp(x - g.x0, 0, g.w - 1.00001),
      q = clamp(z - g.z0, 0, g.h - 1.00001)
    const i = p | 0,
      j = q | 0,
      f = this.field,
      n = j * g.w + i
    const a = p - i,
      b = q - j
    // Sample the precise face the mesh uses, split along its b--d diagonal.
    // On the smaller maps a grid square contains four bilinear sub-quads.
    const blend = mix(mix(f[n], f[n + 1], a), mix(f[n + g.w], f[n + g.w + 1], a), b)
    const size = this.march ? 1 : 0.5
    const x0 = a % size,
      z0 = b % size
    const twist = f[n] - f[n + 1] - f[n + g.w] + f[n + g.w + 1]
    return blend - twist * (x0 + z0 <= size ? x0 * z0 : (size - x0) * (size - z0))
  }
  walk(x: number, z: number) {
    let y = this.y(x, z)
    for (const { at, yaw } of this.stages) {
      const a = x - at[0],
        b = z - at[1]
      if (Math.abs(a) > stageEnd || Math.abs(b) > stageEnd) continue
      const v = a * Math.sin(yaw) + b * Math.cos(yaw)
      if (v < 1.2 || v > stageEnd || Math.abs(a * Math.cos(yaw) - b * Math.sin(yaw)) > 0.6) continue
      const base = this.y(...at) + 0.035
      y = Math.max(y, base + planks(v, base - waterline))
    }
    return this.river && x > 10.9 && x < 21.1 && Math.abs(z - 2.5) < 1.29 ? Math.max(y, bridgeY(x)) : y
  }
  soldierY(u: Squad) {
    if (!u.entrance) return this.walk(...u.at)
    return u.station === 0 ? this.y(...homes[u.side]) + 3.465 : this.y(...u.at) + 3.755
  }
  pathDistance(p: Point, limit = 20) {
    let d = limit
    const nearby =
      limit > 3 ? this.roads : (this.sectors.get(Math.floor(p[0] / 10) * 100 + Math.floor(p[1] / 10)) ?? [])
    for (const { a, b, width } of nearby) {
      if (
        Math.min(a[0], b[0]) - d - 1 > p[0] ||
        Math.max(a[0], b[0]) + d + 1 < p[0] ||
        Math.min(a[1], b[1]) - d - 1 > p[1] ||
        Math.max(a[1], b[1]) + d + 1 < p[1]
      )
        continue
      d = Math.min(d, segment(p, a, b) - width * 0.5)
    }
    return d
  }
  seed() {
    if (this.meadow) return new ImageData(this.meadow.data.slice(), sizeX, sizeY)
    return this.base.getContext('2d')!.getImageData(0, 0, sizeX, sizeY)
  }
  private grass() {
    const g = this.g
    const tmp = sheet()
    tmp.width = sizeX / 2
    tmp.height = sizeY / 2
    const ctx = tmp.getContext('2d')!
    const out = ctx.createImageData(tmp.width, tmp.height),
      data = out.data
    const r = new Random(492)
    // Ore stains the scree around a vein: rust, copper green and ochre, pale silver.
    const stains = [
      [150, 84, 54],
      [92, 138, 104],
      [184, 182, 174],
    ]
    const veins = g.veins ?? []
    // A vein only stains a disc 4.2 m across. Cull rows before sampling
    // texels, keeping the original blending order where discs overlap.
    for (let j = 0, k = 0; j < tmp.height; j++) {
      const z = g.z0 + (j / tmp.height) * (g.h - 1)
      const row = veins.filter(v => Math.abs(z - v.at[1]) < 4.2)
      for (let i = 0; i < tmp.width; i++, k += 4) {
        const x = g.x0 + (i / tmp.width) * (g.w - 1)
        const y = this.y(x, z),
          zone = this.zone(x, z)
        const steep = Math.hypot(this.y(x + 0.45, z) - this.y(x - 0.45, z), this.y(x, z + 0.45) - this.y(x, z - 0.45))
        const q = noise(x * 0.31, z * 0.31),
          patch = noise(x * 0.136 - 2, z * 0.149 + 17)
        const local = noise(x * 1.1, z * 1.21),
          sprig = noise(x * 3.1, z * 3.2)
        const d = (q - 0.5) * 25 + (patch - 0.42) * 32 + (local - 0.5) * 19 + (sprig - 0.5) * 19 + r.n(-7, 7)
        const autumn = clamp((patch - 0.55) * 3.1 + 0.36 * q)
        const mountain = smooth(clamp((steep - 0.43) * 1.51 + clamp((y - 5.3) * 0.255) * 0.58 + local * 0.318))
        const gravel = clamp(0.24 + (steep - 0.26) * 2.62 + local * 0.43 + (zone === 2 || zone === 3 ? 0.34 : 0))
        const coast = 1 - smooth(clamp((y - 0.09 + 0.52 * (q - 0.5) + 0.28 * (local - 0.5)) / 0.46))
        const forest = zone === 1 ? 0.93 : 1
        const gold = zone === 5 ? 15 : 0
        const rr = mix(94 + autumn * 39 + gold, 143, gravel * 0.48)
        const gg = mix(153 + autumn * 14, 140, gravel * 0.48)
        const bb = mix(74 - autumn * 6, 80, gravel * 0.48)
        const wet = clamp((y + 0.24) * 2)
        data[k] = mix(mix(rr * forest, 126, mountain), 116 + wet * 43, coast) + d
        data[k + 1] = mix(mix(gg * forest, 126, mountain), 124 + wet * 21, coast) + d * 0.86
        data[k + 2] = mix(mix(bb * forest, 112, mountain), 90 + wet * 19, coast) + d * 0.63
        data[k + 3] = 255
        for (const v of row) {
          if (Math.abs(x - v.at[0]) >= 4.2) continue
          const near = 1 - Math.hypot(x - v.at[0], z - v.at[1]) / 4.2
          if (near <= 0) continue
          const c = stains[Math.min(2, Math.max(0, v.metal))]
          const f = clamp(near * 1.6) * clamp((local - 0.3) * 2.2 + (sprig - 0.5)) * 0.55
          const ochre = v.metal === 1 && q > 0.55 ? 1 : 0
          data[k] = mix(data[k], ochre ? 176 : c[0], f)
          data[k + 1] = mix(data[k + 1], ochre ? 138 : c[1], f)
          data[k + 2] = mix(data[k + 2], ochre ? 64 : c[2], f)
        }
      }
    }
    ctx.putImageData(out, 0, 0)
    const base = this.base.getContext('2d', { willReadFrequently: true })!
    base.drawImage(tmp, 0, 0, sizeX, sizeY)
    // The trade roads are present on every turn. Bake the ruts and gravel
    // once, then paint only new paths and paved sections over this layer.
    const sx = sizeX / (g.w - 1),
      sz = sizeY / (g.h - 1)
    base.setTransform(sx, 0, 0, sz, -g.x0 * sx, -g.z0 * sz)
    base.lineCap = base.lineJoin = 'round'
    for (let n = 0; n < 4; n++) this.baseRoads.forEach((road, i) => this.paintRoad(road, i, n, base))
  }
  patch(x: number, z: number, r: number, color: string, power = 0.46, aspect = 1) {
    const key = color + ':' + power
    let blot = this.brush.get(key)
    if (!blot) {
      blot = sheet()
      blot.width = blot.height = 96
      const c = blot.getContext('2d', { willReadFrequently: true })!
      const grad = c.createRadialGradient(48, 48, 0, 48, 48, 48)
      grad.addColorStop(0, color)
      grad.addColorStop(power, color)
      grad.addColorStop(1, 'transparent')
      c.fillStyle = grad
      c.fillRect(0, 0, 96, 96)
      this.brush.set(key, blot)
    }
    this.c.drawImage(blot, x - r, z - r * aspect, 2 * r, 2 * r * aspect)
  }

  private paintRoad(road: Road, part: number, layer: number, c = this.c) {
    const { a, b, width: w, paved } = road
    const d = dist(a, b),
      ux = -(a[1] - b[1]) / d,
      uz = (a[0] - b[0]) / d
    if (d < 0.002) return
    if (layer < 3) {
      c.strokeStyle = (paved ? ['#55402c6c', '#9e8d73', '#857964'] : ['#bc9e626e', '#b59a6bcb', '#ceb077'])[layer]
      c.lineWidth = w * [1.47, 1.14, 0.91][layer]
      c.beginPath()
      c.moveTo(...a)
      c.lineTo(...b)
      c.stroke()
      return
    }
    if (!paved) {
      if (w > 1.01) {
        c.strokeStyle = '#76533862'
        c.lineWidth = 0.088
        for (const s of [-1, 1]) {
          c.beginPath()
          c.moveTo(a[0] + ux * 0.305 * s, a[1] + uz * 0.305 * s)
          c.lineTo(b[0] + ux * 0.305 * s, b[1] + uz * 0.305 * s)
          c.stroke()
        }
      }
    } else {
      const rng = new Random(part * 83 + 127)
      c.save()
      c.translate(...a)
      c.rotate(Math.atan2(b[1] - a[1], b[0] - a[0]))
      for (let j = 0; j < 6; j++) {
        for (let x = (j % 2) * -0.12; x < d; x += 0.252) {
          c.fillStyle = rng.pick(['#b9ae98', '#afa490', '#cec2a7', '#a39983', '#c6b59b'])
          c.beginPath()
          c.roundRect(x, ((j - 3) * w) / 6, 0.229, w / 6 - 0.022, 0.033)
          c.fill()
        }
      }
      c.restore()
    }
  }
  orchard(x: number, z: number, r: number) {
    this.gardens.push([x, z, r])
  }
  keepShade(changed?: Set<number>) {
    if (!changed) this.woodland.set(this.canopy)
    else {
      const { x0, z0, w, h } = this.g
      for (const key of changed) {
        const x = Math.round(key / 100),
          z = key - x * 100
        const left = Math.max(0, Math.floor(((x * 11 - 5 - x0) * 1024) / (w - 1)))
        const right = Math.min(1024, Math.ceil(((x * 11 + 16 - x0) * 1024) / (w - 1)))
        if (right <= left) continue
        const start = Math.max(0, Math.floor(((z * 11 - 5.3 - z0) * 860) / (h - 1)))
        const end = Math.min(860, Math.ceil(((z * 11 + 16.3 - z0) * 860) / (h - 1)))
        for (let j = start; j < end; j++) {
          const a = (j * 1024 + left) * 2
          this.woodland.set(this.canopy.subarray(a, a + 2 * (right - left)), a)
        }
      }
      this.canopy.set(this.woodland)
    }
    for (const [x, z, r] of this.gardens) this.crown(x, z, r)
  }
  // The river sees the actual crowns on either bank, even after felling
  // trees for buildings. A small height field avoids a second scene render.
  crown(x: number, z: number, r: number, height = 0) {
    const { w, h, x0, z0 } = this.g
    const px = ((x - x0) * 1024) / (w - 1),
      pz = ((z - z0) * 860) / (h - 1),
      radius = (r * 1024) / (w - 1)
    const peak = Math.round(Math.min(1, height / 12) * 255)
    const endX = Math.min(1024, px + radius),
      endZ = Math.min(860, pz + radius)
    for (let j = Math.max(0, Math.floor(pz - radius)); j < endZ; j++) {
      const dz = (j + 0.5 - pz) / radius
      for (let i = Math.max(0, Math.floor(px - radius)); i < endX; i++) {
        const dx = (i + 0.5 - px) / radius
        const d = dx * dx + dz * dz,
          id = (j * 1024 + i) * 2
        if (d > 1) continue
        if (peak) {
          const h = peak * (1 - d)
          if (h > this.canopy[id]) this.canopy[id] = h
        } else {
          const shade = 0.69 * Math.min(1, (1 - Math.sqrt(d)) / 0.82)
          this.canopy[id + 1] += (255 - this.canopy[id + 1]) * shade
        }
      }
    }
  }
  /** Shape the platform under each house in the original landscape. Reuse
   * the untouched terrain for every new plan, so moving a wall, loading a
   * chronicle or building in another order never accumulates earthwork. */
  private terraces(state: State) {
    const buildings = state.towns.flatMap(t => t.buildings.flatMap(b => (b ? [b] : [])))
    const key = buildings.map(b => b.at.join(',') + ':' + b.kind + b.rank).join('|')
    if (this.terraceKey === key) return
    this.terraceKey = key
    const { w, x0, z0, h } = this.g
    const base = this.original,
      field = this.field
    const former = field.slice()
    const weights = new Float32Array(base.length),
      platform = new Float32Array(base.length),
      choice = new Float32Array(base.length)
    field.set(base)
    for (const b of buildings) {
      const [x, z] = b.at
      const r = this.march && b.kind === 'castle' ? [3.12, 4, 5][b.rank] : radius(b.kind)
      const floor = this.y(x, z)
      // One cell of the grid wider than the lot, so a barrel at its edge
      // does not stand on a face that already leans down the bank.
      const width = r + 2.18
      for (let j = Math.max(z0, Math.floor(z - width)); j < z + width && j < z0 + h; j++) {
        for (let i = Math.max(x0, Math.floor(x - width)); i < x + width && i < x0 + w; i++) {
          const index = (j - z0) * w + i - x0
          // Do not reclaim anything from a riverbank or cut a new ford.
          if (base[index] < 0.19) continue
          const d = Math.hypot(i - x, j - z)
          if (d >= width) continue
          const f = smooth(clamp((width - d) / 1.44)) * smooth(clamp((base[index] - 0.19) / 0.23))
          weights[index] += f * (1 + 7 * clamp((r + 0.93 - d) / 0.69))
          // Between two yards the nearer edge decides, so each stays level
          // out to its barrels and carts and the step lies between them.
          const near = f * Math.exp(-6 * Math.max(-1, d - r))
          platform[index] += near * floor
          choice[index] += near
        }
      }
    }
    for (let i = 0; i < base.length; i++)
      if (weights[i] > 0) field[i] = mix(base[i], platform[i] / choice[i], clamp(weights[i]))
    let start = 0,
      stop = base.length - 1
    while (start <= stop && former[start] === field[start]) start++
    if (start > stop) return
    while (former[stop] === field[stop]) stop--
    const geometry = this.terrain.geometry
    const pos = geometry.attributes.position as T.BufferAttribute
    const normal = geometry.attributes.normal as T.BufferAttribute
    const { widthSegments: cols, heightSegments: rows } = geometry.parameters
    const rate = rows / (h - 1),
      stride = cols + 1
    const lo = Math.max(0, Math.floor(start / w) * rate - rate)
    const hi = Math.min(rows, Math.floor(stop / w) * rate + rate)
    for (let i = lo * stride; i < (hi + 1) * stride; i++) pos.setY(i, this.y(pos.getX(i), pos.getZ(i)))
    pos.addUpdateRange(lo * stride * 3, (hi - lo + 1) * stride * 3)
    pos.needsUpdate = true
    // Work on a strip of the same regular grid. One neighbouring row needs
    // new normals, a second provides all its adjacent faces. Reuse the
    // initial rows of the index buffer, already relative to the strip.
    const top = Math.max(0, lo - 2),
      bottom = Math.min(rows, hi + 2)
    const patch = new T.BufferGeometry()
    patch.setIndex(new T.BufferAttribute(geometry.index!.array.subarray(0, (bottom - top) * cols * 6), 1))
    patch.setAttribute(
      'position',
      new T.BufferAttribute(pos.array.subarray(top * stride * 3, (bottom + 1) * stride * 3), 3)
    )
    patch.computeVertexNormals()
    const from = Math.max(0, lo - 1) * stride * 3
    const to = Math.min(rows + 1, hi + 2) * stride * 3
    const baseOffset = top * stride * 3
    normal.array.set(patch.attributes.normal.array.subarray(from - baseOffset, to - baseOffset), from)
    normal.addUpdateRange(from, to - from)
    normal.needsUpdate = true
    geometry.boundingSphere = geometry.boundingBox = null
  }
  private indexRoads() {
    this.sectors.clear()
    // Candidate plants query thousands of road distances. Each district
    // includes the three-metre verge used by the vegetation sampler.
    for (const road of this.roads) {
      const { a, b } = road
      for (
        let i = Math.floor((Math.min(a[0], b[0]) - 4) / 10);
        i <= Math.floor((Math.max(a[0], b[0]) + 4) / 10);
        i++
      ) {
        for (
          let j = Math.floor((Math.min(a[1], b[1]) - 4) / 10);
          j <= Math.floor((Math.max(a[1], b[1]) + 4) / 10);
          j++
        ) {
          const key = i * 100 + j
          if (!this.sectors.has(key)) this.sectors.set(key, [])
          this.sectors.get(key)!.push(road)
        }
      }
    }
  }
  paint(state: State) {
    this.terraces(state)
    const c = this.c,
      g = this.g
    this.canopy.fill(0)
    this.gardens.length = 0
    this.shore.needsUpdate = true
    c.resetTransform()
    if (this.meadow) c.putImageData(this.meadow, 0, 0)
    else c.drawImage(this.base, 0, 0)
    const sx = sizeX / (g.w - 1),
      sz = sizeY / (g.h - 1)
    c.setTransform(sx, 0, 0, sz, -g.x0 * sx, -g.z0 * sz)
    c.lineCap = c.lineJoin = 'round'
    this.roads.length = 0
    this.roads.push(...this.baseRoads)
    this.lanes = streets(state)
    this.stages = state.towns.flatMap(t =>
      t.buildings.flatMap(b => (b?.kind === 'fisher' && built(b) ? [{ at: b.at, yaw: b.bearing ?? 0 }] : []))
    )
    for (const lane of this.lanes) {
      this.roads.push({
        a: project(lane.a, lane.face, -0.917, -0.078),
        b: project(lane.b, lane.face, 0.917, -0.078),
        width: 1.482,
        paved: false,
        path: true,
      })
    }
    const add = (path: Point[], paved: boolean, pathOnly = false) => {
      for (let i = 1; i < path.length; i++) {
        const a = path[i - 1],
          b = path[i]
        if (
          !paved &&
          this.roads.some(
            e => (dist(e.a, a) < 0.01 && dist(e.b, b) < 0.01) || (dist(e.a, b) < 0.01 && dist(e.b, a) < 0.01)
          )
        )
          continue
        this.roads.push({ a, b, width: paved ? 1.26 : 0.78, paved, path: pathOnly })
      }
    }
    state.towns.forEach((town, side) => {
      // No grass between the corn: nature.ts lays the field on this earth.
      for (const b of town.buildings) {
        if (b?.kind !== 'farm') continue
        const centre = mirror(b.at, side)
        const [x, z] = mirror([centre[0] + 1.15, centre[1] + 4.43], side)
        c.fillStyle = '#8f7347'
        c.fillRect(x - 2.95, z - 2.08, 5.9, 4.16)
      }
    })
    for (const town of state.towns) {
      for (const b of town.buildings) {
        if (!b) continue
        const r = this.march && b.kind === 'castle' ? [3.12, 4, 5][b.rank] : radius(b.kind),
          [x, z] = b.at
        this.patch(x, z, r * 1.43, b.kind === 'castle' ? '#847963ce' : '#c6a674c4', 0.66)
        if (b.kind !== 'castle') add(b.path, false, true)
        else if (this.march) {
          const door: Point = x === -7.5 ? [-6.6, -5.4] : [x, z + 5.5]
          add([[x, z + 2], door], false, true)
        }
      }
    }
    if (this.march)
      for (const f of this.march.crofts) {
        if (!state.realm?.visits[f.place].known) continue
        const p = this.march.places[f.place].at
        const dx = p[0] - f.at[0],
          dz = p[1] - f.at[1],
          u = clamp(dx * Math.cos(f.angle) + dz * Math.sin(f.angle), -2, 2),
          v = dz * Math.cos(f.angle) - dx * Math.sin(f.angle)
        const end = furrow(f, u, v > 0 ? 2.12 : -2.12)
        const d = dist(end, p)
        const start: Point = [p[0] + ((end[0] - p[0]) * 2) / d, p[1] + ((end[1] - p[1]) * 2) / d]
        this.roads.push({ a: start, b: end, width: 0.47, paved: false, path: true })
        if (f.crop === 'apple') continue
        c.save()
        c.translate(...f.at)
        c.rotate(f.angle)
        c.fillStyle = state.realm.visits[f.place].burnt > state.tick ? '#60402c' : '#977044'
        c.fillRect(-2.973, -1.774, 5.946, 3.548)
        c.restore()
      }
    for (const t of state.towns) for (const path of t.paving) add(path, true)
    this.indexRoads()
    if (this.march) {
      for (const place of this.march.places) {
        const [x, z] = place.at
        this.patch(x, z, place.kind === 'shrine' ? 2.1 : 4.15, '#baa168df', 0.61)
        this.patch(x, z, place.kind === 'shrine' ? 1.5 : 3.2, '#44361f90', 0.52)
      }
    }
    for (const paved of [false, true])
      for (let n = 0; n < 4; n++)
        this.roads.forEach((road, i) => {
          if (i >= this.baseRoads.length && paved === road.paved) this.paintRoad(road, i, n)
        })
    for (const town of state.towns) {
      for (const b of town.buildings) {
        if (!b) continue
        const [x, z] = b.at,
          r = this.march && b.kind === 'castle' ? [3.12, 4, 5][b.rank] : radius(b.kind)
        if (b.kind === 'market') {
          this.patch(x, z, 3.54, '#cfb37f', 0.78)
          const rng = new Random(32)
          for (let j = 1; j < 12; j++) {
            const l = j * 0.235,
              amount = Math.floor(l * 21)
            for (let i = 0; i < amount; i++) {
              const a = (i / amount) * tau
              c.fillStyle = rng.pick(['#a8926b', '#b89c75', '#d5bd8d', '#bba888', '#c6b288'])
              c.beginPath()
              c.ellipse(x + Math.cos(a) * l, z + Math.sin(a) * l, 0.106, 0.133, a, 0, tau)
              c.fill()
            }
          }
        }
        this.patch(x, z, r * 1.51, '#36281457', 0.51, 0.91)
        this.patch(x, z, r * 1.21, '#2c22175a', 0.55, 0.91)
      }
      for (const w of town.walls) {
        c.strokeStyle = '#38271854'
        c.lineWidth = 0.98
        c.beginPath()
        c.moveTo(...w.a)
        c.lineTo(...w.b)
        c.stroke()
      }
    }
  }
  private fullUpload = true
  // A delta arriving before the first frame must never narrow an outstanding
  // full upload. This also applies when the driver has just lost the map.
  reupload() {
    this.fullUpload = true
    const map = this.terrain.material.map!
    map.clearUpdateRanges()
    map.needsUpdate = true
  }
  finish() {
    const field = this.c.getImageData(0, 0, sizeX, sizeY)
    const map = this.terrain.material.map! as T.DataTexture
    map.image.data = new Uint8Array(field.data.buffer)
    this.reupload()
  }
  // Delta against the last delivered ground. Rows contain only changed
  // texels, with both ends aligned to a complete RGBA pixel.
  heights() {
    const { position, normal } = this.terrain.geometry.attributes
    const changes = (attr: T.BufferAttribute) => {
      const ranges = attr.updateRanges.map(({ start, count }) => ({
        start,
        data: attr.array.slice(start, start + count),
      }))
      attr.clearUpdateRanges()
      return ranges
    }
    return { position: changes(position as T.BufferAttribute), normal: changes(normal as T.BufferAttribute) }
  }
  ground() {
    return new Uint32Array((this.terrain.material.map as T.DataTexture).image.data!.buffer)
  }
  // Three supports row updates on RGBA textures only. Send the bounding
  // rectangle of changed RG texels for the separate canopy height map.
  private canopyPatch(previous: Uint8Array) {
    let l = 1024,
      t = 860,
      r = 0,
      b = 0
    const a = new Uint16Array(previous.buffer)
    const v = new Uint16Array(this.canopy.buffer)
    for (let i = 0; i < v.length; i++) {
      if (a[i] === v[i]) continue
      const x = i % 1024,
        z = i >> 10
      l = Math.min(l, x)
      r = Math.max(r, x + 1)
      t = Math.min(t, z)
      b = Math.max(b, z + 1)
    }
    if (l >= r) return
    const w = r - l,
      h = b - t,
      data = new Uint8Array(w * h * 2)
    for (let z = 0; z < h; z++) {
      const index = ((t + z) * 1024 + l) * 2
      data.set(this.canopy.subarray(index, index + w * 2), z * w * 2)
    }
    return { l, t, w, h, data }
  }
  changes(before: Uint32Array, previous: Uint8Array, initial = false) {
    const heights = this.heights()
    const pixels = this.ground()
    const rows: { offset: number; pixels: Uint32Array }[] = []
    for (let i = 0; !initial && i < pixels.length; i += sizeX) {
      let start = i,
        end = i + sizeX
      while (start < end && pixels[start] === before[start]) start++
      if (start === end) continue
      while (pixels[end - 1] === before[end - 1]) end--
      rows.push({ offset: start, pixels: pixels.slice(start, end) })
    }
    return {
      initial,
      rows,
      heights,
      field: heights.position.length ? this.field : undefined,
      terraceKey: this.terraceKey,
      roads: this.roads,
      sectors: this.sectors,
      lanes: this.lanes,
      stages: this.stages,
      fair: this.fair,
      canopy: this.canopyPatch(previous),
    }
  }
  accept(packet: ReturnType<Land['changes']>, renderer: Renderer) {
    if (packet.field) {
      this.field.set(packet.field)
      const g = this.terrain.geometry
      for (const name of ['position', 'normal'] as const) {
        const attr = g.attributes[name] as T.BufferAttribute
        for (const { start, data } of packet.heights[name]) {
          attr.array.set(data, start)
          attr.addUpdateRange(start, data.length)
        }
        attr.needsUpdate = true
      }
      g.boundingBox = g.boundingSphere = null
    }
    this.terraceKey = packet.terraceKey
    this.roads = packet.roads
    this.sectors = packet.sectors
    this.lanes = packet.lanes
    this.stages = packet.stages
    this.fair = packet.fair
    const map = this.terrain.material.map!
    const ground = this.ground()
    for (const { offset, pixels } of packet.rows) {
      ground.set(pixels, offset)
      if (!this.fullUpload) map.addUpdateRange(offset * 4, pixels.length * 4)
    }
    if (packet.rows.length) map.needsUpdate = true
    if (packet.canopy) {
      const { l, t, w, h, data } = packet.canopy
      for (let z = 0; z < h; z++) this.canopy.set(data.subarray(z * w * 2, (z + 1) * w * 2), ((t + z) * 1024 + l) * 2)
      if (!packet.initial) renderer.textures.patch(this.shore, data, l, t, w, h)
    }
  }
  /** Low-frequency hills beyond the playable area keep the horizon continuous. */
  skyline() {
    const g = this.g
    const x0 = g.x0 + (g.w - 1) / 2,
      z0 = g.z0 + (g.h - 1) / 2
    const geo = new T.PlaneGeometry(g.w + 221, g.h + 210, 115, 98)
    geo.rotateX(-Math.PI / 2)
    geo.translate(x0, 0, z0)
    const p = geo.attributes.position,
      cols = new Float32Array(p.count * 3)
    const col = new T.Color()
    for (let i = 0; i < p.count; i++) {
      const x = p.getX(i),
        z = p.getZ(i)
      const dx = Math.abs(x - x0) - (g.w - 5) / 2,
        dz = Math.abs(z - z0) - (g.h - 6) / 2
      const d = Math.max(dx, dz)
      const n = noise(x * 0.071, z * 0.055),
        k = noise(x * 0.24, z * 0.193)
      const ridge = 1 - Math.abs(2 * noise(x * 0.026, z * 0.034) - 1)
      const crest = 7.5 + sq(ridge) * 8.5 + sq(n) * 12.6 + k * 2.9
      const far = smooth(clamp((d - 13) / 41))
      const h =
        d <= -1 ? -3 : mix(this.y(x, z) - 0.63, crest + far * (19 * ridge + 6 * k + 7.13), smooth(clamp(d / 14)))
      p.setY(i, h)
      col
        .setHex(h > 27 ? 0xcbd6d6 : h > 16 ? 0x8e9a98 : 0x507751)
        .lerp(new T.Color(0x93abb9), 0.47 * far)
        .multiplyScalar(0.69 + 0.376 * k)
      col.toArray(cols, i * 3)
    }
    geo.setAttribute('color', new T.BufferAttribute(cols, 3))
    geo.computeVertexNormals()
    return geo
  }
  horizon(seed?: Shape) {
    const material = new T.MeshLambertMaterial({ vertexColors: true })
    material.onBeforeCompile = shader => {
      // Only the backdrop gains extra atmospheric distance, fading the
      // high ridges into the same changing sky as the foreground.
      shader.vertexShader = shader.vertexShader.replace(
        '#include <fog_vertex>',
        `#include <fog_vertex>
        #ifdef USE_FOG
          vFogDepth += 32. * smoothstep(7., 32., position.y);
        #endif`
      )
    }
    return new T.Mesh(seed ? restore(seed) : this.skyline(), material)
  }
}
