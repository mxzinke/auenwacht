import { action, escape, svg } from './icons'
import { dist, type State, type Town } from '../state'
import type { Place } from '../realm'
import type { App } from '../app'

const suggestions = [
  'Hirschfels',
  'Eichenwacht',
  'Rosenstein',
  'Hohenried',
  'Wolfenhorst',
  'Schwanenau',
  'Sonnenberg',
  'Bärenfels',
  'Winterhain',
  'Lindenburg',
  'Drachenwald',
  'Löwenstein',
]

export function stronghold(s: State, side = 0, site = 0) {
  return s.towns[side]?.buildings[site]?.name || (side ? 'Rotenfels' : suggestions[0])
}

export function landName(t: Town, p: Place) {
  return (p.kind === 'ruin' && t.buildings.find(b => b?.kind === 'castle' && dist(b.at, p.at) < 0.1)?.name) || p.name
}

export function nameField(name: string, first = false) {
  const id = first ? 'inheritance' : 'castle-name'
  return `<div class="name-field"><label for="${id}">${first ? 'Eure Burg' : 'Name der Burg'}</label><input id="${id}" type="text" value="${escape(name)}" maxlength="22" enterkeyhint="done" autocomplete="off" spellcheck="false">${action('inspire:' + id, 'Ein anderer Vorschlag', svg('reset'), 'inspire')}</div>`
}
export function propose(a: App, id: string) {
  const field = document.getElementById(id) as HTMLInputElement | null
  if (!field) return
  const used = a.town.buildings.map(b => b?.name)
  const start = suggestions.indexOf(field.value)
  for (let i = 1; i <= suggestions.length; i++) {
    const name = suggestions[(start + i) % suggestions.length]
    if (!used.includes(name) && name !== field.value) {
      field.value = name
      return
    }
  }
}

export function houseMember(a: App, kin: string) {
  return escape(kin + ' von ' + a.homeName)
}
