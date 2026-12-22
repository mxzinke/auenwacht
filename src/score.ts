import { clamp } from './state'
import { decode, retrieve } from './recordings'

type Piece =
  | 'morgen'
  | 'werktag'
  | 'wanderung'
  | 'abend'
  | 'nacht'
  | 'winter'
  | 'gefahr'
  | 'kampf'
  | 'fest'
  | 'sieg'
  | 'fall'
  | 'fehde'
  | 'wache'
  | 'bach'
/** What the music has to follow. */
export interface Situation {
  battle: boolean
  raid: boolean
  feud: boolean
  /** The minstrels in front of the castle play themselves; see Soundings. */
  feast: boolean
  night: number
  angle: number
  season: number | null
}

/** Pieces without an end: seconds until the first bar returns. Their last notes ring into it. */
const LOOP: Partial<Record<Piece, number>> = { gefahr: (14 * 4 * 60) / 72, kampf: (32 * 4 * 60) / 126 }
const LEVEL: Partial<Record<Piece, number>> = { gefahr: 0.42, kampf: 0.36, sieg: 0.6, fall: 0.6 }
/** Loudness of the calm pieces: they accompany, they do not perform. */
const CALM = 0.38

interface Voice {
  piece: Piece
  source: AudioBufferSourceNode
  gain: GainNode
  end: number
}

/** The recorded music: one calm piece, then a good while of nothing but the valley.
 * Danger and battle interrupt it. The scores themselves are written in scripts/audio/score.py. */
export class Score {
  private readonly out: GainNode
  private voices: Voice[] = []
  private readonly buffers = new Map<Piece, AudioBuffer>()
  private readonly failed = new Map<Piece, number>()
  private loading: Piece | null = null
  private mode: 'calm' | 'raid' | 'battle' | 'feast' | 'feud' = 'calm'
  private next: number
  private queued: Piece | null = null
  private heard: Piece[] = []
  private enabled = false
  constructor(
    private readonly ctx: AudioContext,
    output: AudioNode
  ) {
    this.out = new GainNode(ctx, { gain: 1 })
    this.out.connect(output)
    this.next = ctx.currentTime + 2.5
  }

  /** The files cannot be reached, so the plucked strings of the browser may help out. */
  get silent() {
    return !this.buffers.size && this.failed.size > 0
  }
  get playing() {
    return this.voices.some(voice => voice.end > this.ctx.currentTime)
  }

  /** Call about once a second. */
  follow(now: Situation, enabled: boolean) {
    const time = this.ctx.currentTime
    if (enabled !== this.enabled) {
      this.enabled = enabled
      if (enabled) this.next = Math.min(this.next, time + 1)
      else this.fade(0.8)
    }
    if (!enabled) return
    const mode = now.battle ? 'battle' : now.raid ? 'raid' : now.feast ? 'feast' : now.feud ? 'feud' : 'calm'
    if (mode !== this.mode) {
      // Swords break in, everything else takes its leave slowly.
      this.fade(mode === 'battle' ? 1.2 : mode === 'raid' ? 3 : 5)
      this.next = time + { battle: 0.2, raid: 1.5, feud: 3, feast: 0, calm: this.mode === 'feast' ? 30 : 14 }[mode]
      this.mode = mode
      this.queued = null
    }
    const steady: Piece | null = mode === 'battle' ? 'kampf' : mode === 'raid' ? 'gefahr' : null
    if (mode === 'raid' && this.buffers.has('gefahr')) void this.fetch('kampf')
    if (mode === 'feast') void this.fetch('fest')
    if (steady) {
      const buffer = this.buffers.get(steady)
      if (!buffer) return void this.fetch(steady)
      if (time > this.next - 1.5) {
        const at = Math.max(this.next, time + 0.05)
        this.play(steady, buffer, at, LEVEL[steady]!, 0.01)
        this.next = at + LOOP[steady]!
      }
      return
    }
    if (mode === 'feast' || time < this.next - 6) return
    if (!this.queued) {
      this.queued = mode === 'feud' && this.heard[0] !== 'fehde' ? 'fehde' : this.choose(now)
    }
    const buffer = this.buffers.get(this.queued)
    if (!buffer) return void this.fetch(this.queued)
    if (time < this.next) return
    this.play(this.queued, buffer, time + 0.05, CALM, 0.4)
    this.heard = [this.queued, ...this.heard].slice(0, 2)
    this.next = time + buffer.duration + 45 + 75 * Math.random()
    this.queued = null
  }

  /** A fanfare for the end of a match. False when it is not at hand. */
  flourish(piece: 'sieg' | 'fall'): boolean {
    const buffer = this.buffers.get(piece)
    if (!buffer) return false
    this.fade(0.8)
    this.play(piece, buffer, this.ctx.currentTime + 0.05, LEVEL[piece]!, 0.01)
    this.next = this.ctx.currentTime + buffer.duration + 20
    return true
  }
  prepare(...pieces: Piece[]) {
    for (const piece of pieces) void this.fetch(piece)
  }
  get dance(): AudioBuffer | undefined {
    return this.buffers.get('fest')
  }

  private choose({ night, angle, season }: Situation): Piece {
    const early = Math.sin(angle) < 0
    let choice: Piece[] =
      night > 0.62
        ? ['nacht', 'wache']
        : night > 0.12
          ? early
            ? ['morgen', 'bach']
            : ['abend', 'wache']
          : early
            ? ['morgen', 'werktag', 'wanderung', 'bach']
            : ['werktag', 'wanderung', 'abend', 'bach']
    if (season === 3) choice = night > 0.62 ? ['nacht', 'winter', 'wache'] : ['winter', ...choice.slice(0, 1)]
    const fresh = choice.filter(piece => !this.heard.includes(piece))
    const from = fresh.length ? fresh : choice.filter(piece => piece !== this.heard[0] || choice.length === 1)
    return from[Math.floor(Math.random() * from.length)]
  }

  private play(piece: Piece, buffer: AudioBuffer, at: number, level: number, attack: number) {
    const source = new AudioBufferSourceNode(this.ctx, { buffer }),
      gain = new GainNode(this.ctx, { gain: 0 })
    gain.gain.setValueAtTime(0, at)
    gain.gain.linearRampToValueAtTime(level, at + attack)
    source.connect(gain).connect(this.out)
    const voice = { piece, source, gain, end: at + buffer.duration }
    source.onended = () => {
      gain.disconnect()
      this.voices = this.voices.filter(other => other !== voice)
      this.forget()
    }
    source.start(at)
    this.voices.push(voice)
  }
  private fade(seconds: number) {
    const now = this.ctx.currentTime
    for (const { gain, source } of this.voices) {
      gain.gain.cancelScheduledValues(now)
      gain.gain.setTargetAtTime(0, now, seconds / 3)
      source.stop(now + seconds * 1.6)
    }
  }
  /** A decoded minute weighs 15 MB, so keep only what sounds, comes next or must come at once. */
  private forget() {
    for (const piece of this.buffers.keys()) {
      if (piece === 'sieg' || piece === 'fall' || piece === this.queued) continue
      if (LOOP[piece] && this.mode !== 'calm') continue
      if (piece === 'fest' && this.mode === 'feast') continue
      if (!this.voices.some(voice => voice.piece === piece)) this.buffers.delete(piece)
    }
  }
  private async fetch(piece: Piece) {
    if (this.loading || this.buffers.has(piece) || performance.now() < (this.failed.get(piece) ?? 0)) return
    this.loading = piece
    const buffer = await decode(await retrieve('music/' + piece + '.mp3'))
    this.loading = null
    if (buffer) {
      this.buffers.set(piece, buffer)
      this.failed.delete(piece)
    } else this.failed.set(piece, performance.now() + 60000)
  }
  /** Step back for a speaker. */
  duck(depth: number, seconds: number) {
    this.out.gain.setTargetAtTime(1 - clamp(depth), this.ctx.currentTime, seconds)
  }
  dispose() {
    for (const { source } of this.voices) source.stop()
    this.voices = []
    this.out.disconnect()
  }
}
