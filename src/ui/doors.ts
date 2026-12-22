import type { App } from '../app'
import type { Panel } from './settings'
import type { Kind } from '../state'
import type { Duty } from '../realm'
import { action, svg, toggle, type Sign } from './icons'

/** The few places the lord can turn to. Each appears once it has a purpose. */
export const doors = ['build', 'folk', 'guard', 'court', 'map'] as const
export type Door = (typeof doors)[number]
/** What the player has come across so far. It travels with the chronicle,
 * beside the view and the companies. The simulation knows nothing of it. */
export interface Desk {
  doors: Door[]
  /** Letters that were opened once and now wait at court. */
  read: string[]
  /** Chapters of the foundation the steward has already remarked upon. */
  told: number
  /** The last feud letter laid on the table. */
  feud: number
  /** What the last lord demanded, for the receipt. */
  demand?: number[]
  /** The last barrel merchant or ransom note laid on the table. */
  plot?: number
  /** Leaves on the linden when it was last looked at. */
  leaves?: number
}
export const newDesk = (): Desk => ({ doors: [], read: [], told: -1, feud: 0 })
export function readDesk(raw: unknown): Desk | undefined {
  const d = raw as Partial<Desk> | undefined
  if (!d || !Array.isArray(d.doors) || !Array.isArray(d.read)) return
  return {
    doors: doors.filter(k => d.doors!.includes(k)),
    read: d.read.filter(k => typeof k === 'string').slice(-200),
    told: Number.isInteger(d.told) ? d.told! : 99,
    feud: Number.isInteger(d.feud) ? d.feud! : 0,
    demand: Array.isArray(d.demand) && d.demand.every(n => Number.isInteger(n)) ? d.demand : undefined,
    plot: Number.isInteger(d.plot) ? d.plot : undefined,
    leaves: Number.isInteger(d.leaves) ? d.leaves : undefined,
  }
}

const labels: Record<Door, [string, Sign, string]> = {
  build: ['Bauen', 'hammer', 'Bauen · B'],
  folk: ['Volk', 'people', 'Leute, Vorräte, Markt und Bürgerfamilien'],
  guard: ['Wache', 'shield', 'Trupps und Rüstzeug'],
  court: ['Hof', 'letter', 'Briefe, Häuser und Burg · L'],
  map: ['Karte', 'map', 'Die Hirschmark · M'],
}

export function doorOf(a: App): Door | null {
  if (a.modal === 'map') return 'map'
  if (a.tool) return 'build'
  switch (a.panel) {
    case 'build':
    case 'paths':
      return 'build'
    case 'ledger':
    case 'trade':
    case 'pact':
    case 'guilds':
      return 'folk'
    case 'army':
    case 'squads':
      return 'guard'
    case 'castle':
    case 'journal':
      return 'court'
    case 'goal':
      return a.leaf === 'parish' && a.state.realm ? 'folk' : 'court'
    default:
      return null
  }
}

export function relevant(a: App): Door[] {
  const s = a.state,
    r = s.realm
  if (!r) return ['build', 'folk', 'guard', 'court']
  const away = r.visits.some(v => v.visited || v.claimed)
  return doors.filter(d => {
    switch (d) {
      case 'build':
        return true
      case 'folk':
        return r.chapter >= 3 || r.borough.short || r.borough.cold || a.town.buildings.some(b => b?.kind === 'market')
      case 'guard':
        return !!r.attack || r.rescued > 0 || a.units.length > 1 || away
      case 'court':
        return r.chapter >= 4 || r.petitions.length > 0 || r.rescued > 0 || r.houses.some(h => h.ally)
      case 'map':
        return r.chapter >= 2 || !!r.attack || away
    }
  })
}

export function dock(a: App) {
  const here = doorOf(a),
    waiting = a.letters
  return doors
    .filter(d => a.desk.doors.includes(d))
    .map(d => {
      const [label, sign, tip] = labels[d]
      const count = d === 'court' && waiting ? '<i class="count">' + waiting + '</i>' : ''
      return action(
        'door:' + d,
        label,
        '<span class="glyph">' + svg(sign) + count + '</span><span>' + label + '</span>',
        'door' + (here === d ? ' active' : '') + (a.fresh.has(d) ? ' fresh' : ''),
        false,
        tip
      )
    })
    .join('')
}

type Tab = [act: string, label: string, on: boolean]
/** The leaves within one place. Selecting a house or a troop has none. */
export function tabs(a: App) {
  const p = a.panel as Panel,
    realm = !!a.state.realm,
    leaf = a.leaf
  let list: Tab[] = []
  const door = doorOf(a)
  if (door === 'folk')
    list = [
      ['panel:ledger', 'Leute', p === 'ledger'],
      ['panel:trade', 'Markt', p === 'trade' || p === 'pact'],
      ...(realm
        ? ([
            ['panel:guilds', 'Familien', p === 'guilds'],
            ['book:parish', 'Kirche', p === 'goal'],
          ] as Tab[])
        : []),
    ]
  else if (door === 'court')
    list = realm
      ? [
          ['book:guide', 'Rat', p === 'journal' || (p === 'goal' && (leaf === 'guide' || leaf === 'annals'))],
          ['book:requests', 'Briefe', p === 'goal' && leaf === 'requests'],
          ['book:houses', 'Häuser', p === 'goal' && ['houses', 'seals', 'estate'].includes(leaf)],
          ['book:court', 'Feste', p === 'goal' && leaf === 'court'],
          ['panel:castle', 'Burg', p === 'castle'],
        ]
      : [
          ['panel:goal', 'Auftrag', p === 'goal'],
          ['panel:castle', 'Burg', p === 'castle'],
          ['panel:journal', 'Meldungen', p === 'journal'],
        ]
  return list.length
    ? '<nav class="tabs">' +
        list.map(([act, label, on]) => action(act, label, label, 'tab' + (on ? ' active' : ''), false, '')).join('') +
        '</nav>'
    : ''
}

export const knows = (a: App, k: Kind) => a.state.realm?.known.includes(k) ?? true

/** What the steward does unasked, offered where the work is done. */
const duties: Record<Duty, [string, string]> = {
  guard: ['Der Vogt führt die Wache', 'Gegen Räuber schickt er Trupps. Er lässt Mauern flicken und wirbt mit Maß.'],
  court: [
    'Der Vogt beantwortet Bitten',
    'Einfache Fuhren erledigt er allein. Urteile, Bündnisse und Siegel bleiben bei Euch.',
  ],
  table: ['Der Vogt führt die Tafel', 'Er wählt die Kost, kauft vor dem Winter ein und verkauft Überfluss.'],
}
export function office(a: App, duty: Duty) {
  const steward = a.state.realm?.steward
  if (!steward) return ''
  const [name, info] = duties[duty]
  const own = a.state.trial ? ' In einer Fehde führt Ihr selbst.' : ''
  return toggle(
    'duty:' + duty,
    name,
    duty === 'guard' ? info + own : info,
    steward[duty],
    svg(duty === 'guard' ? 'shield' : duty === 'court' ? 'letter' : 'people') +
      ' Vogt · ' +
      { guard: 'Wache', court: 'Bitten', table: 'Tafel' }[duty]
  )
}
