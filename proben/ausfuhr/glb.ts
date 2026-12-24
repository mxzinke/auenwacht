/** A small writer for binary glTF. Pictures stay separate files. */
type Attr = 'POSITION' | 'NORMAL' | 'TANGENT' | 'TEXCOORD_0' | 'COLOR_0' | 'JOINTS_0' | 'WEIGHTS_0'
type Data = Float32Array | Uint16Array | Uint32Array | Uint8Array
export interface Primitive {
  attributes: Partial<Record<Attr, Data>>
  index: Uint32Array
  material: number
}
const kinds = new Map<unknown, number>([
  [Float32Array, 5126],
  [Uint16Array, 5123],
  [Uint32Array, 5125],
  [Uint8Array, 5121],
])
const names = ['', 'SCALAR', 'VEC2', 'VEC3', 'VEC4']
const widths: Record<Attr, number> = {
  POSITION: 3,
  NORMAL: 3,
  TANGENT: 4,
  TEXCOORD_0: 2,
  COLOR_0: 4,
  JOINTS_0: 4,
  WEIGHTS_0: 4,
}
export class Glb {
  private readonly parts: Uint8Array[] = []
  private size = 0
  readonly json: any = {
    asset: { version: '2.0', generator: 'Auenwacht' },
    scene: 0,
    scenes: [{ nodes: [] }],
    nodes: [],
    meshes: [],
    materials: [],
    accessors: [],
    bufferViews: [],
    buffers: [],
  }
  accessor(data: Data, width: number, target?: number, normalized = false, type = names[width]) {
    const bytes = new Uint8Array(data.buffer, data.byteOffset, data.byteLength)
    this.json.bufferViews.push({ buffer: 0, byteOffset: this.size, byteLength: bytes.length, target })
    this.parts.push(bytes)
    this.size += bytes.length
    const pad = (4 - (this.size % 4)) % 4
    if (pad) this.parts.push(new Uint8Array(pad))
    this.size += pad
    const a: any = {
      bufferView: this.json.bufferViews.length - 1,
      componentType: kinds.get(data.constructor),
      count: data.length / width,
      type,
    }
    if (normalized) a.normalized = true
    if ((width === 3 && target === 34962) || type === 'SCALAR') {
      const min = Array(width).fill(Infinity),
        max = Array(width).fill(-Infinity)
      for (let i = 0; i < data.length; i++) {
        min[i % width] = Math.min(min[i % width], data[i])
        max[i % width] = Math.max(max[i % width], data[i])
      }
      Object.assign(a, { min, max })
    }
    return this.json.accessors.push(a) - 1
  }
  picture(uri: string) {
    const j = this.json
    j.images ??= []
    j.textures ??= []
    j.samplers ??= [{ magFilter: 9729, minFilter: 9987, wrapS: 10497, wrapT: 10497 }]
    let i = j.images.findIndex((x: any) => x.uri === uri)
    if (i < 0) {
      i = j.images.push({ uri }) - 1
      j.textures.push({ source: i, sampler: 0 })
    }
    return { index: i }
  }
  material(m: object) {
    return this.json.materials.push(m) - 1
  }
  mesh(name: string, primitives: Primitive[]) {
    return (
      this.json.meshes.push({
        name,
        primitives: primitives.map(p => {
          const attributes: any = {}
          for (const [k, data] of Object.entries(p.attributes) as [Attr, Data][])
            attributes[k] = this.accessor(
              data,
              widths[k],
              34962,
              !(data instanceof Float32Array) && k !== 'JOINTS_0'
            )
          return { attributes, indices: this.accessor(p.index, 1, 34963), material: p.material }
        }),
      }) - 1
    )
  }
  node(n: object, root = true) {
    const i = this.json.nodes.push(n) - 1
    if (root) this.json.scenes[0].nodes.push(i)
    return i
  }
  blob() {
    this.json.buffers = [{ byteLength: this.size }]
    let text = new TextEncoder().encode(JSON.stringify(this.json))
    const pad = (4 - (text.length % 4)) % 4
    if (pad) {
      const t = new Uint8Array(text.length + pad).fill(32)
      t.set(text)
      text = t
    }
    const head = new Uint32Array([0x46546c67, 2, 12 + 8 + text.length + 8 + this.size, text.length, 0x4e4f534a])
    return new Blob([head, text, new Uint32Array([this.size, 0x004e4942]), ...this.parts] as BlobPart[])
  }
}
/** Only the vertices that the index uses, in the order of their use. */
export function compact(index: ArrayLike<number>) {
  const map = new Map<number, number>()
  const out = new Uint32Array(index.length)
  for (let i = 0; i < index.length; i++) {
    let n = map.get(index[i])
    if (n === undefined) map.set(index[i], (n = map.size))
    out[i] = n
  }
  return { index: out, used: Uint32Array.from(map.keys()) }
}
/** Tangents from the picture coordinates, v running down as in glTF. */
export function tangents(pos: Float32Array, nor: Float32Array, uv: Float32Array, index: Uint32Array) {
  const n = pos.length / 3,
    a = new Float64Array(n * 3),
    b = new Float64Array(n * 3),
    out = new Float32Array(n * 4)
  for (let i = 0; i < index.length; i += 3) {
    const [p, q, r] = [index[i], index[i + 1], index[i + 2]]
    const e = [0, 1, 2].map(k => pos[q * 3 + k] - pos[p * 3 + k]),
      f = [0, 1, 2].map(k => pos[r * 3 + k] - pos[p * 3 + k])
    const u1 = uv[q * 2] - uv[p * 2],
      v1 = uv[q * 2 + 1] - uv[p * 2 + 1],
      u2 = uv[r * 2] - uv[p * 2],
      v2 = uv[r * 2 + 1] - uv[p * 2 + 1]
    const d = u1 * v2 - u2 * v1
    if (Math.abs(d) < 1e-14) continue
    for (let k = 0; k < 3; k++)
      for (const c of [p, q, r]) {
        a[c * 3 + k] += (e[k] * v2 - f[k] * v1) / d
        // The second axis of a glTF normal map points up the picture.
        b[c * 3 + k] -= (f[k] * u1 - e[k] * u2) / d
      }
  }
  for (let i = 0; i < n; i++) {
    const N = [nor[i * 3], nor[i * 3 + 1], nor[i * 3 + 2]]
    let t = [a[i * 3], a[i * 3 + 1], a[i * 3 + 2]]
    const dot = t[0] * N[0] + t[1] * N[1] + t[2] * N[2]
    t = t.map((x, k) => x - N[k] * dot)
    let l = Math.hypot(...t)
    if (l < 1e-12) {
      t = Math.abs(N[1]) < 0.9 ? [-N[2], 0, N[0]] : [1, 0, 0]
      l = Math.hypot(...t)
    }
    t = t.map(x => x / l)
    const c = [N[1] * t[2] - N[2] * t[1], N[2] * t[0] - N[0] * t[2], N[0] * t[1] - N[1] * t[0]]
    out.set(t, i * 4)
    out[i * 4 + 3] = c[0] * b[i * 3] + c[1] * b[i * 3 + 1] + c[2] * b[i * 3 + 2] < 0 ? -1 : 1
  }
  return out
}
/** Turns every triangle so that its front is where its normals point.
 * The old game drew both sides and never minded. */
export function outward(pos: Float32Array, nor: Float32Array, index: Uint32Array) {
  let turned = 0
  for (let i = 0; i < index.length; i += 3) {
    const [a, b, c] = [index[i] * 3, index[i + 1] * 3, index[i + 2] * 3]
    const e = [0, 1, 2].map(k => pos[b + k] - pos[a + k]),
      f = [0, 1, 2].map(k => pos[c + k] - pos[a + k])
    const n = [e[1] * f[2] - e[2] * f[1], e[2] * f[0] - e[0] * f[2], e[0] * f[1] - e[1] * f[0]]
    let d = 0
    for (let k = 0; k < 3; k++) d += n[k] * (nor[a + k] + nor[b + k] + nor[c + k])
    if (d < 0) {
      ;[index[i + 1], index[i + 2]] = [index[i + 2], index[i + 1]]
      turned++
    }
  }
  return turned
}
