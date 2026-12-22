import type { App } from '../app'
import type { Panel } from './settings'
import type { Kind } from '../state'
import { action, svg, type Sign } from './icons'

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
}
export const newDesk = (): Desk => ({ doors: [], read: [], told: -1 })
export function readDesk(raw: unknown): Desk | undefined {
  const d = raw as Partial<Desk> | undefined
  if (!d || !Array.isArray(d.doors) || !Array.isArray(d.read)) return
  return {
    doors: doors.filter(k => d.doors!.includes(k)),
    read: d.read.filter(k => typeof k === 'string').slice(-80),
    told: Number.isInteger(d.told) ? d.told! : 99,
  }
}

const labels: Record<Door, [string, Sign, string]> = {
  build: ['Bauen', 'hammer', 'Bauen · B'],
  folk: ['Volk', 'people', 'Leute, Vorräte, Markt und Zünfte'],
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
            ['panel:guilds', 'Zünfte', p === 'guilds'],
            ['book:parish', 'Kirche', p === 'goal'],
          ] as Tab[])
        : []),
    ]
  else if (door === 'court')
    list = realm
      ? [
          ['book:guide', 'Rat', p === 'goal' && leaf === 'guide'],
          ['book:requests', 'Briefe', p === 'goal' && leaf === 'requests'],
          ['book:houses', 'Häuser', p === 'goal' && ['houses', 'seals', 'estate'].includes(leaf)],
          ['book:court', 'Feste', p === 'goal' && leaf === 'court'],
          ['panel:castle', 'Burg', p === 'castle'],
          ['book:annals', 'Chronik', p === 'journal' || (p === 'goal' && leaf === 'annals')],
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

/** Rules that arrived with 0.3. Earlier chronicles lack some of them. */
interface Extras {
  steward?: { guard?: boolean; court?: boolean; table?: boolean }
  favour?: number | { value: number; trend?: number; reasons?: (string | { text: string; value?: number })[] }
  known?: Kind[]
  title?: string | { name: string; next?: string | null; progress?: { text: string; done: boolean }[] }
}
const extras = (a: App) => a.state.realm as unknown as Extras | undefined
export const steward = (a: App) => extras(a)?.steward
export function favour(a: App) {
  const f = extras(a)?.favour
  if (f === undefined || f === null) return
  if (typeof f === 'number') return { value: f, trend: 0, reasons: [] as string[] }
  return {
    value: f.value,
    trend: f.trend ?? 0,
    reasons: (f.reasons ?? []).map(r => (typeof r === 'string' ? r : r.text)),
  }
}
export const knows = (a: App, k: Kind) => extras(a)?.known?.includes(k) ?? true
export function rank(a: App) {
  const t = extras(a)?.title
  return typeof t === 'string' ? { name: t, next: null, progress: [] } : t
}
