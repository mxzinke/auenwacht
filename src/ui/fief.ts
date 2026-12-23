import { stronghold, landName, houseMember } from './names'
import type { App } from '../app'
import { estimate } from '../engine'
import { built, dist, engine, homes, ranged, time, type Kind, type Point, type Squad } from '../state'
import { onGrid, snap } from './field'
import {
  masonry,
  crop,
  plants,
  harvest,
  buildingTime,
  domains,
  rankName,
  seats,
  season,
  seasonIndex,
  type Errand,
  type Petition,
  type Wagon,
  type Deed,
  type Gift,
} from '../realm'
import { action, art, can, cost, escape, iconBtn, svg, stat, stats, help, describe } from './icons'
import { btn, row, note, band, meter, card, paid, fold } from './folio'
import { seals, estate, strip, capacity, errandLink, wax } from './diet'
import { pile } from './post'
import { office } from './doors'
import { today, yearOf } from './calendar'
import { trialName } from './trial'
import { greatWork, material, castleLabour } from './works'
import { greatIssue } from './build'

type Page = 'guide' | 'requests' | 'houses' | 'court' | 'parish' | 'annals'
export type Leaf = Page | 'seals' | 'estate'
const guides: [string, string, Point][] = [
  ['Das erste Holz', 'Ein Forsthaus am Waldrand liefert die Stämme für alles Weitere.', [-14, -5]],
  [
    'Ein festes Fundament',
    'Legt den Steinbruch nah an einen Felsen. Ohne Stein keine Häuser und keine Mauern.',
    [-13, -15],
  ],
  [
    'Unter einem Dach',
    'Ein Wohnhaus bietet vier Menschen Platz. Erst dann ziehen weitere Handwerker zu.',
    [-6.5, 0.5],
  ],
  ['Die erste Saat', 'Auf den goldenen Wiesen wächst das Korn rascher. Danach braucht es eine Mühle.', [-11, 5]],
  ['Im Wind', 'Die Windmühle macht aus einem Sack Korn zwei Säcke Mehl. Haltet die Wege kurz.', [-1, 4]],
  [
    'Brot für die Wache',
    'Die Backstube backt zwei Laibe aus einem Sack Mehl. Davon leben Familien und Wache.',
    [-1, -8],
  ],
  ['Ein Platz für Händler', 'Auf dem Markt tauscht Ihr Vorräte. Die Höfe ringsum lagern dort auch.', [-6, 6]],
  ['Behauener Stein', 'Der Steinmetz macht aus Bruchstein Quader. Bergwerk und Schmiede wollen beides.', [-9, -11]],
  [
    'Erz aus dem Berg',
    'Setzt das Bergwerk an eine Eisenader. Kupfer und Silber haben Zeit, der Schmied nicht.',
    [4, -10],
  ],
  ['Rauch im Wald', 'Der Köhler brennt Holz zu Kohle oder kocht Pech. Ohne Kohle schmilzt kein Erz.', [-16, -1]],
  ['Feuer und Erz', 'Die Schmelzhütte macht aus Erz und Kohle Eisen, Kupfer oder Taler.', [2, -6]],
  ['Hammer und Amboss', 'Der Schmied schmiedet aus Eisen Waffen und Rüstzeug für die Wache.', [5, 5]],
  ['Drill', 'Auf dem Übungsplatz lernen Eure Leute Schwert und Hellebarde. Und wo vorn ist.', [8, 0]],
  ['Glocken über dem Tal', 'Ernennt einen Baumeister und baut die Dorfkirche. Sie wächst Stufe um Stufe.', [-4, 9]],
]
export const errands: Record<Errand, [string, string]> = {
  beams: ['Ein Dach vor dem Regen', 'Für das undichte Dach der Herberge fehlen Balken.'],
  bread: ['Brot für die Schnitter', 'Die Ernte drängt. Die Leute essen heute auf dem Feld.'],
  salt: ['Die Salzstraße', 'Kauft Salz für das Pökelfleisch auf dem Markt im Osten.'],
  grain: ['Saat für das nächste Jahr', 'Ein Mäusefraß hat die Wintersaat verdorben.'],
  stone: ['Der Dorfbrunnen', 'Ein Brunnenring ist gebrochen. Schickt Steine für die Einfassung.'],
  bells: ['Glockenguss', 'Eine neue Glocke soll Reisenden bei Nebel den Weg weisen.'],
  smith: ['Die Pflugscharen', 'Der Schmied braucht Eisen, bevor der erste Pflug ausrückt.'],
  charity: ['Die Armenküche', 'Die Pilger bitten um Brot und Mehl für die Kranken.'],
  wool: ['Eine Fuhre Wolle', 'Rüstet einen Wagen für den Wollmarkt aus.'],
  watch: ['Eine Nachtwache', 'Haltet mit einem Trupp 25 Sekunden am Ort Wache.'],
  escort: [
    'Unter Eurem Geleit',
    'Begleitet den Wagen. Räuber lauern am Weg und ohne Wachen halten die Fuhrleute an.',
  ],
  blades: ['Die Dorfwehr', 'Die Dorfwehr bittet um Waffen für den Schutz der Höfe.'],
}
const effects = {
  abbey: 'Das Kloster unterstützt Eure Backstuben.',
  quarry: 'Die Stollen liefern Baustoffe und Eisen.',
  camp: 'Eine Grenzwache vertreibt die Räuber. Von hier brechen keine neuen Scharen auf. Eure Schützen halten Wache.',
  shrine: 'Pilger weisen Euch den Weg zu einem weiteren Ort.',
  hamlet: 'Die Bauern liefern Speise und Getreide.',
  ruin: 'Hier könnt Ihr eine weitere Burg gründen und ringsum ein neues Dorf bauen.',
  port: 'Der Handel mit Salz und Holz öffnet Euch die Kassen der Schiffer.',
}
export const placeNames = {
  abbey: 'Abtei',
  quarry: 'Bergwerk',
  camp: 'Räuberlager',
  shrine: 'Wegkreuz',
  hamlet: 'Dorf',
  ruin: 'Burgruine',
  port: 'Hafen',
}
const deeds = {
  abbey: 'Spital stiften',
  quarry: 'Stollen öffnen',
  camp: 'Wacht einrichten',
  shrine: 'Wegkreuz erneuern',
  hamlet: 'Schutz gewähren',
  ruin: 'Burg gründen',
  port: 'Kai ausbauen',
}
const title = (t: string) =>
  '<header class="panel-top"><h2>' + t + '</h2>' + iconBtn('close', 'Schließen', 'close', 'tiny') + '</header>'
export function readyCompany(a: App, at: Point): Squad | undefined {
  const rank = (u: Squad) =>
    dist(u.at, at) +
    (u.station !== null ? 120 : 0) +
    (a.state.realm!.wagons.some(w => w.guard === u.id) ? 120 : 0) +
    (ranged(u.kind) ? 5 : 0)
  return a.units.filter(u => u.hp > 0 && !engine(u.kind)).sort((u, v) => rank(u) - rank(v))[0]
}
function within(a: App, i: number) {
  return a.units.some(
    u => u.hp > 0 && !engine(u.kind) && !u.entrance && dist(u.at, a.catalog.march!.places[i].at) < 8.5
  )
}
export function housingAdvice(a: App) {
  const town = a.town
  if (town.buildings.some(b => b && !built(b) && (b.kind === 'house' || b.kind === 'gable')))
    return 'Ein Haus ist im Bau. Wenn es bezugsfertig ist, können die neuen Leute einziehen.'
  const price = a.catalog.plans.find(p => p.kind === 'house')!.price
  for (const mat of [1, 0]) {
    const n = price[mat] - town.stock[mat]
    if (n <= 0) continue
    const missing = mat ? (n === 1 ? 'ein Stein' : n + ' Steine') : n === 1 ? 'ein Stamm' : n + ' Stämme'
    const workshop = mat ? 'quarry' : 'woodcutter'
    const gathering = a.state.realm && town.homes <= town.residents && !town.buildings.some(b => b?.kind === workshop)
    return (
      'Für das Wohnhaus ' +
      (n === 1 ? 'fehlt ' : 'fehlen ') +
      missing +
      '. ' +
      (gathering
        ? 'Die Familien sammeln alle 15 Sekunden ' + (mat ? 'einen Feldstein.' : 'einen Stamm.')
        : 'Prüft die Lieferung aus dem ' + (mat ? 'Steinbruch.' : 'Forsthaus.'))
    )
  }
  return 'Baut ein Wohnhaus für vier oder ein Giebelhaus für sechs weitere Menschen.'
}
/** The commission asks for iron, so the button says so. */
const wanted = (kind: Kind, name: string) => (kind === 'mine' ? 'Eisenbergwerk' : name)
export function firstNeed(a: App) {
  const r = a.state.realm!,
    m = a.catalog.march!
  const kind = m.guide[r.chapter]
  if (!kind) return
  const found = a.catalog.plans.find(p => p.kind === kind)!
  const plan = { ...found, name: wanted(kind, found.name) }
  const index = a.town.buildings.findIndex(
    b =>
      (b?.kind === kind && (kind !== 'mine' || b.vein == null || b.vein === 0)) ||
      (kind === 'house' && b?.kind === 'gable')
  )
  const step = guides[r.chapter]
  const worker = kind !== 'market' && kind !== 'house'
  const noBeds = worker && a.town.homes <= a.town.residents
  const reason = noBeds
    ? housingAdvice(a)
    : !can(plan.price, a.town.stock)
      ? kind === 'woodcutter'
        ? 'Die Familien sammeln alle 15 Sekunden einen Stamm, bis das Holz für ein Forsthaus reicht.'
        : 'Die Träger sammeln noch Vorräte.'
      : ''
  return { kind, plan, index, step, reason, noBeds }
}
/** The very next step. When nobody could move in, a roof comes first. */
export function nextNeed(a: App) {
  const need = firstNeed(a)
  if (!need || !need.noBeds || need.index !== -1) return need && { ...need, roof: false }
  const plan = a.catalog.plans.find(p => p.kind === 'house')!
  return {
    ...need,
    roof: true,
    kind: plan.kind,
    plan,
    index: a.town.buildings.findIndex(b => (b?.kind === 'house' || b?.kind === 'gable') && !built(b)),
    step: guides[2],
    reason: can(plan.price, a.town.stock) ? '' : need.reason,
  }
}
function answering(u: Squad, goal: Point) {
  return (
    u.hp > 0 && !engine(u.kind) && (dist(u.at, goal) < 6 || (u.path.length > 0 && dist(u.path.at(-1)!, goal) < 5))
  )
}
export function reinforcements(a: App) {
  const raid = a.state.realm?.attack
  return raid && a.units.find(u => answering(u, raid.goal))
}
export function reliefOrder(a: App) {
  const raid = a.state.realm?.attack
  if (!raid) return []
  if (a.ids.length) return a.ids
  const to = raid.goal
  const post = a.units.filter(u => answering(u, to)).length
  const sent = a.state.realm!.wagons.map(w => w.guard)
  const ready = a.units.filter(
    u => u.hp && !engine(u.kind) && u.station === null && !sent.includes(u.id) && !answering(u, to)
  )
  const rank = (u: Squad) =>
    dist(u.at, to) / (u.kind === 'rider' ? 1.5 : 1) + (ranged(u.kind) ? 5 : 0) + (u.target || u.path.length ? 140 : 0)
  return ready
    .sort((l, r) => rank(l) - rank(r))
    .slice(0, Math.max(1, raid.bands - post))
    .map(u => u.id)
}

function alert(a: App, primary = false) {
  const r = a.state.realm!,
    s = a.state,
    m = a.catalog.march!
  if (!r.attack) return ''
  const raid = r.attack,
    name = raid.place === null ? a.homeName : m.places[raid.place].name
  const early = raid.arrives > s.tick
  const guard = reinforcements(a)
  const available = reliefOrder(a)
  const command = guard ? 'Verstärken' : 'Wache entsenden'
  const origin = raid.camp === null ? null : m.places[raid.camp]
  const bands = early ? raid.bands : s.squads.filter(u => raid.attackers.includes(u.id) && u.hp).length
  return card(
    escape(name) +
      ' braucht Hilfe ' +
      help(
        early
          ? 'Die Räuber sammeln sich noch. Eilt ihnen zuvor!'
          : raid.place === null
            ? 'Haltet den Feind vom Tor fern, bis das Horn ihn zum Rückzug ruft.'
            : 'Haltet die Räuber von den Häusern fern. Bleiben sie allein im Dorf, plündern sie die Vorräte.'
      ),
    stats(
      stat('sword', 'Feindliche Trupps', bands),
      origin ? stat('map', 'Herkunft', origin.name) : '',
      early
        ? stat('time', 'Bis zum Angriff', 'Angriff · ' + time(raid.arrives - s.tick))
        : raid.place === null
          ? stat('time', 'Bis zum Rückzug', 'Rückzug · ' + time(raid.until - s.tick))
          : ''
    ) +
      (raid.place !== null && !early
        ? band('Plünderung', time(raid.plunder) + ' / ' + time(raid.limit)) + meter(raid.plunder / raid.limit)
        : '') +
      row(guard ? btn('follow:' + guard.id, 'Mit der Wache ziehen', primary) : '', btn('look-raid', 'Zum Überfall')) +
      row(
        available.length ? btn('relief', command + ' · ' + available.length, primary && !guard) : '',
        btn('panel:army', 'Trupps wählen')
      ) +
      (early && origin && r.visits[raid.camp!].known ? row(btn('visit:' + raid.camp, 'Zum Räuberlager')) : ''),
    'raid-card'
  )
}
function guide(a: App) {
  const r = a.state.realm!,
    m = a.catalog.march!
  const item = firstNeed(a)
  let first = ''
  if (item) {
    const { plan, index, step, reason, kind, noBeds } = item
    first = card(
      step[0] + ' · ' + (r.chapter + 1) + ' von ' + m.guide.length,
      '<div class="commission">' +
        art(plan.kind) +
        '<b>' +
        plan.name +
        '</b>' +
        help(step[1]) +
        '</div>' +
        band('Lohn', cost(m.welcome[r.chapter]) + ' + 1 Ansehen') +
        (index !== -1
          ? row(btn('site:' + index, plan.name + ' im Bau', true))
          : kind === 'church' && r.works.master === null
            ? row(btn('dialog:masters', 'Baumeister ernennen', true), btn('tool:' + kind, 'Bauplatz wählen'))
            : reason
              ? note(reason) +
                (noBeds && can(a.catalog.plans.find(p => p.kind === 'house')!.price, a.town.stock)
                  ? row(btn('tool:house', 'Wohnhaus planen', true), btn('panel:build', 'Gebäude'))
                  : row(btn('panel:build', 'Gebäude'), btn('panel:trade', 'Markt')))
              : paid(a, 'suggest', 'Bauplatz zeigen', plan.price) +
                row(btn('tool:' + kind, 'Selbst einen Platz wählen')))
    )
  } else {
    first = card('Grundstein ' + svg('check'), row(btn('book:requests', 'Briefe', true)))
  }
  const camps = m.places.flatMap((p, i) => (p.kind === 'camp' ? [i] : []))
  const posts = camps.filter(i => r.visits[i].claimed)
  const uncovered = camps.find(i => r.visits[i].known && !r.visits[i].claimed)
  const watch =
    uncovered !== undefined || posts.length
      ? card(
          'Die Grenzwachen · ' + posts.length + '/' + camps.length,
          help(
            posts.length === camps.length
              ? 'Alle fünf Lager sind geräumt. Die Dörfer der Mark haben Frieden.'
              : 'Nehmt ein Lager und setzt dort eine Wache ein. Die Orte dieses Hauses sind dann vor neuen Überfällen sicher.'
          ) +
            (uncovered !== undefined
              ? row(btn('visit:' + uncovered, m.places[uncovered].name + ' zeigen'), btn('panel:army', 'Zur Wache'))
              : '')
        )
      : ''
  const points = m.places.map((p, i) => ({ p, i })).filter(({ i }) => !r.visits[i].claimed)
  const task = (i: number, headline: string, how: string) =>
    row(action('visit:' + i, headline, svg('map') + headline, 'choice', false, how))
  const village = points.find(({ p }) => p.kind === 'hamlet')
  const fort = points.find(({ p }) => p.kind === 'ruin')
  const t = r.standing
  return (
    band(escape(t.name), 'Ansehen ' + r.renown + ' · ' + trialName(a.state.trial)) +
    (t.next
      ? card(
          svg('crown') + ' ' + escape(t.next),
          t.goals
            .map(g => {
              const done = g.have >= g.need
              return (
                '<div class="duty' +
                (done ? ' fulfilled' : '') +
                '"><b>' +
                svg(done ? 'check' : 'mark') +
                escape(g.text) +
                '</b>' +
                (g.need > 1 ? '<span>' + g.have + ' von ' + g.need + '</span>' : '') +
                '</div>'
              )
            })
            .join('')
        )
      : '') +
    first +
    fold(
      'expeditions',
      'Erkundung',
      (village
        ? task(
            village.i,
            'Nachbarn in Not',
            'Folgt den Wegen zu den Dörfern. Helft gegen Räuber oder schickt den Leuten Güter. So gewinnt Ihr Vertrauen.'
          )
        : '') +
        watch +
        (fort
          ? task(
              fort.i,
              'Von Burg zu Burg',
              'Sucht eine alte Burgstelle. Eine Wache vor Ort und Vorräte für den Aufbau sichern Euch ein eigenes Lehen.'
            )
          : ''),
      'map'
    )
  )
}
function request(a: App, q: Petition) {
  const p = a.catalog.march!.places[q.place],
    r = a.state.realm!
  const [name, tale] = errands[q.task]
  const busy = r.wagons.length >= capacity(r)
  const watch = q.task === 'watch'
  return fold(
    'petition-' + q.id,
    name,
    band(escape(landName(a.town, p)), help(tale)) +
      stats(
        cost(q.price, a.town.stock),
        svg('arrow'),
        cost(q.reward),
        stat('spark', 'Ansehen', '+' + q.fame),
        stat('heart', 'Vertrauen', '+' + (q.task === 'escort' ? 2 : 1))
      ) +
      row(
        action('visit:' + q.place, 'Ort zeigen', svg('map'), 'icon-button'),
        action(
          'serve:accept:' + q.id,
          watch ? 'Wache zusagen' : 'Fuhre senden',
          (watch ? 'Wache zusagen' : 'Senden') +
            (busy ? stat('time', 'Fuhrleute und Wachen beschäftigt', r.wagons.length + '/' + capacity(r), true) : ''),
          'choice',
          busy || (!watch && !can(q.price, a.town.stock)),
          tale
        ),
        action(
          'serve:decline:' + q.id,
          'Bitte ablehnen',
          'Ablehnen',
          'quiet',
          false,
          'In Kürze kommt eine neue Bitte.'
        )
      ),
    watch ? 'shield' : 'letter',
    wax(p.house, r.houses[p.house].ally)
  )
}
function journey(a: App, w: Wagon) {
  const p = a.catalog.march!.places[w.quest.place]
  const u = readyCompany(a, w.at)
  const wait = w.wait
    ? { guard: 'Wartet auf eine Wache', danger: 'Räuber am Weg', road: 'Weg blockiert · Öffnet einen Durchgang' }[
        w.wait
      ]
    : w.quest.task === 'watch'
      ? 'Auf Wache'
      : 'Unterwegs'
  return card(
    (w.quest.seal === undefined
      ? errands[w.quest.task][0]
      : a.catalog.march!.diet.tales[p.house].choices[w.quest.seal].name) +
      ' · ' +
      escape(landName(a.town, p)),
    band(wait, time(w.left)) +
      meter(1 - w.left / w.duration) +
      (w.guard
        ? stats(
            stat('shield', w.quest.task === 'watch' ? 'Hält Wache' : 'Geleit', 'Trupp ' + w.guard),
            help('Ein anderer Marschbefehl löst den Trupp ab.')
          )
        : '') +
      row(
        btn('locate-wagon:' + w.quest.id, w.quest.task === 'watch' ? 'Zum Ort' : 'Mitfahren'),
        w.guard
          ? btn('follow:' + w.guard, 'Zur Wache')
          : action(
              'escort:' + w.quest.id,
              w.quest.task === 'watch' ? 'Wache senden' : 'Geleit geben',
              (w.quest.task === 'watch' ? 'Wache senden' : 'Geleit geben') +
                (u ? '' : stat('shield', 'Kein Trupp bereit', '0/1', true)),
              'choice',
              !u,
              u ? 'Trupp ' + u.id : 'Kein Trupp bereit'
            ),
        btn('serve:recall:' + w.quest.id, 'Abbrechen', false, false, 'Ihr erhaltet die Hälfte des Einsatzes zurück.')
      )
  )
}
function requests(a: App) {
  const r = a.state.realm!,
    m = a.catalog.march!,
    i = a.petitionHouse
  const keep = (q: Petition) => i === null || m.places[q.place].house === i
  const offer = r.petitions.filter(keep),
    active = r.wagons.filter(w => keep(w.quest))
  const filter =
    i === null
      ? ''
      : band('Haus ' + m.nobles.houses[i].name, btn('book:requests', 'Alle Bitten')) +
        (!offer.length && !active.some(w => w.quest.seal === undefined)
          ? row(btn('serve:hear:' + i, 'Boten rufen', true))
          : '') +
        row(btn('family:' + i, 'Zum Haus'), btn('seal:' + i, 'Zum Siegel'))
  return (
    (i === null ? alert(a, true) + pile(a) + office(a, 'court') : '') +
    filter +
    active.map(w => journey(a, w)).join('') +
    (i === null && !r.petitions.length
      ? row(
          btn('dialog:map', 'Dorf erkunden', !r.attack, false, 'Neue Bitten kommen aus Dörfern, Abteien und Häfen.')
        )
      : '') +
    offer.map(q => request(a, q)).join('')
  )
}
function houses(a: App) {
  const r = a.state.realm!,
    m = a.catalog.march!,
    n = m.nobles,
    i = a.family
  const h = r.houses[i],
    p = n.houses[i],
    home = r.visits[p.home]
  const head =
    '<div class="house-tabs">' +
    n.houses
      .map((v, j) =>
        action(
          'family:' + j,
          v.name,
          wax(j, r.houses[j].ally),
          'tab' + (j === i ? ' active' : ''),
          false,
          v.name + (r.houses[j].ally ? ' · Verbündet' : '')
        )
      )
      .join('') +
    '</div>'
  if (!home.visited)
    return (
      head +
      card(
        'Haus ' + p.name,
        help(
          'Seine Boten haben Euch noch nicht empfangen. Schickt eine Wache zu den Höfen, um ihre Bewohner kennenzulernen.'
        ) + row(btn('visit:' + p.home, 'Weg erkunden', true))
      )
    )
  const intro =
    stats(
      stat('heart', 'Vertrauen', h.trust),
      stat('letter', 'Erfüllte Bitten', h.missions),
      stat('bond', 'Bündnis', h.ally ? 'Verbündet' : 'Nachbarn'),
      help('Eine Lieferung an einen Ort dieses Hauses oder die Rettung seiner Höfe stärkt den Bund.')
    ) +
    meter(h.trust / 5) +
    row(btn('visit:' + p.home, 'Zum Dorf'), btn(...errandLink(a, i))) +
    (h.trust < 5 || home.burnt > a.state.tick
      ? paid(
          a,
          'serve:reconcile:' + i,
          h.letter > a.state.tick ? 'Bote · ' + time(h.letter - a.state.tick) : 'Gaben senden',
          n.letter,
          h.letter <= a.state.tick,
          '',
          h.trust < 2 && !h.ally
        )
      : '')
  const ally = card(
    'Bündnis ' +
      help(
        'Zweimal Vertrauen genügt. Die Schützen des Hauses wehren einzelne Räuber ab. Gegen größere Scharen brauchen sie Eure Hilfe.'
      ),
    band('Je 2 min', cost(p.tribute)) +
      (h.ally
        ? row(btn('seal:' + i, r.diet.seals[i] === null ? 'Brief lesen' : 'Siegel ansehen', true))
        : paid(
            a,
            'serve:alliance:' + i,
            'Bund schließen',
            n.oath,
            h.trust >= 2,
            h.trust < 2 ? stat('heart', 'Vertrauen', h.trust + '/2', true) : ''
          ))
  )
  const gate = a.town.buildings[0]!
  const reason = !h.ally
    ? stat('bond', 'Bündnis nötig', 'Bund', true)
    : h.trust < 5
      ? stat('heart', 'Vertrauen', h.trust + '/5', true)
      : !h.missions
        ? stat('letter', 'Bitte erfüllen', '0/1', true)
        : gate.rank < 1
          ? stat('home', 'Festsaal nötig', 'Palas', true)
          : r.next_feast > a.state.tick
            ? stat('time', 'Ruhe am Hof', time(r.next_feast - a.state.tick), true)
            : ''
  const gifts: Gift[] = ['fields', 'forge', 'trade']
  const gift = h.gift ?? a.gift
  const options = h.gift
    ? ''
    : '<div class="row">' +
      gifts
        .map((g, k) =>
          action(
            'gift:' + g,
            ['Felder', 'Schmiede', 'Handel'][k],
            ['Felder', 'Schmiede', 'Handel'][k],
            'choice' + (gift === g ? ' lit' : ''),
            false,
            ''
          )
        )
        .join('') +
      '</div>'
  return (
    head +
    card('Haus ' + p.name + ' ' + help(p.tale), intro) +
    ally +
    fold(
      'wedding-' + i,
      h.gift ? 'Ehebund' : 'Hochzeit',
      band(houseMember(a, p.kin), p.spouse) +
        options +
        band('Je 2 min', cost(n.gifts[gifts.indexOf(gift)])) +
        (h.gift ? '' : paid(a, 'serve:marry:' + i, 'Hochzeit', n.wedding, !reason, reason, false)) +
        (gate.rank < 1 ? row(btn('panel:castle', 'Zum Festsaal')) : ''),
      'heart',
      h.gift ? svg('check') : ''
    )
  )
}
function court(a: App) {
  const r = a.state.realm!,
    s = a.state,
    m = a.catalog.march!,
    n = m.nobles
  const c = n.cases[seasonIndex(s, m) % n.cases.length]
  const next = m.year / 4 - (s.tick % (m.year / 4))
  const judgment =
    s.tick < 900
      ? stat('time', 'Erstes Urteil', time(900 - s.tick))
      : card(
          c.title + ' ' + help(c.tale),
          c.options
            .map((o, i) =>
              r.decree !== null && r.decree !== i
                ? ''
                : (r.decree === null
                    ? paid(a, 'serve:charter:' + i, o.name, o.price, true, '', false)
                    : band('Euer Urteil', o.name)) +
                  stats(
                    stat('reset', 'Ertrag bis zum Ende dieser Jahreszeit', '2 min'),
                    cost(o.income),
                    stat('spark', 'Ansehen einmalig', '+' + o.glory)
                  )
            )
            .join('')
        )
  const feast = r.feast?.house
  const troops = a.units.filter(u => u.hp && !engine(u.kind) && dist(u.at, homes[0]) < 14).length
  const blocked = !a.town.buildings[0]!.rank
    ? stat('home', 'Festsaal nötig', 'Palas', true)
    : s.tick < r.next_feast
      ? stat('time', 'Ruhe am Hof', time(r.next_feast - s.tick), true)
      : troops < 2
        ? stat('shield', 'Trupps an der Stammburg', troops + '/2', true)
        : ''
  const festival = r.feast
    ? card(
        feast == null ? 'Das Turnier' : 'Die Hochzeit',
        note(
          feast == null
            ? 'Die Wache streitet um den Preis.'
            : houseMember(a, n.houses[feast].kin) + ' und ' + n.houses[feast].spouse + ' feiern mit Euch im Burghof.'
        ) +
          meter(1 - (r.feast.until - s.tick) / n.duration) +
          row(btn('celebrate', 'Zum Fest', true))
      )
    : card(
        'Turnier ' + help('Zwei Trupps an der Stammburg genügen. Mehr Teilnehmer bringen ein höheres Preisgeld.'),
        stats(
          stat('shield', 'Trupps am Hof', troops),
          stat('time', 'Dauer', time(n.duration)),
          stat('spark', 'Ansehen', '+4')
        ) + paid(a, 'serve:tourney:0', 'Ausrufen', n.tourney, !blocked, blocked)
      )
  return band(season(s, m), stat('time', 'Wechsel', time(next)) + help(harvest(s, m))) + judgment + festival
}
const charity = [
  [
    'Armenbrot',
    'Das bedürftigste besuchte Dorf erhält Speise. Plünderungsschäden werden behoben. Ihr gewinnt zwei Vertrauen und drei Ansehen.',
  ],
  ['Siechenhaus', 'Die Schwestern pflegen Eure Verwundeten. Sie erholen sich doppelt so schnell, auch im Lazarett.'],
  ['Schreibstube', 'Die Schreiber verfassen Geleitbriefe. Jede erfüllte Bitte bringt zwei Taler mehr.'],
]
function parish(a: App) {
  const s = a.state,
    r = s.realm!,
    f = r.parish,
    m = a.catalog.march!,
    prices = m.parish
  const site = a.town.buildings.findIndex(b => b?.kind === 'church' && built(b) && b.travel > 0)
  const pending = a.town.buildings.findIndex(b => b?.kind === 'church')
  const parishPrice = a.catalog.plans.find(p => p.kind === 'church')!.price
  const stop = m.places.map((p, i) => ({ p, i })).filter(({ p }) => p.kind === 'abbey' || p.kind === 'shrine')
  const known = stop.filter(({ i }) => r.visits[i].known)
  const abbey = stop.find(({ p, i }) => p.kind === 'abbey' && f.badges[i])
  const village = m.places.some((p, i) => p.kind === 'hamlet' && r.visits[i].visited)
  const w = f.people
  const visited = f.badges.filter(Boolean).length
  const year = 1 + Math.floor(s.tick / m.year)
  const road = w
    ? card(
        'Pilger nach ' + escape(m.places[w.place].name),
        band(
          w.wait === 'danger' ? 'Räuber am Weg' : w.wait === 'road' ? 'Der Weg ist versperrt' : 'Auf dem Pilgerweg',
          time(w.left)
        ) +
          meter(1 - w.left / w.duration) +
          (w.wait === 'danger'
            ? note('Ruft die Wache. Die Pilger ziehen weiter, sobald die Straße sicher ist.')
            : w.wait === 'road'
              ? note('Schafft einen Durchgang oder setzt ein Tor in Eure Mauer.')
              : note('Die Pilger kehren mit einem Pilgerzeichen und der Fürsprache des Hauses heim.')) +
          row(
            btn('follow-pilgrims', 'Mitpilgern', true),
            w.wait === 'danger' ? btn('protect-pilgrims', 'Wache rufen') : '',
            btn('serve:return', 'Umkehren', false, false, 'Der Reiseproviant ist aufgebraucht.')
          )
      )
    : ''
  const first =
    site < 0
      ? card(
          'Eure erste Kirche',
          '<div class="commission">' +
            art('church') +
            note(
              'Gebt der Gemeinde eine Kirche mit freiem Zugang. Der Pfarrer segnet Hochzeiten, die Schwestern versorgen Kranke und Pilger brechen von hier auf.'
            ) +
            '</div>' +
            (pending >= 0
              ? row(
                  btn('site:' + pending, built(a.town.buildings[pending]!) ? 'Zufahrt prüfen' : 'Kirche im Bau', true)
                )
              : paid(a, 'tool:church', 'Dorfkirche bauen', parishPrice))
        )
      : card(
          'Pfarrei · ' + escape(a.homeName),
          stats(
            stat('path', 'Wallfahrten', f.walks),
            stat('spark', 'Pilgerzeichen', visited + '/' + stop.length),
            help('Eine kirchliche Trauung bringt drei Ansehen und ein Vertrauen zusätzlich.')
          ) + row(btn('site:' + site, 'Zur Kirche'), btn('book:houses', 'Trauung planen'))
        )
  const works =
    site < 0
      ? ''
      : f.work !== null
        ? card(
            charity[f.work][0],
            note(charity[f.work][1]) +
              band('Nächstes Werk in', time(f.until - s.tick)) +
              meter(1 - (f.until - s.tick) / prices.duration)
          )
        : card(
            'Stiftung · ' + time(prices.duration),
            charity
              .map(([name, desc], i) => {
                const need = i === 2 && !abbey ? 'Abtei' : i === 0 && !village ? 'Dorf' : ''
                return (
                  '<div class="parish-work">' +
                  action(
                    'serve:found:' + i,
                    name,
                    name +
                      cost(prices.works[i], a.town.stock) +
                      (need ? stat('map', 'Zuerst besuchen', need, true) : ''),
                    'choice',
                    !!need || !can(prices.works[i], a.town.stock),
                    desc
                  ) +
                  '<small>' +
                  ['+2 Vertrauen · +3 Ansehen · Dorfhilfe', 'Heilung ×2', '+2 Taler je Bitte'][i] +
                  '</small></div>'
                )
              })
              .join('')
          )
  const unknown =
    stop.find(({ i, p }) => !r.visits[i].known && p.kind === 'abbey') ?? stop.find(({ i }) => !r.visits[i].known)
  const trips = fold(
    'trips',
    'Pilgerstraße',
    note(
      'Jedes Ziel steht Euch einmal im Jahr offen. Beim ersten Besuch gewinnt Ihr fünf Ansehen, später zwei. Das Haus dankt mit einem Vertrauen.'
    ) +
      known
        .map(
          ({ i, p }) =>
            '<div class="parish-work">' +
            band(escape(p.name), f.badges[i] ? 'Zeichen von ' + (1403 + f.badges[i]) : placeNames[p.kind]) +
            note(
              p.kind === 'abbey'
                ? 'Die Brüder teilen vier Speise und drei Sack Mehl. Sie lehren Eure Schreiber.'
                : 'Am Wegkreuz sammeln die Pilger fünf Taler.'
            ) +
            row(btn('visit:' + i, 'Ort zeigen'), f.badges[i] === year ? '<small>Wieder im Frühjahr</small>' : '') +
            (site >= 0 && !w && f.badges[i] !== year
              ? paid(a, 'serve:pilgrimage:' + i, 'Aufbrechen', prices.price, true, '', false)
              : '') +
            '</div>'
        )
        .join('') +
      (unknown
        ? row(btn('visit:' + unknown.i, unknown.p.kind === 'abbey' ? 'Eine Abtei suchen' : 'Ein Wegkreuz suchen'))
        : '')
  )
  return road + first + works + trips
}

function annals(a: App) {
  const r = a.state.realm!,
    m = a.catalog.march!
  const entries = [...r.annals].reverse()
  const records = (events: typeof entries) =>
    '<div class="records">' +
    events
      .map(
        e =>
          '<p><small>' +
          today(e.tick, yearOf(a)).text.replace(/ \d+$/, '') +
          '</small><span>' +
          escape(e.text) +
          '</span>' +
          (e.place !== null ? action('visit:' + e.place, 'Ort zeigen', svg('map'), 'annal-link') : '') +
          '</p>'
      )
      .join('') +
    '</div>'
  return (
    stats(
      stat('map', 'Besuchte Orte', r.visits.filter(v => v.visited).length + '/' + m.places.length),
      stat('home', 'Burgen', seats(a.state).length),
      stat('letter', 'Erfüllte Bitten', r.quests),
      stat('shield', 'Abgewehrte Überfälle', r.rescued)
    ) +
    records(entries.slice(0, 2)) +
    (entries.length > 2 ? fold('history', 'Ältere Einträge', records(entries.slice(2))) : '')
  )
}
export function book(a: App) {
  const page = a.leaf
  return (
    (page === 'requests' ? '' : alert(a)) +
    (page === 'houses' ? strip(a) : '') +
    (page === 'seals' ? seals(a, journey) : { guide, requests, houses, court, parish, annals, estate }[page](a))
  )
}

export function placePage(a: App) {
  const i = a.placeIndex,
    r = a.state.realm!,
    m = a.catalog.march!,
    p = m.places[i],
    v = r.visits[i]
  if (!p || !v) return title('Hirschmark')
  const close = within(a, i),
    house = m.nobles.houses[p.house]
  const unknown = !v.known
  const here = a.party.filter(id => a.units.some(u => u.id === id && u.hp))
  const canVisit = here.length > 0 || !!readyCompany(a, p.door)
  const escort = action(
    'send:' + i,
    'Wache entsenden',
    (here.length ? 'Schar' : 'Wache') +
      ' entsenden' +
      (canVisit ? '' : stat('shield', 'Kein Trupp bereit', '0/1', true)),
    'choice primary',
    !canVisit,
    'Zur Erkundung einen kampfbereiten Trupp entsenden'
  )
  const movements = row(escort, btn('dialog:map', 'Landkarte'))
  if (unknown)
    return (
      title('Unbekannter Ort') +
      stats(stat('map', 'Unbekannter Ort', 'Erkundung'), stat('shield', 'Benötigte Trupps', 1)) +
      movements
    )
  const isRuin = p.kind === 'ruin'
  const hostile = a.state.squads.filter(u => u.side === 1 && u.hp && dist(u.at, p.at) < 10)
  const press = r.attack?.place === i
  const condition = press
    ? 'Bedrängt'
    : v.burnt > a.state.tick
      ? 'Geplündert'
      : v.claimed
        ? 'Unter Eurem Schutz'
        : v.visited
          ? 'Besucht'
          : 'Entdeckt'
  const label = p.kind === 'camp' && v.claimed ? 'Grenzwache' : isRuin && v.claimed ? 'Burg' : placeNames[p.kind]
  const desc = title(escape(landName(a.town, p))) + band(label, condition + help(p.tale + ' ' + effects[p.kind]))
  const due = p.yield.slice()
  const fields = p.kind === 'hamlet' ? m.crofts.filter(f => f.place === i) : []
  if (fields.length) due[2] = crop(a.state, m)
  if (p.kind === 'port' && r.diet.seals[4] === 1) due[6] += 3
  const reward =
    (p.kind === 'camp' ? band('Schützt die Orte von', escape(house.name)) : '') +
    (fields.length ? band('Auf der Flur', [...new Set(fields.map(f => plants[f.crop]))].join(' · ')) : '') +
    (isRuin ? '' : band('Alle zwei Minuten', cost(due)))
  if (isRuin && v.claimed)
    return (
      desc +
      row(
        btn('site:' + a.town.buildings.findIndex(b => b && dist(b.at, p.at) < 0.1), 'Burg zeigen', true),
        btn('dialog:map', 'Landkarte')
      )
    )
  const war =
    hostile.length > 0
      ? card(
          'Räuber vor Ort',
          stats(
            stat('sword', 'Feindliche Trupps', hostile.length),
            help('Schützen und Wachtürme helfen aus der Ferne.')
          ) +
            row(
              btn('repel:' + hostile[0].id, 'Angreifen', close && !press, !canVisit),
              btn('panel:army', 'Zur Wache')
            )
        )
      : ''
  const deed =
    v.claimed || press
      ? ''
      : close
        ? paid(a, 'serve:claim:' + i, deeds[p.kind], p.price, !hostile.length && !press && v.visited)
        : stats(stat('shield', 'Trupp vor Ort nötig', '0/1', true), cost(p.price, a.town.stock))
  return (
    desc +
    (press ? alert(a, true) : '') +
    war +
    (p.kind === 'abbey' || p.kind === 'shrine' ? row(btn('book:parish', 'Pilger empfangen')) : '') +
    reward +
    deed +
    (v.burnt > a.state.tick ? stat('time', 'Ruht ohne Vorräte', time(v.burnt - a.state.tick), true) : '') +
    (close || press ? row(btn('dialog:map', 'Zur Landkarte'), btn('panel:army', 'Zur Wache')) : movements) +
    row(btn('family:' + p.house, 'Haus ' + house.name), btn('book:requests', 'Bitten'))
  )
}

export function castlePage(a: App) {
  const t = a.town,
    m = a.catalog.march!,
    r = a.state.realm!
  const i = a.selected?.type === 'building' && t.buildings[a.selected.index]?.kind === 'castle' ? a.selected.index : 0
  const b = t.buildings[i]!,
    j = b.rank
  const owned = t.buildings.flatMap((f, k) => (f && f.kind === 'castle' ? [{ f, k }] : []))
  const switcher =
    owned.length < 2
      ? ''
      : '<div class="house-tabs">' +
        owned
          .map(({ f, k }) =>
            action('site:' + k, f.name!, escape(f.name), 'tab' + (i === k ? ' active' : ''), false, '')
          )
          .join('') +
        '</div>'
  const heading =
    '<div class="castle-title">' +
    art('castle') +
    '<span>' +
    escape(stronghold(a.state, a.side, i)) +
    ' · ' +
    rankName[j] +
    '</span>' +
    iconBtn('rename:' + i, 'Name ändern', 'quill') +
    '</div>'
  if (!built(b))
    return (
      switcher + card(heading, band('Wohnturm', time(buildingTime(a.state, b, 250))) + meter(1 - b.left / b.duration))
    )
  const radius = stat('aim', 'Bauland in Schritt', m.reach[j] + (j < 2 ? ' → ' + m.reach[j + 1] : ''))
  if (j === 2) return switcher + card(heading, stats(radius, stat('check', 'Voll ausgebaut', 'Vollendet')))
  if (b.masons) return switcher + card(heading, greatWork(a, i))
  const price = material(a, m.upgrade[j])
  const need =
    r.renown < m.prestige[j]
      ? stat('spark', 'Ansehen', r.renown + '/' + m.prestige[j], true)
      : j === 1 && !r.houses.some(h => h.ally)
        ? stat('bond', 'Bündnis nötig', 'Bündnis', true)
        : ''
  const master = greatIssue(a, 'raise')
  const hire = master === 'Baumeister nötig' && !need
  const label = rankName[j + 1] + ' bauen'
  const info =
    'Mehr Bauland, zwei Wohnplätze mehr und stärkere Schützen. Wachen erholen sich vor dem Tor.' +
    (j === 0 && i === 0 ? ' Im Palas könnt Ihr Feste feiern.' : '')
  const benefit = stats(
    radius,
    stat('bed', 'Wohnplätze', '+2'),
    stat('time', 'Bauzeit', time(masonry(a.state, castleLabour(a, m.work[j])))),
    help(info)
  )
  const why = need || (master && !hire ? stat('hammer', master, 'Belegt', true) : '')
  return (
    switcher +
    card(
      heading,
      benefit +
        '<div class="payment">' +
        cost(price, t.stock) +
        (hire
          ? btn('dialog:masters', 'Baumeister ernennen', true)
          : action(
              'serve:raise:' + i,
              label,
              label + why,
              'choice primary',
              !!why || !can(price, t.stock),
              label + ' · ' + describe(price) + ' · ' + info
            )) +
        '</div>'
    )
  )
}

/** Places beside the nearest wood, rock, ore or meadow. No two lands keep
 * them on the same side of the castle. */
function outcrops(a: App, kind: Kind): Point[] {
  const [zone, step] =
    { woodcutter: [1, 2], quarry: [2, 4], mine: [3, 4], farm: [5, 1] }[
      kind as 'woodcutter' | 'quarry' | 'mine' | 'farm'
    ] ?? []
  if (!zone) return []
  const g = a.catalog.ground,
    found: [number, Point][] = []
  for (let z = homes[0][1] - 24; z <= homes[0][1] + 24; z++)
    for (let x = homes[0][0] - 24; x <= homes[0][0] + 24; x++) {
      const far = dist([x, z], homes[0])
      if (far > 24 || far < 7 || a.world.landscape.zone(x, z) !== zone) continue
      const k = 1 - step / far
      found.push([far, snap([homes[0][0] + (x - homes[0][0]) * k, homes[0][1] + (z - homes[0][1]) * k])])
    }
  found.sort((a, b) => a[0] - b[0])
  return found.filter(([, p], i) => i % 3 === 0 && onGrid(p, g)).map(f => f[1])
}

/** Every second step around an ore body, the side towards the castle first. */
function around(a: App, at: Point): Point[] {
  const spots: Point[] = []
  for (let z = -8; z <= 8; z += 2)
    for (let x = -8; x <= 8; x += 2) {
      const p = snap([at[0] + x, at[1] + z])
      if (Math.hypot(x, z) <= 9 && a.world.landscape.zone(...p) !== 3) spots.push(p)
    }
  const far = (p: Point) => dist(p, homes[0]) + dist(p, at)
  return spots.filter(p => onGrid(p, a.catalog.ground)).sort((p, q) => far(p) - far(q))
}

export async function suggest(a: App) {
  const current = nextNeed(a)
  if (!current) return
  if (current.index !== -1) {
    await a.act('site:' + current.index)
    return
  }
  const { kind, step, reason } = current
  if (kind === 'church' && a.state.realm?.works.master === null) {
    await a.act('dialog:masters')
    return
  }
  if (reason) {
    a.hud.notify(reason, true)
    return
  }
  const key = a.state.tick,
    sim = a.catalog
  a.clear()
  a.tool = kind
  const origin = step[2],
    choices: Point[] = [origin]
  for (const d of [1.5, 3, 5, 7, 9, 13]) {
    for (let j = 0; j < 12; j++) {
      const angle = (Math.PI * j) / 6
      choices.push([
        Math.round(2 * (origin[0] + d * Math.sin(angle))) / 2,
        Math.round(2 * (origin[1] + d * Math.cos(angle))) / 2,
      ])
    }
  }
  // The commission wants iron. Copper and silver can wait, the smith cannot.
  const iron = kind === 'mine' ? (a.catalog.ground.veins ?? []).filter(v => v.metal === 0) : []
  iron.sort((x, y) => dist(x.at, homes[0]) - dist(y.at, homes[0]))
  const beside = iron.flatMap(v => around(a, v.at))
  if (beside.length) choices.unshift(...beside)
  const near = outcrops(a, kind),
    wants = near.length > 0
  choices.push(...near)
  let fallback: Point | undefined
  for (const at of choices) {
    if (!domains(a.state, a.catalog.march!, at, 2)) continue
    try {
      const p = await estimate(a.state, 0, { type: 'build', kind, at })
      if (!p.building || p.blocked.length) continue
      if (iron.length && p.building.vein !== 0) {
        // Another metal would leave the commission open and the goods spent.
        continue
      }
      if (wants && !p.building.rich) {
        fallback ??= at
        continue
      }
      fallback = at
      break
    } catch {
      /* Try the next clearing. */
    }
  }
  if (a.catalog !== sim || a.tool !== kind || a.state.tick < key) return
  if (fallback) {
    a.mark = a.pointer = fallback
    a.world.goal.tilt = 0.83
    a.world.lookAt(fallback, 32)
    a.hud.notify('Der Vogt schlägt diesen Platz vor.')
  } else if (iron.length) {
    a.world.lookAt(iron[0].at, 32)
    a.hud.notify('Hier liegt die nächste Eisenader. Schafft Platz oder baut eine Burg in der Nähe.', true)
  } else a.hud.notify('Sucht einen freien Platz im Umkreis Eurer Burgen.', true)
}

export function lookupCompany(a: App, at: Point) {
  const picked = a.party.filter(id => a.units.some(u => u.id === id && u.hp))
  if (!picked.length) {
    const u = readyCompany(a, at)
    if (u) picked.push(u.id)
  }
  return picked
}
export function law(act: string, n: number, gift: Gift, option: number): Deed | undefined {
  switch (act) {
    case 'seal':
      return { act, house: n, option }
    case 'hear':
    case 'alliance':
    case 'reconcile':
      return { act, house: n }
    case 'pilgrimage':
    case 'claim':
      return { act, place: n }
    case 'settle':
      return { act, site: n, option }
    case 'raise':
      return { act, site: n }
    case 'marry':
      return { act, house: n, gift }
    case 'grant':
    case 'fare':
    case 'pledge':
    case 'found':
    case 'charter':
      return { act, option: n }
    case 'accept':
    case 'recall':
    case 'decline':
      return { act, id: n }
    case 'return':
    case 'tourney':
      return { act }
  }
}
export function firstCastle(a: App) {
  return a.selected?.type === 'building' && a.town.buildings[a.selected.index]?.kind === 'castle'
    ? a.selected.index
    : 0
}
