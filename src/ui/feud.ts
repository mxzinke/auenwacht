import type { App } from '../app'
import type { Feud, LordKey, Realm, Tone } from '../realm'
import { time, type Point, type Troop } from '../state'
import { speak } from '../audio'
import book from '../folk/lines.json'
import { today, yearOf } from './calendar'
import { action, can, cost, escape, goods } from './icons'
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
  spear: ['Trupp Speerträger', 'Trupps Speerträger'],
  bow: ['Trupp Bogenschützen', 'Trupps Bogenschützen'],
  rider: ['Trupp Reiter', 'Trupps Reiter'],
  ram: ['Rammbock', 'Rammböcke'],
  sword: ['Trupp Schwertknechte', 'Trupps Schwertknechte'],
  halberd: ['Trupp Hellebardiere', 'Trupps Hellebardiere'],
  crossbow: ['Trupp Armbrustschützen', 'Trupps Armbrustschützen'],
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
 * is done, or in a leisurely game. The same rule as in steward.rs. */
export const stewardLeads = (a: App) => {
  const r = a.state.realm!
  return r.steward.guard && (a.state.trial === 0 || r.feuds.foes.every(f => !f.beaten && !f.smug))
}
/** In front of the main gate. */
export const rallyPoint: Point = [-6, -3.8]
export const lordOf = (a: App, i: number) => a.catalog.march!.feuds.lords[i]
export const face = (key: LordKey, tone: Tone | 'march') =>
  './portraits/' + key + (tone === 'beaten' || tone === 'oath' ? '_verliert' : '_droht') + '.webp'

/** The same letter always carries the same insult. */
export function taunt(key: LordKey, tone: Tone | 'march', id: number) {
  const fit = taunts.filter(l => l.voice === key && l.when.includes(tone))
  return fit.length ? fit[id % fit.length] : undefined
}
/** "3 Trupps Reiter · 1 Trupp Speerträger · 1 Rammbock", the largest share first. */
export function hostLine(host: Troop[]) {
  const count = new Map<Troop, number>()
  for (const k of host) count.set(k, (count.get(k) ?? 0) + 1)
  return [...count]
    .sort((x, y) => y[1] - x[1])
    .map(([k, n]) => n + ' ' + troops[k][n === 1 ? 0 : 1])
    .join(' · ')
}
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
  const line = taunt(lordOf(a, l.lord).key, l.tone, l.id)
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
      '</dd></dl>'
    )
  const annal = a.state.realm!.annals.find(e => e.tick === l.tick)?.text
  const won = l.spoils.some(n => n > 0)
  const paid = l.tone === 'paid' && a.desk.demand ? a.desk.demand : null
  return (
    '<dl class="feud-facts">' +
    (annal ? '<dt>Bericht</dt><dd>' + escape(annal) + '</dd>' : '') +
    (won ? '<dt>Beute</dt><dd>' + cost(l.spoils) + '</dd>' : '') +
    (paid ? '<dt>Gezahlt</dt><dd>' + cost(paid) + '</dd>' : '') +
    (l.tone === 'triumph'
      ? '<dt>Verlust</dt><dd>Ein Drittel von Holz, Speise und Talern, ein Fünftel von allem anderen.</dd>'
      : '') +
    '</dl>'
  )
}

/** The present for his camp, as one more answer in the letter. */
function toastAnswer(a: App) {
  const t = toastOffer(a)
  if (!t) return ''
  return action(
    t.act,
    t.title,
    '<b>' +
      t.title +
      '</b><small>' +
      t.line +
      '</small>' +
      (t.short ? '<small class="obstacle">' + t.short + '</small>' : ''),
    'answer',
    !!t.short,
    ''
  )
}

/** The letter itself: portrait, seal, insult and the plain facts. */
export function feudLetter(a: App) {
  const r = a.state.realm,
    l = r?.feuds.letter
  if (!r || !l) return ''
  const lord = lordOf(a, l.lord),
    f = r.feuds.current
  const line = taunt(lord.key, l.tone, l.id)
  const open = l.tone === 'declare' && f && f.lord === l.lord && f.stage === 'declared' && !f.defied
  let answers: string
  const dare = lord.key === 'adelgund' ? 'Die soll nur kommen' : 'Der soll nur kommen'
  if (open) {
    const short = f.demand.flatMap((n, i) => (n > a.town.stock[i] ? [n - a.town.stock[i] + ' ' + goods[i]] : []))
    answers =
      '<div class="answers">' +
      action(
        'answer:pay',
        'Zahlen',
        '<b>Zahlen</b>' +
          cost(f.demand, a.town.stock) +
          '<small>Das Heer bleibt daheim. Der nächste Brief verlangt mehr.</small>' +
          (short.length ? '<small class="obstacle">Es fehlen ' + short.join(' und ') + '.</small>' : ''),
        'answer',
        !can(f.demand, a.town.stock),
        ''
      ) +
      action(
        'answer:defy',
        dare,
        '<b>' +
          dare +
          '</b><small>Das Heer lagert erst an der Straße. Wer früh ausrückt, trifft es noch ungeordnet.</small>',
        'answer',
        false,
        ''
      ) +
      toastAnswer(a) +
      '</div><footer>' +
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
      ) +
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
        ? ['rüstet zur Fehde', f.arrives - m.feuds.muster - s.tick]
        : ['wartet auf Antwort', f.arrives - m.feuds.muster - s.tick]
      : f.stage === 'gathered'
        ? ['lagert an der Straße', f.arrives - s.tick]
        : ['stürmt die Burg', f.until - s.tick]
  const name = lord.key[0].toUpperCase() + lord.key.slice(1)
  const label =
    lord.name + ' ' + stage + ' · ' + time(left) + (f.stage === 'declared' ? ' · Brief lesen' : ' · Hinsehen')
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
