import * as T from 'three'

/** Puts a shader together the way three.js does for WebGL: the switches of
 * the material in front, then its text with all chunks filled in. Only what
 * the game uses is here. */

/** What the object and the scene add to the switches of a material. */
export const enum Trait {
  Instanced = 1,
  Tinted = 2,
  Alpha = 4,
  Normals = 8,
  Fog = 16,
  Shadow = 32,
  /** The same paint draws things with and without a picture. */
  Map = 64,
  AlphaMap = 128,
}
export interface Shader {
  uniforms: Record<string, T.IUniform>
  vertexShader: string
  fragmentShader: string
  defines: Record<string, unknown>
  instancing: boolean
}
type Paint = T.MeshLambertMaterial & { defines?: Record<string, unknown> }

const kinds: Record<string, { vertexShader: string; fragmentShader: string }> = {
  MeshLambertMaterial: T.ShaderLib.lambert,
  MeshBasicMaterial: T.ShaderLib.basic,
  MeshDepthMaterial: T.ShaderLib.depth,
}
const include = /^[ \t]*#include +<([\w\d./]+)>/gm
function fill(text: string): string {
  return text.replace(include, (_, name: string) => {
    const chunk = (T.ShaderChunk as Record<string, string>)[name]
    if (chunk === undefined) throw new Error('Kein Baustein ' + name)
    return fill(chunk)
  })
}
const loop =
  /#pragma unroll_loop_start\s+for\s*\(\s*int\s+i\s*=\s*(\d+)\s*;\s*i\s*<\s*(\d+)\s*;\s*i\s*\+\+\s*\)\s*{([\s\S]+?)}\s+#pragma unroll_loop_end/g
const unroll = (text: string) =>
  text.replace(loop, (_, from: string, to: string, body: string) => {
    let out = ''
    for (let i = +from; i < +to; i++)
      out += body.replace(/\[\s*i\s*\]/g, `[ ${i} ]`).replace(/UNROLLED_LOOP_INDEX/g, '' + i)
    return out
  })
function count(text: string, traits: number) {
  return text
    .replace(/NUM_DIR_LIGHT_SHADOWS/g, traits & Trait.Shadow ? '1' : '0')
    .replace(/NUM_(DIR|HEMI)_LIGHTS/g, '1')
    .replace(/NUM_[A-Z_]*(LIGHT|PLANE|PROBE)[A-Z_]*/g, '0')
    .replace(/UNION_CLIPPING_PLANES/g, '0')
}
const luminance = 'float luminance(const in vec3 rgb){return dot(rgb,vec3(.2126,.7152,.0722));}\n'

/** Both stages in GLSL and the uniforms that `onBeforeCompile` hung in. */
export function compose(material: T.Material, traits: number) {
  const m = material as Paint
  const own = (material as T.ShaderMaterial).isShaderMaterial
  const base = own ? (material as T.ShaderMaterial) : kinds[material.type]
  if (!base) throw new Error('Unbekanntes Material ' + material.type)
  const shader: Shader = {
    uniforms: own ? (material as T.ShaderMaterial).uniforms : {},
    vertexShader: base.vertexShader,
    fragmentShader: base.fragmentShader,
    defines: m.defines ?? {},
    instancing: !!(traits & Trait.Instanced),
  }
  material.onBeforeCompile(shader as never, undefined as never)
  const defines = Object.entries(m.defines ?? {})
    .filter(([, v]) => v !== false)
    .map(([k, v]) => `#define ${k} ${v}\n`)
    .join('')
  const map = (name: 'map' | 'alphaMap' | 'emissiveMap' | 'normalMap', label: string) =>
    !own && m[name] ? `#define USE_${label}\n#define ${label}_UV uv\n` : ''
  const on = (yes: unknown, name: string) => (yes ? `#define ${name}\n` : '')
  const both =
    defines +
    on(m.fog !== false && !own && traits & Trait.Fog, 'USE_FOG') +
    map('map', 'MAP') +
    map('alphaMap', 'ALPHAMAP') +
    map('emissiveMap', 'EMISSIVEMAP') +
    map('normalMap', 'NORMALMAP') +
    on(!own && m.normalMap, 'USE_NORMALMAP_TANGENTSPACE') +
    on(m.flatShading, 'FLAT_SHADED') +
    on(material.side === T.DoubleSide, 'DOUBLE_SIDED') +
    on(material.side === T.BackSide, 'FLIP_SIDED') +
    on(traits & Trait.Shadow, 'USE_SHADOWMAP') +
    on(traits & Trait.Shadow, 'SHADOWMAP_TYPE_PCF')
  const alpha = m.vertexColors && traits & Trait.Alpha
  const vertex =
    both +
    on(traits & Trait.Instanced, 'USE_INSTANCING') +
    on(traits & Trait.Tinted, 'USE_INSTANCING_COLOR') +
    on(traits & Trait.Normals, 'HAS_NORMAL') +
    on(m.vertexColors, 'USE_COLOR') +
    on(alpha, 'USE_COLOR_ALPHA') +
    `uniform mat4 modelMatrix;
uniform mat4 modelViewMatrix;
uniform mat4 projectionMatrix;
uniform mat4 viewMatrix;
uniform mat3 normalMatrix;
uniform vec3 cameraPosition;
uniform bool isOrthographic;
#ifdef USE_INSTANCING
attribute mat4 instanceMatrix;
#endif
#ifdef USE_INSTANCING_COLOR
attribute vec3 instanceColor;
#endif
attribute vec3 position;
attribute vec3 normal;
attribute vec2 uv;
#if defined( USE_COLOR_ALPHA )
attribute vec4 color;
#elif defined( USE_COLOR )
attribute vec3 color;
#endif
` +
    unroll(count(fill(shader.vertexShader), traits))
  const packing = (material as T.MeshDepthMaterial).depthPacking
  const fragment =
    both +
    on(material.alphaTest > 0, 'USE_ALPHATEST') +
    on(m.vertexColors || traits & Trait.Tinted, 'USE_COLOR') +
    on(alpha, 'USE_COLOR_ALPHA') +
    on(!material.transparent && material.blending === T.NormalBlending, 'OPAQUE') +
    (packing ? `#define DEPTH_PACKING ${packing}\n` : '') +
    `uniform mat4 viewMatrix;
uniform vec3 cameraPosition;
uniform bool isOrthographic;
vec4 linearToOutputTexel(vec4 c){return c;}
` +
    T.ShaderChunk.colorspace_pars_fragment +
    luminance +
    unroll(count(fill(shader.fragmentShader), traits))
  return { vertex, fragment, uniforms: shader.uniforms }
}
