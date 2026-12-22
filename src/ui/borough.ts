import type { App } from '../app'
import { mealLine, mealsLeft, room } from './granary'
import { seasonIndex, season } from '../realm'
import { time, type Kind } from '../state'
import { knows } from './doors'
import { action, can, cost, describe, svg } from './icons'
import { band, card, note, row } from './folio'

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
      const rates = m.borough.prices[quarter][Math.floor(b.trades[i] / m.borough.rounds)]
      if (sells(i)) reward[6] = rates[i]
      else price[6] = rates[i]
    }
    const full = reward.some((n, j) => n > 0 && n + a.town.stock[j] > room(a, j))
    const label = describe(price) + ' gegen ' + describe(reward)
    return action(
      'trade:' + i,
      label,
      cost(price, a.town.stock) + svg('arrow') + cost(reward),
      'deal',
      full || !can(price, a.town.stock),
      full ? 'Das Lager ist voll.' : label
    )
  }
  const trades = a.catalog.trades
  // The engine pays coins for every deal that only rewards coins.
  const sells = (i: number) => trades[i].reward.every((n, j) => (j === 6 ? n > 0 : !n))
  const known = (i: number) =>
    trades[i].price.every((n, j) => {
      const maker = makers[j]
      return !(n || trades[i].reward[j]) || !maker || knows(a, maker)
    })
  const offered = trades.map((_, i) => i).filter(i => !b || known(i))
  const deals =
    b && offered.length > 8
      ? '<h4 class="muster">Verkaufen</h4>' +
        offered.filter(sells).map(deal).join('') +
        '<h4 class="muster">Einkaufen</h4>' +
        offered
          .filter(i => !sells(i))
          .map(deal)
          .join('')
      : offered.map(deal).join('')
  return (
    '<div class="exchange">' +
    deals +
    '</div>' +
    (m && b
      ? band(season(s, m), 'Neue Händler in ' + time(m.tithe - (s.tick % m.tithe))) +
        note(
          interest[quarter] +
            ' Nach je drei gleichen Geschäften bieten die Kaufleute weniger oder verlangen mehr. Die nächsten Händler beginnen wieder beim üblichen Preis.'
        )
      : '')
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
  const basic = Math.ceil((t.residents + a.units.length) / (when < m.year / 4 ? 9 : (m.rations[s.trial] ?? 4)))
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
  return card(
    'Aus der Burgküche',
    band('Mahlzeit in ' + time(toMeal), need) +
      '<p class="meals' +
      (mealsLeft(a) < 2 ? ' low' : '') +
      '">' +
      mealLine(a) +
      '</p>' +
      row(...choices) +
      (s.realm!.guilds.until[0] > when
        ? note('Die Metzger räuchern mit. Die Köchin spart eine Portion je Mahlzeit, bis auf die letzte.')
        : '') +
      note(
        effect +
          ' Schmale Kost, Kälte und Mangel bremsen die Arbeit um ein Viertel. Ein Festmahl beflügelt sie ebenso.'
      ) +
      note(
        winter
          ? 'Im Winter kommen Speise für die langen Nächte und Holz für die Öfen hinzu.'
          : when < m.year / 4
            ? 'Bis zum ersten Sommer zehrt Ihr noch vom Erbe. Dann braucht das Dorf mehr Speise.'
            : 'Legt vor dem Winter genug Speise und Brennholz zurück.'
      )
  )
}
