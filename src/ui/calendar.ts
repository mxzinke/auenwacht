import type { App } from '../app'
import { dialSky, skyNote, skyOf } from './weather'
import { harvest } from '../realm'
import { escape } from './icons'

const months = [
  'Januar',
  'Februar',
  'März',
  'April',
  'Mai',
  'Juni',
  'Juli',
  'August',
  'September',
  'Oktober',
  'November',
  'Dezember',
]
const lengths = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
const quarters = [
  [2, 3, 4],
  [5, 6, 7],
  [8, 9, 10],
  [11, 0, 1],
]
/** The short games know no harvest, but their days pass at the same pace. */
const ordinaryYear = 9600
const names = ['Frühling', 'Sommer', 'Herbst', 'Winter']

export interface Day {
  day: number
  month: number
  year: number
  season: number
  /** Position within the year that began on the first of March. */
  turn: number
  text: string
}
/** Every quarter of the simulated year covers exactly its own three months,
 * so the date and the season of the rules always change together. */
export function today(tick: number, year = ordinaryYear): Day {
  const quarter = year / 4,
    season = Math.floor(tick / quarter) % 4,
    first = 1404 + Math.floor(tick / year)
  const calendar = quarters[season].map(month => {
    const y = first + Number(season === 3 && month < 2)
    return { month, year: y, days: lengths[month] + Number(month === 1 && y % 4 === 0) }
  })
  let n = Math.floor(((tick % quarter) / quarter) * calendar.reduce((sum, m) => sum + m.days, 0))
  for (const m of calendar) {
    if (n < m.days)
      return {
        day: n + 1,
        month: m.month,
        year: m.year,
        season,
        turn: (tick % year) / year,
        text: n + 1 + '. ' + months[m.month] + ' ' + m.year,
      }
    n -= m.days
  }
  throw Error('Beyond the last day of a season')
}

const feasts: [day: number, month: number, name: string, saying: string][] = [
  [17, 2, 'Gertrud', 'Sankt Gertrud schickt die Gärtner hinaus und die Mäuse gleich mit.'],
  [25, 2, 'Mariä Verkündigung', 'Die Schwalben kommen heim. Die Zugvögel zahlen keinen Zoll.'],
  [23, 3, 'Georgi', 'Man treibt man das Vieh hinaus und mustert die Pferde.'],
  [30, 3, 'Walpurgis', 'In dieser Nacht hängt man Besen besser unter Aufsicht.'],
  [25, 4, 'Urban', 'Sankt Urban bestimmt den Wein. Der Müller bestimmt mit.'],
  [24, 5, 'Johannis', 'Feuer auf allen Höhen. Wer springt, springt bitte über das kleine.'],
  [25, 6, 'Jakobi', 'Nun wird das erste Korn geschnitten und das letzte alte Brot verziehen.'],
  [15, 7, 'Mariä Himmelfahrt', 'Heute werden Kräuter gebunden. Die ganze Burg riecht nach Salbei.'],
  [24, 7, 'Bartholomäi', 'Bartholomäus schickt den Sommer schlafen und den Schäfer zur Schur.'],
  [29, 8, 'Michaelis', 'Es ist Zahltag. Selten sind die Leute so schwer zu finden.'],
  [16, 9, 'Gallus', 'Sankt Gallus lässt den Schnee nach dem Weg fragen.'],
  [1, 10, 'Allerheiligen', 'Die Kerzen brennen für alle, die vor uns hier wohnten.'],
  [11, 10, 'Martini', 'Die Gänse sind an diesem Tag auffallend still.'],
  [6, 11, 'Sankt Nikolaus', 'Die Kinder stellen Schuhe vor die Tür. Die Wache auch.'],
  [25, 11, 'Christfest', 'Die Glocken läuten den ganzen Tag. Heute zankt nicht einmal der Koch.'],
  [6, 0, 'Dreikönig', 'Drei Könige ziehen von Tür zu Tür. Zwei davon sind Müllerburschen.'],
  [2, 1, 'Lichtmess', 'Heute werden Kerzen geweiht und Knechte neu gedungen.'],
  [22, 1, 'Petri Stuhlfeier', 'Der Winter packt langsam. Er hat viel Gepäck.'],
]
export function feast(d: Day) {
  const now = d.month * 30.5 + d.day
  for (const [day, month, name, saying] of feasts) {
    const gap = month * 30.5 + day - now
    if (gap > -3 && gap <= 9) return { name, saying, gap: Math.max(0, Math.ceil(gap)) }
  }
}

export const yearOf = (a: App) => a.catalog.march?.year ?? ordinaryYear
/** The line below the date, and the page that opens on a tap. */
export function seasonLine(d: Day) {
  const f = feast(d)
  return f && f.gap <= 1 ? f.name : names[d.season]
}
function outside(a: App, { season }: Day) {
  const { cloud, rain, wet } = a.world.air
  if (rain > 0.06) return season === 3 ? 'Es schneit.' : 'Es regnet.'
  if (cloud > 0.5) return 'Wolken ziehen über das Land.'
  if (wet > 0.3 && season !== 3) return 'Der Regen ist abgezogen.'
  return a.night > 0.5 ? 'Die Nacht ist klar.' : 'Der Himmel ist klar.'
}
/** The peasants' rule for a year out of the ordinary. */
function cropSaying(a: App) {
  const c = a.state.realm?.diet.crop
  if (!c) return ''
  return c < 0
    ? '<p class="crop lean"><b>Ein mageres Jahr.</b> Ist der Mai recht heiß und trocken, kriegt der Bauer kleine Brocken.</p>'
    : '<p class="crop fat"><b>Ein fettes Jahr.</b> Ist der Mai kühl und nass, füllt\'s dem Bauern Scheun und Fass.</p>'
}
export function almanac(a: App) {
  const d = today(a.state.tick, yearOf(a)),
    f = feast(d),
    m = a.catalog.march
  const crops = m && a.state.realm ? harvest(a.state, m).split(' · ')[1] : 'Im Tal bleibt es mild.'
  return (
    '<h3>' +
    names[d.season] +
    '</h3>' +
    // Where the rules know the weather, they speak for it.
    (skyOf(a) ? skyNote(a) + '<p>' + escape(crops) + '</p>' : '<p>' + outside(a, d) + ' ' + escape(crops) + '</p>') +
    cropSaying(a) +
    (f
      ? '<p class="feast"><b>' +
        (f.gap === 0 ? 'Heute ist ' : f.gap === 1 ? 'Morgen ist ' : 'In ' + f.gap + ' Tagen ist ') +
        f.name +
        '.</b> ' +
        f.saying +
        '</p>'
      : '')
  )
}

const ring = (i: number) => {
  const a = (i / 4) * Math.PI * 2 + 0.09,
    b = ((i + 1) / 4) * Math.PI * 2 - 0.09,
    p = (t: number) => (24 + 22 * Math.sin(t)).toFixed(2) + ' ' + (24 - 22 * Math.cos(t)).toFixed(2)
  return `<path class="quarter" d="M${p(a)}A22 22 0 0 1 ${p(b)}"/>`
}
/** Sun and moon ride on one hand, as in the heavens above the valley. The
 * outer ring is the year, beginning in March at the top. */
export const dial = `<svg id="dial" viewBox="0 0 48 48" aria-hidden="true">
  <defs><clipPath id="sky-edge"><circle cx="24" cy="24" r="17.5"/></clipPath></defs>
  <g clip-path="url(#sky-edge)">
    <circle id="sky" cx="24" cy="24" r="18"/>
    <g id="sky-hand"><circle class="sun" cx="24" cy="13.4" r="4.4"/><path class="moon" d="M27.6 37.4a4.6 4.6 0 1 1-5.4-6 5.4 5.4 0 0 0 5.4 6Z"/></g>
    <path class="cloud" d="M12 27a5 5 0 0 1 1-9.900 7.500 7.500 0 0 1 14.200-1.600A5.900 5.900 0 0 1 33.500 27Z"/>
    <path class="rain" d="M15 30l-1.500 4M21.500 30l-1.500 4M28 30l-1.500 4"/>
    <path class="bolt" d="M24 25.500l-3 5h3l-2 5 5-6.500h-3l2-3.500Z"/>
    <path class="gust" d="M7 14h14q3 0 3-2.500M9 19h18q3.500 0 3.500 3M6 23.500h9"/>
    <path class="mist" d="M6 22h36M4 26h40M8 30h32"/>
    <path class="hills" d="M4 29q8-6 15-2.4T32 26q6-2.6 12 1v18H4Z"/>
  </g>
  ${[0, 1, 2, 3].map(ring).join('')}
  <circle id="year-hand" cx="24" cy="2" r="2.5"/>
</svg>`

export class Dial {
  private shown = ''
  draw(a: App) {
    const d = today(a.state.tick, yearOf(a))
    const angle = Math.round(a.sun * 57.29578),
      night = Math.round(a.night * 20) / 20,
      turn = Math.round(d.turn * 360)
    const rules = dialSky(a)
    const { cloud, rain } = a.world.air,
      gray = Math.round((rules ? rules.cloud : cloud) * 10) / 10,
      wet = rules ? rules.rain : rain > 0.06,
      snow = rules ? rules.snow : wet && d.season === 3
    const key = [angle, night, turn, gray, wet, snow, rules?.kind, rules?.dark].join('/')
    if (key === this.shown) return
    this.shown = key
    const at = (id: string) => document.getElementById(id)!
    at('sky-hand').setAttribute('transform', `rotate(${angle} 24 24)`)
    at('year-hand').setAttribute('transform', `rotate(${turn} 24 24)`)
    const face = at('dial')
    face.style.setProperty('--cloud', String(gray > 0.35 ? gray : 0))
    face.classList.toggle('raining', wet)
    face.classList.toggle('snowing', snow)
    face.dataset.air = rules?.kind ?? ''
    face.classList.toggle('brooding', !!rules?.dark)
    const dusk = Math.sin(Math.PI * night)
    at('sky').style.fill =
      `hsl(${205 - dusk * 175} ${(48 - night * 12) * (1 - gray * 0.5)}% ${70 - night * 55 - dusk * 6}%)`
    document.querySelectorAll('#dial .quarter').forEach((el, i) => el.classList.toggle('now', i === d.season))
  }
}
