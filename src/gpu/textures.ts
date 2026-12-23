import * as T from 'three'
import type { Card } from './device'

/** A picture on the graphics card and how to read it. */
export interface Plate {
  /** Tells bindings apart. */
  id: number
  texture: GPUTexture
  view: GPUTextureView
  format: GPUTextureFormat
  /** What a shader may do with it: blend neighbours, only fetch, compare. */
  sample: GPUTextureSampleType
  version: number
  card: Card
  /** The version of the texture's settings the sampler was made for. */
  sampler: GPUSampler
  samplerId: number
  look: string
}
type Held = T.Texture & { plate?: Plate; renderTarget?: T.RenderTarget | null }
type Raw = { data: T.TypedArray; width: number; height: number }

/** Half of the plates in the game are made by the game itself. */
const formats: Record<string, [GPUTextureFormat, number]> = {
  [T.RGBAFormat + ':' + T.UnsignedByteType]: ['rgba8unorm', 4],
  [T.RedFormat + ':' + T.UnsignedByteType]: ['r8unorm', 1],
  [T.RGFormat + ':' + T.UnsignedByteType]: ['rg8unorm', 2],
  [T.RGBAFormat + ':' + T.HalfFloatType]: ['rgba16float', 8],
  [T.RedFormat + ':' + T.HalfFloatType]: ['r16float', 2],
  [T.RGFormat + ':' + T.HalfFloatType]: ['rg16float', 4],
  [T.RGBAFormat + ':' + T.FloatType]: ['rgba32float', 16],
  [T.RedFormat + ':' + T.FloatType]: ['r32float', 4],
  [T.RGFormat + ':' + T.FloatType]: ['rg32float', 8],
}
export const depthFormat: GPUTextureFormat = 'depth24plus'
let ids = 1

const wraps = new Map<number, GPUAddressMode>([
  [T.RepeatWrapping, 'repeat'],
  [T.ClampToEdgeWrapping, 'clamp-to-edge'],
  [T.MirroredRepeatWrapping, 'mirror-repeat'],
])
const compares = new Map<number, GPUCompareFunction>([
  [T.LessEqualCompare, 'less-equal'],
  [T.LessCompare, 'less'],
  [T.GreaterEqualCompare, 'greater-equal'],
  [T.GreaterCompare, 'greater'],
])

export class Textures {
  private readonly samplers = new Map<string, [GPUSampler, number]>()
  private readonly shrinkers = new Map<GPUTextureFormat, GPURenderPipeline>()
  private readonly blend: GPUSampler
  private shader?: GPUShaderModule
  /** Stand-ins for everything a material names but does not have. */
  readonly white: Plate
  readonly far: Plate
  bytes = 0
  constructor(
    readonly card: Card,
    private readonly trash: { destroy(): void }[]
  ) {
    this.blend = card.device.createSampler({ minFilter: 'linear', magFilter: 'linear' })
    const white = new T.DataTexture(new Uint8Array([255, 255, 255, 255]), 1, 1)
    white.needsUpdate = true
    this.white = this.plate(white)
    const depth = new T.DepthTexture(1, 1)
    depth.compareFunction = T.LessEqualCompare
    this.far = this.blank(depth, 1, 1, depthFormat, GPUTextureUsage.RENDER_ATTACHMENT)
    const order = card.device.createCommandEncoder()
    order
      .beginRenderPass({
        colorAttachments: [],
        depthStencilAttachment: {
          view: this.far.view,
          depthClearValue: 1,
          depthLoadOp: 'clear',
          depthStoreOp: 'store',
        },
      })
      .end()
    card.device.queue.submit([order.finish()])
  }
  private sampler(t: T.Texture, levels: number, sample: GPUTextureSampleType): [GPUSampler, number, string] {
    const compare = (t as T.DepthTexture).isDepthTexture ? (t as T.DepthTexture).compareFunction : null
    const near = (f: number) =>
      f === T.NearestFilter || f === T.NearestMipmapNearestFilter || f === T.NearestMipmapLinearFilter
    const smooth = sample === 'float' || !!compare
    const min = smooth && !near(t.minFilter),
      mag = smooth && !near(t.magFilter)
    const between = t.minFilter === T.LinearMipmapLinearFilter || t.minFilter === T.NearestMipmapLinearFilter
    const mip = smooth && levels > 1 && between
    const slant = min && mag && mip ? Math.min(16, Math.max(1, t.anisotropy)) : 1
    const top = t.minFilter === T.LinearFilter || t.minFilter === T.NearestFilter ? 0 : 32
    const look = [t.wrapS, t.wrapT, min, mag, mip, slant, compare, top].join()
    let s = this.samplers.get(look)
    if (!s) {
      s = [
        this.card.device.createSampler({
          addressModeU: wraps.get(t.wrapS),
          addressModeV: wraps.get(t.wrapT),
          minFilter: min ? 'linear' : 'nearest',
          magFilter: mag ? 'linear' : 'nearest',
          mipmapFilter: mip ? 'linear' : 'nearest',
          maxAnisotropy: slant,
          lodMaxClamp: top,
          ...(compare ? { compare: compares.get(compare) ?? 'less-equal' } : {}),
        }),
        ids++,
      ]
      this.samplers.set(look, s)
    }
    return [...s, look]
  }
  private kind(format: GPUTextureFormat, t: T.Texture): GPUTextureSampleType {
    if (format.startsWith('depth')) return (t as T.DepthTexture).compareFunction ? 'depth' : 'unfilterable-float'
    if (format.endsWith('32float')) return this.card.smoothFloats ? 'float' : 'unfilterable-float'
    return 'float'
  }
  private blank(t: T.Texture, w: number, h: number, format: GPUTextureFormat, usage: number, levels = 1): Plate {
    const texture = this.card.device.createTexture({
      size: [w, h],
      format,
      mipLevelCount: levels,
      usage: usage | GPUTextureUsage.TEXTURE_BINDING,
    })
    this.bytes += w * h * 4
    const sample = this.kind(format, t)
    const [sampler, samplerId, look] = this.sampler(t, levels, sample)
    const plate: Plate = {
      id: ids++,
      texture,
      view: texture.createView(),
      format,
      sample,
      version: t.version,
      card: this.card,
      sampler,
      samplerId,
      look,
    }
    ;(t as Held).plate = plate
    return plate
  }
  drop(t: T.Texture | null | undefined) {
    const held = t as Held | null | undefined
    if (!held?.plate) return
    if (held.plate.card === this.card) {
      this.bytes -= held.plate.texture.width * held.plate.texture.height * 4
      this.trash.push(held.plate.texture)
    }
    held.plate = undefined
  }
  private readonly forget = (event: { target: T.Texture }) => {
    event.target.removeEventListener('dispose', this.forget)
    this.drop(event.target)
  }
  /** What a render target draws into. */
  sheet(target: T.RenderTarget, t: T.Texture): Plate {
    const held = t as Held,
      old = held.plate
    const { width: w, height: h } = target
    if (old && old.card === this.card && old.texture.width === w && old.texture.height === h) return old
    this.drop(t)
    const depth = (t as T.DepthTexture).isDepthTexture
    const format: GPUTextureFormat | undefined =
      t.userData.format ?? (depth ? depthFormat : formats[t.format + ':' + t.type]?.[0])
    if (!format) throw new Error(`Kein Format ${t.format}:${t.type}`)
    return this.blank(
      t,
      w,
      h,
      format,
      GPUTextureUsage.RENDER_ATTACHMENT |
        GPUTextureUsage.COPY_SRC |
        GPUTextureUsage.COPY_DST |
        (t.userData.computed ? GPUTextureUsage.STORAGE_BINDING : 0)
    )
  }
  /** The picture with its latest contents. */
  plate(t: T.Texture): Plate {
    const held = t as Held
    let p = held.plate
    if (held.renderTarget) return this.sheet(held.renderTarget, t)
    if (p && p.card === this.card && p.version === t.version) return p
    const image = t.image as (Raw & { complete?: boolean }) | (TexImageSource & { complete?: boolean }) | null
    if (!image || t.version === 0 || image.complete === false) return this.white
    const w = (image as Raw).width,
      h = (image as Raw).height
    if (!w || !h) return this.white
    const raw = 'data' in image && ArrayBuffer.isView((image as Raw).data)
    const [plain, size] = formats[(raw ? t.format : T.RGBAFormat) + ':' + (raw ? t.type : T.UnsignedByteType)] ?? []
    if (!plain) throw new Error(`Kein Format ${t.format}:${t.type}`)
    const format = (
      plain === 'rgba8unorm' && t.colorSpace === T.SRGBColorSpace ? plain + '-srgb' : plain
    ) as GPUTextureFormat
    const tiny = t.minFilter !== T.LinearFilter && t.minFilter !== T.NearestFilter && t.generateMipmaps
    const levels = tiny ? Math.floor(Math.log2(Math.max(w, h))) + 1 : 1
    const fresh =
      !p ||
      p.card !== this.card ||
      p.texture.width !== w ||
      p.texture.height !== h ||
      p.format !== format ||
      p.texture.mipLevelCount !== levels
    if (fresh) {
      if (!t.hasEventListener('dispose', this.forget as never)) t.addEventListener('dispose', this.forget as never)
      this.drop(t)
      p = this.blank(t, w, h, format, GPUTextureUsage.COPY_DST | GPUTextureUsage.RENDER_ATTACHMENT, levels)
    } else {
      const [sampler, samplerId, look] = this.sampler(t, levels, p!.sample)
      if (look !== p!.look) Object.assign(p!, { sampler, samplerId, look, id: ids++ })
    }
    const { queue } = this.card.device
    if (raw) {
      const { data } = image as Raw,
        texture = p!.texture
      const ranges = fresh ? [] : t.updateRanges
      if (ranges.length) {
        const each = size! / data.BYTES_PER_ELEMENT
        for (const { start, count } of ranges) {
          const from = Math.floor(start / each),
            to = Math.ceil((start + count) / each)
          const y = Math.floor(from / w),
            rows = Math.floor((to - 1) / w) - y + 1
          const x = rows > 1 ? 0 : from - y * w,
            width = rows > 1 ? w : to - from
          queue.writeTexture(
            { texture, origin: [x, y] },
            data.buffer as ArrayBuffer,
            { offset: data.byteOffset + (y * w + x) * size!, bytesPerRow: w * size!, rowsPerImage: rows },
            [width, rows]
          )
        }
      } else
        queue.writeTexture(
          { texture },
          data.buffer as ArrayBuffer,
          { offset: data.byteOffset, bytesPerRow: w * size!, rowsPerImage: h },
          [w, h]
        )
      t.clearUpdateRanges()
    } else {
      // A finished bitmap keeps its own direction, as it does in WebGL.
      const flipY = t.flipY && !(typeof ImageBitmap !== 'undefined' && image instanceof ImageBitmap)
      const into = { texture: p!.texture, premultipliedAlpha: t.premultiplyAlpha }
      try {
        queue.copyExternalImageToTexture({ source: image as GPUCopyExternalImageSource, flipY }, into, [w, h])
      } catch {
        // Browsers without a graphics card cannot pass a picture on directly.
        const pen = new OffscreenCanvas(w, h).getContext('2d', { willReadFrequently: true })!
        pen.drawImage(image as CanvasImageSource, 0, 0)
        queue.copyExternalImageToTexture({ source: pen.getImageData(0, 0, w, h), flipY }, into, [w, h])
      }
    }
    if (levels > 1 && !this.card.blind) this.shrink(p!)
    p!.version = t.version
    t.onUpdate?.(t)
    return p!
  }
  /** Replace a part of a picture without sending the rest again. */
  patch(t: T.Texture, data: Uint8Array, x: number, y: number, w: number, h: number) {
    const p = (t as Held).plate
    if (!p || p.card !== this.card || p.version !== t.version) {
      t.needsUpdate = true
      return
    }
    this.card.device.queue.writeTexture(
      { texture: p.texture, origin: [x, y] },
      data.buffer as ArrayBuffer,
      { offset: data.byteOffset, bytesPerRow: data.byteLength / h, rowsPerImage: h },
      [w, h]
    )
  }
  /** Smaller and smaller copies for the distance. */
  private shrink({ texture, format }: Plate) {
    const { device } = this.card
    this.shader ??= device.createShaderModule({
      code: `@group(0) @binding(0) var above: texture_2d<f32>;
@group(0) @binding(1) var smooth_: sampler;
struct Out { @builtin(position) at: vec4f, @location(0) uv: vec2f }
@vertex fn vertex(@builtin(vertex_index) i: u32) -> Out {
  let p = vec2f(f32(i & 1u), f32(i >> 1u)) * 2.;
  return Out(vec4f(p.x * 2. - 1., 1. - p.y * 2., 0., 1.), p);
}
@fragment fn fragment(in: Out) -> @location(0) vec4f { return textureSample(above, smooth_, in.uv); }`,
    })
    let pipeline = this.shrinkers.get(format)
    if (!pipeline) {
      pipeline = device.createRenderPipeline({
        layout: 'auto',
        vertex: { module: this.shader },
        fragment: { module: this.shader, targets: [{ format }] },
      })
      this.shrinkers.set(format, pipeline)
    }
    const order = device.createCommandEncoder()
    for (let i = 1; i < texture.mipLevelCount; i++) {
      const pass = order.beginRenderPass({
        colorAttachments: [
          { view: texture.createView({ baseMipLevel: i, mipLevelCount: 1 }), loadOp: 'clear', storeOp: 'store' },
        ],
      })
      pass.setPipeline(pipeline)
      pass.setBindGroup(
        0,
        device.createBindGroup({
          layout: pipeline.getBindGroupLayout(0),
          entries: [
            { binding: 0, resource: texture.createView({ baseMipLevel: i - 1, mipLevelCount: 1 }) },
            { binding: 1, resource: this.blend },
          ],
        })
      )
      pass.draw(3)
      pass.end()
    }
    device.queue.submit([order.finish()])
  }
}
