import { steward } from './steward'
import type { App } from '../app'
import { built, type Goods, type Kind, type State } from '../state'
import { seasonIndex, type March, type Standing } from '../realm'
import { action, can, cost, describe, escape, goods, svg, symbol, stat, stats } from './icons'
import { descriptions } from './panels'
import { houseMember, landName } from './names'
import { errands, reliefOrder, reinforcements } from './fief'
import { arrival, face } from './feud'
import { answerable, capacity, sealCount, wax } from './diet'

interface Answer {
  label: string
  effect: string
  act: string
  income?: Goods
  glory?: number
  price?: Goods
  /** Why this answer cannot be given yet. */
  off?: string
  /** How much the steward would like it. */
  worth: number
}
export interface Matter {
  id: string
  from: string
  title: string
  story: string
  picture: string
  answers: Answer[]
  urgent?: boolean
  /** Read once, nothing waits for an answer. */
  news?: boolean
  /** Figures below the text. */
  tally?: string
}
/** A trade that offers its services for the first time. */
export const craft = (kind: Kind) => 'craft:' + kind
/** News that an older chronicle has long taken for granted. */
export const settled = ({ realm: r }: State) =>
  r ? [...r.known.map(craft), ...Array.from({ length: r.standing.rank }, (_, i) => 'title:' + (i + 1))] : []
/** What arrives as a letter needs no crier. */
export function heralded(a: App, { tick, text }: State['log'][number]) {
  const r = a.state.realm
  if (!r) return false
  const letter = r.feuds.letter
  const key = letter && a.catalog.march!.feuds.lords[letter.lord].key
  if (letter && key && tick === letter.tick && text.toLowerCase().includes(key)) return true
  // The barrel merchant and the ransom note lay themselves on the table.
  const plot = r.plots?.current
  if (plot?.step === 'asking' && tick === plot.begun && /Fässern steht vor dem Tor|Zettel am Tor/.test(text))
    return true
  // A plain new leaf gets its own line that leads to the tree.
  if (r.linden && /^Die Linde treibt aus: [^.]*\.$/.test(text)) return true
  return (
    (tick === r.standing.since && r.standing.rank > 0 && text.includes('Ihr')) ||
    a.catalog.march!.unlocks.some(u => u.text && text.endsWith(' · ' + u.text))
  )
}
const wanting = (goals: Standing['goals']) =>
  goals
    .filter(g => g.have < g.need)
    .map(g => g.text)
    .join(', ') || 'nur noch ein ruhiger Tag'
const relic = (i: number) => symbol(i, 'relic picture')
const sum = (g: Goods) => g.reduce((x, y) => x + y, 0)
const yearly = (g: Goods) => 'Alle zwei Minuten ' + describe(g).replaceAll(' · ', ', ')

/** What the scribe adds up when there is no higher title left. */
function reign(s: State, m: March) {
  const r = s.realm!,
    t = s.towns[0]
  const years = Math.max(1, Math.floor(s.tick / m.year))
  const beaten = r.feuds.foes.reduce((n, f) => n + f.beaten, 0)
  return stats(
    stat('time', 'Jahre auf der Burg', years + (years === 1 ? ' Jahr' : ' Jahre')),
    stat('people', 'Bewohner', t.residents),
    stat('home', 'Gebäude', t.buildings.filter(b => b && built(b)).length),
    stat('book', 'Erfüllte Bitten', r.quests),
    stat('sword', 'Gewonnene Fehden', beaten),
    stat('spark', 'Ansehen', r.renown)
  )
}

/** Everything that waits for a word from the lord, the most pressing first.
 * Nothing here grants anything. Each answer is an ordinary order. */
export function matters(a: App): Matter[] {
  const s = a.state,
    r = s.realm,
    m = a.catalog.march
  if (!r || !m || a.net) return []
  const list: Matter[] = [],
    advice: Matter[] = []
  const lord = escape(a.homeName)
  if (r.attack && !r.steward.guard && !reinforcements(a)) {
    const raid = r.attack,
      ready = reliefOrder(a).length
    const place = raid.place === null ? lord : escape(m.places[raid.place].name)
    list.push({
      id: 'raid:' + raid.arrives,
      from: 'Ein Bote, außer Atem',
      title: 'Räuber vor ' + place,
      story:
        (raid.camp === null ? 'Fremde Reiter' : 'Männer aus ' + escape(m.places[raid.camp].name)) +
        ' sammeln sich am Waldrand. Die Leute treiben das Vieh in die Scheunen und sehen zur Burg herüber.',
      picture: relic(11),
      urgent: true,
      answers: [
        {
          label: 'Schickt die Wache',
          effect: 'Sie bricht sofort auf und findet den Weg allein.',
          act: 'relief',
          off: ready ? '' : 'Die Wache erholt sich am Tor.',
          worth: 5,
        },
        {
          label: 'Ich sehe selbst nach',
          effect: 'Euer Blick eilt voraus. Die Wache wartet.',
          act: 'look-raid',
          worth: 0,
        },
      ],
    })
  }
  const feud = r.feuds.current
  if (feud?.stage === 'declared' && !feud.defied) {
    const lordship = m.feuds.lords[feud.lord]
    list.push({
      id: 'feud:' + feud.declared,
      from: escape(lordship.name),
      title: 'Ein Fehdebrief',
      story:
        'Gefordert: ' +
        describe(feud.demand).replaceAll(' · ', ', ') +
        '. Sonst steht ein Heer ' +
        arrival(a, feud) +
        ' am Tor.',
      picture: '<img src="' + face(lordship.key, 'declare') + '" alt="">',
      urgent: true,
      answers: [
        { label: 'Brief lesen', effect: 'Zahlen oder es darauf ankommen lassen.', act: 'dialog:feud', worth: 1 },
      ],
    })
  }
  if (a.town.arrears > 0)
    list.push({
      id: 'wages:' + Math.floor(s.tick / m.tithe),
      from: 'Der Hauptmann der Wache',
      title: 'Der Sold ist überfällig',
      story:
        'Die Leute murren und kämpfen schlechter. Fehlt er noch einmal, zieht ein Trupp ab und nimmt die Spieße mit.',
      picture: relic(6),
      urgent: true,
      answers: [{ label: 'Zur Wache', effect: 'Dort steht, wer wie viel bekommt.', act: 'panel:army', worth: 1 }],
    })
  // News is read once and then belongs to the annals.
  const fresh = (id: string) => a.matter === id || !a.desk.read.includes(id)
  const { rank, since, name, next, goals } = r.standing
  if (rank && fresh('title:' + rank))
    list.push({
      id: 'title:' + rank,
      from: 'Im Namen der Mark',
      title: name,
      story: escape(r.annals.find(e => e.tick === since)?.text ?? 'Ihr seid nun ' + name + '.'),
      tally: next ? '' : reign(s, m),
      picture: '<img src="./crest.svg" alt="">',
      news: true,
      answers: [
        {
          label: next ? 'So sei es' : 'Weiter regieren',
          effect: next
            ? 'Der nächste Titel heißt ' + next + '. Es fehlt: ' + wanting(goals) + '.'
            : 'Höher hinauf führt nur noch die Turmtreppe.',
          act: 'dismiss',
          worth: 0,
        },
      ],
    })
  for (const { kind, text } of m.unlocks) {
    const id = craft(kind)
    if (!text || !r.known.includes(kind) || kind === m.guide[r.chapter] || !fresh(id)) continue
    if (a.town.buildings.some(b => b?.kind === kind)) continue
    advice.push({
      id,
      from: 'Der Vogt empfiehlt',
      title: a.catalog.plans.find(p => p.kind === kind)!.name,
      story: text,
      picture: steward(),
      news: true,
      answers: [
        {
          label: 'Einen Platz suchen',
          effect: descriptions[kind],
          act: 'tool:' + kind,
          price: a.catalog.plans.find(p => p.kind === kind)!.price,
          worth: 0,
        },
      ],
    })
  }
  // A young household has enough to learn without the quarrels of others.
  if (r.chapter < 3) return [...list, ...advice]
  if (r.decree === null && s.tick >= 900) {
    const turn = seasonIndex(s, m),
      c = m.nobles.cases[turn % m.nobles.cases.length]
    list.push({
      id: 'case:' + turn,
      from: 'Vor Eurem Richterstuhl',
      title: c.title,
      story: c.tale,
      picture: relic(10),
      answers: c.options.map((o, i) => ({
        label: o.name,
        effect: yearly(o.income) + ' bis zum Ende der Jahreszeit. Ansehen +' + o.glory + '.',
        income: o.income,
        glory: o.glory,
        act: 'serve:charter:' + i,
        price: o.price,
        worth: o.glory * 3 + sum(o.income) - sum(o.price) * 0.3,
      })),
    })
  }
  m.nobles.houses.forEach((p, i) => {
    const h = r.houses[i],
      tale = m.diet.tales[i]
    if (!h.ally && h.trust >= 2 && r.visits[p.home].visited)
      list.push({
        id: 'bond:' + i,
        from: 'Haus ' + p.name,
        title: 'Ein Bund mit ' + p.name,
        story:
          escape(p.tale) + ' Zweimal wart Ihr zur Stelle, als es darauf ankam. Nun reicht Euch das Haus die Hand.',
        picture: wax(i, true),
        answers: [
          {
            label: 'Den Bund schließen',
            effect: yearly(p.tribute) + '. Ihre Schützen halten einzelne Räuber auf.',
            act: 'serve:alliance:' + i,
            price: m.nobles.oath,
            worth: 5,
          },
        ],
      })
    if (h.ally && r.diet.seals[i] === null && answerable(a, i)) {
      const full = r.wagons.length >= capacity(r)
      list.push({
        id: 'seal:' + i,
        from: i === 2 ? houseMember(a, p.kin) : p.spouse,
        title: tale.title,
        story: tale.letter + ' Eure Antwort gilt für alle kommenden Jahre.',
        picture: wax(i, true),
        answers: tale.choices.map((c, j) => ({
          label: c.name,
          effect: c.effect,
          act: 'serve:seal:' + i + ':' + j,
          price: c.price,
          off: full ? 'Alle Fuhrleute sind unterwegs.' : '',
          worth: 2 - j,
        })),
      })
    }
    if (
      h.ally &&
      !h.gift &&
      h.trust >= 5 &&
      h.missions &&
      a.town.buildings[0]!.rank &&
      r.next_feast <= s.tick &&
      !r.feast
    )
      list.push({
        id: 'wed:' + i,
        from: 'Haus ' + p.name,
        title: 'Eine Hochzeit mit ' + p.name,
        story:
          escape(p.tale) +
          ' ' +
          houseMember(a, p.kin) +
          ' und ' +
          p.spouse +
          ' bitten um Euren Segen und um eine Morgengabe, die bleibt.',
        picture: wax(i, true),
        answers: (['fields', 'forge', 'trade'] as const).map((g, j) => ({
          label: ['Felder', 'Eine Schmiede', 'Handelsrechte'][j],
          effect: yearly(m.nobles.gifts[j]) + '. Gefeiert wird im Burghof.',
          act: 'wed:' + i + ':' + g,
          price: m.nobles.wedding,
          worth: 3 - j,
        })),
      })
  })
  if (sealCount(r) >= 3 && !r.diet.charge)
    list.push({
      id: 'office:' + r.diet.rounds,
      from: 'Die fünf Häuser der Mark',
      title: 'Der Landtag ruft',
      story: 'Drei Siegel sprechen für Euch. Der Landtag bietet Euch ein Amt für die nächsten vier Jahreszeiten an.',
      picture: relic(12),
      answers: m.diet.duties.map((d, i) => ({
        label: d.name,
        effect: d.tale,
        act: 'serve:pledge:' + i,
        off: i === 3 && !a.town.buildings[0]!.rank ? 'Dafür braucht Ihr einen Palas.' : '',
        worth: 4 - i,
      })),
    })
  // The first errand arrives by letter. Later ones simply wait at court.
  const plea = r.quests === 0 && !r.wagons.length && !r.steward.court ? r.petitions[0] : undefined
  if (plea) {
    const [name, tale] = errands[plea.task]
    list.push({
      id: 'plea:' + plea.id,
      from: escape(landName(a.town, m.places[plea.place])),
      title: name,
      story: tale,
      picture: relic(13),
      answers: [
        {
          label: plea.task === 'watch' ? 'Eine Wache zusagen' : 'Eine Fuhre senden',
          effect: 'Sie bringt ' + describe(plea.reward).replaceAll(' · ', ', ') + ' und gute Nachbarschaft.',
          act: 'serve:accept:' + plea.id,
          price: plea.task === 'watch' ? undefined : plea.price,
          worth: 2,
        },
        {
          label: 'Diesmal nicht',
          effect: 'Der Bote zieht höflich weiter.',
          act: 'serve:decline:' + plea.id,
          worth: 0,
        },
      ],
    })
  }
  // What presses comes first, what the steward would like comes last.
  return [...list, ...advice]
}

export function obstacle(a: App, answer: Answer) {
  if (answer.off) return answer.off
  if (!answer.price || can(answer.price, a.town.stock)) return ''
  const missing = answer.price.flatMap((n, i) => (n > a.town.stock[i] ? [n - a.town.stock[i] + ' ' + goods[i]] : []))
  return 'Es fehlen noch ' + missing.join(' und ') + '.'
}
export const entrusted = (a: App, m: Matter) =>
  m.answers.filter(o => !obstacle(a, o)).sort((x, y) => y.worth - x.worth)[0]

export function envelope(a: App) {
  const m = a.modal || a.hidden || a.tool || a.almanac || a.stores ? undefined : a.unread
  if (!m) return ''
  return action(
    'letter:' + m.id,
    'Brief öffnen · ' + m.title,
    '<span class="envelope">' +
      '<svg viewBox="0 0 84 60" aria-hidden="true"><path class="sheet" d="M2 4h80v52H2z"/><path class="fold" d="M2 56 34 27M82 56 50 27"/><path class="flap" d="M2 4h80L46 34q-4 3-8 0Z"/></svg>' +
      '<i class="blob"></i></span>' +
      '<span class="sender"><small>' +
      m.from +
      '</small><b>' +
      m.title +
      '</b></span>',
    'post' + (m.urgent ? ' urgent' : ''),
    false,
    ''
  )
}

export const isAdvice = (m: Matter) => m.id.startsWith('craft:')
let unfolded = false
export const unfoldAdvice = () => (unfolded = !unfolded)
/** The list at court. Letters that were laid aside can be taken up again.
 * Suggestions for new houses share one line until somebody asks for them. */
export function pile(a: App) {
  if (!a.open.length) return ''
  const item = (m: Matter) =>
    action(
      'letter:' + m.id,
      m.title,
      svg('letter') + '<span><b>' + m.title + '</b><small>' + m.from + '</small></span>' + svg('right'),
      'item' + (m.urgent ? ' urgent' : ''),
      false,
      ''
    )
  const advice = a.open.filter(isAdvice)
  const few = advice.length < 2
  return (
    '<div class="pile">' +
    a.open
      .filter(m => few || !isAdvice(m))
      .map(item)
      .join('') +
    (few
      ? ''
      : action(
          'advice',
          'Vorschläge des Vogts',
          svg('quill') +
            '<span><b>Vorschläge des Vogts</b><small>' +
            advice.length +
            ' neue Bauten</small></span>' +
            svg(unfolded ? 'down' : 'right'),
          'item advice',
          false,
          ''
        ) + (unfolded ? advice.map(item).join('') : '')) +
    '</div>'
  )
}

export function letterCard(a: App) {
  const m = a.open.find(m => m.id === a.matter)
  if (!m)
    return (
      '<div class="parchment">' +
      steward() +
      '<h2>Schon erledigt</h2><p>Der Vogt legt den Brief zu den Akten.</p><footer>' +
      action('dismiss', 'Weiter', 'Weiter', 'quiet', false, '') +
      '</footer></div>'
    )
  const best = entrusted(a, m)
  return (
    '<article class="parchment"><div class="vignette">' +
    m.picture +
    '</div><small class="from">' +
    m.from +
    '</small><h2>' +
    m.title +
    '</h2><p>' +
    m.story +
    '</p>' +
    (m.tally ?? '') +
    '<div class="answers">' +
    m.answers
      .map(o => {
        const no = obstacle(a, o)
        return action(
          o.act,
          o.label,
          '<b>' +
            o.label +
            '</b>' +
            (o.price ? cost(o.price, a.town.stock) : '') +
            '<small>' +
            (o.income
              ? cost(o.income) + ' / 2 min bis Saisonende · ' + stat('spark', 'Ansehen', '+' + o.glory)
              : o.effect) +
            '</small>' +
            (o.off ? '<small class="obstacle">' + o.off + '</small>' : ''),
          'answer',
          !!no,
          no || o.effect
        )
      })
      .join('') +
    '</div><footer>' +
    (best && m.answers.length > 1
      ? action(
          'entrust',
          'Der Vogt soll entscheiden',
          steward(m.urgent ? 'stern' : 'calm') + 'Vogt entscheidet',
          'quiet',
          false,
          ''
        )
      : '') +
    (m.id.startsWith('title:')
      ? ''
      : action('dismiss', 'Schließen', m.news ? 'Gut zu wissen' : 'Später', 'quiet', false, '')) +
    '</footer></article>'
  )
}
