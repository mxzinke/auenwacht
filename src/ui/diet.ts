import type { App } from '../app'
import type { Need, Realm, Wagon } from '../realm'
import { built, dist, time } from '../state'
import { landName, houseMember } from './names'
import { action, cost, escape, svg } from './icons'
import { btn, row, note, band, meter, card, paid } from './folio'

export const capacity = (r: Realm) => (r.diet.seals[4] === 0 ? 5 : 3)
export const sealCount = (r: Realm) => r.diet.seals.filter(v => v !== null).length
const stamps = [
  '<path d="M20 33V14m0 11Q10 25 10 16q9 1 10 9m0 0q1-8 10-9 0 9-10 9m0-7q-8-1-8-9 7 3 8 9m0 0q1-6 8-9 0 8-8 9m0-4q-5-5 0-11 5 6 0 11M15 30h10"/>',
  '<path d="M9 29q3-5 7-10l-6 3-3-4 9-10-1-4 6 4c10 2 10 11 12 20l-7-5 2 8H12zm13-18q7 3 7 10M13 16l5 4M16 13h1"/>',
  Array.from(
    { length: 5 },
    (_, i) => '<path transform="rotate(' + i * 72 + ' 20 20)" d="M18 16C8 5 23 0 25 9Q26 13 22 16L20 12z"/>'
  ).join('') + '<circle cx="20" cy="20" r="4"/>',
  '<path d="m9 30 18-21 2 2-17 21ZM10 10l2-2 19 22-3 2ZM6 18Q8 9 19 5M21 5q9 2 13 13"/>',
  '<path d="M20 6v19M7 24l4 5q9 2 17 0l6-6q-15 4-27 1ZM17 10l-8 11 8 1zM23 8l8 13-8 1zM19 6h7l-4 2M8 33q6-2 12 0t12 0"/>',
]
export function wax(i: number, lit: boolean) {
  return (
    '<span class="wax wax-' +
    i +
    (lit ? ' sealed' : '') +
    '"><svg viewBox="0 0 40 40" aria-hidden="true">' +
    stamps[i] +
    '</svg></span>'
  )
}
export function strip(a: App) {
  const r = a.state.realm!,
    count = sealCount(r)
  if (a.leaf === 'seals' || a.leaf === 'estate') return ''
  if (r.chapter < 6 && !r.houses.some(h => h.ally) && a.leaf !== 'houses' && a.leaf !== 'court') return ''
  const to = r.houses.findIndex((h, i) => h.ally && r.diet.seals[i] === null)
  const label = count === 5 ? 'Die fünf Siegel' : 'Siegel der Häuser · ' + count + '/5'
  return (
    '<div class="seal-strip">' +
    action(
      'seal:' + (to < 0 ? a.family : to),
      'Die fünf Siegel',
      '<span>' + r.diet.seals.map((v, i) => wax(i, v !== null)).join('') + '</span><b>' + label + '</b>',
      'register',
      false,
      'Die fünf Siegel der Häuser'
    ) +
    (count >= 3 ? btn('book:estate', 'Landtag', !r.diet.charge) : '') +
    '</div>'
  )
}

export function errandLink(a: App, i: number): [string, string] {
  const r = a.state.realm!,
    m = a.catalog.march!
  const offered =
    r.petitions.some(q => m.places[q.place].house === i) ||
    r.wagons.some(w => w.quest.seal === undefined && m.places[w.quest.place].house === i)
  return [offered ? 'appeal:' + i : 'serve:hear:' + i, offered ? 'Bitten des Hauses' : 'Boten rufen']
}
function requirement(a: App, i: number, need: Need): [boolean, string, string, string] {
  const s = a.state,
    r = s.realm!,
    m = a.catalog.march!,
    j = m.diet.tales[i].place
  const p = m.places[j],
    title = escape(landName(a.town, p))
  switch (need.kind) {
    case 'building': {
      const k = need.building,
        name = a.catalog.plans.find(p => p.kind === k)!.name
      const slot = a.town.buildings.findIndex(b => b?.kind === k)
      const done = a.town.buildings.some(b => b?.kind === k && built(b))
      return [done, name, slot < 0 ? 'tool:' + k : 'site:' + slot, slot < 0 ? 'Planen' : 'Bau zeigen']
    }
    case 'service': {
      const [id, label] = errandLink(a, i)
      return [r.houses[i].missions > 0, 'Eine Bitte erfüllen', id, label]
    }
    case 'protection':
      return [r.visits[j].claimed, title + ' schützen', 'visit:' + j, 'Zum Ort']
    case 'keep':
      return [
        a.town.buildings.some(b => b?.kind === 'castle' && built(b) && dist(b.at, p.at) < 0.2),
        title + ' aufbauen',
        'visit:' + j,
        'Zur Burg',
      ]
    case 'pilgrimage':
      return [r.parish.badges[j] > 0, 'Wallfahrt nach ' + title, 'book:parish', 'Zur Kirche']
  }
}
export const answerable = (a: App, i: number) =>
  a.catalog.march!.diet.tales[i].needs.every(n => requirement(a, i, n)[0]) &&
  !a.state.realm!.wagons.some(
    w => w.quest.seal !== undefined && w.quest.place === a.catalog.march!.diet.tales[i].place
  )
function check(done: boolean, text: string, id: string, label: string) {
  return (
    '<div class="duty' +
    (done ? ' fulfilled' : '') +
    '"><b>' +
    svg(done ? 'check' : 'mark') +
    text +
    '</b>' +
    (done ? '' : btn(id, label)) +
    '</div>'
  )
}
export function seals(a: App, journey: (a: App, w: Wagon) => string) {
  const s = a.state,
    r = s.realm!,
    m = a.catalog.march!,
    d = r.diet,
    i = a.family
  const p = m.nobles.houses[i],
    t = m.diet.tales[i],
    h = r.houses[i],
    grant = d.seals[i]
  const count = sealCount(r),
    name = escape(landName(a.town, m.places[t.place]))
  const trip = r.wagons.find(w => w.quest.seal !== undefined && w.quest.place === t.place)
  const tabs =
    '<div class="stamps">' +
    m.nobles.houses
      .map((v, j) =>
        action(
          'seal:' + j,
          v.name,
          wax(j, d.seals[j] !== null),
          'stamp' + (j === i ? ' current' : '') + (r.houses[j].ally ? ' invited' : ''),
          false,
          v.name + (d.seals[j] === null ? '' : ' · besiegelt')
        )
      )
      .join('') +
    '</div>'
  const bar =
    band(
      'Die fünf Siegel · ' + count + '/5',
      '<span class="seal-nav">' +
        btn('book:houses', 'Häuser') +
        btn('book:estate', 'Zum Landtag', count >= 3 && !d.charge) +
        '</span>'
    ) + tabs
  const disclosure = grant !== null ? t.choices[grant] : null
  const author = i === 2 ? houseMember(a, p.kin) : p.spouse
  const address = row(btn('family:' + i, 'Haus ' + p.name), btn('visit:' + t.place, 'Ort zeigen'))
  if (!h.ally)
    return (
      bar +
      card(
        'Haus ' + p.name,
        note(p.tale) +
          note(
            'Besucht das Dorf und schließt einen Bund. Dann vertraut Euch das Haus sein Anliegen an. Drei Siegel öffnen Euch den Landtag.'
          ) +
          row(btn('family:' + i, 'Zum Haus', true), btn('visit:' + p.home, 'Zum Dorf'))
      )
    )
  if (disclosure)
    return (
      bar +
      card(
        'Besiegelt · ' + disclosure.name,
        '<div class="waxed">' + wax(i, true) + note(disclosure.effect) + '</div>' + address,
        'charter'
      ) +
      note('Dieses Versprechen gilt für alle kommenden Jahre. Jede weitere Wahl liegt bei einem anderen Haus.')
    )
  if (trip)
    return (
      bar +
      journey(a, trip) +
      card(
        'Eure Antwort an ' + p.name,
        note(t.choices[trip.quest.seal!].effect) +
          note(
            'Mit der Ankunft in ' +
              name +
              ' ist die Wahl besiegelt. Ruft Ihr den Wagen zurück, bleibt die Hälfte der Fracht.'
          ) +
          address
      )
    )
  const needs = t.needs.map(n => requirement(a, i, n))
  const ready = needs.every(row => row[0])
  if (a.proposal !== null) {
    const option = t.choices[a.proposal]
    return (
      bar +
      card(
        'Eure Antwort an ' + author,
        band('Das Siegel von ' + p.name, wax(i, true)) +
          note('Ihr wählt <b>' + option.name + '</b>. ' + option.effect) +
          note(
            'Eine Fuhre bringt den Brief von ' +
              escape(a.homeName) +
              ' nach ' +
              name +
              '. Bei ihrer Ankunft gilt Eure Wahl für alle kommenden Jahre.'
          ) +
          (r.wagons.length >= capacity(r)
            ? note('Alle Fuhrleute sind beschäftigt. Vollendet zunächst eine Bitte.')
            : '') +
          paid(
            a,
            'serve:seal:' + i + ':' + a.proposal,
            'Brief und Fuhre senden',
            option.price,
            ready && r.wagons.length < capacity(r)
          ) +
          row(btn('seal:' + i, 'Anders entscheiden')),
        'charter'
      )
    )
  }
  const letter =
    '<article class="missive"><h3>' +
    t.title +
    '</h3><p>' +
    t.letter +
    '</p><footer>' +
    author +
    '</footer></article>'
  return (
    bar +
    letter +
    needs.map(([yes, text, id, label]) => check(yes, text, id, label)).join('') +
    '<div class="answer-pair">' +
    t.choices
      .map((choice, j) =>
        card(
          choice.name,
          note(choice.effect) +
            '<div class="payment">' +
            cost(choice.price, a.town.stock) +
            action(
              'propose:' + j,
              choice.name + ' wählen',
              'Antwort verfassen',
              'choice primary',
              !ready,
              'Für ' + choice.name + ' entscheiden'
            ) +
            '</div>'
        )
      )
      .join('') +
    '</div>' +
    note('Nur eines der beiden Werke kann entstehen. Jede Wahl bringt acht Ansehen und ein Siegel.') +
    address
  )
}

function countBits(mask: number) {
  let n = 0
  while (mask) {
    n += mask & 1
    mask >>>= 1
  }
  return n
}
export function estate(a: App) {
  const r = a.state.realm!,
    d = r.diet,
    m = a.catalog.march!,
    c = d.charge,
    n = sealCount(r)
  const top = band(
    n < 5 ? 'Der Landtag' : 'Landvogt der Hirschmark',
    '<span class="seal-nav">' + btn('book:court', 'Hof') + btn('seal:' + a.family, 'Siegel · ' + n + '/5') + '</span>'
  )
  const total = d.honours.reduce((x, y) => x + y, 0)
  const register = card(
    'Die Ehren Eures Hauses · ' + total,
    m.diet.duties.map((duty, i) => band(duty.name, String(d.honours[i]))).join('')
  )
  if (c) {
    const links = [
      ['book:houses', 'Zu den Häusern'],
      ['book:guide', 'Zu den Grenzwachen'],
      ['book:parish', 'Zur Kirche'],
      ['book:court', 'Zum Hof'],
    ]
    const duty = m.diet.duties[c.kind]
    const score = [countBits(c.houses), c.defended, countBits(c.holy), c.judgments][c.kind]
    const target = [3, 2, 2, 3][c.kind]
    const progress =
      c.kind === 0
        ? m.nobles.houses
            .filter((_, i) => c.houses & (1 << i))
            .map(v => v.name)
            .join(' · ')
        : c.kind === 1
          ? m.places
              .filter((_, i) => c.posts & (1 << i))
              .map(v => v.name)
              .join(' · ')
          : c.kind === 2
            ? m.places
                .filter((_, i) => c.holy & (1 << i))
                .map(v => v.name)
                .join(' · ')
            : ''
    return (
      top +
      card(
        duty.name,
        band('Amtsjahr ' + d.rounds, 'Noch ' + time(c.until - a.state.tick)) +
          note(duty.tale) +
          band(['Häuser', 'Abwehr und Wachbesuche', 'Heilige Stätten', 'Urteile'][c.kind], score + ' / ' + target) +
          meter(score / target) +
          (progress ? note(progress) : '') +
          (c.kind === 1 && !c.done
            ? row(
                ...m.places.flatMap((place, i) =>
                  place.kind === 'camp' && r.visits[i].claimed && !(c.posts & (1 << i))
                    ? [btn('visit:' + i, place.name)]
                    : []
                )
              )
            : '') +
          (c.kind === 2
            ? check(c.alms, 'Armenbrot stiften', 'book:parish', 'Zur Pfarrei')
            : c.kind === 3
              ? check(c.tourney, 'Turnier ausrufen', 'book:court', 'Zum Hof')
              : '') +
          band(c.done ? 'Erhalten' : 'Gabe', cost(duty.prize)) +
          (c.done
            ? note(
                'Ihr habt Euer Wort gehalten und zwölf Ansehen gewonnen. Am Ende des Amtsjahrs könnt Ihr erneut antreten.'
              )
            : row(btn(links[c.kind][0], links[c.kind][1], true))),
        'charter'
      ) +
      register
    )
  }
  return (
    top +
    note(
      n < 3
        ? 'Bringt die Siegel dreier verbündeter Häuser mit. Dann könnt Ihr eines der vier Ämter übernehmen. Für jedes Amt habt Ihr vier Jahreszeiten Zeit.'
        : 'Wählt ein Amt für die nächsten vier Jahreszeiten. Ab Eurer Zusage zählen Eure Taten. Haltet Ihr Wort, erhaltet Ihr die Gabe des Landtags und zwölf Ansehen.'
    ) +
    m.diet.duties
      .map((duty, i) => {
        const ring = i === 3 && !a.town.buildings[0]!.rank
        return card(
          duty.name,
          note(duty.tale) +
            band('Gabe', cost(duty.prize)) +
            (n < 3
              ? ''
              : ring
                ? row(btn('panel:castle', 'Zuerst zur Ringburg ausbauen'))
                : row(btn('serve:pledge:' + i, 'Amt übernehmen', true, false, duty.name + ' · Für ein Jahr zusagen')))
        )
      })
      .join('') +
    (total ? register : '')
  )
}
