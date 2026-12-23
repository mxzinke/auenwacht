import type { App } from '../app'
import { action, folkIcon, goodIcon, goods, svg, symbol, hint } from './icons'
import { mood } from './panels'
import { brim, fill, fillTip, heaped, roomLine, stuck } from './granary'

/** The wares a lord asks about every morning. Everything else waits in the
 * drawer until it has been seen once. */
export const daily = [0, 1, 4, 6]
export const drawers: [string, number[]][] = [
  ['Rohstoffe', [8, 9, 10, 19, 21, 23, 24]],
  ['Werkstoffe', [7, 18, 11, 5, 12, 13, 25, 26]],
  ['Speise und Trank', [2, 3, 20, 22]],
  ['Waffen', [15, 16, 17, 14]],
]
/** A ware counts once it was in hand. */
export const met = (a: App, i: number) => !!(a.town.stock[i] || a.town.produced[i] || a.town.spent[i])

function ware(a: App, i: number, wanted = false) {
  const town = a.town,
    b = a.state.realm?.borough,
    amount = town.stock[i]
  const short = wanted || (i === 4 && (!amount || b?.short)) || (i === 0 && b?.cold)
  const full = brim(a, i),
    over = heaped(a, i)
  return action(
    'panel:ledger',
    goods[i] + ' ' + amount,
    goodIcon(i) + '<b>' + amount + '</b>',
    'stock g' + i + (short ? ' short' : '') + (full ? ' full' : ''),
    false,
    goods[i] +
      (wanted
        ? ' · Der Baumeister wartet darauf'
        : short
          ? ' · Es reicht nicht'
          : over
            ? ' · ' + over + ' im Hof gestapelt'
            : full
              ? i === 6
                ? ' · Die Schatzkammer ist voll'
                : ' · Der Speicher ist voll'
              : '')
  )
}

function people(a: App) {
  const town = a.town,
    free = town.homes - town.residents
  return action(
    'panel:ledger',
    'Einwohner ' + town.residents + ' von ' + town.homes,
    folkIcon() + '<b>' + town.residents + '<small>/' + town.homes + '</small></b>',
    'stock residents' + (free < 0 ? ' short' : ''),
    false,
    free > 0
      ? 'Einwohner · ' + free + ' Schlafplätze frei'
      : free < 0
        ? 'Einwohner · ' + -free + ' schlafen im Stroh, bis ein Haus für sie steht'
        : 'Einwohner · Alle Betten belegt'
  )
}
function heart(a: App) {
  const f = a.state.realm?.favour
  if (!f) return ''
  return action(
    'panel:ledger',
    'Die Leute sind ' + mood(f.value),
    svg('heart') + '<b>' + Math.round(f.value) + '</b>' + (f.trend ? svg(f.trend > 0 ? 'up' : 'down') : ''),
    'stock favour' + (f.mood === 'sore' ? ' short' : ''),
    false,
    ['Die Leute sind ' + mood(f.value) + '.', ...f.reasons.map(r => r.text + '.')].join(' ')
  )
}
/** The rest of the stores, counted for the drawer button. */
const rest = (a: App, lacking: number | null) =>
  drawers.flatMap(([, list]) => list).filter(i => met(a, i) && i !== lacking)

/** The line at the top. In the short games every ware ever held stands in
 * it as before. In the march only the four daily ones do, and whatever the
 * master builder is waiting for. */
export function inventory(a: App) {
  const town = a.town
  if (!a.state.realm)
    return (
      town.stock
        .flatMap((amount, i) => (i === 3 || !(amount || town.produced[i] || town.spent[i]) ? [] : [ware(a, i)]))
        .join('') + people(a)
    )
  const lacking = a.state.realm.works.lacks
  const extra = lacking !== null && !daily.includes(lacking) ? ware(a, lacking, true) : ''
  const more = rest(a, lacking)
  const yard = more.filter(i => heaped(a, i) > 0)
  const drawer = more.length
    ? action(
        'stores',
        'Weitere Vorräte · ' + more.length + ' Waren',
        symbol(15) + svg(a.stores ? 'up' : 'down'),
        'stock drawer' + (a.stores ? ' active' : '') + (yard.length ? ' full' : ''),
        false,
        yard.length ? yard.map(i => goods[i]).join(', ') + ' · im Hof gestapelt' : more.map(i => goods[i]).join(', ')
      ).replace('<button ', '<button aria-expanded="' + a.stores + '" aria-controls="stores" ')
    : ''
  return daily.map(i => ware(a, i, i === lacking)).join('') + extra + drawer + people(a) + heart(a)
}

/** The drawer below the line, sorted the way a clerk would sort it. */
export function storeroom(a: App) {
  if (!a.stores || !a.state.realm) return ''
  const t = a.town
  const groups = drawers
    .map(([name, list]) => {
      const seen = list.filter(i => met(a, i))
      if (!seen.length) return ''
      return (
        '<section><h3>' +
        name +
        '</h3>' +
        seen
          .map(i => {
            // Only where somebody waits is a full chest worth a look.
            const waits = stuck(a, i)
            return action(
              waits.length ? 'site:' + waits[0] : 'panel:ledger',
              goods[i] + ' ' + t.stock[i],
              goodIcon(i) +
                '<span>' +
                goods[i] +
                '</span>' +
                (waits.length ? '<i class="waits">' + svg('stop') + waits.length + '</i>' : '') +
                '<b>' +
                t.stock[i] +
                '</b>' +
                fill(a, i),
              'ware-line' + (waits.length ? ' stuck' : heaped(a, i) ? ' over' : brim(a, i) ? ' full' : ''),
              false,
              (waits.length
                ? waits.length + (waits.length === 1 ? ' Betrieb wartet' : ' Betriebe warten') + ' auf Platz · '
                : '') +
                fillTip(a, i) +
                ' · ' +
                t.produced[i] +
                ' erzeugt · ' +
                t.spent[i] +
                ' verbraucht'
            )
          })
          .join('') +
        '</section>'
      )
    })
    .join('')
  return groups
    ? groups + '<p class="room" ' + hint(roomLine(a)) + '>' + t.space + ' je Ware · ' + t.vault + ' Taler</p>'
    : '<p>Noch liegt nichts weiter im Lager.</p>'
}
