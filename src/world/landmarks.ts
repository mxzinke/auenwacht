import { Kit, radial, type Vec } from './kit'
import {
  HouseKit,
  arch,
  barrel,
  cart,
  chimney,
  crate,
  door,
  flowers,
  lantern,
  planter,
  timber,
  well,
  windowBox,
} from './details'
import {
  Bark,
  Clay,
  Cream,
  Dark,
  Gold,
  Ink,
  Leaf,
  Metal,
  Oak,
  Plaster,
  Shale,
  Stone,
  Straw,
  Wood,
  banner,
  tint,
} from './palette'
import { Skin } from './materials'
import { Random, tau } from './random'

export type LandmarkKind = 'abbey' | 'ruin' | 'hamlet' | 'camp' | 'port' | 'quarry' | 'shrine'

const pale = 0xd9ccb0,
  trim = 0xe9dbbd,
  footing = 0x958a7a,
  Rope = 0xb99a62,
  Madder = 0xb0382a,
  Brick = 0xc08463,
  Moss = 0x71813f,
  Azure = tint(banner(0), 1.25)
/** Metres covered by one atlas cell: a stone course is then 16cm everywhere. */
const span = 1.6
type Paint = number | ((side: number, row: number) => number)
type Surface = (along: number, y: number, off: number) => Vec

// ---------------------------------------------------------------- masonry

/** A regular polygon raised through [apothem, height] rings. Side 0 always
 * looks towards +Z. Courses keep their true size however wide a side is. */
function tiers(
  m: Kit,
  x: number,
  z: number,
  n: number,
  rings: [number, number][],
  paint: Paint,
  skin = Skin.Plain,
  lip = 0,
  skip: (side: number, row: number) => boolean = () => false
) {
  const spread = 1 / Math.cos(Math.PI / n),
    wide = 2 * Math.tan(Math.PI / n)
  for (let j = 0; j + 1 < rings.length; j++) {
    const [r0, y0] = rings[j],
      [r1, y1] = rings[j + 1]
    const rise = Math.min(1, Math.hypot(r1 - r0, y1 - y0) / span)
    const a = Math.min(0.5, ((r0 + lip) * wide) / span / 2),
      b = Math.min(0.5, (r1 * wide) / span / 2)
    for (let i = 0; i < n; i++) {
      if (skip(i, j)) continue
      const at = (r: number, y: number, k: number) => radial(x, y, z, r * spread, ((i + k) * tau) / n)
      m.face(
        [at(r0 + lip, y0, -0.5), at(r0 + lip, y0, 0.5), at(r1, y1, 0.5), at(r1, y1, -0.5)],
        typeof paint === 'number' ? tint(paint, 1 + 0.035 * Math.sin(i * 5 + j * 3)) : paint(i, j),
        skin,
        [
          [0.5 - a, 1],
          [0.5 + a, 1],
          [0.5 + b, 1 - rise],
          [0.5 - b, 1 - rise],
        ],
        j === 0 ? [0.76, 0.76, 1, 1] : undefined
      )
    }
  }
}
function lid(m: Kit, x: number, y: number, z: number, r: number, n: number, color: number, skin = Skin.Plain) {
  const s = r / Math.cos(Math.PI / n)
  for (let i = 0; i < n; i++)
    m.tri(
      [x, y, z],
      radial(x, y, z, s, ((i - 0.5) * tau) / n),
      radial(x, y, z, s, ((i + 0.5) * tau) / n),
      color,
      skin
    )
}

/** Block of coursed stone. Unlike a plain box its joints do not shrink with
 * the block, so piers, stumps and gable steps all belong to one mason. */
function block(m: Kit, x: number, y: number, z: number, w: number, h: number, d: number, color: number, ao = 1) {
  const v = 1 - Math.min(1, h / span)
  m.at(x, y - h / 2, z, 0, () => {
    for (let j = 0; j < 4; j++) {
      const l = j % 2 ? d : w,
        f = (j % 2 ? w : d) / 2,
        k = Math.min(1, l / span),
        u = (1 - k) * (0.5 + 0.5 * Math.sin(x * 9 + z * 5 + j * 2))
      m.at(0, 0, 0, (j * tau) / 4, () =>
        m.face(
          [
            [-l / 2, 0, f],
            [l / 2, 0, f],
            [l / 2, h, f],
            [-l / 2, h, f],
          ],
          color,
          Skin.Stone,
          [
            [u, 1],
            [u + k, 1],
            [u + k, v],
            [u, v],
          ],
          [ao, ao, 1, 1]
        )
      )
    }
    m.quad(
      [-w / 2, h, d / 2],
      [w / 2, h, d / 2],
      [w / 2, h, -d / 2],
      [-w / 2, h, -d / 2],
      tint(color, 1.05),
      Skin.Rock
    )
  })
}

/** Alternating long and short dressed stones on the four corners of a block. */
function quoins(m: Kit, w: number, d: number, y0: number, y1: number, color = trim) {
  const n = Math.max(2, Math.round((y1 - y0) / 0.24)),
    h = (y1 - y0) / n
  for (let i = 0; i < n; i++)
    for (const s of [-1, 1])
      for (const t of [-1, 1]) {
        const a = i % 2 ? 0.27 : 0.17,
          b = i % 2 ? 0.17 : 0.27
        m.box(
          s * (w / 2 + 0.022 - a / 2),
          y0 + (i + 0.5) * h,
          t * (d / 2 + 0.022 - b / 2),
          a,
          h - 0.022,
          b,
          tint(color, 0.94 + 0.07 * Math.sin(i * 7 + s + t * 2)),
          Skin.Plaster
        )
      }
}

/** Ring wall of narrow stone columns. Every column may end at its own course,
 * which leaves honest broken edges and a visible wall thickness. */
function ringWall(
  m: Kit,
  n: number,
  radius: (y: number) => number,
  thick: number,
  top: (i: number) => number,
  bottom: (i: number) => number,
  paint: (i: number, y: number) => number
) {
  for (let i = 0; i < n; i++) {
    const a = ((i - 0.5) * tau) / n,
      b = ((i + 0.5) * tau) / n
    const hi = top(i),
      lo = bottom(i),
      u = (i % 5) * 0.2
    const out = (t: number, y: number) => radial(0, y, 0, radius(y), t)
    const inn = (t: number, y: number) => radial(0, y, 0, radius(y) - thick, t)
    for (let y = lo; y < hi - 0.01; y += 0.8) {
      const e = Math.min(hi, y + 0.8),
        v = 0.5 * (Math.round((y - lo) / 0.8) % 2)
      const uvs: [number, number][] = [
        [u, 1 - v],
        [u + 0.2, 1 - v],
        [u + 0.2, 1 - v - (e - y) / span],
        [u, 1 - v - (e - y) / span],
      ]
      const c = paint(i, y)
      m.face([out(a, y), out(b, y), out(b, e), out(a, e)], c, Skin.Stone, uvs, y < 0 ? [0.6, 0.6, 1, 1] : undefined)
      if (y > -0.1) m.face([inn(b, y), inn(a, y), inn(a, e), inn(b, e)], tint(c, 0.72), Skin.Stone, uvs)
    }
    m.quad(out(a, hi), out(b, hi), inn(b, hi), inn(a, hi), tint(paint(i, hi), 1.06), Skin.Rock)
    for (const s of [-1, 1]) {
      const next = top((i + s + n) % n),
        t = s < 0 ? a : b
      if (next < hi - 0.01)
        m.quad(inn(t, next), out(t, next), out(t, hi), inn(t, hi), tint(paint(i, hi), 0.9), Skin.Rock)
    }
  }
}

// ------------------------------------------------------------------ roofs

interface Pitch {
  w: number
  d: number
  h: number
  color: number
  skin?: Skin
  wall?: number
  wallSkin?: Skin
  /** Stone verge instead of timber barge boards. */
  coped?: boolean
  over?: number
  verge?: number
  rich: boolean
}
/** Pitched roof with its gable towards +Z. Tile courses overlap for real, so
 * the low sun picks out the rows. The eaves kick up slightly. */
function pitch(m: Kit, x: number, y: number, z: number, yaw: number, p: Pitch) {
  const { w, d, h, color, skin = Skin.Tile, wall = Plaster, wallSkin = Skin.Plaster, coped, rich } = p
  const over = p.over ?? 0.2,
    verge = coped ? 0 : (p.verge ?? 0.14)
  const half = w / 2,
    end = d / 2 + verge,
    rows = rich ? 5 : 2,
    cols = Math.max(1, Math.round((end * 2) / 1.5))
  const slope = (t: number): [number, number] =>
    t <= 0 ? [half + over, (-over * 0.62 * h) / half] : [half * (1 - t), h * t]
  m.at(x, y, z, yaw, () => {
    for (const s of [-1, 1]) {
      for (let j = 0; j < rows; j++) {
        // Each course reaches below the one underneath, so no daylight shows.
        const [xo, yo] = slope(j ? (j - 0.22) / rows : 0),
          [xi, yi] = slope((j + 1) / rows)
        for (let i = 0; i < cols; i++) {
          const a = s * (end - (i / cols) * end * 2),
            b = s * (end - ((i + 1) / cols) * end * 2)
          const lift = rich ? 0.08 : 0.055
          m.face(
            [
              [s * xo, yo + lift, a],
              [s * xo, yo + lift, b],
              [s * xi, yi + 0.05, b],
              [s * xi, yi + 0.05, a],
            ],
            tint(color, 1 + 0.05 * Math.sin(i * 7 + j * 4.3 + s)),
            skin,
            [
              [0, 1 - j / rows],
              [1, 1 - j / rows],
              [1, 1 - (j + 1) / rows],
              [0, 1 - (j + 1) / rows],
            ],
            j === 0 ? [0.82, 0.82, 1, 1] : undefined
          )
        }
      }
      const [ex, ey] = slope(0)
      m.beam([s * ex, ey, -end], [s * ex, ey, end], 0.075, Dark, 0.085)
      for (const t of [-1, 1]) {
        const q = t * (coped ? d / 2 - 0.02 : end)
        if (coped) m.beam([s * (half + 0.05), 0.03, q], [0, h + 0.1, q], 0.17, trim, 0.15, Skin.Plaster)
        else m.beam([s * ex, ey + 0.02, q], [0, h + 0.03, q], 0.07, Wood, 0.13)
        if (coped) m.box(s * (half + 0.03), -0.03, q, 0.25, 0.2, 0.22, trim, Skin.Plaster)
      }
    }
    for (const t of [-1, 1]) {
      const q = (t * d) / 2
      m.tri([-half * t, 0, q], [half * t, 0, q], [0, h, q], wall, wallSkin, [0.9, 0.9, 0.78])
    }
    const n = rich ? Math.round(end / 0.13) : 1
    for (let i = 0; i < n; i++) {
      const l = (end * 2) / n
      m.box(0, h + 0.065 + (i % 2) * 0.014, (i + 0.5) * l - end, 0.15, 0.085, l * 0.97, tint(color, 0.93))
    }
  })
}

/** Half-timbered storey. Timbers stand proud of the plaster on all sides. */
function framed(m: Kit, y: number, w: number, h: number, d: number, infill: number, rich: boolean, beam = Wood) {
  m.box(0, y + h / 2, 0, w, h, d, infill, Skin.Plaster, 0.8)
  for (let j = 0; j < 4; j++) {
    const l = j % 2 ? d : w,
      f = (j % 2 ? w : d) / 2 + 0.018
    m.at(0, 0, 0, (j * tau) / 4, () => {
      m.box(0, y + 0.05, f, l + 0.12, 0.11, 0.1, tint(beam, 0.8), Skin.Wood)
      m.box(0, y + h - 0.05, f, l + 0.12, 0.1, 0.1, tint(beam, 0.8), Skin.Wood)
      for (const s of [-1, 1]) {
        m.box(s * (l / 2 - 0.03), y + h / 2, f, 0.11, h, 0.09, beam, Skin.Wood)
        m.beam([s * (l / 2 - 0.05), y + h * 0.36, f], [s * l * 0.27, y + 0.08, f], 0.066, beam)
        if (rich) {
          m.beam([s * (l / 2 - 0.05), y + h * 0.62, f], [s * l * 0.27, y + h - 0.08, f], 0.06, beam)
          m.box(s * l * 0.25, y + h / 2, f, 0.07, h - 0.1, 0.075, beam, Skin.Wood)
        }
      }
    })
  }
}

// ----------------------------------------------------------- props and life

/** Small hanging arms, a gold lozenge on the colour of the holder. */
function drape(m: Kit, x: number, y: number, z: number, w: number, h: number, color = banner(0)) {
  m.at(x, y, z, 0, () => {
    m.box(0, 0, 0, w * 1.3, 0.04, 0.04, Gold)
    m.quad([-w / 2, -h, 0.02], [w / 2, -h, 0.02], [w / 2, 0, 0], [-w / 2, 0, 0], color, Skin.Fabric)
    for (const s of [-1, 1]) {
      m.tri([(s * w) / 2, -h, 0.02], [(s * w) / 4, -h - w * 0.36, 0.02], [0, -h, 0.02], color)
      m.box(s * (w / 2 - 0.035), -h / 2, 0.024, 0.02, h, 0.014, Gold)
    }
    const c = -h * 0.48,
      r = w * 0.25
    m.quad([0, c - r * 1.4, 0.034], [r, c, 0.034], [0, c + r * 1.4, 0.034], [-r, c, 0.034], 0xffd883)
  })
}
/** The living pennant of the realm on a mast that starts at the given foot. */
function pennant(m: HouseKit, x: number, y: number, z: number, mast: number, size: number) {
  if (mast > 0) m.cylinder(x, y, z, 0.062, 0.046, mast + 0.05, Oak, 7, Skin.Wood, 0.7, false)
  m.flag(x, y + mast, z, size, 0)
}
function sacks(m: Kit, x: number, y: number, z: number, n: number) {
  for (let i = 0; i < n; i++) {
    const row = i < 3 ? 0 : 1,
      a = x + (i % 3) * 0.25 + row * 0.12,
      b = z + (i % 2) * 0.1
    m.blob(a, y + 0.13 + row * 0.22, b, 0.15, 0.17, 0.13, tint(Cream, 0.84 + (i % 3) * 0.07), 0.58, 0.05, Skin.Fabric)
    m.cylinder(a, y + 0.27 + row * 0.22, b, 0.03, 0.06, 0.07, 0xd3b987, 5)
  }
}
function bale(m: Kit, x: number, y: number, z: number, s = 1, color = Cream) {
  m.box(x, y + 0.16 * s, z, 0.46 * s, 0.32 * s, 0.34 * s, color, Skin.Fabric, 0.72)
  for (const i of [-1, 1]) m.box(x + i * 0.13 * s, y + 0.16 * s, z, 0.03 * s, 0.34 * s, 0.36 * s, Rope)
}
function ashlar(m: Kit, x: number, y: number, z: number, yaw: number, rows: number, color = pale) {
  m.at(x, y, z, yaw, () => {
    for (let j = 0; j < rows; j++)
      for (let i = 0; i < rows - j; i++)
        m.box(
          (i - (rows - j - 1) / 2) * 0.42,
          0.02 + j * 0.24,
          Math.sin(i * 5 + j * 3) * 0.03,
          0.39,
          0.23,
          0.3,
          tint(color, 0.96 + 0.06 * Math.sin(i * 4 + j)),
          Skin.Rock,
          0.8
        )
  })
}
function ladder(m: Kit, a: Vec, b: Vec, w = 0.3) {
  const dx = b[0] - a[0],
    dz = b[2] - a[2],
    l = Math.hypot(dx, dz) || 1,
    s: Vec = [((dz / l) * w) / 2, 0, ((-dx / l) * w) / 2]
  const at = (t: number, k: number): Vec => [
    a[0] + dx * t + s[0] * k,
    a[1] + (b[1] - a[1]) * t,
    a[2] + dz * t + s[2] * k,
  ]
  const n = Math.round(Math.hypot(l, b[1] - a[1]) / 0.23)
  for (const k of [-1, 1]) m.beam(at(0, k), at(1, k), 0.05, Oak)
  for (let i = 1; i < n; i++) m.beam(at(i / n, -1.1), at(i / n, 1.1), 0.034, Wood)
}
function tuft(m: Kit, x: number, z: number, s: number, seed: number, y = -0.08) {
  const r = new Random(seed * 977 + 5)
  for (let i = 0; i < 6; i++) {
    const a = i * 1.05 + r.n(-0.3, 0.3),
      l = s * r.n(0.7, 1.2)
    const c = Math.cos(a) * 0.045,
      q = Math.sin(a) * 0.045
    m.tri(
      [x - c, y, z + q],
      [x + c, y, z - q],
      [x + Math.sin(a) * l * 0.55, y + l, z + Math.cos(a) * l * 0.55],
      tint(0x87a042, r.n(0.75, 1.15)),
      Skin.Plain,
      [0.5, 0.5, 1.15]
    )
  }
}
/** Ivy on any surface: leaves near the wall with a few heavier cushions. */
function ivy(m: Kit, wall: Surface, u: number, y0: number, y1: number, seed: number, dense: number, sway = 0.2) {
  const r = new Random(seed),
    n = Math.max(2, Math.round(((y1 - y0) / 0.15) * dense))
  for (let i = 0; i < n; i++) {
    const t = i / n,
      y = y0 + (y1 - y0) * t,
      p = u + Math.sin(t * 7 + seed) * sway * 0.5
    if (i % 3 === 0) {
      const [x, h, z] = wall(p, y, 0.015),
        s = 0.21 - t * 0.09
      m.blob(x, h, z, s, s * 1.2, s, tint(Leaf, r.n(0.8, 1.15)), 0.5, 0.2, Skin.Leaves)
    }
    for (let l = 0; l < 3; l++) {
      const a = p + r.n(-sway, sway) * (1.15 - t),
        b = y + r.n(-0.09, 0.12),
        s = r.n(0.06, 0.115)
      m.quad(
        wall(a, b - s * 1.3, 0.13),
        wall(a + s, b, 0.07),
        wall(a, b + s, 0.03),
        wall(a - s, b, 0.07),
        tint(0x6d8f36, r.n(0.7, 1.25)),
        Skin.Leaves,
        [1.15, 0.95, 0.7, 0.95]
      )
    }
  }
}
function crown(m: Kit, x: number, y: number, z: number, s: number, seed: number, n: number, color = 0x7c9c40) {
  const r = new Random(seed)
  for (let i = 0; i < n; i++) {
    const t = i / n,
      a = i * 2.4,
      q = Math.sqrt(1 - t) * s * 0.86,
      k = s * r.n(0.36, 0.54) * (n < 10 ? 1.32 : 1)
    m.blob(
      x + Math.sin(a) * q,
      y + (t - 0.4) * s * 1.2,
      z + Math.cos(a) * q,
      k,
      k * 0.86,
      k,
      tint(color, 0.72 + t * 0.42 + (i % 3) * 0.08),
      0.46,
      0.2,
      Skin.Leaves
    )
  }
}
/** Stall with a striped cloth and, once supplied, a full counter. */
function stall(
  m: Kit,
  x: number,
  z: number,
  yaw: number,
  color: number,
  w: number,
  stocked: boolean,
  rich: boolean,
  y = 0
) {
  m.at(x, y, z, yaw, () => {
    const n = rich ? 7 : 5,
      back = 1.52,
      front = 1.2
    for (const s of [-1, 1]) {
      m.beam([(s * w) / 2, -0.3, -0.36], [(s * w) / 2, back, -0.36], 0.065, Wood)
      m.beam([(s * w) / 2, -0.3, 0.44], [(s * w) / 2, front, 0.44], 0.06, Wood)
      m.beam([(s * w) / 2, back, -0.4], [(s * w) / 2, front, 0.5], 0.05, Oak)
    }
    for (let i = 0; i < n; i++) {
      const a = (i / n - 0.5) * w * 1.1,
        b = a + (w * 1.1) / n,
        c = i % 2 ? Cream : color
      m.quad([a, 1.32, 0.12], [b, 1.32, 0.12], [b, back + 0.04, -0.44], [a, back + 0.04, -0.44], c, Skin.Fabric)
      m.quad([a, front, 0.56], [b, front, 0.56], [b, 1.32, 0.12], [a, 1.32, 0.12], c, Skin.Fabric)
      m.quad([a, front - 0.1, 0.57], [b, front - 0.1, 0.57], [b, front, 0.56], [a, front, 0.56], tint(c, 0.9))
      m.tri([a, front - 0.1, 0.57], [(a + b) / 2, front - 0.17, 0.57], [b, front - 0.1, 0.57], tint(c, 0.9))
    }
    m.box(0, 0.29, 0.12, w * 0.94, 0.56, 0.48, Oak, Skin.Board, 0.62)
    m.box(0, 0.58, 0.12, w, 0.045, 0.56, tint(Oak, 1.2), Skin.Wood)
    if (!stocked) return
    const k = Math.round(w / 0.32)
    for (let i = 0; i < k; i++) {
      const c = ((i + 0.5) / k - 0.5) * w * 0.94
      m.box(c, 0.635, 0.13, 0.28, 0.07, 0.42, Wood)
      for (let j = 0; j < (rich ? 6 : 3); j++)
        m.blob(
          c - 0.06 + (j % 2) * 0.12,
          0.7,
          (rich ? 0 : 0.03) + Math.floor(j / 2) * 0.125,
          0.068,
          0.066,
          0.066,
          [0xc43821, 0xf0b23a, 0x86a02c, 0x9b4026][i % 4]
        )
    }
  })
}
function campfire(m: HouseKit, x: number, z: number, rich: boolean) {
  m.at(x, 0, z, 0, () => {
    m.cylinder(0, -0.2, 0, 0.44, 0.4, 0.235, 0x4a4038, 10, Skin.Rock, 0.6)
    for (let i = 0; i < 9; i++) {
      const [a, , b] = radial(0, 0, 0, 0.39, (i * tau) / 9)
      m.blob(a, 0.055, b, 0.115, 0.1, 0.105, tint(Stone, 0.72 + (i % 3) * 0.13), 0.6, 0.18, Skin.Rock)
    }
    for (let i = 0; i < 5; i++) {
      const a = (i * tau) / 5
      m.beam(radial(0, 0.06, 0, 0.3, a), radial(0, 0.34, 0, 0.03, a + 0.4), 0.075, i % 2 ? Bark : 0x3a2a22)
    }
    // The flames use the pane skin: they glow together with lit windows.
    for (let i = 0; i < 6; i++) {
      const a = (i * tau) / 6,
        t: Vec = [Math.sin(a * 2) * 0.05, 0.5 + 0.16 * Math.sin(i * 4), Math.cos(a) * 0.05]
      m.tri(
        radial(0, 0.09, 0, 0.18, a - 0.6),
        radial(0, 0.09, 0, 0.18, a + 0.6),
        t,
        i % 2 ? 0xffb63a : 0xf0671f,
        Skin.Glass
      )
    }
    m.lamp(0, 0.34, 0)
    m.smoke.push(m.world([0, 0.62, 0]))
    for (let i = 0; i < 3; i++) m.beam(radial(0, -0.15, 0, 0.55, i * 2.094), [0, 1.17, 0], 0.045, Wood)
    m.beam([0, 1.13, 0], [0, 0.8, 0], 0.02, Ink)
    tiers(
      m,
      0,
      0,
      8,
      [
        [0.09, 0.58],
        [0.16, 0.67],
        [0.13, 0.81],
        [0.155, 0.84],
      ],
      0x37363a
    )
    if (rich) lid(m, 0, 0.8, 0, 0.13, 8, 0x8d5a2b)
  })
}
/** Four-sided hanging hook with an optional load beneath it. */
function hook(m: Kit, top: Vec, y: number) {
  const [x, , z] = top
  m.beam(top, [x, y + 0.12, z], 0.028, Rope)
  m.box(x, y + 0.13, z, 0.1, 0.14, 0.08, Wood)
  m.beam([x, y + 0.08, z], [x + 0.06, y, z], 0.026, Metal)
  m.beam([x + 0.06, y, z], [x - 0.03, y - 0.05, z], 0.026, Metal)
}
function slings(m: Kit, x: number, y: number, z: number, w: number, d: number, h: number) {
  for (const s of [-1, 1]) for (const t of [-1, 1]) m.beam([x, y, z], [x + s * w, y - h, z + t * d], 0.022, Rope)
}

// ------------------------------------------------------------------ abbey

/** Cross of three gilt or stone bars, standing on y. */
function cross(m: Kit, x: number, y: number, z: number, s: number, color = Gold) {
  m.box(x, y + 0.25 * s, z, 0.075 * s, 0.52 * s, 0.075 * s, color)
  m.box(x, y + 0.33 * s, z, 0.3 * s, 0.075 * s, 0.07 * s, color)
}
function abbey(m: HouseKit, claimed: boolean, rich: boolean) {
  const wall = 0xe6d8bb,
    tile = 0xb8482a
  // Churchyard terrace: buried at the back, a low retaining wall in front.
  m.box(0.17, -0.33, -0.12, 4.15, 0.78, 3.5, footing, Skin.Stone, 0.55)
  m.box(0.17, 0.05, -0.12, 4.22, 0.06, 3.57, 0xc6b693, Skin.Rock)
  for (let i = 0; i < 2; i++) m.box(0.3, -0.1 - i * 0.14, 1.78 + i * 0.2, 1.25, 0.32, 0.26, pale, Skin.Rock, 0.8)
  m.at(0.3, 0, 0, 0, () => {
    // Nave, buttresses and round-headed lights.
    m.box(0, 0.94, -0.1, 1.84, 1.92, 2.8, wall, Skin.Stone, 0.72)
    block(m, 0, 0.16, -0.1, 1.98, 0.26, 2.94, Stone, 0.7)
    m.box(0, 1.84, -0.1, 1.96, 0.1, 2.9, trim, Skin.Plaster)
    pitch(m, 0, 1.9, -0.1, 0, {
      w: 1.88,
      d: 2.86,
      h: 1.4,
      color: tile,
      wall,
      wallSkin: Skin.Stone,
      coped: true,
      rich,
    })
    if (rich) m.at(0, 0, -0.1, 0, () => quoins(m, 1.84, 2.8, 0.3, 1.78))
    for (const s of [-1, 1])
      for (const z of [-1.28, -0.5]) {
        if (s > 0) continue
        block(m, -1.02, 0.6, z, 0.26, 1.34, 0.24, pale, 0.66)
        m.quad(
          [-1.15, 1.26, z - 0.13],
          [-1.15, 1.26, z + 0.13],
          [-0.91, 1.6, z + 0.13],
          [-0.91, 1.6, z - 0.13],
          tile,
          Skin.Tile
        )
        m.at(-0.92, 0, z + 0.39, -tau / 4, () => windowBox(m, 0, 1.02, 0.005, 0.2, 0.5, 0, true))
      }
    // Clerestory over the cloister roof.
    for (const z of rich ? [-1.0, -0.2, 0.6] : [-0.2])
      m.at(0.92, 0, z, tau / 4, () => {
        m.box(0, 1.68, 0.01, 0.2, 0.16, 0.04, 0x30414d, Skin.Glass)
        m.box(0, 1.77, 0.03, 0.28, 0.04, 0.07, trim)
      })
    // Apse with its own half cone.
    tiers(
      m,
      0,
      -1.42,
      12,
      [
        [0.82, -0.6],
        [0.78, 0.28],
        [0.7, 0.3],
        [0.7, 1.46],
        [0.78, 1.5],
        [0.78, 1.58],
      ],
      (_, j) => (j === 1 || j === 3 ? trim : wall),
      Skin.Stone,
      0,
      i => i < 3 || i > 9
    )
    tiers(
      m,
      0,
      -1.42,
      12,
      [
        [0.86, 1.56],
        [0.45, 2.03],
        [0.02, 2.44],
      ],
      tile,
      Skin.Tile,
      rich ? 0.02 : 0,
      i => i < 3 || i > 9
    )
    for (const i of rich ? [4, 6, 8] : [6])
      m.at(0, 0, -1.42, (i * tau) / 12, () => windowBox(m, 0, 0.84, 0.7, 0.17, 0.42, 0, true))
    // West front: recessed portal, rose window and a stone cross.
    const f = 1.3
    door(m, 0, 0.08, f + 0.075, 0.54, 0.86, claimed ? 0x3d6479 : 0x7a4b2c)
    for (let i = 0; i < 2; i++) {
      const r = 0.31 + i * 0.12
      arch(m, 0, 0.92, f + 0.07 + i * 0.045, r, 0.115, 0.2 - i * 0.04, 9 + i * 2, i ? pale : trim)
      for (const s of [-1, 1]) {
        m.cylinder(s * (r + 0.055), 0.08, f + 0.09 + i * 0.045, 0.05, 0.045, 0.8, i ? trim : Stone, 7)
        m.box(s * (r + 0.055), 0.9, f + 0.09 + i * 0.045, 0.13, 0.08, 0.14, trim)
      }
    }
    for (let i = 0; i < 8; i++)
      m.tri(
        [0, 0.93, f + 0.1],
        [Math.cos((i * Math.PI) / 8) * 0.32, 0.93 + Math.sin((i * Math.PI) / 8) * 0.32, f + 0.1],
        [Math.cos(((i + 1) * Math.PI) / 8) * 0.32, 0.93 + Math.sin(((i + 1) * Math.PI) / 8) * 0.32, f + 0.1],
        [0xcda75b, 0xb0793f][i % 2]
      )
    m.at(0, 2.05, f + 0.05, 0, () => {
      const n = rich ? 14 : 10
      for (let i = 0; i < n; i++) {
        const p = (a: number, r: number, z = 0): Vec => [Math.sin((a * tau) / n) * r, Math.cos((a * tau) / n) * r, z]
        m.tri([0, 0, 0], p(i + 1, 0.29), p(i, 0.29), rich && i % 2 ? 0x4a3b4d : 0x30414d, Skin.Glass)
        m.beam(p(i - 0.02, 0.32, 0.01), p(i + 1.02, 0.32, 0.01), 0.1, i % 2 ? trim : pale, 0.12, Skin.Plaster)
        if (i % 2 === 0) m.beam([0, 0, 0.02], p(i, 0.29, 0.02), 0.026, trim)
      }
      m.blob(0, 0, 0.03, 0.065, 0.065, 0.03, trim)
      m.lamp(0, 0, 0.12)
    })
    cross(m, 0, 3.36, f - 0.04, 0.82, trim)
    lantern(m, 0.63, 1.06, f + 0.16)
    if (claimed) for (const s of rich ? [-1, 1] : [1]) drape(m, s * 0.66, 1.72, f + 0.12, 0.27, 0.5)
  })
  // Campanile. The bell hangs in a genuinely open belfry.
  m.at(-1.17, 0, 0.72, 0, () => {
    const r = 0.5
    tiers(
      m,
      0,
      0,
      4,
      [
        [r + 0.11, -0.65],
        [r + 0.08, 0.36],
        [r, 0.42],
        [r, 1.8],
      ],
      pale,
      Skin.Stone
    )
    tiers(
      m,
      0,
      0,
      4,
      [
        [r, 1.8],
        [r - 0.03, 3.02],
      ],
      wall,
      Skin.Stone
    )
    m.box(0, 1.8, 0, r * 2 + 0.1, 0.1, r * 2 + 0.1, trim, Skin.Plaster)
    m.box(0, 3.03, 0, r * 2 + 0.12, 0.11, r * 2 + 0.12, trim, Skin.Plaster)
    if (rich) quoins(m, r * 2 - 0.02, r * 2 - 0.02, 0.46, 2.94)
    for (let i = 0; i < 4; i++)
      m.at(0, 0, 0, (i * tau) / 4, () => {
        block(m, 0.36, 3.42, 0.36, 0.23, 0.68, 0.23, wall, 0.85)
        arch(m, 0, 3.48, 0.4, 0.25, 0.105, 0.17, 7, trim)
        if (i !== 1) {
          m.box(0, 2.43, r - 0.01, 0.12, 0.42, 0.05, Ink)
          m.box(0, 2.67, r, 0.24, 0.07, 0.08, trim)
        }
        if (i === 0 || i === 3) windowBox(m, 0, 1.18, r + 0.01, 0.19, 0.42, 0, true)
      })
    block(m, 0, 3.84, 0, r * 2 + 0.02, 0.16, r * 2 + 0.02, wall)
    m.box(0, 3.95, 0, r * 2 + 0.16, 0.08, r * 2 + 0.16, trim, Skin.Plaster)
    m.box(0, 3.67, 0, 0.8, 0.07, 0.07, Dark, Skin.Wood)
    tiers(
      m,
      0,
      0,
      10,
      [
        [0.17, 3.2],
        [0.115, 3.32],
        [0.1, 3.5],
        [0.03, 3.6],
      ],
      0xd19a3e
    )
    m.blob(0, 3.19, 0, 0.04, 0.05, 0.04, Metal)
    // Swept red tile helm.
    tiers(
      m,
      0,
      0,
      4,
      rich
        ? [
            [0.7, 3.95],
            [0.54, 4.14],
            [0.42, 4.42],
            [0.31, 4.72],
            [0.2, 5.02],
            [0.1, 5.3],
            [0.02, 5.52],
          ]
        : [
            [0.7, 3.95],
            [0.5, 4.2],
            [0.02, 5.52],
          ],
      tint(tile, 1.08),
      Skin.Tile,
      rich ? 0.022 : 0
    )
    for (let i = 0; i < 4; i++)
      m.at(0, 0, 0, (i * tau) / 4 + tau / 8, () => {
        m.beam([0, 4.2, 0.72], [0, 5.5, 0.02], 0.06, tint(tile, 0.86), 0.06, Skin.Plain)
        m.beam([0, 3.96, 0.99], [0, 4.2, 0.72], 0.06, tint(tile, 0.86), 0.06, Skin.Plain)
      })
    m.blob(0, 5.55, 0, 0.075, 0.09, 0.075, Gold)
    if (claimed) pennant(m, 0, 5.55, 0, 0, 0.82)
    else cross(m, 0, 5.6, 0, 0.95)
  })
  // Cloister walk along the sunny side.
  m.at(1.23, 0, -0.2, tau / 4, () => {
    const n = 4,
      pitchX = 0.56
    for (let i = 0; i <= n; i++) {
      const x = (i - n / 2) * pitchX
      m.box(x, 0.24, 0.75, 0.16, 0.36, 0.17, pale, Skin.Rock)
      m.cylinder(x, 0.42, 0.75, 0.052, 0.046, 0.42, trim, 8)
      m.box(x, 0.86, 0.75, 0.16, 0.08, 0.16, trim)
      if (i === n) continue
      arch(m, x + pitchX / 2, 0.9, 0.75, 0.2, 0.09, 0.15, 7, trim)
      block(m, x + pitchX / 2, 0.24, 0.75, pitchX, 0.34, 0.11, wall)
    }
    block(m, 0, 1.2, 0.75, n * pitchX + 0.2, 0.1, 0.17, wall)
    const l = n * pitchX * 0.5 + 0.2
    for (let i = 0; i < 2; i++)
      m.quad(
        [(i - 1) * l, 1.22, 0.95],
        [i * l, 1.22, 0.95],
        [i * l, 1.62, 0],
        [(i - 1) * l, 1.62, 0],
        tint(tile, 0.94 + i * 0.05),
        Skin.Tile
      )
    m.beam([-l, 1.2, 0.95], [l, 1.2, 0.95], 0.07, Dark)
    for (const s of [-1, 1]) m.beam([s * l, 1.21, 0.95], [s * l, 1.62, 0.02], 0.07, Wood)
    if (rich) planter(m, -0.28, 0.48, 0.92)
  })
  // Herb garden, headstones and the first supplies of a new patron.
  const graves: [number, number, number][] = [
    [-1.45, -0.62, 0.1],
    [-1.5, -1.25, -0.12],
    [-1.14, -1.66, 0.2],
  ]
  for (const [x, z, a] of rich ? graves : graves.slice(0, 2))
    m.at(x, 0.07, z, a, () => {
      m.box(0, 0.16, 0, 0.23, 0.34, 0.08, Stone, Skin.Rock, 0.7)
      m.box(0, 0.36, 0, 0.09, 0.15, 0.07, Stone)
      m.box(0, 0.37, 0, 0.22, 0.06, 0.07, Stone)
      m.blob(0, 0.01, 0.14, 0.17, 0.05, 0.13, Moss, 0.7)
    })
  if (rich) {
    flowers(m, -0.3, 0.07, 1.55, 7, 3)
    flowers(m, 1.62, 0.07, 1.4, 9, 12)
    ivy(m, (u, y, o) => [-0.62 - o, y, u], -1.42, 0.05, 1.3, 9, 0.8, 0.18)
    ivy(m, (u, y, o) => [u, y, 1.22 + o], -1.5, 0.1, 1.5, 6, 0.8, 0.15)
  }
  if (claimed) {
    m.at(1.22, 0.07, 1.36, 0.1, () => cart(m, 0, 0, 0, 0), 0.76)
    sacks(m, -0.72, 0.07, 1.42, rich ? 4 : 3)
    barrel(m, 2.02, 0.07, 1.02, 0.85)
  } else {
    m.box(1.45, 0.24, 1.34, 0.8, 0.07, 0.26, pale, Skin.Rock)
    for (const s of [-1, 1]) m.box(1.45 + s * 0.28, 0.13, 1.34, 0.12, 0.18, 0.22, Stone)
  }
}

// ------------------------------------------------------------------- ruin

function ruin(m: HouseKit, claimed: boolean, rich: boolean) {
  const n = 28,
    old = 0xaaa28c,
    fresh = 0xe0d2b2
  const radius = (y: number) => 1.36 + Math.max(0, 0.5 - y) * 0.16 - Math.max(0, y) * 0.018
  const decay = (i: number) => {
    const a = (i * tau) / n + 2.35
    const raw = 1.52 + 3.5 * Math.pow(0.5 + 0.5 * Math.cos(a), 1.5) + Math.sin(i * 12.9) * 0.24
    return Math.round(raw / 0.16) * 0.16
  }
  const top = (i: number) => (claimed ? 3.52 : decay(i))
  const portal = (i: number) => i < 2 || i > n - 2
  const paint = (i: number, y: number) =>
    claimed && y > decay(i) - 0.5
      ? tint(fresh, 0.97 + 0.05 * Math.sin(i * 9 + y * 4))
      : tint(old, 0.9 + 0.1 * Math.sin(i * 5.3 + y * 7))
  ringWall(m, n, radius, 0.33, top, i => (portal(i) ? 1.3 : -0.7), paint)
  lid(m, 0, 0.04, 0, 1.12, 14, 0x7c7251, Skin.Rock)
  // Heavy portal, older than the tower above it.
  arch(m, 0, 0.8, 1.2, 0.36, 0.33, 0.52, 9, claimed ? trim : 0xbcb299)
  for (const s of [-1, 1])
    for (let k = 0; k < 4; k++)
      m.box(
        s * (0.5 - (k % 2) * 0.02),
        k * 0.3 - 0.24,
        1.2,
        0.28 + (k % 2) * 0.05,
        0.29,
        0.5,
        tint(claimed ? pale : 0xbcb299, 0.95 + 0.06 * Math.sin(k * 5 + s)),
        Skin.Rock,
        0.8
      )
  m.box(0, -0.12, 1.42, 0.8, 0.26, 0.5, Stone, Skin.Rock)
  // Arrow slits in the surviving height.
  const slits: [number, number][] = [
    [-1.45, 2.05],
    [-2.7, 1.5],
    [-2.35, claimed ? 2.6 : 3.25],
    [2.4, 0.95],
  ]
  for (const [a, y] of slits)
    m.at(0, 0, 0, a, () => {
      m.box(0, y, radius(y) - 0.02, 0.1, 0.52, 0.07, claimed ? 0x30414d : Ink, claimed ? Skin.Glass : Skin.Plain)
      for (const s of [-1, 1]) {
        m.box(0, y + s * 0.31, radius(y), 0.34, 0.11, 0.1, pale, Skin.Rock)
        m.box(s * 0.12, y, radius(y) - 0.01, 0.1, 0.5, 0.08, pale, Skin.Rock)
      }
      if (claimed) m.lamp(0, y, radius(y) + 0.1)
    })
  // Two broken arms of the former curtain wall.
  const arms: [number, number, number, number][] = [
    [1.3, -0.35, 2.72, -0.95],
    [-1.32, 0.12, -2.5, 0.72],
  ]
  arms.forEach(([x0, z0, x1, z1], a) => {
    const l = Math.hypot(x1 - x0, z1 - z0),
      yaw = Math.atan2(z0 - z1, x1 - x0),
      parts = 5
    m.at(x0, 0, z0, yaw, () => {
      for (let i = 0; i < parts; i++) {
        const mend = claimed && a === 0
        const h = mend ? 1.36 : (a ? 1.18 : 1.72) * (1 - i / (parts + 0.6)) + 0.2 * Math.sin(i * 8.1 + a)
        const w = l / parts
        block(
          m,
          (i + 0.5) * w,
          h / 2 - 0.33,
          0,
          w + 0.004,
          h + 0.66,
          0.44 - (i % 2) * 0.035,
          mend ? tint(fresh, 0.94 + (i % 2) * 0.05) : tint(old, 0.9 + 0.09 * Math.sin(i * 4)),
          0.6
        )
        if (mend) m.box((i + 0.5) * w, h + 0.03, 0, w, 0.08, 0.52, trim, Skin.Rock)
        else m.blob((i + 0.5) * w, h, 0, w * 0.58, 0.075, 0.23, tint(Moss, 0.9 + 0.1 * i), 0.6, 0.2, Skin.Leaves)
      }
    })
  })
  // Fallen masonry, half swallowed by the grass.
  const rng = new Random(claimed ? 91 : 77)
  for (let i = 0; i < (claimed ? 4 : rich ? 15 : 9); i++) {
    const a = rng.n(0.35, 1.45),
      r = rng.n(1.75, 2.65),
      s = rng.n(0.15, 0.32)
    const [x, , z] = radial(0, 0, 0, r, a)
    const b = rng.n(0, tau)
    m.beam(
      [x - Math.sin(b) * s * 0.7, s * 0.15, z - Math.cos(b) * s * 0.7],
      [x + Math.sin(b) * s * 0.7, s * rng.n(0.3, 0.9), z + Math.cos(b) * s * 0.7],
      s,
      tint(old, rng.n(0.86, 1.12)),
      s * 0.9,
      Skin.Rock
    )
  }
  const wall: Surface = (u, y, o) => radial(0, y, 0, radius(y) + o, u / 1.36)
  const vines: [number, number][] = claimed
    ? [
        [-2.6, 1.9],
        [-1.05, 1.1],
      ]
    : [
        [-3.5, 4.3],
        [-2.9, 3.7],
        [-2.2, 3.1],
        [-1.45, 2.1],
        [0.98, 1.45],
        [1.7, 1.5],
        [3.6, 3.3],
      ]
  vines.forEach(([u, h], i) => ivy(m, wall, u, -0.05, h, 31 + i * 7, rich ? 1 : 0.55, 0.27))
  for (let i = 0; i < (rich ? 14 : 6); i++) {
    const [x, , z] = radial(0, 0, 0, 1.62 + (i % 3) * 0.36, i * 2.39)
    if (z < 1.5 || Math.abs(x) > 0.6) tuft(m, x, z, 0.27, i)
  }
  if (!claimed) {
    // Moss on the broken crown, rotten joists and a tree inside the shell.
    for (let i = 0; i < n; i += rich ? 2 : 4) {
      const [x, y, z] = radial(0, top(i) + 0.01, 0, radius(top(i)) - 0.16, (i * tau) / n)
      m.blob(x, y, z, 0.2, 0.075, 0.2, tint(Moss, 0.9 + (i % 5) * 0.07), 0.6, 0.2, Skin.Leaves)
    }
    m.beam([-1.05, 2.28, -0.4], [0.1, 2.2, 0.35], 0.13, 0x5b4433)
    m.beam([-0.95, 2.28, -0.75], [0.62, 2.03, 0], 0.13, 0x66503c)
    m.beam([-0.4, 2.33, -1.05], [0.35, 0.3, 0.55], 0.12, 0x5b4433)
    m.beam([0.25, 0, -0.1], [0.42, 1.5, 0], 0.17, Bark)
    m.beam([0.42, 1.45, 0], [0.78, 2.75, 0.1], 0.13, Bark)
    m.beam([0.42, 1.45, 0], [0.1, 2.4, 0.35], 0.09, Bark)
    m.beam([0.62, 2.1, 0.04], [1.15, 2.5, -0.35], 0.07, Bark)
    crown(m, 0.72, 2.92, 0.1, 0.82, 8, rich ? 12 : 7)
    return
  }
  // New wall head and a roof caught halfway through slating.
  for (let i = 0; i < 14; i++)
    m.at(0, 0, 0, (i * tau) / 14, () => {
      m.box(0, 3.56, 1.2, 0.62, 0.12, 0.44, trim, Skin.Rock)
      if (rich || i % 2 === 0) m.box(0, 3.4, 1.37, 0.13, 0.2, 0.2, pale)
    })
  const bare = (i: number) => i >= 1 && i <= 4
  tiers(
    m,
    0,
    0,
    14,
    rich
      ? [
          [1.66, 3.56],
          [1.36, 3.84],
          [1.02, 4.2],
          [0.68, 4.58],
          [0.34, 4.98],
          [0.02, 5.36],
        ]
      : [
          [1.66, 3.56],
          [1.36, 3.84],
          [0.02, 5.36],
        ],
    tint(Shale, 1.25),
    Skin.Slate,
    rich ? 0.022 : 0,
    (i, j) => bare(i) && (j > 0 || !rich)
  )
  for (let i = 0; i < 14; i++) {
    const a = ((i - 0.5) * tau) / 14
    if (i >= 1 && i <= 5) m.beam(radial(0, 3.62, 0, 1.6, a), radial(0, 5.3, 0, 0.04, a), 0.07, Straw, 0.08)
    if (bare(i))
      for (const t of [0.24, 0.48, 0.72])
        m.beam(
          radial(0, 3.62 + 1.7 * t, 0, 1.6 * (1 - t), a),
          radial(0, 3.62 + 1.7 * t, 0, 1.6 * (1 - t), a + tau / 14),
          0.045,
          tint(Oak, 1.2)
        )
  }
  pennant(m, 0, 5.28, 0, 0, 0.88)
  door(m, 0, 0.02, 1.1, 0.6, 0.98, tint(banner(0), 1.2))
  lantern(m, 0.62, 1.32, 1.5)
  drape(m, 0, 2.62, 1.36, 0.44, 0.8)
  // Scaffold on the mended side. Poles stand well into the ground.
  const poles = [-2.05, -1.62, -1.19, -0.76]
  poles.forEach((a, i) => {
    m.beam(radial(0, -0.45, 0, 1.98, a), radial(0, 3.72 - (i % 2) * 0.24, 0, 1.92, a), 0.075, Oak)
    for (const y of [1.42, 2.72]) m.beam(radial(0, y - 0.06, 0, 1.3, a), radial(0, y - 0.06, 0, 2.08, a), 0.06, Wood)
    if (i === poles.length - 1) return
    const b = poles[i + 1]
    for (const y of [1.42, 2.72]) {
      for (const r of [1.51, 1.7, 1.88])
        m.beam(radial(0, y, 0, r, a - 0.06), radial(0, y, 0, r, b + 0.06), 0.18, tint(Straw, 0.8 + r * 0.07), 0.04)
      m.beam(radial(0, y + 0.5, 0, 1.97, a), radial(0, y + 0.5, 0, 1.97, b), 0.05, Wood)
    }
    if (rich || i === 1) m.beam(radial(0, 0.1, 0, 2, a), radial(0, 1.4, 0, 2, b), 0.05, Oak)
  })
  ladder(m, radial(0, -0.1, 0, 2.5, -1.1), radial(0, 1.72, 0, 1.98, -0.98))
  ashlar(m, 1.75, 0.08, 1.35, 0.5, rich ? 3 : 2, fresh)
  m.at(-0.85, 0, 2.15, 0.25, () => timber(m, -0.35, -0.03, 0, rich ? 3 : 2))
  barrel(m, 1.18, 0, 1.85, 0.9)
  if (rich) {
    ashlar(m, -1.6, 1.52, -0.55, 1.2, 1, fresh)
    crate(m, 2.2, 0, 0.62, 0.9)
    // Mortar trough and a trowel.
    m.box(0.72, 0.09, 2.3, 0.5, 0.17, 0.3, Oak, Skin.Board, 0.7)
    m.box(0.72, 0.182, 2.3, 0.42, 0.02, 0.22, 0xe4dccb)
    m.beam([0.62, 0.2, 2.3], [0.5, 0.5, 2.2], 0.035, Wood)
  }
}

// ----------------------------------------------------------------- hamlet

function hamlet(m: HouseKit, claimed: boolean, rich: boolean, district = 0, burnt = false) {
  const tile = [0xb85935, 0x535f73, 0xab5532, 0x637284, 0x953824][district]
  const shutters = [0x49705d, 0x7d3632, 0x425878, 0x457679, 0x614075][district]
  const cloth = [0xc58a3b, 0x893848, 0x5a8042, 0x376d84, 0x9a5245][district]
  // Trodden market place.
  m.cylinder(0.05, -0.6, 0.62, 2.12, 2.02, 0.606, 0x7d6953, 24, Skin.Rock, 0.6)
  if (rich) {
    const r = new Random(846 + district)
    for (let i = 0; i < 11; i++) {
      const radius = 0.106 + i * 0.174,
        count = Math.round((radius * tau) / 0.246)
      const point = (j: number, w: number, h: number) =>
        radial(0.05, h, 0.62, radius + w, ((j + 0.51 * i) * tau) / count)
      for (let j = 0; j < count; j++) {
        const col = tint(r.pick([0xc3ac8f, 0xbbaf96, 0xab9b83, 0xaf9788]), r.n(0.91, 1.08))
        const h = r.n(0.013, 0.025)
        const a = point(j + 0.048, -0.077, h),
          b = point(j + 0.953, -0.077, h),
          c = point(j + 0.953, 0.081, h),
          d = point(j + 0.048, 0.081, h)
        m.quad(a, d, c, b, col, Skin.Rock)
        m.quad(point(j, 0.085, 0.003), point(j + 1, 0.085, 0.003), c, d, tint(col, 0.72))
        m.quad(a, b, point(j + 1, -0.086, 0.003), point(j, -0.086, 0.003), tint(col, 0.68))
      }
    }
  }
  // Tall jettied house with an open bell turret.
  m.at(-1.2, 0, -0.72, 0.13, () => {
    const lime = 0xf6e4c2
    m.box(0, -0.08, 0, 1.78, 0.98, 1.72, footing, Skin.Stone, 0.55)
    framed(m, 0.36, 1.66, 0.84, 1.6, lime, rich)
    for (const s of [-1, 1])
      for (const z of rich ? [-0.7, -0.24, 0.24, 0.7] : [-0.7, 0.7]) m.box(s * 0.89, 1.2, z, 0.22, 0.1, 0.1, Dark)
    if (rich) for (const x of [-0.7, -0.35, 0, 0.35, 0.7]) m.box(x, 1.2, 0.87, 0.1, 0.1, 0.24, Dark)
    framed(m, 1.24, 1.86, 0.92, 1.82, lime, rich)
    pitch(m, 0, 2.17, 0, 0, { w: 1.92, d: 1.86, h: 1.4, color: tile, wall: lime, rich })
    for (const z of [-0.95, 0.95]) {
      for (const s of [-1, 1]) {
        m.beam([s * 0.8, 2.22, z], [0, 3.42, z], 0.08, Wood)
        m.beam([s * 0.5, 2.24, z * 1.01], [0, 2.86, z * 1.01], 0.065, Wood)
      }
      m.box(0, 2.22, z, 1.86, 0.11, 0.08, Dark, Skin.Wood)
      m.box(0, 2.84, z * 0.995, 0.07, 1.16, 0.06, Wood)
    }
    door(m, -0.36, 0.06, 0.88, 0.54, 0.98, shutters)
    windowBox(m, 0.38, 0.8, 0.83, 0.34, 0.42, shutters)
    windowBox(m, 0, 1.72, 0.94, 0.42, 0.46, shutters)
    m.at(0, 0, 0, tau / 4, () => {
      windowBox(m, 0, 1.72, 0.96, 0.36, 0.44, shutters)
      if (rich) windowBox(m, 0.1, 0.8, 0.86, 0.3, 0.38)
    })
    m.at(0, 0, 0, -tau / 4, () => windowBox(m, 0, 1.72, 0.96, 0.36, 0.44, shutters))
    if (rich) {
      planter(m, 0, 1.4, 1.06)
      planter(m, 0.38, 0.51, 0.96)
    }
    lantern(m, 0.05, 1.02, 1)
    for (const s of [-1, 1]) for (const t of [-1, 1]) m.box(s * 0.2, 3.8, t * 0.2 - 0.3, 0.07, 0.7, 0.07, Wood)
    m.box(0, 3.5, -0.3, 0.52, 0.28, 0.52, Oak, Skin.Board)
    m.cylinder(0, 3.78, -0.3, 0.13, 0.05, 0.2, Gold, 8)
    tiers(
      m,
      0,
      -0.3,
      4,
      [
        [0.4, 4.09],
        [0.24, 4.28],
        [0.02, 4.86],
      ],
      tile,
      Skin.Tile
    )
    if (claimed) pennant(m, 0, 4.8, -0.3, 0, 0.88)
    else m.blob(0, 4.9, -0.3, 0.06, 0.13, 0.06, Gold)
  })
  // Low thatched cottage, turned slightly towards the square.
  m.at(1.32, 0, -0.93, -0.2, () => {
    m.box(0, -0.12, 0, 1.76, 0.9, 1.42, footing, Skin.Stone, 0.55)
    framed(m, 0.28, 1.66, 0.88, 1.32, 0xf1cf95, rich)
    pitch(m, 0, 1.13, 0, tau / 4, {
      w: 1.42,
      d: 1.72,
      h: 1.2,
      color: 0xd9a848,
      skin: Skin.Straw,
      wall: 0xf1cf95,
      over: 0.28,
      rich,
    })
    if (rich)
      for (let i = 0; i < 7; i++) {
        const x = (i - 3) * 0.29
        for (const s of [-1, 1]) m.beam([x, 2.35, 0.06 * s], [x + 0.14, 2.14, 0.17 * s], 0.035, 0x8a6430)
      }
    door(m, -0.4, 0.05, 0.73, 0.5, 0.9, 0x8a4d30)
    windowBox(m, 0.32, 0.77, 0.69, 0.32, 0.38, 0x9a4a31)
    m.at(0, 0, 0, tau / 4, () => windowBox(m, 0, 0.77, 0.86, 0.3, 0.38, rich ? 0x9a4a31 : 0))
    chimney(m, 0.52, 1.3, -0.24, 1.38)
    if (rich && !burnt) flowers(m, 0.33, 0.1, 0.84, 8, 17)
  })
  // Shared well and stalls. A supplied market shows its colours at once.
  m.at(-0.12, 0.05, 0.98, 0.3, () => well(m), 0.74)
  stall(m, 1.72, 0.93, -0.62, claimed ? Azure : cloth, 1.32, !burnt, rich, 0.02)
  if (claimed && !burnt) {
    stall(m, -1.68, 1.2, 0.72, Clay, 1.1, true, rich, 0.02)
    m.at(0.72, 0.04, 2.02, 0, () => {
      bale(m, 0, 0, 0, 1, Azure)
      bale(m, 0.42, 0, 0.05, 0.86)
      if (rich) bale(m, 0.17, 0.32, 0, 0.8, 0xc7683b)
    })
    sacks(m, -0.95, 0.04, 2.0, rich ? 5 : 3)
    crate(m, 2.45, -0.02, 0.4, 0.85)
    barrel(m, -2.35, 0, 0.62, 1)
    if (rich) for (let i = 0; i < 9; i++) bunting(m, i)
  } else {
    timber(m, -2.2, 0, 1.2, 2)
    barrel(m, 0.72, 0.03, 0.12, 0.95)
    crate(m, -1.32, 0.02, 1.78, 0.8)
  }
  if (rich) {
    for (let i = 0; i < 5; i++) tuft(m, 2.5 - i * 0.07, -0.1 - i * 0.42, 0.22, i + 40)
  }
}
/** A string of little cloth triangles between the two gables. */
function bunting(m: Kit, i: number) {
  const p = (t: number): Vec => [-0.55 + 1.33 * t, 2.2 - 0.32 * t - Math.sin(t * Math.PI) * 0.26, 0.42 - 0.35 * t]
  const a = p(i / 9),
    b = p((i + 1) / 9)
  m.beam(a, b, 0.016, Rope)
  m.tri(
    a,
    [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2 - 0.19, (a[2] + b[2]) / 2],
    b,
    [Azure, Cream, 0xe0a13a][i % 3],
    Skin.Fabric
  )
}

// ------------------------------------------------------------------- camp

/** Round pavilion. The side that looks towards +Z hangs open. */
function pavilion(m: Kit, r: number, h: number, peak: number, color: number, rich: boolean) {
  const n = rich ? 14 : 10
  const c = (i: number) => (i % 2 ? Cream : color)
  tiers(
    m,
    0,
    0,
    n,
    [
      [r * 1.06, -0.08],
      [r, h],
    ],
    i => tint(c(i), 0.92),
    Skin.Fabric,
    0,
    i => i === 0
  )
  tiers(
    m,
    0,
    0,
    n,
    [
      [r * 1.12, h - 0.02],
      [r * 0.62, h + (peak - h) * 0.36],
      [r * 0.24, h + (peak - h) * 0.74],
      [0.03, peak],
    ],
    c,
    Skin.Fabric
  )
  const q = (r * 1.13) / Math.cos(Math.PI / n)
  for (let i = 0; i < n; i++) {
    const a = radial(0, h - 0.02, 0, q, ((i - 0.5) * tau) / n),
      b = radial(0, h - 0.02, 0, q, ((i + 0.5) * tau) / n)
    m.tri(a, [(a[0] + b[0]) / 2, h - 0.2, (a[2] + b[2]) / 2], b, c(i + 1))
    if (rich && i % 2) {
      const f = radial(0, -0.12, 0, r * 1.42, ((i + 0.5) * tau) / n)
      if (f[2] < r * 1.25) m.beam(b, f, 0.018, Rope)
    }
  }
  const w = r * Math.tan(Math.PI / n)
  for (const s of [-1, 1])
    m.tri(
      [s * w, h, r],
      [s * w * 2.1, -0.04, r * 1.1],
      [s * w * 1.05, -0.04, r * 1.24],
      tint(color, 0.85),
      Skin.Fabric
    )
  m.cylinder(0, -0.05, 0, 0.045, 0.035, peak + 0.2, Wood, 6)
  m.blob(0, peak + 0.17, 0, 0.055, 0.08, 0.055, Gold)
}
/** Ridge tent with its mouth towards +Z. */
function wedge(m: Kit, w: number, l: number, h: number, color: number, rich: boolean) {
  const n = rich ? 6 : 3,
    mid: [number, number] = [w * 0.215, h * 0.5]
  for (const s of [-1, 1]) {
    for (let i = 0; i < n; i++) {
      const a = s * (0.5 - i / n) * l,
        b = s * (0.5 - (i + 1) / n) * l,
        c = tint(color, i % 2 ? 1.14 : 0.94)
      const sag = (z: number) => h - 0.07 * Math.cos((z / l) * Math.PI)
      m.quad(
        [(s * w) / 2, -0.07, a],
        [(s * w) / 2, -0.07, b],
        [s * mid[0], mid[1], b],
        [s * mid[0], mid[1], a],
        c,
        Skin.Fabric,
        [0.76, 0.76, 1, 1]
      )
      m.quad(
        [s * mid[0], mid[1], a],
        [s * mid[0], mid[1], b],
        [0, sag(b), b],
        [0, sag(a), a],
        tint(c, 1.05),
        Skin.Fabric
      )
    }
    m.beam([s * w * 0.42, -0.2, l / 2 + 0.02], [-s * 0.1, h + 0.17, l / 2 + 0.02], 0.045, Wood)
    m.tri(
      [(s * w) / 2, -0.06, l / 2],
      [s * w * 0.27, -0.06, l / 2 + 0.17],
      [0, h - 0.03, l / 2],
      tint(color, 0.8),
      Skin.Fabric
    )
    if (rich)
      for (const t of [-0.36, 0.36]) {
        m.beam([s * mid[0], mid[1], t * l], [s * w * 0.72, -0.08, t * l], 0.017, Rope)
        m.beam([s * w * 0.7, -0.14, t * l], [s * w * 0.74, 0.1, t * l], 0.03, Wood)
      }
  }
  m.tri([w / 2, -0.07, -l / 2], [-w / 2, -0.07, -l / 2], [0, h, -l / 2], tint(color, 0.85), Skin.Fabric)
  m.box(0, 0.05, -0.1, w * 0.5, 0.12, l * 0.7, 0x8c6a45, Skin.Fabric)
}
function camp(m: HouseKit, claimed: boolean, rich: boolean) {
  const cloth = claimed ? Azure : Madder,
    rng = new Random(19)
  // Crooked outlaw stakes, or the same ground properly enclosed.
  const stakes = rich ? 36 : 24
  for (let i = 0; i <= stakes; i++) {
    const a = 1.72 + (i / stakes) * 2.86,
      lean = claimed ? 0 : rng.n(-0.1, 0.1),
      h = claimed ? 1.34 : rng.n(0.86, 1.52)
    if (!claimed && (i === 9 || i === 22)) continue
    const p = radial(0, -0.45, 0, 2.72, a),
      q = radial(0, h, 0, 2.72 + lean, a + lean * 0.35),
      t = radial(0, h + 0.2, 0, 2.72 + lean * 1.2, a + lean * 0.4)
    const c = tint(claimed ? Oak : Wood, rng.n(0.85, 1.15))
    m.beam(p, q, claimed ? 0.17 : 0.15, c)
    const s = 0.075
    for (let k = 0; k < 4; k++) {
      const u = (k * tau) / 4,
        v = u + tau / 4
      m.tri(
        [q[0] + Math.sin(u) * s * 1.4, q[1], q[2] + Math.cos(u) * s * 1.4],
        [q[0] + Math.sin(v) * s * 1.4, q[1], q[2] + Math.cos(v) * s * 1.4],
        t,
        0xc99a5e
      )
    }
  }
  for (const y of claimed ? [0.38, 1.02] : [0.55])
    for (let i = 0; i < 9; i++) {
      const at = (k: number) =>
        radial(0, y + (claimed ? 0 : Math.sin(k * 2.2) * 0.07), 0, 2.61, 1.74 + (k / 9) * 2.82)
      m.beam(at(i), at(i + 1), 0.07, Wood, 0.09)
    }
  // Watchpost: the tall mark of the camp.
  m.at(-1.28, 0, -1.12, 0.2, () => {
    const deck = 2.66
    for (const s of [-1, 1])
      for (const t of [-1, 1]) {
        m.beam([s * 0.6, -0.45, t * 0.6], [s * 0.42, deck, t * 0.42], 0.12, Wood)
        m.beam([s * 0.44, deck - 0.05, t * 0.44], [s * 0.42, 3.86, t * 0.42], 0.085, Oak)
      }
    for (let i = 0; i < 4; i++)
      m.at(0, 0, 0, (i * tau) / 4, () => {
        m.beam([-0.55, 0.5, 0.55], [0.49, 1.52, 0.49], 0.062, Oak)
        if (rich) m.beam([0.55, 0.5, 0.53], [-0.49, 1.52, 0.47], 0.055, Oak)
        m.beam([-0.5, 1.56, 0.5], [0.5, 1.56, 0.5], 0.075, Wood)
        m.beam([-0.58, deck - 0.1, 0.44], [0.58, deck - 0.1, 0.44], 0.1, Dark)
        if (i !== 0 || claimed) {
          const n = claimed ? 5 : 4
          for (let k = 0; k < n; k++) {
            const x = ((k + 0.5) / n - 0.5) * 1.04,
              top = claimed ? 0.5 : 0.42 + 0.1 * Math.sin(k * 5 + i * 3)
            m.box(
              x,
              deck + top / 2 + 0.03,
              0.53,
              1.04 / n - 0.025,
              top,
              0.045,
              tint(Oak, 0.9 + (k % 3) * 0.1),
              Skin.Wood
            )
          }
        }
        m.beam([-0.55, deck + 0.55, 0.53], [0.55, deck + 0.55, 0.53], 0.06, Wood)
        m.beam([-0.46, 3.84, 0.44], [0.46, 3.84, 0.44], 0.075, Wood)
      })
    for (let i = 0; i < 5; i++)
      m.box((i - 2) * 0.232, deck, 0, 0.218, 0.06, 1.16, tint(Oak, 0.92 + (i % 2) * 0.13), Skin.Wood)
    const roofing: [number, number][] = [
      [0.72, 3.74],
      [0.46, 4.02],
      [0.03, 4.62],
    ]
    if (claimed) {
      tiers(m, 0, 0, 4, roofing, Azure, Skin.Slate, 0.015)
      pennant(m, 0, 4.55, 0, 0, 0.92)
      drape(m, 0, deck + 0.5, 0.58, 0.4, 0.62)
    } else {
      tiers(m, 0, 0, 4, roofing, (i, j) => tint(0xa5713f, 0.85 + ((i + j) % 3) * 0.13), Skin.Straw)
      // A torn, anonymous rag: neither of the two houses.
      m.beam([0, 4.5, 0], [0.05, 5.35, 0], 0.045, Wood)
      m.quad([0.03, 4.86, 0], [0.42, 4.92, 0.09], [0.47, 5.2, 0.1], [0.05, 5.3, 0], 0x3b3134, Skin.Fabric)
      m.tri([0.42, 4.92, 0.09], [0.76, 4.93, -0.02], [0.44, 5.08, 0.09], 0x3b3134, Skin.Fabric)
      m.tri([0.44, 5.05, 0.09], [0.7, 5.16, -0.02], [0.47, 5.2, 0.1], 0x3b3134, Skin.Fabric)
    }
    ladder(m, [0.12, -0.15, 1.18], [0.12, deck + 0.25, 0.6], 0.34)
    lantern(m, 0.5, deck + 0.95, 0.52)
  })
  m.at(1.22, 0, -0.72, -0.22, () => {
    pavilion(m, 0.93, 1.06, 2.5, cloth, rich)
    m.box(0, 0.02, 0.2, 0.9, 0.05, 1.1, 0x9c6540, Skin.Fabric)
    crate(m, 0.2, 0.04, -0.2, 0.9)
  })
  m.at(-1.72, 0, 0.93, 0.95, () => wedge(m, 1.12, 1.35, 1.08, cloth, rich))
  if (rich || claimed)
    m.at(1.9, 0, 1.08, -1.05, () => wedge(m, 0.98, 1.2, 0.94, claimed ? 0xe8d9b6 : tint(Madder, 0.82), rich))
  campfire(m, 0.12, 1.02, rich)
  for (const [x, z, a] of [
    [-0.72, 1.45, 2.3],
    [0.62, 1.86, 0.95],
  ]) {
    const u = Math.sin(a) * 0.36,
      v = Math.cos(a) * 0.36
    m.beam([x - u, 0.09, z - v], [x + u, 0.09, z + v], 0.2, Bark)
  }
  // Weapon rack.
  m.at(0.12, 0, -1.7, 0.1, () => {
    for (const s of [-1, 1]) m.beam([s * 0.42, -0.2, 0], [s * 0.42, 0.78, 0], 0.065, Wood)
    m.beam([-0.48, 0.68, 0], [0.48, 0.68, 0], 0.055, Oak)
    for (let i = 0; i < (rich ? 5 : 3); i++) {
      const x = (i - 2) * 0.17
      m.beam([x, 0, 0.18], [x + 0.03, 1.45, -0.08], 0.03, Oak)
      m.cylinder(x + 0.03, 1.42, -0.08, 0.05, 0.002, 0.22, 0xb4b8b8, 4)
    }
  })
  if (claimed) {
    // Garrison stores under the new colours.
    crate(m, -0.35, 0, -0.62, 1.05)
    crate(m, -0.28, 0.4, -0.64, 0.78)
    barrel(m, 0.1, 0, -0.42, 1.05)
    sacks(m, -0.4, 0, 0.02, rich ? 5 : 3)
    if (rich) {
      // Round practice shields leaning on the stores.
      m.at(-0.65, 0.27, -0.3, -0.5, () => shield(m, Azure))
      m.at(2.35, 0, 0.05, 0, () => timber(m, 0, 0, 0, 2))
    }
  } else {
    crate(m, 0.12, -0.02, -0.75, 0.95)
    barrel(m, -0.35, 0, -0.45, 0.95)
    // One barrel was tapped a little too eagerly.
    m.beam([-0.62, 0.17, 0.02], [-0.25, 0.17, 0.3], 0.31, Oak, 0.31, Skin.Board)
    if (rich) {
      m.at(0.45, 0.27, -0.5, 0.35, () => shield(m, 0x5d3a2b))
      for (let i = 0; i < 7; i++) tuft(m, ...pair(2.75, 1.25 + i * 0.63), 0.27, i + 9)
      m.blob(0.26, 0.4, -0.68, 0.12, 0.07, 0.1, Gold)
      m.blob(0.05, 0.39, -0.7, 0.1, 0.06, 0.09, 0xf0c05a)
    }
  }
}
const pair = (r: number, a: number): [number, number] => [Math.sin(a) * r, Math.cos(a) * r]
function shield(m: Kit, color: number) {
  for (let i = 0; i < 10; i++) {
    const p = (a: number, r: number, z: number): Vec => [
      Math.sin((a * tau) / 10) * r,
      Math.cos((a * tau) / 10) * r,
      z - Math.cos((a * tau) / 10) * r * 0.3,
    ]
    m.tri([0, 0, 0.07], p(i + 1, 0.26, 0), p(i, 0.26, 0), i % 5 < 2 ? Cream : color, Skin.Board)
    m.beam(p(i, 0.27, 0.01), p(i + 1, 0.27, 0.01), 0.03, Metal)
  }
  m.blob(0, 0, 0.08, 0.065, 0.065, 0.05, Metal)
}

// ------------------------------------------------------------------- port

/** Walkable wheel in the YZ plane, the engine of the great crane. */
function treadwheel(m: Kit, x: number, y: number, z: number, r: number, w: number, rich: boolean) {
  const n = rich ? 18 : 12
  const p = (i: number, q: number, dx: number): Vec => [
    x + dx,
    y + Math.cos((i * tau) / n) * q,
    z + Math.sin((i * tau) / n) * q,
  ]
  for (let i = 0; i < n; i++) {
    m.quad(
      p(i, r, -w / 2),
      p(i, r, w / 2),
      p(i + 1, r, w / 2),
      p(i + 1, r, -w / 2),
      tint(Oak, 1 + (i % 2) * 0.16),
      Skin.Wood
    )
    for (const s of [-1, 1]) {
      m.beam(p(i, r - 0.02, (s * w) / 2), p(i + 1, r - 0.02, (s * w) / 2), 0.05, Dark, 0.1)
      if (i % (n / 6) === 0) m.beam(p(i, 0, (s * w) / 2), p(i, r, (s * w) / 2), 0.055, Wood)
    }
  }
  m.beam([x - w / 2 - 0.28, y, z], [x + w / 2 + 0.1, y, z], 0.13, Dark)
}
function port(m: HouseKit, claimed: boolean, rich: boolean) {
  // Quay: masonry behind, a timber wharf on piles towards the river.
  m.box(-0.05, -0.38, 0.05, 4.5, 0.86, 3.0, footing, Skin.Stone, 0.5)
  m.box(-0.05, 0.05, 0.05, 4.56, 0.07, 3.06, 0xc4b594, Skin.Rock)
  const boards = rich ? 13 : 7
  for (let i = 0; i < boards; i++) {
    const w = 4.1 / boards
    m.box(
      (i + 0.5) * w - 2.05,
      0.055,
      1.94,
      w - 0.018,
      0.085,
      0.86,
      tint(Oak, 0.95 + 0.12 * Math.sin(i * 5)),
      Skin.Wood
    )
  }
  for (const s of [-1, 1]) m.box(0, -0.06, 1.94 + s * 0.34, 4.1, 0.13, 0.12, Dark, Skin.Wood)
  for (let i = 0; i < 5; i++) {
    const x = (i - 2) * 0.93
    m.cylinder(x, -1.05, 2.3, 0.1, 0.095, i % 2 ? 1.12 : 1.5, Wood, 8, Skin.Wood, 0.42)
    if (i % 2 === 0) {
      m.cylinder(x, 0.41, 2.3, 0.115, 0.115, 0.06, Metal, 8)
      if (rich) m.cylinder(x, 0.24, 2.3, 0.125, 0.125, 0.11, Rope, 8, Skin.Straw)
    }
  }
  if (rich)
    for (const i of [0, 2]) {
      const a: Vec = [(i - 2) * 0.93, 0.3, 2.3]
      for (let k = 0; k < 4; k++) {
        const p = (t: number): Vec => [a[0] + t * 1.86, 0.3 - Math.sin(t * Math.PI) * 0.17, 2.3]
        m.beam(p(k / 4), p((k + 1) / 4), 0.034, Rope)
      }
    }
  // Merchant's house with a stepped brick gable facing the water.
  m.at(-0.98, 0.06, -0.72, 0, () => {
    const w = 2.16,
      d = 2.06,
      h = 2.18,
      peak = 1.62
    block(m, 0, 0.02, 0, w + 0.14, 0.62, d + 0.14, Stone, 0.6)
    m.box(0, 0.62, 0, w, 1.24, d, Brick, Skin.Stone, 0.74)
    m.box(0, 1.69, 0, w, 0.98, d, tint(Brick, 1.06), Skin.Stone, 0.92)
    m.box(0, 1.24, 0, w + 0.1, 0.09, d + 0.1, trim, Skin.Plaster)
    if (rich) quoins(m, w, d, 0.36, 1.18)
    pitch(m, 0, h, -0.03, 0, {
      w: w - 0.02,
      d: d - 0.1,
      h: peak,
      color: 0xa8432c,
      wall: Brick,
      wallSkin: Skin.Stone,
      verge: -0.1,
      rich,
    })
    for (const z of [d / 2 - 0.09, -d / 2 + 0.09]) {
      const steps = 5
      for (let i = 0; i < steps; i++) {
        const sw = w * (1 - i / (steps + 0.25)) + 0.06,
          sh = peak / steps + 0.055,
          y = h + i * sh
        block(m, 0, y + sh / 2, z, sw, sh, 0.21, tint(Brick, 1.04 + (i % 2) * 0.05))
        for (const s of [-1, 1]) m.box((s * (sw - 0.2)) / 2, y + sh + 0.03, z, 0.26, 0.07, 0.29, trim, Skin.Plaster)
      }
      m.box(0, h + 5 * (peak / 5 + 0.055) + 0.05, z, 0.5, 0.09, 0.3, trim, Skin.Plaster)
      m.box(0, h, z, w + 0.08, 0.08, 0.27, trim, Skin.Plaster)
    }
    // Loading doors stand one above another under the hoist beam.
    const f = d / 2
    arch(m, 0, 0.76, f + 0.075, 0.42, 0.14, 0.2, 11, trim)
    for (const s of [-1, 1]) {
      m.box(s * 0.49, 0.36, f + 0.075, 0.14, 0.82, 0.2, trim, Skin.Rock)
      m.box(s * 0.205, 0.4, f + 0.09, 0.4, 0.84, 0.05, tint(Oak, 0.95 + s * 0.06), Skin.Board)
      m.box(s * 0.205, 0.62, f + 0.125, 0.36, 0.045, 0.025, Metal)
      m.box(s * 0.205, 0.18, f + 0.125, 0.36, 0.045, 0.025, Metal)
      windowBox(m, s * 0.76, 0.74, f + 0.01, 0.23, 0.36)
      windowBox(m, s * 0.74, 1.72, f + 0.01, 0.27, 0.42, claimed ? 0x2d6289 : 0x5b6f56)
    }
    for (let i = 0; i < 6; i++) {
      const p = (k: number): Vec => [
        Math.cos((k * Math.PI) / 6) * 0.42,
        0.78 + Math.sin((k * Math.PI) / 6) * 0.42,
        f + 0.1,
      ]
      m.tri([0, 0.78, f + 0.1], p(i), p(i + 1), tint(Oak, 0.8), Skin.Wood)
    }
    if (claimed) {
      // Doors thrown open, warm store room behind.
      m.box(0, 1.7, f + 0.02, 0.46, 0.66, 0.04, 0x4a3424, Skin.Glass)
      for (const s of [-1, 1])
        m.beam([s * 0.25, 1.7, f + 0.03], [s * 0.36, 1.7, f + 0.25], 0.05, 0x2d6289, 0.64, Skin.Board)
      m.lamp(0, 1.7, f + 0.12)
    } else {
      m.box(0, 1.7, f + 0.03, 0.48, 0.66, 0.05, Oak, Skin.Board)
      for (const y of [1.5, 1.9]) m.box(0, y, f + 0.065, 0.44, 0.045, 0.025, Metal)
    }
    m.box(0, 1.34, f + 0.1, 0.62, 0.06, 0.24, trim, Skin.Rock)
    windowBox(m, 0, 2.66, f + 0.03, 0.24, 0.36, 0, true)
    m.beam([0, 3.36, f - 0.2], [0, 3.36, f + 0.52], 0.12, Dark)
    m.beam([0, 3.06, f + 0.02], [0, 3.32, f + 0.38], 0.07, Wood)
    hook(m, [0, 3.32, f + 0.45], claimed ? 2.52 : 2.72)
    if (claimed) {
      slings(m, 0, 2.5, f + 0.45, 0.17, 0.12, 0.24)
      bale(m, 0, 1.95, f + 0.45, 0.88, Azure)
      pennant(m, 0, 4.15, f - 0.09, 0, 0.98)
    } else m.blob(0, 4.2, f - 0.09, 0.09, 0.13, 0.09, Gold)
    for (const s of [-1, 1])
      m.at(0, 0, 0, (s * tau) / 4, () => {
        windowBox(m, 0.45, 0.78, w / 2 + 0.01, 0.28, 0.4)
        if (rich) windowBox(m, -0.45, 1.74, w / 2 + 0.01, 0.28, 0.42, 0x5b6f56)
      })
    chimney(m, -0.62, 2.5, -0.5, 1.5, claimed)
    lantern(m, 0.62, 1.12, f + 0.17)
  })
  // Great treadwheel crane with a pivoting slate cap.
  m.at(1.42, 0, 0.28, -0.36, () => {
    tiers(
      m,
      0,
      0,
      10,
      [
        [0.74, -0.65],
        [0.7, 0.22],
        [0.76, 0.24],
        [0.76, 0.36],
      ],
      pale,
      Skin.Stone
    )
    lid(m, 0, 0.36, 0, 0.76, 10, trim, Skin.Rock)
    m.box(-0.16, 1.7, 0, 0.21, 2.7, 0.21, Oak, Skin.Wood, 0.75)
    for (const s of [-1, 1]) {
      m.beam([-0.16, 0.36, s * 0.55], [-0.16, 1.42, s * 0.06], 0.1, Wood)
      m.beam([-0.16, 1.75, s * 0.08], [-0.16, 2.3, s * 0.5], 0.09, Wood)
      m.beam([-0.5, 0.36, s * 0.4], [-0.16, 1.2, 0], 0.09, Wood)
      m.beam([0.6, 0.3, s * 0.36], [0.6, 1.16, 0], 0.075, Wood)
    }
    treadwheel(m, 0.27, 1.14, 0, 0.73, 0.42, rich)
    // Turning cap, clad in boards.
    m.box(0.02, 2.34, -0.04, 1.02, 0.12, 1.3, Dark, Skin.Wood)
    m.box(0.02, 2.7, -0.04, 0.88, 0.62, 1.14, tint(Oak, 1.1), Skin.Board, 0.82)
    for (const s of [-1, 1])
      for (const t of [-1, 1]) m.box(0.02 + s * 0.44, 2.7, -0.04 + t * 0.57, 0.08, 0.64, 0.08, Dark)
    pitch(m, 0.02, 3.0, -0.04, 0, {
      w: 0.98,
      d: 1.2,
      h: 0.78,
      color: claimed ? 0x3d6f92 : 0x5d7d72,
      skin: Skin.Slate,
      wall: Oak,
      wallSkin: Skin.Board,
      over: 0.14,
      rich,
    })
    m.at(0.02, 0, -0.04, tau / 4, () => windowBox(m, 0, 2.72, 0.45, 0.25, 0.28))
    // Double jib, lattice and running rope.
    const root: Vec = [0.02, 2.52, 0.42],
      tip: Vec = [0.02, 5.08, 1.74]
    const jib = (t: number, x: number, dy = 0): Vec => [
      root[0] + x * (1 - t * 0.45),
      root[1] + (tip[1] - root[1]) * t + dy,
      root[2] + (tip[2] - root[2]) * t,
    ]
    for (const s of [-1, 1]) m.beam(jib(0, s * 0.17), jib(1.03, s * 0.17), 0.105, Wood, 0.12)
    for (let i = 1; i < 6; i++) m.beam(jib(i / 6, -0.2), jib(i / 6, 0.2), 0.055, Oak)
    m.beam([0.02, 3.74, 0.5], jib(0.98, 0, 0.08), 0.034, Rope)
    m.beam([0.02, 2.3, 0.55], jib(0.42, 0, -0.05), 0.09, Oak)
    m.cylinder(0.02 - 0.09, tip[1] - 0.13, tip[2], 0.05, 0.05, 0.02, Metal, 6)
    for (let i = 0; i < 8; i++) {
      const p = (k: number): Vec => [
        0.02,
        tip[1] - 0.02 + Math.cos((k * tau) / 8) * 0.13,
        tip[2] + Math.sin((k * tau) / 8) * 0.13,
      ]
      m.beam(p(i), p(i + 1), 0.07, Metal, 0.05)
    }
    m.beam([0.02, tip[1] + 0.1, tip[2]], [0.2, 1.88, 0.05], 0.022, Rope)
    const y = claimed ? 1.62 : 2.35
    hook(m, [0.02, tip[1] - 0.08, tip[2] + 0.13], y)
    if (claimed) {
      slings(m, 0.02, y - 0.02, tip[2] + 0.13, 0.22, 0.15, 0.3)
      crate(m, 0.02, y - 0.72, tip[2] + 0.13, 1.08)
    }
  })
  if (claimed) {
    crate(m, -2.02, 0.09, 1.62, 1.05)
    crate(m, -1.52, 0.09, 1.72, 0.95)
    crate(m, -1.8, 0.48, 1.66, 0.8)
    barrel(m, -0.15, 0.09, 1.02, 1.05)
    barrel(m, 0.22, 0.09, 1.18, 1)
    sacks(m, -0.88, 0.09, 1.62, rich ? 5 : 3)
    if (rich) {
      barrel(m, 0.02, 0.56, 1.08, 0.86)
      bale(m, 1.86, 0.09, 1.62, 1, 0xc7683b)
      bale(m, 1.82, 0.41, 1.6, 0.86)
      drape(m, -1.72, 1.2, 0.44, 0.24, 0.48)
    }
  } else {
    crate(m, -1.86, 0.08, 1.66, 0.95)
    barrel(m, -0.05, 0.08, 0.88, 1)
    if (rich) {
      // Net hung out to dry while the wharf waits for trade.
      for (const x of [-0.62, 0.36]) m.beam([x, 0.02, 1.86], [x, 0.92, 1.86], 0.05, Wood)
      for (let i = 0; i <= 6; i++) {
        m.beam([-0.62 + i * 0.163, 0.88, 1.86], [-0.62 + i * 0.163, 0.36 + 0.06 * Math.sin(i * 2), 1.9], 0.013, Rope)
        if (i < 4) m.beam([-0.62, 0.88 - i * 0.14, 1.87], [0.36, 0.88 - i * 0.14, 1.87], 0.013, Rope)
      }
    }
  }
}

// ----------------------------------------------------------------- quarry

/** One irregular bench cut from the hillside, with a paler worked face. */
function bench(
  m: Kit,
  x: number,
  z: number,
  rx: number,
  rz: number,
  y0: number,
  y1: number,
  seed: number,
  n: number,
  top: number
) {
  const r = new Random(seed),
    edge: Vec[] = [],
    foot: Vec[] = []
  for (let i = 0; i < n; i++) {
    const a = ((i + r.n(-0.27, 0.27)) * tau) / n,
      k = i % 2 ? r.n(0.98, 1.08) : r.n(0.83, 0.95)
    foot.push([x + Math.sin(a) * rx * k * 1.05, y0, z + Math.cos(a) * rz * k * 1.05])
    edge.push([x + Math.sin(a) * rx * k * 0.93, y1 + r.n(-0.07, 0.07), z + Math.cos(a) * rz * k * 0.93])
  }
  const mid = (i: number, t: number): Vec => {
    const a = foot[i % n],
      b = edge[i % n],
      k = 1 + 0.055 * Math.sin((i % n) * 4 + seed)
    return [x + (a[0] + (b[0] - a[0]) * t - x) * k, y0 + (b[1] - y0) * t, z + (a[2] + (b[2] - a[2]) * t - z) * k]
  }
  for (let i = 0; i < n; i++) {
    const c = tint(0xbbae97, r.n(0.8, 1.1)),
      j = (i + 1) % n
    m.quad(foot[i], foot[j], mid(j, 0.58), mid(i, 0.58), tint(c, 0.9), Skin.Rock, [0.6, 0.6, 1, 1])
    m.quad(mid(i, 0.58), mid(j, 0.58), edge[j], edge[i], c, Skin.Rock)
    m.tri([x, y1 + 0.05, z], edge[i], edge[j], tint(top, r.n(0.92, 1.08)), Skin.Rock)
  }
}
function quarry(m: HouseKit, claimed: boolean, rich: boolean) {
  const turf = 0x91994f
  bench(m, -0.1, -1.2, 2.3, 1.32, -0.75, 1.32, 4, rich ? 13 : 9, 0xb9ac88)
  bench(m, 0.2, -1.55, 1.72, 0.98, 1.1, 2.24, 12, rich ? 11 : 8, turf)
  bench(m, -0.55, -1.78, 0.92, 0.68, 2.1, 3.08, 31, rich ? 9 : 7, turf)
  if (rich) {
    // Drilled wedge holes and freshly split shelves.
    for (let i = 0; i < 7; i++) m.box(0.72 + i * 0.13, 1.34, -0.42, 0.04, 0.05, 0.04, Ink)
    for (let i = 0; i < 4; i++)
      m.box(1.0 + (i % 2) * 0.4, 1.42 + Math.floor(i / 2) * 0.2, -0.72, 0.37, 0.19, 0.3, pale, Skin.Rock)
    for (let i = 0; i < 6; i++) tuft(m, -1.05 + i * 0.22, -1.45 - (i % 3) * 0.2, 0.24, 60 + i, i < 5 ? 3.0 : 2.2)
    crown(m, -0.95, 3.2, -1.95, 0.34, 5, 4)
  }
  // Broken joints and wedged slabs keep the faces from looking moulded.
  const cut = new Random(58)
  for (let i = 0; i < (rich ? 15 : 7); i++) {
    const a = -1.5 + (i / (rich ? 14 : 6)) * 3.1,
      high = i % 3 === 2,
      k = high ? 0.95 : 1
    if (!high && Math.abs(a + 0.08) < 0.42) continue
    const x = (high ? 0.2 : -0.1) + Math.sin(a) * (high ? 1.62 : 2.18) * k,
      z = (high ? -1.55 : -1.2) + Math.cos(a) * (high ? 0.9 : 1.2) * k,
      h = cut.n(0.3, 0.62),
      y = high ? 1.22 : -0.3
    m.at(x, y, z, a + cut.n(-0.3, 0.3), () =>
      m.beam(
        [0, 0, 0],
        [cut.n(-0.05, 0.05), h + 0.3, -0.06],
        cut.n(0.32, 0.56),
        tint(0xbbae97, cut.n(0.8, 1.04)),
        0.34,
        Skin.Rock
      )
    )
  }
  // Timbered adit.
  m.at(-0.28, 0, 0.12, 0, () => {
    m.box(0, 0.6, 0.02, 1.0, 1.32, 0.14, 0x1d1a19)
    for (const z of [0.12, 0.62]) {
      for (const s of [-1, 1]) m.beam([s * 0.56, -0.35, z], [s * 0.46, 1.26, z], 0.155, Oak)
      m.box(0, 1.33, z, 1.34, 0.17, 0.18, Wood, Skin.Wood)
    }
    for (let i = 0; i < 6; i++)
      m.beam(
        [(i - 2.5) * 0.225, 1.46, -0.15],
        [(i - 2.5) * 0.225, 1.46, 0.84],
        0.2,
        tint(Oak, 0.9 + (i % 3) * 0.1),
        0.1
      )
    for (const s of [-1, 1]) {
      m.beam([s * 0.6, 0.22, 0.05], [s * 0.56, 0.22, 0.64], 0.05, Wood, 0.3)
      if (rich) m.beam([s * 0.57, 0.62, 0.05], [s * 0.53, 0.62, 0.64], 0.05, tint(Wood, 1.15), 0.3)
      m.box(s * 0.2, 0.03, 1.15, 0.045, 0.06, 2.1, Metal)
    }
    for (let i = 0; i < (rich ? 9 : 5); i++) m.box(0, -0.03, 0.25 + (i * 1.9) / (rich ? 8 : 4), 0.66, 0.08, 0.1, Dark)
    lantern(m, 0.44, 1.12, 0.8)
    if (claimed) {
      if (rich) lantern(m, -0.44, 1.12, 0.8)
      drape(m, 0, 1.56, 0.87, 0.34, 0.2)
    } else {
      // Abandoned: the old company nailed the mouth shut.
      m.beam([-0.62, 0.32, 0.72], [0.62, 0.86, 0.72], 0.04, 0xa67a4c, 0.17)
      m.beam([-0.6, 0.98, 0.76], [0.62, 0.42, 0.76], 0.04, 0x8d6740, 0.17)
      if (rich) m.beam([-0.58, 0.14, 0.74], [0.6, 0.08, 0.74], 0.04, 0x9a7248, 0.15)
    }
    // Ore tub.
    m.at(claimed ? 0 : 0.02, 0.06, claimed ? 1.55 : 1.78, 0, () => {
      for (const s of [-1, 1])
        for (const z of [-0.2, 0.2]) {
          m.cylinder(s * 0.2, 0.0, z, 0.02, 0.02, 0.01, Metal, 5)
          m.box(s * 0.215, 0.1, z, 0.045, 0.18, 0.18, 0x44464a)
        }
      const lo = 0.24,
        hi = 0.33,
        ld = 0.29,
        hd = 0.39
      for (let i = 0; i < 4; i++)
        m.at(0, 0, 0, (i * tau) / 4, () => {
          const [w0, w1, d0, d1] = i % 2 ? [ld, hd, lo, hi] : [lo, hi, ld, hd]
          m.quad([-w0, 0.15, d0], [w0, 0.15, d0], [w1, 0.52, d1], [-w1, 0.52, d1], 0x80888c, Skin.Board)
          m.beam([-w1, 0.52, d1], [w1, 0.52, d1], 0.04, Metal)
        })
      m.box(0, 0.17, 0, 0.48, 0.04, 0.58, Metal)
      if (claimed)
        for (let i = 0; i < 9; i++)
          m.blob(
            ((i % 3) - 1) * 0.17,
            0.5 + (i === 4 ? 0.11 : 0),
            (Math.floor(i / 3) - 1) * 0.2,
            0.125,
            0.11,
            0.125,
            i % 3 === 1 ? 0xe2ab46 : tint(Stone, 0.7 + (i % 2) * 0.25),
            0.65,
            0.2,
            Skin.Rock
          )
    })
  })
  // Miners' lodge under wooden shingles.
  m.at(-1.88, 0, 0.72, 0.5, () => {
    m.box(0, -0.17, 0, 1.24, 0.9, 1.14, footing, Skin.Stone, 0.55)
    m.box(0, 0.67, 0, 1.12, 0.86, 1.02, 0x9b6a42, Skin.Board, 0.75)
    for (const s of [-1, 1])
      for (const t of [-1, 1]) m.box(s * 0.55, 0.68, t * 0.5, 0.11, 0.86, 0.11, Dark, Skin.Wood)
    pitch(m, 0, 1.1, 0, 0, {
      w: 1.16,
      d: 1.06,
      h: 0.92,
      color: claimed ? 0x9d7046 : 0x857564,
      skin: Skin.Slate,
      wall: 0x9b6a42,
      wallSkin: Skin.Board,
      over: 0.17,
      rich,
    })
    door(m, -0.22, 0.05, 0.585, 0.44, 0.8, claimed ? 0x2d6289 : Oak)
    windowBox(m, 0.3, 0.72, 0.53, 0.22, 0.27)
    m.at(0, 0, 0, -tau / 4, () => windowBox(m, 0, 0.75, 0.575, 0.28, 0.3))
    chimney(m, 0.3, 1.2, -0.22, 1.02, claimed)
  })
  // Swing derrick, high above the benches.
  m.at(1.72, 0, 0.32, -0.3, () => {
    m.box(0, -0.18, 0, 0.72, 0.66, 0.72, footing, Skin.Stone, 0.6)
    m.box(0, 0.2, 0, 0.78, 0.12, 0.78, Dark, Skin.Wood)
    m.beam([0, 0.2, 0], [0, 4.62, 0], 0.19, Oak)
    for (let i = 0; i < 4; i++) m.beam(radial(0, 0.24, 0, 0.47, (i * tau) / 4 + tau / 8), [0, 1.3, 0], 0.085, Wood)
    for (const y of [1.0, 2.9, 4.42]) m.box(0, y, 0, 0.23, 0.09, 0.23, Metal)
    const foot: Vec = [0, 1.2, 0.1],
      tip: Vec = [0, 3.9, 1.7]
    const boom = (t: number, dx = 0): Vec => [dx, foot[1] + (tip[1] - foot[1]) * t, foot[2] + (tip[2] - foot[2]) * t]
    m.beam(foot, boom(1.04), 0.145, Wood)
    m.beam([0, 2.96, 0.05], boom(0.62), 0.085, Oak)
    m.beam([0, 4.46, 0.04], boom(0.98), 0.034, Rope)
    m.beam([0, 4.46, 0.04], boom(0.6), 0.028, Rope)
    // Guys reach the rock, clear of the working side.
    m.beam([0, 4.5, 0], [0.42, 0.0, -1.02], 0.03, Rope)
    m.beam([0, 4.5, 0], [-0.95, 1.36, -0.85], 0.03, Rope)
    m.blob(0, 4.7, 0, 0.12, 0.12, 0.12, claimed ? Gold : Metal)
    // Windlass with four handles.
    m.beam([-0.36, 0.86, -0.06], [0.42, 0.86, -0.06], 0.17, tint(Oak, 1.15), 0.17)
    for (const s of [-1, 1]) {
      m.beam([s * 0.32, 0.22, -0.06], [s * 0.32, 0.98, -0.06], 0.08, Dark)
      for (let k = 0; k < 2; k++) {
        const u = Math.cos(k * 1.57 + 0.5) * 0.27,
          v = Math.sin(k * 1.57 + 0.5) * 0.27
        m.beam([s * 0.42, 0.86 - u, -0.06 - v], [s * 0.42, 0.86 + u, -0.06 + v], 0.035, Wood)
      }
    }
    m.beam([0, 0.94, 0], boom(1, 0), 0.02, Rope)
    const y = claimed ? 1.95 : 2.55
    hook(m, tip, y)
    if (claimed) {
      slings(m, 0, y - 0.02, tip[2], 0.26, 0.17, 0.34)
      m.box(0, y - 0.55, tip[2], 0.62, 0.4, 0.44, 0xe6dbc3, Skin.Rock, 0.85)
      for (const s of [-1, 1]) m.box(s * 0.19, y - 0.55, tip[2], 0.03, 0.42, 0.46, Rope)
    }
  })
  if (claimed) {
    pennant(m, -0.55, 3.0, -1.7, 0.35, 1.05)
    ashlar(m, 1.0, 0.08, 2.35, 0.1, rich ? 3 : 2, 0xe6dbc3)
    ashlar(m, 2.3, 0.08, 1.55, 1.2, 2, 0xddd0b4)
    crate(m, -1.0, 0, 1.6, 0.9)
    if (rich) {
      timber(m, -1.62, -0.02, 1.96, 2)
      barrel(m, -0.96, 0, 2.1, 0.9)
    }
  } else {
    m.box(1.35, 0.02, 1.95, 0.55, 0.32, 0.42, tint(Stone, 0.95), Skin.Rock, 0.7)
    for (let i = 0; i < (rich ? 9 : 5); i++)
      m.blob(
        0.85 + (i % 4) * 0.42,
        0.05,
        1.35 + ((i * 5) % 7) * 0.17,
        0.17,
        0.13,
        0.15,
        tint(Stone, 0.75 + (i % 3) * 0.12),
        0.6,
        0.24,
        Skin.Rock
      )
    for (let i = 0; i < (rich ? 6 : 3); i++) tuft(m, -0.95 + i * 0.32, 1.15 + (i % 2) * 0.8, 0.26, 80 + i)
  }
  ladder(m, [1.16, -0.1, 0.42], [1.0, 1.55, -0.2], 0.27)
  if (rich)
    // Pick and shovel by the lodge.
    m.at(-1.02, 0, 0.98, 0.4, () => {
      m.beam([0, 0, 0.12], [0, 0.82, -0.04], 0.035, Straw)
      m.beam([-0.2, 0.74, -0.03], [0.2, 0.82, -0.03], 0.045, Metal)
      m.beam([0.2, 0.1, 0.14], [0.24, 0.85, -0.04], 0.032, Oak)
      m.box(0.2, 0.09, 0.14, 0.17, 0.22, 0.03, Metal)
    })
}

// ----------------------------------------------------------------- shrine

function shrine(m: HouseKit, claimed: boolean, rich: boolean) {
  const rock = claimed ? 0xe2d5b8 : 0xc3b9a3
  // Octagonal steps and a tapered shaft.
  tiers(
    m,
    0,
    0,
    8,
    [
      [0.84, -0.55],
      [0.8, 0.14],
    ],
    footing,
    Skin.Stone
  )
  lid(m, 0, 0.14, 0, 0.8, 8, pale, Skin.Rock)
  tiers(
    m,
    0,
    0,
    8,
    [
      [0.58, 0.12],
      [0.56, 0.3],
    ],
    pale,
    Skin.Rock
  )
  lid(m, 0, 0.3, 0, 0.56, 8, trim, Skin.Rock)
  m.box(0, 0.45, 0, 0.56, 0.32, 0.56, rock, Skin.Rock, 0.8)
  tiers(
    m,
    0,
    0,
    8,
    [
      [0.27, 0.6],
      [0.205, 0.68],
      [0.185, 1.56],
      [0.29, 1.74],
    ],
    rock,
    Skin.Rock
  )
  for (const y of rich ? [0.98, 1.24, 1.5] : [1.5]) m.cylinder(0, y, 0, 0.225, 0.225, 0.045, claimed ? Gold : trim, 8)
  m.box(0, 1.79, 0, 0.8, 0.11, 0.66, trim, Skin.Rock)
  // Small house for the image. The front niche is actually recessed.
  const w = 0.68,
    d = 0.54
  m.box(0, 2.2, -d / 2 + 0.06, w, 0.74, 0.12, rock, Skin.Rock)
  for (const s of [-1, 1]) m.box(s * (w / 2 - 0.065), 2.2, 0.03, 0.13, 0.74, d - 0.06, rock, Skin.Rock)
  m.box(0, 2.505, 0.03, w - 0.26, 0.13, d - 0.06, rock, Skin.Rock)
  arch(m, 0, 2.24, d / 2 + 0.015, 0.2, 0.085, 0.09, 9, trim)
  m.box(0, 2.18, -0.14, 0.43, 0.68, 0.02, claimed ? 0x2c6690 : 0x55697a)
  if (rich)
    for (let i = 0; i < 5; i++)
      m.quad(
        [(i - 2) * 0.075 - 0.02, 2.36 - (i % 2) * 0.09, -0.126],
        [(i - 2) * 0.075, 2.34 - (i % 2) * 0.09, -0.126],
        [(i - 2) * 0.075 + 0.02, 2.36 - (i % 2) * 0.09, -0.126],
        [(i - 2) * 0.075, 2.39 - (i % 2) * 0.09, -0.126],
        0xffdc82
      )
  // Simple carved figure, gilt nimbus and candles.
  m.cylinder(0, 1.84, 0, 0.115, 0.055, 0.32, claimed ? 0xf0e3c6 : 0xb5a78c, 8)
  m.blob(0, 2.22, 0.005, 0.055, 0.066, 0.055, 0xedcda4)
  for (let i = 0; i < 10; i++) {
    const p = (k: number): Vec => [Math.sin((k * tau) / 10) * 0.105, 2.23 + Math.cos((k * tau) / 10) * 0.105, -0.055]
    m.tri([0, 2.23, -0.055], p(i + 1), p(i), i % 2 ? Gold : 0xffc866)
  }
  for (const s of claimed ? [-1, 1] : [1]) {
    m.cylinder(s * 0.14, 1.845, 0.13, 0.027, 0.025, 0.12 + s * 0.02, 0xfff0cf, 6)
    m.cylinder(s * 0.14, 1.965 + s * 0.02, 0.13, 0.017, 0.002, 0.055, 0xffae36, 5, Skin.Glass)
  }
  m.lamp(0, 2.04, 0.2)
  // Shingled cap with both gables open to the weather.
  pitch(m, 0, 2.56, 0, 0, {
    w: 0.74,
    d: 0.56,
    h: 0.62,
    color: claimed ? 0xc25229 : 0x9b4c36,
    wall: rock,
    wallSkin: Skin.Rock,
    over: 0.13,
    verge: 0.12,
    rich,
  })
  m.blob(0, 3.25, 0, 0.08, 0.07, 0.08, Gold)
  cross(m, 0, 3.27, 0, 0.98, claimed ? Gold : Metal)
  if (rich) {
    m.box(0, 2.74, 0.295, 0.13, 0.13, 0.03, claimed ? Gold : trim)
    m.box(0, 2.74, 0.31, 0.05, 0.05, 0.02, claimed ? banner(0) : Stone)
  }
  // Way-marks tell the shrine from a grave even at a distance.
  m.at(0.66, 0, -0.28, 0.12, () => {
    m.beam([0, -0.45, 0], [0, 1.72, 0], 0.095, Oak)
    m.cylinder(0, 1.7, 0, 0.09, 0.005, 0.13, Dark, 6)
    for (const [s, y, a] of [
      [1, 1.44, 0.22],
      [-1, 1.13, -0.12],
    ])
      m.at(0, y, 0.06, a, () => {
        const l = s * 0.4
        m.box(l * 0.42, 0, 0, 0.44, 0.17, 0.035, 0xb98349, Skin.Wood)
        m.tri([l * 0.92, -0.12, 0.018], [l * 1.35, 0, 0.018], [l * 0.92, 0.12, 0.018], 0xb98349, Skin.Wood)
        if (rich) for (const v of [-0.035, 0.035]) m.box(l * 0.42, v, 0.021, 0.28, 0.018, 0.01, Dark)
      })
  })
  if (claimed) {
    // The cloth has to clear the roof cross whichever way the shrine faces.
    pennant(m, -0.62, -0.25, -0.36, 3.42, 0.8)
    flowers(m, -0.36, 0.14, 0.62, rich ? 11 : 6, 8)
    flowers(m, 0.36, 0.14, 0.62, rich ? 11 : 6, 23)
    lantern(m, 0.42, 1.5, 0.34)
    m.beam([0.2, 1.68, 0.2], [0.43, 1.68, 0.35], 0.034, Metal)
    m.at(0, 0, 0.215, 0, () => drape(m, 0, 1.46, 0, 0.22, 0.5))
    m.at(0.78, 0, 0.46, 0, () => sacks(m, -0.14, 0.02, 0, 2))
  } else {
    if (rich) ivy(m, (u, y, o) => radial(0, y, 0, 0.21 + o, u / 0.21), -0.2, 0.55, 1.75, 14, 0.8, 0.12)
    ivy(m, (u, y, o) => radial(0, y, 0, 0.8 + o, u / 0.8), -0.72, 0.02, 0.32, 27, 2, 0.35)
    m.beam([-0.76, 0.03, 0.4], [-0.56, 0.15, 0.6], 0.2, Stone, 0.19, Skin.Rock)
  }
  for (let i = 0; i < (rich ? 8 : 4); i++) tuft(m, ...pair(0.9, i * 0.83 + 0.6), 0.22, 120 + i)
}

const models: Record<LandmarkKind, (m: HouseKit, claimed: boolean, rich: boolean) => void> = {
  abbey,
  ruin,
  hamlet,
  camp,
  port,
  quarry,
  shrine,
}

/** Places of the wider valley. Every model faces +Z, reaches about 3.1m from
 * its centre (the shrine 1.2m) and has footings that forgive a gentle slope. */
export function landmark(
  kind: LandmarkKind,
  claimed: boolean,
  ornate: boolean,
  district = 0,
  burnt = false
): HouseKit {
  const m = new HouseKit()
  if (kind === 'hamlet') hamlet(m, claimed, ornate, district, burnt)
  else models[kind](m, claimed, ornate)
  return m
}
