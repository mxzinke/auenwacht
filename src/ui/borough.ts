import type { App } from '../app'
import { seasonIndex, season } from '../realm'
import { time } from '../state'
import { action, can, cost, describe, svg } from './icons'
import { band, card, note, row } from './folio'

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
  const deals = a.catalog.trades
    .map((d, i) => {
      const price = [...d.price],
        reward = [...d.reward]
      if (m && b) {
        const rates = m.borough.prices[quarter][Math.floor(b.trades[i] / m.borough.rounds)]
        if (i < 4) reward[6] = rates[i]
        else price[6] = rates[i]
      }
      const full = reward.some((n, j) => n + a.town.stock[j] > a.catalog.limit)
      const label = describe(price) + ' gegen ' + describe(reward)
      return action(
        'trade:' + i,
        label,
        cost(price, a.town.stock) + svg('arrow') + cost(reward),
        'deal',
        full || !can(price, a.town.stock),
        full ? 'Das Lager ist voll.' : label
      )
    })
    .join('')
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

const fare = ['Schmale Kost', 'Alltagskost', 'Festmahl']
export function kitchen(a: App) {
  const s = a.state,
    m = a.catalog.march!,
    t = a.town,
    b = s.realm!.borough
  const toMeal = m.borough.meal - (s.tick % m.borough.meal)
  const when = s.tick + toMeal,
    winter = Math.floor(when / (m.year / 4)) % 4 === 3
  const basic = Math.ceil((t.residents + a.units.length) / (when < m.year / 4 ? 9 : 4))
  const fuel = winter ? Math.ceil(t.residents / 3) : 0
  const bread = [Math.ceil(basic / 2), basic, basic + Math.ceil(basic / 2)].map(n =>
    Math.max(1, n + (winter ? Math.ceil(t.residents / 10) : 0) - (s.realm!.guilds.until[0] > when ? 1 : 0))
  )
  const choices = fare.map((name, i) => {
    const price = cost([0, 0, 0, 0, bread[i]], t.stock)
    return action(
      'serve:fare:' + i,
      name,
      '<span>' + name + '</span>' + price,
      'choice ration' + (i === b.next ? ' primary' : ''),
      i === b.next,
      name + ' · ' + bread[i] + ' Speise'
    )
  })
  const effect = b.short
    ? 'Die Speise reichte zuletzt nicht für alle.'
    : b.cold
      ? 'In den Stuben fehlt Feuerholz.'
      : 'Zuletzt gab es ' + fare[b.serving] + '.'
  const need = cost([fuel, 0, 0, 0, bread[b.next]], t.stock)
  return (
    card(
      'Aus der Burgküche',
      band('Mahlzeit in ' + time(toMeal), need) +
        row(...choices) +
        (s.realm!.guilds.until[0] > when
          ? note('Die Schenke gibt Dünnbier aus. Die Köchin spart eine Portion je Mahlzeit, bis auf die letzte.')
          : '') +
        note(
          effect +
            ' Die Wahl gilt von der nächsten Mahlzeit an. Schmale Kost, Kälte oder Mangel verlangsamen die Arbeit um ein Viertel. Ein Festmahl beschleunigt sie um ebenso viel.'
        ) +
        note(
          winter
            ? 'Im Winter kommen Speise für die langen Nächte und Holz für die Öfen hinzu.'
            : when < m.year / 4
              ? 'Bis zum ersten Sommer zehrt Ihr noch vom Erbe. Dann braucht das Dorf mehr Speise.'
              : 'Legt vor dem Winter genug Speise und Brennholz zurück.'
        )
    ) + note('Je Ware passen ' + a.catalog.limit + ' Stück ins Lager.')
  )
}
