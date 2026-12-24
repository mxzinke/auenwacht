import * as T from 'three'
import { MeshoptSimplifier } from 'three/addons/libs/meshopt_simplifier.module.js'
import { actorLayer, mirrorLayer, sunLayer } from './visibility'
import { simplifier } from './distance'
import { Batch, Sheet, boneFetch, dither, glow, packTexture } from './skinned'
import { CUT, CUT_ROOTS, Rig, SEATED_HIP, Stance, moveBones, type Bone } from './humanPose'
import { attire, PARTS, type Attire } from './humanAttire'

/** Skinned townspeople from the workshop in scripts/people, the only people
 * in the valley. One draw per kind and level of detail. Every person's bones
 * and dyes live in one row of a float texture; the vertex shader skins from
 * there. */

const ROW = 108,
  PALETTE = 96,
  // part mask, two face weights and the blink; then two more face weights
  EXTRA = 106,
  EXTRA2 = 107,
  // how far covered layers draw back, in game units (1.2 cm)
  INSET = '.006',
  // below the hips the shirt is never meant to show under a garment: deeper
  HIP_Y = '.47',
  PART_HOSE = PARTS.indexOf('thighs'),
  PART_HAIR = PARTS.indexOf('hair'),
  HAIR = 1,
  // the far level once more, simplified per part at load for crowds
  COARSE = 0.42
// From one level to the next, with a band in which both are dithered: near
// to mid, mid to far, far to coarse. The plainest quality never draws the
// near level and switches sooner.
const SWITCH = [
  [8.5, 1.2],
  [19, 2.5],
  [34, 4],
]
const PLAIN = [
  [0, 0],
  [11, 1.2],
  [22, 3],
]
/** Head length of the man's mesh: attachments are made to this size. */
const HEAD = 0.094

interface Header {
  name: string
  female: boolean
  slots: string[]
  parts: string[]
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
    morphs: string[]
    morph_scale: number[]
    /** a chunk with the parts lying over each vertex */
    cover?: boolean
  }[]
  height: number
}

interface Kind {
  header: Header
  rig: Rig
  /** near, mid, far, coarse */
  eye: Batch[]
  /** mid, far, coarse */
  sun: Batch[]
  mirror: Batch
  /** with relief and candlelight, and the plain one */
  materials: [T.MeshLambertMaterial, T.MeshLambertMaterial]
}

const skinning = /* glsl */ `
uniform highp sampler2D uBones;
attribute vec4 aJoint;
attribute vec4 aWeight;
attribute float aSlot;
attribute float aPart;
attribute vec3 aMorph0;
attribute vec3 aMorph1;
attribute vec3 aMorph2;
attribute vec3 aMorph3;
attribute vec3 aMorph4;
attribute float aCover;
attribute float aRow;
attribute float aFade;
varying vec3 vTint;
varying vec3 vUnder;
varying float vFade;
varying float vProbe;
varying float vStubble;
varying vec4 vStain;
uniform float uProbe;
${boneFetch('human')}`
const place = /* glsl */ `
  #include <begin_vertex>
  int humanRow = int(aRow + .5);
  vec4 tint = texelFetch(uBones, ivec2(${PALETTE} + int(aSlot + .5), humanRow), 0);
  vec4 extra = texelFetch(uBones, ivec2(${EXTRA}, humanRow), 0);
  vec4 extra2 = texelFetch(uBones, ivec2(${EXTRA2}, humanRow), 0);
  // four face shapes and the blink
  transformed += aMorph0 * extra.y + aMorph1 * extra.z + aMorph2 * extra2.x + aMorph3 * extra2.y + aMorph4 * extra.w;
  // skin and shirt under closed clothing draw back a little, so they never
  // show through it (the mask is an exact integer up to 2^24: no rounding)
  bool covered = (int(extra.x) & int(aCover)) != 0;
  // the deeper the layer, the further back: skin, then shirt, hose and hair
  float depth = aPart < .5 ? 2.5 : aPart < 1.5 ? (position.y < ${HIP_Y} ? 4. : 1.6) : abs(aPart - ${PART_HOSE}.) < .5 || abs(aPart - ${PART_HAIR}.) < .5 ? 1. : .6;
  if (covered) transformed -= normal * ${INSET} * depth;
  vProbe = uProbe > .5 && covered && aPart < 1.5 ? (uProbe > 1.5 && aPart > .5 ? 2. : 1.) : 0.;
  transformed = (skinM * vec4(transformed, 1.)).xyz;
  // parts this person does not wear all fold into the same point, the root:
  // a point from the weights would differ per vertex and leave slivers
  if (((int(extra.x) >> int(aPart + .5)) & 1) == 0) transformed = humanBone(0.)[3].xyz;
  vTint = tint.rgb;
  vStubble = int(aSlot + .5) == 0 ? extra2.z : 0.;
  // hair runs out into the skin: the atlas alpha mixes the two dyes
  vUnder = int(aSlot + .5) == ${HAIR} ? texelFetch(uBones, ivec2(${PALETTE}, humanRow), 0).rgb : tint.rgb;
  vFade = aFade;
  // blood soaks into what lies over the trunk and the arms; spatters on the face
  vStain = vec4(position, aPart > .5 && position.y < .78 ? extra2.w : aPart < .5 && position.y > .8 ? extra2.w * .55 : 0.);
`
/** Blood on the clothes: blotches from a fixed noise in the body's own
 * space, so they stay where they soaked in, growing with the wounds. */
const stain = /* glsl */ `
float blotHash(vec3 p) {
  return fract(sin(dot(p, vec3(12.9898, 78.233, 37.719))) * 43758.5453);
}
float blotNoise(vec3 p) {
  vec3 i = floor(p), f = fract(p);
  f = f * f * (3. - 2. * f);
  float a = mix(blotHash(i), blotHash(i + vec3(1., 0., 0.)), f.x);
  float b = mix(blotHash(i + vec3(0., 1., 0.)), blotHash(i + vec3(1., 1., 0.)), f.x);
  float c = mix(blotHash(i + vec3(0., 0., 1.)), blotHash(i + vec3(1., 0., 1.)), f.x);
  float d = mix(blotHash(i + vec3(0., 1., 1.)), blotHash(i + vec3(1., 1., 1.)), f.x);
  return mix(mix(a, b, f.y), mix(c, d, f.y), f.z);
}
vec3 soak(vec3 cloth, vec4 s) {
  float n = blotNoise(s.xyz * 9.) * .62 + blotNoise(s.xyz * 23.) * .38;
  // more on the chest and the front, where blows land
  float place = smoothstep(.3, .62, s.y) * (.75 + .25 * smoothstep(-.05, .1, s.z));
  float wet = smoothstep(1.02 - .62 * s.w * place, 1.08 - .62 * s.w * place, n);
  return mix(cloth, cloth * vec3(.42, .1, .08) + vec3(.07, .005, .004), wet * .92);
}
`
function dress(
  material: T.MeshLambertMaterial,
  bones: { value: T.Texture | null },
  lamplight: { value: number },
  candles: { value: T.Vector4[] },
  probe: { value: number },
  plain: boolean
) {
  material.onBeforeCompile = shader => {
    shader.uniforms.uBones = bones
    shader.uniforms.uLamplight = lamplight
    shader.uniforms.uCandles = candles
    shader.uniforms.uProbe = probe
    shader.vertexShader = (skinning + shader.vertexShader)
      .replace(
        '#include <beginnormal_vertex>',
        '#include <beginnormal_vertex>\n mat4 skinM = humanSkin();\n objectNormal = normalize(mat3(skinM) * objectNormal);'
      )
      .replace('#include <begin_vertex>', place)
    shader.fragmentShader =
      'varying vec3 vTint; varying vec3 vUnder; varying float vFade; varying float vProbe; varying float vStubble; varying vec4 vStain; uniform float uLamplight; uniform vec4 uCandles[8];\n' +
      stain +
      shader.fragmentShader
        .replace('#include <clipping_planes_fragment>', '#include <clipping_planes_fragment>\n' + dither)
        .replace(
          '#include <dithering_fragment>',
          '#include <dithering_fragment>\n gl_FragColor.a = .86;\n if (vProbe > .5) gl_FragColor = vProbe > 1.5 ? vec4(0., 1., 1., 1.) : vec4(1., 0., 1., 1.);'
        )
        .replace(
          '#include <map_fragment>',
          `#include <map_fragment>
          diffuseColor.rgb *= mix(vUnder, vTint, diffuseColor.a);
          // on skin the alpha is the shaved jaw
          diffuseColor.rgb *= mix(vec3(1.), vec3(.62, .56, .52), (1. - diffuseColor.a) * vStubble);
          diffuseColor.a = 1.;
          if (vStain.w > .01) diffuseColor.rgb = soak(diffuseColor.rgb, vStain);
          if (!gl_FrontFacing) diffuseColor.rgb *= .8;`
        )
        .replace(
          '#include <envmap_fragment>',
          // the plainest quality goes without candlelight and the sky rim
          plain ? '#include <envmap_fragment>' : `#include <envmap_fragment>\n${glow}`
        )
  }
  material.customProgramCacheKey = () => (plain ? 'human-plain' : 'human')
}

function depthOf(map: T.Texture, bones: { value: T.Texture | null }) {
  const m = new T.MeshDepthMaterial({ depthPacking: T.RGBADepthPacking })
  void map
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
  const [sp, sn, suv, sj, sw, ss, spart] = lod.sizes
  const msizes = lod.sizes.slice(7, 7 + lod.morphs.length)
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
  const part = new Uint8Array(buffer, o, n)
  o += spart
  const morphs: Float32Array[] = []
  for (const [k, size] of msizes.entries()) {
    const m = new Int8Array(buffer, o, n * 4)
    const f = new Float32Array(n * 3)
    const scale = lod.morph_scale[k] / 127
    for (let i = 0; i < n; i++) {
      f[i * 3] = m[i * 4] * scale
      f[i * 3 + 1] = m[i * 4 + 1] * scale
      f[i * 3 + 2] = m[i * 4 + 2] * scale
    }
    morphs.push(f)
    o += size
  }
  // the parts lying over each vertex, 24 bits
  const cover = new Float32Array(n)
  if (lod.cover) {
    const c = new Uint8Array(buffer, o, n * 4)
    for (let i = 0; i < n; i++) cover[i] = c[i * 4] + c[i * 4 + 1] * 256 + c[i * 4 + 2] * 65536
    o += lod.sizes[7 + lod.morphs.length]
  }
  const index = lod.index32 ? new Uint32Array(buffer, o, lod.indices) : new Uint16Array(buffer, o, lod.indices)
  const g = new T.BufferGeometry()
  g.setAttribute('position', new T.BufferAttribute(pos, 3))
  g.setAttribute('normal', new T.BufferAttribute(nrm, 3, true))
  g.setAttribute('uv', new T.BufferAttribute(uv, 2, true))
  g.setAttribute('aJoint', new T.BufferAttribute(joint, 4))
  g.setAttribute('aWeight', new T.BufferAttribute(weight, 4, true))
  g.setAttribute('aSlot', new T.BufferAttribute(slot, 1))
  g.setAttribute('aPart', new T.BufferAttribute(part, 1))
  // shapes in the order of the shader, the blink last
  g.setAttribute('aCover', new T.BufferAttribute(cover, 1))
  const order = ['shape1', 'shape2', 'shape3', 'shape4', 'blink']
  order.forEach((name, k) => {
    const at = lod.morphs.indexOf(name)
    g.setAttribute('aMorph' + k, new T.BufferAttribute(at >= 0 ? morphs[at] : new Float32Array(n * 3), 3))
  })
  g.setIndex(new T.BufferAttribute(index, 1))
  return g
}

/** Fewer triangles for the crowd far off. The same vertices, simplified per
 * part, so a triangle never joins a worn piece to one that is folded away. */
function coarse(g: T.BufferGeometry) {
  const index = g.index!.array as Uint16Array | Uint32Array,
    part = g.attributes.aPart.array as Uint8Array,
    pos = g.attributes.position.array as Float32Array
  const lists = new Map<number, number[]>()
  for (let i = 0; i < index.length; i += 3) {
    const p = part[index[i]]
    let list = lists.get(p)
    if (!list) lists.set(p, (list = []))
    list.push(index[i], index[i + 1], index[i + 2])
  }
  const out: number[] = []
  for (const list of lists.values()) {
    const source = new Uint32Array(list)
    const target = Math.max(3, Math.floor((source.length * COARSE) / 3) * 3)
    // 7 mm of error is far below a pixel where this level shows
    const [small] = MeshoptSimplifier.simplify(source, pos, 3, target, 0.007, ['Sparse', 'ErrorAbsolute'])
    for (const v of small.length ? small : source) out.push(v)
  }
  const c = new T.BufferGeometry()
  for (const [k, a] of Object.entries(g.attributes)) c.setAttribute(k, a)
  c.setIndex(new T.BufferAttribute(index instanceof Uint32Array ? new Uint32Array(out) : new Uint16Array(out), 1))
  return c
}

interface Pack {
  name: string
  buffer: ArrayBuffer
  map: T.Texture
  normalMap: T.Texture
}
const NAMES = ['mann', 'frau']
function download(base: URL): Promise<Pack[]> {
  const tex = (path: string, colour: boolean) => packTexture(new URL(path, base).href, colour)
  return Promise.all(
    NAMES.map(async name => {
      const [buffer, map, normalMap] = await Promise.all([
        fetch(new URL('people/' + name + '.bin', base)).then(r => {
          if (!r.ok) throw new Error(name + ': ' + r.status)
          return r.arrayBuffer()
        }),
        tex('people/' + name + '.webp', true),
        tex('people/' + name + '_n.webp', false),
      ])
      return { name, buffer, map, normalMap }
    })
  )
}
let early: Promise<Pack[]> | undefined
/** Ask for the pack alongside the textures of the loading screen. The next
 * Humans to load takes it over. */
export function prefetchHumans(base = new URL('./', document.baseURI)) {
  if (!early) {
    early = download(base)
    early.catch(() => (early = undefined))
  }
}

/** A person's dyes, part mask, face and blink into their row. */
function palette(out: Float32Array, o: number, dress: Attire, blink: number, blood: number) {
  for (let k = 0; k < dress.dyes.length; k++) {
    const c = dress.dyes[k]
    out[o + PALETTE * 4 + k * 4] = c[0]
    out[o + PALETTE * 4 + k * 4 + 1] = c[1]
    out[o + PALETTE * 4 + k * 4 + 2] = c[2]
    out[o + PALETTE * 4 + k * 4 + 3] = 1
  }
  out[o + EXTRA * 4] = dress.mask
  out[o + EXTRA * 4 + 1] = dress.face[0]
  out[o + EXTRA * 4 + 2] = dress.face[1]
  out[o + EXTRA * 4 + 3] = blink
  out[o + EXTRA2 * 4] = dress.face[2]
  out[o + EXTRA2 * 4 + 1] = dress.face[3]
  out[o + EXTRA2 * 4 + 2] = dress.stubble
  out[o + EXTRA2 * 4 + 3] = blood
}

const m4 = new T.Matrix4(),
  v = new T.Vector3()

/** A sampled pose belongs to the actor even if frustum culling or a shadow
 * update changes their instance row. Rigid items share this same origin. */
export interface PoseSample {
  delta: T.Matrix4
  skin?: Float32Array
  valid: boolean
}

export class Humans {
  ready = false
  /** Switched off for comparisons. */
  enabled = true
  readonly group = new T.Group()
  readonly stance = new Stance()
  private kinds: Kind[] = []
  private readonly sheet = new Sheet(ROW)
  private readonly bones = this.sheet.bones
  private disposed = false
  prepare?: () => Promise<void>
  /** rows filled this frame */
  get used() {
    return this.sheet.used
  }
  private readonly sphere = new T.Sphere()
  private lamplight = { value: 0 }
  /** For the test of covered layers: skin and shirt under clothing in magenta. */
  readonly probe = { value: 0 }
  private candles = { value: Array.from({ length: 8 }, () => new T.Vector4()) }
  /** The person whose card is open: they turn their head to the onlooker. */
  focus = 0
  /** The plainest quality: no near level, sooner switches, a cheap shader. */
  private plainly = false
  /** Where a hat or wreath sits on the last person posed: the head bone,
   * scaled to the man's head (HEAD), +z ahead. */
  readonly crown = new T.Matrix4()
  /** The knuckles of the last person posed, left and right: a staff goes
   * through the closed hand here. */
  readonly fists = [new T.Vector3(), new T.Vector3()]
  /** The stumps of the last person posed with parts cut off. */
  readonly stumps: T.Vector3[] = []
  private glance = 0
  private glanceKey = 0
  private readonly fallback = new Map<number, Attire>()
  view?: T.Frustum
  sunlight?: T.Frustum
  mirror?: T.Frustum
  constructor(parent: T.Object3D) {
    parent.add(this.group)
  }
  lights(lamplight: { value: number }, candles: T.Vector4[]) {
    this.lamplight = lamplight
    this.candles.value = candles
  }
  private loading?: Promise<void>
  /** Fetch geometry and paint; once, with one retry. Never rejects: after a
   * second failure the valley goes on without people. */
  load(base = new URL('./', document.baseURI)) {
    if (this.disposed) return Promise.resolve()
    return (this.loading ??= this.fetch(base, early)
      .catch(async e => {
        console.warn('people', e)
        await new Promise(r => setTimeout(r, 1500))
        if (!this.disposed) await this.fetch(base)
      })
      .catch(e => console.warn('people', e)))
  }
  private async fetch(base: URL, prefetched?: Promise<Pack[]>) {
    if (prefetched === early) early = undefined
    const packs = await (prefetched ?? download(base))
    if (this.disposed) {
      for (const p of packs) {
        p.map.dispose()
        p.normalMap.dispose()
      }
      return
    }
    await simplifier
    for (const { buffer, map, normalMap } of packs) {
      const length = new DataView(buffer).getUint32(4, true)
      const header = JSON.parse(new TextDecoder().decode(new Uint8Array(buffer, 8, length))) as Header
      const start = 8 + length
      const materials = [false, true].map(plain => {
        const m = new T.MeshLambertMaterial({ map, normalMap: plain ? null : normalMap, side: T.DoubleSide })
        m.normalScale.set(1, 1)
        dress(m, this.bones, this.lamplight, this.candles, this.probe, plain)
        return m
      }) as Kind['materials']
      const material = materials[this.plainly ? 1 : 0]
      const depth = depthOf(map, this.bones)
      const geos = header.lods.map(l => geometryOf(buffer, start, l))
      geos.push(coarse(geos[2]))
      this.kinds.push({
        header,
        rig: new Rig(header.bones, header.points),
        eye: geos.map(g => new Batch(this.group, g, material, depth, actorLayer)),
        sun: [geos[1], geos[2], geos[3]].map(g => new Batch(this.group, g, material, depth, sunLayer)),
        mirror: new Batch(this.group, geos[2], material, depth, mirrorLayer),
        materials,
      })
    }
    await this.prepare?.()
    this.ready = !this.disposed
  }
  /** The plainest quality; swaps the paint of every batch. */
  set plain(plain: boolean) {
    if (plain === this.plainly) return
    this.plainly = plain
    for (const k of this.kinds) {
      const m = k.materials[plain ? 1 : 0]
      for (const b of [...k.eye, ...k.sun, k.mirror]) b.mesh.material = m
    }
  }
  get active() {
    return this.ready && this.enabled
  }
  /** How far a seated person's hips go down from standing. */
  sink(female: boolean) {
    const k = this.kinds[this.kindOf(female)]
    return k ? k.rig.hipHeight - SEATED_HIP : 0
  }
  kindOf(female: boolean) {
    return female ? 1 : 0
  }
  begin() {
    this.sheet.used = 0
  }
  /** Pose and queue the person described by this.stance. True if they were
   * posed afresh and `crown` holds their head. */
  commit(eye: T.Vector3, sample?: PoseSample) {
    const s = this.stance
    this.stumps.length = 0
    const kind = this.kinds[s.kind]
    if (!kind) return false
    this.sphere.center.set(s.x, s.y + 0.45 * s.scale, s.z)
    this.sphere.radius = 0.62 * s.scale
    const seen = !this.view || this.view.intersectsSphere(this.sphere)
    const shade = !!this.sunlight?.intersectsSphere(this.sphere)
    const mirrored = (eye.x - s.x) ** 2 + (eye.z - s.z) ** 2 < 900 && !!this.mirror?.intersectsSphere(this.sphere)
    if (!seen && !shade && !mirrored) return false
    const row = this.sheet.row()
    const d = Math.sqrt((eye.x - s.x) ** 2 + (eye.y - s.y - 0.45) ** 2 + (eye.z - s.z) ** 2)
    let dress = s.attire
    if (!dress) {
      const k = s.look * 2 + s.kind
      dress = this.fallback.get(k)
      if (!dress) this.fallback.set(k, (dress = attire(s.look, s.kind === 1)))
    }
    const start = row * ROW * 4
    let posed = false
    if (sample?.valid && sample.skin) {
      this.sheet.data.set(sample.skin, start)
      moveBones(this.sheet.data, start, kind.rig.count, sample.delta)
    } else {
      posed = true
      if (s.key && s.key === this.focus) this.look(s, eye)
      if (dress.age === 'old') {
        // the old walk a little bent, the head forward
        s.lean += 0.1
        s.nod -= 0.06
      }
      // narrower shoulders than the MakeHuman base, children narrower still
      kind.rig.narrow = dress.age === 'child' ? 0.82 : s.kind === 1 ? 0.95 : 0.9
      kind.rig.pose(s)
      kind.rig.matrices(s, this.sheet.data, row * ROW * 4, dress.girth, dress.head)
      const h = kind.rig.index.head,
        rest = kind.rig.rest[h],
        size = (kind.header.points.head_end[1] - rest.y) / HEAD
      this.crown
        .copy(kind.rig.world[h])
        .multiply(m4.makeTranslation(rest.x, rest.y, rest.z))
        .scale(v.setScalar(size))
      for (let k = 0; k < 2; k++) {
        const i = kind.rig.index[k ? 'fingers_r' : 'fingers_l']
        this.fists[k].copy(kind.rig.rest[i]).applyMatrix4(kind.rig.world[i])
      }
      for (const [name, bit] of CUT_ROOTS)
        if (s.cut & bit && !(s.cut & (bit << 1) && bit & (CUT.hand | CUT.offHand)))
          this.stumps.push(new T.Vector3().setFromMatrixPosition(kind.rig.world[kind.rig.index[name]]))
      // a blink every few seconds, a little different for everyone
      let blink = 0
      if (d < 12) {
        const phase = (performance.now() * 0.001 + s.look * 1.37) % (3.1 + (s.look % 5) * 0.55)
        if (phase < 0.16) blink = Math.sin((Math.PI * phase) / 0.16)
      }
      palette(this.sheet.data, start, dress, blink, s.blood)
      if (sample) {
        sample.skin ??= new Float32Array(ROW * 4)
        sample.skin.set(this.sheet.data.subarray(start, start + ROW * 4))
        sample.valid = true
      }
    }
    if (seen) {
      const steps = this.plainly ? PLAIN : SWITCH
      let lod = this.plainly ? 1 : 0
      while (lod < 3 && d > steps[lod][0] + steps[lod][1]) lod++
      const band = lod < 3 ? steps[lod] : undefined
      const t = band ? (d - (band[0] - band[1])) / (2 * band[1]) : 0
      if (band && t > 0) {
        const f = Math.max(0, Math.min(1, 1 - t))
        kind.eye[lod].push(row, f)
        kind.eye[lod + 1].push(row, -f)
      } else kind.eye[lod].push(row, 1)
    }
    if (shade) kind.sun[d < (this.plainly ? 0 : 9) ? 0 : d < 24 ? 1 : 2].push(row, 1)
    if (mirrored) kind.mirror.push(row, 1)
    return posed
  }
  /** Turn the head towards the onlooker, eased in over half a second. */
  private look(s: Stance, eye: T.Vector3) {
    const now = performance.now()
    if (this.glanceKey !== s.key) {
      this.glanceKey = s.key
      this.glance = now
    }
    const ease = Math.min(1, (now - this.glance) / 500)
    const k = ease * ease * (3 - 2 * ease)
    const toward = Math.atan2(eye.x - s.x, eye.z - s.z)
    let turn = toward - s.yaw
    turn = Math.atan2(Math.sin(turn), Math.cos(turn))
    if (Math.abs(turn) > 2.2) return
    const up = Math.atan2(eye.y - s.y - 0.8 * s.scale, Math.hypot(eye.x - s.x, eye.z - s.z))
    s.turn += Math.max(-1.1, Math.min(1.1, turn)) * k
    s.nod += -Math.max(-0.3, Math.min(0.3, up * 0.5)) * k
  }
  finish() {
    for (const k of this.kinds) {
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
    for (const k of this.kinds) {
      const [full, plain] = k.materials
      full.map?.dispose()
      full.normalMap?.dispose()
      full.dispose()
      plain.dispose()
      k.eye[0].mesh.customDepthMaterial?.dispose()
    }
  }
}
