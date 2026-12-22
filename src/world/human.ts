import * as T from 'three'
import { actorLayer, mirrorLayer, sunLayer } from './visibility'
import { Rig, Stance, type Bone } from './humanPose'
import { attire, PARTS, type Attire } from './humanAttire'

/** Skinned townspeople from the workshop in scripts/people. One draw per
 * kind and level of detail. Every person's bones and dyes live in one row
 * of a float texture; the vertex shader skins from there. */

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
  HAIR = 1
// near -> mid and mid -> far, with a band in which both are dithered
const SWITCH = [
  [8.5, 1.2],
  [19, 2.5],
]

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
    if (this.rows.getX(this.count) !== row) {
      this.rows.setX(this.count, row)
      this.rows.needsUpdate = true
    }
    if (this.fades.getX(this.count) !== Math.fround(fade)) {
      this.fades.setX(this.count, fade)
      this.fades.needsUpdate = true
    }
    this.count++
  }
  finish() {
    const g = this.mesh.geometry as T.InstancedBufferGeometry
    g.instanceCount = this.count
    this.mesh.visible = this.count > 0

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
uniform float uProbe;
mat4 humanBone(float j) {
  int r = int(aRow + .5), c = int(j + .5) * 3;
  vec4 a = texelFetch(uBones, ivec2(c, r), 0), b = texelFetch(uBones, ivec2(c + 1, r), 0), d = texelFetch(uBones, ivec2(c + 2, r), 0);
  return mat4(a.x, b.x, d.x, 0., a.y, b.y, d.y, 0., a.z, b.z, d.z, 0., a.w, b.w, d.w, 1.);
}
mat4 humanSkin() {
  mat4 skin = aWeight.x * humanBone(aJoint.x);
  if (aWeight.y > 0.) skin += aWeight.y * humanBone(aJoint.y);
  if (aWeight.z > 0.) skin += aWeight.z * humanBone(aJoint.z);
  if (aWeight.w > 0.) skin += aWeight.w * humanBone(aJoint.w);
  return skin;
}
`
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
`
const dither = /* glsl */ `
  float grain = fract(52.9829189 * fract(dot(gl_FragCoord.xy, vec2(.06711056, .00583715))));
  if (vFade >= 0. ? grain >= vFade : grain < -vFade) discard;
`

function dress(
  material: T.MeshLambertMaterial,
  bones: { value: T.Texture | null },
  lamplight: { value: number },
  candles: { value: T.Vector4[] },
  probe: { value: number }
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
      'varying vec3 vTint; varying vec3 vUnder; varying float vFade; varying float vProbe; varying float vStubble; uniform float uLamplight; uniform vec4 uCandles[8];\n' +
      shader.fragmentShader
        .replace('#include <clipping_planes_fragment>', '#include <clipping_planes_fragment>\n' + dither)
        .replace(
          '#include <dithering_fragment>',
          '#include <dithering_fragment>\n if (vProbe > .5) gl_FragColor = vProbe > 1.5 ? vec4(0., 1., 1., 1.) : vec4(1., 0., 1., 1.);'
        )
        .replace(
          '#include <map_fragment>',
          `#include <map_fragment>
          diffuseColor.rgb *= mix(vUnder, vTint, diffuseColor.a);
          // on skin the alpha is the shaved jaw
          diffuseColor.rgb *= mix(vec3(1.), vec3(.62, .56, .52), (1. - diffuseColor.a) * vStubble);
          diffuseColor.a = 1.;
          if (!gl_FrontFacing) diffuseColor.rgb *= .8;`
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

/** A person's dyes, part mask, face and blink into their row. */
function palette(out: Float32Array, o: number, dress: Attire, blink: number) {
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
}

export class Humans {
  ready = false
  /** Switched off on the lowest quality and for comparisons. */
  enabled = true
  readonly group = new T.Group()
  readonly stance = new Stance()
  private kinds: Kind[] = []
  private data = new Float32Array(ROW * 4 * 64)
  // Three uploads one row per update range. Reuse short views of the
  // same buffer instead, so even a busy street needs just one GL call.
  private readonly sheets = new Map<number, T.DataTexture>()
  private readonly bones = { value: null as T.Texture | null }
  private disposed = false
  prepare?: () => Promise<void>
  /** rows filled this frame */
  used = 0
  private readonly sphere = new T.Sphere()
  private lamplight = { value: 0 }
  /** For the test of covered layers: skin and shirt under clothing in magenta. */
  readonly probe = { value: 0 }
  private candles = { value: Array.from({ length: 8 }, () => new T.Vector4()) }
  /** The person whose card is open: they turn their head to the onlooker. */
  focus = 0
  private glance = 0
  private glanceKey = 0
  private readonly fallback = new Map<number, Attire>()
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
  private loading?: Promise<void>
  /** Fetch geometry and paint after the game has started; once. */
  load(base = new URL('./', document.baseURI)) {
    if (this.disposed) return Promise.resolve()
    return (this.loading ??= this.fetch(base))
  }
  private async fetch(base: URL) {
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
      if (this.disposed) {
        map.dispose()
        normalMap.dispose()
        return
      }
      const length = new DataView(buffer).getUint32(4, true)
      const header = JSON.parse(new TextDecoder().decode(new Uint8Array(buffer, 8, length))) as Header
      const start = 8 + length
      const material = new T.MeshLambertMaterial({ map, normalMap, side: T.DoubleSide })
      material.normalScale.set(1, 1)
      dress(material, this.bones, this.lamplight, this.candles, this.probe)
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
    await this.prepare?.()
    this.ready = !this.disposed
  }
  get active() {
    return this.ready && this.enabled
  }
  kindOf(female: boolean) {
    return female ? 1 : 0
  }
  private time = 0
  private readonly poses: {
    key: number
    dress?: Attire
    phase: number
    yaw: number
    scale: number
    x: number
    y: number
    z: number
  }[] = []
  begin(delta = 1) {
    this.time += delta
    this.used = 0
  }
  private row() {
    if (this.used * ROW * 4 >= this.data.length) {
      const data = new Float32Array(this.data.length * 2)
      data.set(this.data)
      this.data = data
      this.clearSheets()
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
    const d = Math.sqrt((eye.x - s.x) ** 2 + (eye.y - s.y - 0.45) ** 2 + (eye.z - s.z) ** 2)
    let dress = s.attire
    if (!dress) {
      const k = s.look * 2 + s.kind
      dress = this.fallback.get(k)
      if (!dress) this.fallback.set(k, (dress = attire(s.look, s.kind === 1)))
    }
    if (!this.reuse(s, row, d, dress, kind.rig.count)) {
      if (s.key && s.key === this.focus) this.look(s, eye)
      if (dress.age === 'old') {
        // the old walk a little bent, the head forward
        s.lean += 0.1
        s.nod -= 0.06
      }
      // narrower shoulders than the MakeHuman base, children narrower still
      kind.rig.narrow = dress.age === 'child' ? 0.82 : s.kind === 1 ? 0.95 : 0.9
      kind.rig.pose(s)
      kind.rig.matrices(s, this.data, row * ROW * 4, dress.girth, dress.head)
      // a blink every few seconds, a little different for everyone
      let blink = 0
      if (d < 12) {
        const phase = (performance.now() * 0.001 + s.look * 1.37) % (3.1 + (s.look % 5) * 0.55)
        if (phase < 0.16) blink = Math.sin((Math.PI * phase) / 0.16)
      }
      palette(this.data, row * ROW * 4, dress, blink)
    }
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
  /** At a distance, stagger free poses at 20 or 15 Hz. Track the feet in
   * world space every frame. Any change in row ownership, heading, dress
   * or a hand gripping an object immediately goes through the full rig. */
  private reuse(s: Stance, row: number, d: number, dress: Attire, count: number) {
    const old = this.poses[row]
    if (
      d < 32 ||
      !s.key ||
      s.key === this.focus ||
      s.held[0] ||
      s.held[1] ||
      s.seated ||
      s.mount ||
      s.fall ||
      s.hop
    ) {
      if (old) old.key = 0
      return false
    }
    const phase = Math.floor(this.time * (d < 48 ? 20 : 15) + (row % 7) / 7)
    const { x, y, z, yaw, scale, key } = s
    if (
      !old ||
      old.key !== key ||
      old.dress !== dress ||
      old.yaw !== yaw ||
      old.scale !== scale ||
      old.phase !== phase
    ) {
      this.poses[row] = { key, dress, phase, yaw, scale, x, y, z }
      return false
    }
    if (x !== old.x || y !== old.y || z !== old.z) {
      for (let i = 0, o = row * ROW * 4; i < count; i++, o += 12) {
        this.data[o + 3] += x - old.x
        this.data[o + 7] += y - old.y
        this.data[o + 11] += z - old.z
      }
      old.x = x
      old.y = y
      old.z = z
    }
    return true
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
    if (!this.used) return
    const step = this.used <= 64 ? 16 : 32
    const rows = Math.ceil(this.used / step) * step
    let texture = this.sheets.get(rows)
    if (!texture) {
      texture = new T.DataTexture(this.data.subarray(0, rows * ROW * 4), ROW, rows, T.RGBAFormat, T.FloatType)
      this.sheets.set(rows, texture)
    }
    this.bones.value = texture
    texture.needsUpdate = true
  }
  private clearSheets() {
    for (const t of this.sheets.values()) t.dispose()
    this.sheets.clear()
    this.bones.value = null
  }
  dispose() {
    this.disposed = true
    this.prepare = undefined
    this.clearSheets()
    for (const k of this.kinds) {
      const mesh = k.eye[0].mesh
      const m = mesh.material as T.MeshLambertMaterial
      m.map?.dispose()
      m.normalMap?.dispose()
      m.dispose()
      mesh.customDepthMaterial?.dispose()
    }
  }
}
