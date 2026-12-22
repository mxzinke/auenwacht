import { type Point, type State, dist, radius, segment } from '../state'
import { withinCroft } from '../realm'
import { HouseKit } from './details'
import { type Vec } from './kit'
import { Skin } from './materials'
import { Cream, Dark, Gold, Oak, tint } from './palette'
import { Random, tau } from './random'
import { hewn, limb } from './sculpt'
import { tones } from './marks'
import type { Land } from './land'

/** The court linden stands near the castle on open meadow. It never blocks
 * a plot: when something is built on its place it moves to the next one. */
export function lindenSpot(state: State, land: Land): Point | null {
  const t = state.towns[0]
  const home = t.buildings[0]?.at
  if (!home || !state.realm) return null
  const free = (p: Point) => {
    const y = land.y(...p)
    if (y < 0.45 || land.zone(...p) === 1) return false
    const steep = Math.hypot(
      land.y(p[0] + 1, p[1]) - land.y(p[0] - 1, p[1]),
      land.y(p[0], p[1] + 1) - land.y(p[0], p[1] - 1)
    )
    if (steep > 0.5) return false
    for (const b of t.buildings) if (b && dist(b.at, p) < radius(b.kind) + 1.9) return false
    // Keep off the fields that lie south of each farm.
    for (const b of t.buildings)
      if (b?.kind === 'farm' && Math.abs(p[0] - b.at[0] - 1.15) < 3.9 && Math.abs(p[1] - b.at[1] - 4.43) < 3)
        return false
    for (const w of t.walls) if (segment(p, w.a, w.b) < 2.6) return false
    for (const f of land.march?.crofts ?? []) if (withinCroft(f, p) || dist(f.at, p) < 4.6) return false
    return land.pathDistance(p, 3) > 1.7
  }
  for (let r = 7; r < 22; r += 0.75)
    for (let i = 0; i < 24; i++) {
      // Start towards the village side and alternate around the ring.
      const a = 1.2 + (i % 2 ? 1 : -1) * Math.ceil(i / 2) * (tau / 24)
      const p: Point = [home[0] + Math.sin(a) * r, home[1] + Math.cos(a) * r]
      if (free(p)) return p
    }
  return null
}

/** How many leaves have opened, as a stage of growth from 0 to 3. */
export const growth = (opened: number) => (opened < 4 ? 0 : opened < 12 ? 1 : opened < 22 ? 2 : 3)

/** The linden itself: trunk, six boughs, a crown for the season, a ribbon
 * on the bough of every guild with three leaves and a tablet for every letter. */
export function linden(stage: number, season: number, ribbons: boolean[], letters: boolean[], ornate: boolean) {
  const m = new HouseKit()
  const r = new Random(17)
  const h = [1.5, 2.2, 2.85, 3.35][stage],
    reach = [0.75, 1.25, 1.75, 2.2][stage],
    girth = [0.09, 0.16, 0.25, 0.34][stage]
  const bark = 0x5e4a3a
  // Roots spread into the turf, the trunk leans a little and forks.
  for (let i = 0; i < (stage > 1 ? 6 : 3); i++) {
    const a = (i * tau) / 6 + 0.3
    limb(
      m,
      [
        { p: [0, 0.25, 0], r: girth * 0.6 },
        { p: [Math.sin(a) * girth * 2.6, -0.02, Math.cos(a) * girth * 2.6], r: girth * 0.25 },
      ],
      5,
      bark,
      Skin.Wood
    )
  }
  const fork: Vec = [0.06 * stage, h * 0.55, -0.03 * stage]
  limb(
    m,
    [
      { p: [0, -0.1, 0], r: girth * 1.15 },
      { p: [0.02, h * 0.25, 0], r: girth },
      { p: fork, r: girth * 0.85 },
    ],
    stage > 1 ? 10 : 7,
    bark,
    Skin.Wood
  )
  // Six boughs, one for each guild, and the crown around their ends.
  const tips: Vec[] = []
  for (let g = 0; g < 6; g++) {
    const a = (g * tau) / 6 + 0.4
    const out = reach * r.n(0.75, 0.95)
    const mid: Vec = [fork[0] + Math.sin(a) * out * 0.5, fork[1] + h * 0.22, fork[2] + Math.cos(a) * out * 0.5]
    const tip: Vec = [fork[0] + Math.sin(a) * out, fork[1] + h * r.n(0.38, 0.5), fork[2] + Math.cos(a) * out]
    limb(
      m,
      [
        { p: fork, r: girth * 0.55 },
        { p: mid, r: girth * 0.38 },
        { p: tip, r: girth * 0.16 },
      ],
      6,
      tint(bark, 1.05),
      Skin.Wood
    )
    tips.push(tip)
    // Twigs fan out from every bough; in winter they carry the outline.
    for (let k = 0; season === 3 && k < 4; k++) {
      const b = a + r.n(-0.6, 0.6),
        far = 0.3
      const end: Vec = [
        tip[0] + Math.sin(b) * reach * far,
        tip[1] + r.n(-0.1, 0.35) * h * 0.3,
        tip[2] + Math.cos(b) * reach * far,
      ]
      m.tube(mid, end, girth * 0.12, girth * 0.05, bark, Skin.Wood, 5)
    }
    if (ribbons[g]) {
      // A ribbon tied round the bough, its ends hanging in the wind.
      // Tied low on the bough so it shows under the crown.
      const at: Vec = [(fork[0] + mid[0]) / 2, (fork[1] + mid[1]) / 2 - girth * 0.2, (fork[2] + mid[2]) / 2]
      m.blob(at[0], at[1], at[2], girth * 0.32, girth * 0.32, girth * 0.32, tones[g], 0.9, 0.05)
      const long = Math.min(0.9, h * 0.32)
      for (const s of [-1, 1]) {
        const n = 4
        for (let i = 0; i < n; i++) {
          const y0 = at[1] - (i * long) / n,
            y1 = at[1] - ((i + 1) * long) / n
          // Strips face away from the trunk and sway a little outwards.
          const u = s * 0.05 + 0.04 * Math.sin(i * 1.3 + g),
            c = Math.cos(a),
            sn = Math.sin(a)
          const q = (w: number, y: number, o: number): Vec => [
            at[0] + (u + w) * c + o * sn,
            y,
            at[2] - (u + w) * sn + o * c,
          ]
          m.quad(
            q(-0.04, y0, (i * 0.02) / n),
            q(0.04, y0, (i * 0.02) / n),
            q(0.04, y1, ((i + 1) * 0.02) / n),
            q(-0.04, y1, ((i + 1) * 0.02) / n),
            tones[g],
            Skin.Fabric
          )
        }
      }
    }
  }
  if (season !== 3) {
    const leaf = [
      [0x8fbf4a, 0x7aab3e, 0x9cc95a],
      [0x4f7f2e, 0x5d8a34, 0x446f28],
      [0xd9b23a, 0xc98a2a, 0xb9a23a, 0xe0c050],
    ][season]
    const n = [10, 18, 28, 40][stage] * (ornate ? 1 : 0.6)
    for (let i = 0; i < n; i++) {
      // Clumps fill a dome over the boughs, thinning towards the rim.
      const a = r.n(0, tau),
        d = Math.sqrt(r.next()) * reach * 1.05
      const y = fork[1] + h * 0.25 + (1 - (d / reach) ** 2) * h * 0.55 + r.n(-0.1, 0.2) * h * 0.3
      const s = reach * r.n(0.28, 0.42) * (season === 0 ? 0.8 : 1)
      m.blob(fork[0] + Math.sin(a) * d, y, fork[2] + Math.cos(a) * d, s, s * 0.72, s, r.pick(leaf), 0.78, 0.3)
    }
    if (season === 0 && stage > 0)
      for (let i = 0; i < n * 0.6; i++) {
        const a = r.n(0, tau),
          d = r.n(0.5, 1) * reach
        m.blob(
          fork[0] + Math.sin(a) * d,
          fork[1] + h * r.n(0.35, 0.7),
          fork[2] + Math.cos(a) * d,
          0.05,
          0.04,
          0.05,
          0xe8e0a0,
          0.9,
          0.1
        )
      }
  }
  // Letters of the guilds: small painted tablets nailed round the trunk.
  letters.forEach((has, g) => {
    if (!has) return
    const a = (g * tau) / 6 + 0.4
    const rr = girth * 1.02 + 0.015
    m.at(Math.sin(a) * rr, 1.05 + (g % 2) * 0.16, Math.cos(a) * rr, a, () => {
      m.box(0, 0, 0, 0.2, 0.15, 0.02, Dark, Skin.Wood)
      m.box(0, 0, 0.008, 0.17, 0.12, 0.012, tones[g], Skin.Board)
      m.box(0, 0.01, 0.015, 0.09, 0.012, 0.004, Gold)
      m.box(0, -0.025, 0.015, 0.07, 0.008, 0.004, Cream)
    })
  })
  // The round bench and the stone table of the court.
  const ring = girth + 0.5
  const n = 14
  for (let i = 0; i < n; i++) {
    const a = (i * tau) / n,
      b = ((i + 1) * tau) / n
    const p = (t: number, d: number): Vec => [Math.sin(t) * d, 0.36, Math.cos(t) * d]
    m.quad(
      p(a, ring - 0.16),
      p(b, ring - 0.16),
      p(b, ring + 0.16),
      p(a, ring + 0.16),
      tint(Oak, 0.95 + 0.08 * (i % 2)),
      Skin.Board
    )
    m.quad(
      p(a, ring + 0.16),
      p(b, ring + 0.16),
      [Math.sin(b) * (ring + 0.16), 0.31, Math.cos(b) * (ring + 0.16)],
      [Math.sin(a) * (ring + 0.16), 0.31, Math.cos(a) * (ring + 0.16)],
      tint(Oak, 0.8),
      Skin.Board
    )
    if (i % 2 === 0) m.box(Math.sin(a) * ring, 0.17, Math.cos(a) * ring, 0.07, 0.34, 0.07, Dark, Skin.Wood)
  }
  hewn(m, ring + 0.72, -0.05, 0.5, 0.3, 0.5, 0.3, 0.1, 0xa89c86, 5)
  hewn(m, ring + 0.72, 0.45, 0.5, 0.8, 0.12, 0.55, 0.15, 0xbdb19a, 6)
  for (const s of [-1, 1]) hewn(m, ring + 0.72 + s * 0.58, -0.05, 0.5, 0.2, 0.36, 0.45, 0.05 * s, 0xa89c86, 7 + s)
  return m
}
