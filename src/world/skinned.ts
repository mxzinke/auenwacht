import * as T from 'three'
import { sunLayer } from './visibility'
import { sheets } from './uploads'

/** What skinned people and beasts share: one instanced draw per kind and
 * level, every figure a row of a float texture with its bones (three texels
 * of a 3x4 matrix each) and whatever else its shader reads from there. */

export class Batch {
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

/** The rows of one frame and the texture they go up in. */
export class Sheet {
  data: Float32Array
  /** rows filled this frame */
  used = 0
  readonly bones = { value: null as T.Texture | null }
  // Three uploads one row per update range. Reuse short views of the
  // same buffer instead, so even a busy street needs just one GL call.
  private readonly sheets = new Map<number, T.DataTexture>()
  constructor(readonly width: number) {
    this.data = new Float32Array(width * 4 * 64)
  }
  row() {
    if (this.used * this.width * 4 >= this.data.length) {
      const data = new Float32Array(this.data.length * 2)
      data.set(this.data)
      this.data = data
      this.clear()
    }
    return this.used++
  }
  finish() {
    if (!this.used) return
    const step = this.used <= 64 ? 16 : 32
    const rows = Math.ceil(this.used / step) * step
    let texture = this.sheets.get(rows)
    if (!texture) {
      texture = new T.DataTexture(
        this.data.subarray(0, rows * this.width * 4),
        this.width,
        rows,
        T.RGBAFormat,
        T.FloatType
      )
      this.sheets.set(rows, texture)
    }
    this.bones.value = texture
    texture.needsUpdate = true
    sheets.add(texture)
  }
  clear() {
    for (const t of this.sheets.values()) {
      sheets.delete(t)
      t.dispose()
    }
    this.sheets.clear()
    this.bones.value = null
  }
}

/** `<name>Bone(j)` and `<name>Skin()` for the row in aRow. */
export const boneFetch = (name: string) => /* glsl */ `
mat4 ${name}Bone(float j) {
  int r = int(aRow + .5), c = int(j + .5) * 3;
  vec4 a = texelFetch(uBones, ivec2(c, r), 0), b = texelFetch(uBones, ivec2(c + 1, r), 0), d = texelFetch(uBones, ivec2(c + 2, r), 0);
  return mat4(a.x, b.x, d.x, 0., a.y, b.y, d.y, 0., a.z, b.z, d.z, 0., a.w, b.w, d.w, 1.);
}
mat4 ${name}Skin() {
  mat4 skin = aWeight.x * ${name}Bone(aJoint.x);
  if (aWeight.y > 0.) skin += aWeight.y * ${name}Bone(aJoint.y);
  if (aWeight.z > 0.) skin += aWeight.z * ${name}Bone(aJoint.z);
  if (aWeight.w > 0.) skin += aWeight.w * ${name}Bone(aJoint.w);
  return skin;
}
`

/** Cross-fade between two levels of detail by screen-door transparency. */
export const dither = /* glsl */ `
  float grain = fract(52.9829189 * fract(dot(gl_FragCoord.xy, vec2(.06711056, .00583715))));
  if (vFade >= 0. ? grain >= vFade : grain < -vFade) discard;
`

/** Warm light of nearby candles and fires, and a soft sky rim that keeps
 * figures readable against the ground; after envmap_fragment. */
export const glow = /* glsl */ `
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

/** A texture from the pack, with the anisotropy the figures use. */
export function packTexture(url: string, colour: boolean) {
  return new Promise<T.Texture>((ok, fail) =>
    new T.TextureLoader().load(
      url,
      t => {
        t.colorSpace = colour ? T.SRGBColorSpace : T.NoColorSpace
        t.anisotropy = 4
        ok(t)
      },
      undefined,
      fail
    )
  )
}
