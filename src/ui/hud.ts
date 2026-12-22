import { stronghold } from './names'
import { windrose, Windrose } from './compass'
import { drawChart } from './cartography'
import { fiefQuest } from './fief'
import { season } from '../realm'
import { arrival } from './arrival'
import type { App } from '../app'
import { clamp, time } from '../state'
import { goods, goodIcon, svg, iconBtn, action, symbol } from './icons'
import { objective, panel, toolInfo } from './panels'
import { dialog, landscapeName, heraldBanner } from './dialogs'
import { Minimap, Overlay } from './field'
import type { Panel } from './settings'

export const sections: Panel[] = ['build', 'paths', 'trade', 'army', 'castle', 'ledger']
const labels = ['Bauen', 'Wege', 'Markt', 'Wache', 'Burg', 'Vorräte']
const pictures = [8, 9, 10, 11, 12, 14]
const source = new WeakMap<HTMLElement, string>()
const template = document.createElement('template')
// Keep focus, scroll positions and the captured button when a price or a
// countdown changes between pointerdown and pointerup.
function reconcile(parent: Node, desired: Node) {
  while (parent.childNodes.length > desired.childNodes.length) parent.lastChild!.remove()
  for (let i = 0; i < desired.childNodes.length; i++) {
    const current = parent.childNodes[i],
      fresh = desired.childNodes[i]
    if (!current) parent.appendChild(fresh.cloneNode(true))
    else if (current.nodeName !== fresh.nodeName) current.replaceWith(fresh.cloneNode(true))
    else if (current instanceof Element && fresh instanceof Element) {
      if (current.isEqualNode(fresh)) continue
      if (current.getAttribute('data-do') !== fresh.getAttribute('data-do')) {
        current.replaceWith(fresh.cloneNode(true))
        continue
      }
      for (const k of current.getAttributeNames()) if (!fresh.hasAttribute(k)) current.removeAttribute(k)
      for (const attr of fresh.attributes)
        if (current.getAttribute(attr.name) !== attr.value) current.setAttribute(attr.name, attr.value)
      reconcile(current, fresh)
    } else if (current.nodeValue !== fresh.nodeValue) current.nodeValue = fresh.nodeValue
  }
}
function patch(el: HTMLElement, html: string) {
  if (source.get(el) === html) return
  source.set(el, html)
  template.innerHTML = html
  reconcile(el, template.content)
}
const select = <T extends HTMLElement = HTMLElement>(id: string) => document.getElementById(id) as T

function inventory(a: App) {
  const town = a.town
  return [0, 1, 2, 4, 5, 6, 7]
    .map(i => {
      const amount = i === 7 ? town.residents : town.stock[i]
      const extra = i === 7 ? '<small>/' + town.homes + '</small>' : ''
      const tip =
        i === 7
          ? amount + ' von ' + town.homes + ' Wohnplätzen belegt'
          : goods[i] + ' · ' + amount + ' von ' + a.catalog.limit
      return action(
        i === 7 && a.state.realm ? 'panel:guilds' : 'panel:ledger',
        goods[i] + ' ' + amount,
        goodIcon(i) + '<b>' + amount + extra + '</b>',
        'stock g' + i + (i === 4 && amount === 0 ? ' short' : ''),
        false,
        tip
      )
    })
    .join('')
}

function pacing(a: App) {
  const s = a.state
  return (
    (a.net
      ? action(
          'dialog:match',
          'Zweikampf',
          svg('people') + '<b>1 : 1</b><time>' + time(s.tick) + '</time>',
          'network'
        )
      : '<div class="plate tempo">' +
        iconBtn(
          'pause',
          a.paused ? 'Weiter · Leertaste' : 'Pause · Leertaste',
          a.paused ? 'play' : 'pause',
          a.paused ? 'active' : ''
        ) +
        iconBtn('speed:1', 'Schritt · einfache Zeit', 'play', !a.paused && a.speed === 1 ? 'active' : '') +
        iconBtn('speed:2', 'Trab · doppelte Zeit', 'faster', !a.paused && a.speed === 2 ? 'active' : '') +
        iconBtn('speed:4', 'Galopp · vierfache Zeit', 'fastest', !a.paused && a.speed === 4 ? 'active' : '') +
        '</div>') +
    (a.net ? '' : action('dialog:lan', 'Zweikampf', svg('people') + '<span>Duell</span>', 'plate lan')) +
    iconBtn('dialog:menu', 'Hofrat · Esc', 'crown', 'plate')
  )
}
function quest(a: App) {
  if (a.state.realm) return fiefQuest(a)
  const [name, goal, act] = objective(a),
    s = a.state
  const counter =
    s.next_wave > 0 && !s.raid && s.mode === 'campaign'
      ? action(
          'panel:goal',
          'Zeit bis zum Angriff',
          svg('sword') + time(s.next_wave - s.tick),
          'countdown' + (s.next_wave - s.tick < 300 ? ' danger' : '')
        )
      : ''
  const score = s.banners
    ? '<div class="banner-score">' +
      s.banners.posts
        .map((p, i) =>
          action(
            'banner:' + i,
            ['Nordbanner', 'Talbanner', 'Südbanner'][i],
            svg('mark') + ['N', 'M', 'S'][i],
            'flag side-' + (p.contested ? 'both' : (p.owner ?? 'none'))
          )
        )
        .join('') +
      '</div>'
    : ''
  if (!a.settings.tips) return iconBtn('panel:goal', 'Auftrag', 'mark', 'plate') + counter + score
  return (
    '<div class="plate mission ' +
    (s.raid ? 'urgent' : '') +
    '">' +
    action('panel:goal', 'Auftrag', symbol(s.raid ? 11 : 13), 'scroll') +
    '<div>' +
    action('panel:goal', 'Auftrag · ' + name, name, 'mission-name', false, '') +
    action(act, goal, '<span>' + goal + '</span>' + svg('right'), 'task', false, '') +
    '</div></div>' +
    counter +
    score
  )
}
function bar(a: App) {
  const active = a.tool
    ? a.tool === 'road'
      ? 'paths'
      : ['timber', 'stone', 'gate'].includes(a.tool)
        ? 'castle'
        : 'build'
    : a.panel
  return sections
    .map((p, i) => {
      const on =
        active === p ||
        (p === 'army' && active === 'squads') ||
        (p === 'ledger' && (active === 'journal' || active === 'guilds')) ||
        (p === 'castle' && active === 'wall')
      return action(
        'panel:' + p,
        labels[i],
        '<kbd>' + (i + 1) + '</kbd>' + symbol(pictures[i]) + '<span>' + labels[i] + '</span>',
        'category' + (on ? ' active' : ''),
        false,
        ''
      )
    })
    .join('')
}
function status(a: App) {
  if (a.net && a.status !== 'playing') {
    const text =
      a.status === 'closed'
        ? 'Der Briefwechsel ist abgerissen'
        : a.status === 'waiting'
          ? 'Warten auf den Gast'
          : a.status === 'paused'
            ? a.claimIn === 0
              ? 'Sieg beanspruchen'
              : 'Der Gegner fehlt · Waffenruhe'
            : 'Der Bote ist unterwegs'
    return action('dialog:match', text, svg('people') + '<b>' + text + '</b>' + svg('right'), 'banner')
  }
  if (a.following && !a.paused)
    return action(
      'unfollow',
      'Blick lösen',
      svg(
        a.following.who === 'person'
          ? 'people'
          : a.following.who === 'pilgrim'
            ? 'book'
            : a.following.who === 'wagon'
              ? 'mark'
              : 'shield'
      ) +
        '<b>' +
        (a.following.who === 'person'
          ? 'Bei ' + a.folk.name
          : a.following.who === 'pilgrim'
            ? 'Bei den Pilgern'
            : a.following.who === 'wagon'
              ? 'Beim Wagen'
              : 'Trupp ' + a.following.id) +
        '</b>' +
        svg('close'),
      'banner',
      false,
      'Freier Blick · F'
    )
  if (a.paused && !a.net) return action('pause', 'Weiter', svg('play') + '<b>Pause</b>', 'banner')
  const town = a.state.realm?.borough
  if (town && (town.short || town.cold) && a.panel !== 'ledger' && !a.state.raid) {
    const cry = town.short ? 'Die Speise ist knapp' : 'Die Stuben sind kalt'
    return action('panel:ledger', cry, goodIcon(town.short ? 4 : 0) + '<b>' + cry + '</b>' + svg('right'), 'banner')
  }
  return ''
}

export class Hud {
  private root = select('hud')
  private toast = select('toast')
  private tip = select('tip')
  private lastPanel = ''
  private lastDialog = ''
  private tipTimer = 0
  private toastTimer = 0
  private toFocus: HTMLElement | null = null
  private mini!: Minimap
  private readonly rose: Windrose
  private overlay: Overlay
  private tooltipOwner: HTMLElement | null = null
  constructor(private a: App) {
    this.root.innerHTML = `
      <div class="haze"></div>
      <div id="arrival"></div>
      <header id="head">
        <button id="title" class="plate" data-do="dialog:menu" aria-label="Hofrat" data-tip="Hofrat · Esc">
          <img src="./crest.svg" alt=""><span><b id="stronghold"></b><small id="realm"></small></span>
        </button>
        <div id="inventory" class="plate"></div>
        <div id="tempo"></div>
      </header>
      <aside id="quest"></aside>
      <aside id="herald" aria-live="polite"></aside>
      <div id="status"></div>
      <nav id="dock" class="plate" aria-label="Ämter"></nav>
      <section id="panel" class="plate" aria-label="Auswahl"></section>
      <div id="tools" class="plate"></div>
      <div id="map-box">
        <div class="compass"><canvas id="mini" aria-label="Übersichtskarte"></canvas><i id="north">N</i></div>
        ${windrose}
        <div class="map-keys">${iconBtn('zoom:in', 'Näher heran', 'plus')}${iconBtn('reset', 'Zum Burghof · Pos1', 'home')}${iconBtn('zoom:out', 'Weiter weg', 'minus')}</div>
      </div>
      <div id="aux"></div>
      <div id="shade"><section id="dialog" class="plate" aria-label="Hofrat" role="dialog" aria-modal="true"></section></div>`
    this.rose = new Windrose(a)
    this.overlay = new Overlay(select<HTMLCanvasElement>('markers'), a)
    this.root.addEventListener('click', e => {
      const el = (e.target as Element).closest<HTMLElement>('[data-do]')
      if (el && !el.hasAttribute('disabled')) {
        this.hideTip()
        void a.act(el.dataset.do!)
      } else if (e.target === select('shade')) a.dismiss()
    })
    this.root.addEventListener('submit', e => {
      e.preventDefault()
      if ((e.target as Element).id === 'name-form') void a.act('inscribe')
      if ((e.target as Element).id === 'letter-form') void a.exchange(select<HTMLInputElement>('letter-text').value)
      if ((e.target as Element).id === 'join-form') void a.join(select<HTMLInputElement>('join-code').value)
    })
    this.root.addEventListener('keydown', e => {
      if ((e.target as Element).id === 'inheritance' && e.key === 'Enter' && !e.isComposing && !e.repeat) {
        e.preventDefault()
        void a.act('enter')
      }
      if ((e.target as Element).id === 'land-number' && e.key === 'Enter' && !e.repeat)
        void a.act('explore:' + (e.target as HTMLInputElement).value.replace(/\s/g, ''))
    })
    this.root.addEventListener('input', e => {
      const element = e.target
      if (element instanceof HTMLInputElement && element.dataset.tune)
        a.balance(element.dataset.tune, element.valueAsNumber)
    })
    this.root.addEventListener('change', e => {
      const src = e.target as HTMLInputElement
      if (src.id === 'book-file' && src.files?.[0]) {
        void a.openBook(src.files[0])
        src.value = ''
      }
      if (src.id === 'letter-file' && src.files?.[0]) {
        void a.openPaper(src.files[0])
        src.value = ''
      }
    })
    this.root.addEventListener('pointerover', e => {
      if (e.pointerType === 'touch') return
      const el = (e.target as Element).closest<HTMLElement>('[data-tip]')
      if (el === this.tooltipOwner) return
      this.hideTip()
      if (!el) return
      this.tooltipOwner = el
      this.tipTimer = window.setTimeout(() => {
        if (!el.isConnected || !el.matches(':hover')) return
        this.tip.textContent = el.dataset.tip || ''
        this.tip.classList.add('visible')
        const r = el.getBoundingClientRect(),
          width = this.tip.offsetWidth,
          h = this.tip.offsetHeight
        this.tip.style.left = clamp(r.left + (r.width - width) / 2, 6, innerWidth - width - 6) + 'px'
        this.tip.style.top = clamp(r.top < h + 18 ? r.bottom + 10 : r.top - h - 10, 6, innerHeight - h - 6) + 'px'
      }, 380)
    })
    this.root.addEventListener('pointerout', e => {
      if (this.tooltipOwner && !this.tooltipOwner.contains(e.relatedTarget as Node | null)) this.hideTip()
    })
    this.root.addEventListener('scroll', () => this.hideTip(), true)
  }
  bind() {
    this.mini = new Minimap(select<HTMLCanvasElement>('mini'), this.a)
    this.draw()
  }
  private hideTip() {
    clearTimeout(this.tipTimer)
    this.tip.classList.remove('visible')
    this.tooltipOwner = null
  }
  notify(message: string, error = false) {
    this.toast.textContent = message
    this.toast.className = 'visible' + (error ? ' warning' : '')
    clearTimeout(this.toastTimer)
    this.toastTimer = window.setTimeout(
      () => {
        this.toast.className = ''
      },
      error ? 3900 : 2800
    )
  }
  draw() {
    const a = this.a
    this.root.classList.toggle('arrival', a.intro)
    patch(select('arrival'), a.intro ? arrival(a) : '')
    select('arrival').inert = !!a.modal
    this.root.classList.toggle('hidden', a.hidden && !a.modal)
    const s = a.state
    const name = landscapeName(s.land)
    const fortress = stronghold(s, a.side, a.nearbyCastle)
    if (select('stronghold').textContent !== fortress) {
      select('stronghold').textContent = fortress
      select('title').setAttribute('aria-label', fortress + ' · Hofrat')
      select('title').dataset.tip = fortress + ' · Hofrat · Esc'
    }
    patch(
      select('realm'),
      '<i></i>' +
        '<span class="land-name">' +
        name +
        '</span>' +
        ' <em>·</em> ' +
        (a.net
          ? a.side
            ? 'Rot'
            : 'Blau'
          : s.realm
            ? season(s, a.catalog.march!)
            : 'Tag ' + (1 + Math.floor(s.tick / 6000)))
    )
    patch(select('inventory'), inventory(a))
    patch(select('tempo'), pacing(a))
    patch(select('dock'), bar(a))
    patch(select('quest'), quest(a))
    patch(select('status'), status(a))
    patch(select('herald'), heraldBanner(a))
    patch(
      select('aux'),
      iconBtn('dialog:help', 'Rat des Burgvogts', 'help', 'plate') +
        iconBtn(
          'sound',
          a.settings.sound ? 'Klänge dämpfen' : 'Klänge wecken',
          a.settings.sound ? 'sound' : 'mute',
          'plate'
        ) +
        action(
          'panel:journal',
          'Meldungen',
          svg(a.night > 0.7 ? 'moon' : 'sun') + '<time>' + time(s.tick) + '</time>',
          'plate clock'
        )
    )
    const p = select('panel'),
      key =
        (a.panel || '') +
        (a.panel === 'goal'
          ? a.leaf +
            a.family +
            '/' +
            a.proposal +
            '/' +
            a.petitionHouse +
            (a.leaf === 'requests' ? a.state.realm?.wagons.map(w => w.quest.id).join('-') : '')
          : a.panel === 'place'
            ? a.placeIndex
            : '')
    this.root.classList.toggle('march', !!a.state.realm)
    p.className = 'plate p-' + (a.panel || '')
    patch(p, panel(a))
    if (this.lastPanel !== key) {
      p.scrollTop = 0
      this.lastPanel = key
    }
    patch(select('tools'), toolInfo(a))
    this.root.classList.toggle('has-panel', !!key)
    this.root.classList.toggle('has-tool', !!a.tool)
    const d = select('dialog'),
      shade = select('shade')
    const m = a.modal || ''
    if (!this.lastDialog && m) this.toFocus = document.activeElement as HTMLElement
    if (m || this.lastDialog) {
      patch(d, dialog(a))
      if (a.modal === 'map') drawChart(a)
      if (m !== this.lastDialog) {
        d.scrollTop = 0
        shade.classList.toggle('visible', !!m)
        if (m) {
          d.className = 'plate d-' + m
          const next =
            d.querySelector<HTMLInputElement>('#join-code,#castle-name') || d.querySelector<HTMLElement>('button')
          next?.focus({ preventScroll: true })
          if (next instanceof HTMLInputElement && next.id === 'castle-name') next.select()
        } else this.toFocus?.focus({ preventScroll: true })
        this.lastDialog = m
      }
    }
    const canvas = a.world.canvas
    canvas.className = a.tool ? 'placing' : a.ids.length ? 'moving' : ''
  }
  paint() {
    if (!this.a.hidden && !this.a.intro) {
      this.rose.draw()
      this.mini.draw()
      this.overlay.draw()
      select('north').textContent = this.a.side ? 'S' : 'N'
    }
    select('markers').hidden = this.a.hidden || this.a.intro
  }
}
