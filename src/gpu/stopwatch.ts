import type { Card } from './device'

/** Times every pass on the graphics card, by name. Only for measurements. */
export class Stopwatch {
  private readonly set: GPUQuerySet
  private readonly room: GPUBuffer
  private names: string[] = []
  private written = 0
  private readonly spare: GPUBuffer[] = []
  private due?: { buffer: GPUBuffer; names: string[] }
  /** Milliseconds by name, one entry per batch. */
  readonly times = new Map<string, number[]>()
  constructor(
    private readonly card: Card,
    private readonly most = 64
  ) {
    const { device } = card
    this.set = device.createQuerySet({ type: 'timestamp', count: most * 2 })
    this.room = device.createBuffer({
      size: most * 16,
      usage: GPUBufferUsage.QUERY_RESOLVE | GPUBufferUsage.COPY_SRC,
    })
  }
  stamps(name: string): Pick<GPURenderPassDescriptor, 'timestampWrites'> {
    if (this.names.length >= this.most) return {}
    const i = this.names.push(name || 'pass') - 1
    return {
      timestampWrites: { querySet: this.set, beginningOfPassWriteIndex: 2 * i, endOfPassWriteIndex: 2 * i + 1 },
    }
  }
  collect(order: GPUCommandEncoder) {
    const n = this.names.length
    if (!n) return
    const buffer =
      this.spare.pop() ??
      this.card.device.createBuffer({
        size: this.most * 16,
        usage: GPUBufferUsage.COPY_DST | GPUBufferUsage.MAP_READ,
      })
    order.resolveQuerySet(this.set, 0, n * 2, this.room, 0)
    order.copyBufferToBuffer(this.room, 0, buffer, 0, n * 16)
    this.due = { buffer, names: this.names }
    this.names = []
  }
  /** After the batch is on its way. */
  read() {
    const { due } = this
    if (!due) return
    this.due = undefined
    this.written++
    const { buffer, names } = due
    this.last = buffer.mapAsync(GPUMapMode.READ, 0, names.length * 16).then(
      () => {
        const t = new BigUint64Array(buffer.getMappedRange(0, names.length * 16))
        const sums = new Map<string, number>()
        let all = 0
        names.forEach((name, i) => {
          const ms = Number(t[2 * i + 1] - t[2 * i]) / 1e6
          if (!(ms >= 0 && ms < 5000)) return
          sums.set(name, (sums.get(name) ?? 0) + ms)
          all += ms
        })
        sums.set('', all)
        for (const [name, ms] of sums) {
          const list = this.times.get(name) ?? []
          list.push(ms)
          this.times.set(name, list)
        }
        buffer.unmap()
        this.spare.push(buffer)
      },
      () => {}
    )
  }
  last: Promise<void> = Promise.resolve()
  dispose() {
    this.set.destroy()
    this.room.destroy()
    for (const b of this.spare) b.destroy()
  }
}
