import { type Building, type Kind, built } from '../state'
import { HouseKit } from './details'
import { Kit, type Vec } from './kit'
import { LIFT, type Plot, great, lift, lifts, plot, rise, step } from './siteplan'
export {
  LIFT,
  STEPS,
  body,
  great,
  lift,
  lifts,
  plot,
  progress,
  rise,
  step,
  stepAt,
  stepStart,
  type Plot,
} from './siteplan'
import { Skin } from './materials'
import { Oak, Wood, tint } from './palette'
import { bucket, implement, ladder, rough } from './props'
import { Random } from './random'
import { hewn, limb, paint, scaled, stone } from './sculpt'

/** Everything that changes the model of a building besides its place. */
/** What the world was last refreshed for: the season, and per side how full
 * the barns are (0 to 2), the hunger and the harvest (-1 lean, 1 fat). */
export const almanac = { season: 0, fill: [0, 0], hunger: [0, 0], crop: 0 }
/** The harvest as the fields show it: only summer and autumn differ. */
export const harvest = () => (almanac.season === 1 || almanac.season === 2 ? almanac.crop : 0)

export function look(b: Building, side = 0) {
  if (built(b)) {
    const sign = b.refit > 0 ? 'r' : b.master ? 'm' : b.loads >= 12 ? 'p' : ''
    const kind =
      b.kind === 'mine'
        ? 'v' + (b.vein ?? 0)
        : b.kind === 'hops' || b.kind === 'vineyard'
          ? 'y' + almanac.season
          : b.kind === 'barn'
            ? 'f' + almanac.fill[side]
            : b.kind === 'bakery' && almanac.hunger[side] >= 3
              ? 'h'
              : ''
    return kind + sign + (b.gone ? 'x' : '')
  }
  const idle = b.waits ? 'w' : ''
  return great(b.kind) && b.phase === 'building' ? 'g' + b.doing + '.' + step(b) + idle : 's' + step(b) + idle
}
/** The craft is at work: bellows, smoke and the glow follow this. */
export function busy(b: Building) {
  if (!built(b)) return b.phase === 'building' && !b.waits
  return b.on && (b.phase === 'working' || b.phase === 'delivering')
}

/** Poles lashed to ledgers, boards on the working lift, braces between. */
export function scaffold(m: Kit, x0: number, x1: number, z: number, top: number, out: number, seed: number) {
  const r = new Random(seed)
  const n = Math.max(2, Math.round((x1 - x0) / 1.05))
  // Ledgers every half lift, boards only on the full lifts (siteplan.ts, LIFT).
  const ledgers = Math.max(1, Math.floor((top - 0.15) / (LIFT / 2)))
  const lifts = Math.max(1, Math.floor((top - 0.15) / LIFT))
  const crown = Math.max(top, lifts * LIFT) + 0.35
  const pole = (x: number, d: number) => {
    const lean = r.n(-0.02, 0.02)
    limb(
      m,
      [
        { p: [x, -0.15, z + d], r: 0.032 },
        { p: [x + lean, crown, z + d + lean], r: 0.025 },
      ],
      5,
      tint(0x8a6a48, r.n(0.85, 1.15)),
      Skin.Wood
    )
  }
  for (let i = 0; i <= n; i++) {
    const x = x0 + ((x1 - x0) * i) / n
    pole(x, out)
    pole(x, out + 0.42)
  }
  for (let j = 1; j <= Math.max(ledgers, lifts * 2); j++) {
    const y = (j * LIFT) / 2
    for (const d of [out, out + 0.42])
      m.tube(
        [x0 - 0.12, y, z + d],
        [x1 + 0.12, y + r.n(-0.02, 0.02), z + d],
        0.02,
        0.02,
        tint(0x7f6040, r.n(0.9, 1.1)),
        Skin.Wood,
        5
      )
    if (j % 2) continue
    for (let i = 0; i <= n; i++) {
      const x = x0 + ((x1 - x0) * i) / n
      m.tube([x, y + 0.025, z + out - 0.08], [x, y + 0.025, z + out + 0.5], 0.017, 0.017, 0x6f5236, Skin.Wood, 4)
      // Hemp lashings at the knots.
      m.cylinder(x, y - 0.035, z + out, 0.04, 0.04, 0.07, 0xb79a68, 6)
    }
  }
  // Boards lie on every lift, so the lower one stays when the next is put up.
  rough(() => {
    for (let j = 1; j <= lifts; j++) {
      const y = j * LIFT + 0.05
      for (let k = 0; k < 3; k++)
        m.box(
          (x0 + x1) / 2 + r.n(-0.05, 0.05),
          y + 0.012 * (k % 2),
          z + out + 0.07 + k * 0.13,
          x1 - x0 + 0.3,
          0.035,
          0.12,
          tint(0xa98258, r.n(0.82, 1.08)),
          Skin.Wood,
          0.8
        )
    }
  })
  for (let i = 0; i < n; i++) {
    const a = x0 + ((x1 - x0) * i) / n,
      b = x0 + ((x1 - x0) * (i + 1)) / n
    if (i % 2 === 0)
      m.tube(
        [a, 0.05, z + out + 0.44],
        [b, Math.min(top, 1.25), z + out + 0.44],
        0.015,
        0.015,
        0x76583a,
        Skin.Wood,
        4
      )
  }
}

/** Squared stone, a mortar tub, timber and sand: what the site needs next. */
export function yard(m: HouseKit, x: number, z: number, idle: boolean, seed: number) {
  const r = new Random(seed)
  for (let j = 0; j < 2; j++)
    for (let i = 0; i < 3 - j; i++)
      hewn(
        m,
        x + (i - 1 + j * 0.5) * 0.34,
        j * 0.2,
        z,
        0.32,
        0.19,
        0.26,
        r.n(-0.08, 0.08),
        tint(0xcdbf9f, r.n(0.9, 1.06)),
        i + j * 5 + seed
      )
  if (idle) {
    // A sheet thrown over the stone and weighed down: nobody works today.
    m.finish(k => {
      const pts: Vec[] = [],
        idx: number[] = [],
        tone: Vec[] = []
      const n = 6
      for (let j = 0; j <= n; j++)
        for (let i = 0; i <= n; i++) {
          const u = i / n - 0.5,
            v = j / n - 0.5
          const h =
            Math.max(0, 0.44 - 0.6 * Math.max(Math.abs(u) * 1.3, Math.abs(v) * 2.1) ** 1.6) +
            0.02 * Math.sin(i * 2 + j)
          pts.push([x + u * 1.25, h, z + v * 0.6])
          tone.push(scaled(paint(0xa89a7a), 0.82 + 0.18 * Math.sin(i * 1.3 + j * 0.7)))
          if (i && j) {
            const p = j * (n + 1) + i
            idx.push(p - n - 2, p, p - 1, p - n - 2, p - n - 1, p)
          }
        }
      k.patch(pts, idx, tone, Skin.Fabric, 0.4)
      stone(k, [x - 0.5, 0.06, z + 0.25], [0.09, 0.07, 0.08], 0x958b7c, { seed: 3, detail: 1 })
      stone(k, [x + 0.52, 0.06, z - 0.2], [0.1, 0.07, 0.09], 0x958b7c, { seed: 4, detail: 1 })
    })
  }
  // Lime in a tub with the hoe left in it.
  rough(() => {
    m.box(x + 0.85, 0.12, z + 0.05, 0.5, 0.22, 0.34, tint(Oak, 0.86), Skin.Board, 0.6)
    m.box(x + 0.85, 0.215, z + 0.05, 0.44, 0.02, 0.28, 0xd9d4c6, Skin.Plaster)
  })
  m.blob(x + 0.5, 0, z + 0.55, 0.32, 0.17, 0.26, 0xcbb07a, 0.7, 0.12, Skin.Rock)
  if (!idle) implement(m, 'shovel', [x + 0.5, 0.1, z + 0.48], [x + 0.62, 0.72, z + 0.3])
}

/** Corners are raised ahead of the walls between them, a course or two. */
function leading(p: Plot, base: number, walls: boolean) {
  if (!walls) return () => base
  return (x: number, z: number) => {
    const corner = Math.hypot(Math.max(0, Math.abs(x) - p.w + 0.55), Math.max(0, Math.abs(z) - p.d + 0.55))
    return base + 0.1 * Math.min(1, corner / 0.45)
  }
}
/** Squared stone in two rows along z, fewer with every course laid. */
function stones(m: HouseKit, x: number, z: number, count: number, seed: number) {
  const r = new Random(seed)
  let n = 0
  for (let j = 0; j < 2; j++)
    for (let i = 0; i < 3 - j; i++) {
      if (n++ >= count) return
      hewn(
        m,
        x + r.n(-0.03, 0.03),
        j * 0.2,
        z + (i - 1 + j * 0.5) * 0.34,
        0.26,
        0.19,
        0.32,
        r.n(-0.08, 0.08),
        tint(0xcdbf9f, r.n(0.9, 1.06)),
        i + j * 5 + seed
      )
    }
}
/** Squared beams on two sleepers, along x. */
function beams(m: HouseKit, x: number, z: number, count: number, seed: number) {
  const r = new Random(seed * 7 + 3)
  for (const s of [-1, 1]) m.beam([x + s * 0.45, 0.03, z - 0.3], [x + s * 0.45, 0.03, z + 0.3], 0.06, Oak)
  for (let k = 0; k < count; k++) {
    const row = k < 4 ? 0 : 1,
      i = row ? k - 4 : k
    const zz = z + (i - 1.5 + row * 0.5) * 0.13 + r.n(-0.01, 0.01),
      y = 0.1 + row * 0.085,
      a = r.n(-0.05, 0.05)
    m.beam([x - 0.68, y, zz - a], [x + 0.68, y, zz + a], 0.08, tint(0xb08454, r.n(0.85, 1.08)), 0.075)
  }
}
/** Bound bundles of riven shingles. */
function bundles(m: HouseKit, x: number, z: number, count: number, seed: number) {
  const r = new Random(seed * 5 + 1)
  for (let k = 0; k < count; k++) {
    const i = k % 3,
      j = Math.floor(k / 3)
    const bx = x + (i - 1) * 0.24 + j * 0.12,
      y = 0.07 + j * 0.13
    m.box(bx, y, z + r.n(-0.02, 0.02), 0.2, 0.13, 0.34, tint(0xa98a62, r.n(0.85, 1.1)), Skin.Board, 0.6)
    for (const s of [-1, 1]) m.box(bx, y, z + s * 0.1, 0.21, 0.135, 0.02, 0x6b5235, Skin.Plain)
  }
}

/** A building site of any house. The finished model is built first and cut
 * down to the height the masons have reached; above it stand poles and boards.
 * The stacks shrink as their stone, timber and shingles go into the walls. */
export function site(m: HouseKit, kind: Kind, stage: number, idle: boolean, seed = 1) {
  const whole = m.extent()
  const top = whole.hi[1]
  const p = plot(kind)
  const { w, d } = p
  const level = rise(kind, stage, top)
  const walls = stage > 0 && stage <= 4
  const cut = leading(p, level, walls)
  const keep = m.ground ?? { v: 0, i: 0 }
  m.clip(cut, keep)
  const work = m.work.splice(0)
  for (const job of work)
    m.work.push((k, royal) => {
      const from = k.mark()
      job(k, royal)
      k.clip(cut, from)
    })
  m.smoke.length = m.lights.length = m.flags.length = m.fumes.length = m.fires.length = m.motors.length = 0
  m.sails = undefined
  const r = new Random(seed * 31 + 7)
  if (stage === 0) {
    // Pegs and a line mark the walls; the first stones lie ready.
    const corners: Vec[] = [
      [-w, 0, -d],
      [w, 0, -d],
      [w, 0, d],
      [-w, 0, d],
    ]
    for (const c of corners) m.beam([c[0], -0.1, c[2]], [c[0], 0.32, c[2]], 0.04, Wood)
    for (let i = 0; i < 4; i++) {
      const a = corners[i],
        b = corners[(i + 1) % 4]
      m.tube([a[0], 0.28, a[2]], [b[0], 0.28, b[2]], 0.005, 0.005, 0xe8dcc0, Skin.Plain, 3)
    }
  }
  const n = lifts(kind, stage)
  if (n > 0) {
    const reach = Math.min(rise(kind, stage), p.eave) + 0.05
    scaffold(m, -w + 0.05, w - 0.05, d, reach, 0.12, seed)
    m.at(0, 0, 0, Math.PI / 2, () => scaffold(m, -d + 0.1, d - 0.1, w, reach, 0.12, seed + 3))
    // Nearly upright against the outer poles (masons.ts, ladderZ), above the top boards.
    const head = lift(n) + 0.55
    if (!idle)
      ladder(m, [p.ladder[0], 0, d + 0.74], [p.ladder[0], head, d + 0.74 - 0.17 * Math.min(1, head / 1.9)], 0.28)
  }
  // What is still to be built lies ready, less with every step.
  stones(m, p.stones[0], p.stones[1], [5, 5, 5, 4, 2, 1, 0][stage], seed)
  if (stage <= 4) {
    rough(() => {
      const [x, z] = p.tub
      m.box(x, 0.12, z, 0.34, 0.22, 0.5, tint(Oak, 0.86), Skin.Board, 0.6)
      m.box(x, 0.215, z, 0.28, 0.02, 0.44, 0xd9d4c6, Skin.Plaster)
    })
    m.blob(-w - 0.45, 0, -d - 0.5, 0.24, 0.14, 0.22, 0xcbb07a, 0.7, 0.12, Skin.Rock)
  }
  beams(m, p.timber[0], p.timber[1], [6, 6, 6, 5, 3, 2, 1][stage], seed)
  if (stage >= 3) bundles(m, p.shingles[0], p.shingles[1], [0, 0, 0, 5, 5, 3, 1][stage], seed)
  if (idle) {
    // A sheet over the stone, tools lie where they were dropped, the ladder is down.
    implement(m, 'pick', [-w * 0.2, 0.02, d + 0.7], [-w * 0.2 + 0.55, 0.05, d + 0.42])
    implement(m, 'hammer', [w * 0.4, 0.02, d + 0.62], [w * 0.4 + 0.35, 0.04, d + 0.75])
    if (stage > 0) ladder(m, [-w * 0.6, 0.03, d + 0.5], [w * 0.2, 0.05, d + 0.62], 0.28)
  } else {
    implement(m, 'shovel', [-w - 0.5, 0.12, -d - 0.48], [-w - 0.34, 0.74, -d - 0.3])
    bucket(m, -w - 0.22, 0, p.tub[1], 0.9, false)
  }
  // Chips of stone where the masons dress it.
  for (let i = 0; i < 6; i++)
    hewn(
      m,
      p.stones[0] + r.n(-0.2, 0.25),
      0,
      p.stones[1] + r.n(-0.6, 0.6),
      r.n(0.06, 0.11),
      0.04,
      r.n(0.05, 0.09),
      r.n(0, 3),
      0xcabd9d,
      i + 40
    )
}
