import { type Kind, radius } from '../state'
import { HouseKit, planter, windowBox } from './details'
import { type Kit, type Vec } from './kit'
import { Skin } from './materials'
import { Cream, Dark, Gold, Oak, Wood, tint } from './palette'
import { bucket, implement, ladder, rope, tussock } from './props'
import { Random, tau } from './random'
import { body, scaffold } from './rising'
import { roof } from './houses'

// Signs of a house's standing: the scaffold of a refit, the master's sign,
// the raw board of a ripe workshop and the shutters of an empty home.

/** The six guilds of the linden, as in crates/engine/src/crafts.rs. */
const guilds: Partial<Record<Kind, number>> = {
  farm: 0,
  mill: 0,
  bakery: 0,
  fisher: 0,
  hunter: 0,
  woodcutter: 1,
  quarry: 1,
  mason: 1,
  sawmill: 1,
  mine: 2,
  kiln: 2,
  smelter: 2,
  smithy: 2,
  armoury: 2,
  powder: 2,
  hops: 3,
  brewery: 3,
  tavern: 3,
  vineyard: 3,
  press: 3,
  sheepfold: 4,
  tannery: 4,
  weaver: 4,
  drill: 5,
  stable: 5,
  tower: 5,
}
export const guildOf = (k: Kind) => guilds[k] ?? null
/** Field colour of each guild on signs, pennants and the ribbons of the linden. */
export const tones = [0x3f7a34, 0x9a6a2e, 0x4a5a6e, 0x7a2a4a, 0x2f5a9a, 0xa0262c]

/** Houses with a body of their own; yards and pits get a sign on a post. */
const housed: Kind[] = [
  'farm',
  'mill',
  'bakery',
  'woodcutter',
  'smithy',
  'armoury',
  'brewery',
  'tavern',
  'tannery',
  'weaver',
  'stable',
  'fisher',
  'barn',
  'hunter',
]

/** Where a sign hangs: the front corner of the body, or a post in the yard. */
function corner(kind: Kind): { x: number; z: number; y: number; wall: boolean } {
  const b = body(kind)
  if (b && housed.includes(kind))
    return { x: b[0] + 0.02, z: b[1] + 0.02, y: Math.min(b[2] - 0.15, 1.55), wall: true }
  // Yards: the outer front corner of the plot, clear of roofs and rows.
  const q = radius(kind) * 0.72
  return { x: q, z: q * 1.04, y: 1.25, wall: false }
}

/** The guild's mark in gold on a painted board. */
function emblem(m: Kit, g: number) {
  const z = 0.024
  if (g === 0) {
    // A sheaf: stalks bound in the middle, ears fanned out.
    for (let i = -2; i <= 2; i++) m.beam([i * 0.012, -0.1, z], [i * 0.035, 0.08, z], 0.012, Gold, 0.006)
    for (let i = -2; i <= 2; i++) m.blob(i * 0.038, 0.1, z, 0.016, 0.03, 0.006, Gold)
    m.box(0, -0.02, z, 0.08, 0.018, 0.008, Cream)
  } else if (g === 1) {
    // Mallet and square.
    m.beam([-0.1, -0.1, z], [0.06, 0.06, z], 0.016, Gold, 0.006)
    m.box(0.075, 0.075, z, 0.07, 0.045, 0.008, Gold)
    m.beam([-0.09, 0.08, z], [-0.09, -0.06, z], 0.016, Cream, 0.006)
    m.beam([-0.09, -0.06, z], [0.06, -0.06, z], 0.016, Cream, 0.006)
  } else if (g === 2) {
    // Hammer and pick, crossed.
    for (const s of [-1, 1]) {
      m.beam([s * 0.09, -0.1, z], [-s * 0.06, 0.07, z], 0.014, Cream, 0.006)
      m.at(-s * 0.06, 0.07, z, s * 0.75, () => m.box(0, 0, 0, 0.09, 0.03, 0.008, Gold))
    }
  } else if (g === 3) {
    // A tankard beside a bunch of grapes.
    m.box(-0.04, -0.02, z, 0.08, 0.12, 0.008, Gold)
    m.blob(-0.04, 0.05, z, 0.045, 0.02, 0.006, Cream)
    for (let i = 0; i < 6; i++)
      m.blob(0.07 + ((i % 2) - 0.5) * 0.03, 0.04 - Math.floor(i / 2) * 0.03, z, 0.016, 0.016, 0.006, Gold)
  } else if (g === 4) {
    // Open shears.
    for (const s of [-1, 1]) {
      m.beam([0, -0.02, z], [s * 0.05, 0.1, z], 0.014, Cream, 0.006)
      m.blob(s * 0.035, -0.07, z, 0.025, 0.025, 0.006, Gold)
    }
  } else {
    // Two spears behind a shield.
    for (const s of [-1, 1]) m.beam([s * 0.09, -0.1, z], [-s * 0.08, 0.1, z], 0.01, Cream, 0.006)
    m.face(
      [
        [-0.05, 0.05, z + 0.002],
        [0.05, 0.05, z + 0.002],
        [0.05, -0.02, z + 0.002],
        [0, -0.07, z + 0.002],
        [-0.05, -0.02, z + 0.002],
      ],
      Gold
    )
  }
}

/** A painted board under a scrolled iron arm. */
function sign(m: HouseKit, x: number, y: number, z: number, yaw: number, g: number) {
  const iron = 0x2e2c2c,
    col = tones[g]
  m.at(x, y, z, yaw, () => {
    m.box(0, 0, 0.01, 0.06, 0.14, 0.03, iron)
    m.beam([0, 0.05, 0], [0, 0.05, 0.6], 0.03, iron, 0.03, Skin.Plain)
    m.beam([0, -0.08, 0], [0, 0.05, 0.32], 0.02, iron, 0.02, Skin.Plain)
    // The scroll under the arm.
    for (let i = 0; i < 8; i++) {
      const a = (i / 8) * tau,
        b = ((i + 1) / 8) * tau
      const r = (t: number) => 0.06 * (1 - t / (tau * 1.4))
      m.beam(
        [0, 0.0 + Math.sin(a) * r(a), 0.2 + Math.cos(a) * r(a)],
        [0, 0.0 + Math.sin(b) * r(b), 0.2 + Math.cos(b) * r(b)],
        0.012,
        iron,
        0.012,
        Skin.Plain
      )
    }
    m.blob(0, 0.05, 0.62, 0.025, 0.025, 0.025, Gold)
    for (const q of [0.14, 0.5]) m.tube([0, 0.04, q], [0, -0.06, q], 0.006, 0.006, iron, Skin.Plain, 4)
    m.at(0, -0.26, 0.32, Math.PI / 2, () => {
      m.box(0, 0, 0, 0.46, 0.4, 0.035, Gold)
      m.box(0, 0, 0, 0.42, 0.36, 0.045, col, Skin.Board)
      for (const s of [-1, 1]) m.at(0, 0, 0, s < 0 ? Math.PI : 0, () => emblem(m, g))
    })
  })
}

/** A swallowtail banner on a tall pole, in the guild colour with a gold band. */
function pennant(m: Kit, x: number, z: number, h: number, g: number, seed: number, dir = 1) {
  m.beam([x, -0.1, z], [x, h, z], 0.055, Wood)
  m.blob(x, h + 0.04, z, 0.045, 0.045, 0.045, Gold)
  m.beam([x, h - 0.03, z], [x + dir * 0.2, h - 0.03, z], 0.02, Dark)
  const n = 7,
    len = 1.05,
    tall = 0.42
  const p = (t: number, v: number): Vec => {
    const cut = t > 0.75 ? (t - 0.75) * 1.6 * (1 - Math.abs(v - 0.5) * 2) : 0
    return [
      x + dir * (t - cut * 0.35) * len,
      h - 0.05 - 0.1 * t - v * tall * (1 - 0.25 * t),
      z + 0.06 * Math.sin(t * 5 + seed) * t,
    ]
  }
  for (let i = 0; i < n; i++) {
    const t0 = i / n,
      t1 = (i + 1) / n
    for (let j = 0; j < 3; j++) {
      const v0 = j / 3,
        v1 = (j + 1) / 3
      m.quad(p(t0, v0), p(t1, v0), p(t1, v1), p(t0, v1), j === 1 ? Gold : tones[g], Skin.Fabric)
    }
  }
}

/** The scaffold of a refit: poles along the front and one side, a ladder. */
export function refit(m: HouseKit, kind: Kind, seed: number) {
  const b = body(kind)
  const [w, d, e] = b ?? [1.2, 1.0, 1.4]
  scaffold(m, -w - 0.1, w + 0.1, d + 0.42, e + 0.1, 0.12, seed)
  m.at(0, 0, 0, Math.PI / 2, () => scaffold(m, -d, d, w + 0.42, e + 0.1, 0.12, seed + 3))
  ladder(m, [w * 0.4, 0, d + 0.75], [w * 0.35, e, d + 0.5], 0.3)
  m.finish(k => {
    for (let i = 0; i < 4; i++)
      k.box(
        -w * 0.5 + i * 0.12,
        0.04 + i * 0.03,
        d + 0.9,
        0.9,
        0.03,
        0.18,
        tint(0xc9a06a, 0.95 + 0.04 * i),
        Skin.Board
      )
    bucket(k, -w * 0.2, 0, d + 0.85, 0.85)
  })
}

/** A master's house: fresh plaster and roof, the sign, flowers, a tall
 * banner at the front and on a proper house a small oriel on the gable. */
export function master(m: HouseKit, kind: Kind, seed: number) {
  const g = guildOf(kind) ?? 0
  const freshen = (k: Kit) => {
    k.reskin(Skin.Plaster, Skin.Plaster, 1.2)
    for (const s of [Skin.Tile, Skin.Slate, Skin.Straw]) k.reskin(s, s, 1.16)
  }
  freshen(m)
  // The fine trim is built later into a kit of its own: freshen it once at the end.
  m.work.push(k => freshen(k))
  const c = corner(kind)
  // The trade's own sign hangs on the right, the master's on the left.
  if (c.wall) sign(m, -c.x, c.y, c.z - 0.25, -Math.PI / 2, g)
  else {
    m.beam([c.x, -0.1, c.z], [c.x, c.y + 0.25, c.z], 0.07, Oak)
    sign(m, c.x, c.y + 0.15, c.z, -Math.PI / 2, g)
  }
  const b = body(kind)
  if (b && housed.includes(kind)) {
    const [w, d, e] = b
    if (e >= 1.4 && kind !== 'mill' && kind !== 'barn')
      m.at(-w + 0.04, Math.min(e, 1.87) - 0.62, 0, -Math.PI / 2, () => {
        // The oriel on two carved brackets.
        m.box(0, 0.3, 0.15, 0.66, 0.55, 0.5, 0xfbefd6, Skin.Plaster)
        for (const s of [-1, 1]) {
          m.box(s * 0.33, 0.3, 0.41, 0.06, 0.56, 0.05, Dark, Skin.Wood)
          m.beam([s * 0.24, 0.02, 0.38], [s * 0.24, -0.24, -0.02], 0.06, Dark)
        }
        m.box(0, 0.02, 0.17, 0.72, 0.06, 0.52, Dark, Skin.Wood)
        windowBox(m, 0, 0.34, 0.41, 0.32, 0.32, tones[g])
        planter(m, 0, 0.1, 0.52)
        roof(m, 0, 0.57, 0.15, 0.74, 0.58, 0.26, 0xa3452a, Skin.Tile)
      })
    // The mill's sails sweep the front, so its banner stands behind.
    if (kind === 'mill') pennant(m, -w - 0.3, -d - 0.3, e + 1.3, g, seed, -1)
    else pennant(m, -w - 0.3, d + 0.3, e + 1.3, g, seed, -1)
  } else pennant(m, -c.x, c.z, 2.4, g, seed, -1)
}

/** A ripe workshop: a raw board with a burnt mark by the door. */
export function ripe(m: HouseKit, kind: Kind) {
  const b = body(kind)
  const x = b && housed.includes(kind) ? b[0] * 0.55 + 0.15 : 1.2,
    z = (b && housed.includes(kind) ? b[1] : 1.2) + 0.28
  m.beam([x, -0.1, z], [x, 0.95, z], 0.05, tint(Wood, 1.15))
  m.box(x, 0.85, z + 0.035, 0.36, 0.2, 0.03, 0xb48a5c, Skin.Board)
  for (const s of [-1, 1])
    m.beam([x + s * 0.08, 0.79, z + 0.052], [x - s * 0.08, 0.91, z + 0.052], 0.016, 0x3a2418, 0.004)
  m.blob(x - 0.1, 0.78, z + 0.06, 0.014, 0.01, 0.006, 0x8a8a8a)
}

/** An empty home: boards nailed over every window, no light, the flowers
 * dry and weeds at the door. */
export function abandon(m: HouseKit, kind: Kind, seed: number) {
  const r = new Random(seed)
  for (const [lo, hi] of m.runs(Skin.Glass)) {
    const dx = hi[0] - lo[0],
      dz = hi[2] - lo[2],
      h = hi[1] - lo[1]
    if (Math.min(dx, dz) > 0.08 || Math.max(dx, dz) < 0.15 || h < 0.15) continue
    // Laths across the pane, a little proud of the wall on the outer side.
    const flat = dx > dz,
      c: Vec = [(lo[0] + hi[0]) / 2, (lo[1] + hi[1]) / 2, (lo[2] + hi[2]) / 2],
      out = flat ? Math.sign(c[2] || 1) : Math.sign(c[0] || 1),
      half = (flat ? dx : dz) * 0.62
    const at = (u: number, v: number): Vec =>
      flat
        ? [c[0] + u, c[1] + v, hi[2] * (out > 0 ? 1 : 0) + lo[2] * (out > 0 ? 0 : 1) + out * 0.03]
        : [hi[0] * (out > 0 ? 1 : 0) + lo[0] * (out > 0 ? 0 : 1) + out * 0.03, c[1] + v, c[2] + u]
    const tone = tint(0x7a5a3a, r.n(0.85, 1.1))
    m.beam(at(-half, -h * 0.42), at(half, h * 0.38), 0.07, tone, 0.022)
    m.beam(at(-half, h * 0.36), at(half, -h * 0.4), 0.07, tint(tone, 0.92), 0.022)
  }
  const shut = (k: Kit) => {
    k.reskin(Skin.Glass, Skin.Board, 1, 0x5a4634)
    k.reskin(Skin.Leaves, Skin.Leaves, 0.85, 0x7a6438, 0.75)
  }
  shut(m)
  m.work.push(k => shut(k))
  m.lights.length = 0
  m.smoke.length = 0
  m.fumes.length = 0
  m.fires.length = 0
  const b = body(kind) ?? [1.2, 1.0, 1.4]
  m.finish(k => {
    // Weeds come up before the door, a broom lies where it was dropped.
    const d = m.doors[0] ?? { at: [-b[0] * 0.4, 0, b[1]] as Vec, yaw: 0, w: 0.6, h: 1 }
    k.at(d.at[0], 0, d.at[2], d.yaw, () => {
      for (let i = 0; i < 9; i++)
        tussock(k, r.n(-d.w - 0.3, d.w + 0.3), 0, r.n(0.18, 0.55), r.n(0.12, 0.22), seed + i, 0x6d7f3a)
      implement(k, 'broom', [d.w * 0.6, 0.02, 0.45], [d.w * 0.6 + 0.7, 0.03, 0.6])
      rope(k, [-d.w * 0.8, 0.03, 0.3], [-d.w * 0.2, 0.03, 0.55], 0.01)
    })
  })
  // Boards nailed across every door the house has.
  for (const d of m.doors)
    m.at(d.at[0], d.at[1], d.at[2], d.yaw, () => {
      const x = d.w * 0.46
      for (const s of [-1, 1])
        m.beam([s * x, d.h * 0.12, 0.15], [-s * x, d.h * 0.88, 0.15], 0.085, tint(0x7a5a3a, s > 0 ? 1 : 0.9), 0.025)
      m.beam([-x - 0.06, d.h * 0.5, 0.17], [x + 0.06, d.h * 0.5, 0.17], 0.08, 0x6e5034, 0.022)
    })
}

/** The castle kitchen in hard times: a kettle over the fire, bowls on a
 * trestle, and a line of places where the hungry wait. Returns those places. */
export function soupline(m: HouseKit, x: number, z: number, yaw: number): Vec[] {
  m.at(x, 0, z, yaw, () => {
    for (let i = 0; i < 3; i++) {
      const a = (i * tau) / 3
      m.beam([Math.sin(a) * 0.45, -0.05, Math.cos(a) * 0.45], [0, 1.05, 0], 0.045, 0x5a4030)
    }
    m.tube([0, 1.0, 0], [0, 0.62, 0], 0.008, 0.008, 0x3a3634, Skin.Plain, 4)
    m.cylinder(0, 0.3, 0, 0.26, 0.3, 0.32, 0x34302c, 12, Skin.Plain, 0.9)
    m.cylinder(0, 0.6, 0, 0.27, 0.27, 0.02, 0x8a6a3a, 12)
    for (let i = 0; i < 5; i++) {
      const a = (i * tau) / 5
      m.beam(
        [Math.sin(a) * 0.3, 0.03, Math.cos(a) * 0.3],
        [Math.sin(a + 2.5) * 0.15, 0.08, Math.cos(a + 2.5) * 0.15],
        0.06,
        0x5a3a24
      )
    }
    m.fire(0, 0.15, 0)
    m.fume(0, 0.9, 0, 0.6)
    m.at(0.9, 0, 0.15, 0, () => {
      m.box(0, 0.62, 0, 0.9, 0.05, 0.42, tint(Oak, 1.05), Skin.Board)
      for (const s of [-1, 1]) {
        m.beam([s * 0.35, 0, -0.15], [s * 0.35, 0.6, 0.12], 0.05, Oak)
        m.beam([s * 0.35, 0, 0.15], [s * 0.35, 0.6, -0.12], 0.05, Oak)
      }
      for (let i = 0; i < 6; i++)
        m.cylinder(-0.32 + (i % 3) * 0.3, 0.645, i < 3 ? -0.1 : 0.1, 0.06, 0.045, 0.045, 0x9a6a4a, 10)
      m.box(0.3, 0.7, 0.05, 0.25, 0.12, 0.18, 0xc9a06a, Skin.Board)
    })
    bucket(m, -0.55, 0, 0.3, 0.9)
  })
  const c = Math.cos(yaw),
    s = Math.sin(yaw)
  return [0, 1, 2, 3, 4, 5].map(i => {
    const lx = 0.9 + 0.15 * (i % 2),
      lz = 0.75 + i * 0.5
    return [x + lx * c + lz * s, 0, z - lx * s + lz * c] as Vec
  })
}
