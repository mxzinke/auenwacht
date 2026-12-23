import * as T from 'three'
import type { Card } from './device'
import { compose } from './compose'
import { translate, type Field, type Text } from './translate'
import type { Plate } from './textures'

let ids = 1
/** Where the vertices of a draw come from. */
export interface Layout {
  id: number
  buffers: GPUVertexBufferLayout[]
}
/** What a pass draws into. */
export interface Frame {
  id: number
  colours: GPUTextureFormat[]
  depth?: GPUTextureFormat
  /** The screen has its first row on top. */
  screen: boolean
}

/** One pair of shaders with the pipelines built from it. Lives as long as
 * the page: the next chapter needs the same ones. */
export class Program {
  readonly id = ids++
  readonly text: Text
  private vertex?: GPUShaderModule
  private fragment?: GPUShaderModule
  /** A paint that never discards needs no fragments for depth alone. */
  private readonly solid: boolean
  private readonly pipelines = new Map<string, GPURenderPipeline>()
  private readonly pending = new Map<string, Promise<void>>()
  constructor(
    private readonly card: Card,
    vertex: string,
    fragment: string
  ) {
    this.text = translate(vertex, fragment)
    this.solid = !/\bdiscard\b/.test(this.text.fragment) && !/frag_depth/.test(this.text.fragment)
  }
  private describe(
    layout: Layout,
    frame: Frame,
    bind: GPUPipelineLayout,
    state: State,
    turned: boolean
  ): GPURenderPipelineDescriptor {
    const { device } = this.card
    this.vertex ??= device.createShaderModule({ code: this.text.vertex })
    const bare = this.solid && (!frame.colours.length || !state.colour)
    const targets = frame.colours.map(format => ({
      format,
      writeMask: state.colour ? 15 : 0,
      ...(state.blend && state.colour ? { blend: state.blend } : {}),
    }))
    // The picture lies upside down in memory, so its triangles turn the other way.
    const front = frame.screen !== turned ? 'ccw' : 'cw'
    return {
      layout: bind,
      vertex: { module: this.vertex, buffers: layout.buffers, constants: { 0: frame.screen ? 1 : -1 } },
      ...(bare && !frame.colours.length
        ? {}
        : {
            fragment: {
              module: bare
                ? nothing(this.card)
                : (this.fragment ??= device.createShaderModule({ code: this.text.fragment })),
              targets,
            },
          }),
      primitive: { topology: 'triangle-list', frontFace: front, cullMode: state.cull },
      ...(frame.depth
        ? {
            depthStencil: {
              format: frame.depth,
              depthWriteEnabled: state.write,
              depthCompare: state.compare,
              depthBias: state.bias,
              depthBiasSlopeScale: state.slope,
            },
          }
        : {}),
    }
  }
  pipeline(layout: Layout, frame: Frame, bind: GPUPipelineLayout, bindId: number, state: State, turned: boolean) {
    const key = `${layout.id} ${frame.id} ${bindId} ${state.key} ${turned}`
    let p = this.pipelines.get(key)
    if (!p) {
      p = this.card.device.createRenderPipeline(this.describe(layout, frame, bind, state, turned))
      this.pipelines.set(key, p)
    }
    return p
  }
  /** Build it in the background. */
  prepare(layout: Layout, frame: Frame, bind: GPUPipelineLayout, bindId: number, state: State, turned: boolean) {
    const key = `${layout.id} ${frame.id} ${bindId} ${state.key} ${turned}`
    if (this.pipelines.has(key)) return
    let wait = this.pending.get(key)
    if (!wait) {
      wait = this.card.device
        .createRenderPipelineAsync(this.describe(layout, frame, bind, state, turned))
        .then(p => void (this.pipelines.has(key) || this.pipelines.set(key, p)))
        .catch(e => void (this.card.lost || console.error('Pipeline', e)))
      this.pending.set(key, wait)
    }
    return wait
  }
}
let empty: { card: Card; module: GPUShaderModule } | undefined
function nothing(card: Card) {
  if (empty?.card !== card)
    empty = { card, module: card.device.createShaderModule({ code: '@fragment fn nothing(){}' }) }
  return empty.module
}

const programs = new WeakMap<Card, Map<string, Program>>()
export function programFor(card: Card, material: T.Material, traits: number) {
  let all = programs.get(card)
  if (!all) programs.set(card, (all = new Map()))
  const { vertex, fragment, uniforms } = compose(material, traits)
  const key = vertex + fragment
  let program = all.get(key)
  if (!program) {
    try {
      program = new Program(card, vertex, fragment)
    } catch (e) {
      console.error(material.type, material.name, e)
      throw e
    }
    all.set(key, program)
  }
  return { program, uniforms }
}
export const programsOf = (card: Card) => [...(programs.get(card)?.values() ?? [])]

/** Everything about a pipeline that comes from the settings of a material. */
export interface State {
  key: string
  cull: GPUCullMode
  colour: boolean
  blend?: GPUBlendState
  write: boolean
  compare: GPUCompareFunction
  bias: number
  slope: number
}
const depths = new Map<number, GPUCompareFunction>([
  [T.NeverDepth, 'never'],
  [T.AlwaysDepth, 'always'],
  [T.LessDepth, 'less'],
  [T.LessEqualDepth, 'less-equal'],
  [T.EqualDepth, 'equal'],
  [T.GreaterEqualDepth, 'greater-equal'],
  [T.GreaterDepth, 'greater'],
  [T.NotEqualDepth, 'not-equal'],
])
const factors = new Map<number, GPUBlendFactor>([
  [T.ZeroFactor, 'zero'],
  [T.OneFactor, 'one'],
  [T.SrcAlphaFactor, 'src-alpha'],
  [T.OneMinusSrcAlphaFactor, 'one-minus-src-alpha'],
  [T.DstAlphaFactor, 'dst-alpha'],
  [T.OneMinusDstAlphaFactor, 'one-minus-dst-alpha'],
])
const states = new Map<string, State>()
export function stateOf(m: T.Material): State {
  const blending = m.blending === T.NormalBlending && !m.transparent ? T.NoBlending : m.blending
  const own = blending === T.CustomBlending
  const key = [
    m.side,
    m.colorWrite,
    blending,
    m.premultipliedAlpha,
    m.depthTest,
    m.depthWrite,
    m.depthFunc,
    m.polygonOffset ? m.polygonOffsetFactor + '/' + m.polygonOffsetUnits : '',
    own ? [m.blendSrc, m.blendDst, m.blendSrcAlpha, m.blendDstAlpha] : '',
  ].join()
  let s = states.get(key)
  if (s) return s
  const over = (src: GPUBlendFactor, dst: GPUBlendFactor): GPUBlendState => ({
    color: { srcFactor: src, dstFactor: dst },
    alpha: { srcFactor: 'one', dstFactor: dst },
  })
  const first = m.premultipliedAlpha ? 'one' : 'src-alpha'
  s = {
    key: '' + states.size,
    cull: m.side === T.DoubleSide ? 'none' : m.side === T.BackSide ? 'front' : 'back',
    colour: m.colorWrite,
    blend:
      blending === T.NormalBlending
        ? over(first, 'one-minus-src-alpha')
        : blending === T.AdditiveBlending
          ? over(first, 'one')
          : own
            ? {
                color: { srcFactor: factors.get(m.blendSrc), dstFactor: factors.get(m.blendDst) },
                alpha: {
                  srcFactor: factors.get(m.blendSrcAlpha ?? m.blendSrc),
                  dstFactor: factors.get(m.blendDstAlpha ?? m.blendDst),
                },
              }
            : undefined,
    write: m.depthTest && m.depthWrite,
    compare: m.depthTest ? (depths.get(m.depthFunc) ?? 'less-equal') : 'always',
    bias: m.polygonOffset ? m.polygonOffsetUnits : 0,
    slope: m.polygonOffset ? m.polygonOffsetFactor : 0,
  }
  if (blending !== T.NoBlending && !s.blend) throw new Error('Unbekannte Mischung ' + blending)
  states.set(key, s)
  return s
}

/** Writes one value into the buffer of a batch; `at` counts words. */
export type Write = (floats: Float32Array, ints: Int32Array, at: number, value: never) => void
type Four = { x: number; y: number; z: number; w: number } & { r: number; g: number; b: number }
export function writer({ kind, count }: Field): Write {
  const wide = kind === 'mat4' ? 16 : kind === 'mat3' ? 12 : 4
  if (count > 0)
    return ((f, _, at, list: (Four & { elements: number[] })[]) => {
      for (let i = 0; i < Math.min(count, list.length); i++, at += wide) {
        const v = list[i]
        if (v.elements) f.set(v.elements, at)
        else if (v.r !== undefined) {
          f[at] = v.r
          f[at + 1] = v.g
          f[at + 2] = v.b
        } else {
          f[at] = v.x
          f[at + 1] = v.y
          f[at + 2] = v.z
          f[at + 3] = v.w ?? 0
        }
      }
    }) as Write
  switch (kind) {
    case 'float':
      return ((f, _, at, v: number) => void (f[at] = v)) as Write
    case 'int':
    case 'uint':
      return ((_, i, at, v: number) => void (i[at] = v)) as Write
    case 'bool':
      return ((_, i, at, v: boolean) => void (i[at] = v ? 1 : 0)) as Write
    case 'vec2':
      return ((f, _, at, v: Four) => {
        f[at] = v.x
        f[at + 1] = v.y
      }) as Write
    case 'vec3':
      return ((f, _, at, v: Four) => {
        if (v.r !== undefined) {
          f[at] = v.r
          f[at + 1] = v.g
          f[at + 2] = v.b
        } else {
          f[at] = v.x
          f[at + 1] = v.y
          f[at + 2] = v.z
        }
      }) as Write
    case 'vec4':
      return ((f, _, at, v: Four) => {
        f[at] = v.x
        f[at + 1] = v.y
        f[at + 2] = v.z
        f[at + 3] = v.w
      }) as Write
    case 'mat4':
      return ((f, _, at, v: T.Matrix4) => f.set(v.elements, at)) as Write
    case 'mat3':
      return ((f, _, at, { elements: e }: T.Matrix3) => {
        f[at] = e[0]
        f[at + 1] = e[1]
        f[at + 2] = e[2]
        f[at + 4] = e[3]
        f[at + 5] = e[4]
        f[at + 6] = e[5]
        f[at + 8] = e[6]
        f[at + 9] = e[7]
        f[at + 10] = e[8]
      }) as Write
  }
  throw new Error('Unbekannter Wert ' + kind)
}
export type { Plate }
