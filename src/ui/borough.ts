import type { App } from '../app'
import { mealsLeft, room } from './granary'
import { seasonIndex, season } from '../realm'
import { time, type Kind } from '../state'
import { knows } from './doors'
import { action, can, cost, describe, svg, stat, help } from './icons'
import { band, card, fold, row } from './folio'

/** New wares come to market with their makers. */
const makers: Partial<Record<number, Kind>> = {
  7: 'mason',
  8: 'mine',
  9: 'mine',
  10: 'mine',
  11: 'kiln',
  12: 'smelter',
  13: 'kiln',
  14: 'powder',
  15: 'armoury',
  16: 'armoury',
  17: 'armoury',
  18: 'sawmill',
  19: 'hops',
  20: 'brewery',
  21: 'vineyard',
  22: 'press',
  23: 'sheepfold',
  24: 'sheepfold',
  25: 'tannery',
  26: 'weaver',
}

const interest = [
  'Im Frühling bieten Bauleute mehr für Stein.',
  'Im Sommer brauchen die Schmiede Eisen.',
  'Zur Ernte ist Speise auf dem Markt billiger.',
  'Bei Frost sind Feuerholz und Speise teuer.',
]

/** The engine pays coins for every deal that only rewards coins. */
const sells = (a: App, i: number) => a.catalog.trades[i].reward.every((n, j) => (j === 6 ? n > 0 : !n))
/** Coins for a deal today, after `more` of the same kind. */
function tariff(a: App, i: number, more = 0) {
  const m = a.catalog.march!,
    r = a.state.realm!,
    t = a.catalog.trades[i]
  const table = m.borough.prices[seasonIndex(a.state, m) % 4]
  const round = Math.min(2 * m.borough.rounds, r.borough.trades[i] + more)
  const dear =
    (t.reward[4] > 0 && r.diet.crop < 0 && a.state.tick % m.year >= m.year / 4) ||
    (t.price[20] > 0 && a.town.charters?.[3] === 1)
  return table[Math.min(table.length - 1, Math.floor(round / m.borough.rounds))][i] + (dear ? 2 : 0)
}
/** Bread for the next meal in one go: how many loads, how much and for how much. */
export function provisions(a: App) {
  const deal = a.catalog.trades.findIndex(t => t.reward[4] > 0 && t.price[6] > 0)
  if (deal < 0 || !a.state.realm) return
  const load = a.catalog.trades[deal].reward[4]
  const lacks = bread(a)[a.state.realm.borough.next] - a.town.stock[4]
  const times = Math.max(1, Math.ceil(lacks / load))
  let coins = 0
  for (let k = 0; k < times; k++) coins += tariff(a, deal, k)
  return { deal, times, bread: times * load, coins }
}

export function exchange(a: App) {
  const m = a.catalog.march,
    s = a.state,
    b = s.realm?.borough
  const quarter = m ? seasonIndex(s, m) % 4 : 0
  const deal = (i: number) => {
    const d = a.catalog.trades[i]
    const price = [...d.price],
      reward = [...d.reward]
    if (m && b) {
      if (sells(a, i)) reward[6] = tariff(a, i)
      else price[6] = tariff(a, i)
    }
    const full = reward.some((n, j) => n > 0 && n + a.town.stock[j] > room(a, j))
    const label = describe(price) + ' gegen ' + describe(reward)
    return action(
      'trade:' + i,
      label,
      cost(price, a.town.stock) + (full ? stat('chest', 'Lager voll', '', true) : svg('arrow')) + cost(reward),
      'deal',
      full || !can(price, a.town.stock),
      full ? 'Das Lager ist voll.' : label
    )
  }
  const trades = a.catalog.trades
  const known = (i: number) =>
    trades[i].price.every((n, j) => {
      const maker = makers[j]
      return !(n || trades[i].reward[j]) || !maker || knows(a, maker)
    })
  const offered = trades.map((_, i) => i).filter(i => !b || known(i))
  const market = (list: number[]) => '<div class="exchange">' + list.map(deal).join('') + '</div>'
  const deals =
    b && offered.length > 8
      ? fold('buy', 'Einkaufen', market(offered.filter(i => !sells(a, i))), 'chest') +
        fold('sell', 'Verkaufen', market(offered.filter(i => sells(a, i))), 'trade')
      : market(offered)
  return (
    (m && b
      ? band(
          season(s, m),
          stat('time', 'Neue Händler', time(m.tithe - (s.tick % m.tithe))) +
            help(
              interest[quarter] +
                ' Nach je drei gleichen Geschäften bieten die Kaufleute weniger oder verlangen mehr. Die nächsten Händler beginnen wieder beim üblichen Preis.'
            )
        )
      : '') + deals
  )
}

/** When the next meal is served, and whether it falls in winter. */
function nextMeal(a: App) {
  const s = a.state,
    m = a.catalog.march!
  const toMeal = m.borough.meal - (s.tick % m.borough.meal)
  const when = s.tick + toMeal
  return { toMeal, when, winter: Math.floor(when / (m.year / 4)) % 4 === 3 }
}
/** Speise for one meal at each fare: schmal, Alltag, Fest. */
export function bread(a: App) {
  const s = a.state,
    m = a.catalog.march!,
    t = a.town
  const { when, winter } = nextMeal(a)
  const basic = Math.ceil((t.residents + a.units.length) / (when < m.year / 4 ? 9 : m.rations[Number(!!s.calm)]))
  return [Math.ceil(basic / 2), basic, basic + Math.ceil(basic / 2)].map(n =>
    Math.max(1, n + (winter ? Math.ceil(t.residents / 10) : 0) - (s.realm!.guilds.until[0] > when ? 1 : 0))
  )
}

const fare = ['Schmale Kost', 'Alltagskost', 'Festmahl']
export function kitchen(a: App) {
  const s = a.state,
    m = a.catalog.march!,
    t = a.town,
    b = s.realm!.borough
  const { toMeal, when, winter } = nextMeal(a)
  const fuel = winter ? Math.ceil(t.residents / 3) : 0
  const meals = bread(a)
  const choices = fare.map((name, i) => {
    const price = cost([0, 0, 0, 0, meals[i]], t.stock)
    return action(
      'serve:fare:' + i,
      name,
      '<span>' + name + '</span>' + price,
      'choice ration' + (i === b.next ? ' primary' : ''),
      i === b.next,
      name + ' · ' + meals[i] + ' Speise'
    )
  })
  const effect = b.short
    ? 'Die Speise reichte zuletzt nicht für alle.'
    : b.cold
      ? 'In den Stuben fehlt Feuerholz.'
      : 'Zuletzt gab es ' + ['schmale Kost', 'Alltagskost', 'ein Festmahl'][b.serving] + '.'
  const need = cost([fuel, 0, 0, 0, meals[b.next]], t.stock)
  const remaining = mealsLeft(a)
  const hint =
    effect +
    ' Schmale Kost, Kälte und Mangel bremsen die Arbeit um ein Viertel. Ein Festmahl beflügelt sie ebenso. ' +
    (winter
      ? 'Im Winter kommen Speise und Feuerholz hinzu.'
      : when < m.year / 4
        ? 'Bis zum ersten Sommer zehrt Ihr vom Erbe. Danach steigt der Bedarf.'
        : 'Legt Speise und Brennholz für den Winter zurück.')
  return card(
    'Burgküche ' + help(hint),
    band('Mahlzeit · ' + time(toMeal), need) +
      '<p class="meals' +
      (remaining < 2 ? ' low' : '') +
      '">' +
      remaining +
      (remaining === 1 ? ' Mahlzeit' : ' Mahlzeiten') +
      (b.short ? ' · Hunger' : b.cold ? ' · Kälte' : '') +
      '</p>' +
      row(...choices) +
      (s.realm!.guilds.until[0] > when
        ? stat('check', 'Metzger sparen je Mahlzeit bis auf die letzte Portion', '−1 Speise')
        : '')
  )
}
