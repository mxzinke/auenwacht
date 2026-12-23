/** Where the loose things of the valley stand: carts, stalls, barrels,
 * fences. Every house is built once more with `Kit.tally` set, and each
 * outline is checked against the walls and doors of the houses, the ways,
 * the water, the ground and the other things. tests/dinge.spec.ts runs it
 * on the chronicles; nothing here is drawn. */
import { type Kind, type Point, type State, built } from '../state'
import { Kit, type Thing, type Vec } from './kit'
import { buildingPlan, doorGap, facing, placeLie, raise, raisePlace } from './buildingPlan'
import { body, round, sheds } from './siteplan'
import type { Land } from './land'

export interface Clash {
  /** The house or place, as `side:index kind`. */
  site: string
  thing: string
  rule:
    'schwebt' | 'versinkt' | 'im Wasser' | 'auf dem Weg' | 'in der Wand' | 'vor der Tür' | 'ineinander' | 'Ausfahrt'
  at: Point
  /** Where it stands in the frame of its house. */
  spot: Point
  /** How far it is off, in metres. */
  by: number
}
interface Placed extends Thing {
  spot: Point
  /** The floor of its house in the world. */
  floor: number
  standing: boolean
}
/** A house's own way and how far from its middle the walkers leave it
 * for the doorstep (people.ts, doorstep). */
interface Own {
  at: Point
  path: Point[]
  gap: number
}
interface Box {
  at: Point
  yaw: number
  half: [number, number]
  /** A round house: half[0] is its radius. */
  ring?: boolean
}
/** One unit of the world is two metres: figures are 0.85 units tall. */
const metre = 0.5
/** Hung on a wall, so they may touch it and stand off the ground. */
const hung = new Set(['lantern', 'planter', 'laundry'])
/** Mostly air at the height of a barrel: a basket may stand under it. */
const open = new Set(['stall'])
/** Allowed to stand on a way, as long as it leaves room to pass. */
const roadside = new Set(['cart', 'fence'])

const corners = ({ at, yaw, half }: Box, f = 1): Point[] =>
  [
    [-1, -1],
    [1, -1],
    [1, 1],
    [-1, 1],
  ].map(([u, v]) => local(at, yaw, u * half[0] * f, v * half[1] * f))
function local(at: Point, yaw: number, u: number, v: number): Point {
  const c = Math.cos(yaw),
    s = Math.sin(yaw)
  return [at[0] + u * c + v * s, at[1] + v * c - u * s]
}
/** Points spread over the inside of a box. */
function grid(b: Box, n: number, f = 0.8): Point[] {
  const out: Point[] = []
  for (let i = 0; i < n; i++)
    for (let j = 0; j < n; j++)
      out.push(
        local(b.at, b.yaw, ((i + 0.5) / n - 0.5) * 2 * b.half[0] * f, ((j + 0.5) / n - 0.5) * 2 * b.half[1] * f)
      )
  return out
}
/** How deep a point lies inside a box, negative outside. */
function inside(b: Box, p: Point) {
  const dx = p[0] - b.at[0],
    dz = p[1] - b.at[1],
    c = Math.cos(b.yaw),
    s = Math.sin(b.yaw)
  const u = dx * c - dz * s,
    v = dx * s + dz * c
  if (b.ring) return b.half[0] - Math.hypot(u, v)
  return Math.min(b.half[0] - Math.abs(u), b.half[1] - Math.abs(v))
}
/** Share of the smaller box covered by the other, and the deepest point. */
function overlap(a: Box, b: Box) {
  const [small, large] = a.half[0] * a.half[1] < b.half[0] * b.half[1] ? [a, b] : [b, a]
  const points = grid(small, 6, 1)
  let hits = 0,
    deep = 0
  for (const p of points) {
    const d = inside(large, p)
    if (d > 0) hits++
    deep = Math.max(deep, Math.min(d, inside(small, p)))
  }
  return { share: hits / points.length, deep }
}

/** Every thing that stands where it should not, on one state of the game. */
export function clearance(state: State, land: Land, craft = 2): Clash[] {
  const clashes: Clash[] = []
  const bodies: (Box & { site: string })[] = []
  const sites: { site: string; things: Placed[]; doors: (Box & { lo: number })[]; own?: Own }[] = []
  const take = (build: () => { m: Kit; doors?: { at: Vec; yaw: number; w: number }[] }) => {
    Kit.tally = []
    try {
      const { m, doors } = build()
      const fine = new Kit()
      for (const job of m.work) job(fine, craft === 3)
      return { things: Kit.tally, doors: doors ?? [] }
    } finally {
      Kit.tally = null
    }
  }
  const place = (t: Thing, at: Point, floor: number, turn: number): Placed => {
    const [x, z] = local(at, turn, t.at[0], t.at[2])
    return {
      ...t,
      at: [x, 0, z],
      spot: [t.at[0], t.at[2]],
      yaw: t.yaw + turn,
      floor,
      standing: !hung.has(t.kind) && t.kind !== 'deck' && t.lo < 0.03,
    }
  }
  for (const [side, town] of state.towns.entries())
    for (const [i, b] of town.buildings.entries()) {
      if (!b) continue
      const site = side + ':' + i + ' ' + b.kind
      const y = land.y(...b.at)
      const turn = b.bearing ?? facing(b, i, side)
      const plan = buildingPlan(town, side, i, b, new Set(), craft, y, land)
      const { things, doors } = take(() => {
        const { m } = raise(b, i, side, state, plan, craft)
        return { m, doors: 'doors' in m ? (m.doors as { at: Vec; yaw: number; w: number }[]) : [] }
      })
      const floor = y + 0.035
      const shape = built(b) ? body(b.kind) : null
      const ring = round[b.kind]
      if (shape)
        bodies.push({ site, at: b.at, yaw: turn, half: ring ? [ring, ring] : [shape[0], shape[1]], ring: !!ring })
      sites.push({
        site,
        own: {
          at: b.at,
          path: b.path,
          gap: doorGap(b.kind),
        },
        things: things.map(t => place(t, b.at, floor, turn)),
        doors: doors.map(d => {
          // The way in: as wide as the door, a metre out from its step.
          const front = local(b.at, turn, d.at[0], d.at[2])
          const yaw = d.yaw + turn
          return { at: local(front, yaw, 0, 0.32), yaw, half: [d.w / 2 + 0.03, 0.27], lo: d.at[1] }
        }),
      })
    }
  const march = land.march
  if (state.realm && march)
    for (const [i, p] of march.places.entries()) {
      const v = state.realm.visits[i]
      if (!v?.known || (p.kind === 'ruin' && v.claimed)) continue
      const floor = land.y(...p.at) + 0.018
      const lie = placeLie(p.at, land)
      const { things } = take(() => ({
        m: raisePlace(p.kind, v.claimed, craft >= 2, p.house, v.burnt > state.tick, lie),
      }))
      sites.push({ site: 'Ort ' + i + ' ' + p.kind, things: things.map(t => place(t, p.at, floor, 0)), doors: [] })
    }
  const note = (site: string, t: Placed, rule: Clash['rule'], by: number) =>
    clashes.push({
      site,
      thing: t.kind,
      rule,
      at: [t.at[0], t.at[2]],
      spot: t.spot,
      by: Math.round((by / metre) * 100) / 100,
    })
  const box = (t: Placed): Box => ({ at: [t.at[0], t.at[2]], yaw: t.yaw, half: t.half })
  const segment = (p: Point, a: Point, c: Point) => {
    const dx = c[0] - a[0],
      dz = c[1] - a[1],
      t = Math.max(0, Math.min(1, ((p[0] - a[0]) * dx + (p[1] - a[1]) * dz) / (dx * dx + dz * dz || 1)))
    return Math.hypot(p[0] - a[0] - dx * t, p[1] - a[1] - dz * t)
  }
  const on = (q: Point, path: Point[]) => path.some(o => Math.hypot(o[0] - q[0], o[1] - q[1]) < 0.01)
  /** Distance to the nearest way. The house's own leads to its middle, but
   * nobody walks its last stretch: they turn off at the doorstep, so a
   * fixture may stand there. */
  const strange = (p: Point, own?: Own) => {
    let d = 2
    const near = own && Math.hypot(p[0] - own.at[0], p[1] - own.at[1]) < own.gap
    for (const r of land.roads) {
      if (near && on(r.a, own.path) && on(r.b, own.path)) continue
      d = Math.min(d, segment(p, r.a, r.b) - r.width / 2)
    }
    return d
  }
  for (const { site, things, doors, own } of sites) {
    const decks = things.filter(t => t.kind === 'deck').map(d => ({ ...box(d), lo: d.lo }))
    for (const t of things) {
      const b = box(t)
      // On a landing stage or a deck: its own floor, over water or not.
      const decked = decks.some(d => inside(d, b.at) > 0 && t.lo > d.lo - 0.02)
      if (t.standing && !decked) {
        // Ground: a gap a hand wide shows, so does a thing up to its middle in earth.
        const base = t.floor + t.foot,
          tall = t.hi - t.foot
        const ground = corners(b, 0.8).map(p => land.y(...p))
        // A footing in the ground closes the gap under it.
        const gap = Math.max(...ground.map(g => t.floor + Math.min(t.foot, t.lo) - g)),
          sunk = Math.max(...ground.map(g => g - base))
        if (Kit.follows.has(t.kind)) {
          // A fence sets each post on the ground itself.
        } else if (gap > 0.06) note(site, t, 'schwebt', gap)
        else if (sunk > Math.max(0.08, tall * 0.35)) note(site, t, 'versinkt', sunk)
        if (land.zone(b.at[0], b.at[1]) === 4) note(site, t, 'im Wasser', 0)
        // On the market square all ways end among the stalls.
        if (!roadside.has(t.kind) && !site.endsWith(' market')) {
          const way = (p: Point) => strange(p, own)
          const on = grid(b, 3, 0.7).filter(p => way(p) < -0.04).length
          if (on >= 2) note(site, t, 'auf dem Weg', -Math.min(...grid(b, 3, 0.7).map(way)))
        }
      }
      for (const wall of bodies) {
        if (hung.has(t.kind) && wall.site === site) continue
        const { share, deep } = overlap(b, wall)
        // Inside its own house a thing stands behind an open door; across the wall it clips.
        const own = wall.site === site
        if (own && sheds.has(site.split(' ').pop()! as Kind)) continue
        if (share > 0 && share < (own ? 0.97 : 2) && deep > (own ? 0.05 : 0.01)) note(site, t, 'in der Wand', deep)
      }
      if (t.lo < 0.5 && !hung.has(t.kind))
        for (const d of doors) {
          const { share, deep } = overlap(b, d)
          if (share > 0.05 && deep > 0.03) note(site, t, 'vor der Tür', deep)
        }
      if (t.kind === 'cart') {
        // The shafts point along +x. The horse stands between them, its head
        // past their tips; it needs that much and a stride more to pull out.
        const ahead: Box = { at: local(b.at, b.yaw, b.half[0] + 0.35, 0), yaw: b.yaw, half: [0.35, 0.32] }
        const blocked =
          bodies.some(w => overlap(ahead, w).deep > 0.02) ||
          sites.some(s => s.things.some(o => o !== t && o.standing && overlap(ahead, box(o)).deep > 0.04))
        if (blocked) note(site, t, 'Ausfahrt', 0)
      }
    }
    // Two things in one place, unless one stands on top of the other.
    for (let a = 0; a < things.length; a++)
      for (let c = a + 1; c < things.length; c++) {
        const p = things[a],
          q = things[c]
        // A fence is a line: its box spans the whole bend.
        const line = Kit.follows.has(p.kind) || Kit.follows.has(q.kind)
        if (!p.standing || !q.standing || open.has(p.kind) || open.has(q.kind) || line) continue
        if (p.lo + p.floor > q.hi + q.floor - 0.02 || q.lo + q.floor > p.hi + p.floor - 0.02) continue
        const { share, deep } = overlap(box(p), box(q))
        if (share > 0.3 && deep > 0.03)
          note(site, p.half[0] * p.half[1] < q.half[0] * q.half[1] ? p : q, 'ineinander', deep)
      }
  }
  return clashes
}
