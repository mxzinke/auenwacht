import { type Building, type Town, type State, beside, dist, built } from '../state'
import { castle, watchtower } from './castle'
import { landmark } from './landmarks'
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
  y: number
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
  ].join(':')

  return { id, manned, ends, y }
}
export type Plan = ReturnType<typeof buildingPlan>
export function raise(b: Building, i: number, side: number, state: State, { manned, ends, y }: Plan, craft: number) {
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
export function placeKey(state: State, i: number, craft: number) {
  const v = state.realm!.visits[i]
  return ['place', i, v.claimed, v.burnt > state.tick, craft].join(':')
}
// Resolve captured coordinate frames in the worker. Keep the fine joinery
// separate so the same near-distance visibility and disposal rules apply.
export function packHouse({ m, soup, yaw }: ReturnType<typeof raise>, craft = 0) {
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
  const { soup, yaw, body, leaves, motors, trim, ...rest } = packet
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
  return { m, soup, yaw }
}
