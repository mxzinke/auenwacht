import { stronghold } from './names'
import { windrose, Windrose } from './compass'
import { drawChart } from './cartography'
import { arrival } from './arrival'
import type { App } from '../app'
import { clamp, time } from '../state'
import { svg, iconBtn, action } from './icons'
import { panel } from './panels'
import { inventory, storeroom } from './stores'
import { toolInfo } from './build'
import { lindenDoor } from './linden'
import { counsel } from './counsel'
import { landNames, heraldBanner } from './herald'
import { Minimap, Overlay } from './field'
import { almanac, dial, Dial, seasonLine, today, yearOf } from './calendar'
import { dock, doorOf, relevant } from './doors'
import { envelope, matters } from './post'

const source = new WeakMap<HTMLElement, string>()
const template = document.createElement('template')
// Keep focus, scroll positions and the captured button when a price or a
// countdown changes between pointerdown and pointerup.
// A tip or meter that comes or goes above a button must not shift the button
// out of place, so look a few nodes ahead before replacing anything.
const fits = (current: Node, fresh: Node) =>
  current.nodeName === fresh.nodeName &&
  (!(current instanceof Element) || current.getAttribute('data-do') === (fresh as Element).getAttribute('data-do'))
const twin = (current: Node, fresh: Node) =>
  current instanceof Element && fits(current, fresh) && current.className === (fresh as Element).className
function ahead(nodes: NodeListOf<ChildNode>, from: number, fresh: Node) {
  for (let j = from; j < Math.min(nodes.length, from + 6); j++) if (twin(nodes[j], fresh)) return j
  return -1
}
function reconcile(parent: Node, desired: Node) {
  for (let i = 0; i < desired.childNodes.length; i++) {
    let current = parent.childNodes[i]
    const fresh = desired.childNodes[i]
    if (current && !fits(current, fresh)) {
      const gone = ahead(parent.childNodes, i + 1, fresh)
      if (gone > 0) {
        for (let j = i; j < gone; j++) parent.childNodes[i].remove()
        current = parent.childNodes[i]
      } else if (ahead(desired.childNodes, i + 1, current) > 0) {
        parent.insertBefore(fresh.cloneNode(true), current)
        continue
      }
    }
    if (!current) parent.appendChild(fresh.cloneNode(true))
    else if (current.nodeName !== fresh.nodeName) current.replaceWith(fresh.cloneNode(true))
    else if (current instanceof Element && fresh instanceof Element) {
      if (current.isEqualNode(fresh)) continue
      if (
        current.getAttribute('data-do') !== fresh.getAttribute('data-do') ||
        current.getAttribute('data-fold') !== fresh.getAttribute('data-fold')
      ) {
        current.replaceWith(fresh.cloneNode(true))
        continue
      }
      if (current instanceof HTMLDetailsElement && current.open) fresh.setAttribute('open', '')
      for (const k of current.getAttributeNames()) if (!fresh.hasAttribute(k)) current.removeAttribute(k)
      for (const attr of fresh.attributes)
        if (current.getAttribute(attr.name) !== attr.value) current.setAttribute(attr.name, attr.value)
      reconcile(current, fresh)
    } else if (current.nodeValue !== fresh.nodeValue) current.nodeValue = fresh.nodeValue
  }
  while (parent.childNodes.length > desired.childNodes.length) parent.lastChild!.remove()
}
function patch(el: HTMLElement, html: string) {
  if (source.get(el) === html) return
  source.set(el, html)
  template.innerHTML = html
  reconcile(el, template.content)
}
const select = <T extends HTMLElement = HTMLElement>(id: string) => document.getElementById(id) as T

function pacing(a: App) {
  if (a.net)
    return action('dialog:match', 'Zweikampf', svg('people') + '<time>' + time(a.state.tick) + '</time>', 'network')
  return (
    lindenDoor(a) +
    iconBtn(
      'pause',
      a.paused ? 'Weiter · Leertaste' : 'Anhalten · Leertaste',
      a.paused ? 'play' : 'pause',
      a.paused ? 'active' : ''
    ) +
    action(
      'pace',
      'Tempo ' + a.speed + '-fach',
      '<b>' + a.speed + '×</b>',
      'icon-button pace' + (a.speed > 1 ? ' active' : ''),
      false,
      ['', 'Schritt', 'Trab', '', 'Galopp'][a.speed] + ' · Antippen für mehr'
    )
  )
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
  if (a.paused && !a.net) return action('pause', 'Weiter', svg('play') + '<b>Die Zeit ruht</b>', 'banner')
  return ''
}

/** On a narrow page the map is larger than its frame. Open it at the castle. */
function centreHome(d: HTMLElement) {
  const frame = d.querySelector<HTMLElement>('.atlas-frame')!,
    home = d.querySelector<HTMLElement>('.atlas [data-do="home"]')
  if (home) frame.scrollLeft = home.offsetLeft - frame.clientWidth / 2
  if (home) frame.scrollTop = home.offsetTop - frame.clientHeight / 2
}

export class Hud {
  private root = select('hud')
  private toast = select('toast')
  private tip = select('tip')
  private lastPanel = ''
  private lastDialog = ''
  private pages?: typeof import('./dialogs')
  private opening = false
  /** Fetched early, so that the first letter opens at once and an update of
   * the offline copy cannot take the pages away from a running game. */
  openPages() {
    if (this.opening || this.pages) return
    this.opening = true
    import('./dialogs').then(
      pages => {
        this.pages = pages
        this.opening = false
        if (this.a.modal) {
          this.lastDialog = ''
          this.draw()
        }
      },
      () => {
        this.opening = false
        this.notify('Die Seite konnte nicht geöffnet werden.', true)
      }
    )
  }
  private tipTimer = 0
  private toastTimer = 0
  private toFocus: HTMLElement | null = null
  private mini!: Minimap
  private readonly rose: Windrose
  private overlay: Overlay
  private tooltipOwner: HTMLElement | null = null
  private dial = new Dial()
  private held: number[] = []
  private counted = -1
  constructor(private a: App) {
    this.root.innerHTML = `
      <div class="haze"></div>
      <div id="arrival"></div>
      <header id="head">
        <button id="title" data-do="door:court" aria-label="Hof">
          <img src="./crest.svg" alt=""><span><b id="stronghold"></b><small id="realm"></small></span>
        </button>
        <div id="inventory" class="glass"></div>
        <div id="clock">
          <button id="date" data-do="almanac" aria-expanded="false">${dial}<span id="day"></span></button>
          <div id="tempo"></div>
          ${iconBtn('dialog:menu', 'Menü · Esc', 'crown', 'crown')}
        </div>
      </header>
      <div id="almanac" class="glass"></div>
      <div id="stores" class="glass" aria-label="Weitere Vorräte"></div>
      <div id="gains" aria-hidden="true"></div>
      <aside id="quest"></aside>
      <aside id="herald" aria-live="polite"></aside>
      <div id="status"></div>
      <div id="post"></div>
      <nav id="dock" class="glass" aria-label="Eure Ämter"></nav>
      <section id="panel" class="glass" aria-label="Auswahl"></section>
      <div id="tools" class="glass"></div>
      <div id="map-box">
        <canvas id="mini" aria-label="Übersichtskarte"></canvas>
        ${windrose}
        ${iconBtn('chart', 'Kärtchen ein- und ausklappen', 'expand', 'fold')}
        <div class="map-keys">${iconBtn('zoom:in', 'Näher heran', 'plus')}${iconBtn('zoom:out', 'Weiter weg', 'minus')}</div>
      </div>
      <div id="shade"><section id="dialog" aria-label="Menü" role="dialog" aria-modal="true"></section></div>`
    this.rose = new Windrose(a)
    this.overlay = new Overlay(select<HTMLCanvasElement>('markers'), a)
    let held = false
    this.root.addEventListener('click', e => {
      // A synthesized click after a long touch must never issue an order.
      if (held && e.detail) {
        e.preventDefault()
        held = false
        return
      }
      const explain = (e.target as Element).closest<HTMLElement>('.explain')
      if (explain) {
        this.showTip(explain)
        return
      }
      const el = (e.target as Element).closest<HTMLElement>('[data-do]')
      if (el && !el.hasAttribute('disabled')) {
        this.hideTip()
        void a.act(el.dataset.do!)
      } else if (a.almanac && !(e.target as Element).closest('#almanac')) void a.act('almanac')
      else if (a.stores && !(e.target as Element).closest('#stores')) void a.act('stores')
      else if (e.target === select('shade')) a.dismiss()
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
    const owner = (e: Event) => (e.target as Element).closest<HTMLElement>('[data-tip]')
    this.root.addEventListener('pointerover', e => {
      if (e.pointerType === 'touch') return
      const el = owner(e)
      if (el === this.tooltipOwner) return
      this.hideTip()
      if (!el) return
      this.tooltipOwner = el
      this.tipTimer = window.setTimeout(() => {
        if (el.matches(':hover')) this.showTip(el)
      }, 380)
    })
    this.root.addEventListener('pointerout', e => {
      if (
        e.pointerType !== 'touch' &&
        this.tooltipOwner &&
        !this.tooltipOwner.contains(e.relatedTarget as Node | null)
      )
        this.hideTip()
    })
    document.addEventListener(
      'pointerdown',
      e => {
        held = false
        this.hideTip()
        if (e.pointerType !== 'touch' || !e.isPrimary || !this.root.contains(e.target as Node)) return
        const el = owner(e)
        if (!el) return
        this.tipTimer = window.setTimeout(() => {
          held = true
          this.showTip(el)
        }, 480)
      },
      true
    )
    document.addEventListener(
      'pointerup',
      e => {
        if (!held && e.pointerType === 'touch') clearTimeout(this.tipTimer)
      },
      true
    )
    this.root.addEventListener('pointercancel', () => this.hideTip())
    this.root.addEventListener('contextmenu', e => {
      if (owner(e) && a.touch) e.preventDefault()
    })
    this.root.addEventListener('focusin', e => {
      const el = owner(e)
      if (el && el.matches(':focus-visible') && el.matches('.explain')) this.showTip(el)
    })
    this.root.addEventListener('focusout', () => {
      if (!held) this.hideTip()
    })
    this.root.addEventListener(
      'scroll',
      () => {
        this.hideTip()
        this.brink()
      },
      true
    )
    // A locked button takes no click. A tap on it tells what is missing.
    document.addEventListener(
      'pointerup',
      e => {
        if (e.pointerType !== 'touch' || held) return
        const el = document
          .elementsFromPoint(e.clientX, e.clientY)[0]
          ?.closest<HTMLElement>('button[disabled][data-tip]')
        if (el && this.root.contains(el)) this.showTip(el)
      },
      true
    )
  }
  private showTip(el: HTMLElement) {
    this.hideTip()
    if (!el.isConnected || !el.dataset.tip) return
    this.tooltipOwner = el
    this.tip.textContent = el.dataset.tip
    this.tip.classList.add('visible')
    const r = el.getBoundingClientRect(),
      width = this.tip.offsetWidth,
      h = this.tip.offsetHeight
    this.tip.style.left = clamp(r.left + (r.width - width) / 2, 6, innerWidth - width - 6) + 'px'
    this.tip.style.top = clamp(r.top < h + 18 ? r.bottom + 10 : r.top - h - 10, 6, innerHeight - h - 6) + 'px'
    this.tipTimer = window.setTimeout(() => this.hideTip(), Math.max(5000, el.dataset.tip.length * 70))
  }
  async bind() {
    this.counted = -1
    this.mini = new Minimap(select<HTMLCanvasElement>('mini'), this.a)
    await this.mini.paintBase()
    this.draw()
  }
  /** The shelf fades out on the side where more houses are waiting. */
  private brink() {
    const shelf = this.root.querySelector<HTMLElement>('#panel .shelf')
    if (!shelf) return
    const rest = shelf.scrollWidth - shelf.clientWidth - shelf.scrollLeft
    shelf.classList.toggle('more-after', rest > 6)
    shelf.classList.toggle('more-before', shelf.scrollLeft > 6)
  }
  private hideTip() {
    clearTimeout(this.tipTimer)
    this.tip.classList.remove('visible')
    this.tooltipOwner = null
  }
  /** Nothing is being said right now. Mere reminders wait for that. */
  get silent() {
    return !this.toast.classList.contains('visible')
  }
  notify(message: string, error = false) {
    this.toast.replaceChildren()
    const mark = document.createElement('span')
    mark.innerHTML = svg(error ? 'info' : 'check')
    this.toast.append(mark, message)
    this.toast.className = 'visible' + (error ? ' warning' : '')
    clearTimeout(this.toastTimer)
    this.toastTimer = window.setTimeout(
      () => {
        this.toast.className = ''
      },
      error ? 3900 : 2800
    )
  }
  /** A small number rises beside each good that has just arrived. */
  private gains() {
    const a = this.a,
      now = [...a.town.stock, a.town.residents]
    const step = a.state.tick - this.counted
    // Never report a restored book or another castle as a delivery.
    if (this.counted >= 0 && step > 0 && step < 400 && !a.intro && !a.modal)
      now.forEach((n, i) => {
        const more = n - (this.held[i] ?? 0)
        const seat =
          more > 0 && this.root.querySelector<HTMLElement>(i < a.town.stock.length ? '.stock.g' + i : '.residents')
        if (!seat) return
        const r = seat.getBoundingClientRect(),
          el = document.createElement('b')
        el.textContent = '+' + more
        el.style.left = r.left + r.width / 2 + 'px'
        el.style.top = r.bottom + 'px'
        el.onanimationend = () => el.remove()
        const box = select('gains')
        box.querySelector('[data-good="' + i + '"]')?.remove()
        el.dataset.good = String(i)
        box.append(el)
      })
    this.held = now
    this.counted = a.state.tick
  }
  /** New places open quietly and glow until they are visited once. */
  private open() {
    const a = this.a,
      here = doorOf(a)
    for (const d of relevant(a))
      if (!a.desk.doors.includes(d)) {
        a.desk.doors.push(d)
        if (a.greeted) a.fresh.add(d)
      }
    if (here) {
      a.fresh.delete(here)
      if (!a.desk.doors.includes(here)) a.desk.doors.push(here)
    }
    a.greeted = true
  }
  draw() {
    const a = this.a
    this.root.classList.toggle('arrival', a.intro)
    this.root.classList.toggle('touch', a.touch)
    this.root.classList.toggle('collapsed', !a.chartOpen)
    patch(select('arrival'), a.intro ? arrival(a) : '')
    if (select('arrival').inert !== !!a.modal) select('arrival').inert = !!a.modal
    this.root.classList.toggle('hidden', a.hidden && !a.modal)
    if (!a.intro) this.open()
    this.root.querySelector('.crown')!.classList.toggle('tidings', a.edition.ready && !a.net)
    a.sort(matters(a))
    this.root.classList.toggle('frosted', a.settings.quality === 'high' || a.settings.quality === 'royal')
    const s = a.state
    const fortress = stronghold(s, a.side, a.nearbyCastle)
    if (select('stronghold').textContent !== fortress) select('stronghold').textContent = fortress
    patch(select('realm'), a.net ? (a.side ? 'Rot' : 'Blau') : (s.realm?.standing.name ?? landNames[s.land]))
    patch(select('inventory'), inventory(a))
    const day = today(s.tick, yearOf(a))
    patch(
      select('day'),
      '<time>' +
        day.text.replace(/ (\d+)$/, '<i> $1</i>').replace(/([A-Z][a-z]{2})([a-z]{3,})/, '$1<i>$2</i><s>.</s>') +
        '</time><small>' +
        seasonLine(day) +
        '</small>'
    )
    if (select('date').ariaExpanded !== String(a.almanac)) select('date').ariaExpanded = String(a.almanac)
    patch(select('almanac'), a.almanac ? almanac(a) : '')
    patch(select('stores'), storeroom(a))
    if (select('stores').hidden !== (!a.stores || !s.realm)) select('stores').hidden = !a.stores || !s.realm
    patch(select('tempo'), pacing(a))
    patch(select('dock'), dock(a))
    patch(select('quest'), counsel(a))
    patch(select('status'), status(a))
    patch(select('post'), envelope(a))
    patch(select('herald'), heraldBanner(a))
    this.gains()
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
    if (p.className !== 'glass p-' + (a.panel || '')) p.className = 'glass p-' + (a.panel || '')
    patch(p, panel(a))
    if (this.lastPanel !== key) {
      this.hideTip()
      p.scrollTop = 0
      this.lastPanel = key
    }
    patch(select('tools'), toolInfo(a))
    if (a.panel === 'build') this.brink()
    this.root.classList.toggle('has-panel', !!key)
    this.root.classList.toggle('has-tool', !!a.tool)
    this.root.classList.toggle('building', a.panel === 'build' || !!a.tool)
    const d = select('dialog'),
      shade = select('shade')
    const m = a.modal || ''
    if (!this.lastDialog && m && !shade.classList.contains('visible'))
      this.toFocus = document.activeElement as HTMLElement
    if (m || this.lastDialog) {
      if (m && !this.pages) this.openPages()
      patch(
        d,
        m
          ? (this.pages?.dialog(a) ??
              '<p role="status">Die Seite wird aufgeschlagen …</p>' +
                iconBtn('dismiss', 'Schließen', 'close', 'tiny'))
          : ''
      )
      if (a.modal === 'map' && this.pages) drawChart(a)
      if (m !== this.lastDialog) {
        this.hideTip()
        d.scrollTop = 0
        shade.classList.toggle('visible', !!m)
        if (m) {
          // A letter is laid on the table, every other page is a plain sheet.
          d.className = 'd-' + m
          if (m === 'map' && this.pages) centreHome(d)
          const next =
            d.querySelector<HTMLInputElement>('#join-code,#castle-name,[data-focus]') ||
            d.querySelector<HTMLElement>('button:not(.tiny, .quiet, :disabled)') ||
            d.querySelector<HTMLElement>('button')
          next?.focus({ preventScroll: true })
          if (next instanceof HTMLInputElement && next.id === 'castle-name') next.select()
        } else this.toFocus?.focus({ preventScroll: true })
        this.lastDialog = m
      }
    }
    const canvas = a.world.canvas
    const cursor = a.tool ? 'placing' : a.ids.length ? 'moving' : ''
    if (canvas.className !== cursor) canvas.className = cursor
  }
  private mark() {
    if (this.a.hidden || this.a.intro) this.a.world.chalk()
    else this.overlay.draw()
  }
  paint() {
    // The marks belong to the picture, so the world asks for them once its camera stands.
    this.a.world.marks.sketch ??= () => this.mark()
    if (!this.a.hidden && !this.a.intro) {
      this.root.classList.toggle('voiced', performance.now() < this.a.vogt.speakingUntil)
      this.rose.draw()
      this.mini.draw()
      this.dial.draw(this.a)
    }
    const markers = select('markers'),
      hidden = this.a.hidden || this.a.intro
    if (markers.hidden !== hidden) markers.hidden = hidden
  }
}
