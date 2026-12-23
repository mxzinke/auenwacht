import type { App } from './app'
import { places, type Lot } from './engine'
import { dist, type Kind, type Point } from './state'
import { lineTool, snap } from './ui/field'

/** How far a careless pointer is drawn to the nearest good place. */
const PULL = 2.6

/** The places for the house in hand. They light up on the ground, the plan
 * clicks into the nearest one, and the steward can point to the best. */
export class Lots {
  list?: readonly Lot[]
  private kind?: Kind
  private key = ''
  private fresh = false
  private shown?: Point
  private spots = new Map<string, Lot>()
  private pending?: Promise<void>
  constructor(private a: App) {}

  private stamp(kind: Kind) {
    const t = this.a.town
    const sites = t.buildings.map(b => (b ? b.kind + b.at + (b.rank ?? '') + (b.phase === 'ready') : '-'))
    return [this.a.round, kind, this.a.facing, sites, t.walls.length, t.paving.length, t.survey?.stakes.length].join()
  }
  /** Once a frame while a plan is in hand. */
  frame() {
    const t = this.a.tool
    if (!t || lineTool(t) || t === 'ring') {
      if (this.kind) this.drop()
      return
    }
    const kind = t as Kind
    if (kind !== this.kind) {
      this.drop()
      this.kind = kind
      this.fresh = true
    }
    const key = this.stamp(kind)
    if (key === this.key || this.pending) return
    this.key = key
    this.pending = this.ask(kind, key).finally(() => (this.pending = undefined))
  }
  private drop() {
    this.kind = this.list = this.shown = undefined
    this.key = ''
    this.spots.clear()
  }
  private async ask(kind: Kind, key: string) {
    const a = this.a
    const { lots, why } = await places(a.state, a.side, kind, a.facing).catch(() => ({ lots: [], why: '' }))
    if (this.key !== key || a.tool !== kind) return
    this.list = lots
    this.spots = new Map(lots.map(l => [l.at.join(), l]))
    if (!this.fresh) return
    this.fresh = false
    if (!lots.length) a.hud.notify('Hier ist kein Platz mehr. ' + why, true)
    // Nobody should have to search the valley for a river.
    else if (!a.mark && !lots.some(l => this.inSight(l.at))) a.world.lookAt(lots[0].at, a.world.goal.distance)
  }
  private inSight(p: Point) {
    const g = this.a.world.goal
    return Math.hypot(p[0] - g.x, p[1] - g.z) < g.distance * 0.42
  }
  /** Where the plan comes to rest for a pointer at this place. */
  settle(at: Point): Point {
    const p = snap(at)
    if (!this.list?.length || this.a.tool !== this.kind || this.a.frontage > 1 || this.spots.has(p.join())) return p
    let best: Point | undefined,
      reach = PULL
    for (const l of this.list) {
      const d = dist(l.at, at)
      if (d < reach) {
        reach = d
        best = l.at
      }
    }
    return best ?? p
  }
  /** Take this house in hand and ride to the best place. Each further call
   * goes on to the next one worth seeing. */
  async lead(kind: Kind, near?: Point, vein?: number) {
    const a = this.a
    if (a.tool !== kind) {
      a.clear()
      a.tool = kind
    }
    const round = a.round
    const { lots, why } = await places(a.state, a.side, kind, a.facing)
    if (a.round !== round || a.tool !== kind) return
    const worth = (l: Lot) =>
      l.toil + (near ? 9 * dist(l.at, near) : 0) + (vein !== undefined && l.vein !== vein ? 1e6 : 0)
    const last = this.shown
    const order = [...lots].sort((l, r) => worth(l) - worth(r))
    const next = (last && order.slice(order.findIndex(l => l.at === last || dist(l.at, last) < 0.1) + 1)) || order
    const pick = (last ? next.find(l => dist(l.at, last) > 5) : undefined) ?? order[0]
    this.fresh = false
    if (!pick || (vein !== undefined && pick.vein !== vein)) {
      const ore = vein === undefined ? undefined : a.catalog.ground.veins?.filter(v => v.metal === vein)[0]
      if (ore) a.world.lookAt(ore.at, 32)
      a.hud.notify(
        ore
          ? 'Hier liegt die nächste Eisenader. Schafft Platz oder baut eine Burg in der Nähe.'
          : 'Hier ist kein Platz mehr. ' + why,
        true
      )
      return
    }
    this.kind = kind
    this.shown = pick.at
    a.mark = a.pointer = pick.at
    a.world.goal.tilt = Math.max(0.74, a.world.goal.tilt)
    a.world.lookAt(pick.at, Math.min(34, Math.max(20, a.world.goal.distance)))
    a.hud.draw()
  }
}
