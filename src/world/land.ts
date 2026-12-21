import * as T from 'three'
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
  radius,
  segment,
} from '../state'
import { Random, noise, smooth, tau } from './random'
import { bridgeY } from './castle'
import { cover, groundDetail } from './sward'
import type { Fair } from './fair'

export interface Road {
  a: Point
  b: Point
  width: number
  paved: boolean
  path: boolean
}
const sizeX = 2048,
  sizeY = 1720
const sq = (a: number) => a * a
export class Land {
  readonly detail = { value: 1 }
  readonly season = { value: 0 }
  readonly fine = groundDetail()
  fair?: Fair
  readonly posts: Point[]
  readonly march: Catalog['march']
  private readonly sectors = new Map<number, Road[]>()
  readonly g: Ground
  readonly roads: Road[] = []
  readonly terrain: T.Mesh<T.PlaneGeometry, T.MeshLambertMaterial>
  private canvas = document.createElement('canvas')
  private glow = document.createElement('canvas')
  private readonly canopy = new Uint8Array(1024 * 860 * 2)
  readonly shore = new T.DataTexture(this.canopy, 1024, 860, T.RGFormat)
  private base = document.createElement('canvas')
  private readonly brush = new Map<string, HTMLCanvasElement>()
  private readonly pixels?: Uint8Array
  private readonly field: Float32Array
  readonly c: CanvasRenderingContext2D
  private readonly baseRoads: Road[] = []
  readonly river: boolean
  constructor(cat: Catalog, state: State, software = false) {
    this.march = cat.march
    this.posts = cat.posts
    const g = (this.g = cat.ground)
    this.river = state.land === 'aue'
    this.field = Float32Array.from(g.cm, h => h * 0.01)
    // Natural flat terraces under the original houses. The walking surface
    // and the rendered terrain both read from this smoothed field.
    for (const town of state.towns)
      for (const b of state.realm ? [] : town.buildings.slice(0, 10)) {
        if (!b) continue
        const [x, z] = b.at,
          r = radius(b.kind),
          y = this.y(x, z)
        for (let j = Math.floor(z - r - 2); j < z + r + 2; j++)
          for (let i = Math.floor(x - r - 2); i < x + r + 2; i++) {
            const d = Math.hypot(i - x, j - z)
            const n = (j - g.z0) * g.w + i - g.x0
            this.field[n] = mix(this.field[n], y, smooth(clamp((r + 1.25 - d) / 1.48)))
          }
      }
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
    this.grass()
    if (software) this.pixels = new Uint8Array(sizeX * sizeY * 4)
    const texture = this.pixels ? new T.DataTexture(this.pixels, sizeX, sizeY) : new T.CanvasTexture(this.canvas)
    texture.magFilter = T.LinearFilter
    texture.minFilter = T.LinearMipmapLinearFilter
    texture.generateMipmaps = true
    texture.colorSpace = T.SRGBColorSpace
    texture.flipY = false
    texture.anisotropy = 4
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
    this.shore.minFilter = this.shore.magFilter = T.LinearFilter
    this.glow.width = 1024
    this.glow.height = 860
    const lights = new T.CanvasTexture(this.glow)
    lights.flipY = false
    const mat = new T.MeshLambertMaterial({
      map: texture,
      emissiveMap: lights,
      emissive: 0xff9a47,
      emissiveIntensity: 0,
    })
    mat.onBeforeCompile = shader => {
      // Lanterns reveal the underlying path, cobbles and grass.
      shader.uniforms.uFoliage = { value: this.shore }
      shader.uniforms.uSward = { value: this.fine }
      shader.uniforms.uRich = this.detail
      shader.uniforms.uSeason = this.season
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
        'uniform sampler2D uSward,uFoliage;uniform float uRich,uSeason;\n' +
        shader.fragmentShader.replace('#include <map_fragment>', cover)
      shader.fragmentShader = shader.fragmentShader.replace(
        '#include <emissivemap_fragment>',
        '#include <emissivemap_fragment>\n totalEmissiveRadiance *= .095 + diffuseColor.rgb * 1.36;'
      )
    }
    this.terrain = new T.Mesh(geo, mat)
    this.terrain.receiveShadow = true
  }
  // A single additive field gives the light from every lantern a pool on
  // the uneven ground. There is no hardware light per window.
  lanterns(lights: T.Vector3[]) {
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
    this.terrain.material.emissiveMap!.needsUpdate = true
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
    return mix(mix(f[n], f[n + 1], a), mix(f[n + g.w], f[n + g.w + 1], a), b)
  }
  walk(x: number, z: number) {
    const y = this.y(x, z)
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
  private grass() {
    const g = this.g
    const tmp = document.createElement('canvas')
    tmp.width = sizeX / 2
    tmp.height = sizeY / 2
    const ctx = tmp.getContext('2d')!
    const out = ctx.createImageData(tmp.width, tmp.height),
      data = out.data
    const r = new Random(492)
    for (let j = 0, k = 0; j < tmp.height; j++)
      for (let i = 0; i < tmp.width; i++, k += 4) {
        const x = g.x0 + (i / tmp.width) * (g.w - 1),
          z = g.z0 + (j / tmp.height) * (g.h - 1)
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
        const coast = 1 - smooth(clamp((y - 0.14 + 0.24 * (q - 0.5) + 0.2 * (local - 0.5)) / 0.52))
        const forest = zone === 1 ? 0.93 : 1
        const gold = zone === 5 ? 15 : 0
        const rr = mix(94 + autumn * 39 + gold, 143, gravel * 0.48)
        const gg = mix(153 + autumn * 14, 140, gravel * 0.48)
        const bb = mix(74 - autumn * 6, 80, gravel * 0.48)
        const wet = clamp((y + 0.24) * 2)
        data[k] = mix(mix(rr * forest, 126, mountain), 153 + wet * 50, coast) + d
        data[k + 1] = mix(mix(gg * forest, 126, mountain), 150 + wet * 25, coast) + d * 0.86
        data[k + 2] = mix(mix(bb * forest, 112, mountain), 105 + wet * 19, coast) + d * 0.63
        data[k + 3] = 255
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
      blot = document.createElement('canvas')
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
  paint(state: State) {
    const c = this.c,
      g = this.g
    this.canopy.fill(0)
    this.shore.needsUpdate = true
    c.resetTransform()
    c.drawImage(this.base, 0, 0)
    const sx = sizeX / (g.w - 1),
      sz = sizeY / (g.h - 1)
    c.setTransform(sx, 0, 0, sz, -g.x0 * sx, -g.z0 * sz)
    c.lineCap = c.lineJoin = 'round'
    this.roads.length = 0
    this.roads.push(...this.baseRoads)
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
    for (const t of state.towns) for (const path of t.paving) add(path, true)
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
  finish() {
    if (this.pixels) this.pixels.set(this.c.getImageData(0, 0, sizeX, sizeY).data)
    this.terrain.material.map!.needsUpdate = true
  }
  /** Low-frequency hills beyond the playable area keep the horizon continuous. */
  horizon() {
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
    return new T.Mesh(geo, new T.MeshLambertMaterial({ vertexColors: true, flatShading: true }))
  }
}

export function water(land: Land) {
  const { w, h, x0, z0 } = land.g
  const factor = land.march ? 1 : 2
  const geo = new T.PlaneGeometry(w - 1, h - 1, (w - 1) * factor, (h - 1) * factor)
  geo.rotateX(-Math.PI / 2)
  geo.translate(x0 + (w - 1) / 2, 0.05, z0 + (h - 1) / 2)
  const p = geo.getAttribute('position'),
    depth = new Float32Array(p.count)
  for (let i = 0; i < p.count; i++) depth[i] = 0.05 - land.y(p.getX(i), p.getZ(i))
  geo.setAttribute('depth', new T.BufferAttribute(depth, 1))
  const indices: number[] = [],
    idx = geo.index!.array
  for (let i = 0; i < idx.length; i += 3) {
    if (Math.max(depth[idx[i]], depth[idx[i + 1]], depth[idx[i + 2]]) > -0.18)
      indices.push(idx[i], idx[i + 1], idx[i + 2])
  }
  geo.setIndex(indices)
  const mat = new T.ShaderMaterial({
    uniforms: {
      uTime: { value: 0 },
      uDetail: { value: 1 },
      uLight: { value: 1 },
      uCanopy: { value: land.shore },
      uBridge: { value: land.river },
      uBounds: { value: new T.Vector4(land.g.x0, land.g.z0, land.g.w - 1, land.g.h - 1) },
    },
    vertexShader: `
    attribute float depth;
    varying float vDepth;
    varying vec3 worldPos;
    void main() {
      vDepth=depth;
      worldPos=position;
      gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1.);
    }`,
    fragmentShader: `
    uniform float uTime;
    uniform float uDetail;
    uniform float uLight;
    uniform sampler2D uCanopy;
    uniform vec4 uBounds;
    uniform bool uBridge;
    varying float vDepth;
    varying vec3 worldPos;
    float hash(vec2 p){
      vec3 p3=fract(vec3(p.xyx)*.1031);
      p3+=dot(p3,p3.yzx+33.33);
      return fract((p3.x+p3.y)*p3.z);
    }
    float n(vec2 p) {
      vec2 i=floor(p),f=fract(p); f=f*f*(3.-2.*f);
      return mix(mix(hash(i),hash(i+vec2(1.,0.)),f.x),mix(hash(i+vec2(0.,1.)),hash(i+1.),f.x),f.y);
    }
    void main(){
      vec2 p=worldPos.xz;
      float t=uTime;
      vec3 eye=normalize(cameraPosition-worldPos);
      float rip=n(p*vec2(3.,16.)+vec2(t*.54,-t*1.8))*.57+n(p*vec2(4.,8.)-vec2(t*.37,t*1.13))*.43;
      if(uDetail>1.5){
        float small=n(p*vec2(9.3,36.)+vec2(t*1.14,-t*2.7));
        float bend=n(p*vec2(6.6,13.)+vec2(-t*1.43,t*2.31));
        rip=mix(rip,small*.46+bend*.54,.27);
      }
      float d=max(0.,vDepth+rip*.105-.065);
      vec3 deep=vec3(.014,.122,.163),shoal=vec3(.067,.277,.275);
      vec3 col=mix(vec3(.21,.32,.227),shoal,smoothstep(.0,.32,d));
      col=mix(col,deep,smoothstep(.22,1.14,d));
      float fresnel=pow(max(0.,1.-eye.y),2.);
      float trail=n(p*vec2(1.13,4.91)-vec2(.5,.8)*t);
      float shimmer=smoothstep(.784,.934,rip+.19*trail-.046);
      float trees=0.;
      vec2 wave=(vec2(trail,rip)-.5)*vec2(.37,.84);
      vec2 slope=-eye.xz/max(eye.y,.21);
      float steps=uDetail<.5?3.:uDetail<1.5?6.:uDetail<2.5?9.:13.;
      for(int i=1;i<=13;i++){
        if(float(i)>steps)break;
        float height=7.6*float(i)/steps;
        vec2 ray=p+(slope+wave*.53)*height;
        float top=texture2D(uCanopy,(ray-uBounds.xy)/uBounds.zw).r*12.;
        trees=max(trees,smoothstep(-.2,.22,top-height));
      }
      vec3 sky=vec3(.25,.414,.623);
      vec3 shade=vec3(.018,.056,.046)*(rip+.5);
      col+=vec3(.073,.124,.171)*(rip-.37);
      col=mix(col,mix(sky,shade,trees),min(.91,.18+fresnel*.87));
      col=mix(col,shade,trees*.34);
      col+=vec3(.055,.105,.113)*smoothstep(.76,.87,trail);
      col+=vec3(.36,.405,.42)*shimmer;
      col+=vec3(.095,.143,.134)*(1.-smoothstep(.02,.068,abs(d-.078-.06*trail)));
      if(uBridge){
        vec2 pt=p-vec2(16.,2.5);
        // Shade under the deck and a rippled reflection in front of each arch.
        float obscured=(1.-smoothstep(1.14,1.62,abs(pt.y+.34)))*(1.-smoothstep(4.9,5.64,abs(pt.x-.42)));
        float reflectBridge=0.;
        for(int i=1;i<=5;i++){
          float h=float(i)*.414;
          vec2 b=pt+(slope+wave*.51)*h;
          float span=abs(mod(b.x+1.645,3.29)-1.645);
          float arch=sqrt(max(0.,1.-span*span*.44))*1.205-.215;
          float roof=1.48+.53*cos(b.x*.314);
          if(abs(b.y)<1.17&&abs(b.x)<5.2&&h<roof&&h>arch)reflectBridge=1.;
        }
        col=mix(col,vec3(.073,.096,.095)*(rip+.56),reflectBridge*(.38+.51*fresnel));
        col*=1.-obscured*.59;
        float crest=length(vec2(mod(pt.x+3.29,3.29)-1.645,abs(pt.y)-1.02));
        if(abs(pt.x)<5.43)col+=vec3(.095,.149,.153)*(1.-smoothstep(.009,.051,abs(crest-.43-rip*.14)));
      }
      if(uDetail>1.5) {
        float curl=n(p*vec2(3.2,5.9)+vec2(.09*t,.26*t));
        float sparkle=smoothstep(.72,.975,rip*1.44+trail*.28-curl*.54);
        float light=dot(reflect(-eye,normalize(vec3((trail-.5)*.49,1.,(rip-.5)*.56))),normalize(vec3(-.41,.7,-.67)));
        col+=vec3(.69,.58,.34)*pow(max(light,0.),92.)*sparkle;
        float foam=(1.-smoothstep(.005,.096,abs(d-.193-curl*.113+.049*sin(t*1.6+p.x*2.5))));
        col+=vec3(.17,.23,.26)*foam*smoothstep(.41,.78,rip);
        if(uDetail>2.5){
          float caustic=abs(n(p*vec2(3.5,5.6)+vec2(t*.3,-t*.7))-curl);
          col+=vec3(.054,.121,.092)*exp(-23.*caustic)*(1.-smoothstep(.01,.76,d));
        }
      }
      col*=uLight;
      gl_FragColor=vec4(col,1.);
      #include <tonemapping_fragment>
      #include <colorspace_fragment>
    }`,
  })
  return new T.Mesh(geo, mat)
}
