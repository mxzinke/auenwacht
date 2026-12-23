import index from './voices.json'
import { clamp, type Point } from './state'
import { decode, retrieve } from './recordings'
import type { Emitter, Space } from './space'

/** Seconds of every spoken line by its id. */
const LINES: Record<string, number> = index
export interface Manner {
  pan?: number
  /** Metres between the listener and the speaker. The steward always stands beside you. */
  distance?: number
  /** Where the speaker stands. With it, the line comes from there. */
  at?: Point
}
interface Speaker {
  id: string
  source: AudioBufferSourceNode
  gain: GainNode
  end: number
}
const steward = (id: string) => id.startsWith('steward')

/** One person speaks at a time, and nobody interrupts the steward. */
export class Speech {
  private speaker: Speaker | null = null
  private wanted = 0
  private asked: string | null = null
  private waiting: { id: string; tell: (seconds: number) => void } | null = null
  private readonly recent = new Map<string, AudioBuffer>()
  private mouth?: Emitter
  constructor(
    private readonly ctx: AudioContext,
    private readonly out: AudioNode,
    private readonly space: Space,
    /** Told when somebody begins and when the last word has faded, and whether it is the steward. */
    private readonly attend: (speaking: boolean, lord: boolean) => void
  ) {}

  /** Resolves with the length in seconds, or 0 when the line stays unspoken. */
  async say(id: string, { pan = 0, distance = 0, at }: Manner = {}): Promise<number> {
    if (!Object.hasOwn(LINES, id)) return 0
    const lord = steward(id)
    if (this.busy && steward(this.speaker?.id ?? '')) {
      if (!lord) return 0
      // The steward finishes his sentence and then says only the latest thing on his mind.
      this.waiting?.tell(0)
      return new Promise(tell => (this.waiting = { id, tell }))
    }
    if (!lord && this.asked && steward(this.asked)) return 0
    const turn = ++this.wanted
    this.asked = id
    let buffer: AudioBuffer | null | undefined = this.recent.get(id)
    if (!buffer) {
      buffer = await decode(await retrieve('voice/' + id + '.mp3'), 24000)
      // Somebody else may have begun meanwhile.
      if (turn !== this.wanted) return 0
      if (buffer) {
        this.recent.set(id, buffer)
        if (this.recent.size > 12) this.recent.delete(this.recent.keys().next().value!)
      }
    }
    this.asked = null
    if (!buffer || this.ctx.state !== 'running') return 0
    this.hush(0.05)
    this.begin(
      id,
      buffer,
      lord ? 0 : clamp(pan, -0.85, 0.85),
      lord ? 0 : Math.max(0, distance),
      lord ? undefined : at
    )
    return buffer.duration
  }
  get busy() {
    return !!this.speaker && this.speaker.end > this.ctx.currentTime
  }

  private begin(id: string, buffer: AudioBuffer, pan: number, distance: number, place?: Point) {
    const { ctx } = this,
      at = ctx.currentTime + 0.12,
      lord = steward(id)
    const source = new AudioBufferSourceNode(ctx, { buffer })
    let gain: GainNode, last: AudioNode
    if (place) {
      // A villager speaks where they stand. A line somebody asked for carries farther than a hammer,
      // so it stays intelligible from the usual height.
      const mouth = (this.mouth ??= this.space.emitter(this.out, 75, 3))
      mouth.move(place, 1.6)
      mouth.hold(at + buffer.duration + 0.3)
      gain = new GainNode(ctx, { gain: 1 })
      source.connect(gain).connect(mouth.input)
      last = gain
    } else if (lord) {
      // The steward stands beside you: in the middle, dry, unchanged.
      gain = new GainNode(ctx, { gain: 1 })
      source.connect(gain).connect(this.out)
      last = gain
    } else {
      // Farther people are quieter and duller, but a line somebody asked for stays intelligible.
      const near = 1 / (1 + (distance / 26) ** 1.5)
      const tone = new BiquadFilterNode(ctx, { type: 'lowpass', frequency: 2600 + 9000 * near, Q: -3 })
      gain = new GainNode(ctx, { gain: 0.3 + 0.7 * near })
      last = new StereoPannerNode(ctx, { pan })
      source.connect(tone).connect(gain).connect(last).connect(this.out)
    }
    const speaker = { id, source, gain, end: at + buffer.duration }
    this.speaker = speaker
    this.attend(true, lord)
    source.onended = () => {
      last.disconnect()
      if (this.speaker !== speaker) return
      this.speaker = null
      const next = this.waiting
      this.waiting = null
      if (next) void this.say(next.id).then(next.tell)
      else this.attend(false, lord)
    }
    source.start(at)
  }
  /** Let the present speaker fall silent. */
  hush(seconds = 0.2) {
    const speaker = this.speaker
    if (!speaker) return
    this.speaker = null
    const now = this.ctx.currentTime
    speaker.gain.gain.setTargetAtTime(0, now, seconds)
    speaker.source.stop(now + seconds * 6)
    this.attend(false, steward(speaker.id))
  }
  dispose() {
    this.waiting?.tell(0)
    this.waiting = null
    this.wanted++
    this.hush(0.02)
  }
}
