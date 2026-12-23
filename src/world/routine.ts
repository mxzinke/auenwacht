import type { Mime } from '../folk/roster'
import type { V3 } from './crowd/common'

/** A small kit for the round of a working day. A trade is a list of steps;
 * each step is a place, a posture, a tool and a length of time. Between two
 * places the worker walks. Everything follows from the worker's key and the
 * time, so a reload, a duel and the fourfold speed show the same moment. */

/** How a body stands to its work, in the upright frame of the figure: x to
 * the right, y above the feet, z ahead. Hands go to the work, not into the air. */
export interface Body {
  stoop: number
  crouch: number
  gaze: number
  right: V3 | null
  left: V3 | null
  /** Turn of the whole body against the step's heading, radians. */
  turn?: number
  seated?: boolean
  mime?: Mime
}
export interface Step {
  /** Where: across and out from the middle of the workplace, in its frame,
   * and the heading against its front (0 faces out of the door). */
  at: readonly [number, number, number]
  /** The posture, by name (labours.ts). */
  act: string
  /** Seconds. */
  for: number
  /** What the worker carries on the way to the next step, a load number. */
  carry?: number
  /** A step that only happens now and then: every n-th round. */
  every?: number
  /** Height of a raised floor the step stands on. */
  floor?: number
}
/** Where in the round a worker is. */
export interface Moment {
  /** The step at work, or the one walked towards. */
  i: number
  /** The step before. */
  was: number
  /** Share of the step, 0 to 1; seconds into it. */
  u: number
  since: number
  /** Share of the way from the step before, or -1 at work. */
  walk: number
  /** Length of that way. */
  way: number
}

/** Walking pace at work, in units per second. */
export const PACE = 0.42
const rounds = new WeakMap<readonly Step[], { start: number[]; walk: number[]; cycle: number }[]>()
/** The plan of a routine for a given number of rounds: when each step starts
 * and how long the walk to it takes. Rare steps fall out of the other rounds. */
function plan(steps: readonly Step[]) {
  let plans = rounds.get(steps)
  if (plans) return plans
  const longest = Math.max(1, ...steps.map(s => s.every ?? 1))
  plans = []
  for (let r = 0; r < longest; r++) {
    const start: number[] = [],
      walk: number[] = []
    let time = 0,
      last = -1
    for (let i = 0; i < steps.length; i++) {
      const s = steps[i]
      if (s.every && r % s.every) {
        start.push(-1)
        walk.push(0)
        continue
      }
      const from = last < 0 ? null : steps[last].at
      const way = from ? Math.hypot(from[0] - s.at[0], from[1] - s.at[1]) : 0
      walk.push(way > 0.05 ? way / PACE : 0)
      time += walk[i]
      start.push(time)
      time += s.for
      last = i
    }
    // Back to the first step for the next round.
    const first = steps.findIndex((_, i) => start[i] >= 0)
    const back = Math.hypot(steps[last].at[0] - steps[first].at[0], steps[last].at[1] - steps[first].at[1])
    const home = back > 0.05 ? back / PACE : 0
    for (let i = 0; i < steps.length; i++) if (start[i] >= 0) start[i] += home
    if (back > 0.05) walk[first] = home
    plans.push({ start, walk, cycle: time + home })
  }
  rounds.set(steps, plans)
  return plans
}
/** Where a worker with this seed stands in the routine at time t (seconds). */
export function follow(steps: readonly Step[], t: number, seed: number): Moment {
  const plans = plan(steps)
  const total = plans.reduce((a, p) => a + p.cycle, 0)
  let time = (((t + seed * 7.31) % total) + total) % total,
    r = 0
  while (time >= plans[r].cycle && r < plans.length - 1) time -= plans[r++].cycle
  const p = plans[r]
  let i = -1
  for (let j = 0; j < steps.length; j++) if (p.start[j] >= 0 && p.start[j] - p.walk[j] <= time) i = j
  if (i < 0) i = p.start.findIndex(s => s >= 0)
  let was = i
  for (let j = 1; j <= steps.length; j++) {
    const k = (i - j + steps.length) % steps.length
    if (p.start[k] >= 0 || k === i) {
      was = k
      break
    }
  }
  const since = time - p.start[i]
  const s = steps[i]
  if (since < 0) {
    const w = steps[was].at
    return { i, was, u: 0, since, walk: 1 + since / p.walk[i], way: Math.hypot(w[0] - s.at[0], w[1] - s.at[1]) }
  }
  return { i, was, u: Math.min(1, since / s.for), since, walk: -1, way: 0 }
}

/** The hour of the day by the painter's sun (sunlight.ts: a day is 600
 * seconds, the sun highest at noon), 0 to 24. */
export function hourOf(t: number) {
  return (12 + 24 * (0.1105 + ((t % 600) + 600) / 600)) % 24
}
/** Days since the start, counted from midnight; the seventh is Sunday. */
export function dayOf(t: number) {
  return Math.floor(t / 600 + 0.6105)
}
/** What a worker does at this hour: works, takes the bread break, is in
 * church on Sunday morning or at home. Each worker keeps his own minutes. */
export type Shift = 'work' | 'break' | 'church' | 'off'
export function shift(t: number, seed: number, hours: 'day' | 'early' | 'always' = 'day'): Shift {
  const h = hourOf(t) + ((seed * 7.3) % 1) * 0.4 - 0.2
  if (dayOf(t) % 7 === 6 && h >= 8 && h < 11) return 'church'
  if (hours === 'always') return 'work'
  if (h < (hours === 'early' ? 3 : 5.5) || h >= 20.5) return 'off'
  if ((h >= 9 && h < 9.4) || (h >= 12 && h < 12.75)) return 'break'
  return 'work'
}
