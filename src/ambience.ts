import { clamp } from './state'
import type { Surroundings } from './hearing'
import type { Near } from './soundings'
import type { Bed, Recordings, Shot } from './recordings'

/** How loud a layer is at its fullest, before the slider of the land. The files share one loudness. */
const LEVEL: Record<Bed, number> = {
  brook: 0.2,
  lake: 0.13,
  wind: 0.12,
  gale: 0.13,
  leaves: 0.1,
  dawn: 0.13,
  birds: 0.1,
  crickets: 0.085,
  frogs: 0.07,
  rain: 0.2,
  murmur: 0.13,
  millstones: 0.12,
  forgefire: 0.05,
  bonfire: 0.09,
  din: 0.2,
}

/** Solitary callers in the landscape: chance per second, loudness and the hours and seasons they keep. */
interface Caller {
  shot: Shot
  often: number
  level: number
  when: (a: Surroundings, night: number) => number
}
const morning = (a: Surroundings) => Math.sin(a.angle) < 0
const spring = [1, 0.75, 0.25, 0.05]
const CALLERS: Caller[] = [
  {
    shot: 'blackbird',
    often: 0.045,
    level: 0.055,
    when: (a, n) => (n > 0.04 && n < 0.72 ? spring[a.season ?? 0] : 0),
  },
  {
    shot: 'songbird',
    often: 0.06,
    level: 0.045,
    when: (a, n) => (n < 0.3 ? spring[a.season ?? 0] * (0.3 + a.wood) : 0),
  },
  { shot: 'woodpecker', often: 0.022, level: 0.05, when: (a, n) => (n < 0.15 && a.season !== 3 ? a.wood : 0) },
  { shot: 'crow', often: 0.05, level: 0.05, when: (a, n) => (n < 0.6 ? [0.12, 0.06, 1, 0.75][a.season ?? 1] : 0) },
  { shot: 'owl', often: 0.035, level: 0.055, when: (a, n) => (n > 0.7 ? 0.35 + a.wood : 0) },
  {
    shot: 'nightingale',
    often: 0.03,
    level: 0.05,
    when: (a, n) => (n > 0.75 && (a.season ?? 0) === 0 ? 0.6 + a.wood : 0),
  },
  { shot: 'rooster', often: 0.03, level: 0.022, when: (a, n) => (morning(a) && n > 0.08 && n < 0.6 ? 1 : 0) },
]

interface Layer {
  source: AudioBufferSourceNode
  gain: GainNode
  pan: StereoPannerNode
  level: number
  quietSince: number
}

/** Everything without a precise place: wind, birds, water, crickets, rain and the murmur of many. */
export class Ambience {
  private readonly layers = new Map<Bed, Layer>()
  private readonly recent = new Map<Shot, number>()
  private readonly far: BiquadFilterNode
  private last = 0
  private nextCall = 0
  private nextThunder = 0
  /** Layers that have arrived; the synthesised wind and water step back for them. */
  readonly present = new Set<Bed>()
  constructor(
    private readonly ctx: AudioContext,
    private readonly recordings: Recordings,
    private readonly out: AudioNode,
    wildlife: AudioNode
  ) {
    this.far = new BiquadFilterNode(ctx, { type: 'lowpass', frequency: 5200, Q: -3 })
    this.far.connect(wildlife)
  }

  /** Call about once a second. */
  update(near: Near, a: Surroundings, river: number, night: number, battle: boolean) {
    const { season, height, wood, rain, snow } = a
    const winter = season === 3,
      autumn = season === 2
    const day = 1 - clamp(night * 1.6),
      calm = battle ? 0.25 : 1,
      // High above, single birds blur into air.
      low = 1 - 0.7 * height
    const life = [1, 0.8, 0.35, 0.08][season ?? 0]
    // Snow swallows sound, and falling snow most of all.
    const dim = (winter ? 0.75 : 1) * (1 - 0.4 * snow)
    const early = morning(a) && night > 0.03 ? 1 : 0
    const want: Record<Bed, number> = {
      brook: a.lake ? 0 : river ** 1.4 * (winter ? 0.6 : 1),
      lake: a.lake ? river ** 1.3 * (winter ? 0.4 : 1) : 0,
      wind: (0.35 + 0.55 * height) * (winter ? 0.5 : 1),
      gale: winter ? (0.5 + 0.4 * height) * (1 - 0.5 * snow) : rain * 0.4,
      leaves: winter ? 0 : wood * (autumn ? 1 : 0.8) * (1 - 0.6 * height),
      dawn: early * life * low * calm * clamp(1.4 - night) * (1 - rain),
      birds: (1 - early) * day * life * low * calm * (0.45 + 0.55 * wood) * (1 - 0.8 * rain),
      crickets: clamp(night * 1.5 - 0.35) * [0.4, 1, 0.45, 0][season ?? 1] * low * calm * (1 - rain),
      frogs: a.lake || river > 0.5 ? clamp(night * 2 - 0.8) * [1, 0.7, 0, 0][season ?? 1] * river * calm : 0,
      rain: rain ** 0.8 * (1 - 0.35 * height),
      murmur: (near.market?.gain ?? 0) * (1 - 0.9 * clamp(night)) * (1 - 0.6 * rain) * calm,
      millstones: near.mill?.gain ?? 0,
      forgefire: near.forge?.gain ?? 0,
      bonfire: near.fest?.gain ?? 0,
      din: battle ? 0.6 : 0,
    }
    const pans: Partial<Record<Bed, number>> = {
      murmur: near.market?.pan,
      millstones: near.mill?.pan,
      forgefire: near.forge?.pan,
      bonfire: near.fest?.pan,
    }
    const now = this.ctx.currentTime
    for (const bed of Object.keys(LEVEL) as Bed[])
      this.set(bed, want[bed] * LEVEL[bed] * dim, pans[bed] ?? 0, now, pans[bed] === undefined ? 1.6 : 0.5)
    this.recordings.keep(new Set(this.layers.keys()))
    if (!battle) this.call(a, night, now, low * (1 - 0.7 * rain) * (1 - 0.6 * snow))
    this.storm(rain, now)
  }

  private set(bed: Bed, level: number, pan: number, now: number, slow: number) {
    let layer = this.layers.get(bed)
    if (level < 0.002) {
      if (!layer) return
      if (layer.level > 0) {
        layer.gain.gain.setTargetAtTime(0, now, slow)
        layer.level = 0
        layer.quietSince = now
      } else if (now - layer.quietSince > 25) {
        layer.source.stop()
        layer.source.disconnect()
        layer.pan.disconnect()
        this.layers.delete(bed)
        this.present.delete(bed)
      }
      return
    }
    if (!layer) {
      const buffer = this.recordings.bed(bed)
      if (!buffer) return
      const source = new AudioBufferSourceNode(this.ctx, { buffer, loop: true })
      const gain = new GainNode(this.ctx, { gain: 0 }),
        panner = new StereoPannerNode(this.ctx, { pan })
      source.connect(gain).connect(panner).connect(this.out)
      source.start(now, Math.random() * buffer.duration)
      layer = { source, gain, pan: panner, level: 0, quietSince: now }
      this.layers.set(bed, layer)
      this.present.add(bed)
    }
    if (Math.abs(level - layer.level) > 0.03 * layer.level) {
      layer.gain.gain.setTargetAtTime(level, now, slow)
      layer.level = level
    }
    layer.pan.pan.setTargetAtTime(pan, now, 0.3)
  }

  /** At most one caller at a time, now and then a second one answers from the other side. */
  private call(a: Surroundings, night: number, now: number, loud: number) {
    const step = Math.min(3, now - this.last)
    this.last = now
    if (now < this.nextCall || loud < 0.05) return
    for (const caller of CALLERS) {
      const chance = caller.often * caller.when(a, night) * step
      if (chance <= 0) continue
      const takes = this.recordings.takes(caller.shot)
      if (!takes?.length || Math.random() > chance) continue
      const before = this.recent.get(caller.shot) ?? -1
      let index = Math.floor(Math.random() * takes.length)
      if (index === before) index = (index + 1) % takes.length
      this.recent.set(caller.shot, index)
      const side = (Math.random() < 0.5 ? -1 : 1) * (0.25 + 0.6 * Math.random())
      const gain = caller.level * loud * (0.4 + 0.6 * Math.random())
      const end = this.sing(takes[index], now + 0.1, gain, side)
      if (Math.random() < 0.3)
        this.sing(takes[(index + 1) % takes.length], end + 0.5 + Math.random(), gain * 0.5, -side)
      this.nextCall = end + 2 + 5 * Math.random()
      return
    }
  }

  /** Thunder far beyond the hills, once in several minutes of heavy rain. */
  private storm(rain: number, now: number) {
    if (rain < 0.6 || now < this.nextThunder) return
    const takes = this.recordings.takes('thunder')
    if (!takes?.length) return
    // Never with the first drops: the first strong rain only sets the clock.
    if (this.nextThunder)
      this.sing(takes[Math.floor(Math.random() * takes.length)], now + 0.1, 0.09, Math.random() - 0.5)
    this.nextThunder = now + 80 + 260 * Math.random()
  }

  private sing(buffer: AudioBuffer, at: number, gain: number, pan: number): number {
    const rate = 0.97 + 0.06 * Math.random()
    const source = new AudioBufferSourceNode(this.ctx, { buffer, playbackRate: rate })
    const level = new GainNode(this.ctx, { gain }),
      side = new StereoPannerNode(this.ctx, { pan })
    source.connect(level).connect(side).connect(this.far)
    source.onended = () => side.disconnect()
    source.start(at)
    return at + buffer.duration / rate
  }

  dispose() {
    for (const { source, pan } of this.layers.values()) {
      source.stop()
      pan.disconnect()
    }
    this.layers.clear()
    this.far.disconnect()
  }
}
