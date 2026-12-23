import './folk.css'
import durations from '../voices.json'
import type { App } from '../app'
import { clamp, dist, type Point, type State } from '../state'
import { escape } from '../ui/icons'
import { identify, mood, occasions, type Person } from './identity'
import { choose, type Line } from './lines'
import { Group, groupOf, ownerOf, type Mime, type Presence } from './roster'
import { kinds } from '../world/fauna'

const manner: Record<string, Mime[]> = {
  cheerful: ['wave', 'laugh', 'talk'],
  proud: ['hips', 'talk'],
  dry: ['shrug', 'talk', 'hips'],
  sly: ['think', 'talk'],
  grumpy: ['hips', 'scold'],
  annoyed: ['scold', 'hips'],
  worried: ['shrug', 'think'],
  solemn: ['bow', 'think'],
  urgent: ['scold'],
  warm: ['talk', 'wave'],
  calm: ['talk', 'think'],
  amused: ['laugh', 'shrug'],
  tired: ['shrug'],
}
/** They wait this long for an answer before they walk on, in milliseconds. */
const farewell = 3400
const animals: Record<number, string[]> = {
  [Group.hen]: ['Gack!', 'Gagack?', 'Bock, bock.', 'Gack. Ei? Nein.'],
  [Group.dog]: ['Wuff!', 'Wuff, wuff!', 'Hechel.', 'Wuff? Wurst?'],
}
const beasts: Partial<Record<(typeof kinds)[number], string[]>> = {
  cow: ['Muh.', 'Muuuh!', 'Muh? Gras.'],
  heifer: ['Muh!', 'Mmmh?'],
  sheep: ['Mäh.', 'Mähäh!', 'Mäh. Mäh? Mäh.'],
  blackSheep: ['Bäh.', 'Bäh! Immer ich.'],
  goat: ['Meck!', 'Meck, meck. Schmeckt.'],
  pig: ['Grunz.', 'Oink?', 'Grunz. Schlamm. Schön.'],
  dog: animals[Group.dog],
  cat: ['Miau.', 'Prrr.', 'Miau? Nein.'],
  rooster: ['Kikeriki!', 'Kikeriki? Zu früh.'],
  goose: ['Schnatter!', 'Fauch!'],
  stag: ['Schnaub.', 'Röhr? Nein, heute nicht.', 'Schnaub. Weitergehen.'],
  doe: ['Fiep.', 'Fiep? Raschel?', 'Fiep. Ich war nie hier.'],
}
const cries = (key: number) => {
  const group = groupOf(key)
  if (group !== Group.beast && group !== Group.hen) return animals[group]
  return beasts[kinds[Math.floor(ownerOf(key) / 1000)]] ?? animals[Group.hen]
}

/** Talking to the people of the valley: who is under the finger, what they
 * say, and the small card beside them. Nothing in here changes the rules. */
export class Parley {
  private readonly root = document.createElement('div')
  private readonly bubble: HTMLElement
  private readonly card: HTMLElement
  private person?: Person
  private key = 0
  private spoken = 0
  private leaves = 0
  private then?: { at: number; mime: Mime }
  private patience = { key: 0, clicks: 0, at: 0 }
  private pointer?: Point
  private looked?: Point
  private glance = 0
  private victory = -1e9
  private pride = -1e9
  private last?: { raid: boolean; attack: boolean; rank: number; scene: number; wins: number }
  constructor(private a: App) {
    this.root.id = 'folk'
    this.root.innerHTML = `<div class="speech" role="status" aria-live="polite" hidden><p></p></div><div class="villager" hidden></div>`
    ;[this.bubble, this.card] = this.root.children as unknown as [HTMLElement, HTMLElement]
    document.getElementById('hud')!.before(this.root)
    this.card.addEventListener('click', e => {
      const act = (e.target as Element).closest<HTMLElement>('[data-do]')?.dataset.do
      if (act) void a.act(act)
    })
  }
  private get land() {
    const { state, catalog, side, homeName, night } = this.a
    return { state, march: catalog.march, side, homeName, night }
  }
  /** Distance in pixels between the pointer and a drawn person, their size,
   * and the spot on their body nearest to the pointer. */
  private reach(p: Presence, x: number, y: number) {
    const w = this.a.world
    const [ax, ay] = w.screen([p.x, p.z], 0, p.y),
      [bx, by] = w.screen([p.x, p.z], p.height, p.y)
    const dx = bx - ax,
      dy = by - ay,
      size = Math.hypot(dx, dy)
    const f = clamp(((x - ax) * dx + (y - ay) * dy) / Math.max(1, size * size))
    const d = Math.hypot(x - ax - dx * f, y - ay - dy * f) - size * 0.17
    return [d, size, ax + dx * f, ay + dy * f]
  }
  at(x: number, y: number, touch: boolean): Presence | undefined {
    const w = this.a.world,
      { list, size } = w.people.roster
    let wall = -1,
      best: Presence | undefined,
      closest = 1e9
    for (let i = 0; i < size; i++) {
      const p = list[i]
      if (!w.facing([p.x, p.z])) continue
      const [d, height, bx, by] = this.reach(p, x, y)
      if (height < (touch ? 9 : 7)) continue
      // A house keeps its clicks unless the finger is right on somebody.
      const wide = touch ? 21 : 9
      if (d > Math.min(wide, height * 0.9) || d >= closest) continue
      // Only look for walls once there is somebody to look for.
      if (wall < 0) wall = w.obstacle(x, y)
      const slack = wall < Infinity ? (touch ? 13 : 3) : wide
      if (d > slack) continue
      const away = w.camera.position.distanceTo(w.probe(p.x, p.y + p.height * 0.5, p.z))
      // A finger is wide: beside somebody in plain sight still means them.
      if (wall < away - 0.75 && (!touch || w.obstacle(bx, by) < away - 0.75)) continue
      closest = d
      best = p
    }
    return best
  }
  /** Remember the pointer. People move, so the search runs with the picture. */
  hover(at?: Point) {
    this.pointer = at
  }
  close() {
    this.person = undefined
    this.key = 0
    this.a.world.people.humans.focus = 0
    this.conceal()
  }
  greet(p: Presence, compact = false) {
    const { a } = this,
      { people } = a.world,
      group = groupOf(p.key),
      now = performance.now()
    if (this.patience.key !== p.key || now - this.patience.at > 26000)
      this.patience = { key: p.key, clicks: 0, at: now }
    this.patience.at = now
    const clicks = ++this.patience.clicks
    this.key = p.key
    this.then = undefined
    const sounds = cries(p.key)
    if (sounds) {
      people.roster.stop(p.key, people.clock, group === Group.hen ? 1.1 : 2.6, 'hop')
      this.person = undefined
      this.card.hidden = true
      a.voice(group === Group.hen ? 'hen' : group === Group.dog ? 'dog' : kinds[Math.floor(ownerOf(p.key) / 1000)], [
        p.x,
        p.z,
      ])
      this.say(sounds[(clicks - 1) % sounds.length], 2400)
      this.frame()
      return
    }
    const land = this.land
    const person = (this.person = identify(p.key, p.look, land))
    people.humans.focus = p.key
    const line = choose(person.voice, person.craft, this.occasions(person, [p.x, p.z]), clicks)
    const span = Math.max(
      1500 + line.text.split(' ').length * 330,
      1000 * ((durations as Record<string, number>)[line.id] ?? 0) + 120
    )
    this.perform(person, line, clicks, span)
    this.say(line.text, span)
    a.voice(line.id, [p.x, p.z])
    this.introduce(person, compact)
    // Take the right place at once, before anything is painted.
    this.frame()
  }
  private occasions(p: Person, at?: [number, number]) {
    const now = performance.now(),
      land = this.a.world.landscape
    return occasions(
      p,
      this.land,
      now - this.victory < 150000,
      now - this.pride < 240000,
      (land.air?.rain ?? 0) > 0.15,
      this.a.world.climate.depth > 0.1,
      at
    )
  }
  private perform(p: Person, line: Line, clicks: number, span: number) {
    const { people } = this.a.world,
      group = groupOf(p.key)
    const list = manner[line.mood] ?? ['talk']
    let mime = list[clicks % list.length]
    const greeting: Mime = p.age === 'child' ? 'hop' : group === Group.soldier ? 'salute' : p.foe ? 'scold' : 'bow'
    const first = clicks === 1
    if (p.age === 'child' && mime === 'scold') mime = 'hips'
    const unit = group === Group.soldier ? this.a.state.squads.find(u => u.id === ownerOf(p.key)) : undefined
    const g = people.roster.stop(p.key, people.clock, (span + farewell) / 1000 + 0.6, first ? greeting : mime)
    if (!g) return
    // Nobody leaves the ranks, a wagon or their own wedding for a chat.
    const marching = !!unit && (unit.path.length > 0 || !!unit.target || !!unit.entrance || unit.kind === 'rider')
    g.busy = marching || group === Group.driver || group === Group.knight || group === Group.couple
    if (p.age === 'child' && first && !g.approach) g.approach = 1.15
    if (first) this.then = { at: people.clock + 1.15, mime }
    if (clicks > 6 && clicks % 3 === 1 && !g.busy) this.then = { at: people.clock + 1.4, mime: 'away' }
  }
  private say(text: string, span: number) {
    const p = this.bubble.firstElementChild!
    p.replaceChildren(
      ...text.split(' ').map((word, i) => {
        const el = document.createElement('span')
        el.textContent = word + ' '
        el.style.animationDelay = i * 0.055 + 's'
        return el
      })
    )
    this.bubble.hidden = false
    this.bubble.classList.remove('leaving')
    this.bubble.classList.toggle('tiny', text.length < 16)
    this.spoken = performance.now() + span + 700
    this.leaves = this.spoken + farewell
  }
  private introduce(p: Person, compact: boolean) {
    const { text, action } = mood(p, this.land)
    const line = [p.trade + ', ' + p.trait, p.kin].filter(Boolean).join(' · ')
    this.card.innerHTML =
      `<b>${escape(p.name)}</b><small>${escape(line)}</small><q>${escape(text)}</q>` +
      (action && !compact ? `<button data-do="${escape(action.act)}">${escape(action.label)}</button>` : '')
    this.card.hidden = false
    this.card.classList.remove('leaving')
  }
  /** Name and place of somebody the camera accompanies. */
  get name() {
    return escape(this.person?.name ?? '')
  }
  get current() {
    return this.key
  }
  watch(s: State) {
    const attack = !!s.realm?.attack && s.realm.attack.arrives <= s.tick
    const raid = s.raid || attack || s.realm?.feuds?.current?.stage === 'marching'
    const rank = s.towns[this.a.side].buildings.reduce((n, b) => n + (b?.kind === 'castle' ? b.rank + 1 : 0), 0)
    const wins = s.realm ? s.realm.rescued + (s.realm.feuds?.foes.reduce((n, f) => n + f.beaten, 0) ?? 0) : 0
    const old = this.last
    const owner = this.a.world
    if (old && old.scene === owner.scene.id) {
      // Nobody cheers over an empty pantry.
      if (old.raid && !raid && s.winner === null && (!s.realm || wins > old.wins)) {
        this.victory = performance.now()
        owner.people.cheering = owner.people.clock + 9
      }
      if (rank > old.rank) {
        this.pride = performance.now()
        owner.people.cheering = owner.people.clock + 5
      }
    } else if (old) this.close()
    this.last = { raid, attack, rank, scene: owner.scene.id, wins }
  }
  /** Already hidden elements stay untouched, or every picture would ask
   * the browser for a new style. */
  private conceal() {
    if (!this.bubble.hidden) this.bubble.hidden = true
    if (!this.card.hidden) this.card.hidden = true
  }
  /** Runs after the world has been painted, so the parchment sticks to the head. */
  frame() {
    const { a } = this,
      w = a.world,
      now = performance.now(),
      { people } = w
    const idle = !a.tool && !a.box && !a.modal && !a.intro && !a.hidden && !w.canvas.dataset.drag
    if (this.pointer !== this.looked || now - this.glance > 140) {
      this.looked = this.pointer
      this.glance = now
      const over = this.pointer && idle && !a.ids.length ? this.at(...this.pointer, false) : undefined
      people.hovered = over?.key ?? 0
      if (over) w.canvas.dataset.folk = '1'
      else delete w.canvas.dataset.folk
    }
    if (this.then && people.clock > this.then.at) {
      const g = people.roster.guest(this.key)
      if (g) {
        if (this.then.mime === 'away') g.away = true
        g.mime = this.then.mime
        g.since = people.clock
      }
      this.then = undefined
    }
    const following = a.following?.who === 'person'
    if (this.key && this.person && this.card.matches(':hover')) {
      const g = people.roster.guest(this.key)
      this.leaves = Math.max(this.leaves, now + 1200)
      if (g) g.until = Math.max(g.until, people.clock + 1)
    }
    if (!this.key || (now > this.leaves && !following) || a.intro || a.modal || a.hidden) {
      people.speaker = following ? this.key : 0
      this.conceal()
      if (now > this.leaves && !following) this.key = 0
      return
    }
    const p = people.roster.find(this.key)
    const [fx, fy] = p ? w.screen([p.x, p.z], 0, p.y) : [0, 0]
    if (!p || !w.facing([p.x, p.z]) || fx < 0 || fx > innerWidth || fy < 70 || fy > innerHeight + 30) {
      this.conceal()
      return
    }
    people.speaker = now < this.leaves ? this.key : 0
    // On a telephone held sideways the dock stands at the right.
    const dock = innerHeight > 480 ? 104 : 8
    this.bubble.hidden = now > this.spoken
    this.bubble.classList.toggle('leaving', now > this.spoken - 420)
    this.card.hidden = !this.person || now > this.leaves
    this.card.classList.toggle('leaving', now > this.leaves - 420)
    if (!this.bubble.hidden) {
      const [x, y] = w.screen([p.x, p.z], p.height * 1.07, p.y)
      const half = this.bubble.offsetWidth / 2,
        h = this.bubble.offsetHeight + 15
      const bx = clamp(x, half + 8, innerWidth - half - 8),
        by = Math.max(h + (dock > 8 ? 74 : 52), y)
      this.bubble.style.transform = `translate(${bx - half}px,${by - h}px)`
      this.bubble.style.setProperty('--tail', clamp(x - bx + half, 24, half * 2 - 24) + 'px')
    }
    if (!this.card.hidden) {
      const half = this.card.offsetWidth / 2,
        h = this.card.offsetHeight
      this.card.style.transform = `translate(${clamp(fx - half, 8, innerWidth - half * 2 - 8)}px,${clamp(fy + 17, 8, innerHeight - h - dock)}px)`
    }
  }
  /** Where the followed person is right now. */
  whereabouts(key: number): Point | undefined {
    const p = this.a.world.people.roster.find(key)
    return p && [p.x, p.z]
  }
  near(at: Point) {
    const v = this.a.world.view
    return dist(at, [v.x, v.z])
  }
}
