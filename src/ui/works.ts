import type { App } from '../app'
import { built, time, type Building, type Goods } from '../state'
import { masonry } from '../realm'
import { action, can, cost, escape, goods, iconBtn, svg } from './icons'
import { btn, card, meter, note, row } from './folio'

type Master = NonNullable<App['catalog']['march']>['works']['masters'][number]
const honour = (m: Master) => (m.key === 'gerlind' ? 'Meisterin ' : 'Meister ') + m.name
export const portrait = (key: string) => './portraits/' + key + '.webp'

/** The church or minster under way, or the castle being raised. */
export function greatSite(a: App) {
  return a.town.buildings.findIndex(
    b => !!b && (b.masons > 0 || ((b.kind === 'church' || b.kind === 'minster') && !built(b)))
  )
}
/** What the master would take for a stage. Ulrich saves, Gerlind spills. */
export function material(a: App, price: Goods) {
  const m = a.state.realm?.works.master
  const [up, down] = m === 0 ? [4, 5] : m === 1 ? [11, 10] : [1, 1]
  return price.map((n, i) => (i === 1 || i === 7 ? Math.ceil((n * up) / down) : n))
}

/** Why a site stands still. Shown in the panel and on the plan. */
export function waiting(a: App, b: Building) {
  const w = a.state.realm?.works
  if (w && (b.kind === 'church' || b.kind === 'minster') && b.phase === 'building') {
    if (w.master === null) return 'Kein Baumeister'
    if (w.unpaid) return 'Der Baumeister wartet auf Lohn'
    if (w.lacks !== null) return 'Es fehlt ' + goods[w.lacks]
    return 'Das Material wird gebracht'
  }
  return 'Kein Bautrupp frei'
}

/** Three masters, one appointment. Laid out like a letter of recommendation. */
export function mastersDialog(a: App) {
  const m = a.catalog.march,
    r = a.state.realm
  if (!m || !r) return ''
  const busy = greatSite(a) >= 0 && r.works.master !== null
  const coins = a.town.stock[6]
  const cards = m.works.masters
    .map((x, i) => {
      const serving = r.works.master === i
      const short = x.fee - coins
      const off = serving
        ? 'Steht in Euren Diensten'
        : busy
          ? 'Mitten im Bau wechselt man den Meister nicht'
          : short > 0
            ? 'Es fehlen ' + short + ' Taler'
            : ''
      return (
        '<article class="master' +
        (serving ? ' serving' : '') +
        '"><img src="' +
        portrait(x.key) +
        '" alt="" loading="lazy"><div class="master-text"><h3>' +
        honour(x) +
        '</h3><q>' +
        escape(x.word) +
        '</q><p>' +
        escape(x.effect) +
        '</p><div class="terms"><span>Handgeld <b>' +
        x.fee +
        ' Taler</b></span><span>Lohn <b>' +
        x.wage +
        ' Taler</b> alle zwei Minuten</span></div>' +
        action(
          'appoint:' + i,
          honour(x) + ' ernennen',
          serving ? svg('check') + 'Im Dienst' : 'Ernennen',
          'choice' + (serving ? ' lit' : ' primary'),
          !!off,
          off
        ) +
        (off && !serving ? '<small class="obstacle">' + off + '</small>' : '') +
        '</div></article>'
      )
    })
    .join('')
  return (
    '<header class="dialog-top"><h2>Ein Baumeister für ' +
    escape(a.homeName) +
    '</h2>' +
    iconBtn('dismiss', 'Schließen', 'close', 'tiny') +
    '</header><p class="masters-lead">Kirche, Münster und Burgausbau brauchen einen Meister. Er führt immer nur einen Bau und holt jeden Abschnitt erst dann aus dem Lager, wenn er beginnt.</p><div class="masters">' +
    cards +
    '</div>' +
    (r.works.master !== null
      ? '<div class="row">' +
        action(
          'dismiss-master',
          'Baumeister entlassen',
          'Entlassen',
          'choice quiet',
          busy,
          busy ? 'Mitten im Bau wechselt man den Meister nicht.' : 'Er packt Lot und Zirkel ein.'
        ) +
        '</div>'
      : '')
  )
}

/** Stages, what is missing, the wage and the master himself. */
export function greatWork(a: App, at = greatSite(a)) {
  const r = a.state.realm,
    m = a.catalog.march
  if (!r || !m) return ''
  const master = r.works.master === null ? undefined : m.works.masters[r.works.master]
  const who = master
    ? '<div class="builder"><img src="' +
      portrait(master.key) +
      '" alt=""><span><b>' +
      honour(master) +
      '</b><small>' +
      (r.works.unpaid
        ? 'Wartet auf ' + master.wage + ' Taler Lohn'
        : 'Lohn ' + master.wage + ' Taler alle zwei Minuten') +
      '</small></span>' +
      action(
        'dialog:masters',
        'Zum Baumeister',
        svg('right'),
        'icon-button tiny',
        false,
        at >= 0 ? 'Mitten im Bau bleibt er' : 'Ernennen oder entlassen'
      ) +
      '</div>'
    : row(btn('dialog:masters', 'Baumeister ernennen', true))
  const b = at >= 0 ? a.town.buildings[at] : null
  if (!b) return card('Der Baumeister', who + (master ? note('Kein Großbau in Arbeit.') : ''))
  if (b.kind === 'castle')
    return card(
      'Ausbau der Burg',
      who +
        '<div class="spread"><b>' +
        (b.rank ? 'Steinburg' : 'Ringburg') +
        '</b><span>' +
        (r.works.unpaid ? 'Ruht' : time(masonry(a.state, b.masons))) +
        '</span></div>' +
        meter(1 - b.masons / (m.work[b.rank] ?? b.masons))
    )
  const plan = a.catalog.plans.find(p => p.kind === b.kind)!
  const stages = plan.stages
    .map((st, i) => {
      const done = i < b.doing,
        now = i === b.doing
      const share = now && r.works.stocked ? 1 - b.left / Math.max(1, b.duration) : 0
      return (
        '<li class="' +
        (done ? 'done' : now ? 'now' : '') +
        '">' +
        svg(done ? 'check' : now ? 'hammer' : 'minus') +
        '<span>' +
        st.name +
        '</span>' +
        (now ? (r.works.stocked ? '<small>' + time(b.left) + '</small>' : '<small>wartet</small>') : '') +
        (now && r.works.stocked ? meter(share) : '') +
        '</li>'
      )
    })
    .join('')
  const stage = plan.stages[b.doing]
  const need = stage && !r.works.stocked ? material(a, stage.price) : null
  const lacking = need && !can(need, a.town.stock)
  return card(
    plan.name + ' · ' + Math.min(b.doing, plan.stages.length) + ' von ' + plan.stages.length,
    who +
      '<ol class="stages">' +
      stages +
      '</ol>' +
      (need
        ? '<div class="spread"><b>' +
          (lacking ? 'Es fehlt noch' : 'Für ' + stage.name) +
          '</b>' +
          cost(need, a.town.stock) +
          '</div>'
        : '') +
      (r.works.unpaid ? note('Ohne Lohn rührt sich keine Kelle. Sorgt für Taler in der Truhe.') : '')
  )
}
