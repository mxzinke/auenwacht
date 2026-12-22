import index from './voices.json'
import { clamp } from './state'
import { decode, retrieve } from './recordings'

/** Seconds of every spoken line by its id. */
const LINES: Record<string, number> = index
export interface Manner {
  pan?: number
  /** Metres between the listener and the speaker. The steward always stands beside you. */
  distance?: number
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
  constructor(
    private readonly ctx: AudioContext,
    private readonly out: AudioNode,
    private readonly room: AudioNode,
    /** Told when somebody begins and when the last word has faded. */
    private readonly attend: (speaking: boolean) => void
  ) {}

  /** Resolves with the length in seconds, or 0 when the line stays unspoken. */
  async say(id: string, { pan = 0, distance = 0 }: Manner = {}): Promise<number> {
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
    this.begin(id, buffer, lord ? 0 : clamp(pan, -0.85, 0.85), lord ? 0 : Math.max(0, distance))
    return buffer.duration
  }
  get busy() {
    return !!this.speaker && this.speaker.end > this.ctx.currentTime
  }

  private begin(id: string, buffer: AudioBuffer, pan: number, distance: number) {
    const { ctx } = this,
      at = ctx.currentTime + 0.12
    // Farther people are quieter and duller, but a line somebody asked for stays intelligible.
    const near = 1 / (1 + (distance / 26) ** 1.5)
    const source = new AudioBufferSourceNode(ctx, { buffer })
    const tone = new BiquadFilterNode(ctx, { type: 'lowpass', frequency: 2600 + 9000 * near, Q: -3 })
    const gain = new GainNode(ctx, { gain: 0.3 + 0.7 * near }),
      side = new StereoPannerNode(ctx, { pan }),
      echo = new GainNode(ctx, { gain: 0.05 + 0.16 * (1 - near) })
    source.connect(tone).connect(gain).connect(side).connect(this.out)
    side.connect(echo).connect(this.room)
    const speaker = { id, source, gain, end: at + buffer.duration }
    this.speaker = speaker
    this.attend(true)
    source.onended = () => {
      side.disconnect()
      echo.disconnect()
      if (this.speaker !== speaker) return
      this.speaker = null
      const next = this.waiting
      this.waiting = null
      if (next) void this.say(next.id).then(next.tell)
      else this.attend(false)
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
    this.attend(false)
  }
  dispose() {
    this.waiting?.tell(0)
    this.waiting = null
    this.wanted++
    this.hush(0.02)
  }
}
