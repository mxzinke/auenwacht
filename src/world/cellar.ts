import { type Kind } from '../state'
import { HouseKit, chimney, door, lantern, planter, windowBox } from './details'
import { type Kit, type Vec } from './kit'
import { Skin } from './materials'
import { Cream, Dark, Gold, Oak, Wood, banner, tint } from './palette'
import { barrel, basket, bucket, crate, implement, ladder, log, rope, rough, sack } from './props'
import { Random, tau } from './random'
import { hewn, limb, rubble } from './sculpt'
import { roof } from './houses'
import { floor, lean, post } from './crafts'
import { almanac } from './rising'
import { hopBine, vineBush } from './vines'

// Kitchen, cellar and cloth: sawmill to weaver. Front is +Z.

const iron = 0x3e3c3e,
  copper = 0xb8683a,
  hide = 0xb48a5c,
  water = 0x5b7a86

/** A framed house body: stone plinth, plaster panels, posts, braces and
 * plates, a door in front and windows on the other sides. */
function frame(
  m: HouseKit,
  w: number,
  d: number,
  h: number,
  wall: number,
  shutter: number,
  o: { door?: number; skip?: number[]; panes?: number } = {}
) {
  const { door: at = -0.35, skip = [], panes = 1 } = o
  m.box(0, 0.04, 0, w + 0.12, 0.62, d + 0.12, 0x92867a, Skin.Stone, 0.52)
  m.box(0, (h + 0.32) / 2, 0, w, h - 0.31, d, wall, Skin.Plaster, 0.78)
  for (let j = 0; j < 4; j++) {
    const width = j % 2 ? d : w,
      front = (j % 2 ? w : d) / 2
    m.at(0, 0, 0, (j * Math.PI) / 2, () => {
      m.box(0, h - 0.06, front + 0.04, width + 0.1, 0.12, 0.12, Dark, Skin.Wood)
      m.box(0, 0.4, front + 0.035, width, 0.09, 0.09, Wood, Skin.Wood)
      for (const s of [-1, 1]) {
        m.box(s * (width / 2 - 0.025), h * 0.53, front + 0.013, 0.12, h * 0.96, 0.11, Wood, Skin.Wood)
        if (j !== 0 || s > 0)
          m.beam([s * width * 0.48, h - 0.05, front + 0.025], [s * width * 0.2, 0.45, front + 0.025], 0.07, Wood)
      }
      if (skip.includes(j)) return
      if (j === 0) {
        door(m, at, 0.016, front + 0.037, 0.6, 1.05, shutter)
        for (let i = 0; i < panes; i++) windowBox(m, at + 0.75 + i * 0.6, 0.85, front + 0.031, 0.42, 0.5, shutter)
      } else windowBox(m, 0, 0.82, front + 0.034, 0.42, 0.52, j % 2 ? shutter : 0)
    })
  }
}

/** A pool of dark water with a rim of boards. */
function pool(m: Kit, x: number, z: number, w: number, d: number, tone: number, rim = 0.06) {
  m.box(x, 0.02, z, w, 0.04, d, tone)
  for (const s of [-1, 1]) {
    m.box(x + (s * (w + rim)) / 2, 0.06, z, rim, 0.12, d + rim * 2, tint(Oak, 0.8), Skin.Board)
    m.box(x, 0.06, z + (s * (d + rim)) / 2, w, 0.12, rim, tint(Oak, 0.85), Skin.Board)
  }
}
/** An open tub on the ground, filled to the brim. */
function tub(m: Kit, x: number, z: number, r: number, h: number, fill: number) {
  m.cylinder(x, 0, z, r, r * 1.08, h, tint(Oak, 0.9), 14, Skin.Wood, 0.8, false)
  for (const y of [0.18, 0.75])
    m.cylinder(x, h * y, z, r * 1.07 + 0.012, r * 1.07 + 0.012, 0.03, iron, 14, Skin.Plain, 1, false)
  m.cylinder(x, h - 0.04, z, r * 0.96, r * 0.96, 0.012, fill, 14)
}

// --------------------------------------------------------------- sawmill

/** The undershot wheel: two rims, spokes and paddles, turning on axis X. */
function waterwheel(k: Kit, r: number) {
  const n = 14
  k.tube([-0.3, 0, 0], [0.3, 0, 0], 0.06, 0.06, tint(Oak, 0.85), Skin.Wood, 8)
  for (const q of [-1, 1]) {
    for (let i = 0; i < n; i++) {
      const a = (i * tau) / n,
        b = ((i + 1) * tau) / n
      k.beam(
        [q * 0.16, Math.cos(a) * r, Math.sin(a) * r],
        [q * 0.16, Math.cos(b) * r, Math.sin(b) * r],
        0.05,
        Oak,
        0.07
      )
    }
    for (let i = 0; i < 6; i++) {
      const a = (i * tau) / 6
      k.beam([q * 0.16, 0, 0], [q * 0.16, Math.cos(a) * r, Math.sin(a) * r], 0.04, Wood)
    }
  }
  for (let i = 0; i < n; i++) {
    const a = ((i + 0.5) * tau) / n
    k.at(0, Math.cos(a) * r * 0.95, Math.sin(a) * r * 0.95, 0, () => {
      k.box(0, 0, 0, 0.36, 0.035, 0.2, tint(0x8a6440, 0.9 + 0.1 * (i % 2)), Skin.Board)
    })
  }
}

function sawmill(m: HouseKit, ornate: boolean) {
  floor(m, 0.1, 0, 1.75, 1.6, 0xb79a6a, 31, 0x8d7a55)
  // The race: a boarded flume with the wheel turning in it.
  const fx = -1.38
  m.box(fx, -0.02, 0, 0.42, 0.06, 2.6, 0x4f6e78)
  for (const s of [-1, 1]) m.box(fx + s * 0.23, 0.12, 0, 0.06, 0.3, 2.6, tint(Oak, 0.8), Skin.Board)
  m.box(fx, 0.1, 0, 0.38, 0.01, 2.56, water, Skin.Plain)
  for (const z of [-1.2, -0.4, 0.4, 1.2])
    for (const s of [-1, 1]) m.beam([fx + s * 0.28, -0.1, z], [fx + s * 0.28, 0.32, z], 0.06, Wood)
  m.motor(fx, 0.62, 0.1, 'spin', k => waterwheel(k, 0.62), { axis: 0, rate: 1.1 })
  for (const s of [-1, 1]) {
    m.box(fx + s * 0.32, 0.36, 0.1, 0.1, 0.72, 0.1, Wood, Skin.Wood)
    m.beam([fx + s * 0.32, 0, 0.5], [fx + s * 0.32, 0.6, 0.1], 0.06, Wood)
  }
  m.tube([fx + 0.32, 0.62, 0.1], [-0.95, 0.62, 0.1], 0.04, 0.04, iron, Skin.Plain, 6)
  // An open shed on posts over the frame saw.
  const x0 = -0.95,
    x1 = 0.95,
    z0 = -0.75,
    z1 = 0.75,
    eave = 1.38
  for (const x of [x0, 0, x1]) for (const z of [z0, z1]) post(m, x, z, eave)
  for (const z of [z0, z1]) m.box(0, eave - 0.05, z, x1 - x0 + 0.2, 0.12, 0.12, Dark, Skin.Wood)
  for (const x of [x0, x1]) m.box(x, eave - 0.05, 0, 0.12, 0.12, z1 - z0 + 0.1, Dark, Skin.Wood)
  roof(m, 0, eave, 0, x1 - x0 + 0.42, z1 - z0 + 0.5, 0.95, 0x8a5a3a, Skin.Tile, 0xb08a5e)
  rough(() => {
    for (let i = 0; i < 7; i++)
      m.box(
        x0 + 0.13 + i * 0.27,
        0.55,
        z0 - 0.02,
        0.25,
        1.0,
        0.04,
        tint(0x8a6a48, 0.85 + 0.1 * (i % 3)),
        Skin.Board,
        0.8
      )
  })
  // Carriage rails, the log running through the saw frame.
  for (const z of [-0.18, 0.18]) m.box(0.15, 0.32, z, 2.2, 0.08, 0.08, Oak, Skin.Wood)
  for (const x of [-0.8, -0.2, 0.4, 1.0]) m.box(x, 0.14, 0, 0.1, 0.28, 0.5, Wood, Skin.Wood)
  m.box(0.4, 0.4, 0, 1.6, 0.06, 0.4, tint(Oak, 0.9), Skin.Board)
  log(m, [-0.25, 0.6, 0], [1.25, 0.6, 0], 0.17, 4, 10, false)
  for (const s of [-1, 1]) m.box(-0.05, 1.0, s * 0.3, 0.12, 1.5, 0.1, Oak, Skin.Wood)
  m.box(-0.05, 1.72, 0, 0.14, 0.1, 0.72, Dark, Skin.Wood)
  m.motor(
    -0.05,
    0.85,
    0,
    'lift',
    k => {
      for (const s of [-1, 1]) k.box(0, 0, s * 0.22, 0.05, 0.9, 0.05, tint(Oak, 1.1), Skin.Wood)
      for (const y of [-0.42, 0.42]) k.box(0, y, 0, 0.06, 0.05, 0.5, tint(Oak, 1.1), Skin.Wood)
      for (const z of [-0.06, 0.06]) k.box(0, 0, z, 0.008, 0.84, 0.04, 0xb9bcbf)
    },
    { rate: 1.6, reach: 0.16 }
  )
  // Logs waiting on skids behind, sawn boards stacked in front.
  for (let j = 0; j < 2; j++)
    for (let i = 0; i < 3 - j; i++) {
      const z = -1.2 - 0.0 * j,
        y = 0.14 + j * 0.24
      log(
        m,
        [-0.6 + i * 0.0, y, z - 0.25 + i * 0.25 + j * 0.12],
        [1.0, y, z - 0.25 + i * 0.25 + j * 0.12],
        0.12,
        i + j * 5,
        9
      )
    }
  for (const x of [-0.7, 0.9]) m.box(x, 0.04, -1.2, 0.1, 0.08, 0.9, Wood, Skin.Wood)
  m.at(0.95, 0, 1.25, 0.08, () => {
    for (const s of [-1, 1]) m.box(0, 0.035, s * 0.22, 1.3, 0.07, 0.08, tint(Oak, 0.8), Skin.Wood)
    const r = new Random(4)
    for (let j = 0; j < 6; j++) {
      m.box(0, 0.1 + j * 0.05, 0, 1.25 + r.n(-0.05, 0.05), 0.035, 0.6, tint(0xd2a774, r.n(0.88, 1.06)), Skin.Board)
      if (j % 2) for (const s of [-1, 1]) m.box(s * 0.45, 0.125 + j * 0.05, 0, 0.05, 0.015, 0.62, 0x8a6440)
    }
  })
  m.finish(k => {
    // Sawdust, a peavey, offcuts.
    rubble(k, 0.6, 0, 0.45, 0.45, 0.25, 12, 0xd9b984, 3)
    k.blob(0.45, 0.02, 0.55, 0.35, 0.06, 0.25, 0xe0c393, 0.9, 0.2)
    implement(k, 'axe', [1.3, 0.02, 0.55], [1.35, 0.6, 0.3])
    k.beam([-0.55, 0.05, 1.3], [0.1, 0.05, 1.45], 0.05, 0xd2a774)
    if (ornate) log(k, [-0.75, 0.08, 1.05], [-0.4, 0.08, 1.35], 0.08, 9, 8, true)
  })
}

// ------------------------------------------------------------------ hops

/** One bine on its string: a climbing stem in clumps of leaves, cones in autumn. */
function bine(m: HouseKit, a: Vec, b: Vec, grow: number, season: number, seed: number, rich: boolean) {
  const r = new Random(seed)
  const len = Math.hypot(b[0] - a[0], b[1] - a[1], b[2] - a[2]) * grow
  const n = Math.max(2, Math.round(len / (rich ? 0.2 : 0.34)))
  const tone = season === 0 ? 0x86b14c : season === 1 ? 0x4c7a2c : 0x6f8a34
  rope(m, a, b, 0.006, 0, 0xc2a878)
  if (rich) return hopBine(m, a, b, grow, season, seed)
  for (let i = 0; i < n; i++) {
    const t = ((i + 0.5) / n) * grow
    const p: Vec = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
    const s = (season === 0 ? 0.07 : 0.12) * r.n(0.8, 1.2) * (1 - 0.35 * (i / n))
    const ang = i * 2.2 + seed
    m.blob(
      p[0] + Math.sin(ang) * s * 0.4,
      p[1],
      p[2] + Math.cos(ang) * s * 0.4,
      s,
      s * 0.8,
      s,
      tint(tone, r.n(0.85, 1.12)),
      0.8,
      0.25
    )
    if (season === 2 && i > 1)
      for (let j = 0; j < 3; j++) {
        const c = ang + j * 2.1
        m.blob(
          p[0] + Math.sin(c) * s * 0.9,
          p[1] - s * 0.5,
          p[2] + Math.cos(c) * s * 0.9,
          0.035,
          0.05,
          0.035,
          tint(0xc8cf78, r.n(0.9, 1.1)),
          0.9,
          0.1
        )
      }
  }
}

function hops(m: HouseKit, ornate: boolean) {
  const season = almanac.season
  floor(m, 0, 0, 2.15, 2.05, 0x7a6448, 41, 0x6f6a45)
  const xs = [-1.5, -0.5, 0.5, 1.5],
    zs = [-1.25, -0.2, 0.85],
    h = 2.75
  const r = new Random(8)
  // Hilled rows where the bines come up.
  for (const z of zs) m.blob(0, 0, z, 1.75, 0.07, 0.16, 0x6d553a, 0.8, 0.2)
  if (season === 3) {
    // Winter: the poles stand together in tents, the wires are down.
    for (const [cx, cz, seed] of [
      [-0.9, -0.4, 1],
      [0.8, 0.25, 2],
    ]) {
      const n = 7
      for (let i = 0; i < n; i++) {
        const a = (i * tau) / n + seed
        limb(
          m,
          [
            { p: [cx + Math.sin(a) * 0.62, -0.05, cz + Math.cos(a) * 0.62], r: 0.04 },
            { p: [cx - Math.sin(a) * 0.08, h * 0.9, cz - Math.cos(a) * 0.08], r: 0.025 },
          ],
          5,
          tint(0x8a6a48, r.n(0.85, 1.1)),
          Skin.Wood
        )
      }
      rope(m, [cx - 0.12, h * 0.78, cz], [cx + 0.12, h * 0.78, cz + 0.05], 0.015)
    }
    for (const x of xs) for (const z of zs) m.blob(x, 0, z, 0.06, 0.03, 0.06, 0x5a4632)
    m.finish(k => {
      rope(k, [-1.6, 0.03, 1.4], [-0.6, 0.03, 1.55], 0.01, 0, 0x9a8a6a)
      k.blob(1.4, 0.02, -1.3, 0.25, 0.08, 0.2, 0x6b5a3e)
    })
    return
  }
  const tops: Vec[][] = zs.map(z => xs.map(x => [x + r.n(-0.05, 0.05), h, z + r.n(-0.05, 0.05)] as Vec))
  for (const row of tops)
    for (const t of row) {
      limb(
        m,
        [
          { p: [t[0], -0.1, t[2]], r: 0.045 },
          { p: t, r: 0.03 },
        ],
        6,
        tint(0x8a6a48, r.n(0.85, 1.1)),
        Skin.Wood
      )
    }
  for (const row of tops) for (let i = 0; i < row.length - 1; i++) rope(m, row[i], row[i + 1], 0.008, 0.04, 0x7a7a78)
  // Two strings per bay from the hill to the wire, a bine on each.
  const grow = season === 0 ? 0.28 : season === 1 ? 0.95 : 1
  let seed = 3
  for (const row of tops)
    for (let i = 0; i < row.length - 1; i++)
      for (const f of [0.3, 0.7]) {
        const top: Vec = [row[i][0] + (row[i + 1][0] - row[i][0]) * f, h - 0.05, row[i][2]]
        const foot: Vec = [top[0] + (f < 0.5 ? -0.15 : 0.15), 0.05, top[2] + 0.12]
        bine(m, foot, top, grow, season, seed++, ornate)
      }
  // Ladder and basket for the pickers when the cones are ripe.
  if (season === 2) {
    ladder(m, [1.85, 0, 0.3], [1.55, 2.3, 0.0], 0.3)
    basket(m, -1.85, 0, 0.4, 1.1)
    basket(m, -1.75, 0, 0.0, 1)
  }
  m.finish(k => {
    implement(k, 'rake', [1.9, 0.02, -0.8], [1.95, 0.9, -0.95])
    if (season === 2) sack(k, -1.9, 0, -0.45, 0.85, { tone: 0xcdbf8a })
  })
}

// --------------------------------------------------------------- brewery

function brewery(m: HouseKit, ornate: boolean) {
  floor(m, 0, 0.2, 1.85, 1.7, 0x9a8a6a, 51, 0x8a7a55)
  const w = 2.2,
    d = 1.75,
    h = 1.7
  frame(m, w, d, h, 0xf1dcae, 0x5e4a30, { door: -0.45, panes: 1, skip: [1] })
  roof(m, 0, h, 0, w + 0.18, d + 0.14, 1.35, 0xa3452a, Skin.Tile, 0xf1dcae)
  // The louvred vent on the ridge lets the steam out of the copper.
  m.box(0.2, h + 1.32, 0, 0.42, 0.34, 0.42, tint(0x8a6440, 0.9), Skin.Board)
  for (let i = 0; i < 3; i++) m.box(0.2, h + 1.22 + i * 0.09, 0.22, 0.4, 0.025, 0.04, Dark)
  m.at(0.2, h + 1.49, 0, 0, () => roof(m, 0, 0, 0, 0.56, 0.56, 0.24, 0xa3452a, Skin.Tile, 0x8a6440))
  m.fume(0.2, h + 1.6, 0, 0.8)
  // The malt loft: a door in the gable, a hoist beam and a sack on the rope.
  m.box(-w / 2 - 0.08, h + 0.42, 0, 0.04, 0.5, 0.36, 0x4a3524, Skin.Board)
  m.beam([-w / 2, h + 0.8, 0], [-w / 2 - 0.45, h + 0.8, 0], 0.08, Oak)
  rope(m, [-w / 2 - 0.4, h + 0.78, 0], [-w / 2 - 0.4, 0.9, 0], 0.01)
  sack(m, -w / 2 - 0.4, 0.62, 0, 0.7, { tone: 0xd2bf8a, lean: 0 })
  // The brewhouse: open lean-to, brick hearth, copper with its hood.
  const lx = w / 2
  for (const z of [-0.68, 0.68]) post(m, lx + 0.62, z, 1.2)
  lean(m, [lx + 0.75, 1.2, 0.8], [lx + 0.75, 1.2, -0.8], [lx + 0.02, 1.6, -0.8], [lx + 0.02, 1.6, 0.8], 0xa3452a)
  m.cylinder(lx + 0.32, 0, 0.05, 0.36, 0.34, 0.5, 0x9a4a32, 12, Skin.Stone, 0.7)
  m.box(lx + 0.32, 0.17, 0.4, 0.2, 0.22, 0.08, 0x1a1410)
  m.cylinder(lx + 0.32, 0.5, 0.05, 0.33, 0.36, 0.28, copper, 16, Skin.Plain, 0.9)
  m.blob(lx + 0.32, 0.8, 0.05, 0.34, 0.16, 0.34, tint(copper, 1.08), 0.9, 0.04)
  m.tube([lx + 0.32, 0.9, 0.05], [lx + 0.12, 1.5, 0.05], 0.05, 0.05, tint(copper, 0.9), Skin.Plain, 8)
  m.cylinder(lx + 0.32, 0.5, 0.05, 0.37, 0.37, 0.03, tint(copper, 0.75), 16, Skin.Plain, 1, false)
  m.motor(lx + 0.32, 0.17, 0.42, 'glow', k => {
    k.blob(0, 0, 0, 0.09, 0.05, 0.03, 0xff7a2a, 1, 0.2)
  })
  m.fire(lx + 0.32, 0.4, 0.5)
  m.fume(lx + 0.4, 1.7, 0.2, 0.7)
  tub(m, lx + 0.42, -0.5, 0.2, 0.36, 0xa0702e)
  // Casks on chocks and stacked, a cart of malt sacks at the door.
  m.at(-0.55, 0, 1.25, 0, () => {
    for (const s of [-1, 1]) m.box(0, 0.04, s * 0.18, 0.95, 0.08, 0.08, tint(Oak, 0.8), Skin.Wood)
    for (let i = 0; i < 3; i++)
      m.at(-0.3 + i * 0.3, 0.2, 0, Math.PI / 2, () => m.at(0, 0, 0, 0, () => barrel(m, 0, -0.18, 0, 0.82)))
    barrel(m, 0.6, 0, 0.0, 0.9)
  })
  crate(m, 0.55, 0, 1.3, 0.8)
  m.finish(k => {
    sack(k, 0.9, 0, 1.25, 0.8, { tone: 0xd2bf8a })
    sack(k, 1.05, 0, 1.05, 0.75, { tone: 0xc9b07a, lean: -0.1 })
    bucket(k, lx + 0.7, 0, 0.75, 0.9)
    if (ornate) implement(k, 'shovel', [lx + 0.6, 0.02, -0.75], [lx + 0.5, 0.75, -0.6])
  })
}

// ---------------------------------------------------------------- tavern

/** The landlord's sign: a painted board under an iron arm, a green bush. */
function inn(m: HouseKit, x: number, y: number, z: number, side: number) {
  m.at(x, y, z, 0, () => {
    m.beam([0, 0, 0], [0, 0, 0.62], 0.04, iron, 0.04, Skin.Plain)
    m.beam([0, -0.25, 0], [0, 0, 0.35], 0.025, iron, 0.025, Skin.Plain)
    for (const q of [0.12, 0.5]) m.tube([0, 0, q], [0, -0.12, q], 0.006, 0.006, iron, Skin.Plain, 4)
    m.box(0, -0.32, 0.31, 0.03, 0.4, 0.46, banner(side), Skin.Board)
    m.box(0, -0.32, 0.31, 0.034, 0.44, 0.5, Gold)
    m.box(0, -0.32, 0.31, 0.036, 0.4, 0.46, banner(side), Skin.Board)
    for (const s of [-1, 1]) {
      // A gilded tankard painted on both faces.
      m.box(s * 0.02, -0.34, 0.29, 0.005, 0.18, 0.13, Gold)
      m.blob(s * 0.02, -0.24, 0.29, 0.005, 0.04, 0.08, Cream)
      m.box(s * 0.02, -0.34, 0.39, 0.005, 0.1, 0.03, Gold)
    }
    m.blob(0, 0.02, 0.7, 0.12, 0.12, 0.12, 0x4f6e2e, 0.8, 0.3)
    m.blob(0.03, 0.06, 0.66, 0.08, 0.08, 0.08, 0x638a38, 0.8, 0.3)
  })
}
/** A trestle table with two benches, tankards and a jug. */
function table(m: HouseKit, x: number, z: number, yaw: number, seed: number) {
  const r = new Random(seed)
  m.at(x, 0, z, yaw, () => {
    m.box(0, 0.5, 0, 1.0, 0.05, 0.4, tint(Oak, 1.05), Skin.Board)
    for (const s of [-1, 1]) {
      m.beam([s * 0.38, 0, -0.14], [s * 0.38, 0.48, 0.1], 0.05, Oak)
      m.beam([s * 0.38, 0, 0.14], [s * 0.38, 0.48, -0.1], 0.05, Oak)
      m.box(0, 0.3, s * 0.42, 1.0, 0.04, 0.16, tint(Oak, 0.95), Skin.Board)
      for (const q of [-0.4, 0.4]) m.box(q, 0.15, s * 0.42, 0.05, 0.3, 0.12, Wood)
    }
    m.finish(k => {
      for (let i = 0; i < 3; i++) {
        const tx = r.n(-0.4, 0.4),
          tz = r.n(-0.12, 0.12)
        k.cylinder(tx, 0.525, tz, 0.04, 0.045, 0.11, 0x8a6440, 8, Skin.Wood)
        k.cylinder(tx, 0.635, tz, 0.04, 0.04, 0.01, 0xf2e6c8, 8)
      }
      k.cylinder(0.1, 0.525, 0.05, 0.05, 0.065, 0.16, 0x9a6a4a, 10)
    })
  })
}

function tavern(m: HouseKit, ornate: boolean, side: number) {
  floor(m, 0, 0.35, 1.9, 1.55, 0xb8a383, 61, 0x8d7a55)
  const w = 2.6,
    d = 1.75,
    h = 1.4,
    wall = 0xf6e3bc,
    shutter = 0x7a3a2e
  frame(m, w, d, h, wall, shutter, { door: -0.5, panes: 2 })
  // The jettied upper floor, warm windows all round.
  const up = 2.5
  m.box(0, (h + up) / 2 + 0.04, 0, w + 0.2, up - h - 0.04, d + 0.16, wall, Skin.Plaster, 0.85)
  m.box(0, h + 0.02, 0, w + 0.28, 0.12, d + 0.22, Dark, Skin.Wood)
  for (let j = 0; j < 4; j++) {
    const width = (j % 2 ? d : w) + (j % 2 ? 0.16 : 0.2),
      front = ((j % 2 ? w : d) + (j % 2 ? 0.2 : 0.16)) / 2
    m.at(0, 0, 0, (j * Math.PI) / 2, () => {
      for (const s of [-1, 1]) {
        m.box(s * (width / 2 - 0.03), (h + up) / 2, front + 0.02, 0.11, up - h, 0.1, Wood, Skin.Wood)
        m.beam([s * width * 0.47, up - 0.05, front + 0.03], [s * width * 0.3, h + 0.1, front + 0.03], 0.07, Wood)
        m.beam([s * width * 0.3, up - 0.05, front + 0.03], [s * width * 0.47, h + 0.1, front + 0.03], 0.07, Wood)
      }
      m.box(0, up - 0.05, front + 0.04, width + 0.06, 0.1, 0.1, Dark, Skin.Wood)
      const n = j % 2 ? 1 : 3
      for (let i = 0; i < n; i++) windowBox(m, (i - (n - 1) / 2) * 0.72, 1.95, front + 0.05, 0.38, 0.46, shutter)
      if (j === 0 && ornate) for (const x of [-0.72, 0, 0.72]) planter(m, x, 1.66, front + 0.2)
    })
  }
  roof(m, 0, up, 0, w + 0.42, d + 0.36, 1.45, 0xa3452a, Skin.Tile, wall)
  chimney(m, 0.75, up + 0.2, -0.35, 1.6)
  m.at(-0.4, up + 0.75, d * 0.3, Math.PI / 2, () => {
    m.box(0, 0, 0, 0.7, 0.55, 0.65, wall, Skin.Plaster)
    roof(m, 0, 0.24, 0, 0.78, 0.72, 0.4, 0xa3452a)
    m.at(0, 0, 0, -Math.PI / 2, () => windowBox(m, 0, 0, 0.36, 0.24, 0.3))
  })
  inn(m, w / 2 + 0.12, 2.05, d / 2 + 0.1, side)
  lantern(m, -0.1, 1.1, d / 2 + 0.18)
  lantern(m, 1.05, 1.1, d / 2 + 0.18)
  m.lamp(0.3, 0.9, 1.4)
  // Benches and tables in front, a barrel for those who stand.
  table(m, 0.45, 1.42, 0, 3)
  table(m, -1.25, 1.2, 0.5, 7)
  barrel(m, 1.5, 0, 1.0, 1.05)
  m.box(1.5, 0.66, 1.0, 0.32, 0.02, 0.32, Oak, Skin.Board)
  barrel(m, -1.55, 0, -0.55, 1.1)
  barrel(m, -1.6, 0, -0.05, 1.0)
  m.finish(k => {
    k.cylinder(1.45, 0.68, 0.95, 0.04, 0.045, 0.11, 0x8a6440, 8, Skin.Wood)
    k.cylinder(1.45, 0.79, 0.95, 0.04, 0.04, 0.01, 0xf2e6c8, 8)
    if (ornate) {
      bucket(k, -0.95, 0, 1.0, 0.8)
      basket(k, 1.35, 0, 0.55, 0.8)
    }
  })
}

// -------------------------------------------------------------- vineyard

/** A vine stock on its stake, dressed for the season. */
function vine(m: HouseKit, x: number, y: number, z: number, season: number, seed: number, rich: boolean) {
  const r = new Random(seed)
  m.beam([x + 0.06, y - 0.1, z], [x + 0.06, y + 0.85, z], 0.03, 0x8a6a48)
  const head: Vec = [x + r.n(-0.03, 0.03), y + 0.42, z + r.n(-0.03, 0.03)]
  limb(
    m,
    [
      { p: [x, y - 0.05, z], r: 0.035 },
      { p: [x - 0.02, y + 0.2, z + 0.02], r: 0.03 },
      { p: head, r: 0.025 },
    ],
    5,
    0x4e3424,
    Skin.Wood
  )
  if (season === 3) {
    for (let i = 0; i < 3; i++) {
      const a = r.n(0, tau)
      m.tube(
        head,
        [head[0] + Math.sin(a) * 0.15, head[1] + 0.18, head[2] + Math.cos(a) * 0.1],
        0.008,
        0.005,
        0x5a3c28,
        Skin.Wood,
        4
      )
    }
    return
  }
  if (rich) return vineBush(m, head, y + 0.62, season, seed)
  const tones = [
    [0x9ac25a, 0x86b14c],
    [0x4c7a2c, 0x5d8a34],
    [0xc9a03a, 0xb5502e, 0x8a9a3a, 0xd47a2e],
  ][season]
  const n = season === 0 ? 3 : rich ? 7 : 4
  for (let i = 0; i < n; i++) {
    const a = (i / n) * tau + seed
    const s = (season === 0 ? 0.06 : 0.13) * r.n(0.8, 1.2)
    m.blob(
      head[0] + Math.sin(a) * 0.12,
      head[1] + 0.12 + r.n(0, 0.3),
      head[2] + Math.cos(a) * 0.09,
      s,
      s * 0.75,
      s,
      r.pick(tones),
      0.8,
      0.25
    )
  }
  if (season >= 1)
    for (let i = 0; i < (rich ? 3 : 2); i++) {
      const a = r.n(0, tau)
      const p: Vec = [head[0] + Math.sin(a) * 0.12, head[1] + r.n(0, 0.15), head[2] + Math.cos(a) * 0.12]
      const c = season === 2 ? 0x4a2a5a : 0x9ab04a
      const g = season === 2 ? 1 : 0.6
      m.blob(p[0], p[1], p[2], 0.04 * g, 0.07 * g, 0.04 * g, c, 0.7, 0.3)
      m.blob(p[0], p[1] - 0.05 * g, p[2], 0.028 * g, 0.04 * g, 0.028 * g, tint(c, 0.9), 0.7, 0.3)
    }
}

function vineyard(m: HouseKit, ornate: boolean) {
  const season = almanac.season
  const r = new Random(12)
  // Terraces climb towards the back, each held by dry stone walls that
  // return down the sides, so the slope reads from every direction.
  const steps = [
    { z: 1.45, y: 0.14 },
    { z: 0.5, y: 0.38 },
    { z: -0.45, y: 0.62 },
    { z: -1.4, y: 0.86 },
  ]
  const span = (z: number) => Math.sqrt(Math.max(0, 2.35 ** 2 - z * z))
  for (let i = 0; i < steps.length; i++) {
    const { z, y } = steps[i]
    const back = i + 1 < steps.length ? steps[i + 1].z : -1.95
    const half = Math.min(span(z), span(back)) - 0.1
    const mid = (z + back) / 2
    m.box(0, (y - 0.5) / 2, mid, half * 2, y + 0.5, z - back, 0xa89c86, Skin.Stone, 0.7)
    m.box(
      0,
      y + 0.012,
      mid - 0.02,
      half * 2 - 0.08,
      0.02,
      z - back - 0.1,
      season === 3 ? 0xdde4ec : 0x6d6a3c,
      Skin.Plain
    )
    // A capping of flat stones along the front and down both sides.
    const n = Math.round((half * 2) / 0.32)
    for (let k = 0; k < n; k++) {
      const x = -half + (k + 0.5) * ((half * 2) / n)
      m.box(x, y + 0.02, z - 0.06, (half * 2) / n - 0.02, 0.05, 0.16, tint(0xb8ac94, r.n(0.88, 1.08)), Skin.Stone)
    }
    for (const s of [-1, 1]) {
      const l = z - back,
        c = Math.max(1, Math.round(l / 0.32))
      for (let k = 0; k < c; k++)
        m.box(
          s * (half - 0.06),
          y + 0.02,
          z - (k + 0.5) * (l / c),
          0.16,
          0.05,
          l / c - 0.02,
          tint(0xb8ac94, r.n(0.88, 1.08)),
          Skin.Stone
        )
    }
    if (i === steps.length - 1) continue
    // One row of vines a little behind the wall.
    const row = z - 0.45
    const m2 = Math.round((half * 2 - 0.4) / (ornate ? 0.36 : 0.5))
    for (let k = 0; k <= m2; k++) {
      const x = -half + 0.2 + (k * (half * 2 - 0.4)) / m2
      vine(m, x, y, row, season, i * 31 + k, ornate)
    }
    rope(m, [-half + 0.2, y + 0.62, row], [half - 0.2, y + 0.62, row], 0.006, 0.03, 0x8a8a7a)
  }
  // Steps up the terraces on the right, a little shelter on the top.
  for (let i = 0; i < steps.length - 1; i++)
    for (let k = 0; k < 2; k++)
      hewn(
        m,
        1.35,
        steps[i].y + 0.12 * k - 0.1,
        steps[i].z + 0.12 - k * 0.2,
        0.35,
        0.14,
        0.22,
        0,
        0xb3a68e,
        i * 3 + k
      )
  const top = steps[steps.length - 1]
  m.at(-0.55, top.y, top.z - 0.27, 0, () => {
    m.box(0, 0.4, 0, 0.7, 0.8, 0.48, 0xc9bfa6, Skin.Stone, 0.8)
    m.box(0, 0.32, 0.245, 0.3, 0.62, 0.02, 0x2a221c)
    roof(m, 0, 0.8, 0, 0.82, 0.6, 0.38, 0x9a4a32, Skin.Tile, 0xc9bfa6)
  })
  if (season === 2) {
    basket(m, 0.4, steps[1].y, steps[1].z - 0.15, 1.05)
    basket(m, -0.6, steps[0].y, steps[0].z - 0.2, 1)
    tub(m, 1.2, 1.82, 0.22, 0.32, 0x4a2a4a)
  }
  m.finish(k => {
    implement(k, 'shovel', [0.6, top.y, top.z - 0.1], [0.55, top.y + 0.7, top.z - 0.35])
    if (season === 3)
      for (let i = 0; i < 4; i++)
        k.beam(
          [0.1 + i * 0.12, top.y + 0.04, top.z - 0.1],
          [0.15 + i * 0.12, top.y + 0.04, top.z - 0.45],
          0.03,
          0x8a6a48
        )
  })
}

// ----------------------------------------------------------------- press

function press(m: HouseKit, ornate: boolean) {
  floor(m, 0, 0, 1.8, 1.55, 0x9a8a72, 71, 0x8a7a55)
  const eave = 1.55
  for (const x of [-1.15, 1.15]) for (const z of [-0.8, 0.8]) post(m, x, z, eave)
  for (const z of [-0.8, 0.8]) m.box(0, eave - 0.05, z, 2.5, 0.12, 0.12, Dark, Skin.Wood)
  for (const x of [-1.15, 1.15]) m.box(x, eave - 0.05, 0, 0.12, 0.12, 1.7, Dark, Skin.Wood)
  roof(m, 0, eave, 0, 2.72, 2.0, 1.0, 0x9a4a32, Skin.Tile, 0xb08a5e)
  rough(() => {
    for (let i = 0; i < 8; i++)
      m.box(-1.05 + i * 0.3, 0.6, -0.82, 0.28, 1.1, 0.04, tint(0x8a6a48, 0.85 + 0.1 * (i % 3)), Skin.Board, 0.8)
  })
  // The great tree: a beam between two cheeks, pressed down by a screw.
  for (const z of [-0.2, 0.2]) {
    m.box(-1.0, 0.85, z, 0.24, 1.9, 0.16, tint(Oak, 0.85), Skin.Wood)
    for (const y of [0.85, 1.15, 1.45]) m.box(-1.0, y, z * 1.45, 0.06, 0.06, 0.04, Dark)
  }
  m.box(-1.0, 1.82, 0, 0.3, 0.14, 0.6, Dark, Skin.Wood)
  const beam: [Vec, Vec] = [
    [-1.45, 1.22, 0],
    [1.4, 0.98, 0],
  ]
  m.beam(beam[0], beam[1], 0.24, tint(Oak, 0.9), 0.22)
  for (const t of [0.2, 0.5, 0.8]) {
    const x = beam[0][0] + (beam[1][0] - beam[0][0]) * t,
      y = beam[0][1] + (beam[1][1] - beam[0][1]) * t
    m.box(x, y, 0, 0.05, 0.26, 0.25, iron)
  }
  // The bed with the pressed mash under boards and blocks.
  m.box(-0.35, 0.18, 0, 0.95, 0.3, 0.95, tint(Oak, 0.8), Skin.Board)
  m.box(-0.35, 0.34, 0, 0.85, 0.03, 0.85, 0x4a2a3a)
  m.box(-0.35, 0.47, 0, 0.62, 0.22, 0.62, 0x6a3a4a, Skin.Plain)
  for (let i = 0; i < 4; i++)
    m.box(-0.35, 0.6 + i * 0.1, 0, 0.66 - i * 0.08, 0.08, 0.66, tint(Oak, 1.05 - i * 0.04), Skin.Board)
  m.box(-0.35, 0.04, 0.55, 0.1, 0.06, 0.2, Oak)
  tub(m, -0.35, 0.82, 0.2, 0.26, 0x5a2a4a)
  // The screw at the far end, its stone weight and the turning bar.
  const sx = 1.15
  m.cylinder(sx, 0, 0, 0.32, 0.3, 0.42, 0xb3a68e, 10, Skin.Rock, 0.8)
  m.tube([sx, 0.4, 0], [sx, 1.55, 0], 0.06, 0.06, tint(Oak, 1.1), Skin.Wood, 8)
  for (let i = 0; i < 9; i++) m.cylinder(sx, 0.45 + i * 0.11, 0, 0.075, 0.075, 0.025, Dark, 8, Skin.Plain, 1, false)
  m.motor(sx, 1.25, 0, 'spin', k => k.beam([-0.42, 0, 0], [0.42, 0, 0], 0.045, Oak), { axis: 1, rate: 0.45 })
  // Casks and vats of new wine.
  for (const [x, z] of [
    [0.45, -0.45],
    [0.55, 0.5],
  ])
    tub(m, x, z, 0.24, 0.42, 0x4a2238)
  m.at(-1.35, 0, 1.25, 0.2, () => {
    for (const s of [-1, 1]) m.box(0, 0.04, s * 0.18, 0.8, 0.08, 0.08, tint(Oak, 0.8), Skin.Wood)
    for (let i = 0; i < 2; i++) m.at(-0.2 + i * 0.4, 0.2, 0, Math.PI / 2, () => barrel(m, 0, -0.18, 0, 0.82))
  })
  barrel(m, 1.35, 0, 1.1, 0.95)
  m.finish(k => {
    basket(k, 0.15, 0, 1.2, 0.95)
    bucket(k, 0.9, 0, 1.25, 0.85)
    if (ornate) k.blob(0.15, 0.25, 1.2, 0.14, 0.05, 0.14, 0x4a2a5a, 0.7, 0.3)
  })
}

// ------------------------------------------------------------- sheepfold

/** A hurdle of woven hazel between two stakes. */
function hurdle(m: Kit, a: Vec, b: Vec, seed: number) {
  const l = Math.hypot(b[0] - a[0], b[2] - a[2])
  m.at((a[0] + b[0]) / 2, 0, (a[2] + b[2]) / 2, Math.atan2(b[0] - a[0], b[2] - a[2]) - Math.PI / 2, () => {
    for (const s of [-1, 1]) m.beam([(s * l) / 2, -0.05, 0], [(s * l) / 2, 0.68, 0], 0.045, 0x7a5a3a)
    const n = Math.max(3, Math.round(l / 0.18))
    for (let i = 1; i < n; i++)
      m.beam([-l / 2 + (i * l) / n, 0.02, 0], [-l / 2 + (i * l) / n, 0.6, 0], 0.018, 0x8a6a48)
    for (let j = 0; j < 6; j++) {
      const y = 0.08 + j * 0.095
      for (let i = 0; i < n; i++) {
        const x0 = -l / 2 + (i * l) / n,
          x1 = x0 + l / n
        const o = ((i + j + seed) % 2 ? 1 : -1) * 0.016
        m.beam([x0, y, o], [x1, y, -o], 0.03, tint(0x9a7a52, 0.9 + 0.1 * ((i + j) % 3)), 0.02)
      }
    }
  })
}

function sheepfold(m: HouseKit, ornate: boolean) {
  floor(m, 0, 0.3, 2.2, 1.9, 0x7d7a48, 81, 0x6f6a45)
  // The cote: low stone walls, a deep straw roof down to the ground.
  const w = 3.1,
    d = 1.05,
    cz = -1.25,
    h = 0.82
  m.box(0, h / 2 - 0.1, cz, w, h + 0.2, d, 0xa89c86, Skin.Stone, 0.6)
  for (const x of [-0.9, 0.4]) m.box(x, 0.33, cz + d / 2 + 0.005, 0.42, 0.66, 0.02, 0x1e1812)
  for (const x of [-0.9, 0.4])
    for (const s of [-1, 1]) m.box(x + s * 0.24, 0.36, cz + d / 2 + 0.03, 0.07, 0.72, 0.07, Wood, Skin.Wood)
  roof(m, 0, h, cz, w + 0.3, d + 0.42, 0.95, 0xc9a24e, Skin.Straw, 0xa89c86)
  // A hay rack along the front, a trough of water.
  m.at(1.25, 0, cz + 0.75, 0, () => {
    for (const s of [-1, 1]) m.box(s * 0.42, 0.35, 0, 0.06, 0.7, 0.06, Wood)
    m.box(0, 0.7, 0, 0.9, 0.05, 0.06, Oak)
    m.box(0, 0.3, 0.06, 0.9, 0.05, 0.06, Oak)
    for (let i = 0; i < 8; i++) m.beam([-0.38 + i * 0.11, 0.32, 0.06], [-0.38 + i * 0.11, 0.7, -0.08], 0.018, Wood)
    m.blob(0, 0.64, -0.03, 0.42, 0.12, 0.1, 0xd9b45a, 0.9, 0.3)
  })
  m.box(-1.2, 0.13, 0.45, 0.8, 0.22, 0.24, tint(Oak, 0.8), Skin.Board)
  m.box(-1.2, 0.23, 0.45, 0.72, 0.01, 0.16, water)
  // The pen: hurdles round the yard, a gate open at the front.
  const pen: Vec[] = [
    [-1.75, 0, -0.6],
    [-1.85, 0, 0.4],
    [-1.55, 0, 1.3],
    [-0.75, 0, 1.75],
    [0.25, 0, 1.85],
    [1.15, 0, 1.6],
    [1.75, 0, 0.9],
    [1.85, 0, -0.1],
    [1.75, 0, -0.6],
  ]
  for (let i = 0; i < pen.length - 1; i++) if (i !== 3) hurdle(m, pen[i], pen[i + 1], i)
  m.at(-0.6, 0, 2.05, 0.6, () => hurdle(m, [-0.45, 0, 0], [0.45, 0, 0], 9))
  // Hay heaped by the cote.
  m.blob(1.75, 0, -1.75, 0.35, 0.42, 0.3, 0xd2aa52, 0.9, 0.35, Skin.Straw)
  m.finish(k => {
    implement(k, 'fork', [1.95, 0.02, -1.35], [2.05, 0.95, -1.55])
    bucket(k, -0.75, 0, 0.45, 0.8)
    if (ornate)
      for (let i = 0; i < 5; i++) k.blob(-0.6 + i * 0.35, 0.02, 0.6 + (i % 2) * 0.5, 0.08, 0.02, 0.06, 0xc2a256)
  })
}

// ---------------------------------------------------------------- hunter

/** Skull plate and two forked beams, facing +Z. */
function antlers(m: Kit, x: number, y: number, z: number, s: number) {
  const bone = 0xd8c39a
  m.box(x, y, z, 0.16 * s, 0.2 * s, 0.03, tint(Oak, 0.8), Skin.Board)
  m.blob(x, y - 0.01 * s, z + 0.03, 0.045 * s, 0.075 * s, 0.03 * s, 0xe6dabd, 0.9, 0.1)
  for (const d of [-1, 1]) {
    const at = (a: number, b: number, c: number): Vec => [x + d * a * s, y + b * s, z + 0.03 + c * s]
    m.tube(at(0.03, 0.05, 0), at(0.16, 0.16, 0.06), 0.014 * s, 0.013 * s, bone, Skin.Plain, 5)
    m.tube(at(0.16, 0.16, 0.06), at(0.22, 0.38, 0.05), 0.013 * s, 0.007 * s, bone, Skin.Plain, 5)
    m.tube(at(0.08, 0.09, 0.03), at(0.1, 0.18, 0.14), 0.009 * s, 0.004 * s, bone, Skin.Plain, 4)
    m.tube(at(0.18, 0.23, 0.06), at(0.29, 0.29, 0.13), 0.009 * s, 0.004 * s, bone, Skin.Plain, 4)
    m.tube(at(0.21, 0.33, 0.05), at(0.14, 0.42, 0.08), 0.008 * s, 0.004 * s, bone, Skin.Plain, 4)
  }
}
/** A hare or a pheasant, hung up by the feet. */
function quarry(m: Kit, x: number, y: number, z: number, bird: boolean) {
  const c = bird ? 0x7a4322 : 0x9a7a58
  m.beam([x, y, z], [x, y - 0.1, z], 0.008, 0xb79a68)
  m.blob(x, y - (bird ? 0.2 : 0.23), z, 0.045, bird ? 0.1 : 0.14, 0.045, c, 0.92, 0.2)
  m.blob(x, y - (bird ? 0.33 : 0.39), z + 0.01, 0.026, 0.035, 0.03, bird ? 0x24513a : c, 0.9, 0.1)
  if (bird) m.beam([x, y - 0.12, z - 0.02], [x + 0.03, y + 0.1, z - 0.05], 0.02, 0x8a5a30, 0.008)
  else
    for (const d of [-1, 1]) m.beam([x + d * 0.012, y - 0.4, z], [x + d * 0.022, y - 0.5, z + 0.01], 0.014, c, 0.008)
}

function hunter(m: HouseKit, ornate: boolean) {
  floor(m, 0.05, 0.15, 1.6, 1.5, 0x7f6c4c, 121, 0x7d7348)
  // A log house on fieldstones, the gable with the antlers to the front.
  const w = 1.9,
    d = 1.55,
    cz = -0.55,
    h = 1.25
  m.box(0, 0.06, cz, w + 0.14, 0.42, d + 0.14, 0x8f887c, Skin.Rock, 0.6)
  const rows = 6,
    step = (h - 0.26) / rows
  for (let i = 0; i < rows; i++) {
    const y = 0.26 + step * (i + 0.5),
      tone = tint(0x7a5636, 0.88 + 0.07 * ((i * 5) % 4))
    for (const s of [-1, 1]) {
      m.tube(
        [-w / 2 - 0.13, y, cz + (s * d) / 2],
        [w / 2 + 0.13, y, cz + (s * d) / 2],
        step * 0.54,
        step * 0.52,
        tone,
        Skin.Wood,
        8
      )
      m.tube(
        [(s * w) / 2, y + step * 0.3, cz - d / 2 - 0.13],
        [(s * w) / 2, y + step * 0.3, cz + d / 2 + 0.13],
        step * 0.54,
        step * 0.52,
        tint(tone, 0.94),
        Skin.Wood,
        8
      )
    }
  }
  m.at(0, 0, cz, Math.PI / 2, () => roof(m, 0, h, 0, d + 0.62, w + 0.5, 1.05, 0x6a5138, Skin.Tile, 0x7a5636))
  const front = cz + d / 2 + 0.09
  door(m, -0.35, 0.12, front + 0.02, 0.52, 0.88, 0x4a3524)
  m.box(0.42, 0.78, front + 0.02, 0.4, 0.36, 0.03, 0x1b2126, Skin.Plain)
  for (const s of [-1, 1]) m.box(0.42 + s * 0.29, 0.78, front + 0.04, 0.17, 0.42, 0.03, 0x3f5232, Skin.Board)
  antlers(m, 0, 1.72, front + 0.24, 1.15)
  // Game hangs along a rail beside the house, a hide dries in its frame.
  for (const z of [-1.0, 0.15]) m.beam([1.42, -0.05, z], [1.42, 1.2, z], 0.06, 0x6a4a30)
  m.beam([1.42, 1.16, -1.12], [1.42, 1.16, 0.27], 0.05, 0x7a5636)
  for (let i = 0; i < 5; i++) quarry(m, 1.42, 1.13, -0.85 + i * 0.21, i % 2 === 1)
  stretched(m, -1.15, 0.85, 0.75, 0xb08a5e, 7)
  // A straw butt with a painted ring keeps the eye in practice.
  m.at(1.2, 0, 1.0, -0.5, () => {
    for (const s of [-1, 1]) m.beam([s * 0.2, -0.05, 0.12], [s * 0.1, 0.8, -0.04], 0.04, 0x7a5a3a)
    m.tube([0, 0.52, -0.02], [0, 0.52, 0.1], 0.25, 0.25, 0xb8923f, Skin.Straw, 18)
    m.tube([0, 0.52, 0.1], [0, 0.52, 0.108], 0.17, 0.17, 0xe9dfc8, Skin.Plain, 14)
    m.tube([0, 0.52, 0.108], [0, 0.52, 0.114], 0.07, 0.07, 0xa0332a, Skin.Plain, 12)
  })
  // Split logs under the eaves.
  for (let j = 0; j < 4; j++)
    for (let i = 0; i < 6 - (j % 2); i++)
      m.tube(
        [-w / 2 - 0.2, 0.08 + j * 0.12, cz - 0.55 + i * 0.14 + (j % 2) * 0.07],
        [-w / 2 - 0.52, 0.08 + j * 0.12, cz - 0.55 + i * 0.14 + (j % 2) * 0.07],
        0.065,
        0.065,
        tint(0x9a7048, 0.85 + 0.08 * ((i + j) % 3)),
        Skin.Wood,
        6
      )
  m.finish(k => {
    // Bow and quiver lean by the door.
    k.tube([-0.78, 0.1, front + 0.14], [-0.86, 0.5, front + 0.2], 0.012, 0.014, 0x6a4326, Skin.Wood, 5)
    k.tube([-0.86, 0.5, front + 0.2], [-0.78, 0.9, front + 0.1], 0.014, 0.01, 0x6a4326, Skin.Wood, 5)
    k.beam([-0.78, 0.1, front + 0.14], [-0.78, 0.9, front + 0.1], 0.004, 0xe9dfc8)
    k.tube([-0.98, 0.04, front + 0.16], [-1.0, 0.42, front + 0.08], 0.045, 0.055, 0x6a4326, Skin.Fabric, 8)
    for (let i = 0; i < 4; i++)
      k.beam(
        [-1.0 + i * 0.016 - 0.02, 0.4, front + 0.08],
        [-1.01 + i * 0.022 - 0.02, 0.54, front + 0.05],
        0.012,
        0xe6dabd
      )
    if (ornate) bucket(k, 0.85, 0, front + 0.25, 0.8)
  })
}

// --------------------------------------------------------------- tannery

/** A hide laced into a frame of poles. */
function stretched(m: Kit, x: number, z: number, yaw: number, tone: number, seed: number) {
  const r = new Random(seed)
  m.at(x, 0, z, yaw, () => {
    for (const s of [-1, 1]) m.beam([s * 0.4, -0.05, 0], [s * 0.38, 1.35, 0], 0.045, 0x7a5a3a)
    for (const y of [0.25, 1.25]) m.beam([-0.45, y, 0], [0.45, y, 0], 0.04, 0x7a5a3a)
    const pts: Vec[] = []
    for (let i = 0; i < 12; i++) {
      const a = (i * tau) / 12
      pts.push([Math.cos(a) * 0.3 * r.n(0.85, 1.1), 0.75 + Math.sin(a) * 0.42 * r.n(0.85, 1.05), 0.01])
    }
    m.face(pts, tone, Skin.Fabric)
    for (const p of pts.filter((_, i) => i % 2 === 0)) {
      const sx = p[0] > 0 ? 0.38 : -0.38
      rope(
        m,
        p,
        [Math.abs(p[0]) > 0.15 ? sx : p[0], p[1] > 0.75 ? Math.min(1.25, p[1] + 0.1) : Math.max(0.25, p[1] - 0.1), 0],
        0.005,
        0,
        0xb79a68
      )
    }
  })
}

function tannery(m: HouseKit, ornate: boolean) {
  floor(m, 0, 0.2, 1.85, 1.65, 0x7a6448, 91, 0x6f5a40)
  // The shed: boarded below, an open drying loft with hides over rails.
  const w = 2.3,
    d = 1.0,
    cz = -1.0,
    h = 1.05,
    top = 1.95
  m.box(0, 0.04, cz, w + 0.1, 0.5, d + 0.1, 0x92867a, Skin.Stone, 0.5)
  m.box(0, (h + 0.25) / 2, cz, w, h - 0.25, d, 0x7a5a3a, Skin.Board, 0.8)
  door(m, 0.55, 0.016, cz + d / 2 + 0.03, 0.55, 0.85, 0x5a4026)
  m.box(0, h, cz, w + 0.16, 0.1, d + 0.16, Dark, Skin.Wood)
  for (const x of [-w / 2, -w / 6, w / 6, w / 2])
    for (const z of [cz - d / 2, cz + d / 2]) m.box(x, (h + top) / 2, z, 0.1, top - h, 0.1, Wood, Skin.Wood)
  for (const z of [cz - d / 2, cz + d / 2]) m.box(0, top - 0.04, z, w + 0.1, 0.1, 0.1, Dark, Skin.Wood)
  for (const z of [cz - d / 2, cz + d / 2]) m.box(0, h + 0.38, z, w, 0.04, 0.05, Oak)
  roof(m, 0, top, cz, w + 0.3, d + 0.42, 0.75, 0x7a5040, Skin.Tile, 0x8a6a48)
  const r = new Random(5)
  for (let i = 0; i < 5; i++) {
    const x = -0.9 + i * 0.45,
      c = r.pick([hide, 0x9a6a42, 0xc29a6a, 0x8a5a36])
    m.box(x, h + 0.45, cz + d / 2 + 0.02, 0.36, 0.55 + r.n(-0.08, 0.08), 0.015, c, Skin.Fabric)
    m.box(x + 0.05, h + 0.5, cz - d / 2 - 0.02, 0.34, 0.5, 0.015, r.pick([hide, 0x9a6a42]), Skin.Fabric)
  }
  // Tan pits with their brown liquor, boards between.
  for (let i = 0; i < 2; i++)
    for (let j = 0; j < 2; j++)
      pool(m, -1.0 + i * 0.6, 0.2 + j * 0.6, 0.46, 0.46, tint(0x4a2e18, 0.9 + 0.12 * ((i + j) % 2)))
  m.box(-0.7, 0.13, 0.5, 0.06, 0.02, 1.15, tint(Oak, 0.85), Skin.Board)
  m.box(-1.0, 0.1, 0.8, 0.3, 0.04, 0.2, hide)
  // Frames of drying hides, the scraping beam and the heap of oak bark.
  stretched(m, 0.75, 0.55, -0.2, hide, 1)
  stretched(m, 1.25, -0.05, -0.9, 0x9a6a42, 2)
  m.at(0.2, 0, 1.2, 0.3, () => {
    m.beam([-0.45, 0.08, 0], [0.4, 0.7, 0], 0.13, tint(Oak, 1.05))
    for (const s of [-1, 1]) m.beam([0.25, 0, s * 0.18], [0.3, 0.62, 0], 0.05, Wood)
    m.beam([-0.05, 0.36, 0.0], [0.38, 0.72, 0.0], 0.24, hide, 0.02, Skin.Fabric)
  })
  m.blob(1.3, 0, 1.05, 0.38, 0.28, 0.32, 0x8a4a2a, 0.8, 0.4)
  m.finish(k => {
    rubble(k, 1.3, 0.02, 1.05, 0.5, 0.42, 16, 0x9a5a32, 4)
    implement(k, 'fork', [-1.55, 0.02, 0.9], [-1.6, 0.9, 0.6])
    bucket(k, -0.3, 0, 1.05, 0.85)
    if (ornate)
      for (let i = 0; i < 3; i++)
        k.blob(-1.45, 0.05 + i * 0.05, 0.1, 0.18 - i * 0.02, 0.025, 0.24, tint(hide, 1 - i * 0.08))
  })
}

// ---------------------------------------------------------------- weaver

/** A length of cloth hung over a rail to dry, waving a little. */
function length(m: Kit, x: number, y: number, z: number, w: number, h: number, tone: number, seed: number) {
  const n = 6
  for (let i = 0; i < n; i++) {
    const a = y - (i * h) / n,
      b = y - ((i + 1) * h) / n
    const wa = 0.03 * Math.sin(i * 1.3 + seed),
      wb = 0.03 * Math.sin((i + 1) * 1.3 + seed)
    m.quad(
      [x - w / 2, a, z + wa],
      [x + w / 2, a, z + wa],
      [x + w / 2, b, z + wb],
      [x - w / 2, b, z + wb],
      tint(tone, 0.92 + 0.08 * (i % 2)),
      Skin.Fabric
    )
  }
  m.quad(
    [x - w / 2, y, z - 0.03],
    [x + w / 2, y, z - 0.03],
    [x + w / 2, y - 0.25, z - 0.04],
    [x - w / 2, y - 0.25, z - 0.04],
    tint(tone, 0.8),
    Skin.Fabric
  )
}
/** Skeins of yarn hanging from a pole. */
function skeins(m: Kit, x: number, y: number, z: number, tones: number[]) {
  m.beam([x - 0.45, y, z], [x + 0.45, y, z], 0.035, Oak)
  tones.forEach((c, i) => {
    const sx = x - 0.36 + i * (0.72 / Math.max(1, tones.length - 1))
    m.blob(sx, y - 0.2, z, 0.04, 0.2, 0.035, c, 0.8, 0.15, Skin.Fabric)
  })
}

function weaver(m: HouseKit, ornate: boolean) {
  floor(m, 0, 0.3, 1.8, 1.55, 0xb8a888, 101, 0x8d7a55)
  const w = 2.3,
    d = 1.5,
    cz = -0.45,
    h = 1.6
  m.at(0, 0, cz, 0, () => {
    frame(m, w, d, h, 0xfbf1de, 0x3f6a9a, { door: 0.45, panes: 0 })
    roof(m, 0, h, 0, w + 0.16, d + 0.14, 1.25, 0xb5552e, Skin.Tile, 0xfbf1de)
    chimney(m, -0.7, h + 0.2, -0.3, 1.35)
  })
  // The loom under a lean-to on the front, a red web on the beam.
  const lz = cz + d / 2
  for (const x of [-1.15, -0.15]) post(m, x, lz + 0.72, 1.15)
  lean(
    m,
    [-1.25, 1.15, lz + 0.82],
    [-0.05, 1.15, lz + 0.82],
    [-0.05, 1.45, lz + 0.03],
    [-1.25, 1.45, lz + 0.03],
    0xb5552e
  )
  m.at(-0.65, 0, lz + 0.4, 0, () => {
    for (const x of [-0.38, 0.38]) for (const z of [-0.22, 0.22]) m.box(x, 0.5, z, 0.06, 1.0, 0.06, Oak, Skin.Wood)
    for (const z of [-0.22, 0.22]) m.box(0, 0.98, z, 0.84, 0.06, 0.06, Oak, Skin.Wood)
    m.tube([-0.36, 0.55, 0.2], [0.36, 0.55, 0.2], 0.05, 0.05, tint(Oak, 1.1), Skin.Wood, 8)
    m.tube([-0.36, 0.55, -0.2], [0.36, 0.55, -0.2], 0.06, 0.06, 0xa8322c, Skin.Fabric, 8)
    m.quad([-0.32, 0.55, 0.2], [0.32, 0.55, 0.2], [0.32, 0.6, 0.0], [-0.32, 0.6, 0.0], 0xe8dcc0, Skin.Fabric)
    m.quad([-0.32, 0.6, 0.0], [0.32, 0.6, 0.0], [0.32, 0.58, -0.2], [-0.32, 0.58, -0.2], 0xa8322c, Skin.Fabric)
    m.box(0, 0.8, 0, 0.7, 0.05, 0.04, tint(Oak, 1.1), Skin.Wood)
    m.box(0, 0.32, 0.32, 0.6, 0.04, 0.16, Oak, Skin.Board)
  })
  // Lengths of dyed cloth drying on a rail, dye vats beside them.
  m.at(0.85, 0, 1.0, -0.25, () => {
    for (const x of [-0.65, 0.65]) m.beam([x, -0.05, 0], [x, 1.75, 0], 0.06, Wood)
    m.beam([-0.72, 1.7, 0], [0.72, 1.7, 0], 0.045, Oak)
    length(m, -0.4, 1.68, 0.03, 0.34, 1.25, 0xa8322c, 1)
    length(m, 0.0, 1.68, 0.03, 0.34, 1.35, 0x2f5a9a, 2)
    length(m, 0.4, 1.68, 0.03, 0.34, 1.15, 0xd9a836, 3)
  })
  tub(m, 1.45, 0.15, 0.22, 0.36, 0x2a4a8a)
  tub(m, 1.5, -0.4, 0.2, 0.34, 0x8a2a2a)
  m.at(1.25, 0, -1.2, 0.4, () => {
    for (const x of [-0.45, 0.45]) m.beam([x, -0.05, 0], [x, 1.05, 0], 0.04, Wood)
    skeins(m, 0, 1.0, 0, [0xe8dcc0, 0xa8322c, 0x2f5a9a, 0xd9a836, 0x5a7a3a, 0xe8dcc0])
  })
  m.finish(k => {
    basket(k, 0.2, 0, 1.45, 0.9)
    for (let i = 0; i < 3; i++)
      k.blob(0.15 + i * 0.07, 0.2, 1.45, 0.05, 0.04, 0.05, [0xe8dcc0, 0xa8322c, 0x2f5a9a][i], 0.8, 0.2, Skin.Fabric)
    bucket(k, 1.75, 0, 0.6, 0.8)
    if (ornate) k.box(-1.45, 0.25, 0.55, 0.36, 0.5, 0.36, tint(Oak, 0.9), Skin.Board)
  })
}

// ------------------------------------------------------------------ barn

/** A cat sitting upright, tail curled round its paws. */
function cat(m: Kit, x: number, y: number, z: number, yaw: number, tone: number) {
  m.at(x, y, z, yaw, () => {
    m.blob(0, 0.07, 0, 0.055, 0.075, 0.07, tone, 0.85, 0.1)
    m.blob(0, 0.16, 0.035, 0.045, 0.04, 0.042, tone, 0.85, 0.05)
    for (const s of [-1, 1])
      m.tri([s * 0.035, 0.18, 0.03], [s * 0.012, 0.19, 0.035], [s * 0.03, 0.225, 0.03], tint(tone, 0.8))
    for (const s of [-1, 1]) m.blob(s * 0.016, 0.165, 0.074, 0.008, 0.008, 0.005, 0xd8c040)
    m.tube([0.04, 0.02, -0.04], [0.07, 0.015, 0.05], 0.014, 0.01, tone, Skin.Plain, 5)
  })
}
/** Sacks, casks and crates by fill: a few, a heap, a wall of them. */
function goods(m: HouseKit, x: number, z: number, fill: number, seed: number) {
  const r = new Random(seed)
  const n = [2, 6, 11][fill]
  for (let i = 0; i < n; i++) {
    const row = Math.floor(i / 4),
      col = i % 4
    sack(
      m,
      x + (col - 1.5) * 0.3 + r.n(-0.03, 0.03) + row * 0.12,
      row * 0.24,
      z + r.n(-0.04, 0.04) - row * 0.05,
      0.86,
      {
        tone: r.pick([0xc9b083, 0xd2bf8a, 0xbfa27a]),
        lean: r.n(-0.08, 0.08),
      }
    )
  }
  const casks = [1, 2, 4][fill]
  for (let i = 0; i < casks; i++)
    barrel(m, x + 1.0 + (i % 2) * 0.36, Math.floor(i / 2) * 0.0, z - 0.2 + Math.floor(i / 2) * 0.36, 0.9)
  if (fill === 2) {
    crate(m, x - 0.9, 0, z + 0.05, 0.85)
    crate(m, x - 0.88, 0.3, z + 0.05, 0.7)
  }
}

function barn(m: HouseKit, ornate: boolean) {
  const fill = almanac.fill[0]
  floor(m, 0, 0.3, 1.85, 1.6, 0x9a8a6a, 111, 0x8a7a55)
  const w = 2.25,
    d = 1.85,
    h = 1.2,
    e = 2.6,
    wall = 0xf0dcb4
  frame(m, w, d, h, wall, 0x5e4a30, { door: 0.2, panes: 0, skip: [1, 3] })
  // Two upper storeys behind slatted vents, the frame crossed in every bay.
  m.box(0, (h + e) / 2 + 0.03, 0, w + 0.14, e - h - 0.06, d + 0.12, wall, Skin.Plaster, 0.85)
  m.box(0, h + 0.02, 0, w + 0.22, 0.12, d + 0.2, Dark, Skin.Wood)
  m.box(0, 1.92, 0, w + 0.2, 0.1, d + 0.18, Dark, Skin.Wood)
  for (let j = 0; j < 4; j++) {
    const width = (j % 2 ? d : w) + 0.14,
      front = ((j % 2 ? w : d) + 0.14) / 2
    m.at(0, 0, 0, (j * Math.PI) / 2, () => {
      const bays = j % 2 ? 2 : 3
      for (let i = 0; i <= bays; i++) {
        const x = -width / 2 + (i * width) / bays
        m.box(
          x + (i === 0 ? 0.04 : i === bays ? -0.04 : 0),
          (h + e) / 2,
          front + 0.02,
          0.1,
          e - h,
          0.08,
          Wood,
          Skin.Wood
        )
        if (i < bays)
          for (const [y0, y1] of [
            [h + 0.08, 1.88],
            [1.97, e - 0.06],
          ]) {
            const x1 = x + width / bays
            if ((i + j) % 2) m.beam([x + 0.06, y0, front + 0.025], [x1 - 0.06, y1, front + 0.025], 0.06, Wood)
            else m.beam([x1 - 0.06, y0, front + 0.025], [x + 0.06, y1, front + 0.025], 0.06, Wood)
          }
      }
      if (j !== 0)
        for (const y of [1.5, 2.25]) {
          m.box(0, y, front + 0.03, 0.34, 0.2, 0.02, 0x2a221c)
          for (let k = 0; k < 4; k++) m.box(-0.12 + k * 0.08, y, front + 0.045, 0.025, 0.22, 0.02, Oak)
        }
    })
  }
  // Gable to the street: the roof turns, the hatch sits under the hoist.
  m.at(0, e, 0, Math.PI / 2, () => roof(m, 0, 0, 0, d + 0.36, w + 0.3, 1.65, 0xa3452a, Skin.Tile, wall))
  const fz = d / 2 + 0.09
  m.box(0, e + 0.38, fz + 0.02, 0.56, 0.66, 0.04, 0x4a3524, Skin.Board)
  m.box(0, e + 0.38, fz + 0.04, 0.62, 0.05, 0.03, Dark)
  m.box(0, 2.05, fz + 0.02, 0.5, 0.55, 0.04, 0x4a3524, Skin.Board)
  m.beam([0, e + 1.12, 0], [0, e + 1.12, fz + 0.62], 0.12, Oak)
  m.beam([0, e + 0.85, fz + 0.04], [0, e + 1.08, fz + 0.4], 0.06, Oak)
  m.cylinder(0, e + 1.0, fz + 0.55, 0.06, 0.06, 0.05, 0x4b4846, 8)
  const hang = fill > 0 ? 1.55 : 2.2
  rope(m, [0, e + 1.03, fz + 0.55], [0, hang + 0.3, fz + 0.55], 0.012)
  rope(m, [0, e + 1.03, fz + 0.5], [0.3, 0.9, fz + 0.62], 0.012)
  if (fill > 0) sack(m, 0, hang, fz + 0.55, 0.85, { lean: 0 })
  else m.box(0, hang + 0.28, fz + 0.55, 0.05, 0.08, 0.02, 0x3e3c3e)
  // Stone steps to the door, the cat keeping watch on the middle one.
  for (let i = 0; i < 3; i++)
    hewn(m, 0.2, 0.14 - i * 0.12, fz + 0.05 + i * 0.2, 0.9 + i * 0.08, 0.14, 0.24, 0, 0xb3a68e, i + 2)
  cat(m, 0.45, 0.16, fz + 0.24, 0.4, 0x5a4a3e)
  goods(m, -0.55, fz + 0.75, fill, 7)
  m.finish(k => {
    implement(k, 'broom', [w / 2 + 0.05, 0.02, fz - 0.1], [w / 2 + 0.1, 0.9, fz - 0.35])
    if (ornate && fill > 0)
      for (let i = 0; i < 5; i++) k.blob(-0.4 + i * 0.2, 0.02, fz + 0.4 + (i % 2) * 0.12, 0.03, 0.01, 0.03, 0xd8c890)
  })
}

/** What the barns cannot hold: a heap under a tarred sheet. */
export function stockpile(m: HouseKit, x: number, z: number, size: number, yaw = 0.3, scale = 1) {
  const r = new Random(3)
  m.at(
    x,
    0,
    z,
    yaw,
    () => {
      const w = 0.62 + size * 0.16
      // Barrels at the back, crates at the end, sacks piled in front.
      const across = 3 + size
      for (let i = 0; i < across; i++) barrel(m, -w + 0.2 + ((2 * w - 0.4) * i) / (across - 1), 0, -0.22, 0.85)
      if (size > 0)
        for (let i = 0; i < across - 1; i++)
          barrel(m, -w + 0.38 + ((2 * w - 0.76) * i) / (across - 2 || 1), 0, 0.1, 0.8)
      crate(m, w + 0.12, 0, -0.15, 0.9)
      if (size > 1) crate(m, w + 0.1, 0.32, -0.12, 0.8)
      for (let i = 0; i < 3 + size * 2; i++)
        sack(m, -w + 0.25 + (i % (3 + size)) * 0.3, Math.floor(i / (3 + size)) * 0.2, 0.42 + (i % 2) * 0.05, 0.8, {
          tone: r.pick([0xd8c69a, 0xcdb88a, 0xe0d0a8]),
        })
      // The canvas lies over the back and is turned up off the front, its
      // roll resting on top, so the goods show from the yard.
      // Sacks lie on the back barrels so the cover keeps a full hump.
      const step = (2 * w - 0.4) / (across - 1)
      for (let i = 0; i < across; i++) sack(m, -w + 0.2 + step * i, 0.36, -0.3, 0.6, { tone: 0xcdb88a, yaw: i * 1.3 })
      const tone = 0xb3a27a,
        top = 0.6,
        back = -0.5
      const profile: [number, number][] = [
        [back - 0.14, 0.03],
        [back - 0.1, top * 0.55],
        [back - 0.03, top - 0.05],
        [-0.32, top],
        [-0.2, top - 0.05],
        [-0.13, top - 0.13],
      ]
      // The cloth sags between the barrels and creases where it was folded.
      const cloth = (u: number, k: number): Vec => {
        const [pz, py] = profile[k]
        const lift = Math.min(1, py / top)
        const gap = 0.5 - 0.5 * Math.cos(((u + w - 0.2) / step) * Math.PI * 2)
        return [
          u,
          py - gap * 0.08 * lift + 0.012 * Math.sin(u * 23 + k * 3),
          pz + 0.03 * Math.sin(u * 9 + k * 1.7) + gap * 0.02 * lift,
        ]
      }
      const n = 4 * across
      const edge = (t: number) => -w - 0.1 + (2 * w + 0.2) * t
      for (let j = 0; j < profile.length - 1; j++)
        for (let i = 0; i < n; i++)
          m.quad(
            cloth(edge(i / n), j),
            cloth(edge((i + 1) / n), j),
            cloth(edge((i + 1) / n), j + 1),
            cloth(edge(i / n), j + 1),
            tint(tone, r.n(0.9, 1.06) * (j === 0 ? 0.82 : j === 4 ? 0.9 : 1)),
            Skin.Fabric
          )
      // The fold lying back on itself and the roll at its edge.
      for (let i = 0; i < n; i++) {
        const a = cloth(edge(i / n), 4),
          b = cloth(edge((i + 1) / n), 4)
        m.quad(
          [a[0], a[1] + 0.03, a[2] + 0.07],
          [b[0], b[1] + 0.03, b[2] + 0.07],
          [b[0], b[1] + 0.1, b[2] - 0.11],
          [a[0], a[1] + 0.1, a[2] - 0.11],
          tint(tone, r.n(1.04, 1.14)),
          Skin.Fabric
        )
      }
      for (let i = 0; i < across; i++) {
        const u0 = -w - 0.1 + ((2 * w + 0.2) * i) / across,
          u1 = -w - 0.1 + ((2 * w + 0.2) * (i + 1)) / across
        const a = cloth(u0, 4),
          b = cloth(u1, 4)
        m.beam(
          [u0, a[1] + 0.02, a[2] + 0.06],
          [u1, b[1] + 0.02, b[2] + 0.06],
          0.07,
          tint(tone, 0.94),
          0.07,
          Skin.Fabric
        )
      }
      for (const s of [-1, 1]) {
        rope(m, [s * (w + 0.1), 0.3, back - 0.08], [s * (w + 0.35), 0, back - 0.3], 0.01)
        rope(m, [s * (w * 0.5), 0.05, back - 0.12], [s * (w * 0.5), 0, back - 0.4], 0.01)
      }
    },
    scale
  )
}

export const cellars: Kind[] = [
  'hunter',
  'barn',
  'sawmill',
  'hops',
  'brewery',
  'tavern',
  'vineyard',
  'press',
  'sheepfold',
  'tannery',
  'weaver',
]
const builders: Partial<Record<Kind, (m: HouseKit, ornate: boolean, side: number) => void>> = {
  hunter,
  barn,
  sawmill,
  hops,
  brewery,
  tavern,
  vineyard,
  press,
  sheepfold,
  tannery,
  weaver,
}
export function cellar(m: HouseKit, kind: Kind, side: number, ornate: boolean) {
  builders[kind]?.(m, ornate, side)
}
/** Where the flock of a sheepfold grazes, in house space. */
export const fold = { at: [0, 0.65] as [number, number], reach: 1.0 }
