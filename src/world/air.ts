import * as T from 'three'
import { clamp, mix } from '../state'
import { smooth, tau } from './random'
import { annual } from './climate'

/** Seamless billows. Red and green hold two independent layers. */
function billows() {
  const n = 256
  const layer = (seed: number) => {
    const out = new Float32Array(n * n)
    let lo = Infinity,
      hi = -Infinity
    const at = (x: number, y: number, s: number) => {
      let h = Math.imul(x + 37 * s, 0x1f1f1f1f) ^ Math.imul(y + seed, 0x5f356495)
      h = Math.imul(h ^ (h >>> 15), 0x2c1b3c6d)
      h = Math.imul(h ^ (h >>> 12), 0x297a2d39)
      return ((h ^ (h >>> 15)) >>> 0) / 4294967295
    }
    for (let y = 0; y < n; y++)
      for (let x = 0; x < n; x++) {
        let v = 0,
          a = 1
        for (let f = 4; f <= 64; f *= 2, a *= 0.55) {
          const u = (x * f) / n,
            w = (y * f) / n
          const i = Math.floor(u),
            j = Math.floor(w)
          const s = smooth(u - i),
            t = smooth(w - j)
          const k = (i + 1) % f,
            l = (j + 1) % f
          const q = mix(mix(at(i, j, f), at(k, j, f), s), mix(at(i, l, f), at(k, l, f), s), t)
          v += a * (1 - Math.abs(2 * q - 1) * 0.55 - 0.4 * q)
        }
        out[y * n + x] = v
        lo = Math.min(lo, v)
        hi = Math.max(hi, v)
      }
    return out.map(v => (v - lo) / (hi - lo))
  }
  const a = layer(11),
    b = layer(531)
  const data = new Uint8Array(n * n * 4)
  for (let i = 0; i < n * n; i++) {
    data[i * 4] = a[i] * 255
    data[i * 4 + 1] = b[i] * 255
    data[i * 4 + 3] = 255
  }
  const t = new T.DataTexture(data, n, n)
  t.wrapS = t.wrapT = T.RepeatWrapping
  t.magFilter = T.LinearFilter
  t.minFilter = T.LinearMipmapLinearFilter
  t.generateMipmaps = true
  t.needsUpdate = true
  return t
}

/** The vault above the hills. Needs uSun, uSunlight, uMist, uClouds,
 * uCover and uNight from the surrounding shader. */
export const skyDome = `
uniform vec3 uZenith;
uniform float uBow;
// Where the cloud deck ends: low on the horizon, on the side of the sun.
float stripe(vec3 ray){
  vec2 toward=normalize(uSun.xz+vec2(.31,.17)*(1.-length(uSun.xz)));
  float side=max(0.,dot(normalize(ray.xz+vec2(1e-4)),toward));
  return side*side*smoothstep(.16,.0,abs(ray.y-.02));
}
vec3 heaven(vec3 ray,float time){
  float up=clamp(ray.y,0.,1.);
  vec3 c=mix(uMist,uZenith,pow(up,.52));
  float facing=max(0.,dot(ray,uSun));
  float gap=uCover.w>.001?stripe(ray):0.;
  c+=vec3(.95,.86,.62)*uCover.w*gap*.5;
  c+=uSunlight*(.16*pow(facing,6.)+.5*pow(facing,90.)+(uNight>.5?2.4:7.)*smoothstep(.99955,.9998,facing));
  if(ray.y>.012){
    vec2 q=ray.xz/(ray.y+.16);
    if(uNight>.35){
      vec2 cell=floor(q*90.),f=fract(q*90.)-.5;
      float h=fract(sin(dot(cell,vec2(12.9898,78.233)))*43758.5453);
      c+=vec3(.8,.87,1.)*step(.985,h)*smoothstep(.22,.0,length(f))*(uNight-.35)*(.5+.5*sin(time*(1.+3.*h)+h*70.))*smoothstep(.02,.3,ray.y);
    }
    vec2 g=q*.115+time*vec2(.0021,.0009);
    float d=texture2D(uClouds,g).r*.62+texture2D(uClouds,g*2.7+.31).g*.38;
    float edge=uCover.x+.02;
    float cloud=smoothstep(edge,edge+.24,d)*smoothstep(.01,.17,ray.y);
    float ahead=texture2D(uClouds,g+uSun.xz*.021).r;
    float lit=clamp(.62+1.7*(d-ahead)+.5*pow(facing,4.),.18,1.35);
    c=mix(c,uMist*.62+uSunlight*.34*lit,cloud*.86*(1.-.75*uCover.w*gap));
    // A bow at 42 degrees around the point opposite the sun, red outside.
    if(uBow>.001){
      float x=(acos(clamp(dot(ray,-uSun),-1.,1.))-.733)/.035;
      if(abs(x)<1.2){
        vec3 bow=clamp(vec3(1.-abs(x-.6)*1.6,1.-abs(x)*1.6,1.-abs(x+.6)*1.6),0.,1.);
        c+=bow*uBow*.16*(1.-cloud*.7);
      }
    }
    // Lightning lights the billows from within, strongest in their bellies.
    if(uCover.z>.001){
      float billow=smoothstep(.35,.75,texture2D(uClouds,q*.05+floor(time*.33)*.371).g);
      c+=vec3(.6,.64,.86)*uCover.z*cloud*(.3+.9*smoothstep(.3,.8,d))*(.25+1.5*billow);
    }
  }
  return c;
}
`

const keys = ['sun', 'sky', 'soil', 'mist', 'zenith', 'shadows', 'lights'] as const
type Key = (typeof keys)[number]
interface Mood extends Record<Key, number> {
  power: number
  ambient: number
  exposure: number
  valley: number
}
/** Five hours a painter would choose. Every other minute is mixed. */
const moods: Record<'noon' | 'gold' | 'rose' | 'dusk' | 'night', Mood> = {
  noon: {
    sun: 0xfff0d4,
    power: 3.55,
    sky: 0xb9cdf6,
    soil: 0x9a8a63,
    ambient: 1.85,
    mist: 0xb7d0de,
    zenith: 0x3f79bd,
    shadows: 0xf3f8ff,
    lights: 0xfffaf0,
    exposure: 1.16,
    valley: 0.012,
  },
  gold: {
    sun: 0xffb064,
    power: 3.9,
    sky: 0xb6b3e0,
    soil: 0x9a7355,
    ambient: 1.6,
    mist: 0xe9b98f,
    zenith: 0x5a78ae,
    shadows: 0xeeeeff,
    lights: 0xfff2df,
    exposure: 1.2,
    valley: 0.034,
  },
  rose: {
    sun: 0xffb58a,
    power: 3.1,
    sky: 0xb9bce8,
    soil: 0x8d7a72,
    ambient: 1.6,
    mist: 0xe6bfb5,
    zenith: 0x6d8fc4,
    shadows: 0xf0f0ff,
    lights: 0xfff3ea,
    exposure: 1.2,
    valley: 0.075,
  },
  dusk: {
    sun: 0xff8f62,
    power: 1.5,
    sky: 0x8088cf,
    soil: 0x6a566e,
    ambient: 1.5,
    mist: 0x8d7fa6,
    zenith: 0x2f437f,
    shadows: 0xe6eaff,
    lights: 0xfff0e4,
    exposure: 1.32,
    valley: 0.03,
  },
  night: {
    sun: 0x9dbcff,
    power: 1.55,
    sky: 0x5673b8,
    soil: 0x343a5c,
    ambient: 1.05,
    mist: 0x20345c,
    zenith: 0x0b1531,
    shadows: 0xe0e9ff,
    lights: 0xfff6ea,
    exposure: 1.3,
    valley: 0.02,
  },
}
const pick = new T.Color()

/** Weather, haze and the colour of light, shared by the lamps of the scene
 * and by the last passes over the picture. */
export class Air {
  readonly uniforms = {
    uClouds: { value: billows() },
    uSun: { value: new T.Vector3(0, 1, 0) },
    uSunlight: { value: new T.Color() },
    uMist: { value: new T.Color() },
    uZenith: { value: new T.Color() },
    uShadows: { value: new T.Color(1, 1, 1) },
    uLights: { value: new T.Color(1, 1, 1) },
    uCover: { value: new T.Vector4(0.56, 0.5, 0, 0) },
    uFogRange: { value: new T.Vector2() },
    uGate: { value: new T.Vector3(-6.6, -5.4, 0) },
    uValley: { value: new T.Vector2(0.01, 2) },
    uTime: { value: 0 },
    uNight: { value: 0 },
    uRain: { value: 0 },
    /** How soaked the ground still is. Dries long after the last drop. */
    uWet: { value: 0 },
    /** x puddles, y snow on the ground, z fallen leaves, w drops falling now. */
    uGround: { value: new T.Vector4() },
    /** Wind towards x, z, strength 0..1 and the clock of the gust fronts. */
    uWind: { value: new T.Vector4(1, 0, 0.15, 0) },
    /** Wheel ruts and trodden lanes, in the layout of the land's map. */
    uRuts: { value: null as T.Texture | null },
    /** The same for the town alone, finer, and where that sheet lies. */
    uLanes: { value: null as T.Texture | null },
    uClose: { value: new T.Vector4(0, 0, 1, 1) },
    /** Corner of the land. */
    uField: { value: new T.Vector4() },
    /** The first surface seen from above, see Roofline. */
    uTop: { value: null as T.Texture | null },
    uTopMatrix: { value: new T.Matrix4() },
    uTopRange: { value: new T.Vector3() },
    /** One metre in the texture space of the landscape. */
    uSpan: { value: new T.Vector2(1 / 300, 1 / 240) },
    /** A rainbow opposite the sun, 0 to 1. */
    uBow: { value: 0 },
    /** How dark it is outside, 0 to 1, from the hour and the weather.
     * Windows and lanterns are lit by it, also under a thunderhead. */
    uGloom: { value: 0 },
    uExposure: { value: 1 },
    uBrush: { value: 0.6 },
  }
  threshold = 1
  /** 0 clear, 1 overcast. Rain only falls from a closed sky. */
  cloud = 0
  rain = 0
  wet = 0
  /** Storm clouds swallowing the light, valley fog, falling snow. */
  dark = 0
  fog = 0
  snow = 0
  /** A stroke lights the scene; distant lightning only the clouds. */
  flash = 0
  glow = 0
  /** The dazzled eye right after a stroke. */
  dip = 0
  bow = 0
  readonly sky = new T.Color()
  readonly soil = new T.Color()
  power = 1
  ambient = 1
  /** Mix the palette for an hour of the day and a degree of darkness.
   * `season` runs on through the year: 0 first day of spring, 4 the next. */
  paint(angle: number, night: number, season: number) {
    const winter = annual([0, 0, 0, 1], season)
    const evening = Math.sin(angle) > 0
    const low = moods[evening ? 'gold' : 'rose']
    // night runs 0 in daylight, about 0.4 at the horizon, 1 after dark.
    const height = Math.cos(angle)
    const warm = smooth(clamp((0.62 - height) / 0.5))
    const stops: [Mood, number][] = [
      [moods.noon, (1 - warm) * (1 - smooth(clamp(night / 0.25)))],
      [low, 0],
      [moods.dusk, 0],
      [moods.night, smooth(clamp((night - 0.55) / 0.35))],
    ]
    const rest = Math.max(0, 1 - stops[0][1] - stops[3][1])
    const after = smooth(clamp((night - 0.2) / 0.36))
    stops[1][1] = rest * (1 - after)
    stops[2][1] = rest * after
    const u = this.uniforms
    const gray = this.cloud * 0.8
    const into: Record<Key, T.Color> = {
      sun: u.uSunlight.value,
      sky: this.sky,
      soil: this.soil,
      mist: u.uMist.value,
      zenith: u.uZenith.value,
      shadows: u.uShadows.value,
      lights: u.uLights.value,
    }
    for (const key of keys) into[key].setRGB(0, 0, 0)
    let power = 0,
      ambient = 0,
      exposure = 0,
      valley = 0
    for (const [mood, weight] of stops) {
      if (!weight) continue
      for (const key of keys) {
        pick.setHex(mood[key])
        into[key].r += pick.r * weight
        into[key].g += pick.g * weight
        into[key].b += pick.b * weight
      }
      power += mood.power * weight
      ambient += mood.ambient * weight
      exposure += mood.exposure * weight
      valley += mood.valley * weight
    }
    // A closed sky takes the sun away and spreads its light evenly. Storm
    // clouds swallow it; the lit windows keep the town readable underneath.
    const dark = this.dark
    this.power = power * (1 - 0.72 * gray) * (1 - 0.9 * dark)
    this.ambient = ambient * (1 + 0.12 * gray) * (1 - 0.55 * dark) * (1 - 0.45 * this.dip) + 0.15 * this.flash
    exposure *= 1 - 0.18 * this.dip
    const dull = (c: T.Color, k: number) => {
      const l = 0.21 * c.r + 0.72 * c.g + 0.07 * c.b
      c.lerp(pick.setRGB(l * 0.94, l * 0.99, l * 1.06), k)
    }
    dull(into.sun, gray * 0.7)
    dull(into.mist, gray * 0.6)
    dull(into.zenith, gray * 0.75)
    into.zenith.lerp(into.mist, gray * 0.6)
    into.mist.multiplyScalar(1 - 0.2 * this.rain)
    into.mist.lerp(pick.setHex(0xdfe9f2).multiplyScalar(mix(1, 0.12, night)), 0.3 * winter)
    // A gathering thunderhead is leaden green; once it pours, black-blue.
    // Driving snow is white, fog pearl.
    const late = mix(1, 0.25, night),
      wet = 0.7 * smooth(clamp(this.rain / 0.8))
    const lead = pick.setRGB(mix(0.3, 0.16, wet), mix(0.37, 0.19, wet), mix(0.31, 0.26, wet))
    into.mist.lerp(lead.multiplyScalar(late), dark * 0.92)
    into.zenith.lerp(
      pick.setRGB(mix(0.13, 0.05, wet), mix(0.17, 0.07, wet), mix(0.15, 0.12, wet)).multiplyScalar(late),
      dark
    )
    into.sky.lerp(pick.setRGB(mix(0.5, 0.4, wet), mix(0.6, 0.46, wet), mix(0.52, 0.6, wet)), dark * 0.7)
    into.soil.lerp(pick.setRGB(0.24, 0.25, 0.2), dark * 0.5)
    into.sun.lerp(pick.setRGB(0.78, 0.86, 0.74), dark * 0.6)
    into.mist.lerp(
      pick.setRGB(0.78, 0.82, 0.86).multiplyScalar(mix(1, 0.15, night)),
      this.snow * 0.45 + this.fog * 0.4
    )
    into.sun.multiplyScalar(1 - 0.3 * this.fog)
    if (this.flash > 0) {
      const f = Math.min(1, this.flash)
      // Lightning is cold and comes from one place. The ground light turns
      // blue-white, the far distance stays dark, so it reads as a flash.
      into.sky.lerp(pick.setRGB(0.5, 0.58, 0.95), f)
      into.soil.lerp(pick.setRGB(0.2, 0.22, 0.36), f)
      into.mist.lerp(pick.setRGB(0.42, 0.47, 0.72), f * 0.45)
      into.zenith.lerp(pick.setRGB(0.3, 0.33, 0.52), f * 0.4)
      into.lights.lerp(pick.setRGB(0.84, 0.9, 1.1), f)
      into.shadows.lerp(pick.setRGB(0.82, 0.86, 1.05), f)
    }
    // Lamps are lit at dusk, and in the middle of the day under a storm.
    const gloom = clamp(0.82 * dark + 0.12 * this.rain * this.cloud + 0.1 * this.fog)
    u.uGloom.value = Math.max(clamp((night - 0.09) * 1.38), gloom * (1 - 0.6 * Math.min(1, this.flash * 2)))
    u.uNight.value = night
    u.uExposure.value = exposure
    u.uRain.value = this.rain
    // Frozen ground is dry already (climate.ts).
    u.uWet.value = this.wet
    const autumn = annual([1, 0.8, 1.6, 1.35], season)
    // Fog rises from the meadows and lies low over the water.
    // In the morning a low fog lies over the meadows and the lake, most
    // after a wet night; it burns off as the sun climbs.
    const morning = evening ? 0 : warm * (1 - smooth(clamp((night - 0.3) / 0.3)))
    // Autumn is its season. On a summer morning the town stays in sight.
    const dawn =
      morning *
      (0.5 + 0.5 * Math.min(1, this.wet * 2)) *
      (1 - this.cloud * 0.4) *
      annual([0.55, 0.35, 0.9, 0.5], season)
    u.uValley.value.set(
      valley * autumn * (1 + 1.6 * this.rain) + 0.075 * this.fog + 0.02 * this.snow + 0.045 * dawn,
      1.55 + 1.1 * this.fog - 0.5 * dawn
    )
    u.uBow.value = this.bow * (1 - night) * smooth(clamp((0.8 - height) / 0.35)) * (1 - 0.8 * this.rain)
    u.uCover.value.set(
      mix(0.6, 0.3, this.cloud),
      0.62 * (1 - night * 0.6) * (1 - gray * 0.7),
      this.glow + this.flash * 0.6,
      // A strip of light left at the horizon under the thunderhead.
      dark * (1 - night) * (1 - 0.6 * this.fog)
    )
    this.threshold = mix(1.05, 0.5, night)
  }
  dispose() {
    this.uniforms.uClouds.value.dispose()
  }
}

/** Repeatable weather for a tick. Spells last for minutes and never jump. */
export function weather(tick: number, season: number, seed = 0) {
  const now = spell(tick, season, seed)
  let wet = now.rain
  for (let i = 1; i <= 4; i++) wet = Math.max(wet, spell(tick - i * 90, season, seed).rain * (1 - i * 0.2))
  return { ...now, wet }
}
function spell(tick: number, season: number, seed: number) {
  const t = tick / 1500 + seed * 0.37
  // Every lord arrives on a dry road.
  const dry = smooth(clamp((tick - 1500) / 1400))
  const wave =
    Math.sin(t * 1.03 + 0.4) * 0.5 + Math.sin(t * 0.613 + 2.1) * 0.34 + Math.sin(t * 1.77 + (seed % 7) * tau) * 0.24
  const wet = [0.06, -0.04, 0.12, 0.1][season] ?? 0
  const cloud = smooth(clamp((wave + wet - 0.12) / 0.62))
  return { cloud, rain: smooth(clamp((wave + wet - 0.56) / 0.24)) * dry }
}
