import type { App } from '../app'
import { action, escape } from './icons'

/** The three trials of a realm. Index is the engine's `trial`. */
export const trials = [
  { name: 'Gemächlich', line: 'Seltene, schwache Fehden, genügsame Leute, halber Sold.' },
  { name: 'Ritterlich', line: 'Fehden mit Ansage und ein Tal, das satt werden will.' },
  { name: 'Eisern', line: 'Häufige, starke Heere und hungrige Mäuler. Für Herren mit Narben.' },
]

export const trialName = (t: number) => trials[t]?.name ?? trials[1].name

/** Chosen before the first stone, like the land itself. */
export function trialChoice(a: App) {
  if (!a.state.realm) return ''
  const t = a.state.trial ?? 1
  return (
    '<div class="trial-choice" role="radiogroup" aria-label="Härte des Lehens">' +
    trials
      .map((x, i) =>
        action('trial:' + i, x.name + ': ' + x.line, escape(x.name), i === t ? 'lit' : '', false, x.line).replace(
          '<button',
          '<button role="radio" aria-checked="' + (i === t) + '"'
        )
      )
      .join('') +
    '<small>' +
    escape(trials[t]?.line ?? '') +
    '</small></div>'
  )
}
