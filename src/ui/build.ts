import type { App } from '../app'
import { built, time, type Fort, type Goods, type Kind } from '../state'
import { crop } from '../realm'
import { action, art, cost, describe, escape, goods, iconBtn, svg } from './icons'
import { fortType, lineTool } from './field'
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
const lines: Record<Fort | 'road', string> = {
  road: 'Auf Pflaster sparen die Träger ein Drittel der Zeit.',
  timber: 'Rasch gezogen von Pfosten zu Pfosten.',
  stone: 'Hält deutlich mehr aus als Holz.',
  gate: 'Eure Leute kommen auch bei geschlossenem Tor hindurch.',
}

function purpose(a: App, k: Kind) {
  const p = a.catalog.plans.find(p => p.kind === k)!
  if (k === 'house') return 'Vier Wohnplätze.'
  if (k === 'gable') return 'Sechs Wohnplätze, Wand an Wand.'
  if (k === 'fisher') return 'Zwei Speise je Fuhre, ganz ohne Korn. Braucht ein Ufer.'
  if (k === 'mine') return 'Braucht eine Erzader in der Nähe.'
  if (p.output == null) return descriptions[k]
  const output = batch(a, p) + ' ' + goods[p.output]
  return p.input == null ? output + ' je Fuhre.' : 'Aus ' + goods[p.input] + ' werden ' + output + '.'
}

export function band(a: App) {
  const guide = a.catalog.march?.guide ?? []
  const place = (k: Kind) => (guide.includes(k) ? guide.indexOf(k) : 20)
  const plans = a.catalog.plans.filter(p => knows(a, p.kind)).sort((l, r) => place(l.kind) - place(r.kind))
  // A handful of plans needs no drawers.
  const flat = plans.length <= 6
  const next = a.state.realm ? guide[a.state.realm.chapter] : undefined
  const home = (k: Kind) => places[k] ?? 0
  const shelf = a.shelf ?? (next ? home(next) : 0)
  const items = plans
    .filter(p => flat || home(p.kind) === shelf)
    .map(p => {
      const only = p.kind === 'smithy' || p.kind === 'stable'
      const at = only ? a.town.buildings.findIndex(b => b?.kind === p.kind) : -1
      return action(
        at >= 0 ? 'site:' + at : 'tool:' + p.kind,
        p.name,
        art(p.kind) + '<b>' + p.name + '</b>' + (at >= 0 ? '<small>Zum Bau</small>' : cost(p.price, a.town.stock)),
        'ware' + (p.kind === next && at < 0 && !a.town.buildings.some(b => b?.kind === next) ? ' wanted' : ''),
        false,
        purpose(a, p.kind)
      )
    })
  if (!flat && shelf === 3)
    items.unshift(
      ...(['road', 'timber', 'gate', 'stone'] as const).map(k =>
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
  if (!flat && shelf === 3 && a.state.realm)
    items.unshift(
      action(
        'tool:ring',
        'Stadtmauer',
        art('stone') + '<b>Stadtmauer</b><small>Rings um die Siedlung</small>',
        'ware',
        false,
        'Der Baumeister schlägt einen Ring mit Toren vor. Oder Ihr zieht ihn selbst.'
      )
    )
  const free = a.town.homes - a.town.residents
  return (
    '<header class="shelf-top">' +
    (flat
      ? '<h2>Bauen</h2>'
      : '<nav class="tabs">' +
        shelves
          .map((name, i) => action('shelf:' + i, name, name, 'tab' + (i === shelf ? ' active' : ''), false, ''))
          .join('') +
        '</nav>') +
    '<span class="free">' +
    (free > 0 ? free + (free === 1 ? ' Schlafplatz frei' : ' Schlafplätze frei') : 'Kein Schlafplatz frei') +
    '</span>' +
    (shelf === 3 && !flat ? action('panel:paths', 'Alle Wege', 'Alle Wege', 'quiet', false, '') : '') +
    iconBtn('close', 'Schließen', 'close', 'tiny') +
    '</header><div class="shelf">' +
    items.join('') +
    '</div>'
  )
}

export function paths(a: App) {
  const t = a.town
  return (
    '<header class="panel-top"><h2>Wege</h2>' +
    iconBtn('close', 'Schließen', 'close', 'tiny') +
    '</header><p class="hint">Auf Pflaster sparen die Träger ein Drittel der Zeit. Gemeinsame Wege bezahlt Ihr nur einmal.</p>' +
    '<div class="row">' +
    action('tool:road', 'Weg ziehen', 'Weg ziehen', 'choice primary', false, '1 Stein je 3 Schritt') +
    '</div><div class="route-list">' +
    t.buildings
      .map((b, i) => {
        if (!b || !built(b) || ['market', 'castle', 'house', 'gable'].includes(b.kind)) return ''
        const name = buildingName(a, b.kind)
        return (
          action('site:' + i, name, art(b.kind) + '<span>' + name + '</span>', 'route', false, '') +
          '<small>' +
          (b.travel ? time(b.travel) : 'Versperrt') +
          '</small>' +
          action('pave:' + i, name + ' pflastern', 'Pflastern', 'choice', !b.travel, '')
        )
      })
      .join('') +
    '</div>'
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
    name = p.name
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
      ? escape(a.planIssue.length <= 36 ? a.planIssue : 'Dieser Platz taugt nicht')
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
    (lineTool(t) ? '' : iconBtn('turn', 'Bauplan drehen · R', 'reset', 'turn-site')) +
    (a.mark
      ? action(
          'build-here',
          'Hier bauen',
          svg('check') + 'Bauen',
          'choice primary confirm-site',
          !!a.planIssue,
          a.planIssue
        )
      : cost(price, a.town.stock)) +
    iconBtn('close', 'Abbrechen', 'close')
  )
}
