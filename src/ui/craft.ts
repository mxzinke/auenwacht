import type { App } from '../app'
import { built, length, time, type Building, type Plan, type Recipe } from '../state'
import { action, cost, goodIcon, goods, svg } from './icons'
import { metals } from './field'
import { room } from './granary'
import { lawful } from './linden'

const seconds = (ticks: number, master = false) => Math.round((ticks * (master ? 0.8 : 1)) / 10) + ' Sek.'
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
/** The recipes as the guild letter has them. */
const lawfully = (a: App, p: Plan) => p.recipes.map((r, j) => lawful(a, p.kind, j, r))
/** The recipe in hand, as the guild letter has it. */
const current = (a: App, p: Plan, b: Building) => {
  const r = recipeOf(p, b)
  return r && lawful(a, p.kind, p.recipes.indexOf(r), r)
}

/** Why a workshop stands still, in the words of its master. */
export function idleReason(a: App, p: Plan, b: Building) {
  if (b.phase !== 'waiting' || !b.on) return ''
  const r = current(a, p, b)
  if (!r) return ''
  const t = a.town
  if (t.stock[r.output] + r.batch > room(a, r.output)) return 'Lager voll'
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
    now = current(a, p, b),
    recipes = lawfully(a, p)
  const working =
    !b.gone && !b.refit && (b.phase === 'working' || b.phase === 'delivering' || b.phase === 'returning')
  const head =
    '<div class="spread"><b>' +
    (b.kind === 'mine' && b.vein != null ? metals[b.vein] + 'ader · ' : '') +
    (working ? now.name + ' in Arbeit' : now.name) +
    '</b><span>' +
    (b.phase === 'working' && !b.gone && !b.refit ? 'noch ' + time(b.left) : '') +
    '</span></div>'
  const route =
    '<div class="detail"><span>Lieferweg <b>' +
    length(b.path).toFixed(1).replace('.', ',') +
    ' Schritt · ' +
    time(b.travel) +
    '</b></span><span>Bisher geliefert <b>' +
    b.made +
    (p.recipes.length === 1 || b.kind === 'mine' ? ' ' + goods[now.output] : ' Stück') +
    '</b></span></div>'
  if (p.recipes.length === 1 || b.kind === 'mine')
    return (
      head +
      '<div class="recipe single">' +
      (now.input.some(n => n) ? cost(now.input, t.stock) + svg('arrow') : '') +
      yieldOf(now) +
      '<small>' +
      seconds(now.work, b.master) +
      ' · Lager ' +
      t.stock[now.output] +
      '</small></div>' +
      route
    )
  const master = b.craft === undefined || b.craft === null
  const choices = recipes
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
          seconds(r.work, b.master) +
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
