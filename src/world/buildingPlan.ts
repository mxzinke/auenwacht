import { type Building, type Point, type Town, type State, beside, dist, built, radius, clamp } from '../state'
import type { Land } from './land'
import { body as siteBody, round, sheds } from './siteplan'
import { castle, watchtower } from './castle'
import { landmark, type LandmarkKind } from './landmarks'
import { house, construction } from './houses'
import { site, step, great, look, almanac } from './rising'
import { Kit, type Vec } from './kit'
import { detail as prepareDetail } from './distance'
import { shell, HouseKit } from './details'
import { strip, restore, type Shape } from './transfer'
import { Skin } from './materials'
import { seat } from './seat'
import { church } from './church'
import { minster } from './minster'
import { crafts } from './crafts'
import { cellars, stockpile } from './cellar'
import { abandon, master, refit, ripe, soupline } from './marks'
import { fittings } from './trades'
import { waterline } from './fisher'
import { storefront } from './guilds'
import { wear } from './shingles'
/** How much lies beyond the cellars, as a stack size from -1 (none) to 2. */
export function heap(t: Town) {
  const over = t.stock.reduce((a, n) => a + Math.max(0, n - t.space), 0)
  return over > 60 ? 2 : over > 20 ? 1 : over > 0 ? 0 : -1
}
const angles = [0.153, 0, 0.235, 0.44, 0.407, -0.281, 0.446, 1.065, -1.741, 0.16]

export function buildingPlan(
  t: Town,
  s: number,
  i: number,
  b: Building,
  watches: Set<string>,
  craft: number,
  y: number,
  land?: Ground
) {
  const upgrade =
    b.kind === 'castle' ? [t.keep, t.infirmary, b.rank, b.masons > 0, craft, heap(t), t.hunger >= 3] : null
  const manned = watches.has(s + '-' + i)
  const ends =
    b.kind === 'gable'
      ? [-1, 1].filter(sign => {
          const adjacent = beside(b.at, (Math.round(((b.bearing ?? 0) * 4) / Math.PI) + 8) % 8, sign)
          return !t.buildings.some(other => other?.kind === 'gable' && dist(other.at, adjacent) < 0.1)
        })
      : undefined
  const id = [
    'b',
    s,
    i,
    craft,
    manned,
    ends,
    b.kind,
    b.at,
    y.toFixed(4),
    built(b),
    b.bearing ?? b.path.at(-2),
    b.guild?.trade,
    upgrade,
    look(b, s),
  ]
  const lie = land ? yard(b, i, s, y, land) : undefined
  if (lie) id.push(lie.key)
  return { id: id.join(':'), manned, ends, y, lie }
}
/** What a house needs to know of the land around it. */
export type Ground = Pick<Land, 'y' | 'roads'>
/** How far from its middle the walkers leave a house's own way for the
 * doorstep; the same measures as people.ts, doorstep. */
export const doorGap = (kind: Building['kind']) =>
  kind === 'house' ? 1.502 : kind === 'market' ? 1.113 : radius(kind) * 0.958
/** Step of the grid on which the ground of a yard is handed to the model. */
const pace = 0.25
/** The ground of the yard in the frame of the house, over its floor, so the
 * barrels and carts at its edge stand on it (`Kit.ground`), and how far each
 * point lies from the nearest way, so nothing is left standing on one. */
function yard(b: Building, i: number, side: number, y: number, land: Ground) {
  return survey(b.at, facing(b, i, side), y + 0.035, radius(b.kind), land, { path: b.path, gap: doorGap(b.kind) })
}
/** The ground and the ways around a place of the march, which stands unturned. */
export function placeLie(at: Point, land: Ground) {
  return survey(at, 0, land.y(...at) + 0.018, 3, land)
}
function survey(
  at: Point,
  turn: number,
  floor: number,
  r: number,
  land: Ground,
  own?: { path: Point[]; gap: number }
) {
  const reach = Math.ceil((r + 0.75) / pace),
    n = 2 * reach + 1,
    c = Math.cos(turn),
    s = Math.sin(turn)
  const heights: number[] = []
  // The ways near the yard in its own frame: a, b, width, and whether it is
  // the house's own, whose last stretch nobody walks (see `lanes`).
  const far = reach * pace * 1.5 + 1,
    mine = (q: Point) => !!own && own.path.some(o => dist(o, q) < 0.01),
    local = (q: Point) => {
      const dx = q[0] - at[0],
        dz = q[1] - at[1]
      return [Math.round((dx * c - dz * s) * 1000) / 1000, Math.round((dx * s + dz * c) * 1000) / 1000]
    }
  const ways: number[] = []
  let key = 0
  for (const r of land.roads) {
    const dx = r.b[0] - r.a[0],
      dz = r.b[1] - r.a[1],
      t = clamp(((at[0] - r.a[0]) * dx + (at[1] - r.a[1]) * dz) / (dx * dx + dz * dz || 1), 0, 1)
    if (dist([r.a[0] + dx * t, r.a[1] + dz * t], at) >= far) continue
    const way = [...local(r.a), ...local(r.b), r.width, mine(r.a) && mine(r.b) ? 1 : 0]
    ways.push(...way)
    for (const w of way) key = (Math.imul(key, 31) + Math.round(w * 20)) | 0
  }
  for (let j = 0; j < n; j++)
    for (let k = 0; k < n; k++) {
      const u = (k - reach) * pace,
        v = (j - reach) * pace,
        p: Point = [at[0] + u * c + v * s, at[1] + v * c - u * s]
      const h = Math.round((land.y(...p) - floor) * 1000) / 1000
      heights.push(h)
      key = (Math.imul(key, 31) + Math.round(h * 50)) | 0
    }
  return { reach, heights, ways, gap: own?.gap ?? 0, key: key >>> 0 }
}
/** How far a point of the yard lies from the nearest way, by the ways of
 * `survey`. The house's own way ends at its middle, but the walkers turn
 * off at the doorstep: within `gap` it is nobody's lane. clearance.ts
 * measures the same. */
function lanes({ ways, gap }: { ways: number[]; gap: number }) {
  return (x: number, z: number) => {
    let d = 1
    const door = Math.hypot(x, z) < gap
    for (let i = 0; i < ways.length; i += 6) {
      if (door && ways[i + 5]) continue
      const [ax, az, bx, bz, width] = ways.slice(i, i + 5)
      const dx = bx - ax,
        dz = bz - az,
        t = clamp(((x - ax) * dx + (z - az) * dz) / (dx * dx + dz * dz || 1), 0, 1)
      d = Math.min(d, Math.hypot(ax + dx * t - x, az + dz * t - z) - width / 2)
    }
    return d
  }
}
/** A value of the yard grid at a point of the house, between its samples. */
function sample(reach: number, values: number[]) {
  const n = 2 * reach + 1
  return (x: number, z: number) => {
    const p = clamp(x / pace + reach, 0, n - 1.001),
      q = clamp(z / pace + reach, 0, n - 1.001)
    const i = Math.floor(p),
      j = Math.floor(q),
      a = p - i,
      e = q - j,
      h = (k: number, l: number) => values[(j + l) * n + i + k]
    return (h(0, 0) * (1 - a) + h(1, 0) * a) * (1 - e) + (h(0, 1) * (1 - a) + h(1, 1) * a) * e
  }
}
/** Height of the ground at a point of the house, NaN inside its walls. */
function lying({ reach, heights }: NonNullable<Plan['lie']>, kind: Building['kind']) {
  const inner = sheds.has(kind) ? null : siteBody(kind),
    ring = round[kind],
    height = sample(reach, heights)
  const within = (x: number, z: number) =>
    ring ? Math.hypot(x, z) < ring + 0.02 : !!inner && Math.abs(x) < inner[0] + 0.02 && Math.abs(z) < inner[1] + 0.02
  return (x: number, z: number) => (within(x, z) ? NaN : height(x, z))
}
export type Plan = ReturnType<typeof buildingPlan>
export function raise(b: Building, i: number, side: number, state: State, plan: Plan, craft: number) {
  Kit.ground = plan.lie ? lying(plan.lie, b.kind) : null
  // On a square the ways all end among the stalls; there they stay.
  Kit.lane = plan.lie && b.kind !== 'market' ? lanes(plan.lie) : null
  Kit.decks = []
  Kit.placed = []
  try {
    const out = raised(b, i, side, state, plan, craft)
    // Where the anvil came to stand, or null where a way left no room for it;
    // the smith goes there (crowd/daily.ts).
    const anvil = Kit.placed.find(t => t.kind === 'anvil')
    return { ...out, anvil: b.kind === 'smithy' && plan.lie ? ((anvil?.at ?? null) as Vec | null) : undefined }
  } finally {
    Kit.ground = Kit.lane = null
    Kit.decks = []
    Kit.placed = []
  }
}
function raised(b: Building, i: number, side: number, state: State, { manned, ends, y }: Plan, craft: number) {
  let soup: Vec[] = []
  const t = state.towns[side]
  const ornate = craft >= 2
  // A master keeps a fresh roof; an empty house loses its tiles.
  shell.bare = !built(b) && step(b) < 6
  wear.value = built(b) && b.master ? 0 : b.gone ? 3 : 1
  let m: HouseKit
  if (!built(b) && b.kind === 'castle') m = state.realm ? landmark('ruin', true, ornate) : construction()
  else if (great(b.kind) && b.phase === 'building')
    m = (b.kind === 'minster' ? minster : church)(side, ornate, { done: b.doing, step: step(b), idle: b.waits })
  else {
    m =
      b.kind === 'castle'
        ? state.realm && b.rank < 2
          ? seat(side, b.rank as 0 | 1, ornate)
          : castle(side, t.keep, t.infirmary)
        : b.kind === 'tower'
          ? watchtower(side, manned)
          : house(b.kind, i, side, ornate, ends, !!b.guild, y + 0.035 - waterline, b.vein)
    if (!built(b)) site(m, b.kind, step(b), b.waits, i)
  }
  if (b.guild) storefront(m, b.guild.trade, i, b.kind === 'gable')
  // A warmer pane tells the glass that a busy taproom lies behind it.
  if (b.kind === 'tavern' && built(b)) {
    m.reskin(Skin.Glass, Skin.Glass, 1, 0x3a414d)
    for (const p of m.panes) p.strong = true
  }
  if (b.kind === 'castle' && built(b)) {
    const over = heap(t)
    if (over >= 0) {
      // A free corner of each yard, in sight of the usual view.
      const [x, z, yaw, scale] =
        state.realm && b.rank < 2 ? (b.rank ? [0.78, 1.3, -1.45, 0.85] : [-2.0, -1.9, 0.3, 0.8]) : [-2.2, 1.6, 0.3, 1]
      m.at(0, state.realm && b.rank < 2 ? 0.07 : 0, 0, 0, () => stockpile(m, x, z, over, yaw, scale))
    }
    // Hunger: the kitchen ladles out soup before the gate.
    if (t.hunger >= 3) soup = soupline(m, -1.7, 4.35, 0.2)
  }
  if (
    ornate &&
    built(b) &&
    b.kind !== 'tower' &&
    b.kind !== 'castle' &&
    b.kind !== 'stable' &&
    b.kind !== 'church' &&
    b.kind !== 'gable' &&
    !crafts.includes(b.kind) &&
    !cellars.includes(b.kind) &&
    b.kind !== 'minster'
  )
    fittings(m, b.kind, i, side, craft === 3)
  if (built(b) && b.kind !== 'castle') {
    if (b.refit > 0) refit(m, b.kind, i)
    else if (b.master) master(m, b.kind, i)
    else if (b.loads >= 12) ripe(m, b.kind)
    if (b.gone) abandon(m, b.kind, i)
    // In hunger a bakery smokes only while there is flour to bake.
    if (b.kind === 'bakery' && almanac.hunger[side] >= 3) {
      m.fumes.push(...m.smoke.map(p => ({ p, size: 1 })))
      m.smoke.length = 0
    }
  }
  const yaw = turned(b, i, side)
  wear.value = 1

  return { m, soup, yaw }
}

/** Which way a model is turned before a bearing of the player's own. */
function turned(b: Building, i: number, side: number) {
  let yaw = (angles[i] ?? 0.184) + side * Math.PI
  if (i > 9 && b.path.length > 1) {
    const v = b.path[b.path.length - 2]
    yaw = Math.atan2(v[0] - b.at[0], v[1] - b.at[1])
    if (b.kind === 'mill') yaw = 0.194 + side * Math.PI
  }
  return yaw
}
/** Which way a house stands in the world, as the world turns its model. */
export const facing = (b: Building, i: number, side: number) => b.bearing ?? turned(b, i, side)
export function placeKey(state: State, i: number, craft: number, lie?: Lie) {
  const v = state.realm!.visits[i]
  return ['place', i, v.claimed, v.burnt > state.tick, craft, lie?.key ?? 0].join(':')
}
export type Lie = ReturnType<typeof survey>
/** A place of the march, its loose things set on the ground around it. */
export function raisePlace(
  kind: LandmarkKind,
  claimed: boolean,
  ornate: boolean,
  district: number,
  burnt: boolean,
  lie?: Lie
) {
  if (lie) {
    Kit.ground = sample(lie.reach, lie.heights)
    Kit.lane = lanes(lie)
  }
  Kit.decks = []
  Kit.placed = []
  try {
    return landmark(kind, claimed, ornate, district, burnt)
  } finally {
    Kit.ground = Kit.lane = null
    Kit.decks = []
    Kit.placed = []
  }
}
// Resolve captured coordinate frames in the worker. Keep the fine joinery
// separate so the same near-distance visibility and disposal rules apply.
export function packHouse(
  { m, soup, yaw, anvil }: Omit<ReturnType<typeof raise>, 'anvil'> & { anvil?: Vec | null },
  craft = 0
) {
  const { flags, smoke, lights, fumes, fires, sails, panes } = m
  const body = m.geometry(Skin.Glass)
  if (craft < 2) prepareDetail(body, false)
  let trim: Shape | undefined
  if (craft >= 2 && m.work.length) {
    const detail = new Kit()
    for (const job of m.work) job(detail, craft === 3)
    if (!detail.empty) trim = strip(detail.geometry(Skin.Glass))
  }
  return {
    soup,
    yaw,
    anvil,
    flags,
    smoke,
    lights,
    fumes,
    fires,
    sails,
    panes,
    trim,
    body: strip(body),
    leaves: m.leaves && !m.leaves.empty ? strip(m.leaves.geometry()) : undefined,
    motors: m.motors.map(({ kit, ...motor }) => ({
      ...motor,
      shape: strip(kit.geometry(motor.motion === 'glow' ? undefined : Skin.Glass)),
    })),
  }
}
export type PackedHouse = ReturnType<typeof packHouse>
export function unpackHouse(packet: PackedHouse) {
  const { soup, yaw, anvil, body, leaves, motors, trim, ...rest } = packet
  const m = Object.assign(new HouseKit(), rest, { trim: trim && part(trim) })
  m.geometry = () => restore(body)
  function part(shape: Shape) {
    return new (class extends Kit {
      override get empty() {
        return false
      }
      override geometry() {
        return restore(shape)
      }
    })()
  }
  if (leaves) m.leaves = part(leaves)
  m.motors = motors.map(({ shape, ...motor }) => ({ ...motor, kit: part(shape) }))
  return { m, soup, yaw, anvil }
}
