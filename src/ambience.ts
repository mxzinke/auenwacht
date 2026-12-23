import { clamp } from './state'
import type { Surroundings } from './hearing'
import type { Near, Source } from './soundings'
import type { Bed, Recordings, Shot } from './recordings'
import type { Emitter, Space } from './space'

/** How loud a layer is at its fullest, before the slider of the land. The files share one loudness. */
const LEVEL: Record<Bed, number> = {
  brook: 0.16,
  lake: 0.105,
  wind: 0.12,
  gale: 0.13,
  leaves: 0.1,
  dawn: 0.085,
  birds: 0.065,
  crickets: 0.065,
  frogs: 0.07,
  rain: 0.14,
  murmur: 0.085,
  lean: 0.061,
  millstones: 0.08,
  forgefire: 0.07,
  bonfire: 0.09,
  fire: 0.18,
  din: 0.16,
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
  // Far off in a winter night, whether they ever come or not.
  { shot: 'howl', often: 0.009, level: 0.034, when: (a, n) => (n > 0.7 && a.season === 3 ? 0.3 + a.wood : 0) },
  {
    shot: 'nightingale',
    often: 0.03,
    level: 0.05,
    when: (a, n) => (n > 0.75 && (a.season ?? 0) === 0 ? 0.6 + a.wood : 0),
  },
  { shot: 'rooster', often: 0.03, level: 0.022, when: (a, n) => (morning(a) && n > 0.08 && n < 0.6 ? 1 : 0) },
]

interface Strand {
  source: AudioBufferSourceNode
  fade: GainNode
  change: number
  offset: number
  at: number
}

interface Layer {
  strand: Strand
  gain: GainNode
  pan?: StereoPannerNode
  /** Beds with a place, like the murmur of the market, sound from there. */
  emitter?: Emitter
  level: number
  quietSince: number
}
/** Beds that belong to one source, and how much farther than its scenes they carry: the murmur of a
 * market is still there, faintly, when single voices are long lost. */
const PLACED: Partial<Record<Bed, number>> = {
  murmur: 2,
  lean: 1.6,
  millstones: 1.2,
  forgefire: 1,
  fire: 1.3,
  bonfire: 1.3,
}

/** Everything without a precise place: wind, birds, water, crickets, rain and the murmur of many. */
export class Ambience {
  private readonly layers = new Map<Bed, Layer>()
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
    private readonly detail: AudioNode,
    wildlife: AudioNode,
    private readonly space?: Space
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
      calm = battle ? 0.06 : a.raid ? 0.36 : a.feud ? 0.63 : 1,
      // High above, single birds blur into air.
      low = 1 - 0.7 * height
    const life = [1, 0.8, 0.35, 0.08][season ?? 0]
    // Snow swallows sound, and falling snow most of all.
    const dim = (winter ? 0.75 : 1) * (1 - 0.4 * snow)
    const early = morning(a) ? clamp(night * 12) * clamp((0.72 - night) * 4) : 0
    const want: Record<Bed, number> = {
      brook: a.lake ? 0 : river ** 1.4 * (winter ? 0.6 : 1),
      lake: a.lake ? river ** 1.3 * (winter ? 0.4 : 1) : 0,
      wind: (0.35 + 0.55 * height) * (winter ? 0.5 : 1),
      gale: Math.max(
        winter ? (0.5 + 0.4 * height) * (1 - 0.5 * snow) : rain * 0.4,
        clamp(((a.wind ?? 0) - 0.45) / 0.5)
      ),
      leaves: winter ? 0 : wood * (autumn ? 1 : 0.8) * (1 - 0.6 * height),
      dawn: early * life * low * calm * clamp(1.4 - night) * (1 - rain),
      birds: (1 - early) * day * life * low * calm * (0.45 + 0.55 * wood) * (1 - 0.8 * rain),
      crickets: clamp(night * 1.5 - 0.35) * [0.4, 1, 0.45, 0][season ?? 1] * low * calm * (1 - rain),
      frogs: a.lake || river > 0.5 ? clamp(night * 2 - 0.8) * [1, 0.7, 0, 0][season ?? 1] * river * calm : 0,
      rain: rain ** 0.8 * (1 - 0.35 * height),
      lean: (near.lean?.gain ?? 0) * (1 - 0.7 * clamp(night)) * calm,
      murmur: (near.market?.gain ?? 0) * (1 - 0.9 * clamp(night)) * (1 - 0.6 * rain) * calm,
      millstones: near.mill?.gain ?? 0,
      forgefire: (near.forge ?? near.smelter ?? near.kiln)?.gain ?? 0,
      fire: near.fire?.gain ?? 0,
      bonfire: (near.fest ?? near.camp)?.gain ?? 0,
      din: battle ? 0.6 : 0,
    }
    const owners: Partial<Record<Bed, Source>> = {
      lean: near.lean,
      murmur: near.market,
      millstones: near.mill,
      forgefire: near.forge ?? near.smelter ?? near.kiln,
      fire: near.fire,
      bonfire: near.fest ?? near.camp,
    }
    const now = this.ctx.currentTime
    for (const bed of Object.keys(LEVEL) as Bed[]) {
      const owner = owners[bed]
      let level = want[bed] * LEVEL[bed] * dim
      // A placed bed takes its loudness at the source; the space adds the way to the ear.
      if (owner?.at && this.space && owner.gain > 0) level *= (owner.loud ?? 1) / owner.gain
      this.set(bed, level, owner, now, owner ? 0.5 : 1.6)
    }
    this.recordings.keep(new Set(this.layers.keys()))
    if (!battle) this.call(a, night, now, low * (1 - 0.7 * rain) * (1 - 0.6 * snow), !!near.hens)
    // Where the rules know the weather, thunder follows its own lightning.
    if (a.wind === null) this.storm(rain, now)
  }

  /** Re-enter a different stretch of the same recording before a full round.
   * Each layer has its own clock, even with the camera parked in one place. */
  private strand(buffer: AudioBuffer, gain: GainNode, now: number, old?: Strand): Strand {
    const source = new AudioBufferSourceNode(this.ctx, { buffer, loop: true })
    const fade = new GainNode(this.ctx, { gain: old ? 0 : 1 })
    source.connect(fade).connect(gain)
    const length = buffer.duration
    let offset = Math.random() * length
    if (old) {
      offset = (old.offset + now - old.at + length * (0.28 + Math.random() * 0.44)) % length
      const time = Math.min(4, length * 0.2)
      old.fade.gain.setValueCurveAtTime([1, 0.924, 0.707, 0.383, 0], now, time)
      fade.gain.setValueCurveAtTime([0, 0.383, 0.707, 0.924, 1], now, time)
      old.source.stop(now + time + 0.02)
    }
    source.onended = () => fade.disconnect()
    source.start(now, offset)
    return { source, fade, offset, at: now, change: now + length * (0.51 + 0.21 * Math.random()) }
  }

  private set(bed: Bed, level: number, owner: Source | undefined, now: number, slow: number) {
    let layer = this.layers.get(bed)
    if (level < 0.002) {
      if (!layer) return
      if (layer.level > 0) {
        layer.gain.gain.setTargetAtTime(0, now, slow)
        layer.level = 0
        layer.quietSince = now
      } else if (now - layer.quietSince > 25) {
        layer.strand.source.stop()
        layer.strand.source.disconnect()
        layer.pan?.disconnect()
        if (layer.emitter) this.space?.drop(layer.emitter)
        this.layers.delete(bed)
        this.present.delete(bed)
      }
      layer.emitter?.release()
      return
    }
    const foreground = ['birds', 'dawn', 'crickets', 'murmur', 'lean', 'din', 'millstones'].includes(bed)
    if (!layer) {
      const buffer = this.recordings.bed(bed)
      if (!buffer) return
      const gain = new GainNode(this.ctx, { gain: 0 })
      const output = foreground ? this.detail : this.out
      const reach = PLACED[bed]
      layer = { strand: this.strand(buffer, gain, now), gain, level: 0, quietSince: now }
      if (reach && this.space) {
        layer.emitter = this.space.emitter(output, 30 * reach, 0.7)
        gain.connect(layer.emitter.input)
      } else gain.connect((layer.pan = new StereoPannerNode(this.ctx, { pan: owner?.pan ?? 0 }))).connect(output)
      this.layers.set(bed, layer)
      this.present.add(bed)
    }
    if (layer.emitter && owner?.at) {
      layer.emitter.reach = (owner.reach ?? 30) * (PLACED[bed] ?? 1)
      layer.emitter.move(owner.at)
      layer.emitter.hold(Infinity)
    }
    if (now >= layer.strand.change && layer.strand.source.buffer) {
      layer.strand = this.strand(layer.strand.source.buffer, layer.gain, now, layer.strand)
    }
    if (Math.abs(level - layer.level) > 0.03 * layer.level) {
      layer.gain.gain.setTargetAtTime(level, now, slow)
      layer.level = level
    }
    layer.pan?.pan.setTargetAtTime(owner?.pan ?? 0, now, 0.3)
  }

  /** At most one caller at a time, now and then a second one answers from the other side. */
  private call(a: Surroundings, night: number, now: number, loud: number, yard: boolean) {
    const step = Math.min(3, now - this.last)
    this.last = now
    if (now < this.nextCall || loud < 0.05) return
    for (const caller of CALLERS) {
      if (yard && caller.shot === 'rooster') continue
      const chance = caller.often * caller.when(a, night) * step
      if (chance <= 0) continue
      const takes = this.recordings.takes(caller.shot)
      if (!takes?.length || Math.random() > chance) continue
      const side = (Math.random() < 0.5 ? -1 : 1) * (0.25 + 0.6 * Math.random())
      const gain = caller.level * loud * (0.4 + 0.6 * Math.random())
      const end = this.sing(this.recordings.pick(caller.shot, takes), now + 0.1, gain, side)
      if (Math.random() < 0.17)
        this.sing(this.recordings.pick(caller.shot, takes), end + 0.5 + Math.random(), gain * 0.5, -side)
      this.nextCall = end + 4 + 8 * Math.random()
      return
    }
  }

  /** Thunder far beyond the hills, once in several minutes of heavy rain. */
  private storm(rain: number, now: number) {
    if (rain < 0.6 || now < this.nextThunder) return
    const takes = this.recordings.takes('thunder')
    if (!takes?.length) return
    // Never with the first drops: the first strong rain only sets the clock.
    if (this.nextThunder) this.sing(this.recordings.pick('thunder', takes), now + 0.1, 0.09, Math.random() - 0.5)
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
    for (const { strand, pan, emitter } of this.layers.values()) {
      strand.source.stop()
      pan?.disconnect()
      if (emitter) this.space?.drop(emitter)
    }
    this.layers.clear()
    this.far.disconnect()
  }
}
