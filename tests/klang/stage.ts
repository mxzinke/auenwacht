/** A stage for space.ts without loudspeakers: scenes rendered in an OfflineAudioContext, measured,
 * and written out as WAV for anybody who wants to listen. Bundled by audio.spec.ts for the browser. */
import index from '../../src/sounds.json' with { type: 'json' }
import { CAP, Emitter, Space, ear, fall, relate, type Stance } from '../../src/space'
import { createGraph, recede } from '../../src/audio'
import type { Point, State } from '../../src/state'

const RATE = 48000
type Name = keyof typeof index.shots
const families = new Map<string, AudioBuffer>()
const beds = new Map<string, AudioBuffer>()

let seed = 11
const random = (lo = 0, hi = 1) => lo + ((seed = (seed * 16807) % 2147483647) / 2147483647) * (hi - lo)

/** Files as base64, by name: families like `smith`, beds like `wind`, lines like `steward_01`. */
export async function load(files: Record<string, string>) {
  const decoder = new OfflineAudioContext(1, 1, RATE)
  for (const [name, data] of Object.entries(files)) {
    const bytes = Uint8Array.from(atob(data), c => c.charCodeAt(0))
    const buffer = await decoder.decodeAudioData(bytes.buffer)
    if (name in index.beds || name.includes('_')) beds.set(name, buffer)
    else families.set(name, buffer)
  }
}
function takes(name: Name): AudioBuffer[] {
  const shot = index.shots[name]
  const family = families.get(shot.file)!
  return shot.cuts.map(([start, length]) => {
    const from = Math.floor(start * family.sampleRate),
      count = Math.floor(length * family.sampleRate)
    const buffer = new AudioBuffer({ length: count, sampleRate: family.sampleRate, numberOfChannels: 1 })
    buffer.getChannelData(0).set(family.getChannelData(0).subarray(from, from + count))
    return buffer
  })
}
const any = (name: Name) => {
  const list = takes(name)
  return list[Math.floor(random(0, list.length))]
}

const offline = (seconds: number) => new OfflineAudioContext(2, Math.ceil(seconds * RATE), RATE)
function noise(ctx: BaseAudioContext, seconds = 2) {
  const buffer = ctx.createBuffer(1, seconds * ctx.sampleRate, ctx.sampleRate)
  const data = buffer.getChannelData(0)
  for (let i = 0; i < data.length; i++) data[i] = random(-1, 1) * 0.5
  return buffer
}
function loop(ctx: BaseAudioContext, buffer: AudioBuffer, out: AudioNode, from = 0, to = Infinity, gain = 1) {
  const source = new AudioBufferSourceNode(ctx, { buffer, loop: true })
  source.connect(new GainNode(ctx, { gain })).connect(out)
  source.start(from)
  if (to < Infinity) source.stop(to)
}
function play(ctx: BaseAudioContext, buffer: AudioBuffer, out: AudioNode, at: number, gain = 1, rate = 1) {
  const source = new AudioBufferSourceNode(ctx, { buffer, playbackRate: rate })
  source.connect(new GainNode(ctx, { gain })).connect(out)
  source.start(at)
  return at + buffer.duration / rate
}

const VIEW: Stance = { x: 0, z: 0, yaw: 0, tilt: 0.655, distance: 20 }
/** A point beside and ahead of the ear, on the ground, in metres. */
function beside(view: Stance, side: number, ahead: number): Point {
  const e = ear(view)
  const h = Math.hypot(e.forward[0], e.forward[2])
  return [
    e.at[0] + e.right[0] * side + (e.forward[0] / h) * ahead,
    e.at[2] + e.right[2] * side + (e.forward[2] / h) * ahead,
  ]
}

// ——— measuring ———

const db = (v: number) => 20 * Math.log10(Math.max(v, 1e-9))
function rms(data: Float32Array, from = 0, to = data.length) {
  let sum = 0
  for (let i = from; i < to; i++) sum += data[i] * data[i]
  return Math.sqrt(sum / Math.max(1, to - from))
}
function both(buffer: AudioBuffer, t0 = 0, t1 = buffer.duration) {
  const a = Math.floor(t0 * RATE),
    b = Math.floor(t1 * RATE)
  const l = rms(buffer.getChannelData(0), a, b),
    r = rms(buffer.getChannelData(1), a, b)
  return { left: db(l), right: db(r), sum: db(Math.hypot(l, r) / Math.SQRT2) }
}
/** RBJ biquad over a whole channel, for the share of highs. */
function filtered(data: Float32Array, type: 'lowpass' | 'highpass', f: number) {
  const w = (2 * Math.PI * f) / RATE,
    cos = Math.cos(w),
    alpha = Math.sin(w) / (2 * 0.707)
  const b0 = type === 'lowpass' ? (1 - cos) / 2 : (1 + cos) / 2,
    b1 = type === 'lowpass' ? 1 - cos : -(1 + cos),
    a0 = 1 + alpha
  const out = new Float32Array(data.length)
  let x1 = 0,
    x2 = 0,
    y1 = 0,
    y2 = 0
  for (let i = 0; i < data.length; i++) {
    const x = data[i]
    const y = (b0 * x + b1 * x1 + b0 * x2 + 2 * cos * y1 - (1 - alpha) * y2) / a0
    x2 = x1
    x1 = x
    y2 = y1
    y1 = y
    out[i] = y
  }
  return out
}
/** Highs above 5 kHz against lows below 1 kHz, in dB. */
function brightness(buffer: AudioBuffer) {
  return db(rms(filtered(mono(buffer), 'highpass', 5000))) - low(buffer)
}
const mono = (buffer: AudioBuffer) => buffer.getChannelData(0).map((v, i) => (v + buffer.getChannelData(1)[i]) / 2)
/** Level below 1 kHz, where air takes nothing: the distance law alone. */
const low = (buffer: AudioBuffer) => db(rms(filtered(mono(buffer), 'lowpass', 1000)))
/** Largest jump between two samples, against the largest value: a click shows as a jump near 1. */
function jumps(buffer: AudioBuffer) {
  let jump = 0,
    peak = 0
  for (let c = 0; c < 2; c++) {
    const d = buffer.getChannelData(c)
    for (let i = 1; i < d.length; i++) {
      jump = Math.max(jump, Math.abs(d[i] - d[i - 1]))
      peak = Math.max(peak, Math.abs(d[i]))
    }
  }
  return jump / Math.max(peak, 1e-9)
}
/** Level in windows of `step` seconds. */
function contour(buffer: AudioBuffer, step = 0.02) {
  const out: number[] = []
  for (let t = 0; t + step <= buffer.duration; t += step) out.push(both(buffer, t, t + step).sum)
  return out
}

/** A placed loop of noise heard from `view`. */
async function still(
  at: Point,
  o: { phones?: boolean; view?: Stance; reach?: number; state?: State; dry?: number } = {}
) {
  const ctx = offline(1)
  const space = new Space(ctx, ctx.destination)
  space.phones = !!o.phones
  if (o.state) space.layout(o.state, true)
  if (o.dry !== undefined) space.weather(o.dry, 0)
  space.hear(o.view ?? VIEW, 0)
  const em = space.emitter(ctx.destination, o.reach ?? 60)
  em.move(at)
  // A source that ends may take a head slot; a loop forever would not.
  em.hold(5, 0)
  loop(ctx, noise(ctx), em.input)
  space.update(0)
  return { buffer: await ctx.startRendering(), em }
}
const town = (buildings: [string, Point][], walls: [Point, Point][] = []) =>
  ({
    towns: [
      {
        buildings: buildings.map(([kind, at]) => ({ kind, at, phase: 'ready' })),
        walls: walls.map(([a, b], id) => ({ id, kind: 'stone', a, b, open: false })),
      },
    ],
  }) as unknown as State

// ——— checks ———

export async function sides() {
  const out: Record<string, { left: number; right: number }> = {}
  for (const phones of [false, true])
    for (const [name, side] of [
      ['left', -6],
      ['middle', 0],
      ['right', 6],
    ] as const) {
      const { buffer } = await still(beside(VIEW, side, side ? 0.01 : 6), { phones })
      const { left, right } = both(buffer, 0.2, 1)
      out[(phones ? 'phones ' : 'speakers ') + name] = { left, right }
    }
  return out
}

export async function distances() {
  const out: { metres: number; level: number; low: number; bright: number }[] = []
  for (const metres of [2, 6, 12, 24, 48]) {
    const { buffer, em } = await still(beside(VIEW, 0, metres))
    out.push({
      metres: +relate(ear(VIEW), em.at!).r.toFixed(1),
      level: both(buffer, 0.2, 1).sum,
      low: low(buffer),
      bright: brightness(buffer),
    })
  }
  return out
}

/** The same source in front and behind, then with a house in between, then in a lane, a yard and snow. */
export async function shelter() {
  const view = { ...VIEW, distance: 14 }
  const front = await still(beside(view, 0, 8), { view })
  const back = await still(beside(view, 0, -8), { view })
  const p = beside(view, 0, 14),
    e = ear(view)
  const middle: Point = [(p[0] + e.at[0]) / 2, (p[1] + e.at[2]) / 2]
  const open = await still(p, { view })
  const hidden = await still(p, { view, state: town([['gable', middle]]) })
  return {
    front: { level: both(front.buffer, 0.2, 1).sum, bright: brightness(front.buffer) },
    behind: { level: both(back.buffer, 0.2, 1).sum, bright: brightness(back.buffer) },
    open: { level: both(open.buffer, 0.2, 1).sum, bright: brightness(open.buffer) },
    hidden: { level: both(hidden.buffer, 0.2, 1).sum, bright: brightness(hidden.buffer), muffle: hidden.em.muffle },
  }
}

/** A short knock in a lane, in the castle yard, on the meadow and in the lane under snow: energy of the tail. */
export async function rooms() {
  const lane = town([
    ['house', [-4, 3]],
    ['house', [4, 3]],
    ['house', [-4, -3]],
    ['house', [4, -3]],
    ['gable', [-4, -9]],
    ['gable', [4, -9]],
  ])
  const yard = town(
    [['castle', [0, -9]]],
    [
      [
        [-10, -2],
        [10, -2],
      ],
      [
        [-10, 6],
        [-10, -2],
      ],
    ]
  )
  const out: Record<string, { tail: number; room: number }> = {}
  for (const [name, state, dry] of [
    ['meadow', town([]), 0],
    ['lane', lane, 0],
    ['yard', yard, 0],
    ['lane in snow', lane, 1],
  ] as const) {
    const ctx = offline(1.2)
    const space = new Space(ctx, ctx.destination)
    space.layout(state, true)
    space.weather(dry, 0)
    space.hear(VIEW, 0)
    const em = space.emitter(ctx.destination, 60)
    em.move([0, 0])
    em.hold(Infinity, 0)
    const click = ctx.createBuffer(1, 240, RATE)
    click.getChannelData(0).forEach((_, i, d) => (d[i] = random(-1, 1) * (1 - i / 240)))
    play(ctx, click, em.input, 0.1)
    space.update(0)
    const buffer = await ctx.startRendering()
    // Energy of everything after the knock against the knock itself.
    const energy = (t0: number, t1: number) => (t1 - t0) * 10 ** (both(buffer, t0, t1).sum / 10)
    out[name] = { tail: 10 * Math.log10(energy(0.1065, 0.7) / energy(0.1, 0.1065) + 1e-12), room: em.room }
  }
  return out
}

/** Village noise into the real graph of audio.ts; the steward speaks from 1.5 to 3.5 s, a villager from 6.5 to 8.5. */
export async function ducking() {
  const ctx = offline(10.5)
  const graph = createGraph(ctx)
  graph.master.gain.value = 1
  loop(ctx, noise(ctx), graph.village, 0, Infinity, 0.05)
  recede(graph, true, true, 1.5)
  recede(graph, false, true, 3.5)
  recede(graph, true, false, 6.5)
  recede(graph, false, false, 8.5)
  const buffer = await ctx.startRendering()
  const levels = contour(buffer, 0.02)
  const at = (t: number) => levels[Math.round(t / 0.02)]
  const mean = (t0: number, t1: number) => {
    const part = levels.slice(Math.round(t0 / 0.02), Math.round(t1 / 0.02))
    return part.reduce((a, b) => a + b, 0) / part.length
  }
  // How long the steward's dip takes from a tenth to nine tenths of its depth.
  const before = mean(0.8, 1.45),
    during = mean(2.6, 3.4)
  let t10 = 0,
    t90 = 0
  for (let t = 1.5; t < 3; t += 0.02) {
    if (!t10 && at(t) < before - 0.1 * (before - during)) t10 = t
    if (!t90 && at(t) < before - 0.9 * (before - during)) t90 = t
  }
  let step = 0
  for (let i = 1; i < levels.length; i++) step = Math.max(step, Math.abs(levels[i] - levels[i - 1]))
  return {
    lord: before - during,
    villager: mean(5.6, 6.4) - mean(7.6, 8.4),
    back: mean(5.6, 6.4) - before,
    fade: t90 - t10,
    step,
  }
}

/** Forty different blows at once in a ring of houses, and lasting sources beside them. */
export async function crowd() {
  const ctx = offline(3)
  const space = new Space(ctx, ctx.destination)
  space.phones = true
  const view = { ...VIEW, distance: 30 }
  space.hear(view, 0)
  const lasting: Emitter[] = []
  for (let i = 0; i < 10; i++) {
    const em = space.emitter(ctx.destination, 40)
    em.move(beside(view, random(-25, 25), random(-5, 30)))
    em.hold(Infinity, 0)
    loop(ctx, noise(ctx), em.input, 0, Infinity, 0.02)
    lasting.push(em)
  }
  const blows: { at: Point; score: number }[] = []
  const names: Name[] = ['sword', 'shield', 'thud', 'anvil', 'hammer', 'hoof']
  for (let i = 0; i < 40; i++) {
    const at = beside(view, random(-28, 28), random(-6, 34))
    space.shot('blow' + i, any(names[i % names.length]), {
      at,
      when: 0.2,
      gain: 0.3,
      reach: 40,
      out: ctx.destination,
    })
    blows.push({ at, score: fall(relate(ear(view), at).r, 40) })
  }
  let most = 0,
    heads = 0
  for (let t = 0.2; t < 1.2; t += 0.05) {
    space.update(t)
    most = Math.max(most, space.sounding(t))
    heads = Math.max(heads, space.heads(t))
  }
  // The pool keeps the loudest blows: none that was dropped or pushed out beats one that is heard.
  const kept = new Set(space.playing(0.25).map(em => em.key))
  const heard = blows.filter((_, i) => kept.has('blow' + i)).map(b => b.score)
  const dropped = blows.filter((_, i) => !kept.has('blow' + i)).map(b => b.score)
  const sharp = lasting.filter(e => e.isSharp).length
  // Thirty sword blows in one spot within a third of a second.
  const same = offline(2)
  const one = offline(2)
  for (const [c, count] of [
    [same, 30],
    [one, 1],
  ] as const) {
    const s = new Space(c, c.destination)
    s.hear(view, 0)
    const sword = takes('sword')[0]
    for (let i = 0; i < count; i++)
      s.shot('sword', sword, {
        at: [random(-1, 1), random(-1, 1)],
        when: 0.2 + i * 0.01,
        gain: 0.3,
        reach: 40,
        out: c.destination,
      })
    if (count > 1) Object.assign(crowdStats, s.stats)
  }
  const [a, b] = [await same.startRendering(), await one.startRendering()]
  const peak = (x: AudioBuffer) => Math.max(...contour(x, 0.05))
  return {
    most,
    heads,
    stats: space.stats,
    cap: CAP,
    weakestHeard: Math.min(...heard),
    loudestDropped: Math.max(0, ...dropped),
    sharpLasting: sharp,
    crowd: { ...crowdStats, louder: peak(a) - peak(b) },
  }
}
const crowdStats: Record<string, number> = {}

/** A tone that the cap pushes aside and lets back, with no click. */
export async function fades() {
  const ctx = offline(3)
  const space = new Space(ctx, ctx.destination)
  space.hear(VIEW, 0)
  const quiet = space.emitter(ctx.destination, 60)
  quiet.move(beside(VIEW, 3, 25))
  quiet.hold(Infinity, 0)
  const tone = new OscillatorNode(ctx, { frequency: 330 })
  tone.connect(new GainNode(ctx, { gain: 0.3 })).connect(quiet.input)
  tone.start()
  const loud = Array.from({ length: CAP }, () => {
    const em = space.emitter(ctx.destination, 60)
    em.move(beside(VIEW, random(-3, 3), random(1, 6)))
    return em
  })
  for (let t = 0; t < 3; t += 0.05) {
    if (Math.abs(t - 1) < 0.01) for (const em of loud) em.hold(Infinity, t)
    if (Math.abs(t - 2) < 0.01) for (const em of loud) em.release()
    space.update(t)
  }
  const buffer = await ctx.startRendering()
  return {
    open: both(buffer, 0.5, 0.95).sum,
    pushed: both(buffer, 1.3, 1.9).sum,
    back: both(buffer, 2.4, 2.9).sum,
    jump: jumps(buffer),
  }
}

/** The camera turns fast while a tone sounds beside it: places step once a frame, the tone must not crackle. */
export async function turns() {
  const out: Record<string, number> = {}
  for (const phones of [false, true]) {
    const ctx = offline(3)
    const space = new Space(ctx, ctx.destination)
    space.phones = phones
    space.hear(VIEW, 0)
    const em = space.emitter(ctx.destination, 60)
    em.move(beside(VIEW, 5, 3))
    em.hold(2.95, 0)
    const tone = new OscillatorNode(ctx, { frequency: 330 })
    tone.connect(new GainNode(ctx, { gain: 0.3 })).connect(em.input)
    tone.start()
    // Half a turn a second, about as fast as a drag with the mouse.
    steps(space, 3, t => ({ ...VIEW, yaw: Math.PI * 0.5 * t }))
    out[phones ? 'phones' : 'speakers'] = jumps(await ctx.startRendering())
  }
  return out
}

/** Milliseconds of work per second of sound, for sixteen sources each: by panning model, and by how
 * they move. `glide` automates the place, `live` sets it once a frame as space.ts does, `still` never.
 * `rooms4` are the four convolvers of the old graph, `room1` the one common room. */
export async function cost() {
  const out: Record<string, number> = {}
  const seconds = 20
  const kinds = [
    'HRTF glide',
    'equalpower glide',
    'stereo glide',
    'HRTF live',
    'equalpower live',
    'HRTF still',
    'equalpower still',
    'rooms4',
    'room1',
  ]
  for (const kind of kinds) {
    const ctx = offline(seconds)
    const buffer = noise(ctx, 3)
    const bus = new GainNode(ctx, { gain: 0.05 })
    bus.connect(ctx.destination)
    const [model, motion] = kind.split(' ')
    if (kind.startsWith('room')) {
      for (let i = 0; i < (kind === 'rooms4' ? 4 : 1); i++) {
        const length = Math.floor(RATE * (kind === 'rooms4' ? 1.4 : 0.75))
        const ir = ctx.createBuffer(2, length, RATE)
        for (let c = 0; c < 2; c++)
          ir.getChannelData(c).forEach((_, j, d) => (d[j] = random(-1, 1) * Math.exp(-j / RATE / 0.2)))
        const room = new ConvolverNode(ctx, { buffer: ir })
        loop(ctx, buffer, room)
        room.connect(bus)
      }
    } else {
      const panners: PannerNode[] = []
      for (let i = 0; i < 16; i++) {
        const tone = new BiquadFilterNode(ctx, { type: 'lowpass', frequency: 4000 })
        loop(ctx, buffer, tone)
        let node: AudioNode
        if (model === 'stereo') {
          const p = new StereoPannerNode(ctx, { pan: random(-1, 1) })
          p.pan.linearRampToValueAtTime(random(-1, 1), seconds)
          node = p
        } else {
          const p = new PannerNode(ctx, { panningModel: model as PanningModelType, rolloffFactor: 0 })
          p.positionX.value = random(-20, 20)
          p.positionZ.value = random(-20, 20)
          if (motion === 'glide') p.positionX.linearRampToValueAtTime(random(-20, 20), seconds)
          panners.push(p)
          node = p
        }
        tone.connect(new GainNode(ctx)).connect(node).connect(bus)
      }
      // A frame sets the values that hold from now on: nothing waits in the timeline.
      if (motion === 'live')
        for (let t = 1 / 30; t < seconds; t += 1 / 30)
          void ctx.suspend(Math.round(t * 30) / 30).then(() => {
            for (const p of panners) p.positionX.value += 0.05
            ctx.listener.forwardX.value = Math.sin(t / 4)
            void ctx.resume()
          })
    }
    const t0 = performance.now()
    await ctx.startRendering()
    out[kind] = Math.round((performance.now() - t0) / seconds)
  }
  return out
}

// ——— probes to listen to ———

function wav(buffer: AudioBuffer, peak = 0.8) {
  const l = buffer.getChannelData(0),
    r = buffer.getChannelData(1)
  let max = 1e-6
  for (let i = 0; i < l.length; i++) max = Math.max(max, Math.abs(l[i]), Math.abs(r[i]))
  const scale = peak / max
  const data = new DataView(new ArrayBuffer(44 + l.length * 4))
  const text = (at: number, s: string) => [...s].forEach((c, i) => data.setUint8(at + i, c.charCodeAt(0)))
  text(0, 'RIFF')
  data.setUint32(4, 36 + l.length * 4, true)
  text(8, 'WAVEfmt ')
  data.setUint32(16, 16, true)
  data.setUint16(20, 1, true)
  data.setUint16(22, 2, true)
  data.setUint32(24, RATE, true)
  data.setUint32(28, RATE * 4, true)
  data.setUint16(32, 4, true)
  data.setUint16(34, 16, true)
  text(36, 'data')
  data.setUint32(40, l.length * 4, true)
  for (let i = 0; i < l.length; i++) {
    data.setInt16(44 + i * 4, Math.max(-1, Math.min(1, l[i] * scale)) * 32767, true)
    data.setInt16(46 + i * 4, Math.max(-1, Math.min(1, r[i] * scale)) * 32767, true)
  }
  let text64 = ''
  const bytes = new Uint8Array(data.buffer)
  for (let i = 0; i < bytes.length; i += 32768) text64 += String.fromCharCode(...bytes.subarray(i, i + 32768))
  return { wav: btoa(text64), gain: db(scale) }
}

/** Run a scene step by step on the audio clock: `frame(t)` moves things, the space follows. */
function steps(space: Space, seconds: number, frame: (t: number) => Stance) {
  for (let t = 0; t < seconds; t += 1 / 30) space.hear(frame(t), t)
}

/** The smith walks from left to right through the picture, hammering. */
export async function smith(phones: boolean) {
  const ctx = offline(11)
  const space = new Space(ctx, ctx.destination)
  space.phones = phones
  const view = { ...VIEW, distance: 18 }
  space.hear(view, 0)
  const em = space.emitter(ctx.destination, 30, 1)
  em.move(beside(view, -14, 4))
  em.hold(Infinity, 0)
  const anvil = takes('anvil'),
    tap = takes('anvilTap')
  for (let t = 0.3, i = 0; t < 10.5; t += 0.62, i++) {
    play(ctx, anvil[i % anvil.length], em.input, t, 0.8, random(0.99, 1.01))
    if (i % 3 === 1) play(ctx, tap[i % tap.length], em.input, t + 0.3, 0.4)
  }
  steps(space, 11, t => {
    em.move(beside(view, -14 + (28 * t) / 11, 4))
    return view
  })
  return wav(await ctx.startRendering())
}

/** From high above down onto the market: wind and a faint murmur first, then single voices, the forge,
 * a carpenter and the hens, each from its own house. */
export async function approach(phones: boolean) {
  return wav(await flight(phones, { single: true, murmur: true, wind: true }))
}
/** The same flight in layers, level over the first and the last two seconds: single sources must
 * come up from almost nothing, the murmur stay faintly there above, the wind give way below. */
export async function heights() {
  const out: Record<string, { top: number; bottom: number }> = {}
  for (const layer of ['single', 'murmur', 'wind'] as const) {
    const buffer = await flight(false, { single: false, murmur: false, wind: false, [layer]: true })
    out[layer] = { top: both(buffer, 0, 2).sum, bottom: both(buffer, 14, 16).sum }
  }
  return out
}
async function flight(phones: boolean, layers: { single: boolean; murmur: boolean; wind: boolean }) {
  seed = 5
  const seconds = 16
  const ctx = offline(seconds)
  const space = new Space(ctx, ctx.destination)
  space.phones = phones
  const houses: [string, Point][] = [
    ['market', [0, 0]],
    ['smithy', [9, -6]],
    ['house', [-6, -5]],
    ['house', [-7, 2]],
    ['gable', [5, 6]],
    ['house', [-2, 8]],
    ['farm', [14, 9]],
    ['house', [-10, 9]],
  ]
  space.layout(town(houses), true)
  const zoom = (t: number) => {
    const p = Math.min(1, t / (seconds - 2))
    const ease = p * p * (3 - 2 * p)
    return { x: 0, z: 0, yaw: 0.35, tilt: 0.7 - 0.1 * ease, distance: 91 - (91 - 9) * ease }
  }
  space.hear(zoom(0), 0)
  const make = (at: Point, reach: number, weight = 1, height?: number) => {
    const em = space.emitter(ctx.destination, reach, weight)
    em.move(at, height)
    em.hold(Infinity, 0)
    return em
  }
  const market = make([0, 0], 30)
  const murmur = make([0, 0], 60, 0.7)
  const forge = make([9, -6], 21)
  const site = make([-8, -3], 21)
  const hens = make([14, 9], 15)
  loop(ctx, beds.get('murmur')!, murmur.input, 0, Infinity, 0.085)
  for (let t = 0.2; t < seconds;)
    t = play(ctx, any('babble'), market.input, t, 0.06 * random(0.6, 1)) + random(0.1, 0.9)
  for (let t = 0.5; t < seconds; t += random(0.55, 0.68)) play(ctx, any('anvil'), forge.input, t, 0.055)
  for (let t = 1; t < seconds; t += random(2.5, 3.5))
    for (let i = 0; i < 5; i++) play(ctx, any('hammer'), site.input, t + i * 0.34, 0.05)
  for (let t = 2; t < seconds; t += random(2, 4)) play(ctx, any('hen'), hens.input, t, 0.036)
  murmur.input.gain.value = layers.murmur ? 1 : 0
  for (const em of [market, forge, site, hens]) em.input.gain.value = layers.single ? 1 : 0
  // Wind is everywhere and grows with height, as in ambience.ts.
  const wind = new GainNode(ctx, { gain: 0 })
  wind.connect(new GainNode(ctx, { gain: layers.wind ? 1 : 0 })).connect(ctx.destination)
  loop(ctx, beds.get('wind')!, wind)
  for (let t = 0; t < seconds; t += 0.25)
    wind.gain.setTargetAtTime(0.12 * (0.35 + 0.55 * Math.min(1, Math.max(0, (zoom(t).distance - 14) / 70))), t, 0.3)
  steps(space, seconds, zoom)
  return ctx.startRendering()
}

/** A troop of riders gallops past from left to right, one calls out. */
export async function riders(phones: boolean) {
  const seconds = 12
  const ctx = offline(seconds)
  const space = new Space(ctx, ctx.destination)
  space.phones = phones
  const view = { ...VIEW, distance: 30, yaw: 0 }
  space.hear(view, 0)
  const troop = space.emitter(ctx.destination, 40, 1.2)
  const path = (t: number): Point => [-36 + (72 * t) / seconds, -2]
  troop.move(path(0))
  troop.hold(Infinity, 0)
  const hoof = takes('hoof')
  const gallop = [
    [0, 0.75],
    [0.11, 0.85],
    [0.3, 0.9],
    [0.41, 1],
  ]
  for (let horse = 0; horse < 6; horse++) {
    const stride = 0.46 * random(0.95, 1.05)
    for (let t = random(0, 0.4); t < seconds - 0.5; t += stride)
      for (const [beat, accent] of gallop)
        play(
          ctx,
          hoof[Math.floor(random(0, hoof.length))],
          troop.input,
          t + beat * stride,
          0.06 * accent,
          random(0.9, 1.1)
        )
  }
  const shout = space.emitter(ctx.destination, 60, 2)
  shout.move(path(5))
  shout.hold(Infinity, 0)
  play(ctx, takes('command')[1], shout.input, 5, 0.09)
  play(ctx, takes('command')[2], shout.input, 7.4, 0.08)
  steps(space, seconds, t => {
    troop.move(path(t))
    shout.move(path(t))
    return view
  })
  return wav(await ctx.startRendering())
}

/** Two melees and a gun: many blows, few sources. */
export async function battle(phones: boolean) {
  const seconds = 10
  const ctx = offline(seconds)
  const space = new Space(ctx, ctx.destination)
  space.phones = phones
  const view = { ...VIEW, distance: 34 }
  space.hear(view, 0)
  const names: Name[] = ['sword', 'shield', 'thud']
  for (const [x, z] of [
    [-11, -4],
    [10, 3],
  ])
    for (let t = 0.3; t < seconds - 1; t += random(0.02, 0.09)) {
      const name = names[Math.floor(random(0, 3))]
      space.shot(name, any(name), {
        at: [x + random(-3, 3), z + random(-3, 3)],
        when: t,
        gain: 0.113,
        reach: 33,
        out: ctx.destination,
        rate: random(0.96, 1.04),
      })
    }
  for (const t of [2, 5.5, 8])
    space.shot('shot', any('shot'), {
      at: [-30, -40],
      when: t,
      gain: 0.4,
      reach: 72,
      out: ctx.destination,
      weight: 2.5,
    })
  for (let t = 0; t < seconds; t += 0.05) space.update(t)
  const stats = { ...space.stats }
  return { ...wav(await ctx.startRendering()), stats }
}

/** The forge and the market go on; the steward speaks over them and they step back. */
export async function steward() {
  const seconds = 11
  const ctx = offline(seconds)
  const graph = createGraph(ctx)
  graph.master.gain.value = 1
  const space = graph.space
  const view = { ...VIEW, distance: 22 }
  space.hear(view, 0)
  const forge = space.emitter(graph.village, 21)
  forge.move(beside(view, 5, 3))
  forge.hold(Infinity, 0)
  const market = space.emitter(graph.village, 30)
  market.move(beside(view, -6, 6))
  market.hold(Infinity, 0)
  for (let t = 0.3; t < seconds; t += random(0.55, 0.68)) play(ctx, any('anvil'), forge.input, t, 0.055)
  for (let t = 0.2; t < seconds;)
    t = play(ctx, any('babble'), market.input, t, 0.06 * random(0.6, 1)) + random(0.1, 0.9)
  const line = beds.get('steward_01')!
  // Bus levels as mix() sets them for the default sliders: voices 85 · 0.006, land 85 · 0.012.
  graph.voices.gain.value = 0.51
  graph.landscape.gain.value = 1.02
  const end = play(ctx, line, graph.voices, 2.5, 0.5)
  recede(graph, true, true, 2.4)
  recede(graph, false, true, end)
  space.update(0)
  return wav(await ctx.startRendering())
}
