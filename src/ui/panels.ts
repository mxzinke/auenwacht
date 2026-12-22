import { fold } from './folio'
import { beds, help, stat, stats, hint } from './icons'
import { greatWork } from './works'
import { blazeAt } from './plots'
import { groundNote, pickings, resting, stenchNote, tavernNote } from './cellar'
import { daily, drawers } from './stores'
import { crop, harvest, forging, buildingTime } from '../realm'
import { stronghold } from './names'
import { guildhall, citizenship } from './guilds'
import { exchange, kitchen } from './borough'
import type { App } from '../app'
import {
  built,
  time,
  bannerNames,
  companies,
  type Kind,
  type Plan,
  type Building,
  type Job,
  type Town,
  type Squad,
  dist,
  strength,
  type Work,
  type Fort,
  type Wall,
  engine,
  ranged,
} from '../state'
import { action, art, can, cost, describe, escape, gearIcon, goodIcon, goods, iconBtn, svg, symbol } from './icons'
import {
  companyNote,
  insignia,
  companyPage,
  groupHead,
  isTroop,
  missing,
  musters,
  needs,
  rollCall,
  strengths,
} from './army'
import { band, paths, paving } from './build'
import { doorOf, office, tabs } from './doors'
import { today, yearOf } from './calendar'
import { book, castlePage, placePage, firstCastle, housingAdvice } from './fief'
import { idleReason, workshop, routeDetails } from './craft'
import { brim, fill, fillTip, fullWay, goneNote, heaped, room, roomLine } from './granary'
import { charterOf, masterLine, masterSign } from './linden'
import { weatherHold, weatherNote } from './weather'
import { waiting } from './works'

/** "Große Laibe": the bakers' letter adds a loaf and half the time again. */
const loaves = (a: App, p: Plan) => p.kind === 'bakery' && charterOf(a, 0) === 0
export const batch = (a: App, p: Plan) =>
  a.state.realm && p.kind === 'farm' ? crop(a.state, a.catalog.march!) : p.batch + (loaves(a, p) ? 1 : 0)
export const descriptions: Record<Kind, string> = {
  castle: 'Sitz Eurer Wache. Das Tor hält feindliche Trupps auf.',
  market: 'Träger liefern Waren hier ab. Hier tauscht Ihr Vorräte gegen Taler.',
  smithy: 'Der Schmied fertigt Lanzen, Bögen, Schilde, Kettenhemden und Rammböcke.',
  church:
    'Hier treffen sich Pilger. Mit Euren Gaben versorgt die Pfarrei Arme und Kranke und segnet die Ehen Eures Hauses.',
  stable: 'Der Stallmeister schult Pferde und Reiter. Der Schmied sorgt für Lanzen und Hufeisen.',
  tower: 'Die Schützen des Turmes wachen über neun Schritt und mehr.',
  farm: 'Erntet Korn. Fruchtbarer Boden spart ein Drittel der Zeit.',
  mill: 'Mahlt eine Lieferung Korn zu zwei Säcken Mehl.',
  bakery: 'Backt aus einem Sack Mehl zwei Brote. Das gibt zwei Speise für Dorf und Wache.',
  fisher:
    'Fängt Speise ohne Korn und Mehl. Baut ans Ufer. Hütten am selben Wasser teilen sich den Fang, im Winter bremst das Eis.',
  hunter:
    'Bringt Wildbret oder Felle aus dem Wald. Wird zu viel gejagt, werden die Wege länger. Hält Wölfe von den Herden fern.',
  house: 'Schafft Platz für vier weitere Bewohner.',
  gable: 'Sechs Wohnplätze auf zwei Geschossen. Setzt bis zu acht Häuser Wand an Wand. Die Türen zeigen zur Gasse.',
  woodcutter: 'Liefert vier Stämme pro Fuhre. In Waldnähe geht das Fällen schneller.',
  quarry: 'Liefert vier Steine. Ein nahes Vorkommen verkürzt die Zeit.',
  mine: 'Fördert, was die Ader hergibt. Baut binnen sieben Schritt um eine Erzader.',
  mason: 'Zwei rohe Steine werden ein Quader. Den brauchen Türme, Kirchen und Burgen.',
  kiln: 'Aus zwei Holz werden drei Holzkohle oder zwei Pech.',
  smelter: 'Mit Holzkohle wird aus Erz Eisen, Kupfer oder Silbergeld.',
  armoury: 'Schmiedet Hellebarden, Armbrüste und Schwerter für neue Trupps.',
  drill:
    'Hier werden Schwertknechte, Hellebardiere und Armbrustschützen ausgebildet. Jeder Trupp kann eine Schule lernen.',
  powder: 'Aus Holzkohle und Salpeter wird Pulver. Jeder Schuss der Steinbüchse verbraucht ein Fass.',
  minster:
    'Ein Bauwerk für Generationen. Fünf Abschnitte unter Eurem Baumeister, danach bewundert Euch die ganze Mark.',
  sawmill: 'Aus zwei Stämmen werden drei Bretter. An einem Bach treibt das Wasser die Säge.',
  hops: 'Hopfen klettert an hohen Stangen. Im Herbst gibt es am meisten, im Winter nichts.',
  brewery: 'Aus zwei Korn und einem Hopfen werden vier Fass Bier. Am Wasser geht es rascher.',
  tavern: 'Schenkt nach jeder Mahlzeit Bier aus, an reichen Tagen Wein. Das hebt die Laune und bringt Zapfgeld.',
  vineyard: 'Die Trauben reifen im Herbst. An einem Südhang geht die Arbeit schneller.',
  press: 'Aus drei Trauben werden zwei Fass Wein für Schenke, Münster und Markt.',
  sheepfold: 'Schafe und Rinder geben Wolle und Häute, je nachdem, was gerade fehlt.',
  tannery:
    'Aus zwei Häuten wird Leder für Sättel und Rüstungen. Braucht Wasser und stinkt. Haltet Abstand zu Wohnhäusern.',
  barn: 'Schafft Platz für 50 weitere Stück von jeder Ware. Träger aus der Nähe liefern gleich hier ab.',
  weaver: 'Webt Wolle zu Tuch. Mit warmen Röcken verbrennt das Dorf im Winter nur halb so viel Holz.',
}
const roleText: Record<Job, string> = {
  spear: 'Speerträger im geschlossenen Schildwall werfen einen Sturmritt zurück.',
  rider:
    'Drei Lanzenreiter. Gebt ihnen im Keil sechs Schritt Anlauf. Meidet Wälder und den Schildwall der Speerträger.',
  bow: 'Drei Schützen. Acht Schritt Schussweite in der Ebene. Hügel helfen, Wald bietet Deckung.',
  ram: 'Belagerungsgerät mit drei Mann. Besonders wirksam gegen Mauern und Burgen.',
  shield: 'Schützt den nächsten Trupp besonders vor Pfeilen. Speerträger werden zuerst ausgerüstet.',
  mail: 'Eiserne Ringe mildern jeden Hieb. Die Last bremst den Marsch.',
  keep: 'Das Tor hält die Hälfte mehr aus. Die Schützen treffen auf vierzehn statt zehn Schritt.',
  infirmary:
    'Verwundete kehren nach 32 statt 62 Sekunden zurück. Zwei Speise pro Trupp stellen die volle Stärke wieder her.',
  repair: 'Die Zimmerleute bessern das Tor aus, sobald die Pfeile schweigen.',
  sword: 'Kräftige Kämpfer, stark gegen Fußvolk. Jeder Trupp braucht ein Bund Schwerter aus der Waffenschmiede.',
  halberd: 'Holt Reiter aus dem Sattel und knackt Rüstungen. Hält auch einem Sturmritt stand.',
  crossbow: 'Schießt weiter und härter als der Bogen, lädt aber lange. Schilde und Ringe helfen kaum dagegen.',
  gun: 'Trifft Mauern und dichte Haufen auf vierzehn Schritt. Langsam, teuer und durstig nach Pulver.',
  cauldron: 'Über dem Burgtor hängt siedendes Pech. Jeder Guss trifft alle, die davorstehen, und kostet ein Fass.',
}
const short: Record<Job, string> = {
  spear: 'Speere',
  rider: 'Reiter',
  bow: 'Bögen',
  ram: 'Rammbock',
  shield: 'Schilde',
  mail: 'Kettenhemden',
  keep: 'Wehrgang',
  infirmary: 'Lazarett',
  repair: 'Reparatur',
  sword: 'Schwerter',
  halberd: 'Hellebarden',
  crossbow: 'Armbrüste',
  gun: 'Steinbüchse',
  cauldron: 'Pechkessel',
}
export const forts: Record<Fort, string> = { timber: 'Palisade', stone: 'Steinmauer', gate: 'Torhaus' }
export const fortText: Record<Fort, string> = {
  timber: '1 Holz je 2 Schritt',
  stone: '2 Stein je 2 Schritt',
  gate: '3 Holz · 2 Stein',
}
export const jobName = (a: App, j: Job) => a.catalog.orders.find(o => o.job === j)!.name
export const buildingName = (a: App, k: Kind) =>
  k === 'castle'
    ? 'Burg ' + escape(a.homeName)
    : k === 'market'
      ? 'Marktplatz'
      : a.catalog.plans.find(p => p.kind === k)!.name
export function meter(n: number, c = '') {
  return `<span class="meter ${c}"><i style="width:${Math.max(0, Math.min(100, n * 100))}%"></i></span>`
}
function title(text: string, before = '', info = '', extra = '') {
  return `<header class="panel-top">${before}<h2>${text}</h2>${info ? help(info) : ''}${extra}${iconBtn('close', 'Schließen', 'close', 'tiny')}</header>`
}
function tip(txt: string) {
  return `<p class="hint">${txt}</p>`
}
const sub = (t: string) => `<h3>${t}</h3>`
const button = (act: string, t: string, accent = false, disabled = false, explanation = '') =>
  action(act, t, t, 'choice' + (accent ? ' primary' : ''), disabled, explanation)
function has(t: Town, k: Kind) {
  return t.buildings.some(b => b && b.kind === k && built(b))
}
function mine(t: Town, k: Kind) {
  return t.buildings.findIndex(b => b && b.kind === k)
}

function workState(b: Building, a: App) {
  const p = a.catalog.plans.find(p => p.kind === b.kind)
  if (b.disruption) return blazeAt(a.state, b.at) ? 'Es brennt' : 'Überfallen · Arbeit ruht'
  if (b.gone) return 'Verlassen'
  if (b.refit > 0) return 'Umbau zum Meisterbetrieb'
  const hold = b.on ? weatherHold(a, b) : ''
  if (hold) return hold
  if (b.waits && !built(b)) return waiting(a, b)
  if (!b.travel) return a.state.realm ? 'Weg zum Lager versperrt' : 'Weg zum Markt versperrt'
  if (!b.on) return 'Arbeit angehalten'
  const rest = built(b) ? resting(a, b) : ''
  if (rest) return rest
  if (p?.recipes.length) {
    const idle = idleReason(a, p, b)
    if (idle) return idle
  } else if (b.phase === 'waiting' && p?.input != null && a.town.stock[p.input] === 0)
    return 'Wartet auf ' + goods[p.input]
  if (
    (b.phase === 'waiting' || b.phase === 'delivering') &&
    p?.output != null &&
    a.town.stock[p.output] + batch(a, p) > room(a, p.output)
  )
    return 'Lager voll'
  return {
    arriving: 'Baumaterial unterwegs',
    building: 'Im Bau',
    waiting: a.state.realm ? 'Wartet am Lager' : 'Wartet am Markt',
    returning: 'Auf dem Rückweg',
    working: 'In Arbeit',
    delivering: a.state.realm ? 'Liefert zum Lager' : 'Liefert zum Markt',
    ready: b.kind === 'gable' || b.kind === 'house' ? 'Bezugsfertig' : b.kind === 'church' ? 'Geweiht' : 'In Betrieb',
  }[b.phase]
}
/** The same words on the plan and at the finished hut. */
export const shoal = (n: number) =>
  n >= 100 ? 'Reiches Fischwasser' : n >= 60 ? `Guter Fang · ${n} von 100` : `Karger Fang · ${n} von 100`
/** What is left of the deer around a lodge. */
export const deer = (n: number) => (n >= 85 ? 'Reicher Wald' : (n >= 50 ? 'Wild ' : 'Wenig Wild · ') + n + ' von 100')
function watch(a: App, site: number) {
  const at = a.town.buildings[site]!.at
  const guard = a.units.find(u => u.station === site)
  if (guard)
    return (
      '<div class="row">' +
      button('unit:' + guard.id, guard.entrance ? 'Schützen auf Wacht' : 'Auf dem Weg') +
      button('withdraw:' + guard.id, 'Abziehen') +
      '</div>'
    )
  const available = a.units
    .filter(u => ranged(u.kind) && u.kind !== 'gun' && u.hp && u.station === null)
    .sort((u, v) => dist(u.at, at) - dist(v.at, at))
  return (
    '<div class="row">' +
    (available.length
      ? button(
          'station:' + site + ':' + available[0].id,
          site === 0 ? 'Wehrgang besetzen' : 'Turm besetzen',
          true,
          false,
          'Schützen ' + available[0].id + ' erhalten Deckung und drei Schritt mehr Reichweite.'
        )
      : button('panel:army', a.state.realm ? 'Schützen anwerben' : 'Bogenschützen anwerben')) +
    '</div>'
  )
}
function watchOrders(a: App, u: Squad) {
  if (u.station !== null) {
    const place = u.station === 0 ? 'Wehrgang' : 'Wachturm'
    return (
      tip(u.entrance ? place + ' · In Deckung, drei Schritt mehr Reichweite.' : 'Auf dem Weg zum ' + place + '.') +
      '<div class="row">' +
      button('withdraw:' + u.id, u.entrance ? 'Absteigen' : 'Zurückrufen', true) +
      '</div>'
    )
  }
  const slots = a.town.buildings
    .flatMap((b, i) =>
      b &&
      built(b) &&
      (b.kind === 'tower' || (b.kind === 'castle' && a.town.keep && b.rank === 2)) &&
      !a.units.some(v => v.station === i)
        ? [{ b, i }]
        : []
    )
    .sort((x, y) => dist(x.b.at, u.at) - dist(y.b.at, u.at))
  let number = 0
  return slots.length
    ? sub('Zinnen besetzen') +
        '<div class="row">' +
        slots
          .slice(0, 4)
          .map(({ b, i }) =>
            button(
              'station:' + i + ':' + u.id,
              i === 0 ? 'Wehrgang' : 'Turm ' + ++number + ' · ' + Math.round(dist(b.at, u.at)) + ' Schritt'
            )
          )
          .join('') +
        '</div>'
    : ''
}
function site(a: App) {
  const sel = a.selected
  if (sel?.type !== 'building') return ''
  const t = a.state.towns[sel.side],
    b = t.buildings[sel.index]
  if (!b) return ''
  const k = b.kind,
    enemy = sel.side !== a.side
  const name = enemy
    ? k === 'castle'
      ? 'Burg ' + escape(stronghold(a.state, sel.side, sel.index))
      : 'Fremdes Haus · ' + buildingName(a, k)
    : k === 'castle'
      ? 'Burg ' + escape(stronghold(a.state, a.side, sel.index))
      : buildingName(a, k)
  const plan = a.catalog.plans.find(p => p.kind === k)
  const protectedBy = b.guild
    ? 'Zuerst die Familie ziehen lassen'
    : a.units.some(u => u.station === sel.index)
      ? 'Zuerst die Wache abziehen'
      : ''
  const demolish =
    !enemy && plan && built(b)
      ? action(
          'demolish:' + sel.index,
          'Abreißen',
          svg('trash'),
          'icon-button tiny',
          !!protectedBy,
          protectedBy || 'Abreißen'
        )
      : ''
  let html = title(name + (enemy ? '' : masterSign(b)), art(k), enemy ? '' : descriptions[k], demolish)
  if (enemy) {
    const raid = plan?.output != null && built(b)
    const note =
      k === 'castle'
        ? 'Das Tor steht noch. Ruft Eure Wache und weist ihr das Tor als Ziel.'
        : b.disruption
          ? 'Die Arbeit ruht · ' + time(b.disruption)
          : raid
            ? 'Befehlt einen Überfall. Eure Leute erbeuten bis zu sechs Waren. Die Arbeit ruht dann 45 Sekunden.'
            : k === 'tower'
              ? 'Turmwache · ' + b.hp + ' / 120. Ein Rammbock bricht den Turm.'
              : 'Dieses Haus gehört der Gegenseite.'
    return (
      html +
      tip(note) +
      (raid && !b.disruption ? meter(b.hp / 120, 'life') : '') +
      button('panel:army', 'Zur eigenen Wache')
    )
  }
  if (k === 'farm' && a.state.realm) html += tip(harvest(a.state, a.catalog.march!))
  if (!plan) return html + button('panel:' + (k === 'castle' ? 'castle' : 'trade'), 'Öffnen', true)
  if (a.state.realm && plan.stages.length && b.phase === 'building') return html + greatWork(a, sel.index)
  const blaze = blazeAt(a.state, b.at)
  html += `<div class="spread"><b>${workState(b, a)}</b><span>${blaze ? 'Hitze ' + blaze.heat + ' von 100' : b.disruption ? time(b.disruption) : b.refit ? time(b.refit) : b.left > 1 && !b.gone && !resting(a, b) ? time(buildingTime(a.state, b)) : ''}</span></div>`
  if (blaze)
    html += meter(blaze.heat / 100, 'heat') + tip('Ein Trupp in der Nähe löscht mit. Bei 100 stürzt das Dach ein.')
  else if (b.disruption) html += meter(1 - b.disruption / 450)
  else if (b.phase !== 'ready' && !b.gone && !b.refit)
    html += meter(b.phase === 'waiting' ? 0 : 1 - b.left / b.duration)
  if (b.gone) html += tip(goneNote(a, b))
  const air = built(b) && b.on ? weatherNote(a, b) : ''
  if (air) html += tip(air)
  if (workState(b, a) === 'Lager voll' && a.state.realm) html += fullWay(a)
  html += masterLine(a, b, sel.index)
  if (plan.recipes.length) {
    const place = [b.catch ? deer(b.catch) : groundNote(k, b.rich), stenchNote(a, k, b.at)]
      .filter(Boolean)
      .join(' · ')
    if (place && k !== 'farm') html += `<div class="detail"><strong>${place}</strong></div>`
    html += workshop(a, b, sel.index)
  } else if (plan.output !== null) {
    const icy = a.state.realm && Math.floor((a.state.tick * 4) / a.catalog.march!.year) % 4 === 3
    const pace = b.catch ? (100 / b.catch) * (icy ? 1.5 : 1) : b.rich ? 2 / 3 : 1
    const bench = (loaves(a, plan) ? 1.5 : 1) * (plan.kind === 'farm' && charterOf(a, 0) === 1 ? 0.8 : 1)
    const sec = Math.round((plan.work * pace * bench * (b.master ? 0.8 : 1) + b.travel * 2) / 10)
    const place = groundNote(k, b.rich)
    const picking = pickings(a, b, plan.output)
    if (b.catch || place || picking)
      html += `<div class="detail">${b.catch ? `<strong>${shoal(b.catch)}${icy ? ' · Eis' : ''}</strong>` : place ? `<strong>${place}</strong>` : ''}${picking}</div>`
    html +=
      stats(
        picking ? '' : cost(t.stock.map((_, i) => (i === plan.output ? batch(a, plan) : 0))),
        stat('time', 'Je Fuhre mit Hin- und Rückweg', '≈ ' + sec + ' s')
      ) + routeDetails(b, plan.work)
  }
  if (k === 'tower') html += tip(`Turmwache · ${b.hp} / 120`) + (built(b) ? watch(a, sel.index) : '')
  if (k === 'church' && built(b)) html += button('book:parish', 'Zur Pfarrei', true)
  if (k === 'tavern' && built(b)) html += tip(tavernNote(a))
  if (k === 'stable' && built(b))
    html +=
      '<div class="build-grid">' + recruit(a, 'rider') + '</div>' + queue(a) + button('panel:army', 'Zur Garnison')
  if (k === 'smithy' && built(b)) html += button('panel:army', 'Ausrüstung schmieden', true)
  if ((k === 'house' || k === 'gable') && built(b))
    html += stats(stat('people', 'Einwohner', t.residents + '/' + t.homes), beds(t.homes - t.residents))
  if (k === 'gable')
    html +=
      '<div class="row">' +
      button('beside-left:' + sel.index, 'Links anbauen') +
      button('beside-right:' + sel.index, 'Rechts anbauen') +
      '</div>'
  if (a.state.realm && (k === 'house' || k === 'gable') && built(b)) html += citizenship(a, b, sel.index)
  if (!b.travel) html += tip('Lasst einen Durchgang oder setzt ein Tor, damit die Träger wieder zu Euch gelangen.')
  html +=
    '<div class="row">' +
    (plan.output !== null && built(b)
      ? button('toggle:' + sel.index, b.on ? 'Anhalten' : 'Fortsetzen') + paving(a, b, sel.index)
      : '') +
    (!built(b) ? button('demolish:' + sel.index, 'Widerrufen', false, !!protectedBy, protectedBy) : '') +
    '</div>'
  return html
}
function queue(a: App) {
  const q = a.town.queue
  if (!q.length) return ''
  return `<div class="queue"><div class="spread"><b>In Arbeit · ${jobName(a, q[0].job)}</b><span>${time(forging(a.state, a.catalog.orders.find(o => o.job === q[0].job)!.forge, q[0].left))}</span></div>
    ${meter(1 - q[0].left / q[0].duration)}
    <div class="row">${q.map((v, i) => action('cancel:' + i, 'Widerrufen · ' + short[v.job], short[v.job] + (v.recipient ? ' · ' + v.recipient : '') + svg('close'), 'chip')).join('')}</div>
  </div>`
}
const gateMax = (a: App) => a.catalog.castleHp + (a.town.keep ? a.catalog.keepGain : 0)
function jobImage(job: Job) {
  return job === 'keep' || job === 'repair'
    ? symbol(12)
    : job === 'infirmary'
      ? art('house')
      : job === 'rider'
        ? art('rider')
        : job === 'ram'
          ? art('timber')
          : job === 'gun'
            ? gearIcon('gun')
            : job === 'cauldron'
              ? goodIcon(13)
              : job === 'sword' || job === 'halberd' || job === 'crossbow'
                ? goodIcon(job === 'sword' ? 17 : job === 'halberd' ? 15 : 16)
                : symbol(job === 'shield' ? 11 : job === 'spear' || job === 'mail' ? 7 : 8)
}
function recruit(a: App, job: Job) {
  const t = a.town,
    o = a.catalog.orders.find(o => o.job === job)!
  const units = a.units
  const count = (j: Job) => t.queue.filter(q => q.job === j).length
  const pending = t.queue.filter(q => isTroop(q.job)).length
  const troop = isTroop(job)
  const realm = !!a.state.realm
  let reason = needs(a, job)
  if (reason) {
    // The order of the checks follows the rules.
  } else if (troop) {
    if (t.residents + 3 > t.homes) reason = '3 Plätze nötig'
    else if (units.length + pending >= a.catalog.maxArmy) reason = 'Garnison voll'
  } else if (
    (job === 'keep' && (t.keep || count(job))) ||
    (job === 'infirmary' && (t.infirmary || count(job))) ||
    (job === 'cauldron' && (t.cauldron || count(job)))
  )
    reason = count(job) ? 'Beauftragt' : job === 'cauldron' ? 'Hängt über dem Tor' : 'Ausgebaut'
  else if (job === 'repair' && t.under_fire) reason = 'Unter Beschuss'
  else if (job === 'repair' && (t.castle >= gateMax(a) || count('repair')))
    reason = count('repair') ? 'In Arbeit' : 'Tor intakt'
  else if (
    (job === 'shield' || job === 'mail') &&
    units.filter(u => u[job]).length + count(job) >= units.length + pending
  )
    reason = 'Alle gerüstet'
  // Tower and hall have a door, but no gatehouse for a kettle yet.
  if (!reason && job === 'cauldron' && (t.buildings[firstCastle(a)]?.rank ?? 0) < 2) reason = 'Erst auf der Steinburg'
  if (!reason && !can(o.price, t.stock)) reason = realm ? missing(a, o.price) : 'Baustoffe fehlen'
  if (!reason && t.queue.length >= 5) reason = 'Wartet ab'
  const img = jobImage(job)
  const lacks = !can(o.price, t.stock)
  const blocked = reason && !(lacks && (reason.startsWith('Nicht genug ') || reason === 'Baustoffe fehlen'))
  const duration = time(forging(a.state, o.forge, o.duration))
  const why =
    reason === 'Erst auf der Steinburg'
      ? `<span class="stat short" ${hint(reason)}>${svg('home')}${svg('lock')}</span>`
      : reason === '3 Plätze nötig'
        ? beds(t.homes - t.residents, 3)
        : blocked
          ? stat('info', reason, reason.replace(' nötig', ''), true)
          : ''
  const info =
    job === 'keep' && realm
      ? 'Das Tor hält die Hälfte mehr aus. Die Schützen der Steinburg treffen auf vierzehn statt zwölf Schritt.'
      : roleText[job]
  return action(
    'job:' + job,
    o.name,
    `${img}<span><b>${o.name}</b><small>${stat('time', 'Dauer', duration)}${troop && !blocked ? stat('bed', 'Wohnplätze', 3) : ''}${realm && troop && o.wage ? stat('reset', 'Sold je Zahltag', o.wage) : ''}</small>${cost(o.price, t.stock)}${why}</span>`,
    'item order',
    !!reason,
    [reason, info, strengths[job], describe(o.price)].filter(Boolean).join(' · ')
  )
}
function groups(a: App, assign: boolean) {
  if (!assign && !a.groups.some(g => g.length)) return ''
  return (
    (assign ? '' : sub('Schar rufen')) +
    '<div class="row">' +
    companies
      .map((name, i) => {
        const group = a.groups[i],
          same = assign && group.length === a.ids.length && group.every(id => a.ids.includes(id))
        const label = 7 + i + ' · ' + name
        return action(
          (assign ? 'assign:' : 'recall:') + i,
          label,
          label,
          'choice' + (same ? ' lit' : ''),
          !assign && !group.length,
          (assign ? (same ? 'Schar auflösen' : 'Auswahl einteilen') : 'Schar rufen') +
            ' · ' +
            (assign ? 'Umschalt und ' : '') +
            (7 + i)
        )
      })
      .join('') +
    '</div>'
  )
}

function army(a: App) {
  return (
    (a.state.realm
      ? rollCall(a)
      : `<div class="spread"><b>${a.units.length} von ${a.catalog.maxArmy} Trupps</b><span>${a.town.homes - a.town.residents} Schlafplätze frei</span></div>`) +
    `<div class="army-list">${a.units.map(u => unitButton(a, u)).join('')}</div>` +
    office(a, 'guard') +
    (a.gather
      ? '<div class="row">' +
        button('gather', 'Abbrechen') +
        button('gather:ready', 'Schar führen · ' + a.gather.length, true, !a.gather.length) +
        '</div>' +
        tip('Wählt Eure Trupps oben einzeln aus.')
      : '<div class="row">' +
        button('troops', 'Alle wählen', true, !a.units.some(u => u.hp), 'Alle kampfbereiten Trupps') +
        button('gather', 'Schar bilden') +
        button('go:home', 'Burgtor') +
        '</div>' +
        groups(a, false) +
        (a.state.mode === 'free' || a.state.mode === 'campaign'
          ? '<div class="row">' + button('horn', 'Horn blasen', false, a.state.raid || a.town.envoy > 0) + '</div>'
          : '')) +
    fold(
      'muster',
      'Werben & rüsten',
      (a.state.realm && a.town.homes - a.town.residents < 3 && a.units.length < a.catalog.maxArmy
        ? '<div class="row">' + button('shelf:4', 'Wohnraum schaffen', false, false, housingAdvice(a)) + '</div>'
        : '') +
        (a.state.realm
          ? musters
              .map(([name, jobs]) => {
                const list = jobs.filter(j => a.catalog.orders.some(o => o.job === j))
                return list.length
                  ? groupHead(name) + '<div class="build-grid">' + list.map(j => recruit(a, j)).join('') + '</div>'
                  : ''
              })
              .join('') + '<div class="build-grid">'
          : `<div class="build-grid">${(['spear', 'bow', 'rider', 'ram', 'shield', 'mail'] as Job[]).map(j => recruit(a, j)).join('')}`) +
        (!has(a.town, 'smithy')
          ? action(
              mine(a.town, 'smithy') === -1 ? 'tool:smithy' : 'site:' + mine(a.town, 'smithy'),
              'Zur Schmiede',
              art('smithy') + '<span><b>Schmiede</b><small>Für Bögen und Rüstung</small></span>',
              'item'
            )
          : '') +
        (!has(a.town, 'stable') && has(a.town, 'smithy')
          ? action(
              mine(a.town, 'stable') === -1 ? 'tool:stable' : 'site:' + mine(a.town, 'stable'),
              'Zum Marstall',
              art('stable') + '<span><b>Marstall</b><small>Für Lanzenreiter</small></span>',
              'item'
            )
          : '') +
        '</div>',
      'sword'
    ) +
    queue(a)
  )
}
function unitButton(a: App, u: Squad) {
  const text = jobName(a, u.kind)
  return action(
    'unit:' + u.id,
    ['Trupp ' + u.id, text, companyNote(u)].filter(Boolean).join(' · '),
    `${jobImage(u.kind)}<span><b>${text}</b><small>${insignia(u)}</small></span>${meter(u.hp / (engine(u.kind) ? 150 : 120), 'life')}`,
    'army-entry' + (a.gather?.includes(u.id) ? ' lit' : ''),
    !u.hp
  )
}
function armour(a: App, u: Squad) {
  if (!has(a.town, 'smithy') || (u.mail && u.shield) || engine(u.kind)) return ''
  return (
    '<div class="row armour">' +
    (['shield', 'mail'] as const)
      .map(job => {
        if (u[job]) return ''
        const q = a.town.queue.filter(q => q.job === job)
        const reserved = q.find(q => q.recipient === u.id)
        const ready = q.some(q => q.recipient === null)
        const o = a.catalog.orders.find(o => o.job === job)!
        const label = job === 'shield' ? 'Schild' : 'Kettenhemd'
        const note = reserved
          ? time(forging(a.state, o.forge, reserved.left))
          : ready
            ? 'Zuteilen'
            : cost(o.price, a.town.stock)
        return action(
          'equip:' + u.id + ':' + job,
          label + ' für Trupp ' + u.id,
          label + ' ' + note,
          'choice',
          !!reserved || (!ready && (!can(o.price, a.town.stock) || a.town.queue.length >= 5)),
          reserved
            ? 'Der Schmied ist am Werk.'
            : ready
              ? 'Das nächste Stück von der Esse ist für diesen Trupp.'
              : roleText[job]
        )
      })
      .join('') +
    '</div>'
  )
}
function commands(a: App) {
  const selected = a.units.filter(u => a.ids.includes(u.id))
  const form = selected.every(u => u.formation === selected[0]?.formation) ? selected[0]?.formation : null
  const reform = Math.max(0, ...selected.map(u => u.reforming))
  const spears = selected.filter(u => u.kind === 'spear')
  const single = selected.length === 1
  const main = selected[0]
  if (!main) return title('Wache') + army(a)
  return (
    title(
      single ? jobName(a, main.kind) : selected.length + ' Trupps',
      single ? jobImage(main.kind) : '',
      (single ? 'Trupp ' + main.id + ' · ' : '') +
        'Rechte Taste oder Fingertipp zum Marsch. Wählt Feinde, Mauern oder Werkstätten als Ziel.'
    ) +
    (single
      ? stats(
          stat('heart', 'Lebenskraft', main.hp + ' / ' + (engine(main.kind) ? 150 : 120)),
          main.shield ? stat('shield', 'Schild') : '',
          main.mail ? stat('mail', 'Kettenhemd') : ''
        ) + meter(main.hp / (engine(main.kind) ? 150 : 120), 'life')
      : '') +
    `<div class="row forms">${(['line', 'shield', 'wedge'] as const).map((f, i) => action('form:' + f, ['Linie', 'Schildwall', 'Keil'][i], `<em class="form form-${i}"><i></i><i></i><i></i></em>${['Linie', 'Schildwall', 'Keil'][i]}`, 'choice ' + (form === f ? 'lit' : ''), false, ['In Reih und Glied', 'Langsamer Vormarsch. Eigene und fremde Hiebe verlieren ein Viertel ihrer Wucht.', 'Rascher Vorstoß mit offenen Flanken'][i])).join('')}</div>` +
    (reform ? tip('Neu ordnen · ' + time(reform)) + meter(1 - reform / 18) : '') +
    `<div class="row">${spears.length ? action('guard', 'Auf Wache', 'Auf Wache', 'choice ' + (spears.every(u => !u.holding && !u.target && (!u.path.length || u.post)) ? 'lit' : ''), false, 'Speerträger fangen Gegner im Umkreis von 6½ Schritt ab und kehren zurück.') : ''}${action('hold', 'Halten', 'Halten', 'choice ' + (selected.every(u => u.holding) ? 'lit' : ''), false, 'Trupps bleiben stehen und greifen in Reichweite an.')}${button('retreat', 'Rückzug')}</div>` +
    (single && main.kind === 'rider' && main.formation === 'wedge'
      ? stats(
          stat('faster', roleText.rider, Math.floor(main.charge / 100) + '/6'),
          stat('sword', 'Erster Stoß', main.charge >= 600 ? '×2' : 'Anlauf')
        ) + meter(main.charge / 600)
      : '') +
    (single && main.kind === 'spear' && main.formation === 'shield' && !main.reforming
      ? stat('shield', 'Fängt einen Sturmritt ab', 'Sturmabwehr')
      : '') +
    (single ? armour(a, main) : '') +
    (single && a.state.realm
      ? main.lesson || main.routed || a.town.arrears
        ? companyPage(a, main)
        : fold('training-' + main.id, 'Erfahrung & Schule', companyPage(a, main), 'spark')
      : '') +
    (single && ranged(main.kind) && main.kind !== 'gun' ? watchOrders(a, main) : '') +
    '<div class="row">' +
    action(
      'extend',
      'Marschweg verlängern',
      a.extend ? 'Weg abschließen' : 'Marschweg verlängern',
      'choice' + (a.extend ? ' lit' : ''),
      false,
      'Umschalt und rechte Taste für ein weiteres Ziel'
    ) +
    button('follow:' + main.id, 'Mitziehen') +
    '</div>' +
    (a.extend ? tip('Weg verlängern · Angriff beendet den Weg') : '') +
    (a.state.banners
      ? sub('Zum Banner ziehen') +
        '<div class="row">' +
        ['Nordhöhe', 'Talmitte', 'Südpass']
          .map((label, i) => button('take:' + i, label, false, a.state.tick < a.state.truce))
          .join('') +
        '</div>'
      : '') +
    (a.state.realm
      ? '<div class="row">' +
        button('dialog:map', 'Auf Erkundung', true) +
        (a.state.raid ? button('relief', 'Zu Hilfe eilen') : '') +
        '</div>'
      : `<div class="row">${button('attack', 'Gegenburg angreifen', true)}</div>`) +
    `<div class="row">${button('troops', 'Alle wählen')}${a.state.realm ? button('go:home', 'Burgtor') : button('go:enemy', 'Gegner zeigen')}${button('panel:army', 'Garnison')}</div>` +
    fold('groups', 'Schar einteilen', groups(a, true), 'mark')
  )
}
function fortifications(a: App) {
  const t = a.town,
    max = gateMax(a)
  return (
    (a.state.realm
      ? castlePage(a)
      : '<div class="spread"><b>' + escape(a.homeName) + '</b>' + button('rename:0', 'Name ändern') + '</div>') +
    `<div class="spread" ${hint('Burgtor · ' + t.castle + ' / ' + max)}><b>Burgtor</b>${t.castle < max ? '<span>' + t.castle + ' / ' + max + '</span>' : ''}</div>${meter(t.castle / max, 'life')}` +
    (a.state.realm && t.castle === 0
      ? stat('lock', 'Das Tor liegt in Trümmern. Jeder Hieb kann das Lager öffnen.', 'Tor gebrochen', true)
      : '') +
    (t.under_fire ? stat('sword', 'Unter Beschuss · Reparatur gesperrt', time(t.under_fire), true) : '') +
    `<div class="build-grid">${(['keep', 'infirmary', 'repair', ...(a.state.realm ? ['cauldron'] : [])] as Job[])
      .filter(
        j =>
          !(j === 'repair' && t.castle >= max) &&
          !(j === 'keep' && t.keep) &&
          !(j === 'infirmary' && t.infirmary) &&
          !(j === 'cauldron' && t.cauldron)
      )
      .map(j => recruit(a, j))
      .join('')}</div>` +
    (t.cauldron ? stats(stat('check', 'Pechkessel', 'Pechkessel'), stat('reset', 'Je Guss', '1 Pech')) : '') +
    (t.keep && (!a.state.realm || t.buildings[firstCastle(a)]?.rank === 2) ? watch(a, firstCastle(a)) : '') +
    `<div class="row">${button('shelf:3', 'Mauern und Tore')}${button('go:home', 'Burg zeigen')}</div>` +
    queue(a)
  )
}
/** A gate needs a length of 1.4 to 4.5, as in the rules. */
const roomy = (w: Wall) => {
  const d = dist(w.a, w.b)
  return d >= 1.4 && d <= 4.5
}
function wall(a: App) {
  const sel = a.selected
  if (sel?.type !== 'wall') return ''
  const w = a.state.towns[sel.side].walls.find(t => t.id === sel.id)
  if (!w) return ''
  const gate = w.kind === 'gate',
    max = strength(a.catalog, w)
  const wait = w.quiet_after - a.state.tick
  const head =
    title(w.iron ? 'Tor mit Fallgitter' : forts[w.kind], art(w.kind)) +
    tip(
      `${w.hp} / ${max} Stärke${gate ? ' · ' + (w.open ? 'Alle dürfen passieren' : 'Für Gegner gesperrt') : ''}${w.cauldron ? ' · Pechkessel' : ''}`
    ) +
    meter(w.hp / max, 'life')
  if (sel.side !== a.side) return head + tip('Wählt Eure Schar und weist ihr diesen Abschnitt als Ziel.')
  const work = (kind: Work, name: string) => {
    const price = kind === 'mend' ? a.catalog.mend[w.kind] : a.catalog.work[kind]
    const forge = (kind === 'iron' || kind === 'cauldron') && !has(a.town, 'smithy')
    const blocked = wait > 0 || forge || !can(price, a.town.stock)
    const tip = (forge ? stat('hammer', 'Schmiede nötig', 'Schmiede', true) : '') + cost(price, a.town.stock)
    const note = forge ? 'Baut zuerst eine Schmiede.' : name + ' · ' + describe(price)
    return action('rework:' + w.id + ':' + kind, name, name + ' ' + tip, 'choice', blocked, note)
  }
  return (
    head +
    (wait > 0 ? stat('sword', 'Unter Beschuss · Reparatur gesperrt', time(wait), true) : '') +
    '<div class="row">' +
    (w.hp < max ? work('mend', 'Ausbessern') : '') +
    (w.kind === 'timber' ? work('stone', 'Mit Stein ersetzen') : '') +
    (gate ? (w.iron ? '' : work('iron', 'Fallgitter')) : roomy(w) ? work('gate', 'Tor einsetzen') : '') +
    (gate && a.state.realm && !w.cauldron ? work('cauldron', 'Pechkessel') : '') +
    '</div>' +
    `<div class="row">${gate ? button('open:' + w.id, w.open ? 'Tor schließen' : 'Tor öffnen') : ''}${button('remove:' + w.id, 'Abreißen')}${button('shelf:3', 'Weiterbauen')}</div>` +
    (a.state.realm
      ? `<div class="row">${a.town.walls.some(w => w.kind === 'timber') ? button('petrify', 'Alles in Stein bauen') : ''}${button('dialog:raze', 'Ganzen Zug abtragen')}</div>`
      : '')
  )
}
function contract(a: App) {
  const t = a.town,
    p = a.catalog.pact[t.seals]
  if (!p) return tip('Der Rat hat alle drei Siegel erteilt.')
  const bakeries = t.buildings.filter(
    b => b?.kind === 'bakery' && built(b) && b.on && b.travel && !b.disruption
  ).length
  const requirement =
    t.seals === 1
      ? 'Eigenes Eisen · ' + Math.min(4, t.produced[5]) + ' / 4'
      : t.seals === 2
        ? 'Backstuben in Arbeit · ' + Math.min(2, bakeries) + ' / 2'
        : ''
  const ready = t.seals === 1 ? t.produced[5] >= 4 : t.seals === 2 ? bakeries >= 2 : true
  return (
    sub('Handelspakt · ' + t.seals + ' von 3 Siegeln') +
    (t.envoy
      ? tip((a.state.raid ? 'Gesandter wartet' : 'Gesandter unterwegs') + ' · ' + time(t.envoy)) +
        meter(1 - t.envoy / a.catalog.envoyTicks)
      : (requirement
          ? `<div class="spread"><b>${requirement}</b>${ready ? svg('check') : button('tool:' + (t.seals === 1 ? 'mine' : 'bakery'), t.seals === 1 ? 'Mine bauen' : 'Backstube bauen')}</div>`
          : '') +
        `<div class="spread">${cost(p, t.stock)}${button('envoy', 'Lieferung senden', true, !ready || !can(p, t.stock) || a.state.raid)}</div>`) +
    tip('Jede Lieferung braucht 45 Sekunden. Drei Siegel beenden die Fehde. Während eines Angriffs ruht der Pakt.')
  )
}
function trade(a: App) {
  if (a.state.realm && !has(a.town, 'market')) {
    const i = mine(a.town, 'market')
    return (
      stats(
        art('market'),
        help('Ohne Markt liefern die Träger an die Burg. Ein Markt dient als weiteres Lager und lockt Händler an.')
      ) +
      '<div class="row">' +
      button(i === -1 ? 'tool:market' : 'site:' + i, i === -1 ? 'Marktplatz bauen' : 'Bauplatz zeigen', true) +
      button('book:requests', 'Bitten der Dörfer') +
      '</div>'
    )
  }
  return (
    (a.state.mode === 'campaign' ? contract(a) : '') +
    (a.state.realm ? '' : sub('Tauschhandel')) +
    exchange(a) +
    `<div class="row">${button('go:market', 'Zum Marktplatz')}</div>`
  )
}
const moods = ['aufgebracht', 'mürrisch', 'geduldig', 'zufrieden', 'Euch von Herzen zugetan']
export const mood = (value: number) => moods[Math.min(4, Math.floor(value / 20))]
function folk(a: App) {
  const t = a.town,
    f = a.state.realm?.favour,
    free = t.homes - t.residents
  const seen = t.stock.flatMap((v, i) => (v || t.produced[i] || t.spent[i] ? [i] : []))
  const shelf = (list: number[]) =>
    `<div class="stores">${list.map(i => `<span class="${a.state.realm ? (heaped(a, i) ? 'over' : brim(a, i) ? 'full' : '') : ''}" data-tip="${t.produced[i]} erzeugt · ${t.spent[i]} verbraucht${a.state.realm ? ' · ' + fillTip(a, i) : ''}">${goodIcon(i)}<b>${t.stock[i]}</b>${goods[i]}${a.state.realm ? fill(a, i) : ''}</span>`).join('')}</div>`
  return (
    stats(
      stat('people', 'Einwohner', t.residents + '/' + t.homes),
      beds(free),
      f ? stat('heart', mood(f.value), Math.round(f.value)) : ''
    ) +
    (f
      ? meter(f.value / 100) +
        fold(
          'mood',
          mood(f.value),
          '<div class="mood"><div>' +
            f.reasons
              .map(
                r =>
                  '<small class="' +
                  (r.delta < 0 ? 'woe' : 'weal') +
                  '">' +
                  svg(r.delta < 0 ? 'down' : 'up') +
                  escape(r.text) +
                  '</small>'
              )
              .join('') +
            '</div></div>',
          'heart'
        )
      : '') +
    (a.state.realm
      ? kitchen(a) + office(a, 'table')
      : stats(
          cost([0, 0, 0, 0, Math.ceil((t.residents + a.units.length) / 9)]),
          stat('time', 'Bedarf von Dorf und Wache', '45 s'),
          help('Hunger lähmt Hand und Schwert.')
        )) +
    (a.state.realm
      ? shelf(daily.filter(i => seen.includes(i))) +
        fold(
          'stock',
          'Alle Vorräte',
          drawers
            .map(([name, list]) => [name, list.filter(i => seen.includes(i))] as const)
            .filter(([, list]) => list.length)
            .map(([name, list]) => '<h4 class="muster">' + name + '</h4>' + shelf(list))
            .join('') +
            '<p class="hint" ' +
            hint(roomLine(a)) +
            '>' +
            a.town.space +
            ' je Ware · ' +
            a.town.vault +
            ' Taler</p>',
          'chest'
        )
      : shelf(seen) + tip('Lager · ' + a.catalog.limit + ' je Ware'))
  )
}
function journal(a: App) {
  return `<div class="records">${[...a.state.log]
    .reverse()
    .filter(e => e.side === 2 || e.side === a.side)
    .map(
      e => `<p><small>${today(e.tick, yearOf(a)).text.replace(/ \d+$/, '')}</small><span>${escape(e.text)}</span></p>`
    )
    .join('')}</div>`
}
export function objective(a: App): [string, string, string] {
  const s = a.state,
    t = a.town,
    smith = mine(t, 'smithy')
  if (s.raid) return ['Angriff ' + s.wave, 'Die Burg verteidigen', 'go:raid']
  if (s.banners)
    return [
      'Die Bannerwacht',
      s.tick < s.truce
        ? 'Burgfrieden · ' + time(s.truce - s.tick)
        : time(s.banners.held[a.side]) + ' gegen ' + time(s.banners.held[1 - a.side]),
      'panel:goal',
    ]
  if (s.mode === 'duel')
    return [
      'Das Burgduell',
      s.tick < s.truce ? 'Burgfrieden · ' + time(s.truce - s.tick) : 'Die Gegenburg erobern',
      'panel:goal',
    ]
  if (s.mode === 'free') return ['Freies Spiel', 'Siedlung erweitern', 'panel:build']
  if (t.envoy) return ['Handelspakt', 'Gesandter · ' + time(t.envoy), 'panel:trade']
  if (t.seals) return ['Handelspakt', t.seals + ' von 3 Siegeln', 'panel:trade']
  if (smith === -1) return ['Die Grenzwacht', 'Schmiede errichten', 'tool:smithy']
  if (!built(t.buildings[smith]!)) return ['Die Grenzwacht', 'Schmiede im Bau', 'site:' + smith]
  if (!a.units.some(u => u.shield || u.mail) && !t.queue.some(q => q.job === 'shield' || q.job === 'mail'))
    return ['Die Grenzwacht', 'Wache ausrüsten', 'panel:army']
  if (!t.walls.length && !has(t, 'tower')) return ['Die Grenzwacht', 'Zugang befestigen', 'panel:castle']
  return ['Die Grenzwacht', s.wave + ' von 3 Angriffen abgewehrt', 'panel:goal']
}
function goals(a: App) {
  const s = a.state
  let body = ''
  if (s.mode === 'campaign') {
    body =
      tip(
        'Der Vogt von Rotenfels fordert Zoll. Besiegelt den Handelspakt, wehrt drei Angriffe ab oder nehmt seine Burg.'
      ) +
      sub('Die Wacht · ' + (s.wave - Number(s.raid)) + ' von 3 Angriffen') +
      tip(
        s.raid ? 'Feindliche Trupps im Tal!' : 'Der nächste Angriff beginnt in ' + time(s.next_wave - s.tick) + '.'
      ) +
      `<div class="row">${button('panel:army', 'Garnison')}${button('panel:castle', 'Wehrbau')}${s.raid ? button('go:raid', 'Zum Angriff', true) : button('horn', 'Horn blasen', false, a.town.envoy > 0)}</div>` +
      contract(a) +
      `<div class="row">${button('panel:trade', 'Zum Markt')}${button('go:enemy', 'Gegenburg zeigen')}</div>`
  } else if (s.mode === 'free')
    body =
      tip('Baut in aller Ruhe. Rotenfels hält Frieden, bis Ihr ins Horn stoßt oder selbst ausrückt.') +
      `<div class="row">${button('panel:build', 'Bauen')}${button('horn', 'Horn blasen', true, s.raid)}</div>`
  else {
    const b = s.banners
    if (b)
      body =
        tip(
          'Haltet zwei Banner für insgesamt zwei Minuten. Schickt Speere oder Bögen für acht ungestörte Sekunden in den Kreis. Umkämpfte Banner zählen für niemanden.'
        ) +
        b.held
          .map(
            (held, i) =>
              `<div class="spread side-${i}"><b>${escape(stronghold(s, i))}${i === a.side ? ' · Ihr' : ''}</b><span>${time(held)} / ${time(a.catalog.holdTicks)}</span></div>${meter(held / a.catalog.holdTicks, 'side-' + i)}`
          )
          .join('') +
        b.posts
          .map((p, i) => {
            const note = p.contested
              ? 'Umkämpft'
              : p.claimant !== null
                ? 'Wird gehisst · ' + time(a.catalog.claimTicks - p.progress)
                : p.owner === null
                  ? 'Unbesetzt'
                  : escape(stronghold(s, p.owner))
            return (
              `<div class="post-row">` +
              action(
                'banner:' + i,
                bannerNames[i],
                svg('mark') + `<span><b>${bannerNames[i]}</b><small>${note}</small></span>`,
                'flag side-' + (p.contested ? 'both' : (p.claimant ?? p.owner ?? 'none'))
              ) +
              button('banner:' + i, 'Hinsehen') +
              '</div>'
            )
          })
          .join('') +
        tip('Auch das Tor der Gegenburg bringt den Sieg.')
    else
      body = tip('Brecht das Tor der Gegenburg. Ruft die Wache, wählt eine Schlachtordnung und weist ihr ein Ziel.')
    if (s.tick < s.truce)
      body += tip('Noch ' + time(s.truce - s.tick) + ' Burgfrieden. Rüstet Eure Schar, ehe sie auszieht.')
    if (a.net) body += tip('Bleibt einer der beiden Herren aus, ruhen die Waffen bis zu seiner Rückkehr.')
    body += `<div class="row">${button('panel:army', 'Zur Wache', true)}${button('go:enemy', 'Gegenburg')}${button('surrender', 'Aufgeben')}</div>`
  }
  return body
}
const purposes = { campaign: 'Die Grenzwacht', free: 'Freies Spiel', skirmish: 'Die Bannerwacht' }
function heading(a: App) {
  const door = doorOf(a)
  if (door === 'folk') return 'Volk'
  if (door === 'guard') return 'Wache'
  const s = a.state
  if (a.panel !== 'goal' || s.realm) return 'Hof'
  return s.mode === 'duel'
    ? s.banners
      ? 'Die Bannerwacht'
      : 'Das Burgduell'
    : purposes[s.mode as keyof typeof purposes]
}
function page(a: App) {
  switch (a.panel) {
    case 'trade':
    case 'pact':
      return trade(a)
    case 'army':
      return army(a)
    case 'castle':
      return fortifications(a)
    case 'guilds':
      return a.state.realm ? guildhall(a) : folk(a)
    case 'ledger':
      return folk(a)
    case 'journal':
      return journal(a)
    case 'goal':
      return a.state.realm ? book(a) : goals(a)
  }
}
export function panel(a: App) {
  switch (a.panel) {
    case null:
      return ''
    case 'build':
      return band(a)
    case 'paths':
      return paths(a)
    case 'site':
      return site(a)
    case 'wall':
      return wall(a)
    case 'place':
      return placePage(a)
    case 'squads':
      return commands(a)
    default:
      return (
        title(
          heading(a),
          a.state.realm && doorOf(a) === 'court'
            ? iconBtn('book:annals', 'Chronik', 'book', a.panel === 'goal' && a.leaf === 'annals' ? 'active' : '')
            : ''
        ) +
        tabs(a) +
        page(a)
      )
  }
}
