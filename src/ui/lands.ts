import { trialName } from './trial'
import type { App } from '../app'
import type { State } from '../state'
import { action, escape, svg } from './icons'

/** Six digits are enough for a lifetime of games and still fit on a
 * scrap of paper. Zero is the first land, as drawn by hand. */
const MOST = 999_999
export const newLand = () => 1 + (crypto.getRandomValues(new Uint32Array(1))[0] % MOST)

export function landNumber(text: string | null | undefined) {
  const digits = (text ?? '').replace(/[\s.№]/g, '')
  return /^\d{1,6}$/.test(digits) ? Number(digits) : undefined
}

/** A link may name the land for the next new game. It never replaces a
 * running one, and a reload does not ask for the same land again. */
export function requestedLand() {
  const url = new URL(location.href)
  const seed = landNumber(url.searchParams.get('land'))
  if (url.searchParams.has('land')) {
    url.searchParams.delete('land')
    history.replaceState(history.state, '', url)
  }
  return seed
}

const digits = (seed: number) => String(seed).replace(/\B(?=(\d{3})+$)/g, ' ')
/** For the council and the library: "Seenland № 482 913". */
export const landTitle = (a: App, s: State = a.state) =>
  escape((a.catalog.march?.character ?? '') + ' № ' + digits(s.seed ?? 0) + ' · ' + trialName(s.trial))

/** The land below the name field on the first page of a new game. */
export function landChoice(a: App) {
  const m = a.catalog.march
  if (!m) return ''
  return `<div class="land-choice" data-tip="${escape(m.outlook)}"><label for="land-number">${escape(m.character)} №</label><input id="land-number" type="text" inputmode="numeric" maxlength="7" enterkeyhint="go" autocomplete="off" value="${digits(a.state.seed ?? 0)}">${action('explore', 'Anderes Land erkunden', svg('reset') + 'Anderes Land', 'explore')}</div>`
}
