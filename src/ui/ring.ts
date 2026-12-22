import type { App } from '../app'
import { estimate, type Estimate } from '../engine'
import { dist, type Command, type Point } from '../state'
import { action, art, cost, escape, goods, iconBtn, svg } from './icons'

/** The town wall. The master builder proposes a ring at once. Whoever wants
 * another line clicks from corner to corner and back to the first. */
export class Girdle {
  stone = false
  /** Corners of a line drawn by hand, or nothing while the proposal stands. */
  corners: Point[] | undefined
  closed = false
  plan: Estimate | undefined
  issue = ''
  /** Where the line cannot stand. */
  spot: Point | undefined
  private asked = ''
  constructor(private a: App) {}

  reset() {
    this.corners = this.plan = undefined
    this.closed = false
    this.spot = undefined
    this.issue = this.asked = ''
  }
  get busy() {
    return !!this.a.town.survey?.stakes.length
  }
  private order(): Command | undefined {
    if (this.corners && !this.closed) return
    return { type: 'ring', points: this.corners ?? [], kind: this.stone ? 'stone' : 'timber' }
  }
  /** Asks the rules again whenever the line or the town has changed. */
  frame() {
    const a = this.a
    const order = this.busy ? undefined : this.order()
    const { walls, buildings } = a.town
    const key = order ? [this.stone, order.type, this.corners, walls.length, buildings.length].join(':') : ''
    if (key === this.asked) return
    this.asked = key
    this.plan = this.spot = undefined
    this.issue = ''
    if (!order) return
    const settle = (plan: Estimate | undefined, issue: string) => {
      if (this.asked !== key) return
      this.plan = plan
      const at = / @(-?[\d.]+),(-?[\d.]+)$/.exec(issue)
      this.spot = at ? [Number(at[1]), Number(at[2])] : undefined
      this.issue = at ? issue.slice(0, at.index) : issue
      a.hud.draw()
    }
    void estimate(a.state, a.side, order).then(
      plan => settle(plan, ''),
      reason => settle(undefined, String(reason instanceof Error ? reason.message : reason))
    )
  }
  /** Is the pointer back at the first corner? */
  home(p: Point) {
    return !!this.corners && this.corners.length > 2 && dist(p, this.corners[0]) < 1.6
  }
  touch(p: Point) {
    if (!this.corners || this.closed || this.busy) return
    if (this.home(p)) this.closed = true
    else if (!this.corners.length || dist(p, this.corners.at(-1)!) >= 1.4) this.corners.push(p)
    this.a.hud.draw()
  }
  /** One step back. Returns whether there was one. */
  undo() {
    if (!this.corners) return false
    if (this.closed) this.closed = false
    else if (this.corners.length) this.corners.pop()
    else this.corners = undefined
    return true
  }
  async act(what: string) {
    const a = this.a
    if (what === 'timber' || what === 'stone') this.stone = what === 'stone'
    else if (what === 'draw') {
      this.reset()
      this.corners = []
    } else if (what === 'propose') this.reset()
    else if (what === 'close') this.closed = true
    else if (what === 'open') this.closed = false
    else if (what === 'halt') await a.command({ type: 'halt' })
    else if (what === 'build') {
      const order = this.order()
      if (order && (await a.command(order))) this.reset()
    }
  }
  bar() {
    const a = this.a
    const close = iconBtn('close', 'Abbrechen', 'close')
    // Long reasons from the rules wrap into two lines and keep the bar narrow.
    const plan = (name: string, info: string, bad = false) =>
      `<span class="plan ring-plan"><b>${name}</b><small${bad ? ' class="short" data-tip="' + info + '"' : ''}>${info}</small></span>`
    if (this.busy) {
      const { stakes, lacks } = a.town.survey!
      const wait = lacks == null ? 'Die Maurer sind an der Arbeit' : 'Nicht genug ' + goods[lacks]
      return (
        art('stone') +
        plan('Stadtmauer', 'Noch ' + stakes.length + ' Abschnitte · ' + wait, lacks != null) +
        action('ring:halt', 'Bau anhalten', 'Bau anhalten', 'choice', false, 'Was steht, bleibt stehen.') +
        close
      )
    }
    const kinds =
      '<div class="wall-kinds">' +
      (['timber', 'stone'] as const)
        .map(k =>
          action(
            'ring:' + k,
            k === 'stone' ? 'Aus Stein' : 'Aus Holz',
            art(k),
            'kind' + (this.stone === (k === 'stone') ? ' lit' : ''),
            false,
            k === 'stone' ? 'Hält deutlich mehr aus als Holz.' : 'Rasch gezogen. Später könnt Ihr sie in Stein bauen.'
          )
        )
        .join('') +
      '</div>'
    if (this.corners && !this.closed) {
      const n = this.corners.length
      const info = n < 3 ? 'Setzt Ecke um Ecke rings um die Häuser' : 'Zurück zur ersten Ecke schließt den Ring'
      return (
        kinds +
        plan('Stadtmauer', info) +
        (n > 2
          ? action('ring:close', 'Ring schließen', svg('check') + 'Schließen', 'choice primary', false, '')
          : '') +
        action('ring:propose', 'Vorschlag zeigen', 'Vorschlag', 'choice', false, 'Was der Baumeister rät.') +
        close
      )
    }
    const gates = this.plan?.stakes?.filter(s => s.kind === 'gate').length ?? 0
    // A finished ring is no fault: say how to extend it.
    const done = !this.corners && /schon alles/.test(this.issue)
    const info = done
      ? 'Der Ring steht. Zum Erweitern zieht selbst eine Linie.'
      : this.issue
        ? escape(this.issue)
        : this.plan
          ? cost(this.plan.price) + ' · ' + gates + (gates === 1 ? ' Tor' : ' Tore')
          : 'Der Baumeister schreitet die Linie ab'
    // A ring drawn by hand and closed: change it, or go back to the proposal.
    const own = this.corners
      ? action('ring:open', 'Linie ändern', 'Ändern', 'choice', false, 'Die letzte Ecke wieder lösen.') +
        action('ring:propose', 'Vorschlag zeigen', 'Vorschlag', 'choice', false, 'Was der Baumeister rät.')
      : action('ring:draw', 'Selbst ziehen', 'Selbst ziehen', 'choice', false, 'Ecke um Ecke, wie es Euch gefällt.')
    return (
      kinds +
      plan('Stadtmauer', info, !!this.issue && !done) +
      own +
      action(
        'ring:build',
        'Mauer bauen',
        svg('check') + 'Bauen',
        'choice primary',
        !this.plan,
        this.issue || 'Bezahlt wird Stück für Stück, so wie die Maurer vorankommen.'
      ) +
      close
    )
  }
}
