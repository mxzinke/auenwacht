import * as T from 'three'
import { actorLayer, mirrorLayer, sunLayer } from './visibility'
import { Rig, Stance, type Bone } from './humanPose'
import { liveries } from './figures'

/** Skinned townspeople from the workshop in scripts/people. One draw per
 * kind and level of detail. Every person's bones and dyes live in one row
 * of a float texture; the vertex shader skins from there. */

const ROW = 128,
  PALETTE = 96
// near -> mid and mid -> far, with a band in which both are dithered
const SWITCH = [
  [8.5, 1.2],
  [19, 2.5],
]

interface Header {
  name: string
  female: boolean
  slots: string[]
  bones: Bone[]
  points: Record<string, [number, number, number]>
  lods: {
    vertices: number
    indices: number
    min: number[]
    max: number[]
    index32: boolean
    offset: number
    sizes: number[]
  }[]
  height: number
}

class Batch {
  readonly mesh: T.Mesh
  rows: T.InstancedBufferAttribute
  fades: T.InstancedBufferAttribute
  count = 0
  constructor(parent: T.Object3D, source: T.BufferGeometry, material: T.Material, depth: T.Material, layer: number) {
    const g = new T.InstancedBufferGeometry()
    g.index = source.index
    for (const [k, a] of Object.entries(source.attributes)) g.setAttribute(k, a)
    this.rows = new T.InstancedBufferAttribute(new Float32Array(64), 1).setUsage(T.DynamicDrawUsage)
    this.fades = new T.InstancedBufferAttribute(new Float32Array(64), 1).setUsage(T.DynamicDrawUsage)
    g.setAttribute('aRow', this.rows)
    g.setAttribute('aFade', this.fades)
    g.instanceCount = 0
    g.boundingSphere = new T.Sphere(new T.Vector3(), 1e5)
    this.mesh = new T.Mesh(g, material)
    this.mesh.customDepthMaterial = depth
    this.mesh.frustumCulled = false
    this.mesh.layers.set(layer)
    this.mesh.castShadow = layer === sunLayer
    this.mesh.receiveShadow = layer !== sunLayer
    this.mesh.visible = false
    parent.add(this.mesh)
  }
  private grow() {
    const g = this.mesh.geometry as T.InstancedBufferGeometry
    for (const key of ['aRow', 'aFade'] as const) {
      const old = g.getAttribute(key) as T.InstancedBufferAttribute
      const a = new T.InstancedBufferAttribute(new Float32Array(old.count * 2), 1).setUsage(T.DynamicDrawUsage)
      ;(a.array as Float32Array).set(old.array as Float32Array)
      g.setAttribute(key, a)
      if (key === 'aRow') this.rows = a
      else this.fades = a
    }
    g.dispose()
  }
  push(row: number, fade: number) {
    if (this.count >= this.rows.count) this.grow()
    ;(this.rows.array as Float32Array)[this.count] = row
    ;(this.fades.array as Float32Array)[this.count] = fade
    this.count++
  }
  finish() {
    const g = this.mesh.geometry as T.InstancedBufferGeometry
    g.instanceCount = this.count
    this.mesh.visible = this.count > 0
    if (!this.count) return
    for (const a of [this.rows, this.fades]) {
      a.clearUpdateRanges()
      a.addUpdateRange(0, this.count)
      a.needsUpdate = true
    }
    this.count = 0
  }
}

interface Kind {
  header: Header
  rig: Rig
  eye: Batch[]
  sun: Batch[]
  mirror: Batch
}

const skinning = /* glsl */ `
uniform highp sampler2D uBones;
attribute vec4 aJoint;
attribute vec4 aWeight;
attribute float aSlot;
attribute float aRow;
attribute float aFade;
varying vec3 vTint;
varying float vFade;
mat4 humanBone(float j) {
  int r = int(aRow + .5), c = int(j + .5) * 3;
  vec4 a = texelFetch(uBones, ivec2(c, r), 0), b = texelFetch(uBones, ivec2(c + 1, r), 0), d = texelFetch(uBones, ivec2(c + 2, r), 0);
  return mat4(a.x, b.x, d.x, 0., a.y, b.y, d.y, 0., a.z, b.z, d.z, 0., a.w, b.w, d.w, 1.);
}
mat4 humanSkin() {
  return aWeight.x * humanBone(aJoint.x) + aWeight.y * humanBone(aJoint.y) + aWeight.z * humanBone(aJoint.z) + aWeight.w * humanBone(aJoint.w);
}
`
const place = /* glsl */ `
  #include <begin_vertex>
  vec4 tint = texelFetch(uBones, ivec2(${PALETTE} + int(aSlot + .5), int(aRow + .5)), 0);
  transformed = (skinM * vec4(transformed, 1.)).xyz;
  if (tint.a < .5) transformed = skinM[3].xyz;
  vTint = tint.rgb;
  vFade = aFade;
`
const dither = /* glsl */ `
  float grain = fract(52.9829189 * fract(dot(gl_FragCoord.xy, vec2(.06711056, .00583715))));
  if (vFade >= 0. ? grain >= vFade : grain < -vFade) discard;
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
        '#include <beginnormal_vertex>\n mat4 skinM = humanSkin();\n objectNormal = normalize(mat3(skinM) * objectNormal);'
      )
      .replace('#include <begin_vertex>', place)
    shader.fragmentShader =
      'varying vec3 vTint; varying float vFade; uniform float uLamplight; uniform vec4 uCandles[8];\n' +
      shader.fragmentShader
        .replace('#include <clipping_planes_fragment>', '#include <clipping_planes_fragment>\n' + dither)
        .replace(
          '#include <map_fragment>',
          `#include <map_fragment>
          diffuseColor.rgb *= vTint;
          if (!gl_FrontFacing) diffuseColor.rgb *= .5;`
        )
        .replace(
          '#include <envmap_fragment>',
          `#include <envmap_fragment>
          if (uLamplight > .016 && dot(vViewPosition, vViewPosition) < 1600.) {
            vec3 here = cameraPosition - (vec4(vViewPosition, 0.) * viewMatrix).xyz;
            vec3 N = normalize((vec4(normal, 0.) * viewMatrix).xyz);
            float warmth = 0.;
            for (int i = 0; i < 8; i++) {
              vec3 toFire = uCandles[i].xyz - here;
              float d2 = dot(toFire, toFire);
              if (d2 < 5.24) {
                float incidence = clamp(dot(N, toFire) * inversesqrt(d2 + .0001) + .09, 0., 1.);
                warmth += uCandles[i].w * incidence * (1. - smoothstep(.64, 5.24, d2)) / (.41 + d2);
              }
            }
            outgoingLight += uLamplight * min(warmth, 2.4) * vec3(.853, .398, .129) * (diffuseColor.rgb + vec3(.022));
          }
          // A soft sky rim keeps the figures readable against the ground.
          float rim = 1. - clamp(dot(normalize(vViewPosition), normal), 0., 1.);
          outgoingLight += diffuseColor.rgb * vec3(.07, .08, .1) * pow(rim, 3.) * (1. - uLamplight * .7);`
        )
  }
  material.customProgramCacheKey = () => 'human'
}

function depthOf(map: T.Texture, bones: { value: T.Texture | null }) {
  const m = new T.MeshDepthMaterial({ depthPacking: T.RGBADepthPacking, map, alphaTest: 0.5 })
  m.onBeforeCompile = shader => {
    shader.uniforms.uBones = bones
    shader.vertexShader = (skinning + shader.vertexShader).replace(
      '#include <begin_vertex>',
      'mat4 skinM = humanSkin();\n' + place
    )
  }
  m.customProgramCacheKey = () => 'human-depth'
  return m
}

function geometryOf(buffer: ArrayBuffer, start: number, lod: Header['lods'][number]) {
  let o = start + lod.offset
  const [sp, sn, suv, sj, sw, ss, si] = lod.sizes
  const n = lod.vertices
  const q = new Int16Array(buffer, o, n * 3)
  o += sp
  const pos = new Float32Array(n * 3)
  for (let i = 0; i < n * 3; i++) {
    const a = i % 3
    pos[i] = lod.min[a] + ((q[i] + 32768) / 65535) * (lod.max[a] - lod.min[a])
  }
  const n4 = new Int8Array(buffer, o, n * 4)
  o += sn
  const nrm = new Int8Array(n * 3)
  for (let i = 0; i < n; i++) {
    nrm[i * 3] = n4[i * 4]
    nrm[i * 3 + 1] = n4[i * 4 + 1]
    nrm[i * 3 + 2] = n4[i * 4 + 2]
  }
  const uv = new Uint16Array(buffer, o, n * 2)
  o += suv
  const joint = new Uint8Array(buffer, o, n * 4)
  o += sj
  const weight = new Uint8Array(buffer, o, n * 4)
  o += sw
  const slot = new Uint8Array(buffer, o, n)
  o += ss
  const index = lod.index32 ? new Uint32Array(buffer, o, lod.indices) : new Uint16Array(buffer, o, lod.indices)
  void si
  const g = new T.BufferGeometry()
  g.setAttribute('position', new T.BufferAttribute(pos, 3))
  g.setAttribute('normal', new T.BufferAttribute(nrm, 3, true))
  g.setAttribute('uv', new T.BufferAttribute(uv, 2, true))
  g.setAttribute('aJoint', new T.BufferAttribute(joint, 4))
  g.setAttribute('aWeight', new T.BufferAttribute(weight, 4, true))
  g.setAttribute('aSlot', new T.BufferAttribute(slot, 1))
  g.setIndex(new T.BufferAttribute(index, 1))
  return g
}

function hash(n: number, k: number) {
  let h = Math.imul(n ^ 0x9e3779b9, 0x85ebca6b) ^ Math.imul(k + 0x632be5ab, 0xc2b2ae35)
  h = Math.imul(h ^ (h >>> 15), 0x2c1b3c6d)
  h = Math.imul(h ^ (h >>> 12), 0x297a2d39)
  return ((h ^ (h >>> 15)) >>> 0) / 4294967296
}
const pick = <X>(list: X[], n: number, k: number) => list[Math.floor(hash(n, k) * list.length)]
const rgb = (c: number): [number, number, number] => [
  ((c >> 16) & 255) / 255,
  ((c >> 8) & 255) / 255,
  (c & 255) / 255,
]
// Plant dyes of the time, as wool takes them: madder, woad, walnut, weld,
// lichen purple, and undyed wool in its own browns and greys.
const linens = [0xf4ecda, 0xe9dcc0, 0xdccfb2, 0xefe4cc]
const hosen = [0x5a4636, 0x6c5a44, 0x4c4a44, 0x6e3c30, 0x4a5240, 0x3c4658, 0x7c6a52]
const leathers = [0xb08868, 0x9c7656, 0xc09a74, 0x8a6a50]
// Hair and complexion as the old figures and the person card have them
// (figures.ts), so a villager keeps their looks when the new figures arrive.
const hairs = [0x5b3220, 0x6a391e, 0x9c5e2e, 0x432719, 0x907861, 0x492c1b, 0x472e26, 0xcd8341, 0x73402b, 0x693819]
const faces = [0xd78d5a, 0xe5a071, 0xca8053, 0xe1a679, 0xc17c52, 0xc68659, 0xaf6943, 0xf2bd87, 0xdaa16c, 0xcf8e5e]
const faceMean = [0, 1, 2].map(k => faces.reduce((a, c) => a + rgb(c)[k], 0) / faces.length)
const irises = [0x5a3c24, 0x40566a, 0x5a6040, 0x3a2a1c]

/** A person's colours: the livery of the old figure, only a little broken
 * as plant dyes on wool are, the same hair and a skin tone relative to it. */
function palette(out: Float32Array, o: number, look: number, hide: number) {
  const i = look % 10
  const base = rgb(liveries[look % liveries.length])
  const grey = (base[0] + base[1] + base[2]) / 3
  const dye = base.map((c, k) => Math.min(1, (c * 0.88 + grey * 0.12) * [1.14, 1.1, 1.04][k]))
  const face = rgb(faces[i]).map((c, k) => Math.max(0.86, Math.min(1.12, c / faceMean[k])))
  const set = (slot: number, c: number[] | number, show = 1) => {
    const v = typeof c === 'number' ? rgb(c) : c
    out[o + slot * 4] = v[0]
    out[o + slot * 4 + 1] = v[1]
    out[o + slot * 4 + 2] = v[2]
    out[o + slot * 4 + 3] = show
  }
  set(0, face)
  set(
    1,
    rgb(look < 100 ? hairs[i] : 0xd9d3c6).map(c => Math.min(1.4, c * 1.55))
  )
  set(
    2,
    rgb(pick(irises, look, 4)).map(c => 0.6 + c)
  )
  set(3, dye)
  set(
    4,
    dye.map(c => c * 0.8)
  )
  set(5, rgb(pick(linens, look, 5)), hide & 1 ? 0 : 1)
  set(6, rgb(pick(leathers, look, 6)))
  set(7, rgb(pick(linens, look, 7)))
  set(
    8,
    rgb(pick(hosen, look, 8)).map(c => c * 1.5)
  )
}

export class Humans {
  ready = false
  /** Switched off on the lowest quality and for comparisons. */
  enabled = true
  readonly group = new T.Group()
  readonly stance = new Stance()
  private kinds: Kind[] = []
  private data = new Float32Array(ROW * 4 * 64)
  private texture = new T.DataTexture(this.data, ROW, 64, T.RGBAFormat, T.FloatType)
  private readonly bones = { value: this.texture as T.Texture | null }
  private used = 0
  private readonly sphere = new T.Sphere()
  private lamplight = { value: 0 }
  private candles = { value: Array.from({ length: 8 }, () => new T.Vector4()) }
  view?: T.Frustum
  sunlight?: T.Frustum
  mirror?: T.Frustum
  readonly names = ['mann', 'frau']
  constructor(parent: T.Object3D) {
    parent.add(this.group)
  }
  lights(lamplight: { value: number }, candles: T.Vector4[]) {
    this.lamplight = lamplight
    this.candles.value = candles
  }
  /** Fetch geometry and paint after the game has started. */
  async load(base = new URL('./', document.baseURI)) {
    const loader = new T.TextureLoader()
    const tex = (path: string, colour: boolean) =>
      new Promise<T.Texture>((ok, fail) =>
        loader.load(
          new URL(path, base).href,
          t => {
            t.colorSpace = colour ? T.SRGBColorSpace : T.NoColorSpace
            t.anisotropy = 4
            ok(t)
          },
          undefined,
          fail
        )
      )
    for (const name of this.names) {
      const [buffer, map, normalMap] = await Promise.all([
        fetch(new URL('people/' + name + '.bin', base)).then(r => {
          if (!r.ok) throw new Error(name + ': ' + r.status)
          return r.arrayBuffer()
        }),
        tex('people/' + name + '.webp', true),
        tex('people/' + name + '_n.webp', false),
      ])
      const length = new DataView(buffer).getUint32(4, true)
      const header = JSON.parse(new TextDecoder().decode(new Uint8Array(buffer, 8, length))) as Header
      const start = 8 + length
      const material = new T.MeshLambertMaterial({ map, normalMap, side: T.DoubleSide, alphaTest: 0.5 })
      material.normalScale.set(1, 1)
      dress(material, this.bones, this.lamplight, this.candles)
      const depth = depthOf(map, this.bones)
      const geos = header.lods.map(l => geometryOf(buffer, start, l))
      this.kinds.push({
        header,
        rig: new Rig(header.bones, header.points),
        eye: geos.map(g => new Batch(this.group, g, material, depth, actorLayer)),
        sun: [geos[1], geos[2]].map(g => new Batch(this.group, g, material, depth, sunLayer)),
        mirror: new Batch(this.group, geos[2], material, depth, mirrorLayer),
      })
    }
    this.ready = true
  }
  get active() {
    return this.ready && this.enabled
  }
  kindOf(female: boolean) {
    return female ? 1 : 0
  }
  begin() {
    this.used = 0
  }
  private row() {
    if (this.used >= this.texture.image.height) {
      const rows = this.texture.image.height * 2
      const data = new Float32Array(ROW * 4 * rows)
      data.set(this.data)
      this.data = data
      this.texture.dispose()
      this.texture = new T.DataTexture(data, ROW, rows, T.RGBAFormat, T.FloatType)
      this.bones.value = this.texture
    }
    return this.used++
  }
  /** Pose and queue the person described by this.stance. */
  commit(eye: T.Vector3) {
    const s = this.stance
    const kind = this.kinds[s.kind]
    if (!kind) return
    this.sphere.center.set(s.x, s.y + 0.45 * s.scale, s.z)
    this.sphere.radius = 0.62 * s.scale
    const seen = !this.view || this.view.intersectsSphere(this.sphere)
    const shade = !!this.sunlight?.intersectsSphere(this.sphere)
    const mirrored = !!this.mirror?.intersectsSphere(this.sphere)
    if (!seen && !shade && !mirrored) return
    const row = this.row()
    kind.rig.pose(s)
    kind.rig.matrices(s, this.data, row * ROW * 4)
    palette(this.data, row * ROW * 4 + PALETTE * 4, s.look, s.look % 3 === 0 ? 1 : 0)
    const d = Math.sqrt((eye.x - s.x) ** 2 + (eye.y - s.y - 0.45) ** 2 + (eye.z - s.z) ** 2)
    if (seen) {
      let lod = 0
      while (lod < 2 && d > SWITCH[lod][0] + SWITCH[lod][1]) lod++
      const band = lod < 2 ? SWITCH[lod] : undefined
      const t = band ? (d - (band[0] - band[1])) / (2 * band[1]) : 0
      if (band && t > 0) {
        const f = Math.max(0, Math.min(1, 1 - t))
        kind.eye[lod].push(row, f)
        kind.eye[lod + 1].push(row, -f)
      } else kind.eye[lod].push(row, 1)
    }
    if (shade) kind.sun[d < 9 ? 0 : 1].push(row, 1)
    if (mirrored) kind.mirror.push(row, 1)
  }
  finish() {
    for (const k of this.kinds) {
      for (const b of k.eye) b.finish()
      for (const b of k.sun) b.finish()
      k.mirror.finish()
    }
    if (this.used) this.texture.needsUpdate = true
  }
  dispose() {
    this.texture.dispose()
  }
}
