/** Hands the village of the old game over to the two engine probes: the same
 * houses, ground, trees and people for both. Runs in the page of studio.mjs. */
import * as T from 'three'
import { compact, Glb, outward, tangents, type Primitive } from './glb'
import { levels } from '../../src/world/distance'
import { barkMap } from '../../src/world/bark'
import { Rig, type Stance } from '../../src/world/humanPose'
import { attire, PARTS, type Attire } from '../../src/world/humanAttire'
import { MeshoptSimplifier } from 'three/addons/libs/meshopt_simplifier.module.js'
declare const world: any, game: any
declare const put: (name: string, base64: string) => Promise<void>

const REACH = 80
const centre = [-6, -6]
async function save(name: string, data: Blob | string) {
  const blob = typeof data === 'string' ? new Blob([data]) : data
  const bytes = new Uint8Array(await blob.arrayBuffer())
  const step = 0x600000
  for (let i = 0; i < bytes.length; i += step) {
    let s = ''
    const part = bytes.subarray(i, i + step)
    for (let k = 0; k < part.length; k += 0x8000) s += String.fromCharCode(...part.subarray(k, k + 0x8000))
    await put((i ? '+' : '') + name, btoa(s))
  }
}
async function savePixels(name: string, data: Uint8ClampedArray, w: number, h: number) {
  // Uncompressed, so that no canvas multiplies the colours by their alpha.
  await save(name + '.' + w + 'x' + h + '.rgba', new Blob([data as BlobPart]))
}
async function pixels(url: string, w?: number, h?: number) {
  const bitmap = await createImageBitmap(await (await fetch(url)).blob(), {
    premultiplyAlpha: 'none',
    colorSpaceConversion: 'none',
  })
  w ??= bitmap.width
  h ??= bitmap.height
  // WebGL reads the plain values; a 2D canvas would lose colour under alpha 0.
  const gl = new OffscreenCanvas(w, h).getContext('webgl2', { premultipliedAlpha: false })!
  const t = gl.createTexture()
  gl.bindTexture(gl.TEXTURE_2D, t)
  gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, false)
  gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, gl.RGBA, gl.UNSIGNED_BYTE, bitmap)
  gl.bindFramebuffer(gl.FRAMEBUFFER, gl.createFramebuffer())
  gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, t, 0)
  const out = new Uint8ClampedArray(bitmap.width * bitmap.height * 4)
  gl.readPixels(0, 0, bitmap.width, bitmap.height, gl.RGBA, gl.UNSIGNED_BYTE, new Uint8Array(out.buffer))
  return { data: out, w: bitmap.width, h: bitmap.height }
}
const toLinear = (x: number) => (x <= 0.04045 ? x / 12.92 : ((x + 0.055) / 1.055) ** 2.4)
const toSrgb = (x: number) => (x <= 0.0031308 ? x * 12.92 : 1.055 * x ** (1 / 2.4) - 0.055)
const ROUGH = [0.62, 0.8, 0.93, 0.74, 0.44, 0.6, 0.86, 0.97, 0.78, 0.6, 0.6, 0.66, 0.72, 0.08, 0.6, 0.6]
let brightest = 0,
  turned = 0
function colours(src: ArrayLike<number> | undefined, used: ArrayLike<number>, scale?: (i: number) => number) {
  const out = new Uint16Array(used.length * 4)
  for (let i = 0; i < used.length; i++) {
    for (let k = 0; k < 3; k++) {
      const v = (src ? src[used[i] * 3 + k] : 1) * (scale?.(used[i]) ?? 1)
      brightest = Math.max(brightest, v)
      out[i * 4 + k] = Math.round(65535 * Math.min(1, v))
    }
    out[i * 4 + 3] = 65535
  }
  return out
}
function pick(a: any, used: Uint32Array, width: number) {
  const out = new Float32Array(used.length * width)
  for (let i = 0; i < used.length; i++)
    for (let k = 0; k < width; k++) out[i * width + k] = a.getComponent(used[i], k)
  return out
}
function primitive(g: T.BufferGeometry, index: ArrayLike<number>, material: number, relief = true): Primitive {
  const c = compact(index)
  const pos = pick(g.attributes.position, c.used, 3),
    nor = pick(g.attributes.normal, c.used, 3)
  const p: Primitive = {
    attributes: { POSITION: pos, NORMAL: nor },
    index: c.index,
    material,
  }
  for (let i = 0; i < nor.length; i += 3) {
    const l = Math.hypot(nor[i], nor[i + 1], nor[i + 2]) || 1
    for (let k = 0; k < 3; k++) nor[i + k] /= l
  }
  turned += outward(pos, nor, c.index)
  if (g.attributes.uv) {
    const uv = pick(g.attributes.uv, c.used, 2)
    p.attributes.TEXCOORD_0 = uv
    if (relief) p.attributes.TANGENT = tangents(pos, nor, uv, c.index)
  }
  p.attributes.COLOR_0 = colours(g.attributes.color?.array, c.used)
  return p
}
const paint = (glb: Glb) => ({
  haus: glb.material({
    name: 'haus',
    doubleSided: true,
    pbrMetallicRoughness: {
      baseColorTexture: glb.picture('haus.png'),
      metallicRoughnessTexture: glb.picture('haus_orm.png'),
      metallicFactor: 1,
      roughnessFactor: 1,
    },
    normalTexture: glb.picture('haus_n.png'),
    occlusionTexture: glb.picture('haus_orm.png'),
  }),
  glas: glb.material({
    name: 'glas',
    doubleSided: true,
    pbrMetallicRoughness: {
      baseColorTexture: glb.picture('haus.png'),
      metallicFactor: 0,
      roughnessFactor: 0.12,
    },
  }),
})
const vec = (v: T.Vector3) => v.toArray().map(x => +x.toFixed(4))

async function houses(scene: any) {
  const glb = new Glb(),
    { haus, glas } = paint(glb)
  scene.haeuser = []
  let n = 0,
    triangles = 0
  for (const g of world.structures.children as T.Group[]) {
    const near: Primitive[] = [],
      far: Primitive[] = []
    g.updateMatrixWorld(true)
    const box = new T.Box3()
    for (const m of g.children as T.Mesh[]) {
      if (!m.isMesh || !m.layers.isEnabled(0) || !m.geometry.attributes.uv) continue
      const index = m.geometry.index!.array
      const r = levels.get(m.geometry) ?? [0, index.length]
      const pane = m.geometry.groups[1]?.count ?? 0
      const geometry = m.geometry.clone().applyMatrix4(m.matrix)
      const level = (k: number, out: Primitive[]) => {
        out.push(primitive(geometry, index.slice(r[k], r[k + 1] - pane), haus))
        if (pane) out.push(primitive(geometry, index.slice(r[k + 1] - pane, r[k + 1]), glas, false))
      }
      level(0, near)
      level(r.length > 3 ? 2 : 0, far)
      geometry.computeBoundingBox()
      box.union(geometry.boundingBox!)
    }
    if (!near.length) continue
    triangles += near.reduce((a, p) => a + p.index.length / 3, 0)
    const place = { translation: vec(g.position), rotation: g.quaternion.toArray() }
    glb.node({ name: 'haus' + n, mesh: glb.mesh('haus' + n, near), ...place })
    glb.node({ name: 'haus' + n + '_fern', mesh: glb.mesh('haus' + n + '_fern', far), ...place })
    scene.haeuser.push({ name: 'haus' + n, ort: vec(g.position), min: vec(box.min), max: vec(box.max) })
    n++
  }
  await save('dorf.glb', glb.blob())
  scene.lichter = (world.lights as any[]).map(l => vec(l.at))
  return { haeuser: n, triangles, lichter: scene.lichter.length }
}

async function ground(scene: any) {
  const L = world.landscape,
    t = L.terrain as T.Mesh
  const glb = new Glb()
  const boden = glb.material({
    name: 'boden',
    pbrMetallicRoughness: { baseColorTexture: glb.picture('boden.png'), metallicFactor: 0, roughnessFactor: 0.95 },
  })
  const wasser = glb.material({
    name: 'wasser',
    pbrMetallicRoughness: { baseColorFactor: [0.012, 0.07, 0.08, 1], metallicFactor: 0, roughnessFactor: 0.06 },
  })
  const p = primitive(t.geometry, t.geometry.index!.array, boden, false)
  delete p.attributes.COLOR_0
  glb.node({ name: 'boden', mesh: glb.mesh('boden', [p]) })
  const w = world.terrainWater as T.Mesh
  const wg = w.geometry.clone()
  if (!wg.attributes.normal) wg.computeVertexNormals()
  const q = primitive(wg, (wg.index?.array ?? Uint32Array.from({ length: wg.attributes.position.count }, (_, i) => i)) as any, wasser, false)
  delete q.attributes.COLOR_0
  glb.node({ name: 'wasser', mesh: glb.mesh('wasser', [q]), translation: vec(w.position) })
  await save('land.glb', glb.blob())
  const im = (t.material as any).map.image
  const d = new Uint8ClampedArray(im.data)
  for (let i = 3; i < d.length; i += 4) d[i] = 255
  await savePixels('boden', d, im.width, im.height)
  const box = new T.Box3().setFromBufferAttribute(t.geometry.attributes.position as any)
  const y: number[] = [],
    [w0, h0] = [306, 246]
  for (let j = 0; j < h0; j++) for (let i = 0; i < w0; i++) y.push(+L.y(i - 152.5, j - 122.5).toFixed(2))
  await save('hoehen.json', JSON.stringify({ x0: -152.5, z0: -122.5, schritt: 1, w: w0, y }))
  scene.land = { min: vec(box.min), max: vec(box.max), wasser: Object.keys(w.geometry.attributes) }
  return scene.land
}

/** Leaves, bark and the painted things of a plant in two pictures. */
async function plantPictures() {
  const b = await pixels('/src/art/boughs.webp')
  const size = 2048,
    out = new Uint8ClampedArray(size * size * 4)
  for (let y = 0; y < size; y++)
    for (let x = 0; x < size; x++) {
      const u = ((x + 0.5) / size) * b.w - 0.5,
        v = ((y + 0.5) / size) * b.h - 0.5
      const x0 = Math.max(0, Math.floor(u)),
        y0 = Math.max(0, Math.floor(v)),
        x1 = Math.min(b.w - 1, x0 + 1),
        y1 = Math.min(b.h - 1, y0 + 1)
      const fx = Math.max(0, u - x0),
        fy = Math.max(0, v - y0)
      const s = [0, 1, 2, 3].map(k => {
        const at = (i: number, j: number) => b.data[(j * b.w + i) * 4 + k] / 255
        return (at(x0, y0) * (1 - fx) + at(x1, y0) * fx) * (1 - fy) + (at(x0, y1) * (1 - fx) + at(x1, y1) * fx) * fy
      })
      const right = x >= size / 2,
        low = y >= size / 2
      const fir = right && low
      const g = s[1]
      let value = fir ? 0.1 + 3.7 * g * g : 0.069 + 1.583 * g
      if (!right && low) value *= 0.786
      const hue = fir ? 1.1 : 0.35
      const o = (y * size + x) * 4
      for (let k = 0; k < 3; k++)
        out[o + k] = 255 * toSrgb(Math.min(1, Math.max(0, (value * (1 + hue * (s[k] - g))) / LEAF)))
      out[o + 3] = 255 * s[3]
    }
  await savePixels('laub', out, size, size)
  const bark = barkMap().image as any,
    kit = await pixels('/src/art/surfaces.webp')
  // Three barks above, the sheet of the houses in the lower half.
  const W = 1024,
    H = 2048,
    wood = new Uint8ClampedArray(W * H * 4)
  for (let y = 0; y < H / 2; y++)
    for (let x = 0; x < W; x++) {
      const kind = Math.floor(x / 256),
        o = (y * W + x) * 4
      const n = ((y >> 1) * 256 + (x & 255)) * 4
      const [r, g, bl] = [0, 1, 2].map(k => bark.data[n + k] / 255)
      const grain = kind >= 2 ? 0.24 + 0.77 * g : kind === 1 ? bl * bl : 0.064 + 1.26 * r
      const v = (y + 0.5) / 1024
      const step = (a: number, c: number, q: number) => {
        const t = Math.min(1, Math.max(0, (q - a) / (c - a)))
        return t * t * (3 - 2 * t)
      }
      const moss = step(0.57, 0.786, g) * (0.2 + 0.8 * (1 - step(0.07, 0.21, v)))
      const tint = [0.69, 0.94, 0.46]
      for (let k = 0; k < 3; k++)
        wood[o + k] = 255 * toSrgb(Math.min(1, (grain * (1 - moss) + tint[k] * grain * moss) / BARK))
      wood[o + 3] = 255
    }
  for (let y = 0; y < 1024; y++)
    for (let x = 0; x < 1024; x++) {
      const o = ((y + 1024) * W + x) * 4
      for (let k = 0; k < 3; k++) {
        let s = 0
        for (const [i, j] of [[0, 0], [1, 0], [0, 1], [1, 1]]) s += kit.data[((2 * y + j) * kit.w + 2 * x + i) * 4 + k]
        wood[o + k] = s / 4
      }
      wood[o + 3] = 255
    }
  await savePixels('holz', wood, W, H)
  for (let i = 3; i < kit.data.length; i += 4) kit.data[i] = 255
  await savePixels('haus', kit.data, kit.w, kit.h)
  const rel = await pixels('/src/art/relief.webp')
  const orm = new Uint8ClampedArray(rel.data.length)
  for (let y = 0; y < rel.h; y++)
    for (let x = 0; x < rel.w; x++) {
      const i = (y * rel.w + x) * 4
      const cell = Math.floor((y * 4) / rel.h) * 4 + Math.floor((x * 4) / rel.w)
      const cavity = rel.data[i + 2] / 255
      orm[i] = 255 * cavity
      orm[i + 1] = 255 * Math.min(1, ROUGH[cell] + (1 - cavity) * 0.25)
      orm[i + 2] = 0
      orm[i + 3] = 255
      const a = rel.data[i] / 127.5 - 1,
        b = rel.data[i + 1] / 127.5 - 1
      rel.data[i + 2] = 127.5 + 127.5 * Math.sqrt(Math.max(0.05, 1 - a * a - b * b))
      rel.data[i + 3] = 255
    }
  await savePixels('haus_n', rel.data, rel.w, rel.h)
  await savePixels('haus_orm', orm, rel.w, rel.h)
  for (const name of ['mann', 'frau', 'mann_n', 'frau_n']) {
    const p = await pixels('/people/' + name + '.webp')
    await savePixels(name, p.data, p.w, p.h)
  }
}
const INSET = 0.006,
  HIP = 0.47
const LEAF = 1.65,
  BARK = 1.33
/** Everything of a plant that shows in summer, as leaves and as wood. */
function plant(g: T.BufferGeometry, laub: number, holz: number) {
  const index = g.index?.array ?? Uint32Array.from({ length: g.attributes.position.count }, (_, i) => i)
  const anchor = g.attributes.anchor as T.BufferAttribute | undefined,
    uv = g.attributes.uv as T.BufferAttribute | undefined,
    col = g.attributes.color
  const lists: [number[], number[]] = [[], []]
  const n = g.attributes.position.count,
    to = new Float32Array(n * 2),
    gain = new Float32Array(n)
  for (let i = 0; i < n; i++) {
    const u = uv ? uv.getX(i) : 0.1,
      v = uv ? uv.getY(i) : 0.1
    const qx = (u - Math.floor(u)) * 4,
      qy = v * 4
    const sx = Math.floor(qx),
      sy = Math.floor(qy)
    const c = (x: number) => Math.min(1, Math.max(0, (x - 0.009) / 0.982))
    const lx = c(qx - sx),
      ly = c(qy - sy)
    let spray: number[] | undefined,
      cluster = 0
    if (sy === 2 && sx > 0) {
      cluster = sx
      spray = sx === 3 ? [lx + 1, 1 - ly + 1] : [lx, ly]
    } else if (sy === 3 && sx >= 2) {
      cluster = sx + 2
      spray = [lx + (sx === 2 ? 1 : 0), ly + (sx === 3 ? 1 : 0)]
    }
    if (spray) {
      to[i * 2] = spray[0] * 0.49 + 0.01 + Math.floor(spray[0] * 0.9999) * 0.01
      to[i * 2 + 1] = spray[1] * 0.49 + 0.01 + Math.floor(spray[1] * 0.9999) * 0.01
      gain[i] = cluster > 1 ? LEAF : LEAF
    } else if (sy === 0 && sx > 0) {
      const kind = sx - 1
      to[i * 2] = (kind + 0.004 + lx * 0.992) / 4
      to[i * 2 + 1] = ly * 0.498 + 0.001
      gain[i] = BARK
    } else {
      to[i * 2] = u - Math.floor(u)
      to[i * 2 + 1] = 0.5 + v / 2
      gain[i] = 1
    }
    if (spray) gain[i] = -gain[i]
  }
  for (let i = 0; i < index.length; i += 3) {
    const kind = anchor ? Math.floor(anchor.getW(index[i]) + 0.01) : 0
    // Bare twigs, blossom and snow are not there in summer.
    if (kind === 3 || kind === 4 || kind === 6) continue
    lists[gain[index[i]] < 0 ? 0 : 1].push(index[i], index[i + 1], index[i + 2])
  }
  const out: Primitive[] = []
  lists.forEach((list, k) => {
    if (!list.length) return
    const c = compact(list)
    const nor = pick(g.attributes.normal, c.used, 3)
    for (let i = 0; i < nor.length; i += 3) {
      const l = Math.hypot(nor[i], nor[i + 1], nor[i + 2]) || 1
      for (let q = 0; q < 3; q++) nor[i + q] /= l
    }
    const uvs = new Float32Array(c.used.length * 2)
    c.used.forEach((v, i) => uvs.set(to.subarray(v * 2, v * 2 + 2), i * 2))
    out.push({
      attributes: {
        POSITION: pick(g.attributes.position, c.used, 3),
        NORMAL: nor,
        TEXCOORD_0: uvs,
        COLOR_0: colours(col?.array, c.used, i => Math.abs(gain[i]) * 0.6),
      },
      index: c.index,
      material: k ? holz : laub,
    })
  })
  return out
}
async function plants(scene: any) {
  const glb = new Glb()
  const laub = glb.material({
    name: 'laub',
    doubleSided: true,
    alphaMode: 'MASK',
    alphaCutoff: 0.43,
    pbrMetallicRoughness: { baseColorTexture: glb.picture('laub.png'), metallicFactor: 0, roughnessFactor: 0.78 },
  })
  const holz = glb.material({
    name: 'holz',
    doubleSided: true,
    pbrMetallicRoughness: { baseColorTexture: glb.picture('holz.png'), metallicFactor: 0, roughnessFactor: 0.9 },
  })
  const wiese = glb.material({
    name: 'wiese',
    doubleSided: true,
    pbrMetallicRoughness: { metallicFactor: 0, roughnessFactor: 0.9 },
  })
  scene.pflanzen = []
  const m = new T.Matrix4(),
    p = new T.Vector3(),
    q = new T.Quaternion(),
    s = new T.Vector3(),
    e = new T.Euler()
  const report: string[] = []
  world.flora.catalogue.forEach((stand: any, k: number) => {
    const grass = !stand.batch.casts
    const items: number[][] = []
    const reach = grass ? 34 : REACH
    for (const cell of stand.cells.values())
      for (let i = 0; i < cell.source.length; i += 19) {
        m.fromArray(cell.source, i).decompose(p, q, s)
        if (Math.hypot(p.x - centre[0], p.z - centre[1]) > reach) continue
        e.setFromQuaternion(q, 'YXZ')
        items.push([p.x, p.y, p.z, e.y, s.x, s.y, ...cell.source.slice(i + 16, i + 19)].map(x => +x.toFixed(4)))
      }
    if (!items.length) return
    // Four tints for an engine that wants one colour per batch.
    const light = (a: number[]) => a[6] * 0.3 + a[7] * 0.59 + a[8] * 0.11
    const order = items.map((_, i) => i).sort((a, b) => light(items[a]) - light(items[b]))
    const tones: number[][] = []
    for (let t = 0; t < 4; t++) {
      const part = order.slice(Math.floor((t * order.length) / 4), Math.floor(((t + 1) * order.length) / 4))
      const mean = [0, 0, 0]
      for (const i of part) for (let c = 0; c < 3; c++) mean[c] += items[i][6 + c] / Math.max(1, part.length)
      for (const i of part) items[i].push(t)
      tones.push(mean.map(x => +x.toFixed(4)))
    }
    const shape = (g: T.BufferGeometry) =>
      grass
        ? [(() => { const r = primitive(g, (g.index?.array ?? Uint32Array.from({ length: g.attributes.position.count }, (_, i) => i)) as any, wiese, false); delete r.attributes.TEXCOORD_0; return r })()]
        : plant(g, laub, holz)
    const near = shape(stand.batch.geometry),
      far = stand.batch.distant ? shape(stand.batch.distant) : undefined
    const count = (x: Primitive[]) => x.reduce((a, b) => a + b.index.length / 3, 0)
    glb.node({ name: 'form' + k, mesh: glb.mesh('form' + k, near) })
    if (far) glb.node({ name: 'form' + k + '_fern', mesh: glb.mesh('form' + k + '_fern', far) })
    scene.pflanzen.push({ form: 'form' + k, fern: !!far, wiese: grass, toene: tones, orte: items })
    report.push(`form${k} ${grass ? 'Wiese' : 'Baum'} ${items.length} × ${count(near)}/${far ? count(far) : '-'}`)
  })
  await save('pflanzen.glb', glb.blob())
  return report
}

/** Records how the old game moves its people and writes it as clips. */
async function people(scene: any) {
  const kinds = world.people.humans.kinds as any[]
  type Frame = { pos: Float32Array; rot: Float32Array; walking: number; step: number; held: boolean; seated: boolean; lean: number; at: number; x: number; z: number; narrow: number }
  const takes = new Map<string, Frame[]>()
  const proto = Object.getPrototypeOf(kinds[0].rig) as Rig
  const original = proto.pose
  let now = 0
  proto.pose = function (this: Rig, s: Stance) {
    original.call(this, s)
    const n = this.count
    const f: Frame = {
      pos: new Float32Array(n * 3),
      rot: new Float32Array(n * 4),
      walking: s.walking,
      step: s.feet[0][2] - s.feet[1][2],
      held: s.held[0] || s.held[1] || s.gripping,
      seated: s.seated,
      lean: s.lean,
      at: Math.round(now * 30),
      x: s.x / s.scale,
      z: s.z / s.scale,
      narrow: this.narrow,
    }
    for (let i = 0; i < n; i++) {
      this.pos[i].toArray(f.pos, i * 3)
      this.rot[i].toArray(f.rot, i * 4)
    }
    const key = s.kind + ':' + s.key + ':' + s.look
    let list = takes.get(key)
    if (!list) takes.set(key, (list = []))
    list.push(f)
  }
  const real = performance.now.bind(performance)
  const start = real()
  performance.now = () => start + now * 1000
  const state = game.state
  const RATE = 30
  world.renderer.setSize(320, 200, false)
  world.lookAt(centre, 30)
  world.updateCamera(0, true)
  try {
    for (let i = 0; i < RATE * 14; i++) {
      now = i / RATE
      world.actors(state, state.tick + now * 10, 1 / RATE, false)
      world.render(7 + now, 1 / RATE, 0, null, false, 0.45)
    }
  } finally {
    proto.pose = original
    performance.now = real
  }
  const all = [...takes]
  const run = (f: Frame[], ok: (x: Frame) => boolean) => {
    let best: Frame[] = [],
      now: Frame[] = []
    for (const x of f) {
      if (ok(x) && (!now.length || x.at - now.at(-1)!.at <= 6)) now.push(x)
      else now = ok(x) ? [x] : []
      if (now.length > best.length) best = now
    }
    return best
  }
  const stir = (f: Frame[]) => {
    let sum = 0
    for (let i = 1; i < f.length; i++) for (let k = 0; k < f[i].pos.length; k++) sum += Math.abs(f[i].pos[k] - f[i - 1].pos[k])
    return f.length > 1 ? sum / (f.length - 1) : 0
  }
  const report: string[] = []
  const glb = new Glb()
  const pack = async (name: string) => {
    const buffer = await (await fetch('/people/' + name + '.bin')).arrayBuffer()
    const length = new DataView(buffer).getUint32(4, true)
    return { buffer, start: 8 + length, header: JSON.parse(new TextDecoder().decode(new Uint8Array(buffer, 8, length))) }
  }
  scene.leute = { sorten: [], clips: {} }
  for (const [kind, name] of ['mann', 'frau'].entries()) {
    const rig = kinds[kind].rig as Rig,
      narrow = kind ? 0.95 : 0.9
    const mine = all.filter(([k, f]) => +k[0] === kind && Math.abs(f[0].narrow - narrow) < 0.001).map(([k, f]) => ({ k, f }))
    const best = (ok: (x: Frame) => boolean, score: (f: Frame[]) => number) => {
      const list = mine.map(m => ({ k: m.k, f: run(m.f, ok) })).filter(m => m.f.length > 40 && m.f.at(-1)!.at - m.f[0].at > 90)
      list.sort((a, b) => score(b.f) - score(a.f))
      return list[0]
    }
    const fine = (f: Frame[]) => f.length / (f.at(-1)!.at - f[0].at)
    const clips: Record<string, ReturnType<typeof best>> = {
      gehen: best(x => x.walking > 0.95 && !x.held, f => fine(f) - (stir(f) * fine(f) > 0.4 ? 1 : 0)),
      arbeiten: best(x => x.walking < 0.02 && x.held && !x.seated, f => stir(f) * fine(f)),
      stehen: best(x => x.walking < 0.02 && !x.held && !x.seated, f => -Math.abs(stir(f) - 0.2)),
    }
    // Bones: the narrower shoulders of the game belong to the shape itself.
    const n = rig.count,
      inner = rig as any
    const heads: T.Vector3[] = rig.rest.map(v => v.clone())
    for (let i = 0; i < n; i++) {
      const p = rig.parent[i]
      if (p < 0) continue
      const d = rig.rest[i].clone().sub(rig.rest[p])
      if ((inner.upper[i] === 1 || inner.upper[i] === 3) && i !== rig.index.chest) d.x *= narrow
      heads[i] = heads[p].clone().add(d)
    }
    const names = Object.entries(rig.index).sort((a, b) => a[1] - b[1]).map(e => e[0])
    const first = glb.json.nodes.length
    for (let i = 0; i < n; i++) {
      const p = rig.parent[i],
        at = p < 0 ? new T.Vector3() : heads[i].clone().sub(heads[p])
      const children = [...Array(n).keys()].filter(c => rig.parent[c] === i).map(c => first + c)
      glb.node({ name: name + '_' + names[i], translation: at.toArray(), ...(children.length ? { children } : {}) }, false)
    }
    scene.leute['knochen_' + name] = names.map((b, i) => ({
      name: name + '_' + b,
      vater: rig.parent[i],
      ort: glb.json.nodes[first + i].translation,
    }))
    const inverse = new Float32Array(n * 16)
    // The root of the clips sits on the ground.
    const base = heads[0].clone()
    heads.forEach((h, i) => new T.Matrix4().makeTranslation(-(h.x - base.x), -(h.y - base.y), -(h.z - base.z)).toArray(inverse, i * 16))
    const skin = (glb.json.skins ??= []).push({
      name,
      joints: Array.from({ length: n }, (_, i) => first + i),
      inverseBindMatrices: glb.accessor(inverse, 16, undefined, false, 'MAT4'),
      skeleton: first,
    }) - 1
    const { buffer, start, header } = await pack(name)
    const material = glb.material({
      name,
      doubleSided: true,
      pbrMetallicRoughness: { baseColorTexture: glb.picture(name + '.png'), metallicFactor: 0, roughnessFactor: 0.82 },
      normalTexture: glb.picture(name + '_n.png'),
    })
    const crafts = kind ? ['farm', 'bakery', 'market', ''] : ['farm', 'smithy', 'market', '']
    const roots: number[] = [first]
    const shapes: { name: string }[] = []
    for (const [o, craft] of crafts.entries()) {
      const wear = attire(3 + o * 7, !!kind, craft, 0)
      const label = name + o
      header.lods.forEach((lod: any, l: number) => {
        const g = body(buffer, start, lod)
        const p = clothe(g, wear, inner, narrow, heads, base, material)
        shapes.push({ name: label + '_' + l })
        roots.push(glb.node({ name: label + '_' + l, mesh: glb.mesh(label + '_' + l, [p]), skin }, false))
      })
      scene.leute.sorten.push(label)
    }
    glb.node({ name, children: roots })
    // Clips at 30 pictures a second that close into themselves.
    for (const [clip, take] of Object.entries(clips)) {
      if (!take) {
        report.push(name + ' ohne ' + clip)
        continue
      }
      const f = take.f,
        from = f[0].at,
        long = f.at(-1)!.at - from
      const local = (i: number) => {
        let j = 0
        while (j < f.length - 2 && f[j + 1].at - from <= i) j++
        const a = f[j],
          b = f[j + 1],
          t = Math.min(1, Math.max(0, (i + from - a.at) / (b.at - a.at)))
        const pos: T.Vector3[] = [],
          rot: T.Quaternion[] = []
        for (let k = 0; k < n; k++) {
          pos.push(new T.Vector3().fromArray(a.pos, k * 3).lerp(new T.Vector3().fromArray(b.pos, k * 3), t))
          rot.push(new T.Quaternion().fromArray(a.rot, k * 4).slerp(new T.Quaternion().fromArray(b.rot, k * 4), t))
        }
        return {
          at: pos.map((v, k) => (rig.parent[k] < 0 ? v.clone() : v.clone().sub(pos[rig.parent[k]]).applyQuaternion(rot[rig.parent[k]].clone().invert()))),
          turn: rot.map((q, k) => (rig.parent[k] < 0 ? q.clone() : rot[rig.parent[k]].clone().invert().multiply(q)).normalize()),
          pos,
        }
      }
      const frames = Array.from({ length: long }, (_, i) => local(i))
      const gap = (a: number, b: number) => frames[a].pos.reduce((s, v, k) => s + v.distanceToSquared(frames[b].pos[k]), 0)
      const [lo, hi] = clip === 'gehen' ? [12, 60] : clip === 'arbeiten' ? [25, 150] : [90, 300]
      let good = Infinity,
        s0 = 0,
        len = lo
      for (let q = lo; q <= Math.min(hi, long - 3); q++)
        for (let s = 0; s + q + 1 < long; s += 2) {
          const g = gap(s, s + q) + gap(s + 1, s + q + 1)
          if (g < good * (q > len ? 0.8 : 1)) [good, s0, len] = [g, s, q]
        }
      const times = new Float32Array(len + 1).map((_, i) => i / 30)
      const P = Array.from({ length: n }, () => new Float32Array((len + 1) * 3)),
        Q = Array.from({ length: n }, () => new Float32Array((len + 1) * 4))
      const blend = Math.min(6, len >> 2)
      for (let i = 0; i <= len; i++) {
        const a = frames[s0 + i],
          t = Math.max(0, (i - (len - blend)) / blend),
          b = t > 0 && s0 + i - len >= 0 ? frames[s0 + i - len] : i === len ? frames[s0] : undefined
        for (let k = 0; k < n; k++) {
          const v = a.at[k].clone(),
            q = a.turn[k].clone()
          if (b) {
            v.lerp(b.at[k], i === len ? 1 : t)
            q.slerp(b.turn[k], i === len ? 1 : t)
          }
          if (i && q.dot(new T.Quaternion().fromArray(Q[k], (i - 1) * 4)) < 0) q.set(-q.x, -q.y, -q.z, -q.w)
          v.toArray(P[k], i * 3)
          q.toArray(Q[k], i * 4)
        }
      }
      const input = glb.accessor(times, 1),
        samplers: any[] = [],
        channels: any[] = []
      for (let k = 0; k < n; k++)
        for (const [path, data, w] of [
          ['translation', P[k], 3],
          ['rotation', Q[k], 4],
        ] as const) {
          channels.push({ sampler: samplers.length, target: { node: first + k, path } })
          samplers.push({ input, output: glb.accessor(data as Float32Array, w), interpolation: 'LINEAR' })
        }
      ;(glb.json.animations ??= []).push({ name: name + '_' + clip, samplers, channels })
      let way = 0
      for (let i = 1; i < f.length; i++) way += Math.hypot(f[i].x - f[i - 1].x, f[i].z - f[i - 1].z)
      const speed = way / (long / 30)
      scene.leute.clips[name + '_' + clip] = { dauer: len / 30, tempo: +speed.toFixed(4) }
      report.push(`${name} ${clip} aus ${take.k}: ${len} Bilder, Lücke ${Math.sqrt(good / n).toFixed(4)}, ${speed.toFixed(3)} m/s, Regung ${stir(f).toFixed(3)}, Takt ${(1 / fine(f)).toFixed(1)}`)
    }
  }
  await save('leute.glb', glb.blob())
  return { report }
}
function body(buffer: ArrayBuffer, start: number, lod: any) {
  const n = lod.vertices
  let o = start + lod.offset
  const [sp, sn, suv, sj, sw, ss, spart] = lod.sizes
  const q = new Int16Array(buffer, o, n * 3)
  const pos = new Float32Array(n * 3)
  for (let i = 0; i < n * 3; i++) pos[i] = lod.min[i % 3] + ((q[i] + 32768) / 65535) * (lod.max[i % 3] - lod.min[i % 3])
  o += sp
  const nor = new Int8Array(buffer, o, n * 4)
  o += sn
  const uv = new Uint16Array(buffer, o, n * 2)
  o += suv
  const joint = new Uint8Array(buffer, o, n * 4)
  o += sj
  const weight = new Uint8Array(buffer, o, n * 4)
  o += sw
  const slot = new Uint8Array(buffer, o, n)
  o += ss
  const part = new Uint8Array(buffer, o, n)
  o += spart
  const morphs: Record<string, { d: Int8Array; k: number }> = {}
  lod.morphs.forEach((m: string, i: number) => {
    morphs[m] = { d: new Int8Array(buffer, o, n * 4), k: lod.morph_scale[i] / 127 }
    o += lod.sizes[7 + i]
  })
  const cover = lod.cover ? new Uint8Array(buffer, o, n * 4) : undefined
  if (lod.cover) o += lod.sizes[7 + lod.morphs.length]
  const index = lod.index32 ? new Uint32Array(buffer, o, lod.indices) : new Uint16Array(buffer, o, lod.indices)
  return { n, pos, nor, uv, joint, weight, slot, part, morphs, cover, index }
}
function clothe(g: ReturnType<typeof body>, wear: Attire, rig: any, narrow: number, heads: T.Vector3[], base: T.Vector3, material: number): Primitive {
  const list: number[] = []
  for (let i = 0; i < g.index.length; i += 3)
    if ((wear.mask >> g.part[g.index[i]]) & 1) list.push(g.index[i], g.index[i + 1], g.index[i + 2])
  const c = compact(list),
    m = c.used.length
  const P = new Float32Array(m * 3),
    N = new Float32Array(m * 3),
    U = new Float32Array(m * 2),
    J = new Uint8Array(m * 4),
    W = new Float32Array(m * 4),
    C = new Uint16Array(m * 4)
  const HOSE = PARTS.indexOf('thighs'),
    HAIR = PARTS.indexOf('hair')
  for (let i = 0; i < m; i++) {
    const v = c.used[i]
    const nn = [0, 1, 2].map(k => g.nor[v * 4 + k] / 127),
      l = Math.hypot(...nn) || 1
    const p = [0, 1, 2].map(k => {
      let x = g.pos[v * 3 + k]
      ;['shape1', 'shape2', 'shape3', 'shape4'].forEach((s, j) => {
        const t = g.morphs[s]
        if (t) x += t.d[v * 4 + k] * t.k * wear.face[j]
      })
      return x
    })
    const over = g.cover ? g.cover[v * 4] | (g.cover[v * 4 + 1] << 8) | (g.cover[v * 4 + 2] << 16) : 0
    if (over & wear.mask) {
      const a = g.part[v]
      const depth = a === 0 ? 2.5 : a === 1 ? (p[1] < HIP ? 4 : 1.6) : a === HOSE || a === HAIR ? 1 : 0.6
      for (let k = 0; k < 3; k++) p[k] -= (nn[k] / l) * INSET * depth
    }
    let sum = 0
    for (let k = 0; k < 4; k++) sum += g.weight[v * 4 + k]
    const q = [0, 0, 0]
    for (let k = 0; k < 4; k++) {
      const b = g.joint[v * 4 + k],
        w = g.weight[v * 4 + k] / sum
      J[i * 4 + k] = w ? b : 0
      W[i * 4 + k] = w
      if (!w) continue
      const r = rig.rest[b] as T.Vector3,
        u = rig.upper[b]
      const wide = u === 1 ? narrow : u === 2 ? 0.5 + 0.5 * narrow : 1
      q[0] += w * ((p[0] - r.x) * wide + heads[b].x - base.x)
      q[1] += w * (p[1] - r.y + heads[b].y - base.y)
      q[2] += w * (p[2] - r.z + heads[b].z - base.z)
    }
    P.set(q, i * 3)
    N.set(nn.map(x => x / l), i * 3)
    U[i * 2] = g.uv[v * 2] / 65535
    U[i * 2 + 1] = 1 - g.uv[v * 2 + 1] / 65535
    const dye = wear.dyes[g.slot[v]] ?? [1, 1, 1]
    for (let k = 0; k < 3; k++) {
      brightest = Math.max(brightest, dye[k])
      C[i * 4 + k] = 65535 * Math.min(1, dye[k])
    }
    C[i * 4 + 3] = 65535
  }
  return {
    attributes: { POSITION: P, NORMAL: N, TANGENT: tangents(P, N, U, c.index), TEXCOORD_0: U, COLOR_0: C, JOINTS_0: J, WEIGHTS_0: W },
    index: c.index,
    material,
  }
}
/** Ways for the crowd: walks over the roads of the village and places to stand. */
function crowd(scene: any) {
  const L = world.landscape
  const key = (p: number[]) => p.map(x => x.toFixed(2)).join()
  const graph = new Map<string, { p: number[]; to: string[] }>()
  for (const r of L.roads) {
    if ([r.a, r.b].some((p: number[]) => Math.hypot(p[0] - centre[0], p[1] - centre[1]) > 30)) continue
    for (const [a, b] of [
      [r.a, r.b],
      [r.b, r.a],
    ]) {
      if (!graph.has(key(a))) graph.set(key(a), { p: a, to: [] })
      graph.get(key(a))!.to.push(key(b))
    }
  }
  let seed = 7
  const random = () => ((seed = (seed * 16807) % 2147483647) - 1) / 2147483646
  const keys = [...graph.keys()].filter(k => graph.get(k)!.to.length)
  scene.wege = []
  while (scene.wege.length < 110) {
    let at = keys[Math.floor(random() * keys.length)],
      from = ''
    const line = [graph.get(at)!.p]
    let long = 0
    for (let i = 0; i < 40 && long < 24; i++) {
      const next = graph.get(at)!.to.filter(k => k !== from && graph.has(k))
      if (!next.length) break
      const to = next[Math.floor(random() * next.length)]
      from = at
      at = to
      const p = graph.get(at)!.p,
        q = line.at(-1)!
      long += Math.hypot(p[0] - q[0], p[1] - q[1])
      line.push(p)
    }
    if (long < 6) continue
    // Keep to one side, there and back, a round without a turn on the spot.
    const side = 0.12 + random() * 0.22
    const lane = (pts: number[][]) =>
      pts.map((p, i) => {
        const a = pts[Math.max(0, i - 1)],
          b = pts[Math.min(pts.length - 1, i + 1)]
        const dx = b[0] - a[0],
          dz = b[1] - a[1],
          l = Math.hypot(dx, dz) || 1
        return [p[0] - (dz / l) * side, p[1] + (dx / l) * side]
      })
    const ring = [...lane(line), ...lane([...line].reverse())]
    const out: number[][] = []
    ring.forEach((a, i) => {
      const b = ring[(i + 1) % ring.length],
        n = Math.max(1, Math.round(Math.hypot(b[0] - a[0], b[1] - a[1]) / 0.4))
      for (let k = 0; k < n; k++) {
        const x = a[0] + ((b[0] - a[0]) * k) / n,
          z = a[1] + ((b[1] - a[1]) * k) / n
        out.push([+x.toFixed(3), +L.y(x, z).toFixed(3), +z.toFixed(3)])
      }
    })
    scene.wege.push(out)
  }
  scene.steher = []
  const inside = (x: number, z: number) =>
    scene.haeuser?.some((h: any) => {
      const r = Math.max(Math.abs(h.min[0]), Math.abs(h.max[0]), Math.abs(h.min[2]), Math.abs(h.max[2]))
      return Math.hypot(x - h.ort[0], z - h.ort[2]) < r * 0.8
    })
  while (scene.steher.length < 50) {
    const g = graph.get(keys[Math.floor(random() * keys.length)])!
    const a = random() * Math.PI * 2,
      x = g.p[0] + Math.sin(a) * (0.5 + random() * 0.4),
      z = g.p[1] + Math.cos(a) * (0.5 + random() * 0.4)
    if (inside(x, z)) continue
    scene.steher.push([+x.toFixed(3), +L.y(x, z).toFixed(3), +z.toFixed(3), +(random() * 6.283).toFixed(3), scene.steher.length % 2])
  }
  return { wege: scene.wege.length, knoten: keys.length }
}
export { people, houses, ground, plants, plantPictures, save, savePixels, pixels }
export const loudest = () => brightest
void attire
void PARTS
void MeshoptSimplifier
void toLinear
export type { Attire }
export async function run(steps: string[]) {
  const scene: any = {},
    on = (s: string) => !steps.length || steps.includes(s),
    out: any = {}
  if (on('haus')) out.haus = await houses(scene)
  if (on('land')) out.land = await ground(scene)
  if (on('bilder')) await plantPictures()
  if (on('pflanzen')) out.pflanzen = await plants(scene)
  if (on('leute')) out.leute = (await people(scene)).report
  if (on('leute')) out.menge = crowd(scene)
  if (!steps.length) await save('szene.json', JSON.stringify(scene))
  out.hellstes = brightest
  out.gewendet = turned
  return out
}
