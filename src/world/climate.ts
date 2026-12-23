import * as T from 'three'
import { clamp, mix, type Point } from '../state'
import type { AirKind, Sky } from '../realm'
import { smooth } from './random'

/** What a kind of weather looks like once it has fully arrived. */
interface Look {
  cloud: number
  /** Drops in the air, 0 to 1. */
  rain: number
  /** Fine drizzle at 0, fat drops of a cloudburst at 1. */
  heavy: number
  /** How much the clouds swallow the light. */
  dark: number
  snow: number
  fog: number
}
const looks: Record<AirKind, Look> = {
  clear: { cloud: 0.06, rain: 0, heavy: 0, dark: 0, snow: 0, fog: 0 },
  clouds: { cloud: 0.62, rain: 0, heavy: 0, dark: 0.04, snow: 0, fog: 0 },
  rain: { cloud: 1, rain: 0.74, heavy: 0.45, dark: 0.2, snow: 0, fog: 0.12 },
  thunder: { cloud: 1, rain: 1, heavy: 1, dark: 0.88, snow: 0, fog: 0.1 },
  gale: { cloud: 0.85, rain: 0.16, heavy: 0.75, dark: 0.36, snow: 0, fog: 0 },
  fog: { cloud: 0.5, rain: 0, heavy: 0, dark: 0.06, snow: 0, fog: 1 },
  snow: { cloud: 0.94, rain: 0, heavy: 0.5, dark: 0.1, snow: 0.62, fog: 0.15 },
  blizzard: { cloud: 1, rain: 0, heavy: 0.2, dark: 0.32, snow: 1, fog: 0.62 },
}
const fields = ['cloud', 'rain', 'heavy', 'dark', 'snow', 'fog'] as const
/** Ticks over which one kind of weather gives way to the next. Clouds
 * gather before the rain and clear after it; fog comes and lifts slowly. */
const blend: Record<(typeof fields)[number], number> = {
  cloud: 300,
  rain: 220,
  heavy: 200,
  dark: 280,
  snow: 260,
  fog: 420,
}
const noise = (n: number) => {
  const s = Math.sin(n * 12.9898) * 43758.5453
  return s - Math.floor(s)
}

/** A value kept per season, read at a continuous point of the year: 0 is
 * the first day of spring, 4 the next. Each season holds its own value in
 * its middle and hands over to the next one smoothly, never on a day. */
export function annual(table: readonly number[], at: number) {
  const x = (((at - 0.5) % 4) + 4) % 4,
    i = Math.floor(x)
  return mix(table[i], table[(i + 1) % 4], smooth(x - i))
}
/** How cold the ground is at a continuous point of the year (as annual):
 * 1 through the winter. It turns over some four weeks around the first day
 * of winter and of spring (a day is about 26 ticks, a season 2400), so rain
 * becomes sleet before snow and puddles freeze over a while. */
export function frost(at: number) {
  const x = at < 1.5 ? at + 4 : at
  return smooth(clamp((x - 2.84) / 0.32)) * (1 - smooth(clamp((x - 3.84) / 0.32)))
}
/** Share of the broadleaf crowns in leaf at a fraction of the year: they
 * fill out over the first weeks of spring and are bare by early winter.
 * The crowns follow the same calendar tree by tree (canopy.ts). */
export function foliage(year: number) {
  const spring = year < 0.85 ? year : year - 1
  return smooth(clamp((spring - 0.01) / 0.11)) * (1 - smooth(clamp((year - 0.58) / 0.22)))
}

/** A visible stroke of lightning: where, when, and how bright now. */
export interface Stroke {
  tick: number
  at: Point
  /** 0 to 1, already limited for sensitive eyes. */
  light: number
  seed: number
}

/** Shared wind. A broad gust front runs over the land along the wind:
 * grass, crowns, smoke, rain and leaves all read the same field. */
export const gustField = `
uniform vec4 uWind;
float gustAt(vec2 p){
  vec2 d=uWind.xy,n=vec2(-d.y,d.x);
  float along=dot(p,d)*.3-uWind.w,across=dot(p,n);
  return smoothstep(-.6,1.1,sin(along+.33*sin(across*.11-uWind.w*.37))+.55*sin(.47*along+across*.083-uWind.w*.29));
}
/** Cat's paws: narrow streaks riding inside the gust fronts, at their pace. */
float pawsAt(vec2 p,float g){
  vec2 d=uWind.xy,n=vec2(-d.y,d.x);
  float along=dot(p,d)*.95-uWind.w*3.17,across=dot(p,n);
  float s=sin(along+1.7*sin(across*.23+along*.21)+.9*sin(across*.61-uWind.w*.5));
  return g*smoothstep(.1,.95,s);
}
`
export function gustAt(wind: T.Vector4, x: number, z: number) {
  const along = (x * wind.x + z * wind.y) * 0.3 - wind.w,
    across = z * wind.x - x * wind.y
  const s = Math.sin(along + 0.33 * Math.sin(across * 0.11 - wind.w * 0.37))
  const v = s + 0.55 * Math.sin(0.47 * along + across * 0.083 - wind.w * 0.29)
  return smooth(clamp((v + 0.6) / 1.7))
}

/** A sky set by hand, for duels and pictures. */
export type Forecast = { cloud: number; rain: number; wet: number; wind?: number }

/** The weather of the scene, derived from the rules' sky and the calendar.
 * Everything except the slow drying of the ground follows from the state
 * alone, so a game loaded in deep winter shows its snow at once. */
export class Climate {
  cloud = 0
  rain = 0
  heavy = 0
  dark = 0
  snow = 0
  fog = 0
  /** Wind strength 0 to 1 and the direction it blows towards. */
  wind = 0.15
  readonly breeze = new T.Vector4(1, 0, 0.15, 0)
  /** Ground darkened by rain, and the size of the puddles. Both dry slowly. */
  wet = 0
  pools = 0
  /** Cold of the season, 0 to 1: frozen ground, sleet near the turn. */
  frost = 0
  /** Snow lying on the ground and roofs, 0 to 1. */
  depth = 0
  /** Fallen leaves on the ground. */
  litter = 0
  /** Phase of autumn, or -1; phase of spring, or -1. */
  autumn = -1
  spring = -1
  /** Fraction of the year since the first day of spring, and the share of
   * broadleaf crowns in leaf. Both run without a step at the seasons. */
  year = 0
  leaves = 1
  /** Leaves let go per second, relative. */
  leafFall = 0
  /** Petals in the air in spring. */
  petals = 0
  /** Light of a stroke over the whole scene, and the glow inside the clouds. */
  flash = 0
  glow = 0
  /** The eye, dazzled by a stroke, sees the town darker for a moment. */
  dip = 0
  /** Now and then a rainbow when the sun comes out after rain. */
  bow = 0
  private peak = -99
  /** Where the current flash comes from, for the hard shadow. */
  readonly flashAt = new T.Vector3()
  readonly strokes: Stroke[] = []
  kind: AirKind = 'clear'
  season = 0
  private from: Look = { ...looks.clear }
  private target: Look = { ...looks.clear }
  private fromWind = 0.15
  /** Rain and snow as the kind of weather brings them, before the sleet. */
  private readonly fall = { rain: 0, snow: 0 }
  private since = -1
  private last = -1
  private pulses = [-99, -99]
  private gleam = -99
  /** Strokes already seen, and whether they may flash twice. */
  private readonly seen = new Map<number, boolean>()
  /** Rules' sky, or the plain forecast of a duel. */
  update(
    tick: number,
    season: number,
    phase: number,
    sky: Sky | undefined,
    forecast: Forecast | undefined,
    time: number,
    calm: boolean
  ) {
    const jump = this.last < 0 || tick < this.last - 1 || tick - this.last > 600
    const dt = jump ? 0 : tick - this.last
    this.last = tick
    let windTarget = 0.15
    if (sky && !forecast) {
      const kind = sky.kind
      if (sky.since !== this.since) {
        // A new spell: blend from wherever the old one had got to. After a
        // jump there is no memory, and a storm always gathered as clouds.
        if (jump || this.since < 0) {
          const before: AirKind = ['thunder', 'gale', 'blizzard'].includes(kind) ? 'clouds' : kind
          this.copy(this.from, looks[before])
          if (before === 'clouds' && kind !== 'clouds') this.gather(this.from, looks[kind], 1)
          this.fromWind = before === kind ? sky.wind / 100 : 0.4
        } else {
          for (const f of fields) this.from[f] = this[f]
          // Blend on from the rain and snow before they turned to sleet.
          this.from.rain = this.fall.rain
          this.from.snow = this.fall.snow
          this.fromWind = this.wind
        }
        this.since = sky.since
      }
      this.kind = kind
      const age = tick - sky.since,
        span = Math.max(1, sky.until - sky.since)
      const h = noise(sky.since * 0.013 + 1.7)
      this.copy(this.target, looks[kind])
      if (kind === 'rain') {
        // Some rains are a soft drizzle, most a steady country rain.
        const drizzle = h < 0.38
        this.target.rain = drizzle ? 0.42 : 0.74
        this.target.heavy = drizzle ? 0 : 0.45
        this.target.dark = drizzle ? 0.1 : 0.2
        this.target.rain *= 0.86 + 0.14 * Math.sin(age / 260 + h * 6)
      }
      if (kind === 'snow') this.target.heavy = h < 0.5 ? 0.85 : 0.25
      if (sky.ahead && kind === 'clouds') this.gather(this.target, looks[sky.ahead], smooth(clamp(age / span)))
      windTarget = sky.wind / 100
      // A cold front: the first gust runs ahead of the storm.
      if (kind === 'thunder') windTarget += 0.32 * smooth(clamp(age / 120)) * (1 - smooth(clamp((age - 260) / 300)))
      for (const f of fields) {
        // Drops wait for the clouds when they come and stop before they go.
        const rising = this.target[f] > this.from[f]
        const wait = f === 'rain' || f === 'snow' ? (rising ? 60 : 0) : f === 'cloud' && !rising ? 80 : 0
        this[f] = mix(this.from[f], this.target[f], smooth(clamp((age - wait) / blend[f])))
      }
      // Heavy drops arrive first, the curtain thickens behind them.
      if (kind === 'thunder') this.heavy = mix(this.from.heavy, 1, smooth(clamp(age / 120)))
      this.wind = mix(this.fromWind, windTarget, smooth(clamp(age / 120)))
      this.lightning(sky, tick, time, calm)
      const fair = kind === 'clear' || kind === 'clouds'
      // The soaking the spell began with: the rules dry it a step in two
      // seconds. A bow fades when the weather turns, never at once.
      const bow =
        fair && !sky.ahead && (sky.wet ?? 0) + age / 20 > 30 && noise(sky.since * 0.71 + 0.3) < 0.35
          ? smooth(clamp((age - 40) / 120)) *
            (1 - smooth(clamp((age - 600) / 400))) *
            (kind === 'clear' ? 1 : 0.6) *
            (1 - this.frost)
          : 0
      this.bow = jump ? bow : this.bow + clamp(bow - this.bow, -dt / 150, dt / 150)
    } else {
      this.bow = 0
      const f: Forecast = forecast ?? { cloud: 0.1, rain: 0, wet: 0 }
      const frozen = frost(season + phase) > 0.5
      this.kind = f.rain > 0.05 ? (frozen ? 'snow' : 'rain') : f.cloud > 0.5 ? 'clouds' : 'clear'
      this.cloud = f.cloud
      this.rain = f.rain
      this.snow = 0
      this.heavy = 0.4
      this.dark = 0.16 * f.rain
      this.fog = 0.1 * f.rain
      this.wind = f.wind ?? 0.15 + 0.2 * f.rain
      if (forecast) this.wet = f.wet
      this.strokes.length = 0
      this.flash = this.glow = this.dip = 0
    }
    // Around the turn of winter rain comes down as sleet, and the first and
    // last snow is wet: the rules' kind of weather changes on a day.
    const cold = frost(season + phase)
    this.fall.rain = this.rain
    this.fall.snow = this.snow
    if (cold > 0) {
      const fall = this.rain + this.snow
      this.snow = fall * cold * mix(0.85, 1, this.snow / Math.max(fall, 1e-6))
      this.rain = fall * (1 - cold)
    }
    this.frost = cold
    // Direction drifts slowly; gust fronts pass faster in a strong wind.
    const turn = 0.5 + 0.55 * Math.sin(tick / 7300) + 0.3 * Math.sin(tick / 2100 + 1.3)
    this.breeze.set(Math.cos(turn), Math.sin(turn), this.wind, this.breeze.w)
    if (!jump) this.breeze.w += (dt / 10) * (0.55 + 2.4 * this.wind)
    this.ground(tick, dt, jump, season, phase, sky, forecast)
  }
  private copy(into: Look, from: Look) {
    for (const f of fields) into[f] = from[f]
  }
  /** The sky darkens towards a coming storm, still dry. */
  private gather(into: Look, coming: Look, f: number) {
    into.cloud = mix(into.cloud, 1, f)
    into.dark = mix(into.dark, coming.dark * 0.75, f)
    into.fog = mix(into.fog, coming.fog * 0.5, f)
  }
  private ground(
    tick: number,
    dt: number,
    jump: boolean,
    season: number,
    phase: number,
    sky: Sky | undefined,
    forecast: unknown
  ) {
    this.season = season
    // Frozen ground takes no rain, and the puddles freeze over some days.
    const open = 1 - this.frost
    const raining = this.rain
    if (!forecast && sky?.wet !== undefined) {
      // The rules keep the soaking in the save, in whole steps each second.
      // Puddles need a soaked ground.
      const goal = clamp(sky.wet / 100) * open
      this.wet = jump || dt < 0 ? goal : this.wet + clamp(goal - this.wet, -0.004 * dt, 0.004 * dt)
      const pools = smooth(clamp((this.wet - 0.3) / 0.65))
      this.pools = jump || dt < 0 ? pools : this.pools + clamp(pools - this.pools, -0.004 * dt, 0.006 * dt)
    } else if (!forecast) {
      if (jump) {
        // Nothing remembered: soak the ground as far as this spell got.
        const age = sky ? tick - sky.since : 0
        this.wet = raining * smooth(clamp(age / 250))
        this.pools = open * clamp((raining * (0.4 + 0.6 * this.heavy) * age) / 1400)
      } else {
        const s = dt / 10
        const sun = 1 - this.cloud
        this.wet =
          raining > 0.02
            ? Math.min(1, this.wet + s * raining * 0.09)
            : Math.max(0, this.wet - s * (0.006 + 0.02 * sun))
        this.pools =
          raining > 0.02
            ? Math.min(1, this.pools + s * raining * (0.4 + 0.6 * this.heavy) * 0.0085)
            : Math.max(0, this.pools - s * (0.004 + 0.012 * sun))
        this.pools = Math.max(0, this.pools - s * 0.05 * this.frost)
      }
      this.wet = Math.min(this.wet, open)
    } else {
      this.wet = (forecast as { wet: number }).wet * open
      this.pools = this.wet * 0.8
    }
    // Snow builds up over the winter and fastest while it snows. It goes
    // in early spring, last on the shady side and the heaps along the lanes.
    let depth = 0
    if (!forecast && sky?.snow !== undefined) {
      // The rules know how much fell this winter. It begins to sink in the
      // last weeks of winter, though the rules keep it until spring.
      const x = season === 0 ? 4 + phase : season + phase
      depth = (sky.snow / 100) * (1 - 0.45 * smooth(clamp((x - 3.8) / 0.2)))
    } else if (season === 3) {
      depth = 0.7 * smooth(clamp((phase - 0.02) / 0.5))
      if (sky && (sky.kind === 'snow' || sky.kind === 'blizzard'))
        depth += 0.32 * smooth(clamp((tick - sky.since) / 900)) * (sky.kind === 'blizzard' ? 1 : 0.7)
      depth = Math.min(1, depth + 0.12 * smooth(clamp(phase / 0.08)) * this.snow)
    } else if (season === 0) depth = 0.7 * (1 - smooth(clamp(phase / 0.35)))
    // Whole steps settle softly: it settles quickly and thaws over some
    // weeks, the hollows and the shade last. A loaded game shows its snow
    // at once.
    if (!jump && dt >= 0) depth = this.depth + clamp(depth - this.depth, -0.0005 * dt, 0.0025 * dt)
    this.depth = depth
    // The thaw: melting snow soaks the ground and fills the hollows, as
    // the frost goes out of it towards spring. (In midwinter the ground is
    // frozen, so the gate there shows nothing.)
    const thaw = season === 0 || (season === 3 && phase > 0.5) ? open : 0
    const melt = thaw * smooth(clamp(depth / 0.25)) * smooth(clamp(depth / 0.08))
    if (melt > 0) {
      this.wet = Math.max(this.wet, (0.35 + 0.4 * melt) * smooth(clamp(melt / 0.2)))
      this.pools = Math.max(this.pools, 0.55 * melt)
    }
    this.autumn = season === 2 ? phase : -1
    this.spring = season === 0 ? phase : -1
    const year = (this.year = (season + phase) / 4)
    this.leaves = foliage(year)
    // Leaves come down from early autumn into the first weeks of winter,
    // as the crowns let them go (canopy.ts).
    this.leafFall = Math.sin(Math.PI * clamp((year - 0.56) / 0.27)) ** 1.3
    // The leaves settle over the winter, show again where the snow goes
    // and rot by summer.
    const thawed = 1 - smooth(clamp(depth / 0.35))
    this.litter =
      season === 2
        ? smooth(clamp((phase - 0.1) / 0.6))
        : season === 3
          ? thawed * (1 - 0.4 * smooth(phase))
          : season === 0
            ? 0.6 * thawed * (1 - smooth(clamp(phase / 0.3)))
            : 0
    this.petals = season === 0 ? Math.sin(Math.PI * clamp((phase - 0.12) / 0.5)) : 0
  }
  /** Strokes from the rules, and summer lightning inside the clouds. Never
   * more than two brightenings in a second; in calm motion a soft glow. */
  private lightning(sky: Sky, tick: number, time: number, calm: boolean) {
    const strokes = this.strokes
    strokes.length = 0
    let flash = 0
    for (const b of sky.bolts) {
      const age = (tick - b.tick) / 10
      if (age < 0 || age > 1.4) continue
      if (!this.seen.has(b.tick)) {
        if (this.seen.size > 32) this.seen.delete(this.seen.keys().next().value!)
        // The stroke and its return are two brightenings. Only one if the
        // clouds have just lit up.
        const twice = time - this.gleam > 1.2 && time - this.pulses[1] > 1
        this.seen.set(b.tick, twice)
        this.pulses[0] = this.pulses[1]
        this.pulses[1] = time
      }
      const twice = this.seen.get(b.tick)
      const seed = b.tick * 0.618 + b.at[0] * 3.1
      let light: number
      if (calm) light = 0.32 * Math.sin(Math.PI * clamp(age / 1.2)) ** 2
      else {
        // A bright first stroke and one return stroke, each over in an instant.
        const first = Math.exp(-age * 16) * (age < 0.09 ? 1 : 0.55)
        const again = twice && age > 0.24 ? Math.exp(-(age - 0.24) * 14) * 0.75 : 0
        light = Math.max(first, again) + 0.12 * Math.exp(-age * 3)
      }
      strokes.push({ tick: b.tick, at: b.at, light: Math.min(1, light), seed })
      if (light > flash) {
        flash = light
        this.flashAt.set(b.at[0], 0, b.at[1])
      }
    }
    this.flash = flash
    if (flash > 0.3) this.peak = time
    const after = time - this.peak
    // A clock set back must not turn the dazzle into a glare below zero.
    this.dip = calm || after < 0 || after > 2.5 ? 0 : 0.85 * Math.exp(-after * 1.7) * (1 - Math.min(1, flash * 2.5))
    // Distant lightning flickers inside the clouds between the strokes.
    let glow = 0
    if (this.kind === 'thunder' || (sky.ahead === 'thunder' && tick - sky.since > 150)) {
      const slot = Math.floor(time / 3.1)
      const at = slot * 3.1 + noise(slot * 1.31) * 2.2
      const age = time - at
      if (age >= 0 && age < 0.8 && flash < 0.05 && noise(slot * 7.7) < 0.6) {
        if (Math.abs(this.gleam - at) > 0.01 && time - this.pulses[1] > 1) this.gleam = at
        if (this.gleam === at)
          glow = calm ? 0.25 * Math.sin(Math.PI * clamp(age / 0.8)) : Math.exp(-age * 7) * (0.6 + 0.4 * noise(slot))
      }
    }
    this.glow = glow
  }
}
