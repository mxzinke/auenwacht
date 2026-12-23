import type { App } from '../app'
import type { Feud, LordKey, Realm, Toll, Tone } from '../realm'
import { engine, homes, time, type Fort, type Point, type Troop } from '../state'
import { speak } from '../audio'
import book from '../folk/lines.json'
import { today, yearOf } from './calendar'
import { action, can, cost, escape, jobImage, svg, stat } from './icons'
import { toastOffer } from './cellar'

type Letter = NonNullable<Realm['feuds']['letter']>
/** Each lord rides under his own colour, on the small map as on the large one. */
export const lordColours: Record<LordKey, string> = {
  kunz: '#d9a441',
  wulf: '#9fb0c6',
  adelgund: '#b97ae0',
  pankraz: '#e2663f',
  ottokar: '#f2d24b',
}
const troops: Record<Troop, [string, string]> = {
  spear: ['Speerträger', 'Speerträger'],
  bow: ['Bogenschützen', 'Bogenschützen'],
  rider: ['Reiter', 'Reiter'],
  ram: ['Rammbock', 'Rammböcke'],
  sword: ['Schwertknechte', 'Schwertknechte'],
  halberd: ['Hellebardiere', 'Hellebardiere'],
  crossbow: ['Armbrustschützen', 'Armbrustschützen'],
  gun: ['Steinbüchse', 'Steinbüchsen'],
}
interface Taunt {
  id: string
  voice: string
  text: string
  when: string[]
}
const taunts = (book as Taunt[]).filter(l => l.voice in lordColours)

/** Robbers are the steward's business. A feud he leads once, to show how it
 * is done, in a leisurely game, or when he was told to. The same rule as in steward.rs. */
export const stewardLeads = (a: App) => {
  const r = a.state.realm!
  if (r.feuds.current?.plan) return true
  return r.steward.guard && (a.state.calm || r.feuds.foes.every(f => !f.beaten && !f.smug))
}
/** In front of the main gate. */
export const rallyPoint: Point = [-6, -3.8]
const gateAt: Point = [-6.6, -5.4]
export const lordOf = (a: App, i: number) => a.catalog.march!.feuds.lords[i]
export const face = (key: LordKey, tone: Tone | 'march') =>
  './portraits/' + key + (tone === 'beaten' || tone === 'oath' ? '_verliert' : '_droht') + '.webp'

/** The same letter always carries the same insult. */
export function taunt(key: LordKey, tone: Tone | 'march', id: number, met = 1) {
  // Nobody introduces himself twice.
  const known = (l: { text: string }) => met > 1 && /\bIch bin (Kunz|Wulf)/.test(l.text)
  const fit = taunts.filter(l => l.voice === key && l.when.includes(tone) && !known(l))
  return fit.length ? fit[id % fit.length] : undefined
}
/** Every arm with its picture and the number of companies, the largest share
 * first. The number stands behind the name, so that one is as good as five. */
export function hostLine(host: Troop[]) {
  const count = new Map<Troop, number>()
  for (const k of host) count.set(k, (count.get(k) ?? 0) + 1)
  return (
    '<span class="host">' +
    [...count]
      .sort((x, y) => y[1] - x[1])
      .map(([k, n]) => '<span>' + jobImage(k) + troops[k][n === 1 ? 0 : 1] + ' <b>' + n + '</b></span>')
      .join('') +
    '</span>'
  )
}
/** Whoever could stand at the gate today. */
const fit = (a: App) => a.units.filter(u => u.hp > 0 && !u.routed && !engine(u.kind))
/** Morning, noon or night by the sun of the valley. */
export function daytime(tick: number) {
  const hour = (12 + (0.694 / (2 * Math.PI) + (tick % 6000) / 6000) * 24) % 24
  return hour < 5
    ? 'in der Nacht'
    : hour < 9
      ? 'früh am Morgen'
      : hour < 12
        ? 'am Vormittag'
        : hour < 14
          ? 'zu Mittag'
          : hour < 18
            ? 'am Nachmittag'
            : hour < 21
              ? 'am Abend'
              : 'in der Nacht'
}
export const arrival = (a: App, f: Feud) =>
  today(f.arrives, yearOf(a)).text.replace(/ \d+$/, '') + ', ' + daytime(f.arrives)

/** Watch for a new letter. It opens like any other letter on the table and
 * stops the clock. The lord reads it aloud. */
export function watchFeud(a: App) {
  const r = a.state.realm
  if (!r || a.net || a.intro) return
  const f = r.feuds.current
  if (f) a.desk.demand = f.demand
  const l = r.feuds.letter
  if (!l || l.id === a.desk.feud) return
  if (a.modal && a.modal !== 'feud') return
  a.desk.feud = l.id
  a.modal = 'feud'
  const line = taunt(lordOf(a, l.lord).key, l.tone, l.id, r.feuds.foes[l.lord].met)
  if (line) void speak(line.id)
}

const result: Record<Exclude<Tone, 'declare'>, [string, string]> = {
  paid: ['Quittung', 'Bis zum nächsten Mal'],
  beaten: ['Rückzug', 'Weiter so'],
  triumph: ['Hohn', 'Aufräumen'],
  oath: ['Urfehde', 'Besiegelt'],
}

function facts(a: App, l: Letter, f: Feud | null | undefined) {
  if (l.tone === 'declare' && f)
    return (
      '<dl class="feud-facts"><dt>Ankunft</dt><dd>' +
      arrival(a, f) +
      ' <small>in ' +
      time(f.arrives - a.state.tick) +
      '</small></dd><dt>Forderung</dt><dd>' +
      cost(f.demand, a.town.stock) +
      '</dd><dt>Heer</dt><dd>' +
      hostLine(f.host) +
      (f.tipsy ? ' <small>angeheitert</small>' : '') +
      '</dd><dt>Wache</dt><dd>' +
      watchLine(a) +
      '</dd></dl>'
    )
  const toll = l.toll?.foes ? l.toll : null
  // The battle is told in numbers. Only an oath deserves its own sentence.
  const annal = !toll || l.tone === 'oath' ? a.state.realm!.annals.find(e => e.tick === l.tick)?.text : undefined
  const won = l.spoils.some(n => n > 0)
  const paid = l.tone === 'paid' && a.desk.demand ? a.desk.demand : null
  return (
    '<dl class="feud-facts">' +
    (annal ? '<dt>Bericht</dt><dd>' + escape(annal) + '</dd>' : '') +
    (toll?.breach ? breachLine(toll) : '') +
    (toll ? battleLine(toll) : '') +
    (l.tone === 'oath' ? strawLine(a) : '') +
    (won ? '<dt>Beute</dt><dd>' + cost(l.spoils) + '</dd>' : '') +
    (paid ? '<dt>Gezahlt</dt><dd>' + cost(paid) + '</dd>' : '') +
    (toll?.lost.some(n => n > 0) ? '<dt>Geraubt</dt><dd>' + cost(toll.lost) + '</dd>' : '') +
    (l.tone === 'triumph' && toll ? remedyLine(a, toll) : '') +
    '</dl>'
  )
}

/** His men stay as a present. They need somewhere to sleep. */
function strawLine(a: App) {
  const lacks = a.town.residents - a.town.homes
  return lacks > 0
    ? '<dt>Betten</dt><dd>' +
        stat('bed', 'Ohne Bett', lacks + ' fehlen', true) +
        ' ' +
        action('heed:build-at:house', 'Wohnhaus bauen', svg('right') + 'Wohnhaus', 'spot') +
        '</dd>'
    : ''
}
/** The own men beside the host. Whoever is still laid up is counted apart. */
function watchLine(a: App) {
  const men = fit(a),
    hurt = a.units.filter(u => u.wounded).length
  return (
    (men.length ? hostLine(men.map(u => u.kind)) : '<b class="none">Niemand</b>') +
    (hurt ? ' ' + stat('plus', 'Verwundete Trupps', hurt) : '')
  )
}
function battleLine(t: Toll) {
  return (
    '<dt>Kampf</dt><dd class="tally">' +
    stat('shield', 'Eigene Trupps außer Gefecht', t.fallen.length + '/' + t.stood.length) +
    ' <small>eigene</small> ' +
    stat('sword', 'Feinde außer Gefecht', t.slain + '/' + t.foes) +
    ' <small>Feinde außer Gefecht</small></dd>'
  )
}
const pieces: Record<Fort, string> = { timber: 'Holzwall', stone: 'Steinmauer', gate: 'Tor' }
/** Where the defence gave way, with a door to the spot. */
function breachLine(t: Toll) {
  const [kind, at, after] = t.breach!
  const dx = at[0] - homes[0][0],
    dz = at[1] - homes[0][1]
  const keep = Math.hypot(at[0] - gateAt[0], at[1] - gateAt[1]) < 1
  const side = Math.abs(dx) > Math.abs(dz) ? (dx > 0 ? 'Osten' : 'Westen') : dz > 0 ? 'Süden' : 'Norden'
  return (
    '<dt>Bresche</dt><dd>' +
    action(
      'plot-look:breach',
      'Die Stelle zeigen',
      svg('eye') + (keep ? 'Burgtor' : pieces[kind] + ' im ' + side),
      'spot'
    ) +
    ' <small>nach ' +
    time(after) +
    '</small></dd>'
  )
}
/** One thing that would have helped, the most telling first. */
function remedyLine(a: App, t: Toll) {
  const armed = a.units.filter(u => u.shield).length
  const [name, act]: [string, string] =
    t.stood.length * 3 < t.foes * 2
      ? ['Mehr Trupps', 'panel:army']
      : !a.town.walls.length
        ? ['Ein Ring um den Ort', 'tool:ring']
        : armed * 2 < a.units.length
          ? ['Schilde für die Wache', 'panel:army']
          : !a.town.buildings.some(b => b?.kind === 'tower')
            ? ['Ein Wachturm', 'tool:tower']
            : ['Schule auf dem Übungsplatz', 'panel:army']
  return '<dt>Rat</dt><dd>' + action('heed:' + act, name, svg('right') + name, 'spot') + '</dd>'
}

/** The present for his camp, as one more answer in the letter. */
function toastAnswer(a: App) {
  const t = toastOffer(a)
  if (!t) return ''
  return action(
    t.act,
    t.title,
    '<b>' +
      svg('trade') +
      ' ' +
      t.title +
      '</b>' +
      stat('sword', 'Kampfkraft nach dem Umtrunk', t.strength + ' %', !!t.short),
    'answer',
    !!t.short,
    t.short || t.line
  )
}

/** The letter itself: portrait, seal, insult and the plain facts. */
export function feudLetter(a: App) {
  const r = a.state.realm,
    l = r?.feuds.letter
  if (!r || !l) return ''
  const lord = lordOf(a, l.lord),
    f = r.feuds.current
  const line = taunt(lord.key, l.tone, l.id, r.feuds.foes[l.lord].met)
  const open = l.tone === 'declare' && f && f.lord === l.lord && f.stage === 'declared' && !f.defied
  let answers: string
  const dare = lord.key === 'adelgund' ? 'Die soll nur kommen' : 'Der soll nur kommen'
  // The steward takes the first train himself. After that it is the lord's turn.
  const green = !!a.state.calm || r.feuds.foes.every(e => !e.beaten && !e.smug)
  if (open) {
    answers =
      '<div class="answers">' +
      action(
        'answer:pay',
        'Zahlen',
        '<b>' + svg('chest') + ' Zahlen</b><small>Frieden · nächstes Mal das Doppelte</small>',
        'answer',
        !can(f.demand, a.town.stock),
        'Das Heer bleibt daheim. Der nächste Brief verlangt mehr.'
      ) +
      action(
        'answer:gate',
        'Tor halten',
        '<b>' + svg('shield') + ' Tor halten</b><small>Der Vogt ruft alle ans Tor</small>',
        'answer',
        false,
        'Sobald das Heer losmarschiert, sammelt der Vogt jeden freien Trupp am Tor.'
      ) +
      (green
        ? action(
            'answer:train',
            'Proviantzug abfangen',
            '<b>' +
              svg('sword') +
              ' Proviantzug abfangen</b><small>Zwei Trupps weniger im Heer · Risiko auf der Straße</small>',
            'answer',
            false,
            'Der Vogt schickt genug Trupps gegen den Wagen und holt sie danach ans Tor zurück.'
          )
        : action(
            'answer:defy',
            'Selbst führen',
            '<b>' + svg('sword') + ' Selbst führen</b><small>Zug und Lager sind Eure Beute</small>',
            'answer',
            false,
            'Fangt den Proviantzug ab oder überfallt das Lager bei Nacht. Der Vogt bleibt am Schreibtisch.'
          )) +
      toastAnswer(a) +
      '</div><footer>' +
      (green ? action('answer:defy', dare, dare, 'quiet', false, 'Ihr führt die Wache selbst.') : '') +
      action('dismiss', 'Später antworten', 'Später', 'quiet', false, '').replace('<button ', '<button data-focus ') +
      '</footer>'
  } else
    answers =
      (l.tone === 'declare' && toastOffer(a) ? '<div class="answers">' + toastAnswer(a) + '</div>' : '') +
      '<footer>' +
      action(
        'dismiss',
        l.tone === 'declare' ? 'Schließen' : result[l.tone][1],
        l.tone === 'declare' ? (f?.defied ? 'Die Antwort ist unterwegs' : 'Zu spät') : result[l.tone][1],
        'choice primary',
        false,
        ''
      ).replace('<button ', '<button data-focus ') +
      '</footer>'
  return (
    '<article class="feud-letter tone-' +
    l.tone +
    '" style="--lord:' +
    lordColours[lord.key] +
    '"><figure class="feud-face"><img src="' +
    face(lord.key, l.tone) +
    '" alt="' +
    escape(lord.name) +
    '"></figure><div class="feud-text"><small class="from">' +
    (l.tone === 'declare' ? 'Fehdebrief' : result[l.tone][0]) +
    ' · ' +
    today(l.tick, yearOf(a)).text +
    '</small><h2>' +
    escape(lord.name) +
    '</h2>' +
    (line ? '<blockquote>„' + escape(line.text) + '“</blockquote>' : '') +
    facts(a, l, f) +
    answers +
    '</div><i class="feud-seal" data-initial="' +
    lord.key[0].toUpperCase() +
    '" aria-hidden="true"></i></article>'
  )
}

/** Where his men stand: the camp, else the middle of the host. */
export function hostAt(a: App, f: Feud): Point | undefined {
  if (f.stage === 'gathered' && f.camp) return f.camp
  const men = a.state.squads.filter(u => u.hp && f.attackers.includes(u.id))
  if (!men.length) return f.camp ?? undefined
  return [men.reduce((n, u) => n + u.at[0], 0) / men.length, men.reduce((n, u) => n + u.at[1], 0) / men.length]
}

/** One small chip while a feud runs: who, how far and how long. */
export function feudChip(a: App) {
  const f = a.state.realm?.feuds.current
  if (!f || a.net) return ''
  const lord = lordOf(a, f.lord),
    s = a.state,
    m = a.catalog.march!
  const [stage, left] =
    f.stage === 'declared'
      ? f.defied
        ? ['Lager in', f.arrives - m.feuds.muster - s.tick]
        : ['wartet auf Antwort', f.arrives - m.feuds.muster - s.tick]
      : f.stage === 'gathered'
        ? ['Aufbruch in', f.arrives - s.tick]
        : ['Abzug in', f.until - s.tick]
  const name = lord.key[0].toUpperCase() + lord.key.slice(1)
  const label =
    lord.name + ' · ' + stage + ' ' + time(left) + (f.stage === 'declared' ? ' · Brief lesen' : ' · Hinsehen')
  return action(
    'feud-look',
    label,
    '<img src="./portraits/' +
      lord.key +
      '_droht.webp" alt=""><span><b>' +
      name +
      '</b><small>' +
      stage +
      (f.tipsy ? ' · angeheitert' : '') +
      '</small></span><time>' +
      time(left) +
      '</time>',
    'feud-chip stage-' + f.stage,
    false,
    f.stage === 'declared'
      ? 'Das Heer sammelt sich, dann lagert es an der Straße.'
      : f.stage === 'gathered'
        ? 'Ein Überfall im Lager trifft sie, ehe sie in Reih und Glied stehen.'
        : 'Hält das Tor bis zum Ende der Frist, zieht das Heer ab.'
  ).replace('class="feud-chip', 'style="--lord:' + lordColours[lord.key] + '" class="feud-chip')
}
