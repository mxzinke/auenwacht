import type { App } from '../app'
import type { AirKind, Sky } from '../realm'
import { time, type Building } from '../state'

/** The weather by the rules, where the march has any. */
export const skyOf = (a: App): Sky | null => (a.state.realm?.sky && a.catalog.march?.sky ? a.state.realm.sky : null)

const names: Record<AirKind, string> = {
  clear: 'Klarer Himmel',
  clouds: 'Wolken',
  rain: 'Regen',
  thunder: 'Gewitter',
  gale: 'Sturm',
  fog: 'Nebel',
  snow: 'Schnee',
  blizzard: 'Schneesturm',
}
export const airName = (k: AirKind) => names[k]

/** One sentence: what the weather does right now. */
function effect(a: App, sky: Sky) {
  const m = a.catalog.march!.sky
  const said = m.effects[m.kinds.indexOf(sky.kind)]
  if (said) return said
  if (sky.kind === 'fog') return 'Nebel liegt im Tal. Er hält niemanden auf.'
  if (sky.ahead) return 'Noch arbeiten alle wie gewohnt.'
  return 'Das Wetter hält niemanden auf.'
}

/** What the gathering clouds bring, with a word of advice. */
function warning(a: App, sky: Sky) {
  if (!sky.ahead) return ''
  const left = Math.max(0, sky.until - a.state.tick)
  const when = left > 0 ? ' in ' + time(left) : ' gleich'
  const spire = Math.round(a.catalog.march!.sky.spire)
  const advice: Partial<Record<AirKind, string>> = {
    thunder:
      'Kirche, Münster und Wachtturm ziehen Blitze an und schützen die Dächer bis ' +
      spire +
      ' Schritt um sich. Haltet einen Trupp am Brunnen bereit.',
    gale: 'Die Mühlen mahlen schneller, Fischer und Bauleute warten ab.',
    blizzard: 'Träger kommen kaum voran. Holt Holz und Speise vorher herein.',
  }
  return '<p class="sky-ahead"><b>' + names[sky.ahead] + when + '.</b> ' + (advice[sky.ahead] ?? '') + '</p>'
}

/** The weather paragraph in the almanac. */
export function skyNote(a: App) {
  const sky = skyOf(a)
  if (!sky) return ''
  return (
    '<p class="sky-now"><b>' +
    names[sky.kind] +
    (sky.kind === 'clouds' && sky.ahead ? ', dunkel' : '') +
    '.</b> ' +
    effect(a, sky) +
    '</p>' +
    warning(a, sky)
  )
}

/** Why a house stands still because of the weather, or nothing. */
export function weatherHold(a: App, b: Building) {
  const sky = skyOf(a)
  if (!sky) return ''
  const stormy = sky.kind === 'thunder' || sky.kind === 'gale' || sky.kind === 'blizzard'
  if (b.kind === 'fisher' && stormy) return names[sky.kind] + ' · kein Boot fährt hinaus'
  if (b.kind === 'hunter' && stormy) return names[sky.kind] + ' · niemand jagt'
  if (b.phase === 'building' && (sky.kind === 'gale' || sky.kind === 'blizzard'))
    return names[sky.kind] + ' · die Bauleute warten ab'
  return ''
}

/** Whatever the weather helps or hinders a little, for the line under the state. */
export function weatherNote(a: App, b: Building) {
  const sky = skyOf(a)
  if (!sky) return ''
  if (sky.kind === 'rain' && (b.kind === 'farm' || b.kind === 'vineyard' || b.kind === 'hops'))
    return 'Der Regen lässt es schneller wachsen.'
  if (sky.kind === 'rain' && b.kind === 'kiln') return 'Im Regen schwelt der Meiler langsamer.'
  if (sky.kind === 'gale' && b.kind === 'mill') return 'Der Sturm treibt die Flügel, es geht schneller.'
  return ''
}

/** The picture in the dial follows the rules where there are any. */
export function dialSky(a: App) {
  const sky = skyOf(a)
  if (!sky) return null
  const k = sky.kind
  return {
    kind: k,
    cloud:
      k === 'clear' ? (sky.ahead ? 0.5 : 0) : k === 'fog' ? 0.4 : k === 'clouds' ? (sky.ahead ? 0.9 : 0.6) : 0.85,
    rain: k === 'rain' || k === 'thunder' || k === 'snow' || k === 'blizzard',
    snow: k === 'snow' || k === 'blizzard',
    dark: !!sky.ahead || k === 'thunder' || k === 'blizzard',
  }
}
