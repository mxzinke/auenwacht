import type { App } from '../app'
import { built, engine, time, valour, type Job, type School, type Squad, type Troop } from '../state'
import { action, can, cost, goods, stat, stats, beds, help, type Sign } from './icons'
import { btn, meter, note, row } from './folio'

export const troopKinds: Troop[] = ['spear', 'bow', 'rider', 'ram', 'sword', 'halberd', 'crossbow', 'gun']
export const isTroop = (j: Job): j is Troop => (troopKinds as Job[]).includes(j)
/** The recruiting page of the march, by arm of service. */
export const musters: [string, Job[]][] = [
  ['Fußvolk', ['spear', 'sword', 'halberd']],
  ['Schützen', ['bow', 'crossbow']],
  ['Reiter', ['rider']],
  ['Gerät', ['ram', 'gun']],
  ['Rüstung', ['shield', 'mail']],
]
/** Strengths in a few words, for the list and for the tooltip. */
export const strengths: Partial<Record<Job, string>> = {
  spear: 'gut gegen Reiter',
  sword: 'gut gegen Fußvolk',
  halberd: 'gut gegen Reiter und Rüstung',
  bow: 'trifft weit, schwach im Nahkampf',
  crossbow: 'durchschlägt Schild und Ring',
  rider: 'schnell, stark im Anlauf',
  ram: 'bricht Tore und Mauern',
  gun: 'zerschlägt Mauern, braucht Pulver',
  shield: 'fängt Pfeile ab',
  mail: 'mildert jeden Hieb',
}
export const schools: Record<School, [string, string]> = {
  wall: ['Standfest', 'Nimmt ein Fünftel weniger Schaden.'],
  pace: ['Eilmarsch', 'Marschiert ein Viertel schneller.'],
  blade: ['Waffenmeister', 'Schlägt ein Fünftel härter zu.'],
}
export const valourNames = ['', 'Bewährt', 'Veteranen']

/** Coins all companies beyond the household ask for on each pay day. */
export function wages(a: App) {
  const m = a.catalog.march
  if (!m) return 0
  const pay = a.units
    .map(u => a.catalog.orders.find(o => o.job === u.kind)?.wage ?? 0)
    .sort((x, y) => x - y)
    .slice(m.works.household)
    .reduce((n, w) => n + w, 0)
  return a.state.trial === 0 ? Math.ceil(pay / 2) : pay
}
/** The building a company or a piece of armour waits for. */
export function needs(a: App, job: Job) {
  const o = a.catalog.orders.find(o => o.job === job)!
  const has = (k: 'drill' | 'smithy' | 'stable') => a.town.buildings.some(b => b?.kind === k && built(b))
  if (o.march && isTroop(job) && !engine(job) && !has('drill')) return 'Übungsplatz nötig'
  if (o.forge && !has('smithy')) return 'Schmiede nötig'
  if (job === 'rider' && !has('stable')) return 'Marstall nötig'
  return ''
}
/** The first ware of the price that the stores cannot give. */
export function missing(a: App, price: number[]) {
  const i = price.findIndex((n, j) => n > a.town.stock[j])
  return i < 0 ? '' : 'Nicht genug ' + goods[i]
}

/** One line in the army list: name, number, state and life. */
export function companyNote(u: Squad) {
  if (u.wounded) return 'Verwundet · ' + time(u.wounded)
  if (u.routed) return 'Auf der Flucht'
  if (u.entrance) return 'Auf den Zinnen'
  if (u.station !== null) return 'Zur Treppe'
  if (u.lesson) return 'Übt ' + schools[u.lesson.school][0]
  const marks = [
    valourNames[valour(u)],
    u.school ? schools[u.school][0] : '',
    u.shield ? 'Schild' : '',
    u.mail ? 'Kette' : '',
  ].filter(Boolean)
  return marks.join(' · ')
}

export function insignia(u: Squad) {
  if (u.wounded) return stat('plus', 'Verwundet', time(u.wounded), true)
  if (u.routed) return stat('back', 'Auf der Flucht', 'Flucht', true)
  if (u.entrance) return stat('home', 'Auf den Zinnen')
  if (u.station !== null) return stat('up', 'Zur Treppe')
  if (u.lesson) return stat('book', schools[u.lesson.school][0], time(u.lesson.left))
  const v = valour(u)
  const signs: Record<School, Sign> = { pace: 'faster', wall: 'home', blade: 'sword' }
  return (
    (v ? stat('spark', valourNames[v], v) : '') +
    (u.school ? stat(signs[u.school], schools[u.school].join(' · ')) : '') +
    (u.shield ? stat('shield', 'Schild') : '') +
    (u.mail ? stat('mail', 'Kettenhemd') : '')
  )
}

/** Drill, valour and pay of one company of the march. */
export function companyPage(a: App, u: Squad) {
  const m = a.catalog.march
  if (!m) return ''
  const v = valour(u)
  const lines = [
    stats(
      stat('spark', 'Erfahrung', valourNames[v] || 'Unerprobt'),
      stat('sword', 'Siege', u.feats + (v < 2 ? '/' + (v ? 5 : 2) : '')),
      help('Bewährt ab zwei Siegen, Veteranen ab fünf. Jede Stufe trifft härter und hält mehr aus.')
    ),
  ]
  if (u.routed) lines.push(note('Flucht zur Burg'))
  if (a.town.arrears)
    lines.push(
      stats(stat('sword', 'Sold ausstehend', '−20 %', true), help('Beim zweiten fehlenden Sold geht ein Trupp.'))
    )
  if (!engine(u.kind)) {
    const ground = a.town.buildings.findIndex(b => b?.kind === 'drill' && built(b))
    if (u.school)
      lines.push(
        '<div class="spread"><b>' + schools[u.school][0] + '</b><span>' + schools[u.school][1] + '</span></div>'
      )
    else if (u.lesson)
      lines.push(
        '<div class="spread"><b>Übt ' +
          schools[u.lesson.school][0] +
          '</b><span>' +
          time(u.lesson.left) +
          '</span></div>' +
          meter(1 - u.lesson.left / m.works.lesson) +
          note('Die Übung zählt nur auf dem Platz. Wer abberufen wird, macht später weiter.')
      )
    else {
      const busy = a.units.some(w => w.lesson && w.lesson.site === ground)
      const off =
        ground < 0
          ? 'Baut zuerst einen Übungsplatz.'
          : busy
            ? 'Auf dem Übungsplatz übt schon ein Trupp.'
            : !can(m.works.tuition, a.town.stock)
              ? missing(a, m.works.tuition) + '.'
              : ''
      lines.push(
        stats(
          stat(
            'book',
            'Übungsplatz',
            ground < 0 ? 'Übungsplatz fehlt' : busy ? 'Platz belegt' : 'Übung',
            ground < 0 || busy
          ),
          cost(m.works.tuition, a.town.stock),
          stat('time', 'Dauer', time(m.works.lesson))
        ) +
          '<div class="row schools">' +
          (Object.keys(schools) as School[])
            .map(k =>
              action(
                'teach:' + u.id + ':' + k,
                schools[k][0] + ' lernen',
                schools[k][0],
                'choice',
                !!off,
                off || schools[k][1]
              )
            )
            .join('') +
          '</div>'
      )
    }
  }
  return lines.join('')
}

/** Overview line for the garrison: count, sleeping places and pay. */
export function rollCall(a: App) {
  const pay = wages(a)
  return (
    stats(
      stat('shield', 'Trupps', a.units.length + '/' + a.catalog.maxArmy),
      beds(a.town.homes - a.town.residents),
      stat('time', 'Sold alle zwei Minuten', pay + ' Taler', !!a.town.arrears)
    ) +
    (a.town.arrears ? row(btn('panel:trade', 'Sold offen · ' + a.town.arrears + '×', false, false, 'Zum Markt')) : '')
  )
}

export const groupHead = (name: string) => '<h4 class="muster">' + name + '</h4>'
