/** Klangkulisse von Auenwacht: Aufnahmen, eine eigene Partitur und gesprochene Zeilen. Alles davon lädt erst,
 * wenn es gebraucht wird; bis dahin und ohne Netz springen im Browser erzeugte Klänge ein. */

import type { State, Point, Arm } from './state'
import { Ambience } from './ambience'
import { mischief, weapon, type Surroundings } from './hearing'
import { Recordings, type Shot } from './recordings'
import { Score } from './score'
import { Soundings, type Near } from './soundings'
import { Speech, type Manner } from './speech'
import { Space, relate, type Stance } from './space'

export interface Mix {
  land: number
  song: number
  signals: number
  voices: number
}
export const levels: Mix = { land: 85, song: 65, signals: 80, voices: 85 }

export type Cue =
  | 'quench'
  | 'barrel'
  | 'alarmdog'
  | 'leaf'
  | 'letter'
  | 'click'
  | 'build'
  | 'ready'
  | 'trade'
  | 'warning'
  | 'storm'
  | 'bow'
  | 'hit'
  | 'win'
  | 'lose'

type Sound = [at: number, from: number, to: number, decay: number, gain: number, attack?: number]
interface CueSound {
  /** Mindestabstand in Sekunden, damit Gefechte nicht zur Lärmwand werden. */
  gap: number
  tones?: Sound[]
  puffs?: Sound[]
  /** MIDI-Töne der Zupfsaite im Abstand `spacing`. */
  plucks?: number[]
  spacing?: number
}

const CUES: Record<Cue, CueSound> = {
  quench: { gap: 0.45 },
  barrel: { gap: 0.65 },
  alarmdog: { gap: 3 },
  click: { gap: 0.05, tones: [[0, 520, 330, 0.05, 0.07]], puffs: [[0, 1400, 900, 0.025, 0.05]] },
  build: {
    // drei ungleiche Hammerschläge
    gap: 0.25,
    tones: [
      [0, 270, 190, 0.09, 0.13],
      [0.17, 292, 190, 0.09, 0.11],
      [0.36, 314, 190, 0.09, 0.09],
    ],
    puffs: [
      [0, 1900, 1100, 0.035, 0.09],
      [0.17, 1900, 1100, 0.035, 0.08],
      [0.36, 1900, 1100, 0.035, 0.07],
    ],
  },
  // Ein Rascheln und drei helle Töne: die Linde treibt aus.
  leaf: {
    gap: 1.2,
    puffs: [
      [0, 3200, 2100, 0.22, 0.05],
      [0.12, 4100, 2600, 0.26, 0.04],
    ],
    plucks: [74, 78, 81],
    spacing: 0.16,
  },
  // Der Stempel fällt ins Wachs.
  letter: {
    gap: 1.2,
    tones: [[0, 150, 70, 0.16, 0.2]],
    puffs: [[0, 700, 300, 0.09, 0.12]],
    plucks: [62, 69, 74],
    spacing: 0.2,
  },
  ready: { gap: 0.4, plucks: [69, 74, 78], spacing: 0.13 },
  trade: {
    // zwei Münzen
    gap: 0.3,
    tones: [
      [0, 2350, 2350, 0.16, 0.022],
      [0, 3790, 3790, 0.09, 0.012],
      [0.09, 2770, 2770, 0.16, 0.022],
      [0.09, 4460, 4460, 0.09, 0.012],
    ],
  },
  warning: {
    gap: 2.5,
    tones: [
      [0, 145, 147, 0.42, 0.09, 0.09],
      [0.42, 217, 220, 0.75, 0.09, 0.09],
    ],
  }, // fernes Horn
  storm: { gap: 20, tones: [[0, 62, 40, 2.4, 0.1, 0.3]], puffs: [[0, 240, 90, 2.2, 0.08]] },
  bow: { gap: 0.11, tones: [[0, 200, 120, 0.09, 0.08]], puffs: [[0.015, 2600, 900, 0.14, 0.06]] },
  hit: { gap: 0.09, tones: [[0, 150, 70, 0.12, 0.16]], puffs: [[0, 900, 350, 0.07, 0.13]] },
  win: { gap: 3, plucks: [50, 57, 62, 66, 69, 74, 78], spacing: 0.14 },
  lose: { gap: 3, plucks: [65, 64, 60, 57, 50], spacing: 0.34 },
}

/** Aufnahmen für dieselben Anlässe: Klang, Lautstärke, Einsätze in Sekunden. */
const STRUCK: Partial<Record<Cue, { shots: Shot[]; gain: number; at?: number[] }>> = {
  leaf: { shots: ['leaf'], gain: 0.118 },
  letter: { shots: ['letter'], gain: 0.163 },
  quench: { shots: ['quench'], gain: 0.145 },
  barrel: { shots: ['barrel'], gain: 0.14 },
  alarmdog: { shots: ['alarmdog'], gain: 0.128 },
  click: { shots: ['tap'], gain: 0.075 },
  build: { shots: ['hammer'], gain: 0.11, at: [0, 0.21, 0.4] },
  warning: { shots: ['horn'], gain: 0.2 },
  storm: { shots: ['thunder'], gain: 0.06 },
  bow: { shots: ['arrow'], gain: 0.07 },
  hit: { shots: ['sword', 'sword', 'thud'], gain: 0.1 },
}
/** How much a sound counts against others at the same loudness when the cap is full. */
const WEIGHT: Partial<Record<Shot, number>> = { shot: 2.5, stone: 2.2, horn: 2, thunder: 2, bolt: 1.5, boltHit: 1.5 }
/** Vieh antwortet mit einer Aufnahme: Name, Lautstärke, Tonhöhe. */
const CALLS: Record<string, [Shot, number, number]> = {
  dog: ['dog', 0.21, 1],
  cat: ['cat', 0.22, 1],
  goat: ['goat', 0.23, 1],
  pig: ['pig', 0.27, 1],
  cow: ['cow', 0.25, 0.97],
  heifer: ['cow', 0.24, 1.14],
  hen: ['hen', 0.3, 1],
  rooster: ['rooster', 0.22, 1],
  goose: ['geese', 0.22, 1],
  sheep: ['sheep', 0.3, 1],
  blackSheep: ['sheep', 0.3, 0.86],
}
const CALM: Surroundings = {
  season: null,
  raid: false,
  feud: false,
  angle: 0.7,
  wood: 0.3,
  lake: false,
  rain: 0,
  snow: 0,
  wind: null,
  height: 0.2,
  winter: false,
}

// Musik in D-Dorisch: Stufe 0 ist d', Akkorde sind über die Stufe ihres Grundtons benannt.
const DORIAN = [0, 2, 3, 5, 7, 9, 10]
const PROGRESSIONS = [
  [0, -1, 2, 0],
  [0, 3, -1, 0],
  [2, -1, 0, 4],
  [0, 2, 3, 4],
  [2, 3, 4, 0],
  [0, 4, -1, 0],
]
/** Notenlängen je Dreiertakt, in Schlägen. */
const RHYTHMS = [
  [1, 1, 1],
  [2, 1],
  [1.5, 0.5, 1],
  [1, 0.5, 0.5, 1],
  [1, 2],
]
/** Die vorgerenderten Klänge sind weich genug für eine halbierte Abtastrate. */
const RATE = 22050

const random = (min: number, max: number): number => min + Math.random() * (max - min)
const pick = <T>(items: readonly T[]): T => items[Math.floor(Math.random() * items.length)]
const clamp01 = (value: number): number => Math.min(1, Math.max(0, value || 0))
const mod = (value: number, size: number): number => ((value % size) + size) % size
const frequency = (midi: number): number => 440 * 2 ** ((midi - 69) / 12)
const degreeToMidi = (degree: number): number => 62 + 12 * Math.floor(degree / 7) + DORIAN[mod(degree, 7)]

export type Graph = ReturnType<typeof createGraph<AudioContext>>

let present: Soundscape | null = null
/** Für alle, die keinen Soundscape zur Hand haben: `void speak('steward_03')`. */
export const speak = (id: string, manner?: Manner): Promise<number> =>
  present?.speak(id, manner) ?? Promise.resolve(0)

export class Soundscape {
  private graph: Graph | null = null
  private sources?: Soundings
  private recordings?: Recordings
  private ambience?: Ambience
  private score?: Score
  private speech?: Speech
  private near: Near = {}
  private localTimer?: number
  private volume: Mix = levels
  private enabled = false
  private musicEnabled = false
  private phones = false
  private disposed = false
  private scene = { river: 0, battle: false, night: 0, feast: false }
  private around = CALM
  private laid = ''
  private applied: typeof this.scene | null = null
  private tickTimer: number | undefined
  private suspendTimer: number | undefined
  private nextBird = 4
  private nextPhrase = 2
  private phraseEnd = 0
  private progression = PROGRESSIONS[0]
  private readonly strings = new Map<number, AudioBuffer>()
  private readonly lastArm = new Map<Arm, number>()
  private readonly lastPrank = new Map<Shot, number>()
  private callUntil = 0
  private readonly lastCue = new Map<Cue, number>()

  /** Aus einer Nutzergeste aufrufen; mehrfache Aufrufe sind unschädlich. */
  unlock(): void {
    if (this.disposed) return
    if (!this.graph) {
      let ctx: AudioContext | undefined
      try {
        ctx = new AudioContext()
        const graph = createGraph(ctx)
        const recordings = (this.recordings = new Recordings(ctx))
        const score = (this.score = new Score(ctx, graph.volume))
        graph.space.phones = this.phones
        this.ambience = new Ambience(ctx, recordings, graph.landscape, graph.village, graph.birdsong, graph.space)
        this.speech = new Speech(ctx, graph.voices, graph.space, (speaking, lord) => this.duck(speaking, lord))
        this.sources = new Soundings(ctx, graph.village, recordings, () => score.dance, graph.musicians, graph.space)
        recordings.family('signals')
        recordings.family('herald')
        recordings.family('siege')
        recordings.family('raids')
        recordings.family('howl')
        this.graph = graph
        present = this
        this.mix(this.volume)
      } catch {
        // Ohne Audiogerät bleibt das Spiel stumm; die nächste Geste versucht es erneut.
        void ctx?.close().catch(() => undefined)
        return
      }
      document.addEventListener('visibilitychange', this.sync)
    }
    if (this.graph.ctx.state !== 'running' || !this.tickTimer) this.sync()
  }
  mix(values: Mix) {
    this.volume = values
    if (!this.graph) return
    const { ctx, signals, landscape, birdsong, volume, voices, space, village, impacts } = this.graph
    glide(ctx, signals, values.signals * 0.0125, 0.09)
    glide(ctx, landscape, values.land * 0.012, 0.16)
    for (const [out, level] of [
      [village, values.land * 0.012],
      [landscape, values.land * 0.012],
      [impacts, values.signals * 0.0125],
      [voices, values.voices * 0.006],
      ...(this.sources ? [[this.sources.out, values.land * 0.012] as const] : []),
    ] as const)
      glide(ctx, space.roomFor(out), level, 0.16)
    glide(ctx, birdsong, values.land * 0.012, 0.16)
    glide(ctx, volume, values.song * 0.013, 0.19)
    this.band()
    glide(ctx, voices, values.voices * 0.006, 0.09)
  }
  /** Lässt jemanden eine Zeile aus voices.json sagen. Liefert die Dauer in Sekunden, 0 wenn es still bleibt.
   * Der Vogt unterbricht alle anderen, ihn unterbricht niemand. */
  speak(id: string, manner?: Manner): Promise<number> {
    if (!this.graph || !this.speech || !this.enabled || !this.volume.voices || document.hidden)
      return Promise.resolve(0)
    if (Object.hasOwn(CALLS, id)) return this.call(id, manner)
    return this.speech.say(id, manner)
  }
  private async call(id: string, { pan = 0, distance = 0, at }: Manner = {}): Promise<number> {
    if (!this.graph || this.graph.ctx.currentTime < this.callUntil || this.speech?.busy) return 0
    const [shot, gain, rate] = CALLS[id]
    let takes = this.recordings?.takes(shot)
    if (!takes) {
      // Der erste Ruf wartet kurz auf seine Aufnahme.
      await new Promise(done => setTimeout(done, 600))
      takes = this.recordings?.takes(shot)
    }
    if (
      !takes?.length ||
      !this.graph ||
      !this.enabled ||
      document.hidden ||
      this.speech?.busy ||
      this.graph.ctx.currentTime < this.callUntil
    )
      return 0
    const { ctx, voices, space } = this.graph,
      buffer = this.recordings!.pick(shot, takes)
    const playbackRate = rate * random(0.95, 1.05)
    this.callUntil = ctx.currentTime + buffer.duration / playbackRate
    // The beast answers from where it stands.
    if (at) {
      const when = ctx.currentTime + 0.02
      return space.shot('call', buffer, { at, when, gain: gain * 1.6, reach: 45, out: voices, rate: playbackRate })
        ? buffer.duration
        : 0
    }
    const source = new AudioBufferSourceNode(ctx, { buffer, playbackRate })
    const level = new GainNode(ctx, { gain: (gain * 1.6) / (1 + (distance / 30) ** 1.5) })
    const side = new StereoPannerNode(ctx, { pan })
    source.connect(level).connect(side).connect(voices)
    source.onended = () => side.disconnect()
    source.start()
    return buffer.duration
  }
  /** Wer spricht, dem machen Musik und Landschaft Platz; dem Vogt mehr als einem Bauern. */
  private duck(speaking: boolean, lord: boolean) {
    const { graph } = this
    if (!graph) return
    this.score?.duck(speaking ? (lord ? 0.62 : 0.4) : 0, speaking ? 0.12 : 0.7)
    recede(graph, speaking, lord)
  }
  toll(festive: boolean) {
    if (this.enabled && !this.disposed && !document.hidden)
      this.sources?.toll(festive, this.near.bell?.pan, this.near.bell?.at)
  }
  /** The ear follows the camera; call every frame. */
  hear(view: Stance) {
    if (this.graph && this.enabled && this.graph.ctx.state === 'running') this.graph.space.hear(view)
  }
  /** Headphones let the nearest few sources through the head model; speakers pan by level only. */
  setPhones(on: boolean) {
    this.phones = on
    if (this.graph) this.graph.space.phones = on
  }
  private readonly listen = () => {
    if (this.enabled && !document.hidden) this.sources?.listen(this.near, this.scene.night, this.scene.battle)
  }

  setEnabled(enabled: boolean): void {
    if (this.enabled === enabled) return
    this.enabled = enabled
    this.sync()
  }

  private band() {
    this.sources?.setMusic(this.musicEnabled && !this.around.raid ? 1 : 0)
  }

  setMusic(enabled: boolean): void {
    if (this.musicEnabled === enabled) return
    this.musicEnabled = enabled
    this.band()
    if (!this.graph) return
    // Eine bereits geplante Phrase läuft stumm aus; die nächste darf sie nicht überlagern.
    if (enabled) this.nextPhrase = Math.max(this.phraseEnd, this.graph.ctx.currentTime) + 1
    this.applied = null
    this.applyScene(this.graph)
  }

  /** Merkt sich nur die Werte; der Sekundentakt blendet sie weich ein. */
  setScene(river: number, battle: boolean, night: number, near: Near = {}, around: Surroundings = CALM): void {
    this.near = near
    const changed = around.raid !== this.around.raid
    this.around = around
    this.graph?.space.weather(around.winter ? 1 : 0, around.snow)
    if (changed) this.band()
    this.scene = { river: clamp01(river), battle, night: clamp01(night), feast: (near.fest?.gain ?? 0) > 0.16 }
  }

  /** One edge per change of state. Project release and impact separately, so a
   * bolt can enter the view from the left and strike a wall on the right. */
  events(
    old: State,
    state: State,
    view: { x: number; z: number; yaw: number; distance: number },
    tithe = 1200,
    pace = 1
  ) {
    if (!this.graph || !this.recordings || !this.enabled || document.hidden || state.tick < old.tick) return
    const { ctx, impacts, signals, space } = this.graph
    const recordings = this.recordings,
      now = ctx.currentTime
    const { x, z } = view
    space.layout(state)
    function play(name: Shot, gain: number, delay = 0, point?: Point, reach = 33) {
      const bank = recordings.takes(name)
      if (!bank?.length) return
      const buffer = recordings.pick(name, bank),
        rate = random(0.96, 1.04),
        when = now + 0.01 + delay
      // Blows, calls and impacts sound where they happen; the space merges crowds and keeps the cap.
      if (point)
        return void space.shot(name, buffer, {
          at: point,
          when,
          gain,
          reach,
          rate,
          out: impacts,
          weight: WEIGHT[name],
        })
      const source = new AudioBufferSourceNode(ctx, { buffer, playbackRate: rate })
      const level = new GainNode(ctx, { gain })
      source.connect(level).connect(signals)
      source.onended = () => level.disconnect()
      source.start(when)
    }
    const before = old.realm?.feuds,
      after = state.realm?.feuds
    if (after?.letter && after.letter.id !== before?.letter?.id) {
      const rider = after.letter.tone === 'declare'
      if (rider) play('rider', 0.15)
      play('seal', 0.145, rider ? 1.82 : 0)
      if (recordings.takes('seal')) this.lastCue.set('warning', now)
    }
    if (after?.current?.stage === 'marching' && before?.current?.stage !== 'marching') {
      for (const at of [0, 0.67, 1, 1.33]) play('march', at === 1 ? 0.076 : 0.14, at)
    }
    if (
      state.realm &&
      Math.floor(state.tick / tithe) > Math.floor(old.tick / tithe) &&
      state.towns[0].spent[6] > old.towns[0].spent[6]
    )
      play('coins', 0.083)
    state.towns.forEach((town, i) => {
      for (const gate of town.walls) {
        if (gate.kind !== 'gate') continue
        const prior = old.towns[i].walls.find(w => w.id === gate.id)
        if (!prior || prior.open === gate.open) continue
        const at: Point = [(gate.a[0] + gate.b[0]) / 2, (gate.a[1] + gate.b[1]) / 2]
        play('groan', 0.074, 0, at, 20)
        play('knock', 0.062, 0.55, at, 20)
      }
    })
    // Light first, then the thunder, later and duller the farther away, from where it struck.
    for (const bolt of state.realm?.sky?.bolts ?? []) {
      if (bolt.tick <= old.tick) continue
      const far = Math.hypot(bolt.at[0] - x, bolt.at[1] - z)
      // The old fall with distance stays; the space adds direction and the dull far air.
      play('thunder', bolt.hit === null ? 0.24 / (1 + far / 40) : 0.27, Math.min(3.4, 0.12 + far / 24), bolt.at, 2000)
    }
    for (const [name, gain, at, reach, gap] of mischief(old, state)) {
      if (now - (this.lastPrank.get(name) ?? -Infinity) < gap) continue
      this.lastPrank.set(name, now)
      play(name, gain, 0, at, reach)
    }
    // Guns and pitch keep their pause. Blades and arrows may sound at once in many places; the space
    // gathers those in one spot into one source.
    const e = space.ear
    for (const hit of state.strikes) {
      if (hit.at <= old.tick) continue
      const { arm, gap, sounds } = weapon(hit, state.tick, pace)
      const slow = arm === 'ball' || arm === 'pitch'
      if (slow && now - (this.lastArm.get(arm) ?? -Infinity) < gap) continue
      if (!sounds.some(([, , , at, reach = 33]) => relate(e, at).r < reach)) continue
      this.lastArm.set(arm, now)
      for (const sound of sounds) play(...sound)
    }
  }

  cue(c: Cue): void {
    if (!this.graph || !this.enabled || document.hidden) return
    const { ctx, signals: master, noise } = this.graph
    const now = ctx.currentTime
    const { gap, tones = [], puffs = [], plucks = [], spacing = 0 } = CUES[c]
    if (now - (this.lastCue.get(c) ?? -Infinity) < gap) return
    this.lastCue.set(c, now)
    if ((c === 'win' || c === 'lose') && this.musicEnabled && this.score?.flourish(c === 'win' ? 'sieg' : 'fall'))
      return
    const start = now + 0.01
    if (this.strike(c, start)) return
    for (const [at, from, to, decay, gain, attack] of tones) {
      playTone(ctx, master, start + at, from, to, decay, gain, attack, 'triangle')
    }
    for (const [at, from, to, decay, gain] of puffs) {
      const filter = new BiquadFilterNode(ctx, { type: 'bandpass', frequency: from, Q: 0.8 })
      filter.frequency.setValueAtTime(from, start + at)
      filter.frequency.exponentialRampToValueAtTime(to, start + at + decay)
      const source = new AudioBufferSourceNode(ctx, { buffer: noise, playbackRate: random(0.8, 1.2) })
      source.connect(filter)
      playVoice(ctx, source, filter, master, start + at, 0.004, decay, gain)
    }
    plucks.forEach((midi, i) => this.pluck(ctx, master, midi, start + i * spacing, 0.16))
  }

  /** Spielt die Aufnahme zum Anlass, falls sie schon da ist. */
  private strike(c: Cue, start: number): boolean {
    const sample = STRUCK[c]
    const name = sample && pick(sample.shots)
    const takes = name && this.recordings?.takes(name)
    if (!sample || !name || !takes?.length || !this.graph) return false
    const { ctx, signals } = this.graph
    for (const at of sample.at ?? [0]) {
      const source = new AudioBufferSourceNode(ctx, {
        buffer: this.recordings!.pick(name, takes),
        playbackRate: c === 'leaf' ? 1 : random(0.95, 1.05),
      })
      // The surface stays in the middle and dry.
      const level = new GainNode(ctx, { gain: sample.gain * random(0.75, 1) })
      source.connect(level).connect(signals)
      source.onended = () => level.disconnect()
      source.start(start + at)
    }
    return true
  }

  dispose(): void {
    this.disposed = true
    if (present === this) present = null
    document.removeEventListener('visibilitychange', this.sync)
    window.clearInterval(this.tickTimer)
    window.clearInterval(this.localTimer)
    window.clearTimeout(this.suspendTimer)
    const graph = this.graph
    this.graph = null
    this.sources?.dispose()
    this.sources = undefined
    this.ambience?.dispose()
    this.score?.dispose()
    this.speech?.dispose()
    this.strings.clear()
    if (!graph) return
    glide(graph.ctx, graph.master, 0, 0.03)
    window.setTimeout(() => void graph.ctx.close().catch(() => undefined), 200)
  }

  /** Gleicht den Audiokontext mit Schalter und Seitensichtbarkeit ab. */
  private readonly sync = (): void => {
    if (!this.graph) return
    const { ctx, master } = this.graph
    window.clearTimeout(this.suspendTimer)
    window.clearInterval(this.tickTimer)
    window.clearInterval(this.localTimer)
    if (this.enabled && !document.hidden) {
      void ctx.resume().catch(() => undefined)
      glide(ctx, master, 2.45, 0.25)
      this.localTimer = window.setInterval(this.listen, 285)
      this.listen()
      this.tickTimer = window.setInterval(this.tick, 1000)
      this.tick()
    } else {
      glide(ctx, master, 0, 0.05)
      this.suspendTimer = window.setTimeout(() => void ctx.suspend().catch(() => undefined), 350)
    }
  }

  /** Plant nach der Audiouhr, die im pausierten Zustand ebenfalls stillsteht. */
  private readonly tick = (): void => {
    const graph = this.graph
    if (!graph) return
    const { river, battle, night, feast } = this.scene
    this.ambience?.update(this.near, this.around, river, night, battle)
    this.score?.follow(
      {
        battle,
        night,
        feast,
        feud: this.around.feud,
        raid: this.around.raid,
        angle: this.around.angle,
        season: this.around.season,
      },
      this.musicEnabled
    )
    if (graph.ctx.currentTime > 8) this.score?.prepare('sieg', 'fall')
    this.applyScene(graph)
    const now = graph.ctx.currentTime
    if (battle) return
    if (now >= this.nextBird && !this.recordings?.takes('blackbird')) {
      this.nextBird = now + random(8, 24)
      singBird(graph, now + 0.1, this.scene.night)
    }
    if (this.musicEnabled && this.score?.silent && !feast && now >= this.nextPhrase) {
      this.phraseEnd = this.playPhrase(graph, now + 0.15)
      this.nextPhrase = this.phraseEnd + (Math.random() < 0.35 ? random(28, 55) : random(5, 13))
    }
  }

  private applyScene({ ctx, wind, water, birds, music }: Graph): void {
    const { river, battle, night, feast } = this.scene
    const last = this.applied,
      present = this.ambience?.present
    const laid = [...(present ?? [])].join()
    if (
      last &&
      laid === this.laid &&
      last.feast === feast &&
      battle === last.battle &&
      Math.abs(river - last.river) < 0.03 &&
      Math.abs(night - last.night) < 0.03
    )
      return
    if (last?.battle && !battle) this.nextPhrase = Math.max(this.nextPhrase, ctx.currentTime + 6)
    this.applied = this.scene
    this.laid = laid
    glide(ctx, wind, present?.has('wind') ? 0 : 0.09 + night * 0.02 + (battle ? 0.03 : 0), 1.2)
    glide(ctx, water, present?.has('brook') || present?.has('lake') ? 0 : 0.22 * river ** 1.5, 0.7)
    glide(ctx, birds, battle ? 0 : 1, 0.5)
    glide(ctx, music, this.musicEnabled && !battle && !feast ? 0.5 - night * 0.12 : 0, 0.3)
  }

  private pluck(ctx: AudioContext, output: AudioNode, midi: number, at: number, gain: number): void {
    let buffer = this.strings.get(midi)
    if (!buffer) this.strings.set(midi, (buffer = renderString(ctx, midi)))
    const source = new AudioBufferSourceNode(ctx, { buffer, playbackRate: stringRate(midi) })
    const level = new GainNode(ctx, { gain })
    source.connect(level).connect(output)
    source.onended = () => level.disconnect()
    source.start(at)
  }

  /** Improvisiert vier Takte (Motiv, Antwort, Motiv, Schluss) und gibt deren Endzeit zurück. */
  private playPhrase({ ctx, music }: Graph, start: number): number {
    const beat = random(0.6, 0.7) + this.scene.night * 0.08
    const note = (degree: number, at: number, gain: number): void =>
      this.pluck(ctx, music, degreeToMidi(degree), at + random(0, 0.018), gain * random(0.85, 1.1))
    const createMotif = (): { length: number; step: number }[] =>
      pick(RHYTHMS).map(length => ({ length, step: pick([-2, -1, -1, 1, 1, 2]) }))
    const motif = createMotif()
    const answer = createMotif()
    this.progression = pick(PROGRESSIONS.filter(candidate => candidate !== this.progression))

    let degree = pick([2, 4, 4, 7])
    this.progression.forEach((root, bar) => {
      const barStart = start + bar * 3 * beat
      note(root - 7, barStart, 0.2)
      if (bar === 3) {
        // Ruhiger Schluss: gebrochener Akkord unter dem letzten Melodieton.
        note(root - 3, barStart + 0.09, 0.13)
        note(root, barStart + 0.18, 0.13)
        note(nearestChordTone(degree, root), barStart + 0.3, 0.24)
        return
      }
      if (Math.random() < 0.6) note(root - 3, barStart + 2 * beat, 0.11)
      let offset = 0
      for (const { length, step } of bar === 1 ? answer : motif) {
        degree += degree + step > 9 || degree + step < 0 ? -step : step
        if (offset === 0) degree = nearestChordTone(degree, root)
        note(degree, barStart + offset * beat, offset === 0 ? 0.28 : 0.22)
        offset += length
      }
    })
    return start + 12 * beat
  }
}

function nearestChordTone(degree: number, root: number): number {
  return [degree, degree - 1, degree + 1].find(tone => [0, 2, 4].includes(mod(tone - root, 7))) ?? degree
}

/** Tagsüber kurze Singvogelrufe, nachts selten ein weicher Kauz. */
function singBird({ ctx, perches }: Graph, start: number, night: number): void {
  const isNight = Math.random() < night
  if (isNight && Math.random() < 0.6) return
  // Tonhöhenverhältnis am Anfang und Ende, Dauer, Pause.
  const owl = [
    [1, 0.94, 0.55, 0.9],
    [1, 1.02, 0.16, 0.1],
    [1.03, 0.92, 0.9, 0],
  ]
  const songs = [
    [
      [1.22, 1.18, 0.12, 0.05],
      [1, 0.98, 0.15, 0.09],
      [1.22, 1.18, 0.12, 0.05],
      [1, 0.98, 0.15, 0],
    ],
    [
      [0.8, 0.92, 0.2, 0.06],
      [1.04, 0.84, 0.24, 0.1],
      [0.72, 0.8, 0.3, 0],
    ],
    Array.from({ length: 7 }, () => [random(0.8, 1.2), random(0.8, 1.2), random(0.06, 0.13), random(0.02, 0.08)]),
  ]
  const pitch = isNight ? random(340, 400) : random(2300, 3500)
  const gain = random(0.45, 1) * (isNight ? 0.03 : 0.016)
  const perch = pick(perches)
  let at = start
  for (const [from, to, duration, pause] of isNight ? owl : pick(songs)) {
    playTone(ctx, perch, at, pitch * from, pitch * to, duration * 0.65, gain, duration * 0.35)
    at += duration + pause
  }
}

/** Exponentielle Annäherung ab dem aktuellen Wert, daher ohne Sprünge und Knacken. */
function glide(ctx: AudioContext, node: GainNode, value: number, seconds: number): void {
  node.gain.setTargetAtTime(value, ctx.currentTime, seconds)
}

function playTone(
  ctx: AudioContext,
  output: AudioNode,
  at: number,
  from: number,
  to: number,
  decay: number,
  gain: number,
  attack = 0.004,
  type: OscillatorType = 'sine'
): void {
  const oscillator = new OscillatorNode(ctx, { type, frequency: from })
  oscillator.frequency.setValueAtTime(from, at)
  oscillator.frequency.exponentialRampToValueAtTime(to, at + attack + decay)
  playVoice(ctx, oscillator, oscillator, output, at, attack, decay, gain)
}

/** Startet eine Quelle mit weicher Hüllkurve und räumt sie nach dem Ausklang ab. */
function playVoice(
  ctx: AudioContext,
  source: AudioScheduledSourceNode,
  tail: AudioNode,
  output: AudioNode,
  at: number,
  attack: number,
  decay: number,
  gain: number
): void {
  const level = new GainNode(ctx, { gain: 0 })
  level.gain.setValueAtTime(0, at)
  level.gain.linearRampToValueAtTime(gain, at + attack)
  level.gain.exponentialRampToValueAtTime(gain * 0.001, at + attack + decay)
  tail.connect(level).connect(output)
  source.onended = () => level.disconnect()
  source.start(at)
  source.stop(at + attack + decay + 0.01)
}

export function createGraph<C extends BaseAudioContext>(ctx: C) {
  const bus = (gain: number, output: AudioNode): GainNode => {
    const node = new GainNode(ctx, { gain })
    node.connect(output)
    return node
  }
  const loop = (buffer: AudioBuffer, output: AudioNode): void => {
    const source = new AudioBufferSourceNode(ctx, { buffer, loop: true })
    source.connect(output)
    source.start()
  }
  // Lasse einen einzelnen Hammer oder das Ausklingen der Glocke unverändert.
  // Treffen zugleich mehrere Hiebe, Hörner und Glocken ein, fange nur Spitzen ab.
  const curve = Float32Array.from({ length: 4097 }, (_, i) => {
    const x = i / 2048 - 1
    return Math.abs(x) < 0.24 ? 3 * x : Math.sign(x) * (0.72 + 0.24 * Math.tanh((3 * Math.abs(x) - 0.72) / 0.24))
  })
  const output = new WaveShaperNode(ctx, { curve })
  output.connect(ctx.destination)
  const master = bus(0, bus(1 / 3, output))
  const signals = bus(1, master),
    voices = bus(1, master),
    // Tritt zurück, solange jemand spricht.
    ground = bus(1, master),
    landscape = bus(1, ground)
  const village = bus(1, landscape),
    impacts = bus(1, signals)

  // One room for everything placed, made in code. Each output enters it through a door that follows
  // its slider (see mix); it steps back with the land when somebody speaks.
  const space = new Space(ctx, ground)
  const warmth = new BiquadFilterNode(ctx, { type: 'lowpass', frequency: 3400, Q: 0.3 })
  // Die Partitur bringt ihren Raum mit; die gezupften Saiten bleiben trocken und warm.
  const volume = bus(1, master)
  const musicians = bus(1, volume)
  warmth.connect(musicians)
  const music = bus(0, warmth)
  // Birds sing in the open: no room.
  const wildlife = bus(1, ground),
    birdsong = bus(1, wildlife)
  const birds = bus(1, birdsong)
  const perches = [-0.6, 0.1, 0.65].map(pan => new StereoPannerNode(ctx, { pan }))
  for (const perch of perches) perch.connect(birds)

  // Zwei langsame Schwingungen ohne kurzen gemeinsamen Takt formen die Böen.
  const noise = toBuffer(ctx, renderNoise(RATE * 9))
  const wind = bus(0, landscape)
  const gusts = bus(0.65, wind)
  const windFilter = new BiquadFilterNode(ctx, { type: 'lowpass', frequency: 380, Q: 0.3 })
  windFilter.connect(gusts)
  loop(noise, windFilter)
  for (const [rate, depth] of [
    [0.053, 0.2],
    [0.131, 0.12],
  ]) {
    const swell = new OscillatorNode(ctx, { frequency: rate })
    swell.connect(new GainNode(ctx, { gain: depth })).connect(gusts.gain)
    swell.connect(new GainNode(ctx, { gain: depth * 500 })).connect(windFilter.frequency)
    swell.start()
  }
  // Bach: gedämpftes Rauschen unter vielen kleinen Luftblasen.
  const water = bus(0, landscape)
  const current = new BiquadFilterNode(ctx, { type: 'bandpass', frequency: 650, Q: 0.5 })
  loop(noise, current)
  current.connect(bus(0.12, water))
  loop(toBuffer(ctx, renderBubbles()), water)
  return {
    ctx,
    master,
    output,
    music,
    birds,
    perches,
    wind,
    water,
    noise,
    landscape,
    birdsong,
    volume,
    signals,
    village,
    voices,
    ground,
    musicians,
    wildlife,
    impacts,
    space,
  }
}

/** Who speaks gets room. The steward is heard over everything, so the rest steps back further for him,
 * gently, over a quarter of a second; a villager only asks for a little quiet. */
export function recede(
  graph: ReturnType<typeof createGraph>,
  speaking: boolean,
  lord: boolean,
  when = graph.ctx.currentTime
) {
  const depth = speaking ? (lord ? 1 : 0.45) : 0
  const time = speaking ? 0.08 : 0.35
  for (const [node, low] of [
    [graph.musicians, 0.48],
    [graph.ground, 0.78],
    [graph.village, 0.82],
    [graph.wildlife, 0.85],
    [graph.impacts, 0.72],
  ] as const)
    node.gain.setTargetAtTime(1 - (1 - low) * depth, when, time)
}

function toBuffer(ctx: BaseAudioContext, data: Float32Array, rate = RATE): AudioBuffer {
  const buffer = ctx.createBuffer(1, data.length, rate)
  buffer.getChannelData(0).set(data)
  return buffer
}

/** Weißes Rauschen; ohne Zusammenhang zwischen den Werten ist jede Schleife nahtlos. */
function renderNoise(length: number): Float32Array {
  return new Float32Array(length).map(() => random(-1, 1))
}

/** Sieben Sekunden kleiner, im Ton steigender Luftblasen, am Ende in den Anfang gefaltet. */
function renderBubbles(): Float32Array {
  const data = new Float32Array(RATE * 7)
  for (let bubble = 0; bubble < 330; bubble++) {
    const start = Math.floor(random(0, data.length))
    const size = Math.floor(RATE * random(0.025, 0.08))
    const pitch = (2 * Math.PI * random(380, 1300)) / RATE
    const loudness = random(0.02, 0.13)
    for (let i = 0; i < size; i++) {
      const progress = i / size
      const level = loudness * Math.min(1, progress * 12) * (1 - progress) ** 3
      data[(start + i) % data.length] += Math.sin(pitch * i * (1 + 0.12 * progress)) * level
    }
  }
  return data
}

const stringPeriod = (midi: number): number => Math.round(RATE / frequency(midi) - 0.5)
/** Gleicht die ganzzahlige Schleifenlänge der Saite auf die exakte Tonhöhe aus. */
const stringRate = (midi: number): number => (frequency(midi) * (stringPeriod(midi) + 0.5)) / RATE

/** Gezupfte Darmsaite nach Karplus-Strong. */
function renderString(ctx: AudioContext, midi: number): AudioBuffer {
  const period = stringPeriod(midi)
  const data = new Float32Array(Math.floor(RATE * 2.6))
  const burst = renderNoise(period)
  const soft = burst.map((value, i) => value + (burst[mod(i - 1, period)] + burst[(i + 1) % period]) / 2)
  // Zupfstelle bei einem Fünftel der Saite; die Differenz ist zugleich frei von Gleichanteil.
  const plucked = soft.map((value, i) => value - soft[mod(i - Math.round(period / 5), period)])
  const scale = 0.8 / plucked.reduce((peak, value) => Math.max(peak, Math.abs(value)), 0.01)
  const damping = 10 ** ((-3 * period) / (RATE * 2.8))
  for (let i = 0; i < data.length; i++) {
    data[i] = i < period ? plucked[i] * scale : damping * 0.5 * (data[i - period] + (data[i - period - 1] ?? 0))
  }
  // Weicher Ein- und Ausklang verhindert Knacken an den Pufferrändern.
  return toBuffer(
    ctx,
    data.map((value, i) => value * Math.min(1, i / (RATE * 0.003), (data.length - 1 - i) / (RATE * 0.5)))
  )
}
