import * as T from 'three'
import type { Card } from './device'

let ids = 1
/** Vertices, indices and instances on the graphics card. */
export interface Stream {
  /** Tells bindings apart. */
  id: number
  buffer: GPUBuffer
  version: number
  format: GPUVertexFormat
  stride: number
  card: Card
  /** The last batch of orders that reads it. */
  used: number
}
type Source = T.BufferAttribute | T.InterleavedBuffer
type Held = Source & { stream?: Stream }
type Numbers = Exclude<T.TypedArray, never>

const letters = new Map<unknown, string>([
  [Float32Array, 'float32'],
  [Int8Array, 'snorm8'],
  [Uint8Array, 'unorm8'],
  [Uint8ClampedArray, 'unorm8'],
  [Int16Array, 'snorm16'],
  [Uint16Array, 'unorm16'],
])
/** Room on the graphics card that the card itself fills, four numbers to an
 * entry. A draw reads one entry per copy. */
export class Pool extends T.InstancedBufferAttribute {
  constructor(readonly room: number) {
    super(new Float32Array(0), 4)
  }
}
/** How often to draw, counted by the card itself. */
export class Tally extends T.BufferAttribute {
  constructor(indices: number) {
    super(new Uint32Array([indices, 0, 0, 0, 0]), 1)
  }
}
/** What a computation reads and the game writes. */
export class Notes extends T.BufferAttribute {}
/** Directions need no more than a byte per axis, colours and small shifts no
 * more than half a float. Reading vertices is what crowds and woods cost, so
 * whatever does not change goes up in the smaller form. */
const dense = (name: string, a: T.BufferAttribute): 'snorm8x4' | 'float16x4' | undefined =>
  a.itemSize < 3 || !(a.array instanceof Float32Array) || a.usage !== T.StaticDrawUsage
    ? undefined
    : name === 'normal'
      ? 'snorm8x4'
      : name === 'color' || name.startsWith('aMorph')
        ? 'float16x4'
        : undefined
/** Whole numbers the shader wants as floats, or three bytes, which no
 * format knows, are written out as floats once. */
function shape(a: T.BufferAttribute, name: string): { format: GPUVertexFormat; stride: number; plain: boolean } {
  const { array, itemSize: n } = a
  const small = dense(name, a)
  if (small) return { format: small, stride: small === 'snorm8x4' ? 4 : 8, plain: false }
  const word = letters.get(array.constructor)
  const plain = !!word && (word === 'float32' || a.normalized) && (array.BYTES_PER_ELEMENT * n) % 4 === 0
  if (plain)
    return { format: (word + (n > 1 ? 'x' + n : '')) as GPUVertexFormat, stride: array.BYTES_PER_ELEMENT * n, plain }
  return { format: (n > 1 ? 'float32x' + n : 'float32') as GPUVertexFormat, stride: 4 * n, plain }
}
function written(a: T.BufferAttribute, format: GPUVertexFormat) {
  const { array, itemSize: n, count } = a
  if (format === 'snorm8x4' || format === 'float16x4') {
    const tiny = format === 'snorm8x4',
      out = tiny ? new Int8Array(count * 4) : new Uint16Array(count * 4)
    const { toHalfFloat } = T.DataUtils
    for (let i = 0; i < count; i++)
      for (let k = 0; k < 4; k++) {
        const v = k < n ? array[i * n + k] : tiny ? 0 : 1
        out[i * 4 + k] = tiny ? Math.round(Math.max(-1, Math.min(1, v)) * 127) : toHalfFloat(v)
      }
    return out
  }
  const out = new Float32Array(count * n)
  const top = a.normalized
    ? 2 ** (8 * array.BYTES_PER_ELEMENT - (array.constructor.name.startsWith('Int') ? 1 : 0)) - 1
    : 1
  for (let i = 0; i < out.length; i++) out[i] = array[i] / top
  return out
}

/** Attributes of one geometry side by side in one buffer. Skinned figures
 * have more of them than a pipeline takes buffers. */
export interface Bundle {
  stream: Stream
  /** Where each attribute starts within a vertex. */
  at: Map<string, { offset: number; format: GPUVertexFormat }>
  sources: Map<string, { a: T.BufferAttribute; version: number }>
}

export class Buffers {
  /** Buffers nobody needs any more, once the last orders are through. */
  readonly trash: { destroy(): void }[] = []
  bytes = 0
  /** Written while drawing, for the census. */
  sent = 0
  constructor(
    readonly card: Card,
    /** Number of the batch of orders being written. */
    private readonly batch: () => number,
    /** Sends off what has been ordered so far. */
    private readonly flush: () => void
  ) {}
  private make(size: number, usage: number) {
    this.bytes += size
    return this.card.device.createBuffer({ size: Math.max(16, size), usage: usage | GPUBufferUsage.COPY_DST })
  }
  private write(buffer: GPUBuffer, at: number, data: ArrayBufferView, from: number, to: number) {
    // Whole words only.
    const size = data.byteLength
    from &= ~3
    to = Math.min((to + 3) & ~3, size)
    const whole = (to - from) & ~3
    this.sent += to - from
    const { queue } = this.card.device
    if (whole > 0) queue.writeBuffer(buffer, at + from, data.buffer as ArrayBuffer, data.byteOffset + from, whole)
    if (to - from > whole) {
      const rest = new Uint8Array(4)
      rest.set(new Uint8Array(data.buffer, data.byteOffset + from + whole, to - from - whole))
      queue.writeBuffer(buffer, at + from + whole, rest)
    }
  }
  /** The buffer of this attribute with its latest contents. */
  stream(a: T.BufferAttribute, name: string): Stream {
    const index = name === 'index',
      held = a as Held
    let s = held.stream
    if (s && s.version === a.version && s.card === this.card) return s
    if (a instanceof Pool)
      return (held.stream = {
        id: ids++,
        buffer: this.make(a.room * 16, GPUBufferUsage.VERTEX | GPUBufferUsage.STORAGE),
        version: a.version,
        format: 'float32x4',
        stride: 16,
        card: this.card,
        used: -1,
      })
    const { format, stride, plain } = index
      ? { format: 'uint32' as const, stride: 4, plain: !(a.array instanceof Uint8Array) }
      : a instanceof Tally || a instanceof Notes
        ? { format: 'uint32' as const, stride: 4, plain: true }
        : shape(a, name)
    const data = (plain ? a.array : index ? new Uint16Array(a.array) : written(a, format)) as Numbers
    if (!s || s.card !== this.card || s.buffer.size < data.byteLength) {
      if (s && s.card === this.card) this.drop(a)
      const usage =
        a instanceof Tally
          ? GPUBufferUsage.INDIRECT | GPUBufferUsage.STORAGE
          : a instanceof Notes
            ? GPUBufferUsage.STORAGE
            : index
              ? GPUBufferUsage.INDEX
              : GPUBufferUsage.VERTEX
      s = held.stream = {
        id: ids++,
        buffer: this.make((data.byteLength + 3) & ~3, usage),
        version: a.version,
        format,
        stride,
        card: this.card,
        used: -1,
      }
      this.write(s.buffer, 0, data, 0, data.byteLength)
    } else {
      // Orders already written still mean the old contents.
      if (s.used === this.batch()) this.flush()
      s.version = a.version
      const step = data.BYTES_PER_ELEMENT
      if (plain && a.updateRanges.length)
        for (const { start, count } of a.updateRanges)
          this.write(s.buffer, 0, data, start * step, (start + count) * step)
      else this.write(s.buffer, 0, data, 0, data.byteLength)
    }
    a.clearUpdateRanges()
    a.onUploadCallback()
    return s
  }
  drop(a: T.BufferAttribute | null | undefined) {
    const held = a as Held | null | undefined
    if (!held?.stream) return
    if (held.stream.card === this.card) {
      this.bytes -= held.stream.buffer.size
      this.trash.push(held.stream.buffer)
    }
    held.stream = undefined
  }
  /** All attributes of `names` side by side. */
  bundle(g: T.BufferGeometry, names: string[], old?: Bundle): Bundle {
    if (
      old &&
      old.stream.card === this.card &&
      names.every(n => {
        const s = old.sources.get(n)
        return s && s.a === g.attributes[n] && s.version === s.a.version
      })
    )
      return old
    if (old) {
      names = [...new Set([...old.sources.keys(), ...names])].filter(n => g.attributes[n])
      this.trash.push(old.stream.buffer)
    }
    const at: Bundle['at'] = new Map(),
      sources: Bundle['sources'] = new Map()
    let stride = 0
    const parts = names.map(n => {
      const a = g.attributes[n] as T.BufferAttribute,
        s = shape(a, n)
      const data = s.plain ? a.array : written(a, s.format)
      at.set(n, { offset: stride, format: s.format })
      sources.set(n, { a, version: a.version })
      const part = {
        bytes: new Uint8Array(data.buffer, data.byteOffset, data.byteLength),
        offset: stride,
        size: s.stride,
      }
      stride += s.stride
      return part
    })
    const count = (g.attributes[names[0]] as T.BufferAttribute).count
    const all = new Uint32Array((stride * count) / 4)
    for (const { bytes, offset, size } of parts) {
      const words =
        bytes.byteOffset % 4
          ? new Uint32Array(bytes.slice().buffer)
          : new Uint32Array(bytes.buffer, bytes.byteOffset, bytes.length / 4)
      const n = size / 4,
        step = stride / 4
      for (let i = 0, to = offset / 4, from = 0; i < count; i++, to += step, from += n)
        for (let k = 0; k < n; k++) all[to + k] = words[from + k]
    }
    const buffer = this.make(all.byteLength, GPUBufferUsage.VERTEX)
    this.write(buffer, 0, all, 0, all.byteLength)
    return {
      stream: { id: ids++, buffer, version: 0, format: 'float32', stride, card: this.card, used: -1 },
      at,
      sources,
    }
  }
  sweep() {
    for (const t of this.trash) t.destroy()
    this.trash.length = 0
  }
}

/** All loose values of a batch of orders, in one buffer. Every use gets its
 * own place, and the place is told apart by an offset only. */
export class Arena {
  static readonly step = 256
  readonly floats: Float32Array
  readonly ints: Int32Array
  readonly buffer: GPUBuffer
  used = 0
  constructor(
    private readonly card: Card,
    readonly size = 1 << 20
  ) {
    const data = new ArrayBuffer(size)
    this.floats = new Float32Array(data)
    this.ints = new Int32Array(data)
    this.buffer = card.device.createBuffer({ size, usage: GPUBufferUsage.UNIFORM | GPUBufferUsage.COPY_DST })
  }
  /** Room for `size` bytes, as an offset. */
  take(size: number) {
    const at = this.used
    this.used += Math.ceil(size / Arena.step) * Arena.step
    return at
  }
  /** Room for one more draw, whatever its material. */
  get full() {
    return this.used + 16384 > this.size
  }
  send() {
    if (this.used) this.card.device.queue.writeBuffer(this.buffer, 0, this.floats.buffer as ArrayBuffer, 0, this.used)
    this.used = 0
  }
}
