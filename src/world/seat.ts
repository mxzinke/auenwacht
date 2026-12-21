import { Kit, type Vec } from './kit'
import { HouseKit, arch, barrel, chimney, crate, door, flowers, lantern, well, windowBox } from './details'
import { Wood, Dark, Oak, Stone, Cream, Gold, Metal, Clay, Ink, Leaf, Straw, tint, banner } from './palette'
import { Skin } from './materials'
import { Random, tau } from './random'
import { roofPlane, ridge as ridgeCap } from './shingles'
import { roof } from './houses'

const pale = 0xd2c7af,
  trim = 0xe5d6b7,
  base = 0x9f9787,
  lime = 0xf6e3bf,
  earth = 0xb99b6d
const slate = (side: number) => tint(side ? 0x934135 : 0x425e7b, 1.16)
const shutter = (side: number) => (side ? 0x8c3f33 : 0x3f6688)
/** Height of the trodden yard above the building's origin. */
const yard = 0.07

const lerp = (a: Vec, b: Vec, t: number): Vec => [
  a[0] + (b[0] - a[0]) * t,
  a[1] + (b[1] - a[1]) * t,
  a[2] + (b[2] - a[2]) * t,
]
const span = (a: Vec, b: Vec) => Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2])

/** A sloping or upright patch whose courses keep the same size on every
 * building part. Alternate tiles are mirrored so the atlas does not repeat. */
function clad(m: Kit, a: Vec, b: Vec, c: Vec, d: Vec, col: number, skin: Skin, cell: number, ao = 1) {
  const wide = Math.max(span(a, b), span(d, c)) / cell,
    high = Math.max(span(a, d), span(b, c)) / cell
  const nx = Math.max(1, Math.round(wide)),
    ny = Math.max(1, Math.round(high))
  const du = Math.min(1, wide),
    dv = Math.min(1, high)
  const at = (i: number, j: number) => lerp(lerp(a, b, i / nx), lerp(d, c, i / nx), j / ny)
  for (let j = 0; j < ny; j++) {
    const lo = ao + ((1 - ao) * j) / ny,
      hi = ao + ((1 - ao) * (j + 1)) / ny
    for (let i = 0; i < nx; i++) {
      const [l, r] = (i + j) % 2 ? [du, 0] : [0, du]
      m.face(
        [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)],
        tint(col, (i * 3 + j * 5) % 4 === 1 ? 0.965 : 1),
        skin,
        [
          [l, 1],
          [r, 1],
          [r, 1 - dv],
          [l, 1 - dv],
        ],
        [lo, lo, hi, hi]
      )
    }
  }
}
/** Square masonry standing on y. A positive batter widens the foot. */
function masonry(
  m: Kit,
  x: number,
  y: number,
  z: number,
  w: number,
  h: number,
  d: number,
  col = pale,
  ao = 0.72,
  batter = 0,
  cell = 1.5
) {
  const r = w / 2,
    t = d / 2,
    k = batter
  const foot: Vec[] = [
    [x - r - k, y, z + t + k],
    [x + r + k, y, z + t + k],
    [x + r + k, y, z - t - k],
    [x - r - k, y, z - t - k],
  ]
  const head: Vec[] = [
    [x - r, y + h, z + t],
    [x + r, y + h, z + t],
    [x + r, y + h, z - t],
    [x - r, y + h, z - t],
  ]
  for (let i = 0; i < 4; i++) {
    const j = (i + 1) % 4
    clad(m, foot[i], foot[j], head[j], head[i], col, Skin.Stone, cell, ao)
  }
  m.face(head, col, Skin.Stone)
}
/** Round masonry in courses of equal height. */
function drum(m: Kit, r0: number, r1: number, y: number, h: number, col: number, n: number, ao = 0.72) {
  const k = Math.max(1, Math.round(h / 1.15))
  for (let i = 0; i < k; i++) {
    const r = (j: number) => r0 + ((r1 - r0) * j) / k
    m.cylinder(0, y + (h * i) / k, 0, r(i), r(i + 1), h / k, col, n, Skin.Stone, i ? 0.97 : ao, i === k - 1)
  }
}
/** Long and short corner stones, plus a few proud blocks in each wall face. */
function quoins(m: Kit, w: number, d: number, y: number, h: number, seed: number, ornate: boolean) {
  const rng = new Random(seed),
    pitch = ornate ? 0.196 : 0.31,
    n = Math.floor(h / pitch)
  for (const sx of [-1, 1])
    for (const sz of [-1, 1])
      for (let i = 0; i < n; i++) {
        const long = i % 2 === 0,
          a = long ? 0.35 : 0.21,
          b = long ? 0.21 : 0.35
        const col = tint(trim, rng.n(0.87, 1.02))
        const top = pitch * 0.93
        m.box(
          sx * (w / 2 - a / 2 + 0.024),
          y + (i + 0.5) * pitch,
          sz * (d / 2 - b / 2 + 0.024),
          a,
          top,
          b,
          col,
          Skin.Plaster,
          0.92
        )
      }
  for (let j = 0; j < 4; j++) {
    const width = j % 2 ? d : w,
      front = (j % 2 ? w : d) / 2
    m.at(0, 0, 0, (j * tau) / 4, () => {
      for (let i = 0; i < (ornate ? 11 : 5); i++)
        m.box(
          rng.n(-0.33, 0.33) * width,
          y + rng.n(0.08, 0.94) * h,
          front,
          rng.n(0.15, 0.29),
          rng.n(0.09, 0.135),
          0.036,
          tint(rng.pick([pale, base, Stone, trim]), rng.n(0.9, 1.05)),
          Skin.Plaster,
          0.9
        )
    })
  }
}
function pane(m: HouseKit, x: number, y: number, z: number, w: number, h: number, col = 0, round = false, s = 0.72) {
  m.at(x, y, z, 0, () => windowBox(m, 0, 0, 0, w / s, h / s, col, round), s)
}
function lamp(m: HouseKit, x: number, y: number, z: number, s = 0.76) {
  m.at(x, y, z, 0, () => lantern(m, 0, 0, 0), s)
}
/** Lantern on a wrought bracket. The wall lies on local z. */
function sconce(m: HouseKit, x: number, y: number, z: number) {
  m.box(x, y + 0.185, z + 0.1, 0.03, 0.03, 0.23, Metal)
  m.beam([x, y + 0.02, z + 0.01], [x, y + 0.175, z + 0.15], 0.022, Metal)
  m.box(x, y + 0.15, z + 0.19, 0.016, 0.06, 0.016, Metal)
  lamp(m, x, y, z + 0.19)
}
function slit(m: Kit, x: number, y: number, z: number, h = 0.42) {
  m.box(x, y, z + 0.012, 0.185, h + 0.13, 0.05, trim, Skin.Plaster, 0.9)
  m.box(x, y, z + 0.033, 0.066, h, 0.02, Ink)
}
function cloth(m: Kit, x: number, y: number, z: number, w: number, h: number, side: number) {
  m.at(x, y, z, 0, () => {
    const c = banner(side)
    m.box(0, 0, 0, w * 1.36, 0.032, 0.034, Gold)
    for (const s of [-1, 1]) m.blob(s * w * 0.69, 0, 0, 0.032, 0.032, 0.032, Gold)
    m.quad([-w / 2, -h, 0], [w / 2, -h, 0], [w / 2, 0, 0], [-w / 2, 0, 0], c, Skin.Fabric)
    for (const s of [-1, 1]) {
      m.tri([0, -h, 0], [(s * w) / 2, -h, 0], [(s * w) / 2, -h - w * 0.42, 0], c, Skin.Fabric)
      m.box(s * (w / 2 - 0.03), -h / 2, 0.01, 0.02, h, 0.014, Gold)
      m.beam([0, -h * 0.55, 0.018], [s * w * 0.27, -h * 0.27, 0.018], 0.034, Gold, 0.02)
      m.beam([s * w * 0.13, -h * 0.41, 0.018], [s * w * 0.3, -h * 0.43, 0.018], 0.028, Gold, 0.02)
    }
    m.tri([0, -h * 0.82, 0.022], [w * 0.11, -h * 0.51, 0.022], [-w * 0.11, -h * 0.51, 0.022], Cream)
  })
}
function shield(m: Kit, x: number, y: number, z: number, s: number, side: number) {
  m.at(
    x,
    y,
    z,
    0,
    () => {
      const plate = (k: number, d: number, col: number) => {
        m.quad([-k, -0.1, d], [k, -0.1, d], [k, k, d], [-k, k, d], col)
        m.tri([-k, -0.1, d], [0, -k * 1.42, d], [k, -0.1, d], col)
      }
      plate(0.2, 0.02, Gold)
      plate(0.168, 0.034, banner(side))
      m.box(0, 0.01, 0.045, 0.045, 0.29, 0.015, Cream)
      m.box(0, 0.045, 0.046, 0.3, 0.045, 0.015, Cream)
    },
    s
  )
}

/** Close-set oak frame between two storeys, with joists and carved brackets
 * carrying the overhang. Faces are numbered front, right, back, left. */
function timbered(m: HouseKit, w: number, h: number, d: number, jet: number, side: number, ornate: boolean) {
  m.box(0, h / 2, 0, w, h, d, lime, Skin.Plaster, 0.86)
  for (let j = 0; j < 4; j++) {
    const width = j % 2 ? d : w,
      front = (j % 2 ? w : d) / 2,
      edge = width / 2 - 0.045,
      inner = Math.min(0.43, width * 0.2)
    m.at(0, 0, 0, (j * tau) / 4, () => {
      m.box(0, 0.052, front + 0.022, width + 0.12, 0.125, 0.115, Dark, Skin.Wood)
      m.box(0, h - 0.045, front + 0.022, width + 0.11, 0.11, 0.105, Dark, Skin.Wood)
      m.box(0, h * 0.385, front + 0.01, width, 0.066, 0.062, Wood, Skin.Wood)
      for (const s of [-1, 1]) {
        m.box(s * edge, h / 2, front + 0.016, 0.125, h, 0.095, Wood, Skin.Wood)
        m.box(s * inner, h / 2, front + 0.012, 0.082, h, 0.076, Wood, Skin.Wood)
        const p = (x: number, y: number): Vec => [s * x, y, front + 0.012]
        m.beam(p(edge - 0.05, h - 0.1), p(inner + 0.03, h * 0.41), 0.062, Wood, 0.07)
        m.beam(p(edge - 0.05, 0.11), p(inner + 0.03, h * 0.37), 0.055, Wood, 0.06)
        m.beam(p(inner + 0.03, 0.11), p(edge - 0.05, h * 0.37), 0.055, Wood, 0.055)
        m.beam(p(inner - 0.05, 0.11), p(-inner + 0.05, h * 0.36), 0.05, Wood, s > 0 ? 0.052 : 0.06)
        for (const q of [inner, edge - 0.03]) {
          m.beam([s * q, -0.37, front - jet - 0.02], [s * q, -0.05, front - 0.02], 0.088, Oak, 0.1)
          if (ornate) m.blob(s * q, -0.35, front - jet + 0.035, 0.052, 0.058, 0.052, Oak)
        }
        if (ornate) {
          // Fan rosettes cut into the sill beam, picked out in ochre.
          const o = s * (inner + edge) * 0.5
          for (let i = 0; i < 5; i++) {
            const a = 0.32 + i * 0.625
            m.beam(
              [o, 0.012, front + 0.083],
              [o + Math.cos(a) * 0.1, 0.012 + Math.sin(a) * 0.09, front + 0.083],
              0.02,
              Gold
            )
          }
          for (const y of [0.052, h * 0.385, h - 0.045]) m.box(s * edge, y, front + 0.082, 0.024, 0.024, 0.016, Straw)
        }
      }
      const n = Math.round(width / 0.29)
      for (let i = 0; i < n; i++)
        m.box(
          ((i + 0.5) / n - 0.5) * (width - 0.12),
          -0.062,
          front - 0.055,
          0.1,
          0.112,
          0.21,
          tint(Oak, 0.94),
          Skin.Wood
        )
      pane(m, 0, h * 0.665, front + 0.02, 0.34, h * 0.36, shutter(side))
      if (ornate) {
        for (const s of [-1, 1]) m.box(s * 0.085, h * 0.665, front + 0.072, 0.014, h * 0.35, 0.012, Dark)
        if (j !== 2) {
          m.box(0, h * 0.415, front + 0.155, 0.52, 0.095, 0.13, 0x9b4424, Skin.Board, 0.7)
          m.at(0, h * 0.415 + 0.035, front + 0.155, 0, () => flowers(m, 0, 0, 0, 9, 31 + j), 0.72)
        }
      }
    })
  }
}

/** Steep half-hipped roof on a swept eave. The ridge runs along local z and
 * the timber gables stay open below the little hips. */
function steep(m: HouseKit, w: number, l: number, h: number, col: number, ornate: boolean, lit = true) {
  const kx = w / 2 - 0.055,
    ky = h * 0.125,
    yh = h * 0.63,
    xh = (kx * (h - yh)) / (h - ky),
    ex = w / 2 + 0.235,
    ey = -h * 0.085,
    end = l / 2 + 0.17,
    back = Math.min(end * 0.5, (h - yh) * 0.42)
  ridgeCap(m, [0, h + 0.025, -end + back], [0, h + 0.025, end - back], col)
  for (const s of [-1, 1]) {
    const z = s * end,
      r = s * (end - back)
    roofPlane(m, [s * ex, ey, z], [s * ex, ey, -z], [s * kx, ky, -z], [s * kx, ky, z], tint(col, 0.94), Skin.Slate, s)
    roofPlane(m, [s * kx, ky, z], [s * kx, ky, -z], [s * xh, yh, -z], [s * xh, yh, z], col, Skin.Slate, s)
    roofPlane(m, [s * xh, yh, z], [s * xh, yh, -z], [0, h, -r], [0, h, r], tint(col, 1.06), Skin.Slate, s)
    clad(
      m,
      [s * ex, ey, z],
      [s * ex, ey, -z],
      [s * kx, ky, -z],
      [s * kx, ky, z],
      tint(col, 0.94),
      Skin.Slate,
      1.12,
      0.84
    )
    clad(m, [s * kx, ky, z], [s * kx, ky, -z], [s * xh, yh, -z], [s * xh, yh, z], col, Skin.Slate, 1.12, 0.97)
    clad(m, [s * xh, yh, z], [s * xh, yh, -z], [0, h, -r], [0, h, r], tint(col, 1.06), Skin.Slate, 1.12)
    m.beam([s * ex, ey - 0.02, end], [s * ex, ey - 0.02, -end], 0.074, Dark, 0.092)
    // Rafter feet below the eave.
    const n = Math.round(l / (ornate ? 0.23 : 0.42))
    for (let i = 0; i < n; i++) {
      const q = ((i + 0.5) / n - 0.5) * l
      m.beam([s * (ex - 0.03), ey - 0.055, q], [s * (w / 2 - 0.02), 0.035, q], 0.05, Oak, 0.06)
    }
    for (const t of [-1, 1]) {
      const f = t * (end + 0.012)
      m.beam([s * ex, ey - 0.035, f], [s * kx, ky - 0.035, f], 0.062, Wood, 0.12)
      m.beam([s * kx, ky - 0.035, f], [s * xh, yh - 0.035, f], 0.062, Wood, 0.12)
      m.beam([s * xh, yh + 0.012, f], [0, h + 0.012, t * (end - back)], 0.055, tint(col, 0.8), 0.06, Skin.Plain)
    }
  }
  for (let j = 0; j < 2; j++)
    m.at(0, 0, 0, j * Math.PI, () => {
      const f = l / 2
      m.face(
        [
          [-xh, yh, end],
          [xh, yh, end],
          [0, h, end - back],
        ],
        tint(col, 1.02),
        Skin.Slate,
        [
          [0, 0.85],
          [0.85, 0.85],
          [0.42, 0],
        ]
      )
      m.beam([-xh - 0.04, yh - 0.03, end + 0.012], [xh + 0.04, yh - 0.03, end + 0.012], 0.06, Dark, 0.082)
      m.quad([-w / 2, -0.02, f], [w / 2, -0.02, f], [kx, ky, f], [-kx, ky, f], lime, Skin.Plaster)
      m.quad([-kx, ky, f], [kx, ky, f], [xh, yh, f], [-xh, yh, f], lime, Skin.Plaster, [1, 1, 0.8, 0.8])
      const mid = yh * 0.45
      const at = (y: number) => kx * (1 - (y - ky) / (h - ky))
      m.box(0, 0.02, f + 0.035, w, 0.1, 0.1, Dark, Skin.Wood)
      m.box(0, yh * 0.84, f + 0.02, at(yh * 0.84) * 2, 0.062, 0.07, Wood, Skin.Wood)
      for (const s of [-1, 1]) {
        m.box(s * w * 0.135, yh * 0.43, f + 0.018, 0.072, yh * 0.84, 0.072, Wood, Skin.Wood)
        m.beam([s * (w * 0.42), 0.06, f + 0.018], [s * w * 0.15, yh * 0.78, f + 0.018], 0.06, Wood, 0.064)
        m.beam([s * w * 0.16, 0.06, f + 0.018], [s * at(mid) * 0.86, mid, f + 0.018], 0.052, Wood, 0.056)
      }
      if (lit) pane(m, 0, yh * 0.45, f + 0.02, w * 0.12, yh * 0.38, 0, false, 0.62)
      // Lead finial on each end of the ridge.
      m.cylinder(0, h - 0.02, end - back, 0.05, 0.014, 0.19, Metal, 6)
      m.blob(0, h + 0.175, end - back, 0.042, 0.05, 0.042, Gold)
    })
  const ridge = (end - back) * 2
  m.box(0, h + 0.012, 0, 0.115, 0.075, ridge, tint(col, 0.86), Skin.Wood)
  if (ornate) {
    const n = Math.round(ridge / 0.13)
    for (let i = 0; i < n; i++) {
      const z = ((i + 0.5) / n - 0.5) * ridge
      m.face(
        [
          [0, h + 0.045, z - 0.05],
          [0, h + 0.045, z + 0.05],
          [0, h + 0.15, z],
        ],
        Metal,
        Skin.Plain,
        [
          [0, 1],
          [1, 1],
          [0.5, 0],
        ]
      )
    }
  }
}
/** Gabled dormer looking along local +z, its back dying into the slope. */
function dormer(
  m: HouseKit,
  y: number,
  z: number,
  w: number,
  h: number,
  depth: number,
  col: number,
  ornate: boolean
) {
  m.box(0, y + h / 2, z - depth / 2, w, h, depth, lime, Skin.Plaster, 0.86)
  for (const s of [-1, 1]) m.box(s * (w / 2 - 0.02), y + h / 2, z + 0.008, 0.062, h, 0.06, Wood, Skin.Wood)
  m.box(0, y + 0.02, z + 0.012, w + 0.09, 0.06, 0.075, Dark, Skin.Wood)
  const s = 0.5
  m.at(0, y + h, z - depth / 2, Math.PI / 2, () => roof(m, 0, 0, 0, depth / s, w / s, 0.74, col, Skin.Slate, lime), s)
  pane(m, 0, y + h * 0.53, z + 0.01, w * 0.42, h * 0.56, 0, false, 0.6)
  if (ornate) m.blob(0, y + h + 0.41, z + 0.035, 0.034, 0.052, 0.034, Gold)
}
/** Round-headed oak door in a dressed stone frame. */
function portal(m: HouseKit, x: number, y: number, z: number, w: number, h: number, ornate: boolean) {
  m.at(x, y, z, 0, () => {
    m.at(0, 0, 0, 0, () => door(m, 0, 0, 0, w / 0.8, h / 0.8), 0.8)
    const r = w / 2
    for (let i = 0; i < 8; i++) {
      const p = (k: number): Vec => [Math.cos((k * Math.PI) / 8) * r, h + Math.sin((k * Math.PI) / 8) * r, 0.045]
      m.tri([0, h, 0.045], p(i), p(i + 1), tint(Oak, i % 2 ? 0.93 : 1.03), Skin.Wood)
    }
    arch(m, 0, h, 0.03, r, 0.105, 0.15, 9, trim)
    for (const s of [-1, 1])
      for (let i = 0; i < 4; i++)
        m.box(
          s * (r + (i % 2 ? 0.05 : 0.07)),
          ((i + 0.5) * h) / 4,
          0.03,
          i % 2 ? 0.1 : 0.14,
          h / 4 - 0.012,
          0.15,
          tint(trim, 0.94 + (i % 3) * 0.03),
          Skin.Plaster
        )
    if (ornate)
      for (let i = 0; i < 12; i++)
        m.box(((i % 4) - 1.5) * w * 0.23, h * (0.35 + Math.floor(i / 4) * 0.155), 0.073, 0.02, 0.02, 0.018, Metal)
  })
}
/** Round firewood with sawn ends, bundled along local z. */
function logs(m: Kit, x: number, y: number, z: number, cols: number, rows: number, len: number, seed: number) {
  const rng = new Random(seed),
    r = 0.062
  for (let j = 0; j < rows; j++)
    for (let i = 0; i < cols - (j % 2); i++) {
      const cx = x + (i - (cols - 1 - (j % 2)) / 2) * r * 2.04,
        cy = y + r + j * r * 1.76,
        dz = rng.n(-0.025, 0.025),
        col = tint(rng.pick([Wood, Oak, 0x6b5138]), rng.n(0.8, 1.05)),
        cut = tint(0xe2b878, rng.n(0.88, 1.06))
      const p = (k: number, f: number): Vec => {
        const a = (k * tau) / 6 + i
        return [cx + Math.cos(a) * r, cy + Math.sin(a) * r, z + dz + (f * len) / 2]
      }
      for (let k = 0; k < 6; k++) m.quad(p(k, 1), p(k, -1), p(k + 1, -1), p(k + 1, 1), col, Skin.Wood)
      for (const f of [-1, 1])
        m.face(
          [0, 1, 2, 3, 4, 5].map(k => p(k, f)),
          cut,
          Skin.Plain,
          Array(6).fill([0.5, 0.5])
        )
    }
}
function stakes(m: Kit, a: number, b: number, r: number, seed: number, ornate: boolean) {
  const rng = new Random(seed),
    n = Math.round(((b - a) * r) / (ornate ? 0.152 : 0.18))
  const point = (t: number, y: number, k = r): Vec => [Math.sin(t) * k, y, Math.cos(t) * k]
  for (let i = 0; i <= n; i++) {
    const t = a + ((b - a) * i) / n,
      [x, , z] = point(t, 0, r + rng.n(-0.012, 0.012)),
      h = rng.n(0.76, 0.9) + (i % 9 === 0 ? 0.11 : 0),
      k = rng.n(0.07, 0.083),
      c = tint(Oak, rng.n(0.77, 1.1))
    m.cylinder(x, -0.3, z, k, k * 0.93, h + 0.3, c, 6, Skin.Wood, 0.5, false)
    m.cylinder(x, h, z, k * 0.93, 0, 0.17, 0xd7a96d, 6, Skin.Plain, 0.86, false)
  }
  const rails = Math.ceil((b - a) / 0.2)
  for (let i = 0; i < rails; i++) {
    const p = (j: number, y: number) => point(a + ((b - a) * j) / rails, y, r - 0.1)
    for (const y of [0.27, 0.64]) m.beam(p(i, y), p(i + 1, y), 0.05, Wood, 0.075)
    if (ornate) {
      const [x, y, z] = p(i, 0.64)
      m.cylinder(x * 1.035, y - 0.045, z * 1.035, 0.093, 0.093, 0.085, Straw, 6, Skin.Straw, 0.8)
    }
  }
}
/** Four-post hay barrack. The thatched cap can slide down with the hay. */
function hayrick(m: Kit, x: number, z: number, yaw: number, s: number, ornate: boolean) {
  m.at(
    x,
    0,
    z,
    yaw,
    () => {
      const col = 0xf0c055
      m.box(0, 0.09, 0, 1.12, 0.08, 1.12, Wood, Skin.Board)
      for (const i of [-1, 1])
        for (const j of [-1, 1]) m.beam([0.51 * i, -0.1, 0.51 * j], [0.51 * i, 1.72, 0.51 * j], 0.075, Oak)
      m.cylinder(0, 0.12, 0, 0.53, 0.61, 0.5, col, 9, Skin.Straw, 0.72)
      m.cylinder(0, 0.62, 0, 0.61, 0.34, 0.46, tint(col, 1.05), 9, Skin.Straw, 0.9)
      const k = 0.76,
        y = 1.27,
        top: Vec = [0, 2.02, 0]
      for (let i = 0; i < 4; i++)
        m.at(0, 0, 0, (i * tau) / 4, () => {
          m.face([[-k, y, k], [k, y, k], top], 0xd9a43f, Skin.Straw, [
            [0, 1],
            [1, 1],
            [0.5, 0],
          ])
          m.box(0, y - 0.03, k - 0.01, k * 2, 0.09, 0.075, 0xc18a33, Skin.Straw)
        })
      m.cylinder(0, 1.92, 0, 0.11, 0.03, 0.21, Straw, 6, Skin.Straw)
      // Pitchfork left leaning, loose hay around the foot.
      m.beam([0.74, 0, 0.58], [0.55, 1.18, 0.62], 0.032, Oak)
      for (const i of [-1, 0, 1]) m.beam([0.55 + i * 0.06, 1.16, 0.62], [0.54 + i * 0.065, 1.38, 0.63], 0.018, Metal)
      m.beam([0.48, 1.165, 0.62], [0.62, 1.165, 0.62], 0.022, Metal)
      if (ornate)
        for (let i = 0; i < 9; i++) {
          const a = i * 2.4
          m.blob(
            Math.sin(a) * 0.66,
            0.045,
            Math.cos(a) * 0.66,
            0.16,
            0.055,
            0.12,
            tint(col, 0.93 + (i % 3) * 0.05),
            0.7
          )
        }
    },
    s
  )
}
function hen(m: Kit, x: number, z: number, yaw: number, col: number, pecking = false) {
  m.at(x, 0, z, yaw, () => {
    const h = pecking ? 0.075 : 0.215,
      f = pecking ? 0.145 : 0.095
    m.blob(0, 0.125, 0, 0.062, 0.068, 0.098, col, 0.7, 0.03)
    m.blob(0, 0.185, -0.105, 0.022, 0.066, 0.045, tint(col, 0.72))
    m.beam([0, 0.15, 0.055], [0, h, f], 0.055, col, 0.055, Skin.Plain)
    m.blob(0, h + 0.012, f, 0.032, 0.036, 0.036, col)
    m.blob(0, h + 0.05, f, 0.01, 0.022, 0.027, 0xc4281d)
    m.box(0, h + 0.002, f + 0.043, 0.014, 0.014, 0.032, Gold)
    for (const s of [-1, 1]) m.box(s * 0.026, 0.035, 0, 0.011, 0.07, 0.011, Gold)
  })
}
function sack(m: Kit, x: number, y: number, z: number, s = 1) {
  m.blob(x, y + 0.12 * s, z, 0.115 * s, 0.15 * s, 0.105 * s, Cream, 0.62)
  m.cylinder(x, y + 0.235 * s, z, 0.03 * s, 0.056 * s, 0.065 * s, tint(Cream, 0.87), 6)
}
function apple(m: Kit, x: number, z: number, s: number, ornate: boolean) {
  m.at(
    x,
    0,
    z,
    0,
    () => {
      const rng = new Random(83)
      m.cylinder(0, -0.08, 0, 0.11, 0.065, 0.92, 0x6b4a30, 7, Skin.Wood, 0.6, false)
      m.beam([0, 0.62, 0], [0.24, 1.05, 0.1], 0.06, 0x6b4a30)
      m.beam([0, 0.7, 0], [-0.24, 1.08, -0.06], 0.055, 0x6b4a30)
      for (let i = 0; i < 9; i++) {
        const a = i * 2.4,
          r = i ? 0.31 : 0
        m.blob(
          Math.sin(a) * r,
          1.17 + (i % 3) * 0.17,
          Math.cos(a) * r,
          0.3,
          0.25,
          0.29,
          tint(0x69902f, rng.n(0.86, 1.24)),
          0.55,
          0.12,
          Skin.Leaves
        )
      }
      for (let i = 0; i < (ornate ? 17 : 7); i++) {
        const a = i * 2.4,
          y = rng.n(1, 1.55)
        m.blob(Math.sin(a) * 0.57, y, Math.cos(a) * 0.55, 0.047, 0.047, 0.047, i % 3 ? 0xd23a22 : 0xeaa636)
      }
    },
    s
  )
}
function ivy(m: Kit, x: number, z: number, h: number, seed: number, n: number) {
  const rng = new Random(seed)
  for (let i = 0; i < n; i++) {
    const t = i / n,
      s = 0.13 * (1 - t * 0.55)
    m.blob(
      x + Math.sin(i * 2.1) * 0.19 * (1 - t * 0.5) + t * 0.12,
      0.05 + t * h,
      z,
      s * rng.n(0.8, 1.2),
      s,
      0.052,
      tint(Leaf, rng.n(0.8, 1.28)),
      0.6,
      0.13,
      Skin.Leaves
    )
  }
}
function garden(m: Kit, x: number, z: number, yaw: number, ornate: boolean) {
  m.at(x, 0, z, yaw, () => {
    m.box(0, 0.045, 0, 0.92, 0.09, 0.58, 0x67462f, Skin.Rock)
    for (const s of [-1, 1]) {
      m.box(0, 0.06, s * 0.3, 0.98, 0.13, 0.035, Oak, Skin.Wood)
      m.box(s * 0.475, 0.06, 0, 0.035, 0.13, 0.6, Oak, Skin.Wood)
    }
    for (let i = 0; i < 12; i++) {
      const a = ((i % 4) - 1.5) * 0.22,
        b = (Math.floor(i / 4) - 1) * 0.175,
        row = Math.floor(i / 4)
      if (row === 2) {
        m.blob(a, 0.13, b, 0.072, 0.065, 0.072, 0xd9762b, 0.6)
        m.blob(a + 0.06, 0.12, b - 0.03, 0.07, 0.035, 0.06, Leaf)
      } else m.blob(a, 0.135, b, 0.083, 0.062, 0.083, row ? 0x8fab4b : 0x5d8a58, 0.5, 0.16, Skin.Leaves)
    }
    if (ornate)
      for (const s of [-1, 1]) {
        // Beans climbing hazel sticks.
        m.beam([s * 0.34, 0.05, -0.31], [s * 0.3, 0.66, -0.25], 0.02, Oak)
        m.beam([s * 0.24, 0.05, -0.2], [s * 0.3, 0.66, -0.25], 0.02, Oak)
        for (let i = 0; i < 5; i++)
          m.blob(
            s * (0.34 - i * 0.012),
            0.16 + i * 0.1,
            -0.29 + i * 0.01,
            0.05,
            0.055,
            0.04,
            tint(Leaf, 1.05 + (i % 2) * 0.2)
          )
      }
  })
}
function choppingBlock(m: Kit, x: number, z: number) {
  m.cylinder(x, 0, z, 0.17, 0.15, 0.25, 0x73543a, 8, Skin.Wood, 0.65, false)
  m.cylinder(x, 0.25, z, 0.15, 0.14, 0.012, 0xe2b878, 8)
  m.beam([x + 0.02, 0.3, z], [x + 0.29, 0.52, z + 0.05], 0.028, Oak)
  m.box(x + 0.015, 0.3, z, 0.055, 0.12, 0.03, Metal)
  for (let i = 0; i < 5; i++)
    m.box(
      x + Math.sin(i * 2.4) * 0.27,
      0.025,
      z + Math.cos(i * 2.4) * 0.25,
      0.14,
      0.045,
      0.05,
      i % 2 ? 0xe2b878 : Oak
    )
}
function laundry(m: Kit, a: Vec, b: Vec) {
  for (const p of [a, b]) m.beam([p[0], 0, p[2]], [p[0], p[1] + 0.05, p[2]], 0.045, Oak)
  const sag = (t: number): Vec => {
    const p = lerp(a, b, t)
    return [p[0], p[1] - 0.09 * 4 * t * (1 - t), p[2]]
  }
  for (let i = 0; i < 6; i++) m.beam(sag(i / 6), sag((i + 1) / 6), 0.012, Cream, 0.012, Skin.Plain)
  const cols = [0xf7eed9, 0x7397ae, 0xf7eed9, 0xc98a53]
  cols.forEach((c, i) => {
    const p = sag(0.12 + i * 0.205),
      q = sag(0.27 + i * 0.205),
      h = 0.27 + (i % 2) * 0.12
    m.quad([p[0], p[1] - h, p[2] + 0.035], [q[0], q[1] - h, q[2] + 0.02], q, p, c, Skin.Fabric)
  })
}
/** Raised terrace, paved approach and grass along the foot of the enclosure. */
function ground(m: Kit, r: number, gate: number, ornate: boolean) {
  const rng = new Random(311)
  m.cylinder(0, -1.45, 0, r + 0.42, r, 1.46, 0x958a77, 26, Skin.Stone, 0.55, false)
  m.cylinder(0, 0.005, 0, r, r - 0.045, yard - 0.005, trim, 26, Skin.Stone, 0.85, false)
  m.cylinder(0, yard - 0.012, 0, r - 0.045, r - 0.05, 0.012, earth, 26, Skin.Rock, 1)
  const slab = (x: number, z: number, s: number) =>
    m.cylinder(x, yard - 0.01, z, s, s * 0.93, 0.034, tint(0xc6baa2, rng.n(0.88, 1.08)), 6, Skin.Plaster, 0.8)
  for (let z = 1.06; z < gate - 0.05; z += 0.265)
    for (let i = -1; i <= 1; i++) slab(i * 0.285 + rng.n(-0.035, 0.035), z + (i ? 0.12 : 0), rng.n(0.125, 0.155))
  for (let i = 0; i < 5; i++) slab(0.45 + i * 0.22, 1.03 + (i % 2) * 0.14 - i * 0.05, rng.n(0.11, 0.14))
  const n = ornate ? 46 : 22
  for (let i = 0; i < n; i++) {
    const a = 0.36 + ((tau - 0.72) * i) / n,
      k = r - rng.n(0.42, 0.56)
    m.blob(
      Math.sin(a) * k,
      yard,
      Math.cos(a) * k,
      rng.n(0.12, 0.25),
      rng.n(0.035, 0.095),
      0.15,
      tint(0x789344, rng.n(0.82, 1.2)),
      0.72,
      0.16,
      Skin.Leaves
    )
    if (ornate && i % 4 === 0)
      for (let j = 0; j < 3; j++)
        m.blob(
          Math.sin(a) * k + rng.n(-0.13, 0.13),
          yard + 0.105,
          Math.cos(a) * k + rng.n(-0.1, 0.1),
          0.025,
          0.025,
          0.025,
          [0xfcf1c1, 0xf5c445, 0xd95a40][j]
        )
  }
}

/** Outside stair to the first floor. Its landing keeps the entrance above the
 * reach of a ram, and the firewood below it dry. */
function stair(m: HouseKit, z: number, side: number, ornate: boolean) {
  const top = 0.92,
    w = 0.5,
    mid = z + 0.36,
    out = z + 0.65
  m.box(0, top - 0.035, z + 0.34, 1.02, 0.07, 0.68, Oak, Skin.Board)
  for (const s of [-1, 1]) {
    m.box(s * w * 0.92, 0.95, out - 0.02, 0.075, 1.9, 0.075, Wood, Skin.Wood)
    m.beam([s * w * 0.92, 1.56, out - 0.02], [s * w * 0.55, 1.83, out - 0.02], 0.045, Wood)
    m.beam([s * w * 0.92, 1.85, z], [s * w * 0.92, 1.85, out + 0.05], 0.065, Wood)
  }
  m.box(0, top - 0.11, out - 0.02, 1.02, 0.085, 0.085, Wood, Skin.Wood)
  m.box(0, 1.85, out - 0.02, 1.06, 0.08, 0.08, Wood, Skin.Wood)
  const s = 0.5
  m.at(
    0,
    1.9,
    z + 0.32,
    Math.PI / 2,
    () => roof(m, 0, 0, 0, 0.72 / s, 0.98 / s, 0.82, slate(side), Skin.Slate, lime),
    s
  )
  m.box(-0.02, 1.32, out - 0.02, 0.92, 0.05, 0.055, Oak, Skin.Wood)
  m.box(-0.46, 1.32, mid, 0.05, 0.05, 0.6, Oak, Skin.Wood)
  for (let i = 0; i < (ornate ? 9 : 5); i++)
    m.box(-0.4 + (i * 0.8) / (ornate ? 8 : 4), 1.12, out - 0.02, 0.03, 0.4, 0.03, Wood)
  const n = 6
  for (let i = 0; i < n; i++)
    m.box(
      0.58 + i * 0.172,
      top - 0.028 - ((i + 1) * top) / (n + 1),
      mid,
      0.205,
      0.055,
      0.56,
      tint(Oak, 0.95 + (i % 2) * 0.1),
      Skin.Wood
    )
  for (const d of [-0.27, 0.27]) m.beam([0.48, top - 0.09, mid + d], [1.62, -0.05, mid + d], 0.055, Wood, 0.13)
  for (const i of [0, 3, 6]) {
    const x = 0.5 + i * 0.172,
      y = top - (i * top) / (n + 1)
    m.box(x, y + 0.14, mid + 0.3, 0.05, 0.58, 0.05, Wood, Skin.Wood)
  }
  m.beam([0.44, top + 0.42, mid + 0.3], [1.58, 0.52, mid + 0.3], 0.045, Oak, 0.06)
  logs(m, -0.02, 0, mid, 7, 6, 0.52, 19)
  sconce(m, 0.4, 1.57, z)
  lamp(m, -w * 0.92, 1.66, out + 0.11, 0.7)
}

/** The founders' tower. When raised it gains a full stone storey, everything
 * else stays recognisable at the same place. */
function towerHouse(m: HouseKit, side: number, raised: boolean, ornate: boolean) {
  const w = 2.16,
    d = 2.06,
    s = raised ? 3.5 : 2.36,
    t = 1.24,
    jet = 0.21,
    h = raised ? 2.32 : 2.26,
    col = slate(side)
  masonry(m, 0, -0.35, 0, w + 0.05, 0.85, d + 0.05, base, 0.5, 0.17)
  m.box(0, 0.515, 0, w + 0.15, 0.075, d + 0.15, trim, Skin.Plaster)
  masonry(m, 0, 0.5, 0, w, s - 0.5, d, pale, 0.8)
  quoins(m, w, d, 0.56, s - 0.62, 47, ornate)
  if (raised) m.box(0, 2.3, 0, w + 0.13, 0.095, d + 0.13, trim, Skin.Plaster)
  portal(m, 0, 0.93, d / 2, 0.5, 0.63, ornate)
  stair(m, d / 2, side, ornate)
  for (let j = 0; j < 4; j++) {
    const front = (j % 2 ? w : d) / 2
    m.at(0, 0, 0, (j * tau) / 4, () => {
      if (j) {
        if (j !== 1 || !raised) pane(m, j === 3 ? 0.2 : 0, 1.62, front, 0.24, 0.42, 0, true, 0.68)
        slit(m, -0.62, 0.95, front, 0.34)
      } else slit(m, -0.76, 1.55, front, 0.36)
      if (raised) {
        for (const x of [-0.42, 0.42]) if (j || x > 0) pane(m, x, 2.79, front, 0.23, 0.42, 0, true, 0.68)
        for (let i = -3; i <= 3; i++) {
          m.box(i * 0.29, s - 0.15, front + 0.06, 0.12, 0.22, 0.17, trim, Skin.Plaster, 0.78)
        }
      }
    })
  }
  m.at(0, s, 0, 0, () => timbered(m, w + jet * 2, t, d + jet * 2, jet, side, ornate))
  m.at(0, s + t, 0, 0, () => {
    steep(m, w + jet * 2, d + jet * 2, h, col, ornate)
    for (const q of [-1, 1])
      m.at(0, 0, q > 0 ? 0.33 : 0.05, (q * Math.PI) / 2, () => dormer(m, 0.42, 1.12, 0.5, 0.43, 0.62, col, ornate))
    m.at(-0.6, 0.55, -0.62, 0, () => chimney(m, 0, 0, 0, (h - 0.42) / 0.82), 0.82)
    m.flag(0, h - 0.04, 0, 0.56, side)
  })
  // House colours below the overhang, left of the stair.
  if (!raised) cloth(m, -0.77, s - 0.41, d / 2 + 0.06, 0.31, 0.46, side)
  if (ornate) {
    m.at(0, 0, 0, -Math.PI / 2, () => ivy(m, -0.78, w / 2 + 0.03, raised ? 2.7 : 1.95, 12, 19))
    m.at(0, 0, 0, Math.PI, () => ivy(m, 0.7, d / 2 + 0.03, 1.8, 5, 15))
  }
}

function palisadeGate(m: HouseKit, z: number, side: number, ornate: boolean) {
  m.at(0, 0, z, 0, () => {
    for (const s of [-1, 1]) {
      m.box(s * 0.66, 0.68, 0, 0.17, 1.96, 0.17, Wood, Skin.Wood, 0.65)
      m.box(s * 0.66, 0.05, 0, 0.29, 0.21, 0.29, Stone, Skin.Stone)
      m.beam([s * 0.62, 1.24, 0], [s * 0.3, 1.58, 0], 0.075, Oak)
      m.beam([s * 0.66, 1.64, -0.27], [s * 0.66, 1.64, 0.27], 0.085, Oak)
      // Both leaves stand open to the yard, clear of the way through.
      m.at(s * 0.61, 0, -0.07, -s * 1.82, () => {
        for (let i = 0; i < 4; i++) {
          const x = -s * (0.075 + i * 0.137)
          m.box(x, 0.51, 0, 0.128, 0.94 + (i % 2) * 0.05, 0.05, tint(Oak, 0.9 + i * 0.05), Skin.Wood, 0.7)
          m.cylinder(x, 0.98 + (i % 2) * 0.025, 0, 0.064, 0, 0.12, 0xd7a96d, 4, Skin.Plain, 0.9, false)
        }
        for (const y of [0.24, 0.8]) m.box(-s * 0.28, y, 0.035, 0.56, 0.055, 0.03, Metal)
        m.beam([-s * 0.06, 0.24, -0.04], [-s * 0.5, 0.8, -0.04], 0.05, Wood)
      })
      m.at(s * 0.66, 0, 0.1, 0, () => sconce(m, 0, 1.02, 0))
      if (ornate) for (const y of [0.35, 1.45]) m.box(s * 0.66, y, 0, 0.185, 0.035, 0.185, Metal)
    }
    m.box(0, 1.64, 0, 1.6, 0.13, 0.14, Oak, Skin.Wood)
    const s = 0.55
    m.at(0, 1.71, 0, 0, () => roof(m, 0, 0, 0, 1.5 / s, 0.44 / s, 0.62, slate(side), Skin.Slate, Oak), s)
    for (const x of [-0.13, 0.13]) m.box(x, 1.57, 0.33, 0.02, 0.12, 0.02, Metal)
    shield(m, 0, 1.46, 0.33, 0.82, side)
    m.box(0, 1.63, 0.2, 0.36, 0.05, 0.28, Oak, Skin.Wood)
  })
}
/** Low thatched byre leaning against the tower. */
function byre(m: HouseKit, x: number, z: number, ornate: boolean) {
  m.at(x, 0, z, 0, () => {
    const w = 0.98,
      d = 1.42
    masonry(m, 0, -0.1, 0, w + 0.06, 0.32, d + 0.06, base, 0.6)
    m.box(0, 0.55, 0, w, 0.78, d, tint(Oak, 0.94), Skin.Board, 0.72)
    for (const s of [-1, 1]) {
      const h = s > 0 ? 0.84 : 1.5
      m.box(s * (w / 2 - 0.02), h / 2, d / 2, 0.085, h, 0.085, Wood, Skin.Wood)
    }
    clad(
      m,
      [w / 2 + 0.2, 0.84, d / 2 + 0.15],
      [w / 2 + 0.2, 0.84, -d / 2 - 0.15],
      [-w / 2 - 0.02, 1.62, -d / 2 - 0.15],
      [-w / 2 - 0.02, 1.62, d / 2 + 0.15],
      0xdca544,
      Skin.Straw,
      1.1,
      0.88
    )
    m.beam([w / 2 + 0.2, 0.81, d / 2 + 0.15], [w / 2 + 0.2, 0.81, -d / 2 - 0.15], 0.1, 0xba8432, 0.11, Skin.Straw)
    for (const s of [-1, 1]) {
      const f = s * (d / 2)
      m.beam(
        [w / 2 + 0.2, 0.83, s * (d / 2 + 0.15)],
        [-w / 2, 1.61, s * (d / 2 + 0.15)],
        0.08,
        0xc69239,
        0.09,
        Skin.Straw
      )
      m.face(
        [
          [-w / 2, 0.9, f],
          [w / 2, 0.9, f],
          [-w / 2, 1.58, f],
        ],
        tint(Oak, 0.9),
        Skin.Board,
        [
          [0, 1],
          [1, 1],
          [0, 0],
        ]
      )
    }
    // Half-door with hay behind it.
    m.box(-0.03, 0.52, d / 2 + 0.01, 0.5, 0.86, 0.05, Dark, Skin.Wood)
    m.box(-0.03, 0.72, d / 2 + 0.03, 0.4, 0.4, 0.025, 0x3c2a1c)
    m.box(-0.03, 0.31, d / 2 + 0.045, 0.42, 0.42, 0.05, Oak, Skin.Board)
    m.blob(-0.03, 0.55, d / 2 + 0.035, 0.18, 0.1, 0.045, 0xf0c055)
    // Hazel rods pin the thatch.
    const eave = (u: number, z: number): Vec => [w / 2 + 0.2 - u * 1.2, 0.875 + u * 0.78, z]
    for (const u of [0.18, 0.5]) m.beam(eave(u, d / 2 + 0.13), eave(u, -d / 2 - 0.13), 0.022, Oak, 0.03)
    if (ornate)
      for (let i = 0; i < 9; i++) {
        const q = (i / 9 - 0.5) * (d + 0.26),
          e = ((i + 1) / 9 - 0.5) * (d + 0.26)
        m.beam(eave(i % 2 ? 0.5 : 0.18, q), eave(i % 2 ? 0.18 : 0.5, e), 0.016, Oak, 0.024)
      }
    if (ornate) {
      m.cylinder(w / 2 + 0.02, 0.6, 0.12, 0.1, 0.1, 0.03, Straw, 8)
      for (const q of [-0.35, -0.05, 0.25]) m.blob(w / 2 + 0.08, 0.7, q, 0.03, 0.09, 0.045, q < 0 ? 0x9b4028 : Leaf)
      m.beam([w / 2 + 0.07, 0.79, -0.48], [w / 2 + 0.07, 0.79, 0.4], 0.02, Wood)
    }
  })
}

/** Round watch turret with a swept slate cap. */
function turret(m: HouseKit, x: number, z: number, r: number, h: number, cap: number, side: number, ornate: boolean) {
  m.at(x, 0, z, 0, () => {
    const n = ornate ? 16 : 12,
      c = slate(side)
    drum(m, r * 1.3, r * 1.08, -1.05, 1.5, base, n, 0.5)
    m.cylinder(0, 0.43, 0, r * 1.13, r * 1.1, 0.075, trim, n, Skin.Plaster, 0.85)
    drum(m, r, r * 0.97, 0.5, h - 0.5, pale, n, 0.8)
    m.cylinder(0, h - 0.83, 0, r * 1.05, r * 1.05, 0.065, trim, n, Skin.Plaster, 0.8)
    m.cylinder(0, h - 0.2, 0, r * 0.98, r * 1.15, 0.14, Stone, n, Skin.Stone, 0.7, false)
    m.cylinder(0, h - 0.065, 0, r * 1.16, r * 1.16, 0.085, trim, n, Skin.Plaster, 0.85)
    for (let i = 0; i < 8; i++)
      m.at(0, 0, 0, (i * tau) / 8, () => {
        if (i % 2 === 0) pane(m, 0, h - 0.5, r * 0.965, 0.16, 0.29, 0, true, 0.52)
        else m.box(0, h - 0.5, r * 0.965, 0.055, 0.3, 0.03, Ink)
        if (i % 2 === 0 && h > 2.5) slit(m, 0, h * 0.44, r * 0.975, 0.3)
        m.box(0, h - 0.17, r * 1.06, 0.085, 0.2, 0.13, trim, Skin.Plaster)
      })
    m.cylinder(0, h, 0, r * 1.39, r * 1.375, 0.06, Dark, n, Skin.Wood, 0.7, false)
    m.cylinder(0, h + 0.03, 0, r * 1.4, r * 0.98, cap * 0.17, tint(c, 0.93), n, Skin.Slate, 0.82, false)
    m.cylinder(0, h + 0.03 + cap * 0.17, 0, r * 0.98, r * 0.5, cap * 0.4, c, n, Skin.Slate, 0.93, false)
    m.cylinder(0, h + 0.03 + cap * 0.57, 0, r * 0.5, 0.035, cap * 0.42, tint(c, 1.07), n, Skin.Slate, 0.95, false)
    m.cylinder(0, h + cap * 0.92, 0, 0.066, 0.016, 0.24, Gold, 8)
    m.blob(0, h + cap * 0.92 + 0.24, 0, 0.044, 0.058, 0.044, Gold)
  })
}
/** Half-timbered hall on an undercroft, ridge at right angles to the tower. */
function hall(m: HouseKit, x: number, z: number, side: number, ornate: boolean) {
  m.at(x, 0, z, 0, () => {
    const w = 1.92,
      d = 1.56,
      s = 1.24,
      jet = 0.11,
      col = slate(side)
    masonry(m, 0, -0.35, 0, w + 0.04, 0.63, d + 0.04, base, 0.5, 0.09)
    masonry(m, 0, 0.28, 0, w, s - 0.28, d, pale, 0.8)
    quoins(m, w, d, 0.3, s - 0.38, 91, ornate)
    door(m, 0.45, 0.02, d / 2, 0.42, 0.82, shutter(side))
    sconce(m, 0.12, 0.72, d / 2)
    for (const a of [1, 2])
      m.at(0, 0, 0, (a * tau) / 4, () => pane(m, 0, 0.75, (a === 1 ? w : d) / 2, 0.24, 0.32, 0, true, 0.68))
    m.at(0, s, 0, 0, () => timbered(m, w + jet * 2, 1.02, d + jet * 2, jet, side, ornate))
    m.at(0, s + 1.02, 0, Math.PI / 2, () => {
      steep(m, d + jet * 2, w + jet * 2, 1.5, col, ornate)
      m.at(0, 0, 0.18, -Math.PI / 2, () => dormer(m, 0.26, 0.77, 0.42, 0.36, 0.5, col, ornate))
    })
  })
}
function merlons(m: Kit, w: number, y: number, z: number, ornate: boolean) {
  const n = Math.max(2, Math.round(w / 0.42)),
    pitch = w / n
  m.box(0, y + 0.03, z, w + 0.05, 0.075, 0.4, trim, Skin.Plaster)
  for (let i = 0; i < n; i++) {
    const x = (i + 0.5) * pitch - w / 2
    masonry(m, x, y + 0.055, z + 0.04, pitch * 0.58, 0.27, 0.24, pale, 0.82, 0, 1.1)
    m.box(x, y + 0.34, z + 0.04, pitch * 0.68, 0.05, 0.29, trim, Skin.Plaster)
    if (ornate) m.box(x, y - 0.075, z + 0.165, 0.085, 0.14, 0.11, trim, Skin.Plaster, 0.8)
  }
}
/** Stretch of ring wall. Local +z looks out, the plank walk lies inside. */
function curtain(m: Kit, a: [number, number], b: [number, number], ornate: boolean, i: number) {
  const w = Math.hypot(b[0] - a[0], b[1] - a[1]),
    h = 1.12
  m.at((a[0] + b[0]) / 2, 0, (a[1] + b[1]) / 2, Math.atan2(a[1] - b[1], b[0] - a[0]), () => {
    masonry(m, 0, -0.75, 0, w + 0.12, 1.02, 0.36, base, 0.5, 0.08)
    masonry(m, 0, 0.27, 0, w + 0.06, h - 0.27, 0.3, pale, 0.82)
    merlons(m, w, h, 0, ornate)
    m.box(0, 0.79, -0.27, w, 0.055, 0.3, Oak, Skin.Board)
    const n = Math.max(2, Math.round(w / 0.75))
    for (let j = 0; j < n; j++) {
      const x = ((j + 0.5) / n - 0.5) * w
      m.box(x, 0.35, -0.39, 0.06, 0.86, 0.06, Wood, Skin.Wood)
      if (ornate) m.beam([x, 0.5, -0.39], [x, 0.76, -0.17], 0.04, Wood)
      if ((j + i) % 2) slit(m, x, 0.62, 0.15, 0.3)
    }
  })
}
/** Stone gate with a clear passage, open leaves and a lifted portcullis. */
function gatehouse(m: HouseKit, z: number, side: number, ornate: boolean) {
  m.at(0, 0, z, 0, () => {
    const w = 1.96,
      d = 0.8,
      h = 1.86,
      r = 0.53,
      spring = 0.88
    for (const s of [-1, 1]) {
      const p = w / 2 - r
      masonry(m, s * (r + p / 2), -0.7, 0, p, h + 0.7, d, pale, 0.55)
      masonry(m, s * (w / 2 - 0.09), -0.7, d / 2 - 0.02, 0.27, 1.75, 0.2, base, 0.6, 0.05)
      for (let i = 0; i < 4; i++)
        m.box(
          s * (r + 0.055),
          (i + 0.5) * spring * 0.25,
          d / 2 + 0.01,
          i % 2 ? 0.11 : 0.15,
          spring * 0.235,
          0.09,
          trim,
          Skin.Plaster
        )
      const q = (k: number, f: number): Vec => {
        const u = (k * r) / 8
        return [s * u, spring + Math.sqrt(Math.max(0, r * r - u * u)), f]
      }
      for (const f of [-d / 2, d / 2])
        for (let k = 0; k < 8; k++) {
          const a = q(k, f),
            b = q(k + 1, f)
          m.face([a, b, [b[0], h, f], [a[0], h, f]], pale, Skin.Stone, [
            [0.5 + a[0] * 0.65, 1.4 - a[1] * 0.65],
            [0.5 + b[0] * 0.65, 1.4 - b[1] * 0.65],
            [0.5 + b[0] * 0.65, 1.4 - h * 0.65],
            [0.5 + a[0] * 0.65, 1.4 - h * 0.65],
          ])
        }
      m.at(s * (r - 0.02), 0, -d / 2, -s * 1.74, () => {
        m.box(-s * 0.25, 0.6, 0, 0.5, 1.18, 0.055, Oak, Skin.Board, 0.7)
        for (const y of [0.25, 0.92]) m.box(-s * 0.25, y, 0.035, 0.48, 0.05, 0.03, Metal)
      })
      sconce(m, s * 0.76, 0.97, d / 2 + 0.03)
      shield(m, s * 0.76, 1.6, d / 2 + 0.01, 0.72, side)
      m.box(s * r * 0.98, 0.9, 0.13, 0.06, 1.8, 0.09, Dark)
    }
    arch(m, 0, spring, 0, r, 0.115, d + 0.12, 11, trim)
    m.box(0, h - 0.02, 0, w, 0.05, d, pale, Skin.Stone)
    for (let i = -3; i <= 3; i++) {
      const x = i * 0.142,
        y = spring + Math.sqrt(r * r - x * x)
      m.box(x, y - 0.1, 0.13, 0.034, 0.3, 0.034, Metal)
      m.cylinder(x, y - 0.32, 0.13, 0.002, 0.026, 0.08, Metal, 4, Skin.Plain, 1, false)
    }
    m.box(0, spring + 0.27, 0.13, 0.86, 0.035, 0.04, Metal)
    merlons(m, w + 0.08, h, d / 2 - 0.1, ornate)
    m.at(0, 0, 0, Math.PI, () => merlons(m, w + 0.08, h, d / 2 - 0.1, false))
    m.flag(0.78, h + 0.3, -0.16, 0.44, side)
    // Oak threshold across the edge of the terrace.
    m.box(0, 0.005, d / 2 + 0.09, r * 2 + 0.24, 0.06, 0.28, Wood, Skin.Board)
  })
}
function weapons(m: Kit, x: number, z: number, yaw: number) {
  m.at(x, 0, z, yaw, () => {
    for (const s of [-1, 1]) m.beam([s * 0.36, 0, 0], [s * 0.36, 0.72, -0.05], 0.05, Wood)
    for (const y of [0.25, 0.65]) m.box(0, y, -0.03, 0.8, 0.045, 0.06, Oak, Skin.Wood)
    for (let i = 0; i < 4; i++) {
      const p = -0.27 + i * 0.18
      m.beam([p, 0.02, 0.1], [p, 1.06, -0.03], 0.024, Oak)
      m.cylinder(p, 1.04, -0.03, 0.035, 0, 0.15, Metal, 4, Skin.Plain, 1, false)
    }
  })
}
function target(m: Kit, x: number, z: number, yaw: number) {
  m.at(x, 0, z, yaw, () => {
    for (const s of [-1, 1]) m.beam([s * 0.25, 0, 0.03], [s * 0.08, 0.86, -0.05], 0.04, Wood)
    m.beam([0, 0, -0.32], [0, 0.82, -0.06], 0.04, Wood)
    const disc = (r: number, z0: number, c: number, skin = Skin.Plain) => {
      for (let i = 0; i < 12; i++) {
        const p = (k: number): Vec => [Math.sin((k * tau) / 12) * r, 0.53 + Math.cos((k * tau) / 12) * r, z0]
        m.tri([0, 0.53, z0], p(i), p(i + 1), c, skin)
      }
    }
    disc(0.29, 0.035, Straw, Skin.Straw)
    disc(0.21, 0.044, Cream)
    disc(0.14, 0.052, 0xb63c2a)
    disc(0.06, 0.06, Gold)
    m.beam([0.05, 0.56, 0.05], [0.12, 0.61, 0.34], 0.014, Oak)
  })
}

/** Seat of a young lordship, before it becomes the full castle.
 *
 * Stage 0 is the founders' tower house in a palisade, stage 1 raises its stone
 * walls and adds a hall, turrets and a ring wall. Local +z is the front and the
 * way from the gate to the stair stays free of props. */
export function seat(side: number, stage: 0 | 1, ornate: boolean): HouseKit {
  const m = new HouseKit(),
    grown = stage === 1,
    gate = grown ? 3.52 : 2.88
  ground(m, grown ? 4.02 : 3.2, gate + (grown ? 0.4 : 0.25), ornate)
  m.at(0, yard, 0, 0, () => {
    m.at(-0.3, 0, -0.76, -0.045, () => towerHouse(m, side, grown, ornate))
    m.at(1.78, 0, 1.5, -0.42, () => well(m), 0.62)
    hayrick(m, -1.98, 1.02, 0.42, 0.74, ornate)
    apple(m, grown ? -2.55 : -2.2, grown ? -0.55 : -0.5, 0.86, ornate)
    garden(m, grown ? -1.62 : -1.18, grown ? 2.17 : 2.08, grown ? -0.5 : -0.42, ornate)
    choppingBlock(m, -0.93, 1.02)
    barrel(m, 1.3, 0, 0.98, 0.72)
    if (grown) {
      const ring: [number, number][] = [
        [0.95, 3.5],
        [2.62, 2.42],
        [3.52, 0.3],
        [2.92, -2.12],
        [1.12, -3.45],
        [-1.12, -3.45],
        [-2.92, -2.12],
        [-3.52, 0.3],
        [-2.62, 2.42],
        [-0.95, 3.5],
      ]
      for (let i = 0; i < ring.length - 1; i++) {
        curtain(m, ring[i], ring[i + 1], ornate, i)
        const [x, z] = ring[i]
        if (i < 2) continue
        // Buttressed corner with a stone cap.
        m.at(x, 0, z, 0, () => {
          drum(m, 0.34, 0.26, -0.75, 2.05, pale, 8, 0.5)
          m.cylinder(0, 1.3, 0, 0.32, 0.32, 0.07, trim, 8, Skin.Plaster)
          m.cylinder(0, 1.37, 0, 0.29, 0.03, 0.26, slate(side), 8, Skin.Slate, 0.85, false)
        })
      }
      gatehouse(m, gate, side, ornate)
      turret(m, 2.55, 2.36, 0.46, 2.3, 1.22, side, ornate)
      turret(m, -1.4, 0.32, 0.45, 5.02, 1.56, side, ornate)
      hall(m, 1.72, -1.02, side, ornate)
      m.at(-0.3, 0, -0.76, -0.045, () => cloth(m, -0.42, 3.12, 1.11, 0.36, 0.62, side))
      weapons(m, -0.98, 2.98, Math.PI + 0.45)
      target(m, -2.62, 0.02, 1.2)
      crate(m, 2.55, 0, 0.42, 0.72)
      crate(m, 2.58, 0.27, 0.42, 0.5)
      barrel(m, 2.86, 0, 0.78, 0.8)
      barrel(m, 2.52, 0, 0.88, 0.66)
    } else {
      stakes(m, 0.255, tau - 0.255, 2.92, 28, ornate)
      palisadeGate(m, gate, side, ornate)
      byre(m, 1.3, -1.02, ornate)
      crate(m, 2.22, 0, 0.55, 0.66)
      barrel(m, 2.42, 0, 0.12, 0.8)
      m.at(1.42, 0, 2.18, 0.5, () => logs(m, 0, 0, 0, 5, 3, 0.5, 71))
    }
    hen(m, -0.86, 1.5, 0.8, 0xf6ead2, true)
    hen(m, 0.86, 1.72, -1.9, 0xb7652d)
    if (ornate) {
      hen(m, 1.02, 1.5, 2.5, 0xf6ead2, true)
      hen(m, -0.72, 1.74, -2.2, 0x5b4437)
      sack(m, 1.02, 0, 1.12, 0.9)
      if (grown) {
        sack(m, 2.24, 0, 0.52)
        sack(m, 2.33, 0, 0.72, 0.85)
        laundry(m, [-1.98, 0.9, -1.35], [-1.86, 0.9, -2.42])
      } else {
        sack(m, 2.0, 0, 0.32)
        laundry(m, [-2.42, 0.92, -1.3], [-1.45, 0.92, -2.32])
        for (const [x, z] of [
          [2.07, 0.6],
          [2.27, 0.52],
          [2.18, 0.68],
        ])
          m.blob(x, 0.27, z, 0.06, 0.055, 0.06, Clay)
      }
      // A bucket and drinking trough by the well.
      m.box(1.16, 0.12, 1.86, 0.5, 0.2, 0.23, Oak, Skin.Board, 0.7)
      m.box(1.16, 0.215, 1.86, 0.43, 0.02, 0.16, 0x4d7583)
      m.cylinder(1.5, 0, 1.98, 0.065, 0.085, 0.14, Oak, 8, Skin.Wood, 0.7, false)
      m.cylinder(1.5, 0.1, 1.98, 0.075, 0.075, 0.01, 0x4d7583, 8)
    }
  })
  return m
}
