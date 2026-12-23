import { type Point, type State, dist, radius, segment } from '../state'
import { withinCroft } from '../realm'
import { HouseKit } from './details'
import { type Kit, type Vec } from './kit'
import { Skin } from './materials'
import { Cream, Dark, Gold, Oak, tint } from './palette'
import { Random, tau } from './random'
import { hewn } from './sculpt'
import { trunk } from './bark'
import { shoot, tuft } from './boughs'
import type { Level } from './quality'
import { tones } from './marks'
import type { Land } from './land'

let kept: Point | null = null

/** The court linden stands near the castle on open meadow. It never blocks
 * a plot: when something is built on its place it moves to the next one.
 * The place is kept while it stays free, so the tree does not wander. */
export function lindenSpot(state: State, land: Land): Point | null {
  const t = state.towns[0]
  const home = t.buildings[0]?.at
  if (!home || !state.realm) return null
  const free = (p: Point, margin: number) => {
    const y = land.y(...p)
    if (y < 0.45 || land.zone(...p) === 1) return false
    const steep = Math.hypot(
      land.y(p[0] + 1, p[1]) - land.y(p[0] - 1, p[1]),
      land.y(p[0], p[1] + 1) - land.y(p[0], p[1] - 1)
    )
    if (steep > 0.5) return false
    for (const b of t.buildings) if (b && dist(b.at, p) < radius(b.kind) + margin) return false
    // Keep off the fields that lie south of each farm.
    for (const b of t.buildings)
      if (b?.kind === 'farm' && Math.abs(p[0] - b.at[0] - 1.15) < 3.9 && Math.abs(p[1] - b.at[1] - 4.43) < 3)
        return false
    for (const w of t.walls) if (segment(p, w.a, w.b) < 2.6) return false
    for (const f of land.march?.crofts ?? []) if (withinCroft(f, p) || dist(f.at, p) < 4.6) return false
    return land.pathDistance(p, 3) > 1.7
  }
  if (kept && Math.abs(dist(kept, home) - 14.5) < 7.6 && free(kept, 1.9)) return kept
  // Room for the full crown first, then any place the buildings leave.
  for (const margin of [2.6, 1.9])
    for (let r = 7; r < 22; r += 0.75)
      for (let i = 0; i < 24; i++) {
        // Start towards the village side and alternate around the ring.
        const a = 1.2 + (i % 2 ? 1 : -1) * Math.ceil(i / 2) * (tau / 24)
        const p: Point = [home[0] + Math.sin(a) * r, home[1] + Math.cos(a) * r]
        if (free(p, margin)) return (kept = p)
      }
  return (kept = null)
}

/** How many leaves have opened, as a stage of growth from 0 to 3. */
export const growth = (opened: number) => (opened < 4 ? 0 : opened < 12 ? 1 : opened < 22 ? 2 : 3)

const leafage = 0x66913c

/** The linden itself: a broad heart-shaped crown of real sprays on six guild
 * boughs, a ribbon at the rim for every guild with three leaves, a tablet on
 * the trunk for every letter, the round bench and the stone table. Its
 * leaves come and go with the year like those of the forest (canopy.ts);
 * the fine bare outline stays inside them all year. */
export function linden(stage: number, ribbons: boolean[], letters: boolean[], detail: Level) {
  const m = new HouseKit()
  const r = new Random(17 + stage)
  // The crown sits high on a short, stout bole, so bench and trunk show
  // under it from the game's camera.
  const top = [3.0, 4.5, 6.1, 7.4][stage],
    wide = [0.85, 1.5, 2.2, 2.9][stage],
    girth = [0.08, 0.16, 0.26, 0.36][stage],
    fork = [1.0, 1.4, 1.8, 2.15][stage],
    base = [1.2, 1.9, 2.5, 3.0][stage]
  const tall = top - base
  // Outline of the crown at height u (0 at the rim, 1 at the crest):
  // broadest low down, closing to a soft point like an upturned heart.
  const reach = (u: number) =>
    u < 0.35 ? wide * Math.sqrt(1 - 0.62 * ((0.35 - u) / 0.35) ** 2) : wide * (1 - ((u - 0.35) / 0.65) ** 1.7) ** 0.62
  const at = (u: number, a: number, f: number): Vec => [
    Math.sin(a) * reach(u) * f,
    base + u * tall,
    Math.cos(a) * reach(u) * f,
  ]
  const wood = 0x86694f
  const tie = (a: number, f = 1.5): Vec => {
    const p = at(0.05, a, f)
    return [p[0], p[1] - 0.05, p[2]]
  }
  // Two twigs carry each guild's ribbons, a little apart.
  const knots = (a: number) => [tie(a), tie(a + 0.2, 1.38)]
  // The six guild boughs, not quite evenly spaced.
  const bough = (g: number) => (g * tau) / 6 + 0.4 + [0.14, -0.2, 0.06, 0.24, -0.12, -0.05][g]
  const nodes: Vec[] = []
  m.foliage(k => {
    // A short, stout bole splits into the guild boughs; a thin leader
    // runs on into the crown.
    const lean = r.n(0, tau)
    const spine: Vec[] = [
      [0, -0.5, 0],
      [0.01, 0.03, -0.01],
      [0.02, fork * 0.5, 0.01],
      [Math.sin(lean) * girth * 0.4, fork, Math.cos(lean) * girth * 0.4],
      [Math.sin(lean) * girth * 0.8, base + tall * 0.3, Math.cos(lean) * girth * 0.8],
    ]
    trunk(k, spine, girth * 1.4, wood, [6, 9, 12, 16][detail], 'oak')
    for (let i = 2; i < spine.length; i++) nodes.push(spine[i])
    if (stage > 0) feet(k, r, girth, wood, detail)
    // Six boughs low on the bole, one for each guild, and four higher up.
    // Each arches out, thins and splits into side branches near its end.
    const limbs: { a: number; to: Vec; g: number }[] = []
    const lerp = (p: Vec, q: Vec, t: number, lift = 0): Vec => [
      p[0] + (q[0] - p[0]) * t,
      p[1] + (q[1] - p[1]) * t + lift,
      p[2] + (q[2] - p[2]) * t,
    ]
    const sides = detail > 1 ? 6 : 4
    for (let g = 0; g < 10; g++) {
      const low = g < 6
      const a = low ? bough(g) : g * 2.39996 + 1.1
      // The guild boughs leave the bole at uneven heights and climb
      // steeply apart before they spread under the crown.
      const from: Vec = low
        ? [
            spine[3][0] + Math.sin(a) * girth * 0.3,
            fork + [-0.1, 0.06, -0.02, 0.12, -0.06, 0.02][g] * (1 + stage),
            spine[3][2] + Math.cos(a) * girth * 0.3,
          ]
        : [spine[4][0] * 0.8, fork + (spine[4][1] - fork) * r.n(0.45, 0.95), spine[4][2] * 0.8]
      const u = low ? r.n(0.14, 0.26) : r.n(0.45, 0.65)
      const to = at(u, a + r.n(-0.15, 0.15), low ? 0.7 : 0.45)
      const kink = r.n(-0.18, 0.18) * wide
      const p1 = low ? lerp(from, to, 0.3, (base - fork) * 0.45) : lerp(from, to, 0.35, tall * 0.1),
        p2 = lerp(from, to, 0.68, tall * 0.07)
      if (low) {
        p1[0] += Math.cos(a) * kink * 0.3
        p1[2] -= Math.sin(a) * kink * 0.3
        p2[0] -= Math.cos(a) * kink * 0.2
        p2[2] += Math.sin(a) * kink * 0.2
      }
      const w = girth * (low ? 0.46 : 0.3)
      if (low && stage > 1 && detail > 0)
        k.blob(p1[0], p1[1], p1[2], w * 0.95, w * 1.1, w * 0.95, tint(wood, 0.92), 0.8, 0.2, Skin.Wood)
      shoot(k, from, p1, w, w * 0.78, wood, sides)
      shoot(k, p1, p2, w * 0.78, w * 0.58, wood, sides)
      shoot(k, p2, to, w * 0.58, w * 0.36, wood, sides - 1)
      nodes.push(p1, p2, to)
      limbs.push({ a, to, g })
      for (const [root, t] of [
        [p2, 0.55],
        [to, 0.8],
      ] as [Vec, number][])
        for (const e of [-1, 1]) {
          const end = at(Math.min(0.95, u + r.n(-0.06, 0.16)), a + e * r.n(0.3, 0.65), t + r.n(0, 0.12))
          const bend = lerp(root, end, 0.5, tall * 0.04)
          shoot(k, root, bend, w * 0.34, w * 0.24, wood, 4)
          shoot(k, bend, end, w * 0.24, w * 0.12, wood, 4)
          nodes.push(bend, end)
        }
    }
    // Clumps of sprays fill the outline, with a few gaps onto the boughs.
    const count = Math.round([14, 26, 40, 56][stage] * [0.55, 0.7, 0.85, 1][detail])
    const size = wide * [0.5, 0.42, 0.38, 0.36][stage]
    const spots: { p: Vec; s: number }[] = []
    for (let i = 0; i < count; i++) {
      const u = Math.sqrt((i + 0.5) / count) * 0.94 + 0.03
      const a = i * 2.39996 + r.n(-0.2, 0.2)
      if (i > 3 && u > 0.2 && u < 0.7 && r.chance(0.09)) continue
      // The lowest clumps sit higher and leave gaps onto the fork.
      const rim = u > 0.84
      if (rim && r.chance(0.35)) continue
      const p = at(1 - u, a, r.n(0.74, 0.9)),
        s = size * r.n(0.85, 1.12)
      if (rim) p[1] += s * 0.35
      spots.push({ p, s })
    }
    for (let i = 0; i < Math.round(count * 0.18); i++)
      spots.push({ p: at(r.n(0.2, 0.7), r.n(0, tau), r.n(0.3, 0.5)), s: size * 0.8 })
    for (const { p, s } of spots) {
      // Every clump hangs on a twig from the nearest bough.
      let near = nodes[0],
        best = Infinity
      for (const q of nodes) {
        const d = (q[0] - p[0]) ** 2 + (q[1] - p[1]) ** 2 + (q[2] - p[2]) ** 2
        if (d < best) {
          best = d
          near = q
        }
      }
      // The twig bends once on its way out, as real growth does.
      const elbow: Vec = [
        near[0] + (p[0] - near[0]) * 0.55 + r.n(-0.12, 0.12) * s,
        near[1] + (p[1] - near[1]) * 0.55 + r.n(0.02, 0.16) * s,
        near[2] + (p[2] - near[2]) * 0.55 + r.n(-0.12, 0.12) * s,
      ]
      const twig = girth * 0.07 + 0.01
      shoot(k, near, elbow, twig, twig * 0.7, wood, 4)
      shoot(k, elbow, p, twig * 0.7, 0.008, wood, 3)
      {
        // Bare: the twig splits again and again into a fine outline.
        const fan = (from: Vec, a: number, len: number, w: number, depth: number) => {
          for (const e of depth > 1 ? [-1, 1] : [-1, 0, 1]) {
            const b = a + e * r.n(0.25, 0.6)
            const end: Vec = [
              from[0] + Math.sin(b) * len,
              from[1] + r.n(0.05, 0.5) * len,
              from[2] + Math.cos(b) * len,
            ]
            shoot(k, from, end, w, w * 0.5, wood, 3)
            if (depth > 0) fan(end, b, len * 0.62, w * 0.5, depth - 1)
          }
        }
        fan(p, Math.atan2(p[0], p[2]), s * 0.42, 0.009, detail > 1 ? 2 : detail > 0 ? 1 : 0)
      }
      const tone = tint(leafage, r.n(0.86, 1.08) * (0.86 + (0.18 * (p[1] - base)) / tall))
      tuft(k, r, p, s, s * 0.72, tone, detail, 'beech', detail === 0, 0.5)
    }
    // Ribbons hang from the tips of the lowest twigs, out past the leaves,
    // so they show against the ground from the game's camera.
    for (const { a, to, g } of limbs) {
      if (g > 5 || !ribbons[g] || stage < 1) continue
      for (const end of knots(a)) {
        const sag: Vec = [(to[0] + end[0]) / 2, Math.max(to[1], end[1]) + 0.08, (to[2] + end[2]) / 2]
        shoot(k, to, sag, girth * 0.1 + 0.01, girth * 0.06 + 0.008, wood, 4)
        shoot(k, sag, end, girth * 0.06 + 0.008, 0.01, wood, 4)
      }
    }
  })
  // Ribbons: three narrow streamers from each knot, each swinging, turning
  // and folding a little differently as it hangs.
  for (let g = 0; g < 6; g++) {
    if (!ribbons[g] || stage < 1) continue
    const a = bough(g)
    knots(a).forEach((knot, j) => {
      const long = Math.min([0, 0.7, 1.1, 1.4][stage], knot[1] - 0.8) * (j ? 0.82 : 1)
      const q = new Random(g * 11 + j * 5 + stage)
      m.motor(
        knot[0],
        knot[1],
        knot[2],
        'rock',
        k => {
          k.blob(0, 0, 0, 0.032, 0.026, 0.032, tones[g], 0.9, 0.05, Skin.Fabric)
          for (let s = 0; s < 3; s++) {
            const len = long * q.n(0.7, 1),
              half = q.n(0.013, 0.02) + stage * 0.002,
              phase = q.n(0, tau),
              sway = q.n(0.02, 0.045),
              twist = q.n(0.35, 0.6) * (s % 2 ? 1 : -1),
              col = tint(tones[g], q.n(0.85, 1.12)),
              n = 7
            const at = (i: number): [Vec, Vec] => {
              const t = i / n
              const c: Vec = [
                (s - 1) * 0.03 + sway * Math.sin(t * 5 + phase) * t,
                -t * len,
                0.025 * Math.sin(t * 4 + phase * 0.7) * t,
              ]
              const turn = twist * i + phase * 0.3
              const e: Vec = [Math.cos(turn) * half, 0, Math.sin(turn) * half]
              return [
                [c[0] - e[0], c[1], c[2] - e[2]],
                [c[0] + e[0], c[1], c[2] + e[2]],
              ]
            }
            for (let i = 0; i < n; i++) {
              const [l0, r0] = at(i),
                [l1, r1] = at(i + 1)
              k.quad(l0, r0, r1, l1, tint(col, 1 - 0.04 * (i % 3)), Skin.Fabric)
            }
            // A swallowtail cut at the end.
            const [l, r] = at(n)
            k.tri(
              l,
              [(l[0] + r[0]) / 2, l[1] + half * 1.4, (l[2] + r[2]) / 2],
              [l[0], l[1] - half * 1.2, l[2]],
              col,
              Skin.Fabric
            )
            k.tri(
              r,
              [r[0], r[1] - half * 1.2, r[2]],
              [(l[0] + r[0]) / 2, l[1] + half * 1.4, (l[2] + r[2]) / 2],
              col,
              Skin.Fabric
            )
          }
        },
        { axis: 0, rate: 1.0 + g * 0.13 + j * 0.31, reach: 0.11, phase: g * 1.7 + j * 2.1 }
      )
      // Turn each knot to face out from the trunk.
      m.motors[m.motors.length - 1].yaw += a
    })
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
  // Heartwood inside the bole. It shows as a stump while the crown gives way.
  m.cylinder(0.01, 0, 0, girth * 1.05, girth * 0.92, fork * 0.6, wood, [6, 9, 12, 16][detail], Skin.Wood)
  // The round bench and the stone table of the court.
  const ring = girth * 1.4 + 0.52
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

/** The root foot: broad buttresses that run out under the bench, with
 * moss on their backs and dark hollows between them. */
function feet(k: Kit, r: Random, girth: number, wood: number, detail: Level) {
  const n = [4, 5, 6, 7][detail]
  const out = girth * 1.4 + 0.36
  for (let i = 0; i < n; i++) {
    const a = (i * tau) / n + r.n(-0.25, 0.25) + 0.3
    const s = Math.sin(a),
      c = Math.cos(a)
    const far = Math.min(out, girth * r.n(1.9, 2.4) + 0.12)
    const w = girth * r.n(0.46, 0.58)
    // Each buttress climbs the bole a long way before it runs out.
    const path: Vec[] = [
      [s * girth * 0.75, girth * 2.4 + 0.15, c * girth * 0.75],
      [s * girth * 1.15, girth * 1.1 + 0.05, c * girth * 1.15],
      [s * (girth * 0.4 + far * 0.55), girth * 0.3, c * (girth * 0.4 + far * 0.55)],
      [s * far, -0.05, c * far],
    ]
    shoot(k, path[0], path[1], w * 0.55, w, tint(wood, 1.02), 5)
    shoot(k, path[1], path[2], w, w * 0.6, tint(wood, 0.96), 5)
    shoot(k, path[2], path[3], w * 0.6, 0.03, tint(wood, 0.9), 4)
    if (detail === 0) continue
    // Moss on the root's back, more on the shaded north side.
    const green = tint(0x5d7a34, r.n(0.85, 1.1) * (c < 0 ? 1 : 0.9))
    const m = path[2]
    k.blob(m[0], m[1] + w * 0.45, m[2], w * 0.7, w * 0.2, w * 0.7, green, 0.85, 0.3, Skin.Leaves)
    if (c < 0.3) {
      const q = path[1]
      k.blob(q[0] * 1.08, q[1], q[2] * 1.08, w * 0.5, w * 0.8, w * 0.5, tint(green, 0.92), 0.85, 0.3, Skin.Leaves)
    }
    // A dark hollow low between this root and the next.
    if (girth > 0.2 && i % 3 === 0) {
      const b = a + tau / n / 2
      k.at(Math.sin(b) * girth * 1.38, 0, Math.cos(b) * girth * 1.38, b, () =>
        k.blob(0, girth * 0.3, 0, girth * 0.28, girth * 0.36, girth * 0.16, 0x3a2e22, 0.6, 0.15)
      )
    }
  }
}
