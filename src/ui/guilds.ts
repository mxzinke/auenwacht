import type { App } from '../app'
import { beside, built, dist, time, type Building } from '../state'
import { action, can, cost, stat, stats, beds, help, hint, art, svg } from './icons'
import { band, btn, card, meter, row } from './folio'

const wares = ['Räucherschinken', 'Wagenräder', 'Werksteine']
const singular = ['Räucherschinken', 'Wagenrad', 'Werkstein']
const privileges = ['Schinken räuchern', 'Karren ausrüsten', 'Wehrbauten stärken']
const service = [
  'Die Burgküche spart bei jeder Mahlzeit eine Portion, bis auf die letzte.',
  'Träger eilen mit neuen Karren um ein Drittel rascher zwischen Betrieben und Lagern hin und her.',
  'Das Burgtor, die Mauern und die Türme erleiden rund ein Viertel weniger Schaden.',
]
const engravings = [
  '<path d="M10 6Q4 12 6 21Q9 30 18 31Q27 31 29 24Q30 18 24 13Q18 9 14 5Z"/><path d="M10 6 6 2M8 4l-3 3"/><path d="M12 14Q15 22 23 24M16 11Q19 17 25 19"/><circle cx="21" cy="26" r="2.2"/>',
  '<circle cx="17" cy="18" r="13"/><circle cx="17" cy="18" r="10.7"/><path d="M17 7v22M6 18h22M9 10l16 16M9 26l16-16"/><circle cx="17" cy="18" r="3" fill="#204142"/>',
  '<path d="m3 13 17-8 11 6v11l-17 9-11-7zM3 13l11 6 17-8M14 19v12M6 17l5 3M7 21l3 2M17 21l6-3"/>',
]
const crest = (i: number) =>
  '<svg viewBox="0 0 34 36" class="guild-mark" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">' +
  engravings[i] +
  '</svg>'
const families = (a: App) => a.town.buildings.flatMap((b, i) => (b?.guild ? [{ b, i, w: b.guild }] : []))
function room(a: App) {
  const m = a.catalog.march!.guilds
  const n = families(a).length
  const need = n === 0 ? m.prestige : n * m.step
  const free = a.town.homes - a.town.residents
  return a.state.realm!.renown < need
    ? stat('spark', 'Ansehen für den Bürgerbrief', a.state.realm!.renown + '/' + need, true)
    : free < 3
      ? beds(free, 3)
      : ''
}
const shares = (a: App, b: Building) => {
  if (b.kind !== 'gable') return false
  const face = Math.round(((b.bearing ?? 0) * 4) / Math.PI)
  return [-1, 1].some(sign => {
    const point = beside(b.at, (face + 8) % 8, sign)
    return a.town.buildings.some(
      h => h?.guild && h.on && h.kind === 'gable' && h.bearing === b.bearing && h.travel && dist(h.at, point) < 0.01
    )
  })
}
function task(a: App, b: Building) {
  const r = a.state.realm!.guilds,
    w = b.guild!
  if (!b.on) return 'Arbeit ruht'
  if (!b.travel) return 'Weg versperrt'
  if (!a.town.stock[4]) return 'Speise fehlt'
  if (r.wares[w.trade] >= a.catalog.march!.guilds.limit) return 'Truhe gefüllt'
  if (!w.left) return 'Zutaten fehlen'
  return time(w.left)
}

export function citizenship(a: App, b: Building, site: number) {
  const m = a.catalog.march!.guilds,
    g = b.guild,
    r = a.state.realm!.guilds
  if (g) {
    const i = g.trade
    return card(
      'Stube der ' + m.names[i],
      band(singular[i] + ' · ' + g.made + ' gefertigt', task(a, b)) +
        meter(1 - g.left / m.work) +
        band('Je Werk', cost(m.recipes[i], a.town.stock)) +
        stats(
          stat('chest', 'Vorrat', r.wares[i] + '/' + m.limit),
          stat('reset', 'Abgaben je Werk', (shares(a, b) ? 2 : 1) + ' Taler')
        ) +
        row(
          btn('toggle:' + site, b.on ? 'Arbeit anhalten' : 'Weiterarbeiten'),
          btn('panel:guilds', 'Alle Bürgerfamilien', true)
        ) +
        row(btn('dialog:farewell', 'Familie ziehen lassen'))
    )
  }
  const why = b.travel ? room(a) : stat('path', 'Weg versperrt', 'Gesperrt', true)
  const admission = can(m.price, a.town.stock)
  return card(
    'Bürgerbrief ' +
      help(
        'Drei Bewohner ziehen ein. Jede Minute liefert die Familie ein Werk und einen Taler. Benachbarte Werkstätten im Giebelhaus zahlen zwei.'
      ),
    band('Einzug', cost(m.price, a.town.stock)) +
      stats(
        why || stat('people', 'Neue Bewohner', '+3'),
        stat('time', 'Je Werk', time(m.work)),
        stat('reset', 'Abgaben je Werk', (shares(a, b) ? 2 : 1) + ' Taler')
      ) +
      m.names
        .map((name, i) =>
          action(
            'serve:settle:' + site + ':' + i,
            name + ' aufnehmen',
            crest(i) +
              '<span><b>' +
              name +
              '</b><small>' +
              singular[i] +
              '</small></span>' +
              cost(m.recipes[i], a.town.stock),
            'choice guild-bid',
            !!why || !admission,
            service[i]
          )
        )
        .join('') +
      row(btn('panel:guilds', 'Alle Familien'))
  )
}

export function guildhall(a: App) {
  const r = a.state.realm!,
    m = a.catalog.march!.guilds,
    g = r.guilds,
    list = families(a)
  const home = a.town.buildings.findIndex(
    b => b && (b.kind === 'house' || b.kind === 'gable') && built(b) && b.travel > 0 && !b.guild
  )
  const head =
    stats(
      stat('people', 'Familien', list.length),
      stat('spark', 'Ansehen', r.renown),
      stat('reset', 'Abgaben', g.taxes + ' Taler')
    ) +
    row(
      home >= 0
        ? action(
            'site:' + home,
            'Freies Haus zeigen',
            art('house') + 'Einzug' + room(a),
            'choice' + (room(a) ? '' : ' primary'),
            false,
            'Freies Haus zeigen · Drei Wohnplätze je Familie'
          )
        : '',
      action(
        'tool:gable',
        'Eine Gasse bauen',
        art('gable') + 'Gasse',
        'choice',
        false,
        'Benachbarte Werkstätten zahlen doppelte Abgaben'
      )
    )
  return (
    head +
    m.names
      .map((name, i) => {
        const remaining = g.until[i] - a.state.tick,
          shops = list.filter(({ w }) => w.trade === i)
        const stock = g.wares[i],
          label = stock === 1 ? singular[i] : wares[i]
        const effect = ['−1 Speise', 'Träger +⅓', 'Schaden −¼'][i]
        return card(
          '<span class="guild-heading">' +
            crest(i) +
            name +
            '<small ' +
            hint(service[i]) +
            '>' +
            effect +
            '</small></span>',
          band(label, cost(m.recipes[i], a.town.stock)) +
            (remaining > 0
              ? stats(stat('time', 'Restzeit', time(remaining)), stat('chest', label, stock))
              : row(
                  action(
                    'serve:grant:' + i,
                    privileges[i],
                    svg('quill') +
                      privileges[i] +
                      stat('chest', label, stock + '/' + m.dues, stock < m.dues) +
                      stat('time', 'Dauer', time(m.term)),
                    'choice',
                    stock < m.dues,
                    service[i]
                  )
                )) +
            (shops.length
              ? row(...shops.map(({ i: site, b }) => btn('site:' + site, 'Stube ' + site + ' · ' + task(a, b))))
              : '')
        )
      })
      .join('')
  )
}
