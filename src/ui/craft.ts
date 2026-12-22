import type { App } from '../app'
import { built, length, time, type Building, type Plan, type Recipe } from '../state'
import { action, cost, goodIcon, goods, svg } from './icons'
import { metals } from './field'

const seconds = (ticks: number) => Math.round(ticks / 10) + ' Sek.'
/** What one round of work makes, as the sign shows it. */
const yieldOf = (r: Recipe) =>
  '<span class="cost"><span aria-label="' +
  r.batch +
  ' ' +
  goods[r.output] +
  '">' +
  goodIcon(r.output) +
  r.batch +
  '</span></span>'

/** The recipe a mine can follow is the one its vein allows. */
export const recipeOf = (p: Plan, b: Building) =>
  p.kind === 'mine' ? p.recipes[b.vein ?? 0] : (p.recipes[b.craft ?? b.doing] ?? p.recipes[0])

/** Why a workshop stands still, in the words of its master. */
export function idleReason(a: App, p: Plan, b: Building) {
  if (b.phase !== 'waiting' || !b.on) return ''
  const r = recipeOf(p, b)
  if (!r) return ''
  const t = a.town
  if (t.stock[r.output] + r.batch > a.catalog.limit) return 'Lager voll'
  const missing = r.input.findIndex((n, i) => n > t.stock[i])
  if (missing >= 0) return 'Wartet auf ' + goods[missing]
  if (b.craft === undefined && p.recipes.length > 1 && p.recipes.every(x => t.stock[x.output] >= x.enough))
    return 'Genug auf Lager'
  return ''
}

/** In, out, the master's choice and the time that remains. */
export function workshop(a: App, b: Building, site: number) {
  const p = a.catalog.plans.find(p => p.kind === b.kind)
  if (!p || !p.recipes.length || !built(b)) return ''
  const t = a.town,
    current = recipeOf(p, b)
  const working = b.phase === 'working' || b.phase === 'delivering' || b.phase === 'returning'
  const head =
    '<div class="spread"><b>' +
    (b.kind === 'mine' && b.vein != null ? metals[b.vein] + 'ader · ' : '') +
    (working ? current.name + ' in Arbeit' : current.name) +
    '</b><span>' +
    (b.phase === 'working' ? 'noch ' + time(b.left) : '') +
    '</span></div>'
  const route =
    '<div class="detail"><span>Lieferweg <b>' +
    length(b.path).toFixed(1).replace('.', ',') +
    ' Schritt · ' +
    time(b.travel) +
    '</b></span><span>Bisher geliefert <b>' +
    b.made +
    (p.recipes.length === 1 || b.kind === 'mine' ? ' ' + goods[current.output] : ' Stück') +
    '</b></span></div>'
  if (p.recipes.length === 1 || b.kind === 'mine')
    return (
      head +
      '<div class="recipe single">' +
      (current.input.some(n => n) ? cost(current.input, t.stock) + svg('arrow') : '') +
      yieldOf(current) +
      '<small>' +
      seconds(current.work) +
      ' · Lager ' +
      t.stock[current.output] +
      '</small></div>' +
      route
    )
  const master = b.craft === undefined || b.craft === null
  const choices = p.recipes
    .map((r, j) => {
      const lit = b.craft === j
      return action(
        'craft:' + site + ':' + j,
        r.name + ' festlegen',
        cost(r.input, t.stock) +
          svg('arrow') +
          yieldOf(r) +
          '<span class="what"><b>' +
          r.name +
          '</b><small>' +
          seconds(r.work) +
          ' · Lager ' +
          t.stock[r.output] +
          '</small></span>',
        'recipe' + (lit ? ' lit' : ''),
        false,
        lit ? 'Festgelegt. Nochmal wählen gibt die Wahl dem Meister zurück.' : 'Nur noch ' + r.name
      )
    })
    .join('')
  return (
    head +
    '<div class="recipes" role="group" aria-label="Was hier entsteht">' +
    choices +
    action(
      'craft:' + site + ':-1',
      'Der Meister entscheidet',
      svg('quill') +
        '<span class="what"><b>Der Meister entscheidet</b><small>Macht, was fehlt, bis ' +
        p.recipes.map(r => r.enough + ' ' + goods[r.output]).join(', ') +
        ' daliegen.</small></span>',
      'recipe master' + (master ? ' lit' : ''),
      false,
      ''
    ) +
    '</div>' +
    route
  )
}
