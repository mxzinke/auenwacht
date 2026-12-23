import type { App } from '../app'
import type { State } from '../state'
import { action, escape, toggle } from './icons'

/** Nobody picks a severity. The valley follows its lord, see tide.rs. The one
 * choice left is whether there should be any trouble worth mentioning. */
const tempers = [
  { name: 'Burg und Fehde', line: 'Die Nachbarn sind streitbar. Mal habt Ihr Luft, mal wird es eng.' },
  { name: 'In Ruhe bauen', line: 'Selten eine Fehde, nie ein großes Heer.' },
]
export const temperName = (s: State) => (s.calm ? ' · Stille Mark' : '')

/** Chosen before the first stone, like the land itself. */
export function temperChoice(a: App) {
  if (!a.state.realm) return ''
  const calm = Number(!!a.state.calm)
  return (
    '<div class="temper-choice" role="radiogroup" aria-label="Fehde oder Ruhe">' +
    tempers
      .map((x, i) =>
        action('temper:' + i, x.name + ': ' + x.line, escape(x.name), i === calm ? 'lit' : '', false, x.line).replace(
          '<button',
          '<button role="radio" aria-checked="' + (i === calm) + '"'
        )
      )
      .join('') +
    '<small>' +
    escape(tempers[calm].line) +
    '</small></div>'
  )
}
/** And changed whenever the lord has had enough of it. */
export const temperSwitch = (a: App) =>
  a.state.realm && !a.intro ? toggle('ease', tempers[1].name, tempers[1].line, !!a.state.calm) : ''
