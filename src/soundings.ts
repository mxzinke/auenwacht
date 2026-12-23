/**
 * Dorfleben von Auenwacht: Kirchenglocke, ferner Markt, Schmiede, Hufschlag, Windmühle, Festtanz und Karren,
 * dazu Axt, Meißel, Baustelle und Vieh. Aufnahmen aus recordings.ts haben Vorrang. Solange sie fehlen,
 * entstehen kurze Klänge im Browser und erneuern sich nach und nach. `listen` plant höchstens eine neue Szene
 * je Aufruf und nur nach der Audiouhr; nach Pausen staut sich daher nichts auf.
 */
import { Takes, type Recordings, type Shot } from './recordings'
import type { Point } from './state'
import type { Emitter, Space } from './space'

// Each heard scene is a short phrase. Keep the workshop silent until its first recording is ready.
const WORK = {
  mason: 'stoneCut',
  quarry: 'chisel',
  mine: 'chisel',
  powder: 'clunk',
  kiln: 'coal',
  smelter: 'bellows',
  armoury: 'grind',
  bakery: 'dough',
  fisher: 'splash',
  sawmill: 'frameSaw',
  brewery: 'mash',
  weaver: 'loom',
  sheepfold: 'flockBell',
  tavern: 'taproom',
  press: 'splash',
  tannery: 'splash',
  harvest: 'knock',
  crane: 'wheel',
  drill: 'command',
  camp: 'coal',
  march: 'march',
  steps: 'thud',
} as const satisfies Record<string, Shot>
type Workshop = keyof typeof WORK
export type Voice =
  Workshop | 'bell' | 'market' | 'forge' | 'hooves' | 'mill' | 'fest' | 'cart' | 'axe' | 'site' | 'hens' | 'herd'
/** `beat` names the next visible blow on the clock of the page and the time between two,
 * `until` when that worker puts the hammer down. `work` is what a site's crew does in view. */
export type Source = {
  /** Loudness at the ear, 0 to 1, for choosing what to play. */
  gain: number
  pan: number
  /** Where it sounds, how far it carries and how loud it is at its own place. */
  at?: Point
  reach?: number
  loud?: number
  beat?: { at: number; every: number; until?: number }
  work?: 'hammer' | 'mallet' | 'hew' | 'saw' | 'still' | 'bellows' | 'quench'
}
export type Near = Partial<Record<Voice | 'fire' | 'lean', Source>>

type Life = Exclude<Voice, 'bell'>
type Job = Kind | 'pipe'
type Kind =
  | 'bellBig'
  | 'bellSmall'
  | 'voice'
  | 'cheer'
  | 'heavy'
  | 'tap'
  | 'bellows'
  | 'quench'
  | 'hoof'
  | 'jingle'
  | 'snort'
  | 'creak'
  | 'groan'
  | 'knock'
  | 'swish'
  | 'rumble'
  | 'squeak'
  | 'clunk'
  | 'taborBass'
  | 'taborLight'
  | 'applause'

interface Timbre {
  /** Grundton des Ambosses; eine Schmiede behält ihren Klang. */
  anvil: number
  /** Grundton der Trommel des Spielmanns. */
  tabor: number
}

interface Channel {
  emitter: Emitter
  gain: number
}

interface VoiceState {
  gain: number
  pan: number
  /** Loudness at its own place after night and battle, and that place; the space adds the distance. */
  level: number
  at: Point | null
  reach: number
  /** Frühester Beginn der nächsten Szene nach der Audiouhr. */
  next: number
  /** Ende der laufenden Szene. */
  end: number
  /** Wächst mit jeder Szene und klingt über Minuten ab; häufige Quellen pausieren dann länger. */
  fatigue: number
  /** Langsam wandernde Geschäftigkeit, damit die Dichte nicht gleichförmig bleibt. */
  mood: number
  beat?: Source['beat']
  work?: Source['work']
}

/** Height of the sound above the ground: the bell hangs in its tower. */
const HEIGHT: Partial<Record<Voice, number>> = { bell: 12, crane: 7, mill: 6 }

/** Abtastraten: weiche Klänge brauchen weniger, das spart Speicher und Rechenzeit. */
const RATE = 22050
const VOICE_RATE = 16000
const LOW_RATE = 11025
/** Die Glocke reicht bis knapp 3 kHz; der Tiefpass ihres Kanals deckt die Spiegelfrequenzen ab. */
const BELL_RATE = 8000
const MIX_RATE = 16000

const LIFE: readonly Life[] = [
  'market',
  'fest',
  'hooves',
  'forge',
  'cart',
  'mill',
  'axe',
  ...(Object.keys(WORK) as Workshop[]),
  'site',
  'hens',
  'herd',
]
const VOICES: readonly Voice[] = ['bell', ...LIFE]

/** Rang, Pausen in Sekunden und wie stark die Nacht die Pausen verlängert. */
const shift = { weight: 0.7, rest: [4, 12] as [number, number], night: 5, tire: 0.2 }
const PLAN: Record<Life, { weight: number; rest: [number, number]; night: number; tire: number }> = {
  market: { weight: 1, rest: [2, 9], night: 5, tire: 0.08 },
  fest: { weight: 0.95, rest: [10, 28], night: 0.6, tire: 0.2 },
  hooves: { weight: 0.8, rest: [9, 32], night: 1.5, tire: 0.35 },
  forge: { weight: 0.75, rest: [5, 16], night: 8, tire: 0.3 },
  cart: { weight: 0.6, rest: [10, 36], night: 5, tire: 0.35 },
  mill: { weight: 0.5, rest: [4, 14], night: 0.4, tire: 0.25 },
  axe: { weight: 0.7, rest: [4, 12], night: 9, tire: 0.2 },
  mason: shift,
  quarry: shift,
  mine: shift,
  powder: shift,
  kiln: shift,
  smelter: shift,
  armoury: shift,
  bakery: shift,
  fisher: shift,
  sawmill: shift,
  brewery: shift,
  weaver: shift,
  sheepfold: { ...shift, rest: [12, 31], weight: 0.5 },
  tavern: { ...shift, rest: [9, 24], night: 0.3 },
  press: shift,
  tannery: shift,
  harvest: { ...shift, rest: [10, 25], weight: 0.43 },
  crane: shift,
  drill: shift,
  camp: { ...shift, night: 0.2 },
  steps: { ...shift, night: 0, rest: [2, 6] },
  march: { ...shift, night: 0, rest: [8, 17], weight: 1.1 },
  site: { weight: 0.7, rest: [3, 10], night: 9, tire: 0.2 },
  hens: { weight: 0.45, rest: [4, 15], night: 12, tire: 0.2 },
  herd: { weight: 0.4, rest: [14, 48], night: 4, tire: 0.4 },
}
/** Works whose blows follow the tool in the worker's hand. */
const BLOWS: readonly Life[] = ['forge', 'axe', 'mine', 'mason', 'quarry', 'powder']

/** Recorded takes that replace the synthesised ones as soon as they are there. */
const RECORDED: Partial<Record<Kind, Shot>> = {
  bellBig: 'bell',
  bellSmall: 'bellSmall',
  voice: 'babble',
  cheer: 'hurray',
  heavy: 'anvil',
  tap: 'anvilTap',
  bellows: 'bellows',
  quench: 'forgeQuench',
  hoof: 'hoof',
  snort: 'neigh',
  creak: 'creak',
  groan: 'groan',
  knock: 'knock',
  clunk: 'clunk',
  taborBass: 'taborBass',
  taborLight: 'taborLight',
  applause: 'cheer',
}

/** Spitzenpegel je normiertem Klang vor dem Master aus audio.ts (dort 0.6). */
const LEVEL = {
  bell: 0.132,
  voice: 0.044,
  cheer: 0.05,
  heavy: 0.042,
  tap: 0.023,
  bellows: 0.018,
  quench: 0.02,
  hoof: 0.06,
  jingle: 0.01,
  snort: 0.022,
  creak: 0.04,
  groan: 0.034,
  knock: 0.02,
  swish: 0.028,
  millstone: 0.016,
  cart: 0.07,
  pipe: 0.04,
  taborBass: 0.055,
  taborLight: 0.03,
  applause: 0.03,
  chop: 0.075,
  chisel: 0.05,
  hammer: 0.05,
  saw: 0.035,
  plane: 0.024,
  wood: 0.035,
  hen: 0.036,
  rooster: 0.045,
  band: 0.32,
  sheep: 0.04,
  goose: 0.03,
}

const random = (min: number, max: number): number => min + Math.random() * (max - min)
const pick = <T>(items: readonly T[]): T => items[Math.floor(Math.random() * items.length)]
const chance = (p: number): boolean => Math.random() < p
const clamp = (value: number, min: number, max: number): number => Math.min(max, Math.max(min, value))
const clamp01 = (value: number): number => (Number.isFinite(value) ? clamp(value, 0, 1) : 0)
const mod = (value: number, size: number): number => ((value % size) + size) % size
const midiFrequency = (midi: number): number => 440 * 2 ** ((midi - 69) / 12)

export class Soundings {
  private readonly ctx: AudioContext
  /** Everything the village plays; audio.ts lets the room follow the slider of the land here too. */
  readonly out: GainNode
  private readonly channels: Partial<Record<Voice, Channel>> = {}
  private readonly voices = {} as Record<Voice, VoiceState>
  private readonly banks: Partial<Record<Kind, AudioBuffer[]>> = {}
  private readonly bags = new Map<Kind | Shot, Takes>()
  private readonly music: GainNode
  private readonly bandLevel: GainNode
  private readonly bandPan: StereoPannerNode
  private readonly jobs: Job[] = []
  private readonly warm = new Set<Voice>()
  private task: { kind: Kind; index: number; steps: Steps } | null = null
  private readonly sources = new Set<AudioScheduledSourceNode>()
  private readonly timbre: Timbre
  private pipes: (AudioBuffer | undefined)[] = PIPE_BASES.map(() => undefined)
  private last = -1
  private night = -1
  private battle = false
  private bellUntil = 0
  private lastBell = -Infinity
  private tollPan: number | null = null
  private hushUntil = 0
  private nextHush: number
  private disposed = false

  constructor(
    ctx: AudioContext,
    output: AudioNode,
    private readonly recordings: Recordings,
    /** The minstrels' dance for the feast, once it has arrived. */
    private readonly dance: () => AudioBuffer | undefined = () => undefined,
    musicOutput: AudioNode = output,
    /** Places every voice in the valley; its room replaces a reverb of our own. */
    private readonly space?: Space
  ) {
    this.ctx = ctx
    this.out = new GainNode(ctx, { gain: 1 })
    this.out.connect(output)
    this.music = new GainNode(ctx, { gain: 0 })
    // The local band follows the listener, but its volume belongs to the music slider.
    this.bandLevel = new GainNode(ctx, { gain: 0 })
    this.bandPan = new StereoPannerNode(ctx)
    this.music.connect(this.bandLevel).connect(this.bandPan).connect(musicOutput)
    for (const voice of VOICES)
      this.voices[voice] = { gain: 0, pan: 0, level: 0, at: null, reach: 30, next: 0, end: 0, fatigue: 0, mood: 1 }
    this.timbre = { anvil: random(1180, 1420), tabor: random(96, 118) }
    this.nextHush = ctx.currentTime + random(180, 420)
  }

  setMusic(gain: number) {
    this.music.gain.setTargetAtTime(gain, this.ctx.currentTime, 0.09)
  }

  /** Etwa alle 0.3 Sekunden aufrufen, solange das Spiel sichtbar und der Klang an ist. */
  listen(near: Near, night: number, battle: boolean): void {
    if (this.disposed) return
    const now = this.ctx.currentTime
    night = clamp01(night)
    const gap = now - this.last
    // Erster Aufruf oder lange keine Rückmeldung: Szenen gestaffelt neu ansetzen statt nachzuholen.
    const resumed = this.last < 0 || gap > 1.5 || gap < 0
    const step = resumed ? 0 : gap
    this.last = now
    if (this.night >= 0 && !resumed) this.watchDaylight(night, battle, now)
    this.night = night
    this.battle = battle

    for (const voice of VOICES) {
      const state = this.voices[voice]
      const source = near[voice]
      const presence = this.presence(voice)
      const gain = source ? clamp01(source.gain) * presence : 0
      if (source && Number.isFinite(source.pan)) state.pan = clamp(source.pan, -1, 1)
      // Without a place the old way stands: the loudness at the ear, panned.
      state.level = source ? clamp01(source.at ? (source.loud ?? 1) : source.gain) * presence : 0
      if (source) {
        state.at = source.at ?? null
        state.reach = source.reach ?? state.reach
      }
      const appeared = state.gain < 0.02 && gain >= 0.02
      state.gain = gain
      state.beat = source?.beat
      state.work = source?.work
      if (resumed || appeared) state.next = Math.max(state.next, now + random(voice === 'fest' ? 3 : 1.2, 5))
      if (gain > 0 && !this.warm.has(voice)) {
        // Vorrat vorab erzeugen, je Aufruf nur ein Klang.
        this.warm.add(voice)
        if (voice in WORK) this.recordings.takes(WORK[voice as Workshop])
        if (voice === 'sheepfold') this.recordings.takes('sheep')
        for (const job of WARM[voice] ?? [])
          if (job !== 'pipe' && RECORDED[job] && this.recordings.takes(RECORDED[job])) continue
          else if (job === 'pipe' ? !this.pipes.every(Boolean) : !this.banks[job]?.length && !this.jobs.includes(job))
            this.jobs.push(job)
      }
      state.fatigue *= Math.exp(-step / 180)
      state.mood = clamp(state.mood + random(-0.03, 0.03), 0.5, 1.3)
      this.steer(voice, now)
    }
    if (this.ctx.state !== 'running') return
    // Entweder eine Szene beginnen oder einen Klang erzeugen, nie beides im selben Aufruf.
    if (!this.begin(now, battle)) this.work()
  }

  /** Startet höchstens eine Szene der wichtigsten freien Quelle; liefert, ob eine begann. */
  private begin(now: number, battle: boolean): boolean {
    if (now >= this.nextHush) {
      // Ab und zu wird das Dorf für eine halbe Minute ruhiger.
      this.hushUntil = now + random(20, 45)
      this.nextHush = this.hushUntil + random(180, 420)
    }
    const limit = now < this.hushUntil ? 1 : battle ? 2 : 3
    let busy = 0
    for (const voice of LIFE) if (this.voices[voice].end > now) busy++
    if (busy >= limit || this.sources.size > 200) return false

    const ranked = LIFE.filter(voice => this.voices[voice].gain >= 0.04).sort(
      (a, b) => this.voices[b].gain * PLAN[b].weight - this.voices[a].gain * PLAN[a].weight
    )
    for (const [rank, voice] of ranked.entries()) {
      const state = this.voices[voice]
      if (state.end > now || state.next > now || !this.ready(voice)) continue
      // Die lautesten Quellen haben Vorrang, leise kommen nur gelegentlich zu Wort.
      if (rank >= limit && !chance(0.25)) {
        state.next = now + random(2, 6)
        continue
      }
      const start = now + random(0.05, 0.3)
      state.end = this.scene(voice, start)
      state.fatigue += 1
      state.next = state.end + this.rest(voice)
      return true
    }
    return false
  }

  /** Einmaliges Geläut, etwa zur Hochzeit (festlich) oder zu ernsten Anlässen. */
  toll(festive: boolean, pan?: number, at?: Point): void {
    if (this.disposed) return
    const now = this.ctx.currentTime
    if (now < this.bellUntil - 5) return
    this.tollPan = typeof pan === 'number' && Number.isFinite(pan) ? clamp(pan, -1, 1) : null
    if (at) this.voices.bell.at = at
    const start = now + 0.05
    let end = start
    if (festive) {
      // Zwei schwingende Glocken mit eigenem Takt; Anschwingen und Auspendeln formen die Lautstärke.
      const length = random(13, 17)
      for (const [big, period, delay] of [
        [true, random(2.1, 2.4), 0],
        [false, random(1.5, 1.7), random(0.7, 1.1)],
      ] as const) {
        let side = 0
        for (let t = delay; t < length; t += period * random(0.985, 1.015)) {
          const swing = Math.min(1, 0.5 + t / 5, 0.45 + (length - t) / 4)
          this.strike(big, start + t, swing * random(0.9, 1), side++ % 2)
          end = Math.max(end, start + t)
        }
      }
    } else {
      const strokes = 5 + Math.floor(random(0, 3))
      const period = random(3.2, 3.8)
      for (let i = 0; i < strokes; i++) {
        this.strike(true, start + i * period * random(0.99, 1.01), (1 - i * 0.05) * random(0.92, 1), i % 2)
        end = start + i * period
      }
    }
    this.bellUntil = end + 7
    this.lastBell = now
    this.steer('bell', now)
  }

  dispose(): void {
    if (this.disposed) return
    this.disposed = true
    const now = this.ctx.currentTime
    this.setMusic(0)
    this.out.gain.cancelScheduledValues(now)
    this.out.gain.setTargetAtTime(0, now, 0.02)
    for (const source of this.sources) {
      try {
        source.stop(now + 0.12)
      } catch {
        // bereits beendet
      }
    }
    this.sources.clear()
    this.jobs.length = 0
    this.task = null
    for (const kind of Object.keys(this.banks) as Kind[]) delete this.banks[kind]
    this.pipes = []
    const out = this.out,
      channels = Object.values(this.channels)
    setTimeout(() => {
      out.disconnect()
      for (const channel of channels) this.space?.drop(channel.emitter)
    }, 250)
  }

  // ——— Planung ———

  /** Wie sehr Nacht und Gefecht eine Quelle dämpfen. */
  private presence(voice: Voice): number {
    const { night, battle } = this
    const n = Math.max(0, night)
    switch (voice) {
      case 'market':
        return battle ? 0 : 1 - 0.65 * n
      case 'fest':
        return battle ? 0 : 1 - 0.25 * n
      case 'forge':
        return (battle ? 0.8 : 1) * (1 - 0.6 * n)
      case 'cart':
        return (battle ? 0.4 : 1) * (1 - 0.6 * n)
      case 'mill':
        return (battle ? 0.7 : 1) * (1 - 0.25 * n)
      case 'axe':
      case 'site':
        return battle ? 0.3 : 1
      case 'hens':
      case 'herd':
        return (battle ? 0.2 : 1) * (1 - 0.7 * n)
      default:
        return 1
    }
  }

  private rest(voice: Life): number {
    const state = this.voices[voice]
    const [min, max] = voice === 'hooves' && this.battle ? [1, 5] : PLAN[voice].rest
    // Gelegentlich eine deutlich längere Stille.
    let pause = random(min, max) * (chance(0.15) ? random(2, 3.5) : 1)
    // Close by, nearly every blow the player sees is also heard.
    if ((state.beat || (voice === 'forge' && state.work)) && state.gain > 0.35) return pause * 0.06
    if (BLOWS.includes(voice)) pause *= 1.2 - state.gain
    return (
      (pause * (1 + PLAN[voice].tire * state.fatigue) * (1 + PLAN[voice].night * Math.max(0, this.night))) /
      state.mood
    )
  }

  /** Abend- und Morgenläuten beim Wechsel der Tageszeit, höchstens alle fünf Minuten. */
  private watchDaylight(night: number, battle: boolean, now: number): void {
    const before = this.night
    const dusk = before < 0.5 && night >= 0.5
    const dawn = before > 0.5 && night <= 0.5
    if (!(dusk || dawn) || Math.abs(night - before) > 0.2 || battle) return
    if (this.voices.bell.gain < 0.02 || now - this.lastBell < 300 || now < this.bellUntil) return
    const start = now + random(1, 3)
    const strokes = dusk ? 3 : 2
    for (let i = 0; i < strokes; i++) this.strike(true, start + i * random(3.4, 3.8), 0.6 * random(0.9, 1), i % 2)
    this.lastBell = now
  }

  private steer(voice: Voice, now: number): void {
    const state = this.voices[voice]
    let level = this.space ? state.level : state.gain
    let pan = state.pan
    let reach = state.reach
    const tolling = voice === 'bell' && now < this.bellUntil
    if (tolling) {
      level = Math.max(level, 0.6)
      if (this.tollPan !== null) pan = this.tollPan
      // A tolled bell carries over the whole valley.
      reach = Math.max(reach, 110)
    }
    if (voice === 'fest') {
      this.bandLevel.gain.setTargetAtTime(state.gain, now, 0.28)
      this.bandPan.pan.setTargetAtTime(pan, now, 0.12)
    }
    let channel = this.channels[voice]
    if (!channel) {
      if (level <= 0) return
      channel = this.channel(voice, level, pan)
    }
    const { emitter } = channel
    if (Math.abs(level - channel.gain) > 0.004) {
      emitter.input.gain.setTargetAtTime(level, now, level > channel.gain ? 0.25 : 0.5)
      channel.gain = level
    }
    emitter.reach = reach
    // Without a known place, a bell out of sight rings from straight ahead and far.
    emitter.move(state.at, HEIGHT[voice])
  }

  private channel(voice: Voice, gain: number, pan: number): Channel {
    const { ctx } = this
    let emitter: Emitter
    if (this.space) emitter = this.space.emitter(this.out, this.voices[voice].reach, voice === 'bell' ? 1.4 : 1)
    else {
      // Without a space, a plain stereo channel: tests of the scenes need nothing more.
      const panner = new StereoPannerNode(ctx, { pan })
      panner.connect(this.out)
      emitter = { input: new GainNode(ctx), move() {}, hold() {}, reach: 0 } as unknown as Emitter
      emitter.input.connect(panner)
    }
    emitter.input.gain.value = gain
    const channel = { emitter, gain }
    this.channels[voice] = channel
    return channel
  }

  private scene(voice: Life, start: number): number {
    switch (voice) {
      case 'market':
        return this.market(start)
      case 'forge':
        return this.forge(start)
      case 'hooves':
        return this.hooves(start)
      case 'mill':
        return this.mill(start)
      case 'fest':
        return this.fest(start)
      case 'cart':
        return this.cart(start)
      case 'axe':
        return this.blows('axe', start, 'chop', LEVEL.chop)
      case 'site':
        return this.site(start)
      case 'hens':
        return this.yard(start)
      case 'herd':
        return this.pasture(start)
      default:
        return this.workshop(voice, start)
    }
  }

  // ——— Klangvorrat ———

  /** Ob der Grundvorrat einer Quelle schon erzeugt ist; vorher bleibt sie still, statt zu ruckeln. */
  private ready(voice: Voice): boolean {
    if (voice in WORK) return !!this.recordings.takes(WORK[voice as Workshop])
    return (WARM[voice] ?? []).every(job =>
      job === 'pipe' ? this.pipes.every(Boolean) : !!this.recorded(job)?.length || !!this.banks[job]?.length
    )
  }

  /** Liefert einen Klang der Art und vermeidet die zuletzt gehörten. */
  private take(kind: Kind, index?: number): AudioBuffer {
    const real = this.recorded(kind)
    if (real?.length) return index === undefined ? this.choose(kind, real) : real[index % real.length]
    let bank = this.banks[kind]
    if (!bank) bank = this.banks[kind] = []
    if (bank.length === 0) bank.push(this.render(kind, 0))
    const spec = BANKS[kind]
    if (bank.length < spec.cap && !this.jobs.includes(kind)) this.jobs.push(kind)
    if (index !== undefined) return bank[index % bank.length]
    return this.choose(kind, bank)
  }
  private recorded(kind: Kind) {
    const name = RECORDED[kind]
    return name && this.recordings.takes(name)
  }
  /** Any take but the ones heard last. */
  private choose(kind: Kind | Shot, bank: AudioBuffer[]): AudioBuffer {
    const bag = this.bags.get(kind) ?? new Takes()
    this.bags.set(kind, bag)
    return bag.pick(bank)
  }
  /** One recorded sound on the channel of a voice; returns its end, or `at` while it is missing. */
  private play(voice: Voice, name: Shot, at: number, gain: number, rate = 1, spread?: number): number {
    const takes = this.recordings.takes(name)
    return takes?.length ? this.shot(voice, this.choose(name, takes), at, gain, rate, spread) : at
  }

  /** Ersetzt mit Wahrscheinlichkeit `p` später einen Klang der Art durch einen frisch erzeugten. */
  private refresh(kind: Kind, p: number): void {
    if (chance(p) && !this.recorded(kind) && !this.jobs.includes(kind)) this.jobs.push(kind)
  }

  /** Höchstens ein Stück Klangerzeugung je Aufruf, damit kein Bild ruckelt. */
  private work(): void {
    if (this.task) return this.advance()
    const kind = this.jobs.shift()
    if (!kind) return
    if (kind !== 'pipe' && this.recorded(kind)) return this.work()
    if (kind === 'pipe') {
      const missing = this.pipes.findIndex(pipe => !pipe)
      if (missing < 0) return this.work()
      this.pipes[missing] = toBuffer(this.ctx, renderPipe(PIPE_BASES[missing]), VOICE_RATE)
      if (this.pipes.some(pipe => !pipe)) this.jobs.unshift('pipe')
      return
    }
    const bank = (this.banks[kind] ??= [])
    let index = bank.length
    if (index >= BANKS[kind].cap) {
      // Vorrat voll: einen Klang durch einen frischen ersetzen.
      index = Math.floor(Math.random() * bank.length)
    }
    const result = BANKS[kind].render(this.timbre, index)
    if (result instanceof Float32Array) this.place(kind, index, result)
    else {
      this.task = { kind, index, steps: result }
      this.advance()
    }
  }

  /** Führt eine stückweise Klangerzeugung einen Schritt weiter. */
  private advance(): void {
    const task = this.task
    if (!task) return
    const step = task.steps.next()
    if (!step.done) return
    this.task = null
    this.place(task.kind, task.index, step.value)
  }

  private place(kind: Kind, index: number, data: Float32Array): void {
    const bank = (this.banks[kind] ??= [])
    const buffer = toBuffer(this.ctx, data, BANKS[kind].rate)
    if (index < bank.length) bank[index] = buffer
    else if (bank.length < BANKS[kind].cap) bank.push(buffer)
  }

  /** Sofortige Erzeugung, nur wenn eine Szene einen noch leeren Vorrat braucht. */
  private render(kind: Kind, index: number): AudioBuffer {
    const spec = BANKS[kind]
    return toBuffer(this.ctx, complete(spec.render(this.timbre, index)), spec.rate)
  }

  private pipe(midi: number): { buffer: AudioBuffer; rate: number } {
    let best = 0
    PIPE_BASES.forEach((base, i) => {
      if (Math.abs(midi - base) < Math.abs(midi - PIPE_BASES[best])) best = i
    })
    const buffer = (this.pipes[best] ??= toBuffer(this.ctx, renderPipe(PIPE_BASES[best]), VOICE_RATE))
    return { buffer, rate: 2 ** ((midi - PIPE_BASES[best]) / 12) }
  }

  // ——— Wiedergabe ———

  /** Spielt einen Klang einmal auf dem Kanal der Stimme; liefert das Ende. */
  private shot(
    voice: Voice,
    buffer: AudioBuffer,
    at: number,
    gain: number,
    rate = 1,
    spread?: number,
    music = false
  ): number {
    const { ctx } = this
    const source = new AudioBufferSourceNode(ctx, { buffer, playbackRate: rate })
    const level = new GainNode(ctx, { gain })
    source.connect(level)
    const end = at + buffer.duration / rate
    let panner: StereoPannerNode | null = null
    if (music) level.connect(this.music)
    else {
      const target = this.target(voice)
      target.hold(end)
      // A placed voice is one point; a spread only widens the old stereo channels.
      if (spread !== undefined && !this.space) {
        panner = new StereoPannerNode(ctx, { pan: clamp(spread, -1, 1) })
        level.connect(panner).connect(target.input)
      } else level.connect(target.input)
    }
    this.track(source, level, panner)
    source.start(at)
    return end
  }

  /** Ein Ton mit eigener Dauer und weichem Ein- und Absetzen, etwa für die Flöte. */
  private note(voice: Voice, buffer: AudioBuffer, at: number, length: number, gain: number, rate = 1): void {
    const { ctx } = this
    const source = new AudioBufferSourceNode(ctx, { buffer, playbackRate: rate })
    const level = new GainNode(ctx, { gain: 0 })
    const hold = Math.max(at + 0.03, at + length - 0.04)
    level.gain.setValueAtTime(0, at)
    level.gain.linearRampToValueAtTime(gain, at + 0.018)
    level.gain.setValueAtTime(gain, hold)
    level.gain.linearRampToValueAtTime(0, hold + 0.05)
    if (voice === 'fest') source.connect(level).connect(this.music)
    else {
      const target = this.target(voice)
      target.hold(hold + 0.06)
      source.connect(level).connect(target.input)
    }
    this.track(source, level, null)
    source.start(at)
    source.stop(hold + 0.06)
  }

  /** Eine Schleife mit Ein- und Ausblenden, etwa das Mahlen der Steine. */
  private bed(voice: Voice, buffer: AudioBuffer, at: number, length: number, gain: number, rate: number): void {
    const { ctx } = this
    const source = new AudioBufferSourceNode(ctx, { buffer, playbackRate: rate, loop: true })
    const level = new GainNode(ctx, { gain: 0 })
    const fade = Math.min(2, length / 3)
    level.gain.setValueAtTime(0, at)
    level.gain.linearRampToValueAtTime(gain, at + fade)
    level.gain.setValueAtTime(gain, at + length - fade)
    level.gain.linearRampToValueAtTime(0, at + length)
    const target = this.target(voice)
    target.hold(at + length + 0.02)
    source.connect(level).connect(target.input)
    this.track(source, level, null)
    source.start(at, random(0, buffer.duration))
    source.stop(at + length + 0.02)
  }

  private target(voice: Voice): Emitter {
    const state = this.voices[voice]
    return (this.channels[voice] ?? this.channel(voice, this.space ? state.level : state.gain, state.pan)).emitter
  }

  private track(source: AudioScheduledSourceNode, level: GainNode, panner: StereoPannerNode | null): void {
    this.sources.add(source)
    source.onended = () => {
      this.sources.delete(source)
      level.disconnect()
      panner?.disconnect()
    }
  }

  private strike(big: boolean, at: number, gain: number, side: number): void {
    const buffer = this.take(big ? 'bellBig' : 'bellSmall', side)
    // Eine Glocke ändert ihre Tonhöhe nicht; nur ein Hauch Abweichung je Schlag.
    this.shot('bell', buffer, at, LEVEL.bell * gain * (big ? 1 : 0.7), random(0.999, 1.001))
  }

  // ——— Szenen ———

  /** Ein bis vier Leute rufen, plaudern oder lachen, teils einander antwortend oder ins Wort fallend. */
  private market(start: number): number {
    const people = 1 + (chance(0.5) ? 1 : 0) + (chance(0.25) ? 1 : 0) + (chance(0.1) ? 1 : 0)
    let at = start
    let end = start
    for (let i = 0; i < people; i++) {
      const buffer = this.take('voice')
      const finish = this.shot(
        'market',
        buffer,
        at,
        LEVEL.voice * random(0.55, 1),
        random(0.96, 1.04),
        random(-0.4, 0.4)
      )
      end = Math.max(end, finish)
      at = chance(0.3) ? at + random(0.15, 0.5) : finish + random(0.2, 1)
    }
    this.refresh('voice', 0.6)
    return end
  }

  /** Schläge auf das heiße Eisen, dazwischen helle Taps auf den Amboss; manchmal Blasebalg oder Ablöschen. */
  private forge(start: number): number {
    const beat = this.next('forge', start)
    if (beat) {
      let end = start
      const count = 2 + Math.floor(random(0, 3))
      for (let i = 0; i < count; i++) {
        const at = beat.at + i * beat.every
        if (at > beat.until) return end
        end = this.shot('forge', this.take('heavy'), at, LEVEL.heavy * random(0.8, 1), random(0.995, 1.005))
        // The hammer bounces on the bare anvil while the smith turns the iron.
        if (chance(0.35)) {
          const tap = at + beat.every * random(0.42, 0.5)
          this.shot('forge', this.take('tap'), tap, LEVEL.tap * random(0.5, 0.9), random(0.998, 1.002))
        }
      }
      return beat.at + (count - 0.5) * beat.every
    }
    const { work } = this.voices.forge
    if (work === 'bellows') return this.shot('forge', this.take('bellows'), start, LEVEL.bellows) + 0.5
    if (work === 'quench') return this.shot('forge', this.take('quench'), start, LEVEL.quench) + 2
    let at = start
    let end = start
    if (chance(0.25)) {
      const breaths = 2 + Math.floor(random(0, 2))
      for (let i = 0; i < breaths; i++)
        end = this.shot('forge', this.take('bellows'), at + i * random(1, 1.25), LEVEL.bellows)
      at = end + random(0.6, 1.4)
    }
    const blows = 4 + Math.floor(random(0, 9))
    let interval = random(0.5, 0.68)
    for (let i = 0; i < blows; i++) {
      const strength = (i === 0 ? 0.75 : 1) * random(0.75, 1)
      end = this.shot('forge', this.take('heavy'), at, LEVEL.heavy * strength, random(0.995, 1.005))
      if (chance(0.45)) {
        const tap = at + interval * random(0.38, 0.5)
        end = this.shot('forge', this.take('tap'), tap, LEVEL.tap * random(0.6, 1), random(0.998, 1.002))
        if (chance(0.3)) this.shot('forge', this.take('tap'), tap + interval * 0.22, LEVEL.tap * random(0.35, 0.6))
      }
      interval = clamp(interval * random(0.96, 1.04), 0.45, 0.75)
      at += interval
      if (chance(0.1)) at += random(0.6, 1.4) // das Werkstück wenden
    }
    if (chance(0.2)) end = this.shot('forge', this.take('quench'), at + random(0.6, 1.6), LEVEL.quench)
    this.refresh(pick(['heavy', 'tap'] as const), 0.2)
    return end
  }

  /** The first blow after `start` on the audio clock, if the worker is in view and not too hasty to follow. */
  private next(voice: Life, start: number) {
    const beat = this.voices[voice].beat
    if (!beat || beat.every < 0.3) return null
    const clock = this.ctx.currentTime - performance.now() / 1000
    let at = clock + beat.at / 1000
    while (at < start) at += beat.every
    return { at, every: beat.every, until: beat.until === undefined ? Infinity : clock + beat.until / 1000 }
  }

  /** Axe or pick: a few strokes with the worker, or a short distant series on their own. */
  private blows(voice: Life, start: number, name: Shot, level: number): number {
    if (!this.recordings.takes(name)) return start + 1
    const beat = this.next(voice, start) ?? { at: start, every: random(1.1, 1.5), until: Infinity }
    if (beat.at > beat.until) return start + 0.3
    let count = 2 + Math.floor(random(0, 3))
    if (beat.until < Infinity) count = Math.min(count, 1 + Math.floor((beat.until - beat.at) / beat.every))
    for (let i = 0; i < count; i++)
      this.play(voice, name, beat.at + i * beat.every, level * random(0.75, 1), random(0.96, 1.04))
    if (voice === 'axe' && chance(0.25)) this.play(voice, 'logs', beat.at + count * beat.every, LEVEL.wood)
    return beat.at + (count - 0.5) * beat.every
  }

  private workshop(voice: Workshop, start: number): number {
    let end = start
    const play = (shot: Shot, delay: number, gain: number, rate = 1) => {
      end = Math.max(end, this.play(voice, shot, start + delay, gain * random(0.82, 1), rate * random(0.97, 1.03)))
    }
    switch (voice) {
      case 'mine':
      case 'mason':
      case 'quarry':
        end = this.blows(voice, start, WORK[voice], LEVEL.chisel)
        if (chance(0.32)) play(voice === 'mine' ? 'ore' : 'stone', end - start, 0.059, 0.84)
        break
      case 'powder': {
        const beat = this.next(voice, start) ?? { at: start, every: 0.85 }
        for (let i = 0; i < 3; i++) {
          const at = beat.at - start + i * beat.every
          play('clunk', at, 0.06, 0.72)
          play('knock', at + beat.every * 0.45, 0.036, 0.86)
        }
        break
      }
      case 'kiln':
      case 'camp':
        play('coal', 0, 0.044)
        if (chance(0.6)) play(voice === 'camp' ? 'shield' : 'logs', random(0.6, 1.4), 0.025)
        if (voice === 'camp' && chance(0.15)) play('command', 1.8, 0.035)
        break
      case 'smelter':
        play('bellows', 0, 0.066, 0.68)
        play('bellows', 1.65, 0.049, 0.72)
        if (chance(0.56)) {
          play('pour', 3.1, 0.04, 0.78)
          play('forgeQuench', 3.35, 0.034, 0.81)
        }
        break
      case 'armoury':
        play('grind', 0, 0.04)
        if (chance(0.68)) play('swipe', end - start + 0.24, 0.043)
        break
      case 'drill':
        if (chance(0.29)) play('command', 0, 0.054)
        for (let i = 0; i < 3; i++) {
          const at = 1.1 + i * 0.77
          play('swipe', at - 0.1, 0.028)
          play('thud', at, 0.065)
        }
        break
      case 'bakery':
        play(chance(0.65) ? 'dough' : 'oven', 0, 0.048)
        break
      case 'fisher':
        play('splash', 0, 0.046)
        break
      case 'sawmill':
        play('frameSaw', 0, 0.05)
        break
      case 'brewery':
        play('mash', 0, 0.044, 0.91)
        if (chance(0.52)) play('roll', random(1.3, 2.4), 0.039)
        break
      case 'weaver': {
        const pace = random(0.77, 0.91)
        const rows = chance(0.45) ? 3 : 4
        for (let i = 0; i < rows; i++) play('loom', pace * i, 0.042, i % 2 ? 0.97 : 1.03)
        break
      }
      case 'sheepfold':
        play('flockBell', 0, 0.033, 0.94)
        play('flockBell', random(0.13, 0.36), 0.021, 0.88)
        if (chance(0.72)) play('sheep', random(0.16, 1.05), 0.044)
        break
      case 'tavern':
        play('mugs', 0, 0.038)
        if (chance(0.57)) play('taproom', random(0.03, 0.67), 0.042)
        break
      case 'press':
        play('splash', 0, 0.036, 0.73)
        play('creak', 0.4, 0.042, 0.77)
        break
      case 'tannery':
        play('splash', 0, 0.036)
        play('plane', 1.15, 0.029, 0.74)
        break
      case 'harvest':
        play('knock', 0, 0.023, 0.82)
        play('creak', 0.32, 0.019, 1.25)
        break
      case 'crane':
        play('wheel', 0, 0.055)
        play('creak', 0.53, 0.038, 0.71)
        if (chance(0.5)) play('stone', end - start, 0.06, 0.78)
        break
      case 'march':
        for (const delay of [0, 0.65, 0.99, 1.31, 1.97])
          play('march', delay, delay === 0 || delay === 1.31 ? 0.092 : 0.048, 0.78)
        break
      case 'steps':
        for (let i = 0; i < 5; i++) play('thud', i * 0.37 + random(0, 0.04), 0.021, random(0.75, 0.94))
    }
    return end
  }

  /** Carpenters: what the crew in view does is what is heard. A hammer rings
   * on its visible blows, a saw or an adze while one of them works on the
   * trestle; carrying and climbing are nearly silent. Out of sight, nails go
   * in with three to six blows, in between they saw or plane. */
  private site(start: number): number {
    const { work } = this.voices.site
    const beat = this.next('site', start)
    if (beat) {
      const spread = random(-0.3, 0.3),
        rate = random(0.9, 1.1)
      let at = beat.at,
        count = 0
      const [name, level, pitch] =
        work === 'hew'
          ? (['chop', LEVEL.chop * 0.7, 1.1] as const)
          : work === 'mallet'
            ? (['hammer', LEVEL.hammer * 0.8, 0.72] as const)
            : (['hammer', LEVEL.hammer, 1] as const)
      for (; count < 6 && at < beat.until - beat.every * 0.4; count++, at += beat.every)
        this.play('site', name, at, level * random(0.7, 1), pitch * rate * random(0.985, 1.02), spread)
      return count ? at - beat.every * 0.5 : start + 0.4
    }
    if (work === 'saw') return this.play('site', 'saw', start, LEVEL.saw * random(0.8, 1), random(0.94, 1.04))
    if (work === 'still') {
      if (chance(0.35)) return this.play('site', 'logs', start, LEVEL.wood * random(0.5, 0.8), random(0.9, 1.05))
      return start + random(1, 2.5)
    }
    const kind = Math.random()
    if (kind < 0.3) return this.play('site', 'saw', start, LEVEL.saw * random(0.8, 1), random(0.94, 1.04))
    if (kind < 0.42) return this.play('site', 'plane', start, LEVEL.plane, random(0.95, 1.05))
    if (kind < 0.52) return this.play('site', 'logs', start, LEVEL.wood, random(0.9, 1.05))
    let at = start
    const spread = random(-0.3, 0.3)
    for (let nail = random(0, 2.4) | 0; nail >= 0; nail--) {
      const rate = random(0.9, 1.1),
        pace = random(0.27, 0.42)
      for (let i = 3 + Math.floor(random(0, 4)); i > 0; i--) {
        this.play('site', 'hammer', at, LEVEL.hammer * random(0.65, 1), rate * random(0.985, 1.02), spread)
        at += pace * random(0.95, 1.05)
      }
      at += random(0.6, 1.5)
    }
    return at
  }

  /** Hens talk to themselves. The cock has something to say when the night is nearly over. */
  private yard(start: number): number {
    if (this.night > 0.7) return start + 1
    if (this.night > 0.12 ? chance(0.4) : chance(0.05))
      return this.play(
        'hens',
        'rooster',
        start,
        LEVEL.rooster * random(0.7, 1),
        random(0.94, 1.06),
        random(-0.4, 0.4)
      )
    if (chance(0.07)) return this.play('hens', 'geese', start, LEVEL.goose, random(0.95, 1.05), random(-0.5, 0.5))
    let end = start
    for (let i = 1 + Math.floor(random(0, 3)); i > 0; i--)
      end = this.play(
        'hens',
        'hen',
        end + random(0, 0.8),
        LEVEL.hen * random(0.5, 1),
        random(0.93, 1.1),
        random(-0.5, 0.5)
      )
    return end
  }

  private pasture(start: number): number {
    let end = start
    for (let i = 1 + Math.floor(random(0, 2.6)); i > 0; i--) {
      const level = LEVEL.sheep * random(0.5, 1)
      end = this.play('herd', 'sheep', end + random(0, 1.4), level, random(0.92, 1.08), random(-0.7, 0.7))
    }
    return end
  }

  /** Ein oder mehrere Reiter ziehen vorbei, im Gefecht im Galopp. Als ein Stereoclip gemischt. */
  private hooves(start: number): number {
    const battle = this.battle
    const gait = battle ? pick(['canter', 'gallop'] as const) : chance(0.65) ? 'walk' : 'trot'
    const horses = battle ? 2 + Math.floor(random(0, 2)) : chance(0.25) ? 2 : 1
    const length = battle ? random(3, 5.5) : random(3.5, 7)
    const direction = chance(0.5) ? 1 : -1
    const mix = new Mix(this.ctx, length + 0.4)
    for (let horse = 0; horse < horses; horse++) {
      const stride = GAITS[gait].stride * random(0.94, 1.06)
      const weight = random(0.88, 1.1)
      const offset = random(-0.25, 0.25)
      for (let t = random(0, stride) + horse * random(0.1, 0.4); t < length; t += stride) {
        GAITS[gait].beats.forEach(([beat, accent]) => {
          const at = t + beat * stride + random(-0.012, 0.012)
          if (at >= length) return
          const pass = Math.sin((Math.PI * at) / length) ** 0.8
          const pan = offset + direction * (at / length - 0.5) * 0.5
          mix.add(this.take('hoof'), at, pass * accent * random(0.75, 1), pan, weight * random(0.97, 1.03))
        })
      }
    }
    if (!battle && chance(0.18)) mix.add(this.take('jingle'), random(0.5, length - 0.6), 0.25, 0, random(0.95, 1.05))
    if (chance(battle ? 0.25 : 0.1)) mix.add(this.take('snort'), random(0.3, length - 0.8), 0.4, 0, random(0.9, 1.1))
    this.refresh('hoof', 0.25)
    return this.shot('hooves', mix.finish(), start, LEVEL.hoof)
  }

  /** Flügel rauschen viermal je Umdrehung, Holz knarrt, Zahnräder klopfen, darunter die Mahlsteine. */
  private mill(start: number): number {
    const night = Math.max(0, this.night)
    const period = random(5, 6.5) * (1 + 0.25 * night)
    const turns = 2 + Math.floor(random(0, 3))
    const gust = random(0.6, 1)
    const length = turns * period
    this.bed('mill', this.take('rumble'), start, length + 1, LEVEL.millstone * gust, random(0.5, 0.6))
    for (let turn = 0; turn < turns; turn++) {
      const t0 = start + turn * period
      const swell = Math.sin((Math.PI * (turn + 0.5)) / turns) ** 0.5
      for (let sail = 0; sail < 4; sail++) {
        const at = t0 + (sail * period) / 4 + random(-0.05, 0.05)
        this.shot('mill', this.take('swish'), at, LEVEL.swish * gust * swell * random(0.65, 1), random(0.9, 1.1))
      }
      if (chance(0.65))
        this.shot(
          'mill',
          this.take('creak'),
          t0 + random(0.2, 0.8) * period,
          LEVEL.creak * random(0.5, 1),
          random(0.92, 1.08)
        )
      if (chance(0.15))
        this.shot('mill', this.take('groan'), t0 + random(0.1, 0.6) * period, LEVEL.groan * random(0.6, 1))
      for (let k = 0; k < 3; k++)
        if (chance(0.7))
          this.shot('mill', this.take('knock'), t0 + (k * period) / 3 + random(0, 0.1), LEVEL.knock * random(0.5, 1))
    }
    this.refresh('creak', 0.3)
    return start + length + 1
  }

  /** Ein Spielmann mit Einhandflöte und Trommel spielt einen kurzen Tanz in D-Dorisch. */
  private fest(start: number): number {
    const band = this.dance()
    if (band) {
      const end = this.shot('fest', band, start, LEVEL.band, 1, undefined, true)
      this.shot('fest', this.take('applause'), end - 1.2, LEVEL.applause, random(0.96, 1.04))
      this.shot('fest', this.take('cheer'), end - random(0.4, 0.9), LEVEL.cheer, 1, random(-0.3, 0.3))
      return end + 1
    }
    const tune = composeDance()
    for (const { at, midi, length, accent } of tune.notes) {
      const { buffer, rate } = this.pipe(midi)
      const ring = Math.min(length, buffer.duration / rate - 0.12)
      this.note('fest', buffer, start + at, ring, LEVEL.pipe * accent, rate)
    }
    for (const { at, heavy, accent } of tune.drums) {
      const level = (heavy ? LEVEL.taborBass : LEVEL.taborLight) * accent
      this.shot(
        'fest',
        this.take(heavy ? 'taborBass' : 'taborLight'),
        start + at,
        level,
        random(0.98, 1.02),
        undefined,
        true
      )
    }
    let end = start + tune.length
    if (chance(0.55)) {
      end = this.shot('fest', this.take('applause'), end + 0.1, LEVEL.applause, random(0.95, 1.05))
      if (chance(0.7))
        this.shot(
          'fest',
          this.take('cheer'),
          end - random(1.6, 2.1),
          LEVEL.cheer,
          random(0.97, 1.03),
          random(-0.3, 0.3)
        )
    }
    return end
  }

  /** Ein Karren rumpelt vorbei: Räder, quietschende Achse, gelegentlich ein Schlag, davor ein Zugtier. */
  private cart(start: number): number {
    const length = random(6, 9)
    const direction = chance(0.5) ? 1 : -1
    const mix = new Mix(this.ctx, length + 0.5)
    const pass = (t: number): number => Math.sin((Math.PI * clamp(t, 0, length)) / length) ** 1.2
    const pan = (t: number): number => direction * (t / length - 0.5) * 0.5
    mix.loop(this.take('rumble'), 0, length, 1, random(0.9, 1.1), pass, pan)
    const wheel = random(0.9, 1.2)
    const axle = random(0.94, 1.06)
    for (let t = random(0, wheel); t < length; t += wheel * random(0.98, 1.02))
      if (chance(0.45))
        mix.add(this.take('squeak'), t, 0.3 * pass(t) * random(0.5, 1), pan(t), axle * random(0.99, 1.01))
    for (let i = Math.floor(random(1, 4)); i > 0; i--) {
      const t = random(0.5, length - 0.5)
      mix.add(this.take('clunk'), t, 0.55 * pass(t) * random(0.5, 1), pan(t), random(0.9, 1.1))
    }
    // Ochse oder Pferd im Schritt, tiefer und weicher als die Reiter.
    const stride = random(1.1, 1.3)
    for (let t = random(0, 0.3); t < length; t += stride)
      for (const [beat, accent] of GAITS.walk.beats) {
        const at = t + beat * stride + random(-0.015, 0.015)
        if (at < length)
          mix.add(this.take('hoof'), at, 0.35 * accent * pass(at), pan(at) - 0.1 * direction, random(0.72, 0.8))
      }
    this.refresh('squeak', 0.3)
    return this.shot('cart', mix.finish(), start, LEVEL.cart)
  }
}

// ——— Mischpult für Szenen mit vielen kurzen Klängen ———

/** Mischt Klänge direkt in einen Stereopuffer; spart Dutzende Knoten je Szene. */
class Mix {
  private readonly buffer: AudioBuffer
  private readonly left: Float32Array
  private readonly right: Float32Array

  constructor(ctx: AudioContext, seconds: number) {
    this.buffer = ctx.createBuffer(2, Math.ceil(seconds * MIX_RATE), MIX_RATE)
    this.left = this.buffer.getChannelData(0)
    this.right = this.buffer.getChannelData(1)
  }

  add(clip: AudioBuffer, at: number, gain: number, pan = 0, speed = 1): void {
    const data = clip.getChannelData(0)
    const ratio = (clip.sampleRate * speed) / MIX_RATE
    const start = Math.round(at * MIX_RATE)
    const angle = ((clamp(pan, -1, 1) + 1) * Math.PI) / 4
    const l = gain * Math.cos(angle)
    const r = gain * Math.sin(angle)
    const { left, right } = this
    const count = Math.min(left.length - start, Math.floor((data.length - 1) / ratio))
    for (let i = Math.max(0, -start); i < count; i++) {
      const position = i * ratio
      const index = position | 0
      const value = data[index] + (data[index + 1] - data[index]) * (position - index)
      left[start + i] += value * l
      right[start + i] += value * r
    }
  }

  /** Wiederholt eine Schleife über `length` Sekunden mit wandernder Lautstärke und Richtung. */
  loop(
    clip: AudioBuffer,
    at: number,
    length: number,
    gain: number,
    speed: number,
    shape: (t: number) => number,
    pan: (t: number) => number
  ): void {
    const data = clip.getChannelData(0)
    const size = data.length
    const { left, right } = this
    const ratio = (clip.sampleRate * speed) / MIX_RATE
    const start = Math.max(0, Math.round(at * MIX_RATE))
    const count = Math.min(left.length - start, Math.round(length * MIX_RATE))
    let position = Math.random() * size
    // Lautstärke und Richtung ändern sich langsam; sie werden je 64 Werte neu berechnet.
    for (let chunk = 0; chunk < count; chunk += 64) {
      const t = chunk / MIX_RATE
      const angle = ((clamp(pan(t), -1, 1) + 1) * Math.PI) / 4
      const level = gain * shape(t)
      const l = level * Math.cos(angle)
      const r = level * Math.sin(angle)
      const end = Math.min(count, chunk + 64)
      for (let i = start + chunk; i < start + end; i++) {
        const index = position | 0
        const next = index + 1 < size ? index + 1 : 0
        const value = data[index] + (data[next] - data[index]) * (position - index)
        left[i] += value * l
        right[i] += value * r
        position += ratio
        if (position >= size) position -= size
      }
    }
  }

  finish(): AudioBuffer {
    return this.buffer
  }
}

// ——— Gangarten: Anteil am Schritt und Betonung ———

const GAITS: Record<'walk' | 'trot' | 'canter' | 'gallop', { stride: number; beats: [number, number][] }> = {
  walk: {
    stride: 1.1,
    beats: [
      [0, 1],
      [0.25, 0.7],
      [0.5, 0.9],
      [0.75, 0.65],
    ],
  },
  trot: {
    stride: 0.72,
    beats: [
      [0, 1],
      [0.025, 0.6],
      [0.5, 0.95],
      [0.525, 0.55],
    ],
  },
  canter: {
    stride: 0.66,
    beats: [
      [0, 0.8],
      [0.19, 0.85],
      [0.36, 1],
    ],
  },
  gallop: {
    stride: 0.46,
    beats: [
      [0, 0.75],
      [0.11, 0.85],
      [0.3, 0.9],
      [0.41, 1],
    ],
  },
}

// ——— Festtanz ———

const DORIAN = [0, 2, 3, 5, 7, 9, 10]
/** Stufe 0 ist d'' (MIDI 74); die Weisen bewegen sich zwischen a' und d''', der Lage einer kleinen Einhandflöte. */
const danceMidi = (degree: number): number => 74 + 12 * Math.floor(degree / 7) + DORIAN[mod(degree, 7)]
/** Vier gerenderte Flötentöne; alle anderen entstehen durch höchstens ±2.5 Halbtöne Verschiebung. */
const PIPE_BASES = [70, 75, 80, 85]

interface Tune {
  notes: { at: number; midi: number; length: number; accent: number }[]
  drums: { at: number; heavy: boolean; accent: number }[]
  length: number
}

function chordTone(degree: number, root: number): number {
  return (
    [degree, degree - 1, degree + 1, degree - 2, degree + 2].find(d => [0, 2, 4].includes(mod(d - root, 7))) ?? degree
  )
}

/** Erfindet einen Tanz in der Form AABB: im Zweier- oder Sechsachteltakt, mit Motiv, Sequenz und Kadenz. */
function composeDance(): Tune {
  const triple = chance(0.5)
  const unit = triple ? random(0.19, 0.215) : random(0.21, 0.24)
  const perBar = triple ? 6 : 4
  const cells = triple
    ? [
        [2, 1, 2, 1],
        [2, 1, 2, 1],
        [3, 2, 1],
        [1, 1, 1, 2, 1],
        [2, 1, 3],
        [1, 1, 1, 1, 1, 1],
      ]
    : [
        [1, 1, 1, 1],
        [1, 1, 1, 1],
        [2, 1, 1],
        [1, 1, 2],
        [2, 2],
        [1, 0.5, 0.5, 2],
      ]
  const cadence = triple ? [2, 1, 3] : [1, 1, 2]
  const steps = [-1, -1, 1, 1, 2, -2, 1, -1]

  type Bar = { degree: number; length: number }[]
  const phrase = (roots: number[], low: number, high: number, from: number, last: number): Bar[] => {
    const motif = pick(cells)
    const contour = motif.map(() => pick(steps))
    let degree = from
    return roots.map((root, bar) => {
      const rhythm = bar === 3 ? cadence : bar === 2 ? pick(cells) : motif
      const shape = bar === 2 ? rhythm.map(() => pick(steps)) : contour
      return rhythm.map((length, i) => {
        if (i === 0) degree = chordTone(degree, root)
        else {
          const step = shape[i] ?? pick(steps)
          degree += degree + step > high || degree + step < low ? -step : step
        }
        if (bar === 3 && i === rhythm.length - 1) degree = last
        return { degree, length }
      })
    })
  }
  const rootsA = pick([
    [0, 0, -1, 0],
    [0, -1, 0, 4],
    [0, 2, -1, 0],
  ])
  const rootsB = pick([
    [2, -1, 0, 0],
    [3, 0, -1, 0],
    [2, 3, -1, 0],
  ])
  const a1 = phrase(rootsA, -3, 4, pick([0, 2]), -3)
  const a2 = a1.map((bar, i) => (i === 3 ? bar.map((n, j) => (j === bar.length - 1 ? { ...n, degree: 0 } : n)) : bar))
  const b1 = phrase(rootsB, 0, 7, pick([4, 7]), 4)
  const b2 = b1.map((bar, i) => (i === 3 ? bar.map((n, j) => (j === bar.length - 1 ? { ...n, degree: 0 } : n)) : bar))
  const bars = [...a1, ...a2, ...b1, ...b2]

  const tune: Tune = { notes: [], drums: [], length: 0 }
  const barLength = perBar * unit
  // Ein Takt Trommel allein als Auftakt.
  const lead = barLength
  const drumBar = (t: number, final: boolean): void => {
    tune.drums.push({ at: t, heavy: true, accent: random(0.85, 1) })
    if (final) return
    const light = triple ? [3, 5] : [2, 3]
    tune.drums.push({ at: t + light[0] * unit, heavy: triple && chance(0.3), accent: random(0.7, 0.95) })
    if (chance(0.6)) tune.drums.push({ at: t + light[1] * unit, heavy: false, accent: random(0.5, 0.8) })
  }
  drumBar(0, false)
  bars.forEach((bar, b) => {
    const t0 = lead + b * barLength
    drumBar(t0, b === bars.length - 1)
    let offset = 0
    bar.forEach(({ degree, length }, i) => {
      const at = t0 + offset * unit + random(-0.008, 0.008)
      const final = b === bars.length - 1 && i === bar.length - 1
      const seconds = final ? 1 : length * unit * 0.9
      if (i === 0 && chance(0.12))
        tune.notes.push({ at: at - 0.05, midi: danceMidi(degree + 1), length: 0.045, accent: 0.6 })
      tune.notes.push({ at, midi: danceMidi(degree), length: seconds, accent: (i === 0 ? 1 : 0.82) * random(0.9, 1) })
      offset += length
    })
  })
  tune.length = lead + bars.length * barLength + 0.8
  return tune
}

// ——— Synthese der Klänge ———

/** Stückweise Klangerzeugung: jeder Schritt kostet nur wenige Millisekunden. */
type Steps = Generator<undefined, Float32Array, undefined>

interface BankSpec {
  cap: number
  rate: number
  render: (timbre: Timbre, index: number) => Float32Array | Steps
}

function complete(result: Float32Array | Steps): Float32Array {
  if (result instanceof Float32Array) return result
  for (;;) {
    const step = result.next()
    if (step.done) return step.value
  }
}

const VOICE_KINDS = ['chat', 'chat', 'chat', 'chat', 'call', 'call', 'laugh', 'laugh', 'hum', 'exclaim'] as const

/** Was eine Quelle zuerst braucht; wird gleich beim Auftauchen nach und nach erzeugt. */
const WARM: Partial<Record<Voice, Job[]>> = {
  bell: ['bellBig', 'bellSmall'],
  market: ['voice'],
  forge: ['heavy', 'tap', 'bellows', 'quench'],
  hooves: ['hoof', 'jingle', 'snort'],
  mill: ['rumble', 'swish', 'creak', 'knock', 'groan'],
  fest: ['pipe', 'taborBass', 'taborLight', 'applause', 'cheer'],
  cart: ['rumble', 'squeak', 'clunk', 'hoof'],
  axe: [],
  site: [],
  hens: [],
  herd: [],
}

const BANKS: Record<Kind, BankSpec> = {
  bellBig: { cap: 2, rate: BELL_RATE, render: (_, i) => renderBell(midiFrequency(50), 6, i ? 1.15 : 0.9, 1) },
  bellSmall: { cap: 2, rate: BELL_RATE, render: (_, i) => renderBell(midiFrequency(57), 4.5, i ? 1.15 : 0.9, 0.7) },
  voice: { cap: 10, rate: VOICE_RATE, render: () => renderVoice(pick(VOICE_KINDS)) },
  cheer: { cap: 3, rate: VOICE_RATE, render: () => renderVoice('cheer') },
  heavy: { cap: 4, rate: RATE, render: t => renderAnvil(t.anvil, true) },
  tap: { cap: 3, rate: RATE, render: t => renderAnvil(t.anvil, false) },
  bellows: { cap: 2, rate: LOW_RATE, render: renderBellows },
  quench: { cap: 1, rate: RATE, render: renderQuench },
  hoof: { cap: 6, rate: RATE, render: renderHoof },
  jingle: { cap: 2, rate: RATE, render: renderJingle },
  snort: { cap: 2, rate: RATE, render: renderSnort },
  creak: { cap: 4, rate: LOW_RATE, render: () => renderCreak(false) },
  groan: { cap: 2, rate: LOW_RATE, render: () => renderCreak(true) },
  knock: { cap: 3, rate: RATE, render: renderKnock },
  swish: { cap: 3, rate: LOW_RATE, render: renderSwish },
  rumble: { cap: 1, rate: LOW_RATE, render: renderRumble },
  squeak: { cap: 4, rate: RATE, render: renderSqueak },
  clunk: { cap: 3, rate: RATE, render: renderClunk },
  taborBass: { cap: 2, rate: RATE, render: t => renderTabor(t.tabor, true) },
  taborLight: { cap: 3, rate: RATE, render: t => renderTabor(t.tabor, false) },
  applause: { cap: 1, rate: VOICE_RATE, render: renderApplause },
}

type FilterType = 'lowpass' | 'highpass' | 'bandpass'

/** Biquad nach dem Audio-EQ-Kochbuch für das Rendern der Klänge. */
class Filter {
  private b0 = 0
  private b1 = 0
  private b2 = 0
  private a1 = 0
  private a2 = 0
  private x1 = 0
  private x2 = 0
  private y1 = 0
  private y2 = 0

  constructor(type: FilterType, frequency: number, q: number, rate: number) {
    this.set(type, frequency, q, rate)
  }

  set(type: FilterType, frequency: number, q: number, rate: number): void {
    const w = (2 * Math.PI * clamp(frequency, 10, rate * 0.45)) / rate
    const cos = Math.cos(w)
    const alpha = Math.sin(w) / (2 * q)
    const a0 = 1 + alpha
    let b0: number, b1: number, b2: number
    if (type === 'lowpass') {
      b0 = b2 = (1 - cos) / 2
      b1 = 1 - cos
    } else if (type === 'highpass') {
      b0 = b2 = (1 + cos) / 2
      b1 = -(1 + cos)
    } else {
      b0 = alpha
      b1 = 0
      b2 = -alpha
    }
    this.b0 = b0 / a0
    this.b1 = b1 / a0
    this.b2 = b2 / a0
    this.a1 = (-2 * cos) / a0
    this.a2 = (1 - alpha) / a0
  }

  run(x: number): number {
    const y = this.b0 * x + this.b1 * this.x1 + this.b2 * this.x2 - this.a1 * this.y1 - this.a2 * this.y2
    this.x2 = this.x1
    this.x1 = x
    this.y2 = this.y1
    this.y1 = y
    return y
  }
}

const noise = (): number => Math.random() * 2 - 1

/** Addiert eine gedämpfte Sinusschwingung, rekursiv statt mit Math.sin je Abtastwert. */
function ring(
  data: Float32Array,
  rate: number,
  at: number,
  frequency: number,
  tau: number,
  amp: number,
  attack = 0.002
): void {
  if (frequency <= 0 || frequency >= rate * 0.46 || amp === 0) return
  const start = Math.max(0, Math.floor(at * rate))
  const end = Math.min(data.length, start + Math.ceil(tau * rate * 7))
  const w = (2 * Math.PI * frequency) / rate
  const c = Math.cos(w)
  const s = Math.sin(w)
  const decay = Math.exp(-1 / (tau * rate))
  const phase = Math.random() * 2 * Math.PI
  let x = Math.cos(phase) * amp
  let y = Math.sin(phase) * amp
  const rise = Math.max(1, attack * rate)
  for (let i = start, n = 0; i < end; i++, n++) {
    data[i] += n < rise ? (y * n) / rise : y
    const nx = (x * c - y * s) * decay
    y = (x * s + y * c) * decay
    x = nx
  }
}

/** Gefiltertes Rauschen mit eigener Hüllkurve. */
function hiss(
  data: Float32Array,
  rate: number,
  at: number,
  length: number,
  amp: number,
  filter: Filter | null,
  curve: (p: number) => number = p => (1 - p) ** 2
): void {
  const start = Math.max(0, Math.floor(at * rate))
  const count = Math.min(data.length - start, Math.floor(length * rate))
  for (let i = 0; i < count; i++) {
    const value = filter ? filter.run(noise()) : noise()
    data[start + i] += value * amp * curve(i / count)
  }
}

/** Normiert auf den Spitzenwert, entfernt Gleichanteil und blendet weich aus. */
function finish(data: Float32Array, rate: number, peak = 1, fade = 0.02): Float32Array {
  let mean = 0
  for (const value of data) mean += value
  mean /= data.length || 1
  let max = 1e-6
  for (let i = 0; i < data.length; i++) max = Math.max(max, Math.abs((data[i] -= mean)))
  const fadeIn = Math.max(1, Math.floor(rate * 0.001))
  const fadeOut = Math.max(1, Math.floor(rate * fade))
  const scale = peak / max
  for (let i = 0; i < data.length; i++) {
    data[i] *= scale * Math.min(1, i / fadeIn, (data.length - 1 - i) / fadeOut)
  }
  return data
}

function toBuffer(ctx: AudioContext, data: Float32Array, rate: number): AudioBuffer {
  const buffer = ctx.createBuffer(1, data.length, rate)
  buffer.getChannelData(0).set(data)
  return buffer
}

/**
 * Bronzeglocke mit den Teiltönen einer Moll-Terz-Glocke: Unterton, Prime, kleine Terz, Quinte, Schlagton und
 * darüber. Jeder Teilton ist leicht doppelt und schwebt dadurch; tiefe klingen am längsten.
 */
const BELL_PARTIALS: [ratio: number, amp: number, t60: number][] = [
  [0.5, 0.32, 11],
  [1, 0.32, 7.5],
  [1.183, 0.45, 6.5],
  [1.506, 0.2, 3.4],
  [2, 0.8, 5],
  [2.514, 0.26, 3],
  [2.662, 0.32, 2.8],
  [3.011, 0.32, 2.6],
  [4.166, 0.26, 1.9],
  [5.433, 0.16, 1.4],
  [6.796, 0.11, 1],
  [8.2, 0.06, 0.6],
]

function* renderBell(prime: number, seconds: number, bright: number, sustain: number): Steps {
  const rate = BELL_RATE
  const data = new Float32Array(Math.floor(rate * seconds))
  for (const [ratio, amp, t60] of BELL_PARTIALS) {
    const frequency = prime * ratio * random(0.998, 1.002)
    const split = random(0.15, 1.1) * (ratio < 1.1 ? 0.5 : 1)
    const level = amp * bright ** Math.log2(ratio * 2) * random(0.85, 1.15)
    const tau = (t60 * sustain) / 6.9
    ring(data, rate, 0, frequency - split / 2, tau, level * 0.72, 0.003)
    ring(data, rate, 0, frequency + split / 2, tau * random(0.85, 1), level * 0.28, 0.003)
    yield
  }
  // Anschlag des Klöppels: kurzes metallisches Klirren.
  for (const ratio of [9.3, 11.7, 13.1]) ring(data, rate, 0, prime * ratio, 0.04, 0.06 * bright)
  hiss(data, rate, 0, 0.03, 0.12 * bright, new Filter('bandpass', 1800, 0.9, rate))
  return finish(data, rate, 1, 1.5)
}

// Formanten (F1, F2, F3) in Hz für eine erwachsene Männerstimme.
const VOWELS = {
  a: [750, 1150, 2500],
  e: [480, 1850, 2550],
  i: [300, 2200, 2950],
  o: [500, 850, 2450],
  u: [330, 780, 2300],
  ae: [650, 1650, 2450],
  schwa: [520, 1450, 2450],
  mm: [280, 1050, 2250],
} as const
type Vowel = keyof typeof VOWELS
type Onset = '' | 'h' | 'k' | 't' | 'm' | 'n' | 'l' | 's' | 'w'
/** Art des Einsatzes: 0 frei, 1 Hauch, 2 Verschluss, 3 Zischen, 4 Nasal, 5 Gleitlaut. */
const ONSET_CODE: Record<Onset, number> = { '': 0, h: 1, k: 2, t: 2, s: 3, m: 4, n: 4, l: 5, w: 5 }
const ONSET_FORMANTS: Partial<Record<Onset, readonly number[]>> = {
  m: [270, 1100, 2300],
  n: [270, 1500, 2500],
  l: [360, 1300, 2700],
  w: [300, 700, 2300],
}

interface Syllable {
  vowel: Vowel
  glide?: Vowel
  onset: Onset
  length: number
  /** Tonhöhe am Anfang und Ende in Halbtönen über der Sprechlage. */
  from: number
  to: number
  loud: number
}

type Utterance = 'chat' | 'call' | 'laugh' | 'hum' | 'exclaim' | 'cheer'

function plan(kind: Utterance): Syllable[] {
  const vowels: Vowel[] = ['a', 'e', 'i', 'o', 'u', 'ae', 'schwa', 'schwa', 'a', 'e']
  const onsets: Onset[] = ['', 'h', 'k', 't', 'm', 'n', 'l', 's', 'w', '', 'l', 'n', 'm']
  switch (kind) {
    case 'chat': {
      const count = 2 + Math.floor(random(0, 5))
      const accent = Math.floor(random(0, count))
      const question = chance(0.25)
      let pitch = random(-1, 2)
      return Array.from({ length: count }, (_, i) => {
        pitch += random(-1.5, 1.5)
        const last = i === count - 1
        const from = pitch + (i === accent ? 3 : 0)
        return {
          vowel: pick(vowels),
          onset: i === 0 && chance(0.4) ? '' : pick(onsets),
          length: random(0.1, 0.19) + (last ? 0.08 : 0) + (i === accent ? 0.04 : 0),
          from,
          to: last ? from + (question ? random(2, 4) : -random(2, 4)) : from + random(-1, 1),
          loud: i === accent ? 1 : random(0.65, 0.9),
        }
      })
    }
    case 'call': {
      const rising = chance(0.35)
      return [
        {
          vowel: pick(['e', 'a', 'o'] as const),
          onset: pick(['h', '', 'w'] as const),
          length: 0.14,
          from: 2,
          to: 3,
          loud: 0.75,
        },
        {
          vowel: pick(['o', 'a', 'u', 'e'] as const),
          onset: pick(['', 'h', 'l'] as const),
          length: random(0.38, 0.62),
          from: rising ? 3 : 6,
          to: rising ? 6 : 0,
          loud: 1,
        },
      ]
    }
    case 'laugh': {
      const vowel = pick(['a', 'ae', 'e'] as const)
      const count = 2 + Math.floor(random(0, 3))
      const top = random(4, 7)
      return Array.from({ length: count * 2 - 1 }, (_, i) => {
        const k = i >> 1
        if (i % 2) return { vowel, onset: '' as Onset, length: random(0.04, 0.07), from: 0, to: 0, loud: 0 }
        return {
          vowel,
          onset: 'h' as Onset,
          length: random(0.09, 0.12),
          from: top - k,
          to: top - k - 1,
          loud: 1 - k * 0.12,
        }
      })
    }
    case 'hum':
      return [
        { vowel: 'mm', onset: 'm', length: 0.17, from: 0, to: 0, loud: 0.65 },
        { vowel: 'mm', onset: '', length: 0.06, from: 0, to: 0, loud: 0 },
        { vowel: 'mm', onset: 'h', length: 0.26, from: -1, to: 3, loud: 0.75 },
      ]
    case 'exclaim':
      return chance(0.5)
        ? [
            {
              vowel: pick(['o', 'a', 'ae'] as const),
              onset: pick(['', 'h'] as const),
              length: 0.32,
              from: 5,
              to: -2,
              loud: 1,
            },
          ]
        : [
            { vowel: 'a', onset: '', length: 0.1, from: 2, to: 2, loud: 0.8 },
            { vowel: 'a', onset: 'h', length: 0.24, from: 5, to: 0, loud: 1 },
          ]
    case 'cheer':
      return [
        {
          vowel: pick(['a', 'o'] as const),
          glide: 'i',
          onset: 'h',
          length: random(0.34, 0.45),
          from: 7,
          to: 4,
          loud: 1,
        },
      ]
  }
}

/**
 * Wortlose Stimme nach dem Quelle-Filter-Prinzip: Stimmlippenpulse nach Rosenberg mit leichtem Zittern und
 * Hauch, durch eine Kaskade aus vier Formantresonatoren mit gleitenden Frequenzen.
 */
function* renderVoice(kind: Utterance): Steps {
  const rate = VOICE_RATE
  const speaker = Math.random()
  const [base, scale] =
    speaker < 0.45 ? [random(98, 132), 1] : speaker < 0.85 ? [random(175, 225), 1.16] : [random(245, 300), 1.3]
  const formantScale = scale * random(0.97, 1.03)
  const tense = kind === 'call' || kind === 'cheer'
  const breath = kind === 'laugh' ? 0.3 : kind === 'hum' ? 0.04 : random(0.06, 0.14)
  const lead = Math.floor(0.02 * rate)

  // Silben vorab in Zahlen übersetzen, damit die Schleife darunter flach und schnell bleibt.
  let cursor = lead
  const segments = plan(kind).map(syllable => {
    const count = Math.floor(syllable.length * rate)
    const code = ONSET_CODE[syllable.onset]
    const vowel = VOWELS[syllable.vowel].map(f => f * formantScale)
    const segment = {
      start: cursor,
      count,
      code,
      onset: Math.floor((code === 3 ? 0.09 : code === 2 ? 0.05 : 0.065) * rate),
      vowel,
      glide: syllable.glide ? VOWELS[syllable.glide].map(f => f * formantScale) : vowel,
      consonant: (ONSET_FORMANTS[syllable.onset] ?? VOWELS[syllable.vowel]).map(f => f * formantScale),
      hum: syllable.vowel === 'mm' ? 0.55 : 1,
      from: syllable.from,
      to: syllable.to,
      loud: syllable.loud,
      burst: syllable.onset === 'k' ? random(1800, 2500) : random(3400, 4400),
    }
    cursor += count
    return segment
  })
  const total = (cursor - lead) / rate
  const data = new Float32Array(cursor + Math.floor(0.13 * rate))

  const radii = [80, 110, 150, 250].map(bandwidth => Math.exp((-Math.PI * bandwidth * (1 + breath)) / rate))
  const formants = [...segments[0].vowel, 3500 * formantScale]
  const ya = new Float64Array(4)
  const yb = new Float64Array(4)
  const ca = new Float64Array(4)
  const cb = new Float64Array(4)
  const cc = new Float64Array(4)
  const burstFilter = new Filter('bandpass', segments[0].burst, 1.2, rate)
  const hissFilter = new Filter('highpass', 4200, 0.7, rate)
  const open = tense ? 0.35 : 0.45
  const close = 0.16
  let phase = 0
  let pulse = 0
  let pitch = segments[0].from
  let amp = 0
  let wobble = 0
  let f0 = base
  let index = 0
  let segment = segments[0]
  for (let n = lead; n < cursor; n++) {
    if ((n & 2047) === 0) yield
    if (n >= segment.start + segment.count) {
      segment = segments[++index]
      if (segment.code === 2) burstFilter.set('bandpass', segment.burst, 1.2, rate)
    }
    const i = n - segment.start
    const p = i / segment.count
    const inOnset = segment.code !== 0 && i < segment.onset
    if (n % 16 === 0) {
      // Zielformanten: Konsonant am Anfang, dann Vokal, beim Diphthong gleitend.
      const target = inOnset ? segment.consonant : p > 0.4 ? segment.glide : segment.vowel
      for (let k = 0; k < 4; k++) {
        const goal = k < 3 ? target[k] : 3500 * formantScale
        formants[k] += (goal - formants[k]) * 0.16
        const r = radii[k]
        cb[k] = 2 * r * Math.cos((2 * Math.PI * Math.min(formants[k], rate * 0.45)) / rate)
        cc[k] = -r * r
        ca[k] = 1 - cb[k] - cc[k]
      }
    }
    // Lautstärke: Konsonanten formen den Einsatz, Ende sanft.
    let voicing = segment.loud * segment.hum * Math.min(1, (segment.count - i) / (0.035 * rate))
    let aspiration = breath
    let extra = 0
    if (inOnset) {
      const q = i / segment.onset
      switch (segment.code) {
        case 1: // h
          aspiration += 0.6 * (1 - q)
          voicing *= Math.max(0, q * 1.6 - 0.6)
          break
        case 2: // k, t
          voicing *= q > 0.85 ? (q - 0.85) / 0.15 : 0
          if (q > 0.6 && q < 0.8) extra = burstFilter.run(noise()) * 0.5 * segment.loud
          if (q >= 0.8) aspiration += 0.4
          break
        case 3: // s
          voicing *= q > 0.9 ? (q - 0.9) / 0.1 : 0
          extra = hissFilter.run(noise()) * 0.14 * Math.sin(Math.PI * Math.min(1, q * 1.1)) * segment.loud
          break
        case 4: // m, n
          voicing *= 0.5
          break
        default:
          voicing *= 0.8
      }
    }
    amp += (voicing - amp) * 0.01
    if (n % 8 === 0) {
      // Tonhöhe: Silbenverlauf, Absinken über die Äußerung, Vibrato und Zittern.
      const semis = segment.from + (segment.to - segment.from) * p - (2 * (n - lead)) / rate / Math.max(total, 0.3)
      pitch += (semis - pitch) * 0.032
      wobble += (noise() * 0.5 - wobble) * 0.016
      f0 = base * 2 ** (pitch / 12) * (1 + 0.006 * Math.sin((2 * Math.PI * 5.5 * n) / rate) + 0.012 * wobble)
    }
    phase += f0 / rate
    if (phase >= 1) phase -= 1
    const glottis =
      phase < open
        ? 0.5 * (1 - Math.cos((Math.PI * phase) / open))
        : phase < open + close
          ? Math.cos((Math.PI * (phase - open)) / (2 * close))
          : 0
    const source = (glottis - pulse) * (rate / f0) * 0.05
    pulse = glottis
    let x = source * amp + noise() * aspiration * (0.3 + glottis) * Math.max(amp, inOnset ? 0.5 : 0) * 0.35
    for (let k = 0; k < 4; k++) {
      const y = ca[k] * x + cb[k] * ya[k] + cc[k] * yb[k]
      yb[k] = ya[k]
      ya[k] = y
      x = y
    }
    data[n] = x + extra
  }
  // Höhen leicht abrunden; ferne Stimmen tragen wenig Zischlaute.
  const soften = new Filter('lowpass', 3800, 0.7, rate)
  const dc = new Filter('highpass', 70, 0.7, rate)
  for (let i = 0; i < data.length; i++) data[i] = soften.run(dc.run(data[i]))
  return finish(data, rate, 1, 0.04)
}

/** Amboss: Schläge aufs heiße Eisen klingen dumpf und kurz, Taps auf die freie Bahn hell und lang. */
function renderAnvil(anvil: number, heavy: boolean): Float32Array {
  const rate = RATE
  const data = new Float32Array(Math.floor(rate * (heavy ? 0.7 : 0.95)))
  const partials: [number, number, number][] = [
    [1, 1, 0.42],
    [2.31, 0.55, 0.28],
    [3.88, 0.5, 0.17],
    [5.37, 0.3, 0.11],
    [6.92, 0.22, 0.08],
  ]
  for (const [ratio, amp, tau] of partials) {
    const f = anvil * ratio * random(0.996, 1.004)
    ring(
      data,
      rate,
      0.001,
      f,
      tau * (heavy ? 0.3 : 1) * random(0.85, 1.15),
      amp * (heavy ? 0.35 : 1) * random(0.6, 1.2)
    )
  }
  if (heavy) {
    ring(data, rate, 0, random(150, 190), 0.03, 1.2)
    ring(data, rate, 0, random(320, 380), 0.02, 0.5)
    hiss(data, rate, 0, 0.025, 0.7, new Filter('lowpass', 1200, 0.7, rate))
  }
  hiss(data, rate, 0, 0.005, heavy ? 0.6 : 0.35, new Filter('bandpass', 3500, 0.8, rate))
  return finish(data, rate, heavy ? 1 : 0.85, 0.08)
}

function renderBellows(): Float32Array {
  const rate = LOW_RATE
  const data = new Float32Array(Math.floor(rate * 0.95))
  hiss(data, rate, 0, 0.95, 1, new Filter('lowpass', random(380, 560), 0.8, rate), p => Math.sin(Math.PI * p) ** 2)
  ring(data, rate, 0.02, random(180, 240), 0.02, 0.08)
  return finish(data, rate, 1)
}

function renderQuench(): Float32Array {
  const rate = RATE
  const data = new Float32Array(Math.floor(rate * 1.5))
  const filter = new Filter('highpass', 2500, 0.7, rate)
  hiss(data, rate, 0, 1.5, 0.8, filter, p => Math.min(1, p * 60) * Math.exp(-p * 4))
  // Knistern und Blubbern des Wassers.
  for (let i = 0; i < 90; i++) {
    const at = random(0, 1.4) ** 1.6
    ring(data, rate, at, random(700, 2400), 0.006, random(0.1, 0.4) * Math.exp(-at * 2))
  }
  return finish(data, rate, 0.8, 0.3)
}

/** Ein Huf: dumpfer Aufprall, Erde und je nach Boden ein kleines Klicken. */
function renderHoof(): Float32Array {
  const rate = RATE
  const data = new Float32Array(Math.floor(rate * 0.16))
  const f = random(85, 130)
  ring(data, rate, 0, f, 0.025, 1)
  ring(data, rate, 0, f * random(2.1, 2.5), 0.012, 0.4)
  hiss(data, rate, 0, 0.03, 0.6, new Filter('lowpass', random(500, 800), 0.7, rate))
  hiss(data, rate, 0.002, 0.008, random(0.15, 0.5), new Filter('bandpass', random(1500, 2600), 1.2, rate))
  return finish(data, rate, 1)
}

function renderJingle(): Float32Array {
  const rate = RATE
  const data = new Float32Array(Math.floor(rate * 0.45))
  for (let i = 4 + Math.floor(random(0, 4)); i > 0; i--)
    ring(data, rate, random(0, 0.28), random(3200, 5200), random(0.03, 0.06), random(0.2, 0.5))
  return finish(data, rate, 0.6, 0.05)
}

function renderSnort(): Float32Array {
  const rate = RATE
  const data = new Float32Array(Math.floor(rate * 0.6))
  const flutter = random(24, 34)
  const filter = new Filter('bandpass', random(550, 800), 1.4, rate)
  hiss(
    data,
    rate,
    0,
    0.6,
    1,
    filter,
    p => Math.sin(Math.PI * p) ** 0.7 * (0.55 + 0.45 * Math.sin(2 * Math.PI * flutter * p * 0.6))
  )
  return finish(data, rate, 0.7, 0.1)
}

/**
 * Knarrendes Holz als Haftgleiten: eine Folge kleiner Rucke mit wandernder Rate durch Holzresonanzen.
 * `low` ergibt ein tiefes Ächzen des Mühlenkörpers.
 */
function renderCreak(low: boolean): Float32Array {
  const rate = LOW_RATE
  const seconds = low ? random(1, 1.5) : random(0.35, 0.8)
  const data = new Float32Array(Math.floor(rate * seconds))
  const bodies = (low ? [180, 450, 900] : [420, 980, 1900]).map(
    (f, i) => new Filter('bandpass', f * random(0.9, 1.1), [6, 8, 9][i], rate)
  )
  const [r0, r1] = low ? [random(12, 16), random(24, 32)] : [random(30, 45), random(70, 110)]
  let phase = 0
  for (let i = 0; i < data.length; i++) {
    const p = i / data.length
    phase += (r0 + (r1 - r0) * Math.sin(Math.PI * p)) / rate
    let kick = 0
    if (phase >= 1) {
      phase -= 1
      kick = Math.sin(Math.PI * p) ** 0.6 * random(0.5, 1)
    }
    const x = kick + noise() * 0.01
    data[i] = bodies[0].run(x) + 0.7 * bodies[1].run(x) + 0.4 * bodies[2].run(x)
  }
  return finish(data, rate, 1, 0.05)
}

function renderKnock(): Float32Array {
  const rate = RATE
  const data = new Float32Array(Math.floor(rate * 0.16))
  const f = random(220, 300)
  ring(data, rate, 0, f, 0.03, 1)
  ring(data, rate, 0, f * 2.6, 0.015, 0.5)
  ring(data, rate, 0, f * 4.1, 0.01, 0.3)
  hiss(data, rate, 0, 0.004, 0.3, new Filter('bandpass', 1500, 1, rate))
  return finish(data, rate, 1)
}

/** Ein Mühlenflügel streicht vorbei: Rauschen, dessen Band auf- und absteigt. */
function renderSwish(): Float32Array {
  const rate = LOW_RATE
  const data = new Float32Array(Math.floor(rate * 1.1))
  const filter = new Filter('bandpass', 300, 1.2, rate)
  const top = random(550, 800)
  const peak = random(0.4, 0.5)
  for (let i = 0; i < data.length; i++) {
    const p = i / data.length
    const shape = p < peak ? p / peak : (1 - p) / (1 - peak)
    if (i % 32 === 0) filter.set('bandpass', 280 + (top - 280) * shape, 1.2, rate)
    data[i] = filter.run(noise()) * shape ** 2
  }
  return finish(data, rate, 1, 0.1)
}

/** Zwei Sekunden Rollgeräusch als nahtlose Schleife: Rumpeln, kleine Stöße und Knirschen. */
function renderRumble(): Float32Array {
  const rate = LOW_RATE
  const length = rate * 2
  const tail = Math.floor(rate * 0.15)
  const tmp = new Float32Array(length + tail)
  const a = new Filter('lowpass', 170, 0.7, rate)
  const b = new Filter('lowpass', 170, 0.7, rate)
  for (let i = 0; i < tmp.length; i++) tmp[i] = b.run(a.run(noise())) * 4
  for (let i = 0; i < 26; i++) ring(tmp, rate, random(0, 2), random(60, 110), 0.04, random(0.2, 0.8))
  for (let i = 0; i < 110; i++)
    hiss(
      tmp,
      rate,
      random(0, 2.1),
      random(0.003, 0.008),
      random(0.1, 0.3),
      new Filter('bandpass', random(900, 1600), 1, rate)
    )
  const data = new Float32Array(length)
  for (let i = 0; i < length; i++) {
    if (i < tail) {
      const w = (Math.PI / 2) * (i / tail)
      data[i] = tmp[i] * Math.sin(w) + tmp[length + i] * Math.cos(w)
    } else data[i] = tmp[i]
  }
  let max = 1e-6
  for (const value of data) max = Math.max(max, Math.abs(value))
  return data.map(value => value / max)
}

function renderSqueak(): Float32Array {
  const rate = RATE
  const seconds = random(0.12, 0.28)
  const data = new Float32Array(Math.floor(rate * seconds))
  const f0 = random(520, 820)
  const wobble = random(7, 11)
  let phase = 0
  for (let i = 0; i < data.length; i++) {
    const t = i / rate
    phase += (f0 * (1 + 0.03 * Math.sin(2 * Math.PI * wobble * t) + 0.04 * (t / seconds))) / rate
    const env = Math.min(1, t / 0.03, (seconds - t) / 0.05)
    data[i] =
      env *
      (Math.sin(2 * Math.PI * phase) + 0.4 * Math.sin(4 * Math.PI * phase) + 0.15 * Math.sin(6 * Math.PI * phase))
  }
  return finish(data, rate, 1)
}

function renderClunk(): Float32Array {
  const rate = RATE
  const data = new Float32Array(Math.floor(rate * 0.25))
  for (let i = 2 + Math.floor(random(0, 2)); i > 0; i--) {
    const at = random(0, 0.04)
    const f = random(140, 350)
    ring(data, rate, at, f, 0.04, random(0.5, 1))
    ring(data, rate, at, f * random(2.2, 2.8), 0.015, 0.3)
  }
  hiss(data, rate, 0, 0.03, 0.4, new Filter('lowpass', 900, 0.7, rate))
  return finish(data, rate, 1)
}

/** Kleine Trommel mit Schnarrsaite, wie sie der Spielmann mit einer Hand schlägt. */
function renderTabor(f: number, heavy: boolean): Float32Array {
  const rate = RATE
  const data = new Float32Array(Math.floor(rate * 0.5))
  const modes: [number, number, number][] = [
    [1, 1, 0.18],
    [1.59, 0.5, 0.1],
    [2.14, 0.35, 0.08],
    [2.3, 0.3, 0.07],
    [2.65, 0.2, 0.05],
  ]
  for (const [ratio, amp, tau] of modes)
    ring(data, rate, 0, f * ratio * random(0.99, 1.01), tau * (heavy ? 1 : 0.6), amp * (heavy ? 1 : 0.45))
  hiss(data, rate, 0.002, 0.25, heavy ? 0.3 : 0.4, new Filter('bandpass', 3000, 0.7, rate), p => Math.exp(-p * 5))
  hiss(data, rate, 0, 0.004, 0.4, new Filter('bandpass', 2000, 1, rate))
  return finish(data, rate, heavy ? 1 : 0.8, 0.08)
}

function renderApplause(): Float32Array {
  const rate = VOICE_RATE
  const data = new Float32Array(Math.floor(rate * 2.4))
  for (let person = 0; person < 5; person++) {
    const speed = random(3.5, 5)
    const level = random(0.5, 1)
    const until = random(1.4, 2.2)
    const color = random(800, 2000)
    for (let t = random(0, 0.4); t < until; t += (1 / speed) * random(0.92, 1.08))
      hiss(
        data,
        rate,
        t,
        0.02,
        level * random(0.6, 1) * Math.min(1, (until - t) * 1.5),
        new Filter('bandpass', color, 1.4, rate),
        p => (1 - p) ** 3
      )
  }
  return finish(data, rate, 1, 0.3)
}

/** Einhandflöte: kräftiger Grundton, wenig Obertöne, Atemrauschen, Vorschlaggeräusch und spätes Vibrato. */
function renderPipe(midi: number): Float32Array {
  const rate = VOICE_RATE
  const f = midiFrequency(midi)
  const data = new Float32Array(Math.floor(rate * 1.2))
  const harmonics = [1, 0.22, 0.1, 0.05, 0.025]
  const breathFilter = new Filter('bandpass', f * 2, 2, rate)
  const chiffFilter = new Filter('bandpass', f * 3, 1.2, rate)
  const vibratoPhase = random(0, 2 * Math.PI)
  let phase = 0
  for (let i = 0; i < data.length; i++) {
    const t = i / rate
    const vibrato = 0.0035 * clamp((t - 0.18) / 0.3, 0, 1) * Math.sin(2 * Math.PI * 5.3 * t + vibratoPhase)
    phase += (f * (1 + vibrato - 0.012 * Math.exp(-t / 0.025))) / rate
    let tone = 0
    for (let k = 0; k < harmonics.length; k++) tone += harmonics[k] * Math.sin(2 * Math.PI * (k + 1) * phase)
    const env = (1 - Math.exp(-t / 0.012)) * (1 + 0.03 * Math.sin(2 * Math.PI * 0.9 * t))
    data[i] = env * tone + breathFilter.run(noise()) * 0.05 + chiffFilter.run(noise()) * 0.3 * Math.exp(-t / 0.02)
  }
  return finish(data, rate, 1, 0.15)
}
