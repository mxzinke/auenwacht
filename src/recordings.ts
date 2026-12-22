/** Recorded sounds. Everything is fetched when it is first wanted and simply missing until then,
 * so that callers keep their synthesised stand-ins. `sounds.json` comes from scripts/audio/effects.py. */
import index from './sounds.json' with { type: 'json' }

export type Shot = keyof typeof index.shots
export type Bed = keyof typeof index.beds
/** Start and length in seconds inside the file of the family. */
type Cut = [start: number, length: number]

/** 32 kHz keeps everything up to 14 kHz and a third of the memory. */
const RATE = 32000
const SEAM = 1.6

const base = () => new URL('./', document.baseURI)
export async function retrieve(path: string): Promise<ArrayBuffer | null> {
  try {
    const reply = await fetch(new URL(path, base()))
    // A dev server or an old cache may answer with a page instead of a missing sound.
    if (!reply.ok || reply.headers.get('content-type')?.includes('text/html')) return null
    return await reply.arrayBuffer()
  } catch {
    return null
  }
}
/** Decode at a chosen rate, away from the running context. */
export async function decode(data: ArrayBuffer | null, rate = RATE): Promise<AudioBuffer | null> {
  if (!data) return null
  try {
    return await new OfflineAudioContext(1, 1, rate).decodeAudioData(data)
  } catch {
    return null
  }
}

// A full cycle before a repeat. At the join, never start with the previous last take.
export class Takes {
  private remaining: number[] = []
  private last = -1
  private count = 0

  pick<T>(bank: readonly T[]): T {
    if (!this.remaining.length || this.count !== bank.length) {
      this.count = bank.length
      this.remaining = Array.from(bank.keys())
      for (let i = bank.length - 1; i > 0; i--) {
        const j = Math.floor(Math.random() * (i + 1))
        const swap = this.remaining[i]
        this.remaining[i] = this.remaining[j]
        this.remaining[j] = swap
      }
      if (bank.length > 1 && this.remaining.at(-1) === this.last) this.remaining.unshift(this.remaining.pop()!)
    }
    this.last = this.remaining.pop()!
    return bank[this.last]
  }
}

export class Recordings {
  private readonly shots = new Map<Shot, AudioBuffer[]>()
  private readonly beds = new Map<Bed, AudioBuffer>()
  private readonly asked = new Map<string, number>()
  private busy = 0
  private bags = new Map<Shot, Takes>()
  private readonly pending = new Map<string, () => void>()
  pick(name: Shot, bank: AudioBuffer[]) {
    const bag = this.bags.get(name) ?? new Takes()
    this.bags.set(name, bag)
    return bag.pick(bank)
  }
  constructor(private readonly ctx: BaseAudioContext) {}

  /** All takes of a short sound, or nothing while its family is still on the way. */
  takes(name: Shot): AudioBuffer[] | undefined {
    const ready = this.shots.get(name)
    if (!ready) this.family(index.shots[name].file)
    return ready
  }
  bed(name: Bed): AudioBuffer | undefined {
    const ready = this.beds.get(name)
    if (!ready) void this.load('sound/' + name + '.mp3', buffer => this.beds.set(name, seamless(this.ctx, buffer)))
    return ready
  }
  /** Forget long loops nobody listens to; they are the bulk of the memory. */
  keep(wanted: ReadonlySet<Bed>) {
    for (const name of this.beds.keys()) if (!wanted.has(name)) this.beds.delete(name)
  }
  family(file: string) {
    if ([...this.shots.keys()].some(name => index.shots[name].file === file)) return
    void this.load('sound/' + file + '.mp3', buffer => {
      for (const [name, shot] of Object.entries(index.shots))
        if (shot.file === file)
          this.shots.set(
            name as Shot,
            (shot.cuts as Cut[]).map(cut => slice(this.ctx, buffer, cut))
          )
    })
  }
  private async load(path: string, store: (buffer: AudioBuffer) => void) {
    // Two at a time, and a failed one again after a minute.
    if (performance.now() < (this.asked.get(path) ?? 0)) return
    if (this.busy >= 2) {
      this.pending.set(path, () => void this.load(path, store))
      return
    }
    this.asked.set(path, performance.now() + 60000)
    this.busy++
    const buffer = await decode(await retrieve(path))
    this.busy--
    const next = this.pending.entries().next().value
    if (next) {
      this.pending.delete(next[0])
      next[1]()
    }
    if (buffer) {
      this.asked.delete(path)
      store(buffer)
    }
  }
}

/** Decoders disagree by some milliseconds about the start of an MP3. Each cut is
 * surrounded by silence, so look for its true beginning. */
function slice(ctx: BaseAudioContext, from: AudioBuffer, [start, length]: Cut): AudioBuffer {
  const data = from.getChannelData(0),
    rate = from.sampleRate
  const early = Math.max(0, Math.round((start - 0.05) * rate)),
    late = Math.min(data.length, Math.round((start + 0.08) * rate))
  let begin = Math.round(start * rate)
  for (let i = early; i < late; i++)
    if (Math.abs(data[i]) > 0.004) {
      begin = Math.max(0, i - 24)
      break
    }
  const count = Math.max(64, Math.min(Math.round((length + 0.02) * rate), data.length - begin))
  const out = ctx.createBuffer(from.numberOfChannels, count, rate)
  for (let c = 0; c < from.numberOfChannels; c++)
    out.copyToChannel(from.getChannelData(c).subarray(begin, begin + count), c)
  return out
}

/** Fold the end of a recording over its beginning. The padding of the encoder falls away with it. */
function seamless(ctx: BaseAudioContext, from: AudioBuffer): AudioBuffer {
  const rate = from.sampleRate,
    skip = Math.round(0.1 * rate),
    seam = Math.round(SEAM * rate)
  const count = from.length - 2 * skip - seam
  if (count < seam) return from
  const out = ctx.createBuffer(from.numberOfChannels, count, rate)
  for (let c = 0; c < from.numberOfChannels; c++) {
    const source = from.getChannelData(c).subarray(skip, skip + count + seam)
    const loop = source.slice(0, count)
    for (let i = 0; i < seam; i++) {
      const a = (i / seam) * Math.PI * 0.5
      loop[i] = source[i] * Math.sin(a) + source[count + i] * Math.cos(a)
    }
    out.copyToChannel(loop, c)
  }
  return out
}
