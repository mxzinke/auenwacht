import { type Building, type Kind, built, clamp, radius } from '../state'
import { HouseKit, timber } from './details'
import { Kit, type Vec } from './kit'
import { Skin } from './materials'
import { Oak, Wood, tint } from './palette'
import { bucket, implement, ladder, rough, sack } from './props'
import { Random } from './random'
import { hewn, limb, paint, scaled, stone } from './sculpt'

/** How far the masons are with the house in hand: 0 staked out, 1 to 3 rising. */
export function step(b: Building) {
  if (b.phase !== 'building') return 0
  if (b.waits && b.left <= 1) return 0
  const done = clamp(1 - b.left / Math.max(1, b.duration))
  return done < 1 / 3 ? 1 : done < 2 / 3 ? 2 : 3
}
/** Works with stages: a church or the minster. */
export const great = (k: Kind) => k === 'church' || k === 'minster'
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
/** Half width, half depth and eave of the body of a house, for fittings added later. */
export function body(kind: Kind): [number, number, number] | null {
  const b = bodies[kind]
  return b ? [b[0], b[1], eaves[kind] ?? 1.55] : null
}
/** The craft is at work: bellows, smoke and the glow follow this. */
export function busy(b: Building) {
  if (!built(b)) return b.phase === 'building' && !b.waits
  return b.on && (b.phase === 'working' || b.phase === 'delivering')
}

/** Half sizes of the house body, so the scaffold stands clear of it. */
const bodies: Partial<Record<Kind, [number, number]>> = {
  house: [1.36, 1.1],
  woodcutter: [1.36, 1.1],
  bakery: [1.36, 1.1],
  smithy: [1.55, 1.1],
  farm: [1.6, 1.26],
  gable: [1.24, 1.08],
  mill: [1.3, 1.3],
  stable: [1.75, 1.2],
  church: [1.75, 0.95],
  tower: [0.8, 0.8],
  fisher: [1.05, 0.95],
  mason: [1.2, 0.9],
  kiln: [1.0, 1.0],
  smelter: [1.05, 0.95],
  armoury: [1.42, 1.08],
  powder: [1.0, 0.85],
  sawmill: [1.0, 0.8],
  brewery: [1.2, 0.95],
  tavern: [1.4, 0.95],
  press: [1.2, 0.85],
  sheepfold: [1.6, 1.7],
  barn: [1.15, 0.95],
  hunter: [1.15, 0.85],
  tannery: [1.2, 1.5],
  weaver: [1.2, 1.2],
}
const eaves: Partial<Record<Kind, number>> = {
  farm: 1.87,
  gable: 2.1,
  mill: 2.2,
  stable: 1.7,
  tower: 2.4,
  market: 1.2,
  church: 1.95,
  drill: 0.6,
  kiln: 0.6,
  quarry: 0.9,
  mine: 0.8,
  smelter: 1.3,
  powder: 1.2,
  sawmill: 1.38,
  hops: 0.5,
  brewery: 1.7,
  tavern: 1.4,
  vineyard: 0.5,
  press: 1.55,
  sheepfold: 0.82,
  barn: 2.6,
  hunter: 1.25,
  tannery: 1.05,
  weaver: 1.6,
}

/** Poles lashed to ledgers, boards on the working lift, braces between. */
export function scaffold(m: Kit, x0: number, x1: number, z: number, top: number, out: number, seed: number) {
  const r = new Random(seed)
  const n = Math.max(2, Math.round((x1 - x0) / 1.05))
  const lifts = Math.max(1, Math.floor((top - 0.15) / 0.62))
  const pole = (x: number, d: number) => {
    const lean = r.n(-0.02, 0.02)
    limb(
      m,
      [
        { p: [x, -0.15, z + d], r: 0.032 },
        { p: [x + lean, top + 0.35, z + d + lean], r: 0.025 },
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
  for (let j = 1; j <= lifts; j++) {
    const y = Math.min(top, j * 0.62)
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
    for (let i = 0; i <= n; i++) {
      const x = x0 + ((x1 - x0) * i) / n
      m.tube([x, y + 0.025, z + out - 0.08], [x, y + 0.025, z + out + 0.5], 0.017, 0.017, 0x6f5236, Skin.Wood, 4)
      // Hemp lashings at the knots.
      m.cylinder(x, y - 0.035, z + out, 0.04, 0.04, 0.07, 0xb79a68, 6)
    }
  }
  // Boards lie on the highest lift that is below the work.
  const y = Math.min(top, lifts * 0.62) + 0.05
  rough(() => {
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

/** A building site of any house. The finished model is built first and cut
 * down to the height the masons have reached; above it stand poles and boards. */
export function site(m: HouseKit, kind: Kind, stage: number, idle: boolean, seed = 1) {
  const whole = m.extent()
  const top = whole.hi[1]
  const eave = Math.min(eaves[kind] ?? 1.55, top * 0.62)
  const level = [0.1, Math.min(0.85, eave * 0.55), eave, eave + (top - eave) * 0.5][stage]
  const keep = m.ground ?? { v: 0, i: 0 }
  m.clip(() => level, keep)
  const work = m.work.splice(0)
  for (const w of work)
    m.work.push((k, royal) => {
      const from = k.mark()
      w(k, royal)
      k.clip(() => level, from)
    })
  m.smoke.length = m.lights.length = m.flags.length = m.fumes.length = m.fires.length = m.motors.length = 0
  m.sails = undefined
  const [w, d] = bodies[kind] ?? [radius(kind) * 0.72, radius(kind) * 0.58]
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
  } else if (level > 0.7) {
    scaffold(m, -w + 0.05, w - 0.05, d, Math.min(top, level + 0.05), 0.12, seed)
    m.at(0, 0, 0, Math.PI / 2, () => scaffold(m, -d + 0.1, d - 0.1, w, Math.min(top, level + 0.05), 0.12, seed + 3))
    if (!idle) ladder(m, [w * 0.35, 0, d + 0.85], [w * 0.3, Math.min(level, 2.4) + 0.4, d + 0.6], 0.28)
  }
  const sx = -w - 0.55
  yard(m, sx + 0.1, -d * 0.2, idle, seed)
  timber(m, w + 0.3, 0, -d * 0.3 + 0.1, 3)
  if (idle) {
    // Tools lie where they were dropped, the ladder is down.
    implement(m, 'pick', [-w * 0.2, 0.02, d + 0.7], [-w * 0.2 + 0.55, 0.05, d + 0.42])
    implement(m, 'hammer', [w * 0.4, 0.02, d + 0.62], [w * 0.4 + 0.35, 0.04, d + 0.75])
    if (stage > 0) ladder(m, [-w * 0.6, 0.03, d + 0.5], [w * 0.2, 0.05, d + 0.62], 0.28)
  } else {
    bucket(m, -w * 0.3, 0, d + 0.55, 0.9, false)
    sack(m, -w * 0.55, 0, d + 0.62, 0.85, { open: 0xe9e4d6 })
  }
  for (let i = 0; i < 6; i++)
    hewn(m, r.n(-w, w), 0, d + r.n(0.25, 0.5), r.n(0.06, 0.11), 0.04, r.n(0.05, 0.09), r.n(0, 3), 0xcabd9d, i + 40)
}
