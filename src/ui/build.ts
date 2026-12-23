import { fold } from './folio'
import type { App } from '../app'
import { built, time, dist, segment, between, type Building, type Fort, type Goods, type Kind } from '../state'
import { crop } from '../realm'
import { action, art, cost, describe, escape, goods, iconBtn, svg, beds, help, stat } from './icons'
import { fortType, lineTool, metals } from './field'
import { knows } from './doors'
import type { Tool } from './settings'
import { batch, buildingName, descriptions, forts, fortText } from './panels'

export const shelves = ['Versorgung', 'Handwerk', 'Wohnen', 'Wehr & Wege'] as const
const places: Partial<Record<Kind, number>> = {
  market: 1,
  smithy: 1,
  stable: 1,
  house: 2,
  gable: 2,
  church: 2,
  tower: 3,
}
/** The march has more trades. Roads go to the town, walls to the watch. */
export const realmShelves = ['Versorgung', 'Handwerk', 'Bergbau', 'Wehr', 'Stadt', 'Keller & Tuch'] as const
/** Kitchen, cellar and wardrobe come after the mines, the numbers stay. */
const realmOrder = [0, 1, 2, 5, 3, 4]
/** Within a drawer each chain stays together, from the field to the tap. */
const chains: Kind[] = ['hops', 'brewery', 'tavern', 'vineyard', 'press', 'sheepfold', 'tannery', 'weaver']
const realmPlaces: Partial<Record<Kind, number>> = {
  mason: 1,
  sawmill: 1,
  smithy: 1,
  armoury: 1,
  powder: 1,
  hops: 5,
  brewery: 5,
  tavern: 5,
  vineyard: 5,
  press: 5,
  sheepfold: 5,
  tannery: 5,
  weaver: 5,
  mine: 2,
  kiln: 2,
  smelter: 2,
  tower: 3,
  drill: 3,
  stable: 3,
  house: 4,
  gable: 4,
  market: 4,
  church: 4,
  minster: 4,
}
const WALLS = 3
const lines: Record<Fort | 'road', string> = {
  road: 'Auf Pflaster sparen die Träger ein Drittel der Zeit.',
  timber: 'Rasch gezogen von Pfosten zu Pfosten.',
  stone: 'Hält deutlich mehr aus als Holz.',
  gate: 'Eure Leute kommen auch bei geschlossenem Tor hindurch.',
}

/** The drawer of a house in the build menu. */
export const shelfOf = (a: App, k: Kind) => (a.state.realm ? realmPlaces : places)[k] ?? 0

function purpose(a: App, k: Kind) {
  const p = a.catalog.plans.find(p => p.kind === k)!
  if (k === 'house') return 'Vier Wohnplätze.'
  if (k === 'gable') return 'Sechs Wohnplätze, Wand an Wand.'
  if (k === 'fisher') return 'Zwei Speise je Fuhre, ganz ohne Korn. Braucht ein Ufer.'
  if (k === 'hunter') return 'Wildbret oder Felle, ganz ohne Acker. Braucht Wald und schützt Herden vor Wölfen.'
  if (k === 'mine')
    return a.state.realm
      ? 'Fördert Eisen-, Kupfer- oder Silbererz, je nachdem, welche Ader daneben liegt.'
      : 'Braucht eine Erzader in der Nähe.'
  if (p.recipes.length || p.output == null) return descriptions[k]
  const output = batch(a, p) + ' ' + goods[p.output]
  return p.input == null ? output + ' je Fuhre.' : 'Aus ' + goods[p.input] + ' werden ' + output + '.'
}
/** Why a church, a minster or the next ring of walls cannot begin yet. */
export function greatIssue(a: App, k: Kind | 'raise') {
  const r = a.state.realm
  if (r && k === 'barn') {
    const most = a.catalog.march?.store.barns ?? 3
    return a.town.buildings.filter(b => b?.kind === 'barn').length >= most
      ? 'Höchstens ' + (['', 'ein', 'zwei', 'drei', 'vier'][most] ?? most) + ' Speicher'
      : ''
  }
  if (!r || (k !== 'church' && k !== 'minster' && k !== 'raise')) return ''
  if (k === 'minster' && r.standing.rank < 2) return 'Erst als Freiherr'
  if (k === 'minster' && !a.town.buildings.some(b => b?.kind === 'church' && built(b))) return 'Erst die Dorfkirche'
  if (r.works.master === null) return 'Baumeister nötig'
  if (a.town.buildings.some(b => b && (b.masons > 0 || ((b.kind === 'church' || b.kind === 'minster') && !built(b)))))
    return 'Der Baumeister ist beschäftigt'
  return ''
}

export function band(a: App) {
  const realm = !!a.state.realm
  const guide = a.catalog.march?.guide ?? []
  const place = (k: Kind) => (guide.includes(k) ? guide.indexOf(k) : chains.includes(k) ? 20 + chains.indexOf(k) : 40)
  const plans = a.catalog.plans.filter(p => knows(a, p.kind)).sort((l, r) => place(l.kind) - place(r.kind))
  // A handful of plans needs no drawers.
  const flat = plans.length <= 6
  const next = a.state.realm ? guide[a.state.realm.chapter] : undefined
  // While the place goes hungry, whoever brings food without a field comes first.
  const hungry = realm && a.town.hunger >= (a.catalog.march?.store.hunger[0] ?? 3)
  const feeds = (k: Kind) => hungry && ['fisher', 'hunter'].includes(k)
  if (hungry) plans.sort((l, r) => Number(feeds(r.kind)) - Number(feeds(l.kind)))
  const names: readonly string[] = realm ? realmShelves : shelves
  const home = (k: Kind) => (realm ? realmPlaces : places)[k] ?? 0
  const walls = realm ? WALLS : 3
  // Only drawers with something in them. Walls and roads are always known.
  const order = realm ? realmOrder : names.map((_, i) => i)
  const open = order.filter(i => i === walls || (realm && i === 4) || plans.some(p => home(p.kind) === i))
  const wanted = a.shelf ?? (next ? home(next) : 0)
  const shelf = open.includes(wanted) ? wanted : open[0]
  const items = plans
    .filter(p => flat || home(p.kind) === shelf)
    .map(p => {
      const only = p.kind === 'smithy' || p.kind === 'stable' || p.kind === 'minster'
      const at = only ? a.town.buildings.findIndex(b => b?.kind === p.kind) : -1
      const issue = at < 0 ? greatIssue(a, p.kind) : ''
      const master = issue === 'Baumeister nötig'
      return action(
        at >= 0 ? 'site:' + at : master ? 'dialog:masters' : 'tool:' + p.kind,
        p.name,
        art(p.kind) +
          '<b>' +
          p.name +
          '</b>' +
          (at >= 0
            ? svg('center')
            : issue
              ? '<small class="wait">' + issue + '</small>'
              : cost(p.price, a.town.stock)),
        'ware' +
          ((p.kind === next && at < 0 && !a.town.buildings.some(b => b?.kind === next)) || feeds(p.kind)
            ? ' wanted'
            : ''),
        !!issue && !master,
        purpose(a, p.kind) + (master ? ' Wählt zuerst einen Baumeister.' : '')
      )
    })
  if (!flat && shelf === walls)
    items.unshift(
      ...((realm ? ['timber', 'gate', 'stone'] : ['road', 'timber', 'gate', 'stone']) as (Fort | 'road')[]).map(k =>
        action(
          'tool:' + k,
          k === 'road' ? 'Pflasterweg' : forts[k],
          art(k) +
            '<b>' +
            (k === 'road' ? 'Weg' : forts[k]) +
            '</b><small>' +
            (k === 'road' ? '1 Stein je 3 Schritt' : fortText[k]) +
            '</small>',
          'ware',
          false,
          lines[k]
        )
      )
    )
  if (realm && shelf === walls)
    items.unshift(
      action(
        'tool:ring',
        'Stadtmauer',
        art('stone') + '<b>Stadtmauer</b><small>Ring mit Toren</small>',
        'ware',
        false,
        'Der Baumeister schlägt einen Ring mit Toren vor. Oder Ihr zieht ihn selbst.'
      )
    )
  if (!flat && realm && shelf === 4)
    items.push(
      action(
        'tool:road',
        'Pflasterweg',
        art('road') + '<b>Weg</b><small>1 Stein je 3 Schritt</small>',
        'ware',
        false,
        lines.road
      )
    )
  const free = a.town.homes - a.town.residents
  const roads = !flat && (realm ? shelf === 4 : shelf === 3)
  return (
    '<header class="shelf-top">' +
    (flat
      ? '<h2>Bauen</h2>'
      : '<nav class="tabs">' +
        open
          .map(i => action('shelf:' + i, names[i], names[i], 'tab' + (i === shelf ? ' active' : ''), false, ''))
          .join('') +
        '</nav>') +
    '<span class="free">' +
    beds(free) +
    '</span>' +
    (roads ? action('panel:paths', 'Alle Wege', 'Alle Wege', 'quiet', false, '') : '') +
    iconBtn('close', 'Schließen', 'close', 'tiny') +
    '</header><div class="shelf">' +
    items.join('') +
    '</div>'
  )
}

// Mirror Town::unpaved_length: common sections are paid only once.
// For the same open sheet, only a new route or fresh paving changes the sum.
export function paving(a: App, b: Building, site: number, compact = false) {
  const town = a.town
  let unpaid = 0
  for (let i = 1; i < b.path.length; i++) {
    const start = b.path[i - 1],
      end = b.path[i]
    const distance = dist(start, end),
      steps = Math.max(1, Math.ceil(distance))
    for (let j = 0; j < steps; j++) {
      const point = between(start, end, (j + 0.5) / steps)
      if (!town.paving.some(road => road.some((to, k) => k > 0 && segment(point, road[k - 1], to) < 0.7)))
        unpaid += distance / steps
    }
  }
  const stones = Math.ceil(unpaid / 3)
  const name = buildingName(a, b.kind)
  const reason = !b.travel
    ? 'Weg versperrt'
    : unpaid <= 0.01
      ? 'Schon gepflastert'
      : town.paving.length >= (a.state.realm ? 320 : 100)
        ? 'Alle Pflasterer sind am Werk'
        : ''
  const value = reason
    ? stat(!b.travel ? 'lock' : unpaid <= 0.01 ? 'check' : 'time', reason)
    : cost([0, stones], town.stock)
  return action(
    'pave:' + site,
    name + ' pflastern',
    (compact ? svg('hammer') : 'Pflastern') + value,
    'choice' + (compact ? '' : ' primary'),
    !!reason || stones > town.stock[1],
    reason || 'Pflastern · ' + stones + ' Stein · spart ein Drittel der Wegzeit'
  )
}

export function paths(a: App) {
  const routes = new Map<Kind, string[]>()
  a.town.buildings.forEach((b, i) => {
    if (!b || !built(b) || ['market', 'castle', 'house', 'gable'].includes(b.kind)) return
    const name = buildingName(a, b.kind)
    const list = routes.get(b.kind) ?? []
    list.push(
      action('site:' + i, name, art(b.kind) + '<span>' + name + ' № ' + i + '</span>', 'route') +
        '<small>' +
        (b.travel ? time(b.travel) : 'Versperrt') +
        '</small>' +
        paving(a, b, i, true)
    )
    routes.set(b.kind, list)
  })
  const groups = a.state.realm ? realmShelves : shelves
  return (
    '<header class="panel-top">' +
    art('road') +
    '<h2>Wege</h2>' +
    help('Auf Pflaster sparen die Träger ein Drittel der Zeit. Gemeinsame Wege bezahlt Ihr nur einmal.') +
    iconBtn('close', 'Schließen', 'close', 'tiny') +
    '</header><div class="row">' +
    action(
      'tool:road',
      'Weg ziehen',
      'Weg ziehen' + cost([0, 1]) + ' / 3 Schritt',
      'choice primary',
      false,
      'Ein Stein je drei Schritt'
    ) +
    '</div>' +
    groups
      .map((group, i) => {
        const list = [...routes].filter(([kind]) => shelfOf(a, kind) === i).flatMap(([, items]) => items)
        return list.length
          ? fold(
              'paths-' + i,
              group,
              '<div class="route-list">' + list.join('') + '</div>',
              'path',
              stat('home', 'Betriebe', list.length)
            )
          : ''
      })
      .join('')
  )
}

/** The chosen plan lies on the same edge as the shelf it came from. */
export function toolInfo(a: App) {
  const t = a.tool
  if (!t) return ''
  if (t === 'ring') return a.girdle.bar()
  let name: string,
    info: string,
    price: Goods = []
  if (lineTool(t)) {
    name = t === 'road' ? 'Pflasterweg' : forts[t as Fort]
    info =
      (a.from ? 'Zweiten Pfosten setzen' : 'Pfosten setzen oder ziehen') +
      ' · ' +
      (t === 'road' ? '1 Stein je 3 Schritt' : fortText[t as Fort])
  } else {
    const p = a.catalog.plans.find(p => p.kind === t)!
    const vein = a.mark ? a.plan?.building?.vein : null
    name = vein != null ? metals[vein] + 'bergwerk' : p.name
    price = p.price
    info = a.touch ? 'Tippt auf freien Grund' : 'Wählt freien Grund · R dreht'
    if (t === 'farm' && a.catalog.march && !crop(a.state, a.catalog.march)) info = 'Im Winter ruht das Feld'
    if (t === 'gable') {
      price = p.price.map(k => k * a.frontage)
      name = a.frontage === 1 ? 'Giebelhaus' : 'Häuserzeile'
      info = a.frontage * 6 + ' Wohnplätze' + (a.touch ? '' : ' · R dreht')
    }
  }
  const options = fortType(t)
    ? '<div class="wall-kinds">' +
      (['timber', 'stone', 'gate'] as Tool[])
        .map(k =>
          action(
            'tool:' + k,
            forts[k as Fort],
            art(k as Fort),
            'kind' + (t === k ? ' lit' : ''),
            false,
            forts[k as Fort] + ' · ' + fortText[k as Fort]
          )
        )
        .join('') +
      '</div>'
    : art(t)
  const count =
    t === 'gable'
      ? '<div class="house-count">' +
        action('houses:-1', 'Ein Haus weniger', svg('minus'), 'icon-button', a.frontage <= 1, '') +
        '<b aria-live="polite">' +
        a.frontage +
        '</b>' +
        action('houses:1', 'Ein Haus mehr', svg('plus'), 'icon-button', a.frontage >= 8, '') +
        '</div>'
      : ''
  if (a.mark)
    info = a.planIssue
      ? escape(a.planIssue)
      : price.length
        ? describe(price)
        : a.plan
          ? describe(a.plan.price)
          : 'Der Verlauf wird geprüft'
  return (
    options +
    '<span class="plan"><b>' +
    name +
    '</b><small' +
    (a.mark && a.planIssue ? ' class="short"' : '') +
    '>' +
    info +
    '</small></span>' +
    count +
    (lineTool(t)
      ? ''
      : iconBtn('lead', a.mark ? 'Anderen Platz zeigen' : 'Besten Platz zeigen', 'aim', 'lead-site') +
        iconBtn('turn', 'Bauplan drehen · R', 'reset', 'turn-site')) +
    (a.mark
      ? action(
          'build-here',
          'Hier bauen',
          svg('check') + 'Bauen',
          'choice primary confirm-site',
          !!a.planIssue,
          a.planIssue
        )
      : '') +
    (a.mark && !a.planIssue ? '' : cost(price, a.town.stock)) +
    iconBtn('close', 'Abbrechen', 'close')
  )
}
