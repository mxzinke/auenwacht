import * as T from 'three'
import { actorLayer, mirrorLayer, sunLayer } from './visibility'
import { Batch, Sheet, boneFetch, dither, glow, packTexture } from './skinned'
import { BeastRig, Pose, BONES, type BeastShape } from './beastRig'

/** Skinned beasts from the workshop in scripts/beasts: one mesh per kind
 * deformed by bones, three levels of detail over the same vertices, coat
 * colours per beast from a mask in the atlas. Drawn like the people. */

const ROW = 100,
  DYE = BONES.length * 3
const GROUPS = ['hof', 'wild', 'klein']

interface Header {
  beasts: (BeastShape & {
    name: string
    vertices: number
    min: number[]
    max: number[]
    offset: number
    sizes: number[]
    lods: { count: number; size: number }[]
    height: number
  })[]
}

/** Coat of each kind of the fauna: model, the colour over the painted coat,
 * where the mask turns white (above 1: never), the patch colour and the
 * brightness of the painted coat it is measured against; the colour of the
 * young ones' stripes or spots, and whether horns or antlers show. */
export interface Coat {
  model: string
  tint: [number, number, number]
  white: number
  patch: [number, number, number]
  lum: number
  marks?: [number, number, number]
  horns?: boolean
  /** drawn this much larger than the model */
  size?: number
  /** ears drawn this much larger */
  ears?: number
  /** colourings to pick from by the beast's seed */
  breeds?: { tint: [number, number, number]; white: number }[]
}
export const coats: Record<string, Coat> = {
  cow: { model: 'cow', tint: [1, 1, 1], white: 0.52, patch: [0.86, 0.82, 0.74], lum: 0.1 },
  heifer: { model: 'cow', tint: [0.78, 0.98, 1.25], white: 1.2, patch: [0.86, 0.82, 0.74], lum: 0.1 },
  sheep: { model: 'sheep', tint: [1.45, 1.36, 1.18], white: 2, patch: [1, 1, 1], lum: 1 },
  blackSheep: { model: 'sheep', tint: [0.3, 0.25, 0.22], white: 2, patch: [1, 1, 1], lum: 1 },
  goat: { model: 'goat', tint: [1, 1, 1], white: 2, patch: [1, 1, 1], lum: 1, marks: [0.9, 0.86, 0.78] },
  pig: { model: 'pig', tint: [1, 1, 1], white: 0.55, patch: [0.12, 0.1, 0.09], lum: 0.48, horns: false },
  dog: {
    model: 'dog',
    tint: [1, 1, 1],
    white: 0.7,
    patch: [0.86, 0.82, 0.75],
    lum: 0.46,
    size: 0.84,
    breeds: [
      { tint: [1, 1, 1], white: 0.75 },
      { tint: [0.24, 0.21, 0.2], white: 0.62 },
      { tint: [1.18, 0.8, 0.58], white: 0.9 },
      { tint: [0.78, 0.8, 0.82], white: 1.2 },
      { tint: [0.55, 0.42, 0.33], white: 0.5 },
    ],
  },
  cat: {
    model: 'cat',
    tint: [1, 1, 1],
    white: 2,
    patch: [1, 1, 1],
    lum: 1,
    breeds: [
      { tint: [1, 1, 1], white: 2 },
      { tint: [1.38, 0.92, 0.55], white: 2 },
      { tint: [0.42, 0.4, 0.4], white: 2 },
    ],
  },
  stag: { model: 'deer', tint: [1, 1, 1], white: 2, patch: [1, 1, 1], lum: 1 },
  doe: {
    model: 'deer',
    tint: [1.04, 1, 0.96],
    white: 2,
    patch: [1, 1, 1],
    lum: 1,
    horns: false,
    size: 0.88,
    ears: 1.2,
    marks: [0.92, 0.88, 0.8],
  },
  hare: { model: 'hare', tint: [1, 1, 1], white: 2, patch: [1, 1, 1], lum: 1 },
  fox: { model: 'fox', tint: [1, 1, 1], white: 2, patch: [1, 1, 1], lum: 1 },
  boar: { model: 'boar', tint: [1, 1, 1], white: 2, patch: [1, 1, 1], lum: 1, marks: [0.74, 0.62, 0.44] },
  wolf: { model: 'wolf', tint: [1, 1, 1], white: 2, patch: [1, 1, 1], lum: 1 },
}

interface Kind {
  rig: BeastRig
  near: number
  eye: Batch[]
  sun: Batch[]
  mirror: Batch
}

const skinning = /* glsl */ `
uniform highp sampler2D uBones;
attribute vec4 aJoint;
attribute vec4 aWeight;
attribute float aTag;
attribute float aRow;
attribute float aFade;
varying float vFade;
varying float vCard;
varying vec4 vTint;
varying vec4 vPatch;
varying vec4 vMark;
${boneFetch('beast')}`

const place = /* glsl */ `
  #include <begin_vertex>
  int beastRow = int(aRow + .5);
  vTint = texelFetch(uBones, ivec2(${DYE}, beastRow), 0);
  vPatch = texelFetch(uBones, ivec2(${DYE + 1}, beastRow), 0);
  vMark = texelFetch(uBones, ivec2(${DYE + 2}, beastRow), 0);
  // no horns or antlers on this one, nor the stag's mane: fold them away
  if ((aTag > 1.5 && aTag < 2.5 || aTag > 7.5) && vMark.a < 0.) transformed = vec3(0.);
  transformed = (skinM * vec4(transformed, 1.)).xyz;
  vCard = aTag > 4.5 && aTag < 5.5 || aTag > 7.5 ? 1. : 0.;
  vFade = aFade;
`

function dress(
  material: T.MeshLambertMaterial,
  bones: { value: T.Texture | null },
  lamplight: { value: number },
  candles: { value: T.Vector4[] }
) {
  material.onBeforeCompile = shader => {
    shader.uniforms.uBones = bones
    shader.uniforms.uLamplight = lamplight
    shader.uniforms.uCandles = candles
    shader.vertexShader = (skinning + shader.vertexShader)
      .replace(
        '#include <beginnormal_vertex>',
        '#include <beginnormal_vertex>\n mat4 skinM = beastSkin();\n objectNormal = normalize(mat3(skinM) * objectNormal);'
      )
      .replace('#include <begin_vertex>', place)
    shader.fragmentShader =
      'varying float vFade; varying float vCard; varying vec4 vTint; varying vec4 vPatch; varying vec4 vMark; uniform float uLamplight; uniform vec4 uCandles[8];\n' +
      shader.fragmentShader
        .replace('#include <clipping_planes_fragment>', '#include <clipping_planes_fragment>\n' + dither)
        .replace(
          '#include <map_fragment>',
          `#include <map_fragment>
          float coat = texture2D(normalMap, vNormalMapUv).b;
          // above the tufts the alpha holds the young ones' markings
          float marks = clamp((1. - diffuseColor.a) * 2.2, 0., 1.) * abs(vMark.a);
          if (vCard > .5) {
            if (diffuseColor.a < .5) discard;
            coat = 0.;
            marks = 0.;
          }
          // white where the mask rises above this beast's threshold
          float white = smoothstep(vTint.a - .07, vTint.a + .07, coat);
          float shade = dot(diffuseColor.rgb, vec3(.3, .59, .11)) / vPatch.a;
          diffuseColor.rgb = mix(diffuseColor.rgb * vTint.rgb, vPatch.rgb * min(shade, 1.6), white);
          diffuseColor.rgb = mix(diffuseColor.rgb, vMark.rgb * (.75 + .5 * min(shade, 1.)), marks);
          diffuseColor.a = 1.;
          if (!gl_FrontFacing && vCard < .5) diffuseColor.rgb *= .8;`
        )
        .replace(
          '#include <normal_fragment_maps>',
          `vec2 nxy = texture2D(normalMap, vNormalMapUv).xy * 2. - 1.;
          normal = normalize(tbn * vec3(nxy * normalScale, sqrt(max(0., 1. - dot(nxy, nxy)))));
          // a hair card is lit like the hide at its root from either side
          if (vCard > .5) normal *= faceDirection;`
        )
        .replace('#include <envmap_fragment>', `#include <envmap_fragment>\n${glow}`)
        .replace('#include <dithering_fragment>', '#include <dithering_fragment>\n gl_FragColor.a = .86;')
  }
  material.customProgramCacheKey = () => 'beast'
}

function depthOf(bones: { value: T.Texture | null }) {
  const m = new T.MeshDepthMaterial({ depthPacking: T.RGBADepthPacking })
  m.onBeforeCompile = shader => {
    shader.uniforms.uBones = bones
    shader.vertexShader = (skinning + shader.vertexShader).replace(
      '#include <begin_vertex>',
      'mat4 skinM = beastSkin();\n' + place
    )
  }
  m.customProgramCacheKey = () => 'beast-depth'
  return m
}

function geometries(buffer: ArrayBuffer, start: number, b: Header['beasts'][number]) {
  let o = start + b.offset
  const n = b.vertices
  const [sp, sn, su, sj, sw] = b.sizes
  const q = new Int16Array(buffer, o, n * 4)
  const pos = new Float32Array(n * 3)
  for (let i = 0; i < n; i++)
    for (let a = 0; a < 3; a++) pos[i * 3 + a] = b.min[a] + ((q[i * 4 + a] + 32768) / 65535) * (b.max[a] - b.min[a])
  o += sp
  const n4 = new Int8Array(buffer, o, n * 4)
  const nrm = new Int8Array(n * 3),
    tag = new Uint8Array(n)
  for (let i = 0; i < n; i++) {
    nrm[i * 3] = n4[i * 4]
    nrm[i * 3 + 1] = n4[i * 4 + 1]
    nrm[i * 3 + 2] = n4[i * 4 + 2]
    tag[i] = n4[i * 4 + 3]
  }
  o += sn
  const uv = new Uint16Array(buffer, o, n * 2)
  o += su
  const joint = new Uint8Array(buffer, o, n * 4)
  o += sj
  const weight = new Uint8Array(buffer, o, n * 4)
  o += sw
  const attributes = {
    position: new T.BufferAttribute(pos, 3),
    normal: new T.BufferAttribute(nrm, 3, true),
    uv: new T.BufferAttribute(uv, 2, true),
    aJoint: new T.BufferAttribute(joint, 4),
    aWeight: new T.BufferAttribute(weight, 4, true),
    aTag: new T.BufferAttribute(tag, 1),
  }
  return b.lods.map(l => {
    const g = new T.BufferGeometry()
    for (const [k, a] of Object.entries(attributes)) g.setAttribute(k, a)
    g.setIndex(new T.BufferAttribute(new Uint16Array(buffer, o, l.count), 1))
    o += l.size
    return g
  })
}

export class Beasts {
  ready = false
  enabled = true
  readonly group = new T.Group()
  readonly pose = new Pose()
  private readonly kinds = new Map<string, Kind>()
  private readonly sheet = new Sheet(ROW)
  private readonly bones = this.sheet.bones
  private disposed = false
  prepare?: () => Promise<void>
  private readonly sphere = new T.Sphere()
  private lamplight = { value: 0 }
  private candles = { value: Array.from({ length: 8 }, () => new T.Vector4()) }
  /** For pictures and tests: forced onto every pose. */
  override?: Partial<Pose>
  view?: T.Frustum
  sunlight?: T.Frustum
  mirror?: T.Frustum
  private time = 0
  /** cached far poses by beast: refreshed a few times a second */
  private readonly poses = new WeakMap<
    object,
    { phase: number; yaw: number; x: number; y: number; z: number; m: Float32Array }
  >()
  constructor(parent: T.Object3D) {
    parent.add(this.group)
  }
  lights(lamplight: { value: number }, candles: T.Vector4[]) {
    this.lamplight = lamplight
    this.candles.value = candles
  }
  get used() {
    return this.sheet.used
  }
  private loading?: Promise<void>
  load(base = new URL('./', document.baseURI)) {
    if (this.disposed) return Promise.resolve()
    return (this.loading ??= this.fetch(base))
  }
  private async fetch(base: URL) {
    for (const name of GROUPS) {
      const [buffer, map, normalMap] = await Promise.all([
        fetch(new URL('beasts/' + name + '.bin.gz', base)).then(async r => {
          if (!r.ok) throw new Error(name + ': ' + r.status)
          const raw = await r.arrayBuffer(),
            magic = new Uint8Array(raw, 0, 2)
          // unpack unless the server already did (Content-Encoding)
          if (magic[0] !== 0x1f || magic[1] !== 0x8b) return raw
          return new Response(new Blob([raw]).stream().pipeThrough(new DecompressionStream('gzip'))).arrayBuffer()
        }),
        packTexture(new URL('beasts/' + name + '.webp', base).href, true),
        packTexture(new URL('beasts/' + name + '_n.webp', base).href, false),
      ])
      if (this.disposed) {
        map.dispose()
        normalMap.dispose()
        return
      }
      const length = new DataView(buffer).getUint32(4, true)
      const header = JSON.parse(new TextDecoder().decode(new Uint8Array(buffer, 8, length))) as Header
      const material = new T.MeshLambertMaterial({ map, normalMap, side: T.DoubleSide })
      dress(material, this.bones, this.lamplight, this.candles)
      const depth = depthOf(this.bones)
      for (const b of header.beasts) {
        const geos = geometries(buffer, 8 + length, b)
        this.kinds.set(b.name, {
          rig: new BeastRig(b),
          near: 6 + 7 * Math.sqrt(b.height / 0.75),
          eye: geos.map(g => new Batch(this.group, g, material, depth, actorLayer)),
          sun: [geos[1], geos[2]].map(g => new Batch(this.group, g, material, depth, sunLayer)),
          mirror: new Batch(this.group, geos[2], material, depth, mirrorLayer),
        })
      }
    }
    await this.prepare?.()
    this.ready = !this.disposed
  }
  get active() {
    return this.ready && this.enabled
  }
  /** Is there a skinned model for this kind of the fauna? */
  has(kind: string) {
    const c = coats[kind]
    return !!c && this.kinds.has(c.model)
  }
  private open = false
  /** Start a frame at this time unless one is open already (a draught ox
   * may be drawn before the herds). */
  begin(time: number) {
    if (this.open) return
    this.open = true
    this.time = time
    this.sheet.used = 0
  }
  /** Pose and queue the beast described by this.pose; `who` keys its far
   * pose cache. */
  commit(kind: string, eye: T.Vector3, who?: object) {
    const s = this.pose,
      coat = coats[kind],
      k = coat && this.kinds.get(coat.model)
    if (!k) return
    s.scale *= coat.size ?? 1
    s.ears = coat.ears ?? 1
    const h = k.rig.hip * s.scale
    this.sphere.center.set(s.x, s.y + h, s.z)
    this.sphere.radius = 2.2 * h
    const seen = !this.view || this.view.intersectsSphere(this.sphere)
    const shade = !!this.sunlight?.intersectsSphere(this.sphere)
    const mirrored = (eye.x - s.x) ** 2 + (eye.z - s.z) ** 2 < 900 && !!this.mirror?.intersectsSphere(this.sphere)
    if (!seen && !shade && !mirrored) return
    const row = this.sheet.row()
    const o = row * ROW * 4
    const d = Math.hypot(eye.x - s.x, eye.y - s.y - h, eye.z - s.z)
    if (this.override) Object.assign(s, this.override)
    if (!this.reuse(who, d, o, k)) {
      k.rig.pose(s)
      k.rig.write(s, this.sheet.data, o)
      this.keep(who, d, o, k)
    }
    const data = this.sheet.data,
      t = o + DYE * 4,
      breed = coat.breeds?.[Math.floor(Math.abs(s.seed) * 7.13) % coat.breeds.length],
      tint = breed?.tint ?? coat.tint
    data[t] = tint[0]
    data[t + 1] = tint[1]
    data[t + 2] = tint[2]
    data[t + 3] = (breed?.white ?? coat.white) + ((Math.abs(s.seed) * 0.37) % 0.2) - 0.1
    data[t + 4] = coat.patch[0]
    data[t + 5] = coat.patch[1]
    data[t + 6] = coat.patch[2]
    data[t + 7] = coat.lum
    // marking colour; alpha: their strength, negative when horns are hidden
    const young = s.young,
      m = coat.marks
    data[t + 8] = m ? m[0] : 1
    data[t + 9] = m ? m[1] : 1
    data[t + 10] = m ? m[2] : 1
    const show = m ? young : 0
    data[t + 11] = coat.horns === false || young > 0.3 ? -Math.max(show, 1e-3) : show
    if (seen) {
      const near = k.near * s.scale,
        bands: [number, number][] = [
          [near, near * 0.12],
          [near * 2.4, near * 0.25],
        ]
      let lod = 0
      while (lod < 2 && d > bands[lod][0] + bands[lod][1]) lod++
      const band = lod < 2 ? bands[lod] : undefined
      const f = band ? (d - (band[0] - band[1])) / (2 * band[1]) : 0
      if (band && f > 0) {
        const a = Math.max(0, Math.min(1, 1 - f))
        k.eye[lod].push(row, a)
        k.eye[lod + 1].push(row, -a)
      } else k.eye[lod].push(row, 1)
    }
    if (shade) k.sun[d < k.near * s.scale ? 0 : 1].push(row, 1)
    if (mirrored) k.mirror.push(row, 1)
  }
  /** Far away, poses change only 15 times a second; in between the cached
   * bones move along with the beast. */
  private reuse(who: object | undefined, d: number, o: number, k: Kind) {
    if (!who || d < 30) return false
    const old = this.poses.get(who),
      s = this.pose
    const phase = Math.floor(this.time * (d < 48 ? 20 : 12) + (s.seed % 1))
    if (!old || old.phase !== phase || old.yaw !== s.yaw || old.m.length !== k.rig.count * 12) return false
    const data = this.sheet.data
    data.set(old.m, o)
    const dx = s.x - old.x,
      dy = s.y - old.y,
      dz = s.z - old.z
    if (dx || dy || dz)
      for (let i = 0, p = o; i < k.rig.count; i++, p += 12) {
        data[p + 3] += dx
        data[p + 7] += dy
        data[p + 11] += dz
      }
    return true
  }
  private keep(who: object | undefined, d: number, o: number, k: Kind) {
    if (!who || d < 30) return
    const s = this.pose
    const phase = Math.floor(this.time * (d < 48 ? 20 : 12) + (s.seed % 1))
    let old = this.poses.get(who)
    if (!old || old.m.length !== k.rig.count * 12)
      this.poses.set(
        who,
        (old = { phase, yaw: s.yaw, x: s.x, y: s.y, z: s.z, m: new Float32Array(k.rig.count * 12) })
      )
    old.phase = phase
    old.yaw = s.yaw
    old.x = s.x
    old.y = s.y
    old.z = s.z
    old.m.set(this.sheet.data.subarray(o, o + k.rig.count * 12))
  }
  finish() {
    this.open = false
    for (const k of this.kinds.values()) {
      for (const b of k.eye) b.finish()
      for (const b of k.sun) b.finish()
      k.mirror.finish()
    }
    this.sheet.finish()
  }
  dispose() {
    this.disposed = true
    this.prepare = undefined
    this.sheet.clear()
    const seen = new Set<T.Material>()
    for (const k of this.kinds.values()) {
      const mesh = k.eye[0].mesh
      const m = mesh.material as T.MeshLambertMaterial
      if (seen.has(m)) continue
      seen.add(m)
      m.map?.dispose()
      m.normalMap?.dispose()
      m.dispose()
      mesh.customDepthMaterial?.dispose()
    }
  }
}
