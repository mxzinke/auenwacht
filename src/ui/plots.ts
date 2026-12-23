import type { App } from '../app'
import type { LordKey, Pack, Plot, Realm } from '../realm'
import { dist, engine, time, type Point, type State } from '../state'
import { speak } from '../audio'
import book from '../folk/lines.json'
import { today, yearOf } from './calendar'
import { action, cost, escape, svg, stat } from './icons'
import { feudChip, lordColours } from './feud'
import { portrait } from './works'

/** Mischief without a letter: thieves, torches, barrels at the gate and a
 * builder in a robbers' den. Nothing of it may show before anybody saw it. */

interface Said {
  id: string
  voice: string
  text: string
  when: string[]
}
const lines = book as Said[]
const said = (voice: string, when: string) => lines.filter(l => l.voice === voice && l.when.includes(when))
/** The gate of the home castle, where the wagon waits. */
const gate: Point = [-6.6, -5.4]
const COINS = 6
const fire = '#e2663f',
  thief = '#c9a27a',
  cask = '#b98a4b',
  wolf = '#8d99a6'

const plotOf = (r: Realm | null | undefined) => r?.plots?.current ?? null
const asking = (p: Plot | null): p is Plot =>
  !!p && p.step === 'asking' && (p.kind === 'casks' || p.kind === 'hostage')
const kunzAt = (a: App) =>
  Math.max(
    0,
    a.catalog.march!.feuds.lords.findIndex(l => l.key === 'kunz')
  )
const siteName = (a: App, site: number | null) => {
  const b = site === null ? null : a.town.buildings[site]
  return b ? (a.catalog.plans.find(p => p.kind === b.kind)?.name ?? 'Ein Haus') : 'Die Burg'
}
function captive(a: App) {
  const m = a.state.realm?.works.master
  return m == null ? undefined : a.catalog.march!.works.masters[m]
}

/** Ids of men nobody has noticed yet. The map keeps quiet about them. */
export function unseen(s: State): Set<number> {
  const p = plotOf(s.realm)
  return new Set(p && !p.seen ? p.men : [])
}
/** Where the seen men run, the middle of those still on their feet. */
function menAt(s: State, p: Plot): Point | undefined {
  const men = s.squads.filter(u => u.hp && p.men.includes(u.id))
  if (!men.length) return
  return [men.reduce((n, u) => n + u.at[0], 0) / men.length, men.reduce((n, u) => n + u.at[1], 0) / men.length]
}
/** A company of the house within reach of the gate, as the engine asks. */
export const gateGuarded = (s: State) =>
  s.squads.some(u => u.side === 0 && u.hp > 0 && !engine(u.kind) && !u.entrance && dist(u.at, gate) < 14)

/** A burning roof and how hot it is, for the site panel and the field label. */
export const blazeAt = (s: State, at: Point) =>
  s.realm?.plots?.blazes.find(b => b.at[0] === at[0] && b.at[1] === at[1])

// What somebody other than the steward just said. The bubble needs no recording.
let quote: { who: string; face: string; text: string; until: number } | null = null
function say(who: string, face: string, line: Said | undefined) {
  if (!line) return
  quote = { who, face, text: line.text, until: performance.now() + 3500 + line.text.split(' ').length * 380 }
  void speak(line.id)
}
/** True once, when the bubble has just gone. */
export function plotHush(now: number) {
  if (!quote || now <= quote.until) return false
  quote = null
  return true
}
export function plotWord(a: App) {
  if (!quote || a.net || performance.now() > quote.until) return ''
  return (
    '<div class="counsel speaking plot-word" role="status"><img src="' +
    quote.face +
    '" alt=""><div><b>' +
    escape(quote.who) +
    '</b><p>' +
    escape(quote.text) +
    '</p></div></div>'
  )
}

function caskLine(p: Plot) {
  // The sneeze deserves its own excuse.
  const all = said('merchant', 'casks')
  const sneeze = all.find(l => /niest/.test(l.text))
  const rest = all.filter(l => l !== sneeze)
  return p.clue === 0 && sneeze ? sneeze : rest[p.id % Math.max(1, rest.length)]
}

interface Stand {
  id: number
  kind: Plot['kind'] | ''
  ransom: number
  foiled: number
}
// A paused chapter must not retain the previous landscape and renderer.
let scene: number | undefined
let last: Stand | undefined
let paid = 0

/** Opens a waiting question once per plot, like a letter on the table,
 * and lets the robbers and the builder speak up when something changes. */
export function watchPlots(a: App) {
  const r = a.state.realm
  if (!r?.plots || a.net || a.intro) return
  const p = r.plots.current
  const now: Stand = { id: p?.id ?? 0, kind: p?.kind ?? '', ransom: p?.ransom ?? 0, foiled: r.plots.foiled }
  const old = scene === a.world.scene.id ? last : undefined
  scene = a.world.scene.id
  last = now
  const kunz = a.catalog.march!.feuds.lords[kunzAt(a)]
  const robber = './portraits/kunz_droht.webp'
  if (old?.kind === 'hostage') {
    const master = captive(a)
    if (p?.id === old.id && now.ransom < old.ransom) say(kunz.name, robber, said('kunz', 'hostage_low')[0])
    else if (p?.id !== old.id) {
      if ((paid === old.id || now.foiled > old.foiled) && master)
        say(master.name, portrait(master.key), said(master.key, 'freed')[0])
      else say(kunz.name, robber, said('kunz', 'hostage_done')[0])
    }
  }
  if (a.modal === 'plot' && !asking(p)) return a.dismiss()
  if (!asking(p) || a.desk.plot === p.id) return
  if (a.modal && a.modal !== 'plot') return
  a.desk.plot = p.id
  a.modal = 'plot'
  const line = p.kind === 'casks' ? caskLine(p) : said('kunz', 'hostage')[0]
  if (line) void speak(line.id)
}

/** Remembered for the builder's word of thanks. -1 takes it back. */
export function answered(a: App, choice: number) {
  const p = plotOf(a.state.realm)
  paid = p?.kind === 'hostage' && choice === 0 ? p.id : 0
}

/** What the steward remarks on. Compared with the last look, like the rest of his news. */
export interface PlotStand {
  id: number
  kind: string
  seen: boolean
  blazes: number
  convoy: boolean
  foiled: number
  loot: number
}
export function plotStand(r: Realm): PlotStand {
  const p = r.plots?.current
  return {
    id: p?.id ?? 0,
    kind: p?.kind ?? '',
    seen: !!p?.seen && p.step !== 'asking',
    blazes: r.plots?.blazes.length ?? 0,
    convoy: !!r.plots?.convoy,
    foiled: r.plots?.foiled ?? 0,
    loot: p ? p.sack.reduce((n, v) => n + v, 0) : 0,
  }
}
export function plotNews(a: App, now: PlotStand, old: PlotStand | undefined): string[] {
  const r = a.state.realm!,
    p = r.plots?.current,
    on: string[] = []
  if (!r.plots) return on
  // A question that could not lay itself on the table, say behind another letter.
  if (asking(p ?? null) && a.desk.plot !== p!.id && a.modal && a.modal !== 'plot')
    on.push(p!.kind === 'casks' ? 'plot_casks' : 'plot_hostage')
  if (!old) return on
  if (now.seen && (!old.seen || old.id !== now.id) && p) {
    if (p.kind === 'thieves') on.push('plot_thieves')
    if (p.kind === 'torches') on.push('plot_torches')
  }
  if (now.blazes > old.blazes) on.push('plot_fire')
  if (now.convoy && !old.convoy) on.push('convoy')
  if (old.convoy && !now.convoy && now.foiled > old.foiled) on.push('convoy_won')
  else if (old.id && old.id !== now.id) {
    if (now.foiled > old.foiled)
      // An empty barrel or a doused torch brings nothing back.
      on.push('plot_foiled' + (old.kind === 'torches' || old.kind === 'casks' ? '_' + old.kind : ''))
    else if (old.loot > 0) on.push('plot_escaped')
  }
  return on
}

/** The answers of the lord, in the letter. */
function answer(
  act: string,
  title: string,
  icon: 'shield' | 'eye' | 'back' | 'chest' | 'sword',
  info: string,
  off = '',
  reason = ''
) {
  return action(act, title, '<b>' + svg(icon) + ' ' + title + '</b>' + reason, 'answer', !!off, off || info)
}
const later = (label = 'Später', act = 'dismiss') =>
  action(act, label, label, 'quiet', false, '').replace('<button ', '<button data-focus ')

function letter(colour: string, image: string, alt: string, body: string, seal = '') {
  return (
    '<article class="feud-letter plot-letter" style="--lord:' +
    colour +
    '"><figure class="feud-face"><img src="' +
    image +
    '" alt="' +
    escape(alt) +
    '"></figure><div class="feud-text">' +
    body +
    '</div>' +
    (seal ? '<i class="feud-seal" data-initial="' + seal + '" aria-hidden="true"></i>' : '') +
    '</article>'
  )
}

function casks(a: App, p: Plot) {
  const s = a.state,
    m = a.catalog.march!
  const line = caskLine(p)
  const look = gateGuarded(s) ? '' : 'Kein Trupp steht am Tor.'
  return letter(
    cask,
    './portraits/fass.webp',
    'Der Fasshändler',
    '<small class="from">Am Tor · ' +
      today(p.begun, yearOf(a)).text +
      '</small><h2>Ein Fasshändler</h2>' +
      (line ? '<blockquote>„' + escape(line.text) + '“</blockquote>' : '') +
      '<dl class="feud-facts"><dt>Ladung</dt><dd>12 Fässer</dd><dt>Torwache</dt><dd>' +
      escape(m.plots.clues[p.clue] ?? '') +
      '</dd><dt>Geduld</dt><dd>' +
      time(Math.max(0, p.until - s.tick)) +
      '</dd></dl><div class="answers">' +
      answer('parley:0', 'Hereinlassen', 'shield', 'Ware für die Burg, wenn alles mit rechten Dingen zugeht.') +
      answer(
        'parley:1',
        'Fässer prüfen',
        'eye',
        'Ein Trupp am Tor klopft jedes Fass ab.',
        look,
        look ? stat('shield', look, '0/1', true) : ''
      ) +
      answer('parley:2', 'Weiterschicken', 'back', 'Kein Gewinn, kein Ärger.') +
      '</div><footer>' +
      later() +
      '</footer>'
  )
}

function hostage(a: App, p: Plot) {
  const s = a.state,
    m = a.catalog.march!
  const lord = m.feuds.lords[kunzAt(a)]
  const master = captive(a)
  const name = master?.name ?? 'Euer Baumeister'
  const line = said('kunz', 'hostage')[0]
  const den = p.place === null ? 'im Wald' : 'im Lager ' + m.places[p.place].name
  const price = Math.max(0, p.ransom)
  const purse = Array.from({ length: s.towns[0].stock.length }, (_, i) => (i === COINS ? price : 0))
  const short = price > s.towns[0].stock[COINS] ? 'Es fehlen ' + (price - s.towns[0].stock[COINS]) + ' Taler.' : ''
  const next = m.plots.nerves - ((s.tick - p.begun) % m.plots.nerves)
  return letter(
    lordColours[lord.key as LordKey],
    './portraits/kunz_droht.webp',
    lord.name,
    '<small class="from">Ein Zettel am Tor · ' +
      today(p.begun, yearOf(a)).text +
      '</small><h2>' +
      escape(lord.name) +
      '</h2>' +
      (line ? '<blockquote>„' + escape(line.text) + '“</blockquote>' : '') +
      '<dl class="feud-facts"><dt>Gefangen</dt><dd>' +
      escape(name) +
      ' <small>' +
      escape(den) +
      '</small></dd><dt>Lösegeld</dt><dd>' +
      (price ? cost(purse, s.towns[0].stock) : 'Nichts mehr') +
      ' <small>' +
      (p.ransom > 0 ? '−4 Taler in ' + time(next) : 'Wartet Ihr, legen sie ' + m.plots.bounty + ' Taler drauf.') +
      '</small></dd></dl><div class="answers">' +
      answer(
        'parley:0',
        price ? 'Zahlen' : 'Abholen',
        'chest',
        name + ' kommt sofort heim.',
        short,
        short ? stat('chest', short, s.towns[0].stock[COINS] + '/' + price, true) : ''
      ) +
      answer(
        'plot-free',
        'Befreien',
        'sword',
        'Schlagt die Wachen im Lager, dann geht ' + name + ' umsonst nach Hause.'
      ) +
      '</div><footer>' +
      later('Abwarten', 'plot-wait') +
      '</footer>',
    'K'
  )
}

/** The barrel merchant or the ransom note, whichever waits. */
export function plotLetter(a: App) {
  const p = plotOf(a.state.realm)
  if (!asking(p))
    return letter(
      cask,
      './portraits/fass.webp',
      '',
      '<h2>Niemand wartet mehr</h2><footer>' +
        action('dismiss', 'Schließen', 'Schließen', 'choice primary', false, '') +
        '</footer>'
    )
  return p.kind === 'casks' ? casks(a, p) : hostage(a, p)
}

/** The answer to "Abwarten": a hint, no deed. */
export function waitWord(a: App) {
  const name = captive(a)?.name ?? 'Euer Baumeister'
  return name + ' wartet auch. Und bemängelt derweil die Hütte. Sie ist schief.'
}

/** Where the camera goes for a chip or a marker. */
export function plotSpot(a: App, what: string, n: number): Point | undefined {
  const s = a.state,
    plots = s.realm?.plots
  if (what === 'breach') return s.realm?.feuds.letter?.toll?.breach?.[1]
  if (what === 'wolves') return s.realm?.wild?.pack?.at
  if (!plots) return
  if (what === 'fire') return plots.blazes.find(b => b.site === n)?.at ?? plots.blazes[0]?.at
  if (what === 'convoy') return plots.convoy?.at
  const p = plots.current
  if (!p || (!p.seen && what === 'men')) return
  if (what === 'men') return menAt(s, p) ?? p.at
  return p.at
}

const icons = {
  sack: '<path d="M9 4h6l-1.500 3q6 3 5.500 9-.5 5-7 5t-7-5q-.5-6 5.500-9Z"/><path d="M9.500 7h5"/>',
  torch: '<path d="m9 21 4-11M11 10h4M13 10q-4-3 0-8 1 3 3 4 1 3-3 4"/>',
  fire: '<path d="M12 22q-7 0-7-7 0-5 5-9 0 4 3 5 0-5 2-8 5 5 5 12 0 7-8 7Z"/><path d="M12 22q-3 0-3-3t3-5q3 2 3 5t-3 3"/>',
  paw: '<path d="M12 12q-5 0-6 5 0 4 3.500 3.500 2.500-1 5 0 3.500.5 3.500-3.500-1-5-6-5Z"/><path d="M5 11q-2-1-1.500-3M9.500 8q-2-2-.5-4M14.500 8q2-2 .5-4M19 11q2-1 1.500-3"/>',
  wagon: '<path d="M3 14h14l2-5H5Zm14 0h3M7 18a2 2 0 1 0 0 .1M15 18a2 2 0 1 0 0 .1M8 9V6h8v3"/>',
}
const sign = (k: keyof typeof icons) =>
  '<svg class="plot-sign" viewBox="0 0 24 24" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">' +
  icons[k] +
  '</svg>'

/** The whole way of a pack, from the woods to the fold. */
function prowl(p: Pack) {
  let way = 0
  for (let i = 1; i < p.road.length; i++) way += dist(p.road[i - 1], p.road[i])
  return way
}

interface Chip {
  urgency: number
  html: string
}
function chip(
  act: string,
  label: string,
  face: string,
  title: string,
  small: string,
  tail: string,
  kind: string,
  colour: string,
  tip: string
) {
  return action(
    act,
    label,
    face + '<span><b>' + title + '</b><small>' + small + '</small></span>' + tail,
    'feud-chip plot-chip plot-' + kind,
    false,
    tip
  ).replace('class="feud-chip', 'style="--lord:' + colour + '" class="feud-chip')
}

function plotChips(a: App): Chip[] {
  const s = a.state,
    r = s.realm,
    plots = r?.plots,
    m = a.catalog.march
  if (!plots || !m || a.net) return []
  const out: Chip[] = []
  // The hottest roof first, one is enough to send everybody running.
  const blaze = [...plots.blazes].sort((x, y) => y.heat - x.heat)[0]
  if (blaze) {
    const name = siteName(a, blaze.site)
    out.push({
      urgency: 90 + blaze.heat / 10,
      html: chip(
        'plot-look:fire:' + blaze.site,
        'Es brennt: ' + name + ' · ' + blaze.heat + ' von 100 · Hinsehen',
        sign('fire'),
        'Es brennt',
        escape(name),
        '<i class="heat" role="meter" aria-valuenow="' +
          blaze.heat +
          '" aria-valuemin="0" aria-valuemax="100" style="--heat:' +
          blaze.heat +
          '%"></i>',
        'fire',
        fire,
        'Ein Trupp in der Nähe löscht mit.'
      ),
    })
  }
  const wolves = r?.wild?.pack
  if (wolves) {
    const name = siteName(a, wolves.site)
    const what =
      wolves.step === 'fleeing' ? 'fliehen' : (wolves.step === 'feeding' ? 'reißen Vieh: ' : 'schleichen zu: ') + name
    const left = wolves.step === 'stalking' ? time(((prowl(wolves) - wolves.gone) / m.wild.trot) * 10) : ''
    out.push({
      urgency: wolves.step === 'fleeing' ? 40 : 84,
      html: chip(
        'plot-look:wolves',
        'Wölfe ' + what + (left ? ' · ' + left : '') + ' · Hinsehen',
        sign('paw'),
        wolves.count + ' Wölfe',
        escape(what),
        left ? '<time>' + left + '</time>' : '',
        'wolves',
        wolf,
        'Ein Trupp vertreibt sie. Ein Jagdhaus oder Wachturm am Hof tut es auch.'
      ),
    })
  }
  const p = plots.current
  if (p && p.seen && p.step !== 'asking' && s.squads.some(u => u.hp && p.men.includes(u.id))) {
    const name = siteName(a, p.site)
    const who = p.kind === 'torches' ? 'Brandstifter' : p.kind === 'casks' ? 'Fassknechte' : 'Diebe'
    const what =
      p.step === 'fleeing'
        ? 'fliehen ins Lager'
        : p.kind === 'casks'
          ? 'mitten im Hof'
          : p.kind === 'torches'
            ? (p.step === 'busy' ? 'zünden an: ' : 'schleichen zu: ') + name
            : (p.step === 'busy' ? 'plündern: ' : 'schleichen zu: ') + name
    const left = p.step === 'fleeing' ? time(Math.max(0, p.until - s.tick)) : ''
    out.push({
      urgency: p.step === 'fleeing' ? 75 : 82,
      html: chip(
        'plot-look:men',
        who + ' ' + what + (left ? ' · ' + left : '') + ' · Hinsehen',
        sign(p.kind === 'torches' ? 'torch' : 'sack'),
        who,
        escape(what),
        left ? '<time>' + left + '</time>' : '',
        p.kind,
        p.kind === 'torches' ? fire : thief,
        p.step === 'fleeing'
          ? 'Reiter holen sie ein. Fußvolk muss ihnen den Weg abschneiden.'
          : 'Ein Trupp in der Nähe verjagt sie, ehe ein Sack voll ist.'
      ),
    })
  }
  if (asking(p) && p.kind === 'hostage') {
    const lord = m.feuds.lords[kunzAt(a)]
    const name = captive(a)?.name ?? 'Baumeister'
    const price = p.ransom > 0 ? p.ransom + ' Taler' : 'frei'
    out.push({
      urgency: 60,
      html: chip(
        'dialog:plot',
        'Lösegeld für ' + name + ' · ' + price + ' · Zettel lesen',
        '<img src="./portraits/kunz_droht.webp" alt="">',
        'Lösegeld',
        'für ' + escape(name),
        '<time>' + price + '</time>',
        'hostage',
        lordColours[lord.key as LordKey],
        'Der Preis fällt, je länger der Besuch dauert.'
      ),
    })
  }
  if (asking(p) && p.kind === 'casks') {
    const left = time(Math.max(0, p.until - s.tick))
    out.push({
      urgency: 55,
      html: chip(
        'dialog:plot',
        'Ein Fasshändler wartet am Tor · ' + left + ' · Antworten',
        '<img src="./portraits/fass.webp" alt="">',
        'Fasshändler',
        'wartet am Tor',
        '<time>' + left + '</time>',
        'casks',
        cask,
        'Zwölf Fässer bitten um Einlass.'
      ),
    })
  }
  const c = plots.convoy
  if (c) {
    const lord = m.feuds.lords[c.lord]
    const road = [c.at, ...c.road]
    let length = 0
    for (let i = 1; i < road.length; i++) length += dist(road[i - 1], road[i])
    const left = time(length / Math.max(0.01, c.pace))
    const name = lord.key[0].toUpperCase() + lord.key.slice(1)
    out.push({
      urgency: 50,
      html: chip(
        'plot-look:convoy',
        'Proviantzug von ' + lord.name + ' · ' + left + ' · Hinsehen',
        '<img src="./portraits/' + lord.key + '_droht.webp" alt="">' + sign('wagon'),
        'Proviantzug',
        'von ' + escape(name),
        '<time>' + left + '</time>',
        'convoy',
        lordColours[lord.key],
        'Fangt ihn ab, dann kommt das Heer schwächer.'
      ),
    })
  }
  return out
}

/** Never more than two chips under the steward, the most urgent first. */
export function chips(a: App) {
  const list = plotChips(a)
  const feud = feudChip(a),
    stage = a.state.realm?.feuds.current?.stage
  if (feud) list.push({ urgency: stage === 'marching' ? 86 : stage === 'gathered' ? 48 : 45, html: feud })
  return list
    .sort((x, y) => y.urgency - x.urgency)
    .slice(0, 2)
    .map(c => c.html)
    .join('')
}

/** Markers on the large map. Unseen men stay off it. */
export function plotMarks(a: App, pct: (p: Point) => string) {
  const s = a.state,
    plots = s.realm?.plots,
    m = a.catalog.march!
  if (!plots) return ''
  const mark = (at: Point, act: string, label: string, kind: string, colour: string, body: string) =>
    '<button type="button" class="cartouche plot-mark plot-' +
    kind +
    '" data-do="' +
    act +
    '" style="' +
    pct(at) +
    ';--lord:' +
    colour +
    '" data-tip="' +
    escape(label) +
    '" aria-label="' +
    escape(label) +
    '">' +
    body +
    '</button>'
  let html = plots.blazes
    .map(b => mark(b.at, 'plot-look:fire:' + b.site, 'Es brennt: ' + siteName(a, b.site), 'fire', fire, sign('fire')))
    .join('')
  const wolves = s.realm?.wild?.pack
  if (wolves) html += mark(wolves.at, 'plot-look:wolves', 'Wölfe', 'wolves', wolf, sign('paw'))
  const p = plots.current
  if (p?.seen && p.step !== 'asking') {
    const at = menAt(s, p)
    const who = p.kind === 'torches' ? 'Brandstifter' : p.kind === 'casks' ? 'Fassknechte' : 'Diebe'
    if (at)
      html += mark(
        at,
        'plot-look:men',
        who,
        p.kind,
        p.kind === 'torches' ? fire : thief,
        sign(p.kind === 'torches' ? 'torch' : 'sack')
      )
  }
  if (p?.kind === 'hostage' && p.place !== null)
    html += mark(
      p.at,
      'dialog:plot',
      'Hier sitzt ' + (captive(a)?.name ?? 'Euer Baumeister') + ' gefangen',
      'hostage',
      lordColours.kunz,
      '<img src="' + portrait(captive(a)?.key ?? 'ulrich') + '" alt="">'
    )
  const c = plots.convoy
  if (c) {
    const lord = m.feuds.lords[c.lord]
    html += mark(
      c.at,
      'plot-look:convoy',
      'Proviantzug von ' + lord.name,
      'convoy',
      lordColours[lord.key],
      sign('wagon')
    )
  }
  return html
}

/** The same on the small map: a fire, a wagon and a sack where men run. */
export function plotDots(a: App, xy: (p: Point) => [number, number], b: CanvasRenderingContext2D) {
  const s = a.state
  const plots = s.realm?.plots
  if (!plots) return
  const ring = (p: Point, colour: string, r = 7) => {
    const [x, y] = xy(p)
    b.beginPath()
    b.arc(x, y, r + 2.5, 0, Math.PI * 2)
    b.fillStyle = '#2a1a10'
    b.fill()
    b.beginPath()
    b.arc(x, y, r, 0, Math.PI * 2)
    b.fillStyle = colour
    b.fill()
  }
  for (const f of plots.blazes) ring(f.at, fire, 8)
  if (s.realm?.wild?.pack) ring(s.realm.wild.pack.at, wolf)
  const c = plots.convoy
  if (c) {
    const [x, y] = xy(c.at)
    b.fillStyle = '#2a1a10'
    b.fillRect(x - 11, y - 8, 22, 16)
    b.fillStyle = lordColours[a.catalog.march!.feuds.lords[c.lord].key]
    b.fillRect(x - 8, y - 5, 16, 10)
  }
  const p = plots.current
  if (p?.seen && p.step !== 'asking') {
    const at = menAt(s, p)
    if (at) ring(at, p.kind === 'torches' ? fire : thief, 5)
  }
}
