/** The masons and carpenters on a building site: who goes where and does
 * what, as a pure function of the game time and the building. The figures
 * (people.ts) and the sounds (hearing.ts) both read it, so a hammer rings
 * when it lands and a reload finds everybody at the same task.
 *
 * Everything is in the house's own frame, +z at the front (rising.ts, plot).
 * A site is short-lived: a cottage stands in well under a minute. So each
 * worker follows one script over the whole build, keyed to its progress,
 * phase by phase in step with the model: pegs and line, walls from the
 * ground, walls from the scaffold, the roof. Within a phase the walks and
 * climbs keep their natural pace and the work fills the time that is left;
 * what does not fit (a second trip to the stack) is left out. */
import type { Building, Kind } from '../state'
import { great, lift, lifts, plot, progress, rise, stepAt, stepStart, type Plot } from './siteplan'

export type Task =
  | 'walk'
  | 'climb'
  /** crouched, a mallet drives a peg */
  | 'peg'
  /** crouched at a corner, the eye along the line */
  | 'sight'
  /** standing with the measuring rod */
  | 'measure'
  /** bends to a stack and takes up the load */
  | 'lift'
  /** bends and puts the load down */
  | 'set'
  /** sets a stone into the wall with both hands */
  | 'lay'
  /** knocks a stone home with the hammer */
  | 'tap'
  /** the hoe in the mortar tub */
  | 'stir'
  /** at the sawhorse */
  | 'saw'
  /** dresses a beam with the axe */
  | 'hew'
  /** nails above the head, on the eaves and the roof */
  | 'nail'
  /** stands back and looks at the work */
  | 'look'
export type Load = 'none' | 'stone' | 'beam' | 'bucket' | 'shingles'
export type Tool = 'none' | 'hammer' | 'mallet' | 'saw' | 'axe' | 'trowel' | 'hoe' | 'rod'

type P = [number, number]
interface Seg {
  t0: number
  t1: number
  task: Task
  /** A walk: its way and the lengths along it. */
  path?: P[]
  lengths?: number[]
  at: P
  yaw: number
  /** The heading at the end of the segment before. */
  from: number
  /** Height of the boards stood on, 0 on the ground. */
  y: number
  /** On the ladder: heights from and to. */
  climb?: [number, number]
  load: Load
  tool: Tool
  /** Height of the work above the feet. */
  aim: number
}
/** One person on the site in this frame. */
export interface Pose {
  /** In the house's frame. */
  x: number
  z: number
  yaw: number
  /** Feet above the house's floor; the ground itself when not perched. */
  y: number
  perched: boolean
  task: Task
  /** Seconds into the task and its length. */
  since: number
  length: number
  /** The task just before, to blend the hands. */
  before: Task
  /** Walking: 0 to 1 and the distance gone in this walk, for planted feet. */
  pace: number
  travelled: number
  /** Height on the ladder, in rungs, for alternating hands and feet. */
  rungs: number
  load: Load
  tool: Tool
  aim: number
  /** Swing phase of this worker's hammer, as in people.ts and hearing.ts. */
  n: number
}

const WALK = 0.6,
  LADEN = 0.4,
  CLIMB = 0.32,
  RUNG = 0.21

/** One mason on a cottage, two on a workshop, three on the big halls. */
export function crew(kind: Kind) {
  // The minster's master builder works alone in view; his crews are the crane.
  if (kind === 'minster') return 0
  if (kind === 'church') return 3
  switch (kind) {
    case 'house':
    case 'woodcutter':
    case 'fisher':
    case 'hunter':
    case 'hops':
    case 'vineyard':
    case 'quarry':
    case 'kiln':
    case 'drill':
      return 1
    case 'stable':
    case 'barn':
    case 'tavern':
    case 'brewery':
    case 'armoury':
    case 'farm':
    case 'sheepfold':
    case 'tower':
      return 3
    default:
      return 2
  }
}

/** Where the ladder's rails are at height y. It stands nearly upright
 * against the outer poles of the front scaffold, so every lift can be
 * stepped onto from it. */
export function ladderZ(p: Plot, y: number) {
  return p.d + 0.74 - 0.17 * Math.min(1, Math.max(0, y) / 1.9)
}

/** A way given as points, or worked out from where the walk begins. */
type Way = P[] | ((from: P) => P[])
type Item =
  | { walk: Way; group?: number }
  | { climb: number; group?: number }
  | {
      task: Task
      face: P | number
      aim: number
      load?: Load
      tool?: Tool
      /** Seconds at least, and the share of any time left over. */
      min: number
      weight: number
      group?: number
    }
/** The worker as the plan goes along. */
interface Hand {
  at: P
  yaw: number
  y: number
  load: Load
  tool: Tool
}
const dist = (a: P, b: P) => Math.hypot(a[0] - b[0], a[1] - b[1])
const heading = (a: P, b: P) => Math.atan2(b[0] - a[0], b[1] - a[1])
const way = (w: Way, from: P) => (typeof w === 'function' ? w(from) : w)
const speed = (load: Load) => (load === 'none' || load === 'bucket' ? WALK : LADEN)

/** Lay out one phase between two times: fixed walks and climbs, the tasks
 * stretched over what is left, optional groups dropped from the last until
 * everything fits. Leaves `h` where the phase ends. */
function phase(p: Plot, h: Hand, items: Item[], t0: number, t1: number, out: Seg[], room = 0): number {
  let span = Math.max(0.01, t1 - t0)
  let list = items
  for (;;) {
    let fixed = 0,
      min = 0,
      cur = h.at,
      cy = h.y,
      cl = h.load
    for (const it of list) {
      if ('walk' in it) {
        let l = 0
        for (const q of way(it.walk, cur)) {
          l += dist(cur, q)
          cur = q
        }
        if (l > 0.06) fixed += l / speed(cl) + 0.25
      } else if ('climb' in it) {
        fixed += Math.abs(it.climb - cy) / CLIMB
        if (Math.abs(it.climb - cy) > 0.01) cur = [p.ladder[0], ladderZ(p, it.climb) + 0.16]
        cy = it.climb
      } else {
        min += it.min
        if (it.load !== undefined) cl = it.load
      }
    }
    const groups = list.map(it => it.group ?? 0).filter(g => g > 0)
    if (fixed + min > span && groups.length === 0)
      // Late: run into the next phase, if it can spare the time, rather than rush.
      span = Math.min(span + room, Math.max(span, fixed + min))
    if (fixed + min <= span || groups.length === 0) {
      lay(p, h, list, t0, span, fixed, min, out)
      return t0 + span
    }
    const last = Math.max(...groups)
    list = list.filter(it => it.group !== last)
  }
}
/** Phases that had to hurry, for the checks. */
export const hurried: string[] = []
function lay(p: Plot, h: Hand, list: Item[], t0: number, span: number, fixed: number, min: number, out: Seg[]) {
  const weights = list.reduce((a, it) => a + ('task' in it ? it.weight : 0), 0)
  // Too little time even so: the work gets shorter first, down to two
  // fifths; only then do the walks and climbs hurry.
  let task = 1,
    hurry = 1
  if (fixed + min > span) {
    task = Math.max(0.4, (span - fixed) / Math.max(0.01, min))
    if (fixed + min * task > span) {
      const k = span / (fixed + min * task)
      hurry = Math.max(k, (span - min * task) / Math.max(0.01, fixed))
      if (hurry === k) task *= k
    }
  }
  if (hurry < 0.97) hurried.push(t0.toFixed(1) + 's x' + (1 / hurry).toFixed(2))
  const slack = Math.max(0, span - fixed - min)
  const first = out.length
  let t = t0
  const push = (s: Omit<Seg, 't0' | 't1' | 'from'>, length: number) => {
    out.push({ ...s, t0: t, t1: t + length, from: h.yaw })
    t += length
    h.yaw = s.yaw
  }
  for (const it of list) {
    if ('walk' in it) {
      let path = [h.at, ...way(it.walk, h.at)].filter(
        (q, i, all) => i === 0 || dist(q, all[i - 1]) > (i === all.length - 1 ? 0.01 : 0.05)
      )
      // No step out and straight back: a short leg that doubles back is cut.
      for (let i = 1; i < path.length - 1; i++) {
        const [a, b, c] = [path[i - 1], path[i], path[i + 1]]
        const dot = (b[0] - a[0]) * (c[0] - b[0]) + (b[1] - a[1]) * (c[1] - b[1])
        if (dot < 0 && Math.min(dist(a, b), dist(b, c)) < 0.25) {
          path = [...path.slice(0, i), ...path.slice(i + 1)]
          i = 0
        }
      }
      const lengths = [0]
      for (let i = 1; i < path.length; i++) lengths.push(lengths[i - 1] + dist(path[i - 1], path[i]))
      if (path.length < 2 || lengths[lengths.length - 1] <= 0.06) continue
      const end = path[path.length - 1]
      push(
        {
          task: 'walk',
          path,
          lengths,
          at: end,
          yaw: heading(path[path.length - 2], end),
          y: h.y,
          load: h.load,
          tool: h.tool,
          aim: 0,
        },
        (lengths[lengths.length - 1] / speed(h.load) + 0.25) * hurry
      )
      h.at = end
    } else if ('climb' in it) {
      if (Math.abs(it.climb - h.y) < 0.01) continue
      const at: P = [p.ladder[0], ladderZ(p, it.climb) + 0.16]
      push(
        { task: 'climb', at, yaw: Math.PI, y: it.climb, climb: [h.y, it.climb], load: h.load, tool: h.tool, aim: 0 },
        (Math.abs(it.climb - h.y) / CLIMB) * hurry
      )
      h.y = it.climb
      h.at = at
    } else {
      const yaw = typeof it.face === 'number' ? it.face : heading(h.at, it.face)
      // Putting down shows what was carried, taking up what will be.
      const shown = it.task === 'set' || it.task === 'lay' ? h.load : (it.load ?? h.load)
      const tool = it.tool ?? h.tool
      // However short the work, the turn towards it takes its moment.
      push(
        { task: it.task, at: h.at, yaw, y: h.y, load: shown, tool, aim: it.aim },
        Math.max(it.min * task, Math.min(it.min, 0.3)) + (weights > 0 ? (slack * it.weight) / weights : 0)
      )
      if (it.load !== undefined) h.load = it.load
      h.tool = tool
    }
  }
  // The short turns may have run over: squeeze this phase back into its time.
  if (t > t0 + span + 1e-6) {
    const k = span / (t - t0)
    for (let i = first; i < out.length; i++) {
      out[i].t0 = t0 + (out[i].t0 - t0) * k
      out[i].t1 = t0 + (out[i].t1 - t0) * k
    }
    t = t0 + span
  }
  // Nothing to stretch: stand and look at the work.
  if (t < t0 + span - 1e-3)
    push({ task: 'look', at: h.at, yaw: h.yaw, y: h.y, load: h.load, tool: 'none', aim: 0.6 }, t0 + span - t)
}

/** The whole build for worker j of a crew of n, over `seconds` of work. */
function script(p: Plot, j: number, n: number, seconds: number, entry: P): Seg[] {
  const { w, d, left: L, right: R, front: F, back: B } = p
  const kind = p.kind
  const FL: P = [L, F],
    FR: P = [R, F],
    BR: P = [R, B],
    BL: P = [L, B]
  const ring = [FL, FR, BR, BL]
  const stone: P = [L, p.stones[1]],
    tub: P = [L, p.tub[1]],
    timber: P = [p.timber[0], B],
    shingles: P = [p.shingles[0], B],
    sawing: P = [p.horse[0] + 0.3, B],
    foot: P = [p.ladder[0], ladderZ(p, 0) + 0.16],
    stand: P = [p.ladder[0], F]
  // Along the ring of ways from one of its points to another, by the corners between.
  const edge = (q: P) =>
    Math.abs(q[1] - F) < 0.02 ? 0 : Math.abs(q[0] - R) < 0.02 ? 1 : Math.abs(q[1] - B) < 0.02 ? 2 : 3
  const via = (a: P, b: P): P[] => {
    let e = edge(a)
    const goal = edge(b),
      steps: P[] = []
    const cw = (goal - e + 4) % 4,
      ccw = (e - goal + 4) % 4
    while (e !== goal) {
      if (cw <= ccw) {
        steps.push(ring[(e + 1) % 4])
        e = (e + 1) % 4
      } else {
        steps.push(ring[e])
        e = (e + 3) % 4
      }
    }
    return [...steps, b]
  }
  // Wall places: along the front, and along the right side until the scaffold stands.
  const front = (i: number): P => [[-w * 0.5, w * 0.1, w * 0.58, -w * 0.12][i % 4], d + 0.34]
  const side = (i: number): P => [w + 0.34, [-d * 0.4, d * 0.25][i % 2]]
  const wall = (q: P): P => (q[0] > w ? [w, q[1]] : [q[0], d])
  // Straight out from a place near a wall to the ring, then along it.
  const out = (q: P): P => (q[0] > w + 0.2 ? [R, q[1]] : q[0] < -w - 0.2 && q[1] < d ? [L, q[1]] : [q[0], F])
  const to = (b: P) => (q: P) => (dist(q, b) < 0.35 ? [b] : [out(q), ...via(out(q), out(b)), b])
  // Before the scaffold stands: straight along the front wall, and round
  // its corner to the right one, without going out to the way.
  const inFront = (q: P) => q[1] > d - 0.05 && q[1] < d + 0.65 && Math.abs(q[0]) < w + 0.45
  const onRight = (q: P) => q[0] > w && q[0] < w + 0.65 && Math.abs(q[1]) < d + 0.45
  const along = (b: P) => (q: P) =>
    inFront(q) && inFront(b)
      ? [b]
      : inFront(q) && onRight(b)
        ? [[w + 0.34, d + 0.34] as P, b]
        : onRight(q) && inFront(b)
          ? [[w + 0.34, d + 0.34] as P, b]
          : to(b)(q)
  const boards = (i: number): P => [[-w * 0.55, w * 0.0, w * 0.7, -w * 0.3][i % 4], d + 0.33]
  const landing: P = [p.ladder[0], d + 0.33]
  // The corner before the left front wall: loads for the mason are put down here.
  const pocket: P[] = [
    [L, d + 0.55],
    [-w - 0.3, d + 0.55],
  ]
  const top = (y: number): P => [p.ladder[0], ladderZ(p, y) + 0.16]
  const low = (s: number) => Math.min(rise(kind, s), p.eave)
  const h1 = lift(1),
    hTop = lift(lifts(kind, 4))
  const tall = lifts(kind, 4) > 0
  // When each phase begins, in seconds of work.
  const at = (s: number) => stepStart(kind, s) * seconds
  // The first comes up the road; his helpers are already at the tub and the horse.
  const h: Hand = {
    at: j === 0 ? entry : j === 1 ? tub : sawing,
    yaw: j === 2 ? 0 : Math.PI / 2,
    y: 0,
    load: 'none',
    tool: 'none',
  }
  const segs: Seg[] = []
  // ---- pegs and line
  const corner: P[] = [
    [-w - 0.3, d + 0.3],
    [w + 0.3, d + 0.3],
  ]
  const peg: P[] = [
    [-w, d],
    [w, d],
  ]
  let begin = at(1)
  if (j === 0)
    begin = phase(
      p,
      h,
      [
        { walk: [corner[0]] },
        { task: 'peg', face: peg[0], aim: 0.1, tool: 'mallet', min: 1.2, weight: 2 },
        { task: 'sight', face: peg[1], aim: 0.28, tool: 'none', min: 0.8, weight: 1 },
        { walk: to(corner[1]), group: 1 },
        { task: 'peg', face: peg[1], aim: 0.1, tool: 'mallet', min: 1.2, weight: 2, group: 1 },
        { task: 'measure', face: peg[0], aim: 0.4, tool: 'rod', min: 1.5, weight: 1, group: 2 },
      ],
      0,
      at(1),
      segs,
      (at(3) - at(1)) * 0.4
    )
  else
    phase(
      p,
      h,
      j === 1
        ? [{ task: 'stir', face: Math.PI / 2, aim: 0.25, tool: 'hoe', min: 1, weight: 1 }]
        : [{ task: 'saw', face: 0, aim: 0.45, tool: 'saw', min: 1, weight: 1 }],
      0,
      at(1),
      segs
    )
  // ---- walls from the ground (all walls of low buildings)
  const groundUntil = tall ? at(3) : seconds
  // The mason leaves the walls a little early, to be at the ladder when the scaffold stands.
  const toLadder = at(3) - 0.35 * (at(3) - at(2))
  const a = front(0),
    b = side(1),
    c = front(3)
  if (j === 0) {
    const items: Item[] = [
      { walk: along(a) },
      { task: 'lay', face: wall(a), aim: low(1), tool: 'trowel', min: 1.6, weight: 1 },
      { task: 'tap', face: wall(a), aim: low(1), tool: 'hammer', min: 1.6, weight: 2 },
    ]
    if (n === 1)
      // Alone he fetches his own stone.
      items.push(
        { walk: to(stone), group: 1 },
        { task: 'lift', face: Math.PI / 2, aim: 0.15, load: 'stone', tool: 'none', min: 2, weight: 0, group: 1 },
        { walk: along(c), group: 1 },
        { task: 'lay', face: wall(c), aim: low(2), tool: 'trowel', min: 1.6, weight: 1, group: 1 },
        { task: 'tap', face: wall(c), aim: low(2), tool: 'hammer', min: 1.6, weight: 2, group: 1 }
      )
    else
      items.push(
        { walk: along(b), group: 1 },
        { task: 'lay', face: wall(b), aim: low(2), tool: 'trowel', min: 1.6, weight: 1, group: 1 },
        { task: 'tap', face: wall(b), aim: low(2), tool: 'hammer', min: 1.6, weight: 2, group: 1 },
        { walk: along(c), group: 2 },
        { task: 'lay', face: wall(c), aim: low(2), tool: 'trowel', min: 1.6, weight: 1, group: 2 },
        { task: 'tap', face: wall(c), aim: low(2), tool: 'hammer', min: 1.6, weight: 2, group: 2 }
      )
    phase(p, h, items, begin, tall ? toLadder : seconds, segs)
  } else if (j === 1) {
    // Stone and mortar to the corner by the left front wall, where the mason takes it.
    const trip = (g: number, load: Load): Item[] => [
      { walk: to(load === 'stone' ? stone : tub), group: g },
      load === 'stone'
        ? { task: 'lift', face: Math.PI / 2, aim: 0.15, load, tool: 'none', min: 2, weight: 0, group: g }
        : { task: 'stir', face: Math.PI / 2, aim: 0.25, tool: 'hoe', load, min: 1.6, weight: 1, group: g },
      { walk: [pocket[0], pocket[1]], group: g },
      { task: 'set', face: [-w + 0.3, d], aim: 0.05, load: 'none', tool: 'none', min: 1.6, weight: 0, group: g },
      { walk: [pocket[0], stone], group: g },
    ]
    phase(
      p,
      h,
      [
        { task: 'stir', face: Math.PI / 2, aim: 0.25, tool: 'hoe', min: 1, weight: 1 },
        ...trip(1, 'stone'),
        ...trip(2, 'bucket'),
        ...trip(3, 'stone'),
      ],
      at(1),
      groundUntil,
      segs
    )
  } else {
    phase(
      p,
      h,
      [
        { task: 'saw', face: 0, aim: 0.45, tool: 'saw', min: 1.5, weight: 1 },
        { walk: [timber], group: 1 },
        { task: 'lift', face: 0, aim: 0.12, load: 'beam', tool: 'none', min: 2.2, weight: 0, group: 1 },
        { walk: [sawing], group: 1 },
        { task: 'set', face: 0, aim: 0.45, load: 'none', min: 1.6, weight: 0, group: 1 },
        { task: 'hew', face: 0, aim: 0.45, tool: 'axe', min: 1.5, weight: 1.5, group: 1 },
      ],
      at(1),
      groundUntil,
      segs
    )
  }
  if (!tall) return segs
  // ---- walls from the scaffold: up the ladder while the next course is
  // laid, the last ones from the lowest lift, the roof from the top one
  if (j === 0) {
    // Along the boards' shadow and out past the end of the scaffold, never
    // through its poles, braces or the ladder.
    const gate: P = [-w - 0.3, d + 0.33]
    const ladderWay = (q: P): P[] => {
      const rest: P[] = [gate, [gate[0], foot[1]], foot]
      if (inFront(q)) return [[q[0], d + 0.33], ...rest]
      if (onRight(q)) return [[w + 0.34, q[1]], [w + 0.34, d + 0.33], ...rest]
      return [...to([gate[0], foot[1]])(q), foot]
    }
    const u: P = [p.ladder[0] + 0.5, d + 0.33],
      v = boards(n > 1 ? 0 : 1)
    const climb = phase(
      p,
      h,
      [{ walk: ladderWay }, { task: 'look', face: [p.ladder[0], 0], aim: 1, tool: 'none', min: 0.3, weight: 1 }],
      toLadder,
      at(3),
      segs,
      (at(5) - at(3)) * 0.3
    )
    const roof = phase(
      p,
      h,
      [
        { climb: h1 },
        { walk: [landing, u] },
        { task: 'lay', face: [u[0], d - 1], aim: low(4) - h1, tool: 'trowel', min: 1, weight: 1 },
        { task: 'tap', face: [u[0], d - 1], aim: low(4) - h1, tool: 'hammer', min: 1, weight: 2 },
        { walk: [v], group: 1 },
        { task: 'tap', face: [v[0], d - 1], aim: low(4) - h1, tool: 'hammer', min: 1, weight: 2, group: 1 },
      ],
      climb,
      at(5),
      segs,
      (seconds - at(5)) * 0.4
    )
    // ---- the roof; when it is done, so is the house, and he with it
    const x: P = [p.ladder[0] + 0.55, d + 0.33]
    const up: Item[] =
      hTop > h1 + 0.01 ? [{ walk: [landing, top(h1)] }, { climb: hTop }, { walk: [landing, x] }] : [{ walk: [x] }]
    phase(
      p,
      h,
      [
        ...up,
        { task: 'nail', face: [x[0], d - 1], aim: 0.78, tool: 'hammer', min: 1.5, weight: 2 },
        { walk: [boards(0)], group: 1 },
        { task: 'nail', face: [boards(0)[0], d - 1], aim: 0.82, tool: 'hammer', min: 1.5, weight: 2, group: 1 },
        { walk: [boards(3)], group: 2 },
        { task: 'nail', face: [boards(3)[0], d - 1], aim: 0.8, tool: 'hammer', min: 1.5, weight: 2, group: 2 },
        { task: 'look', face: [0, d - 1], aim: 1.2, tool: 'none', min: 1, weight: 0.3, group: 3 },
      ],
      roof,
      seconds,
      segs
    )
    return segs
  }
  if (j === 1) {
    // Stone to the lower lift, then shingles to the top one, up the ladder.
    const up = (load: Load, pile: P, height: number, g: number, face: number): Item[] => [
      { walk: to(pile), group: g },
      { task: 'lift', face, aim: 0.15, load, tool: 'none', min: 2, weight: 0, group: g },
      { walk: to(stand), group: g },
      { walk: [foot], group: g },
      { climb: height, group: g },
      { walk: [landing, [p.ladder[0] - 0.36, d + 0.33]], group: g },
      { task: 'set', face: Math.PI, aim: 0.05, load: 'none', min: 1.6, weight: 0, group: g },
      { walk: [landing, top(height)], group: g },
      { climb: 0, group: g },
      { walk: [stand], group: g },
      { task: 'look', face: [p.ladder[0], 0], aim: 1.2, tool: 'none', min: 0.5, weight: 0.3, group: g },
    ]
    const stir: Item = { task: 'stir', face: Math.PI / 2, aim: 0.25, tool: 'hoe', min: 0.5, weight: 1 }
    phase(
      p,
      h,
      [
        { walk: to(tub) },
        stir,
        ...up('stone', stone, h1, 1, Math.PI / 2),
        { walk: to(tub), group: 2 },
        { ...stir, group: 2 },
        ...up('shingles', shingles, hTop, 2, 0),
      ],
      at(3),
      seconds,
      segs
    )
    return segs
  }
  // The carpenter: joists and rafters cut at the horse, carried to the front.
  const lean: P = [p.ladder[0] + 0.7, F]
  const beam = (g: number): Item[] => [
    { walk: [timber], group: g },
    { task: 'lift', face: 0, aim: 0.12, load: 'beam', tool: 'none', min: 2.2, weight: 0, group: g },
    { walk: to(lean), group: g },
    { task: 'set', face: Math.PI, aim: 0.05, load: 'none', tool: 'none', min: 1.6, weight: 0, group: g },
    { walk: to(sawing), group: g },
  ]
  phase(
    p,
    h,
    [
      { walk: to(sawing) },
      { task: 'hew', face: 0, aim: 0.45, tool: 'axe', min: 1.5, weight: 1 },
      ...beam(1),
      { task: 'saw', face: 0, aim: 0.45, tool: 'saw', min: 1.5, weight: 1, group: 2 },
    ],
    at(3),
    at(5),
    segs
  )
  phase(
    p,
    h,
    [
      { walk: to(sawing) },
      { task: 'saw', face: 0, aim: 0.45, tool: 'saw', min: 1.5, weight: 1 },
      ...beam(1),
      { task: 'hew', face: 0, aim: 0.45, tool: 'axe', min: 1.5, weight: 1, group: 2 },
      { walk: to([R, F - 0.3]), group: 3 },
    ],
    at(5),
    seconds,
    segs
  )
  void BL
  void BR
  return segs
}

const scripts = new Map<string, Seg[]>()
/** Where worker j of a site is at game time t (seconds), and what he does.
 * `done` is the progress of the build at that time, between two ticks;
 * `entry` where the first of them came onto the site, in the house's frame. */
export function mason(b: Building, i: number, j: number, done = progress(b), entry?: [number, number]): Pose {
  const p = plot(b.kind)
  const n = crew(b.kind)
  const seconds = Math.max(4, b.duration / 10)
  if (great(b.kind)) {
    const key = 'church:' + j + ':' + seconds + ':' + (b.doing > 0)
    let segs = scripts.get(key)
    if (!segs) scripts.set(key, (segs = church(p, j, seconds, b.doing > 0)))
    return resolve(segs, done * seconds, p, i * 10 + j * 3, b.kind, 0)
  }
  const from: P = entry ? [Math.max(-p.w, Math.min(p.w, entry[0])), p.front] : [-p.w * 0.55, p.front]
  const key = b.kind + ':' + j + ':' + n + ':' + seconds + ':' + from[0].toFixed(1)
  let segs = scripts.get(key)
  if (!segs) {
    if (scripts.size > 300) scripts.clear()
    scripts.set(key, (segs = script(p, j, n, seconds, from)))
  }
  const stage = stepAt(b.kind, done)
  const pose = resolve(segs, done * seconds, p, i * 10 + j * 3, b.kind, stage)
  // From the ground the work is where the wall now ends, as far as he reaches.
  if (!pose.perched && (pose.task === 'lay' || pose.task === 'tap') && stage > 0) {
    const reach = (s: number) => Math.max(0.1, Math.min(1.05, Math.min(rise(b.kind, s), p.eave) - 0.04))
    // When the next course appears, the hands follow it in a moment, not at once.
    const k = Math.min(1, ((done - stepStart(b.kind, stage)) * seconds) / 0.6)
    pose.aim = reach(stage - 1) + (reach(stage) - reach(stage - 1)) * k * k * (3 - 2 * k)
  }
  return pose
}

function resolve(segs: Seg[], time: number, p: Plot, n: number, kind: Kind, stage: number): Pose {
  let i = 0
  while (i < segs.length - 1 && time >= segs[i].t1) i++
  const s = segs[i],
    before = segs[Math.max(0, i - 1)]
  const since = Math.max(0, time - s.t0),
    length = s.t1 - s.t0
  const turn = smooth(Math.min(1, since / Math.min(0.45, length)))
  const pose: Pose = {
    x: s.at[0],
    z: s.at[1],
    yaw: s.yaw,
    y: s.y,
    perched: s.y > 0,
    task: s.task,
    since,
    length,
    before: before.task,
    pace: 0,
    travelled: 0,
    rungs: 0,
    load: s.load,
    tool: s.tool,
    aim: s.aim,
    n,
  }
  if (s.path && s.lengths) {
    // Walk at an even pace; ease into and out of the stride.
    const total = s.lengths[s.lengths.length - 1]
    const u = Math.min(total, Math.max(0, (since - 0.12) / Math.max(0.01, length - 0.25)) * total)
    const [x, z] = along(s.path, s.lengths, u)
    const [ax, az] = along(s.path, s.lengths, Math.min(total, u + 0.18))
    const [bx, bz] = along(s.path, s.lengths, Math.max(0, u - 0.04))
    pose.x = x
    pose.z = z
    const yaw = Math.hypot(ax - bx, az - bz) > 1e-4 ? Math.atan2(ax - bx, az - bz) : s.yaw
    pose.yaw = blend(s.from, yaw, turn)
    pose.pace = Math.min(1, u / 0.1, (total - u) / 0.1)
    pose.travelled = u
  } else if (s.climb) {
    // Up or down the ladder, a little behind its rungs, facing it.
    const [y0, y1] = s.climb
    const y = y0 + (y1 - y0) * Math.min(1, since / Math.max(0.01, length))
    pose.x = p.ladder[0]
    pose.z = ladderZ(p, y) + 0.16
    pose.y = y
    pose.perched = y > 0.01
    pose.yaw = blend(s.from, Math.PI, turn)
    pose.rungs = y / RUNG
  } else pose.yaw = blend(s.from, s.yaw, turn)
  // Boards that are not there (yet) are not stood on.
  if (pose.perched && !s.climb && pose.y > lift(lifts(kind, stage)) + 0.01) pose.y = lift(lifts(kind, stage))
  return pose
}
function along(path: P[], lengths: number[], u: number): P {
  for (let i = 1; i < path.length; i++)
    if (u <= lengths[i]) {
      const f = (u - lengths[i - 1]) / Math.max(1e-4, lengths[i] - lengths[i - 1])
      return [path[i - 1][0] + (path[i][0] - path[i - 1][0]) * f, path[i - 1][1] + (path[i][1] - path[i - 1][1]) * f]
    }
  return path[path.length - 1]
}
const smooth = (x: number) => x * x * (3 - 2 * x)
function blend(a: number, b: number, f: number) {
  const d = Math.atan2(Math.sin(b - a), Math.cos(b - a))
  return a + d * f
}
/** What a site sounds like now, from its busiest worker. */
export function din(b: Building, i: number, done = progress(b)): { task: Task; n: number; left: number } | null {
  if (b.phase !== 'building' || b.waits || great(b.kind)) return null
  let best: Pose | null = null
  for (let j = 0; j < crew(b.kind); j++) {
    const pose = mason(b, i, j, done)
    const left = Math.max(0, pose.length - pose.since)
    if (pose.task === 'tap' || pose.task === 'nail' || pose.task === 'peg')
      return { task: pose.task, n: pose.n, left }
    if (!best || pose.task === 'saw' || pose.task === 'hew') best = pose
  }
  return best && { task: best.task, n: best.n, left: Math.max(0, best.length - best.since) }
}

/** The church, a stage of it: a mason at the front wall, a carrier with
 * stone and mortar from the yard to him, a carpenter at the trestle who takes
 * beams to the hoist at the back once the walls rise. All of them keep to the
 * ground, clear of the stores, the hoist and the timber (church.ts). */
function church(p: Plot, j: number, seconds: number, walls: boolean): Seg[] {
  // Everything inside the churchyard wall (church.ts, close = 2.25).
  // Beneath the boards in front of the nave, and the gap between the poles.
  const A: P = [-0.65, 1.15],
    C: P = [0.95, 1.15],
    gap: P = [0.75, 1.5],
    pick: P = [0.5, 1.75],
    stones: P = [1.1, 1.75],
    near: P = [0.2, 1.25]
  // Behind the nave: between its wall and the timber, round to the hoist.
  const hoist: P = [0.4, -1.45],
    drop: P = [1.05, -1.55],
    sawing: P = [p.horse[0] + 0.3, p.horse[1] - 0.55],
    logs: P = [-0.8, -1.55],
    lane = -0.95
  const aim = walls ? 0.95 : 0.12
  const wall = (q: P): P => [q[0], 0]
  const h: Hand = {
    at: j === 0 ? A : j === 1 ? pick : sawing,
    yaw: j === 2 ? 0 : Math.PI,
    y: 0,
    load: 'none',
    tool: 'none',
  }
  const segs: Seg[] = []
  let items: Item[]
  if (j === 0) {
    const fetch = (g: number, to: P): Item[] => [
      { walk: [gap, pick], group: g },
      { task: 'lift', face: stones, aim: 0.15, load: 'stone', tool: 'none', min: 2, weight: 0, group: g },
      { walk: [gap, to], group: g },
      { task: 'set', face: wall(to), aim, load: 'none', tool: 'none', min: 1.4, weight: 0, group: g },
      { task: 'lay', face: wall(to), aim, tool: 'trowel', min: 1.6, weight: 1, group: g },
      { task: 'tap', face: wall(to), aim, tool: 'hammer', min: 1.6, weight: 2, group: g },
    ]
    items = [
      { task: 'lay', face: wall(A), aim, tool: 'trowel', min: 1.6, weight: 1 },
      { task: 'tap', face: wall(A), aim, tool: 'hammer', min: 1.6, weight: 2 },
      { walk: [C] },
      { task: 'lay', face: wall(C), aim, tool: 'trowel', min: 1.6, weight: 1 },
      { task: 'tap', face: wall(C), aim, tool: 'hammer', min: 1.6, weight: 2 },
      ...fetch(1, C),
      { walk: [A], group: 2 },
      { task: 'tap', face: wall(A), aim, tool: 'hammer', min: 1.6, weight: 2, group: 2 },
      { task: 'look', face: [0, 0], aim: 2, tool: 'none', min: 1, weight: 0.4, group: 3 },
      ...fetch(4, C),
    ]
  } else if (j === 1) {
    // Stone from the yard to the foot of the front wall, where the mason takes it.
    const trip = (g: number): Item[] => [
      { task: 'lift', face: stones, aim: 0.15, load: 'stone', tool: 'none', min: 2, weight: 0, group: g },
      { walk: [gap, near], group: g },
      { task: 'set', face: wall(near), aim: 0.05, load: 'none', tool: 'none', min: 1.6, weight: 0, group: g },
      { walk: [gap, pick], group: g },
      { task: 'look', face: [0, 0], aim: 1.5, tool: 'none', min: 0.8, weight: 1, group: g },
    ]
    items = [...trip(0), ...trip(1), ...trip(2), ...trip(3), ...trip(4)]
  } else {
    // Beams from the stack to the trestle, and up with the hoist once the walls rise.
    const there: P[] = walls ? [[logs[0], lane], [drop[0], lane], drop] : [sawing]
    const back: P[] = walls ? [[drop[0], lane], [logs[0], lane], sawing] : [sawing]
    const beam = (g: number): Item[] => [
      { walk: [logs], group: g },
      { task: 'lift', face: Math.PI / 2, aim: 0.12, load: 'beam', tool: 'none', min: 2.2, weight: 0, group: g },
      { walk: there, group: g },
      {
        task: 'set',
        face: walls ? hoist : 0,
        aim: walls ? 0.3 : 0.45,
        load: 'none',
        tool: 'none',
        min: 1.6,
        weight: 0,
        group: g,
      },
      { walk: back, group: g },
    ]
    items = [
      { task: 'saw', face: 0, aim: 0.45, tool: 'saw', min: 2, weight: 1 },
      { task: 'hew', face: 0, aim: 0.45, tool: 'axe', min: 2, weight: 1.5 },
      ...beam(1),
      { task: 'saw', face: 0, aim: 0.45, tool: 'saw', min: 2, weight: 1, group: 1 },
      { task: 'look', face: 0, aim: 1, tool: 'none', min: 1, weight: 0.3, group: 2 },
      ...beam(3),
      { task: 'hew', face: 0, aim: 0.45, tool: 'axe', min: 2, weight: 1.5, group: 3 },
    ]
  }
  phase(p, h, items, 0, seconds, segs)
  return segs
}
