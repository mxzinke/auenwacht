import type * as T from 'three'
import type { Card } from './device'
import type { Frame } from './program'
import { writer, type Write } from './program'

/** Work written directly for WebGPU: passes over the whole picture and
 * computations, in WGSL. Bindings are declared here once and arrive in the
 * shader under their names. */

type Kind = 'f32' | 'i32' | 'vec2f' | 'vec3f' | 'vec4f' | 'mat4x4f' | 'array<vec4f,16>'
const kinds: Record<Kind, { glsl: string; size: number; align: number; count?: number }> = {
  f32: { glsl: 'float', size: 4, align: 4 },
  i32: { glsl: 'int', size: 4, align: 4 },
  vec2f: { glsl: 'vec2', size: 8, align: 8 },
  vec3f: { glsl: 'vec3', size: 12, align: 16 },
  vec4f: { glsl: 'vec4', size: 16, align: 16 },
  mat4x4f: { glsl: 'mat4', size: 64, align: 16 },
  'array<vec4f,16>': { glsl: 'vec4', size: 256, align: 16, count: 16 },
}
/** `smooth` may be read between the points, `exact` may not, `shade` is a
 * shadow map that compares. */
export type Reading = 'smooth' | 'exact' | 'shade'
export interface Recipe {
  name: string
  /** Loose values, `u.name` in the shader. */
  values?: Record<string, Kind>
  reads?: Record<string, Reading>
  /** Pictures a computation writes. */
  writes?: Record<string, GPUTextureFormat>
  /** Buffers and the type of what lies in them. */
  stores?: Record<string, { type: string; write?: boolean }>
  /** A function `main` marked @compute, or `paint` marked @fragment. */
  code: string
}
export const isPass = (r: Recipe) => !r.code.includes('@compute')

/** Half the bits are enough for colours. Chips without them use whole ones. */
const halves = (card: Card) =>
  card.halves
    ? 'enable f16;\nalias h=f16;alias h2=vec2<f16>;alias h3=vec3<f16>;alias h4=vec4<f16>;\n'
    : 'alias h=f32;alias h2=vec2f;alias h3=vec3f;alias h4=vec4f;\n'
/** One triangle over everything. Rows run upwards as in all our pictures. */
const sheet = `
struct Corner{@builtin(position) at:vec4f,@location(0) uv:vec2f}
override UPSIDE:f32=1.;
@vertex fn corner(@builtin(vertex_index) i:u32)->Corner{
  let p=vec2f(f32(i&1u),f32(i>>1u))*2.;
  return Corner(vec4f(p.x*2.-1.,(p.y*2.-1.)*UPSIDE,0.,1.),p);
}
`

export class Kernel {
  readonly pass: boolean
  /** Bytes of the loose values. */
  readonly size: number
  readonly reads: [string, Reading][]
  private readonly slots: { name: string; at: number; write: Write }[] = []
  private readonly module: GPUShaderModule
  private readonly layout: GPUBindGroupLayout
  private readonly pipelineLayout: GPUPipelineLayout
  private readonly pipelines = new Map<number, GPURenderPipeline>()
  private worker?: GPUComputePipeline
  readonly groups = new Map<string, GPUBindGroup>()
  constructor(
    private readonly card: Card,
    readonly recipe: Recipe
  ) {
    const { device } = card
    this.pass = isPass(recipe)
    this.reads = Object.entries(recipe.reads ?? {})
    const seen = this.pass ? GPUShaderStage.FRAGMENT : GPUShaderStage.COMPUTE
    const entries: GPUBindGroupLayoutEntry[] = []
    let head = halves(card),
      at = 0,
      n = 0
    if (recipe.values) {
      let members = ''
      for (const [name, kind] of Object.entries(recipe.values)) {
        const k = kinds[kind]
        at = Math.ceil(at / k.align) * k.align
        this.slots.push({ name, at: at / 4, write: writer({ name, kind: k.glsl, count: k.count ?? 0, at }) })
        members += `${name}:${kind},`
        at += k.size
      }
      head += `struct Values{${members}}\n@group(0) @binding(0) var<uniform> u:Values;\n`
      entries.push({ binding: 0, visibility: seen, buffer: { type: 'uniform', hasDynamicOffset: true } })
      n = 1
    }
    this.size = Math.ceil(at / 16) * 16
    for (const [name, how] of this.reads) {
      head += `@group(0) @binding(${n}) var ${name}:texture_${how === 'shade' ? 'depth_2d' : '2d<f32>'};\n`
      entries.push({
        binding: n++,
        visibility: seen,
        texture: { sampleType: how === 'shade' ? 'depth' : how === 'smooth' ? 'float' : 'unfilterable-float' },
      })
      if (how === 'exact') continue
      head += `@group(0) @binding(${n}) var ${name}_s:sampler${how === 'shade' ? '_comparison' : ''};\n`
      entries.push({
        binding: n++,
        visibility: seen,
        sampler: { type: how === 'shade' ? 'comparison' : 'filtering' },
      })
    }
    for (const [name, format] of Object.entries(recipe.writes ?? {})) {
      head += `@group(0) @binding(${n}) var ${name}:texture_storage_2d<${format},write>;\n`
      entries.push({ binding: n++, visibility: seen, storageTexture: { format, access: 'write-only' } })
    }
    for (const [name, { type, write }] of Object.entries(recipe.stores ?? {})) {
      head += `@group(0) @binding(${n}) var<storage,${write ? 'read_write' : 'read'}> ${name}:${type};\n`
      entries.push({ binding: n++, visibility: seen, buffer: { type: write ? 'storage' : 'read-only-storage' } })
    }
    this.module = device.createShaderModule({
      label: recipe.name,
      code: head + (this.pass ? sheet : '') + recipe.code,
    })
    this.layout = device.createBindGroupLayout({ entries })
    this.pipelineLayout = device.createPipelineLayout({ bindGroupLayouts: [this.layout] })
  }
  fill(floats: Float32Array, ints: Int32Array, at: number, values: Record<string, unknown>) {
    for (const s of this.slots) s.write(floats, ints, at / 4 + s.at, values[s.name] as never)
  }
  group(key: string, resources: () => GPUBindingResource[]) {
    let g = this.groups.get(key)
    if (!g) {
      if (this.groups.size > 7) this.groups.delete(this.groups.keys().next().value!)
      const list = resources()
      g = this.card.device.createBindGroup({
        layout: this.layout,
        entries: list.map((resource, binding) => ({ binding, resource })),
      })
      this.groups.set(key, g)
    }
    return g
  }
  private describe(frame: Frame): GPURenderPipelineDescriptor {
    return {
      layout: this.pipelineLayout,
      vertex: { module: this.module, entryPoint: 'corner', constants: { UPSIDE: frame.screen ? 1 : -1 } },
      fragment: { module: this.module, targets: frame.colours.map(format => ({ format })) },
      ...(frame.depth
        ? { depthStencil: { format: frame.depth, depthWriteEnabled: false, depthCompare: 'always' as const } }
        : {}),
    }
  }
  pipeline(frame: Frame) {
    let p = this.pipelines.get(frame.id)
    if (!p) this.pipelines.set(frame.id, (p = this.card.device.createRenderPipeline(this.describe(frame))))
    return p
  }
  /** Build it in the background. */
  async prepare(frame?: Frame) {
    const { device } = this.card
    if (!this.pass) {
      const compute = { module: this.module }
      this.worker ??= await device.createComputePipelineAsync({ layout: this.pipelineLayout, compute })
    } else if (frame && !this.pipelines.has(frame.id))
      this.pipelines.set(frame.id, await device.createRenderPipelineAsync(this.describe(frame)))
  }
  ready(frame?: Frame) {
    return this.pass ? this.pipelines.has(frame!.id) : !!this.worker
  }
  get computing() {
    return (this.worker ??= this.card.device.createComputePipeline({
      layout: this.pipelineLayout,
      compute: { module: this.module },
    }))
  }
}
const kernels = new WeakMap<Card, Map<Recipe, Kernel>>()
/** Shared by all chapters, like the programs. */
export function kernelFor(card: Card, recipe: Recipe) {
  let all = kernels.get(card)
  if (!all) kernels.set(card, (all = new Map()))
  let k = all.get(recipe)
  if (!k) all.set(recipe, (k = new Kernel(card, recipe)))
  return k
}
export type Values = Record<string, number | T.Vector2 | T.Vector3 | T.Vector4 | T.Color | T.Matrix4 | T.Vector3[]>
