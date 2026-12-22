import { HouseKit, arch, chimney, door } from './details'
import type { Kit, Vec } from './kit'
import { Skin } from './materials'
import { Dark, Ink, Oak, tint } from './palette'
import { Random, tau } from './random'
import { masonry, pane, sconce, shield, steep } from './seat'

/** The open seat of a young lordship: a wattle fence for the tower house, and
 * for the grown seat a great hall, a paved court and a low wall on two sides.
 * The town wall keeps the enemy out now, so neither has a ring of its own. */

const pale = 0xd2c7af,
  trim = 0xe5d6b7,
  base = 0x9f9787,
  hazel = 0x8a7352

/** Point on the rim at angle a, 0 at the front (+z), turning towards +x. */
const rim = (a: number, r: number): [number, number] => [Math.sin(a) * r, Math.cos(a) * r]

/** Low wattle fence of hazel rods woven through stakes, along an arc of the
 * rim. It keeps hens in and leaves gaps where people go through. */
export function wattle(m: Kit, r: number, from: number, to: number, seed: number, rich: boolean) {
  const g = new Random(seed)
  const n = Math.max(2, Math.round(((to - from) * r) / 0.32))
  const stakes: Vec[] = []
  for (let i = 0; i <= n; i++) {
    const [x, z] = rim(from + ((to - from) * i) / n, r + g.n(-0.02, 0.02))
    const top = g.n(0.5, 0.64)
    stakes.push([x, top, z])
    const lean: Vec = [x + g.n(-0.025, 0.025), top, z + g.n(-0.025, 0.025)]
    m.tube([x, -0.12, z], lean, 0.026, 0.02, tint(hazel, g.n(0.75, 1.0)), Skin.Wood, rich ? 5 : 4, false)
    m.tube(lean, [lean[0], top + 0.03, lean[2]], 0.02, 0.006, tint(hazel, 1.1), Skin.Wood, 4, false)
  }
  const rows = rich ? 6 : 3
  for (let j = 0; j < rows; j++) {
    const y = 0.1 + (j * 0.38) / (rows - 1)
    for (let i = 0; i < n; i++) {
      // The rod passes in front of one stake and behind the next.
      const s = (i + j) % 2 ? 1 : -1
      const [a, b] = [stakes[i], stakes[i + 1]]
      const out = (p: Vec, k: number): Vec => {
        const l = Math.hypot(p[0], p[2]) || 1
        return [p[0] + (p[0] / l) * 0.03 * k, y + g.n(-0.012, 0.012), p[2] + (p[2] / l) * 0.03 * k]
      }
      if (y > Math.min(a[1], b[1]) - 0.04) continue
      m.tube(out(a, s), out(b, -s), 0.014, 0.014, tint(hazel, g.n(0.85, 1.12)), Skin.Wood, rich ? 4 : 3, false)
    }
  }
}

/** Corner stones of a block, long and short in turn. */
function corners(m: Kit, w: number, d: number, y: number, h: number, seed: number) {
  const r = new Random(seed),
    pitch = 0.26,
    n = Math.floor(h / pitch)
  for (const sx of [-1, 1])
    for (const sz of [-1, 1])
      for (let i = 0; i < n; i++) {
        const a = i % 2 ? 0.2 : 0.34,
          b = i % 2 ? 0.34 : 0.2
        m.box(
          sx * (w / 2 - a / 2 + 0.022),
          y + (i + 0.5) * pitch,
          sz * (d / 2 - b / 2 + 0.022),
          a,
          pitch * 0.92,
          b,
          tint(trim, r.n(0.87, 1.02)),
          Skin.Plaster,
          0.92
        )
      }
}

/** Two round-headed lights under one relieving arch, split by a little column. */
function arcade(m: HouseKit, x: number, y: number, z: number) {
  for (const s of [-1, 1]) pane(m, x + s * 0.115, y, z, 0.16, 0.42, 0, true, 0.6)
  m.box(x, y - 0.03, z + 0.03, 0.04, 0.34, 0.04, trim, Skin.Plaster)
  m.box(x, y + 0.16, z + 0.03, 0.08, 0.04, 0.06, trim, Skin.Plaster)
  m.box(x, y + 0.26 - 0.48, z + 0.02, 0.6, 0.05, 0.1, trim, Skin.Plaster)
  arch(m, x, y + 0.2, z + 0.01, 0.3, 0.06, 0.06, 9, trim)
}

/** The great hall: a low undercroft, the hall above lit by paired arched
 * windows, a stone stair up the front to its door. Its length runs along
 * local x, the front looks along +z. */
export function palas(m: HouseKit, x: number, z: number, side: number, ornate: boolean) {
  m.at(x, 0, z, 0, () => {
    const w = 2.3,
      d = 1.72,
      low = 1.05,
      high = 2.45,
      col = tint(side ? 0x934135 : 0x425e7b, 1.16),
      f = d / 2
    masonry(m, 0, -0.5, 0, w + 0.08, 0.62, d + 0.08, base, 0.5, 0.08)
    masonry(m, 0, 0.12, 0, w, high - 0.12, d, pale, 0.8)
    m.box(0, low, 0, w + 0.1, 0.07, d + 0.1, trim, Skin.Plaster)
    m.box(0, high - 0.02, 0, w + 0.12, 0.08, d + 0.12, trim, Skin.Plaster)
    corners(m, w, d, 0.14, high - 0.2, 53)
    // Undercroft: a cellar door and narrow lights.
    door(m, 0.84, 0.02, f, 0.42, 0.78, Dark)
    // The hall door at the head of the stair, and the arcades along the front.
    door(m, -0.78, low + 0.04, f, 0.42, 0.86, tint(Oak, 0.9))
    arch(m, -0.78, low + 0.86, f + 0.02, 0.23, 0.07, 0.09, 9, trim)
    for (const ax of [0.0, 0.72]) arcade(m, ax, low + 0.72, f)
    for (const s of [-1, 1])
      m.at(0, 0, 0, s > 0 ? tau / 4 : -tau / 4, () => {
        arcade(m, 0.1, low + 0.72, w / 2)
        m.box(0, 0.6, w / 2 + 0.01, 0.07, 0.26, 0.02, Ink)
      })
    m.at(0, 0, 0, Math.PI, () => {
      for (const ax of [-0.6, 0.3]) pane(m, ax, low + 0.72, f, 0.2, 0.42, 0, true, 0.62)
    })
    sconce(m, -0.42, low + 0.6, f)
    shield(m, 0.36, low + 0.28, f + 0.01, 0.62, side)
    // The stair climbs from the right to a landing before the door.
    const steps = 7,
      run = 1.2,
      sz = f + 0.25
    for (let i = 0; i < steps; i++) {
      const top = ((i + 1) * low) / (steps + 1)
      masonry(
        m,
        0.6 - ((i + 0.5) * run) / steps,
        -0.1,
        sz,
        run / steps + 0.01,
        top + 0.1,
        0.46,
        tint(pale, 0.97),
        0.75,
        0,
        1.1
      )
    }
    masonry(m, -0.95, -0.1, sz, 0.75, low + 0.1, 0.46, tint(pale, 0.97), 0.75, 0, 1.1)
    m.box(-0.95, low + 0.005, sz, 0.77, 0.03, 0.48, trim, Skin.Plaster)
    // Parapet of the stair, sloping down with it.
    m.beam([-1.32, low + 0.32, sz + 0.21], [0.62, 0.32, sz + 0.21], 0.1, tint(trim, 0.96), 0.08, Skin.Plaster)
    m.box(-1.32, (low + 0.32) / 2, sz + 0.21, 0.1, low + 0.32, 0.1, tint(pale, 0.95), Skin.Stone)
    // Roof with the ridge along the hall, a chimney and the lord's flag.
    m.at(0, high + 0.02, 0, Math.PI / 2, () => steep(m, d + 0.12, w + 0.12, 1.6, col, ornate))
    m.at(0.6, high + 0.6, -0.35, 0, () => chimney(m, 0, 0, 0, 1.15 / 0.8), 0.8)
    m.flag(-w / 2 - 0.05, high + 1.05, 0, 0.55, side)
  })
}

/** Low court wall along an arc of the rim: coursed stone, a coping, moss. */
export function courtWall(m: Kit, r: number, from: number, to: number, seed: number, ornate: boolean) {
  const g = new Random(seed)
  const n = Math.max(1, Math.round(((to - from) * r) / 0.55))
  for (let i = 0; i < n; i++) {
    const a = from + ((to - from) * (i + 0.5)) / n
    const len = 2 * r * Math.sin((to - from) / n / 2) + 0.04
    const [x, z] = rim(a, r)
    m.at(x, 0, z, a + Math.PI / 2, () => {
      masonry(m, 0, -0.6, 0, len, 0.75, 0.38, base, 0.45, 0.04, 1.2)
      masonry(m, 0, 0.15, 0, len, 0.55, 0.3, tint(0xb9ad95, g.n(0.95, 1.0)), 0.75, 0, 1.2)
      m.box(0, 0.73, 0, len + 0.02, 0.07, 0.36, 0xaea288, Skin.Stone, 0.85)
      // Moss and grass where the wall meets the court.
      if (ornate && g.chance(0.6))
        for (const e of [-1, 1])
          m.blob(g.n(-0.2, 0.2), 0.16, e * 0.17, g.n(0.1, 0.18), 0.05, 0.05, tint(0x617334, g.n(0.85, 1.1)), 0.8, 0.3)
    })
  }
}

/** Flat stones over the court, kept off the buildings standing on it. */
export function paving(m: Kit, r: number, y: number, keep: [number, number, number, number][], ornate: boolean) {
  if (!ornate) return
  // Irregular flags laid close, a few worn away to the earth.
  const g = new Random(29)
  const pitch = 0.4
  for (let i = -10; i <= 10; i++)
    for (let j = -10; j <= 10; j++) {
      const x = i * pitch + (j % 2 ? pitch / 2 : 0) + g.n(-0.05, 0.05),
        z = j * pitch * 0.87 + g.n(-0.05, 0.05)
      const s = g.n(0.19, 0.23)
      if (Math.hypot(x, z) > r - 0.3 - g.n(0, 0.5) || g.chance(0.06)) continue
      if (keep.some(([x0, z0, x1, z1]) => x > x0 - 0.1 && x < x1 + 0.1 && z > z0 - 0.1 && z < z1 + 0.1)) continue
      flag(m, g, x, y, z, s, tint(0xa89d87, g.n(0.82, 1.06)))
    }
}

/** One flat, irregular flagstone lying just proud of the ground. */
export function flag(m: Kit, g: Random, x: number, y: number, z: number, s: number, tone: number) {
  const turn = g.n(0, tau),
    u = g.n(0, 0.7),
    v = g.n(0, 0.7)
  const pts: Vec[] = []
  for (let k = 0; k < 6; k++) {
    const a = turn + (k * tau) / 6,
      d = s * g.n(0.82, 1.04)
    pts.push([x + Math.sin(a) * d, y + 0.012, z + Math.cos(a) * d])
  }
  m.face(
    pts,
    tone,
    Skin.Stone,
    pts.map(p => [u + (p[0] - x + s) / 1.7, v + (p[2] - z + s) / 1.55]),
    pts.map((_, k) => 0.9 + 0.1 * (k % 2))
  )
}

/** A level round floor of radius r at height y, its texture laid flat in x
 * and z. Cylinder caps fan their texture out from the middle like boards. */
export function floor(m: Kit, r: number, y: number, col: number, skin: Skin, n = 24, cell = 0.85) {
  const rim: [number, number][] = Array.from({ length: n }, (_, i) => [
    Math.sin((i * tau) / n) * r,
    Math.cos((i * tau) / n) * r,
  ])
  const k = Math.ceil(r / cell)
  for (let i = -k; i < k; i++)
    for (let j = -k; j < k; j++) {
      const x0 = i * cell,
        z0 = j * cell
      // Clip the square to the rim, one edge of the polygon at a time.
      let poly: [number, number][] = [
        [x0, z0],
        [x0, z0 + cell],
        [x0 + cell, z0 + cell],
        [x0 + cell, z0],
      ]
      for (let e = 0; e < n && poly.length > 2; e++) {
        const [ax, az] = rim[e],
          [bx, bz] = rim[(e + 1) % n]
        const side = (p: [number, number]) => (bx - ax) * (p[1] - az) - (bz - az) * (p[0] - ax)
        const next: [number, number][] = []
        for (let q = 0; q < poly.length; q++) {
          const p = poly[q],
            o = poly[(q + 1) % poly.length]
          const sp = side(p),
            so = side(o)
          if (sp <= 0) next.push(p)
          if (sp * so < 0) {
            const t = sp / (sp - so)
            next.push([p[0] + (o[0] - p[0]) * t, p[1] + (o[1] - p[1]) * t])
          }
        }
        poly = next
      }
      if (poly.length < 3) continue
      const du = (((i * 7 + j * 13) % 4) + 4) % 4,
        su = 1.7,
        sv = 1.55
      const ou = (du % 2) * 0.45,
        ov = Math.floor(du / 2) * 0.4
      m.face(
        poly.map(([x, z]): Vec => [x, y, z]),
        col,
        skin,
        poly.map(([x, z]) => [ou + (x - x0) / su, ov + (z - z0) / sv])
      )
    }
}
