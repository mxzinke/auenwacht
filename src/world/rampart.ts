import { HouseKit, arch } from './details'
import type { Vec } from './kit'
import { Skin } from './materials'
import { Oak, Wood, Metal, Ink, Gold, tint } from './palette'
import { Random, hash, tau } from './random'
import { tussock } from './props'
import { masonry, sconce, shield, steep, timbered } from './seat'
import type { Fort, Point, Wall } from '../state'

/** Town walls in batches. Lengths of palisade and masonry are built straight
 * in world space, follow the ground vertex by vertex and meet in mitres at
 * every bend. Gates and the odd shell tower stand level on their own. */

export type Ground = (x: number, z: number) => number

const pale = 0xc9bea6,
  coping = 0xc7bba2,
  footing = 0x8e8573,
  mossy = 0x6f7350,
  sod = 0x88a944,
  soil = 0x8a7150,
  grey = 0x8c8474
const roofing = (side: number) => tint(side ? 0x934135 : 0x425e7b, 1.12)

/** Height of the wall walk, the parapet and the tops of the merlons. */
const walk = 2.0,
  parapet = 2.3,
  crest = 2.62
/** Half the thickness of the masonry and of its footing. */
const body = 0.27,
  foot = 0.4
/** Size of one sheet of the stone texture, as in the kit. */
const sheet: [number, number] = [1.7, 1.55]
/** One course of stone in the texture: the steps of a wall on a slope. */
const course = sheet[1] / 6

/** Full strength of each kind, as in the rules; iron adds to a gate. */
const sound: Record<Fort, number> = { timber: 70, stone: 170, gate: 110 }
/** How battered a length looks: 0 whole, 1 scorched and cracked, 2 breached. */
export const wearOf = (w: Wall) => {
  const f = w.hp / (sound[w.kind] + (w.iron ? 100 : 0))
  return f > 0.7 ? 0 : f > 0.35 ? 1 : 2
}

/** One length of wall, turned so that its local +z looks out of town. */
interface Piece {
  w: Wall
  a: Point
  b: Point
  len: number
  d: Point
  mid: Point
  yaw: number
  /** The ends lean by these slopes so neighbours close in a mitre. */
  ka: number
  kb: number
  /** Kinds next door at a and b, if any. */
  na?: Fort
  nb?: Fort
  /** A round shell tower on the outer face: at the far end or the middle. */
  tower?: 'b' | 'mid'
  /** Outward half-angle of the bend at b, for a tower there. */
  bend: number
}

/** What a frame of the bend needs: the local axes of a length and its ends. */
interface Frame {
  cx: number
  cz: number
  cos: number
  sin: number
  half: number
  ka: number
  kb: number
}

const near = (p: Point, q: Point) => Math.abs(p[0] - q[0]) < 0.06 && Math.abs(p[1] - q[1]) < 0.06
const unit = (p: Point): Point => {
  const l = Math.hypot(p[0], p[1]) || 1
  return [p[0] / l, p[1] / l]
}

/** Lengths with their neighbours, turned outwards, gates included. */
export function pieces(walls: Wall[], home: Point): Piece[] {
  const out: Piece[] = walls.map(w => {
    let [a, b] = [w.a, w.b]
    const mid: Point = [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2]
    const len = Math.max(0.05, Math.hypot(b[0] - a[0], b[1] - a[1]))
    let d: Point = [(b[0] - a[0]) / len, (b[1] - a[1]) / len]
    // Local +z is (-dz, dx). Face it away from the castle.
    if (-d[1] * (mid[0] - home[0]) + d[0] * (mid[1] - home[1]) < 0) {
      ;[a, b] = [b, a]
      d = [-d[0], -d[1]]
    }
    const yaw = Math.atan2(-d[1], d[0])
    return { w, a, b, len, d, mid, yaw, ka: 0, kb: 0, bend: 0 }
  })
  const turn = (u: Point, v: Point) => Math.atan2(u[0] * v[1] - u[1] * v[0], u[0] * v[0] + u[1] * v[1])
  for (const p of out) {
    for (const end of ['a', 'b'] as const) {
      const at = p[end]
      const q = out.find(o => o !== p && (near(o.a, at) || near(o.b, at)))
      if (!q) continue
      const far = near(q.a, at) ? q.b : q.a
      // Bend from the way in to the way out, positive towards local +z.
      const t =
        end === 'b'
          ? turn(p.d, unit([far[0] - at[0], far[1] - at[1]]))
          : turn(unit([at[0] - far[0], at[1] - far[1]]), p.d)
      const k = Math.abs(t) < 1.25 ? Math.tan(t / 2) : 0
      if (end === 'a') {
        p.ka = k
        p.na = q.w.kind
      } else {
        p.kb = -k
        p.nb = q.w.kind
        p.bend = t
      }
    }
    const stone = p.w.kind === 'stone'
    // Shell towers at clear bends out of town, else about every ninth length.
    if (stone && p.nb === 'stone' && p.bend < -0.36) p.tower = 'b'
    else if (stone && p.na !== 'gate' && p.nb !== 'gate' && p.w.id % 9 === 4 && p.len > 1.5) p.tower = 'mid'
  }
  return out
}

/** Builds a run of lengths into one kit, every vertex set onto the ground. */
class Mason {
  frame?: Frame
  /** Draped vertices follow the ground; level ones keep the height given. */
  mode: 'drape' | 'mitre' | 'level' = 'drape'
  /** A step of masonry stands level at this height instead of on the ground. */
  lift: number | null = null
  constructor(
    readonly m: HouseKit,
    readonly ground: Ground,
    readonly rich: boolean,
    readonly side: number
  ) {
    m.bend = p => {
      let [x, y, z] = p
      if (this.mode === 'level') return p
      const f = this.frame
      if (this.mode === 'mitre' && f) {
        const dx = x - f.cx,
          dz = z - f.cz
        let lx = dx * f.cos - dz * f.sin
        const lz = dx * f.sin + dz * f.cos
        if (lx > f.half - 1e-4) lx += lz * f.kb
        else if (lx < -f.half + 1e-4) lx += lz * f.ka
        x = f.cx + lx * f.cos + lz * f.sin
        z = f.cz + lz * f.cos - lx * f.sin
      }
      return [x, y + (this.lift ?? this.ground(x, z)), z]
    }
  }
  /** Run a build in the frame of a length from x0 to x1 of a piece. */
  span(p: Piece, x0: number, x1: number, ka: number, kb: number, build: (half: number, u0: number) => void) {
    const c = (x0 + x1) / 2
    const cx = p.mid[0] + p.d[0] * c,
      cz = p.mid[1] + p.d[1] * c
    const cos = Math.cos(p.yaw),
      sin = Math.sin(p.yaw)
    const half = (x1 - x0) / 2
    this.frame = { cx, cz, cos, sin, half, ka, kb }
    // Texture runs on in world space, so no seam shows between lengths.
    const u0 = cx * p.d[0] + cz * p.d[1]
    this.m.at(cx, 0, cz, p.yaw, () => build(half, u0))
    this.frame = undefined
    this.mode = 'drape'
    this.lift = null
  }

  /** An upright course of masonry along local x, facing +z or -z. Cells line
   * up with the world so the stones run on across the joints. */
  face(
    x0: number,
    x1: number,
    z0: number,
    z1: number,
    y0: number,
    y1: number,
    col: number,
    u0: number,
    out: 1 | -1,
    grime = 0.6,
    skin = Skin.Stone,
    burn = 0
  ) {
    const m = this.m
    const [cu, cv] = sheet
    const cuts = [x0]
    for (let k = Math.ceil((u0 + x0) / cu); k * cu < u0 + x1; k++) if (k * cu - u0 > x0 + 0.02) cuts.push(k * cu - u0)
    cuts.push(x1)
    const rows = [y0]
    for (let k = Math.ceil(y0 / cv); k * cv < y1; k++) if (k * cv > y0 + 0.02) rows.push(k * cv)
    rows.push(y1)
    const zAt = (y: number) => z0 + ((z1 - z0) * (y - y0)) / (y1 - y0 || 1)
    const shade = (y: number) => Math.min(1, grime + (1 - grime) * Math.max(0, Math.min(1, (y + 0.05) / 0.9)))
    // Smoke from fires on the walk blackens the upper courses in blotches.
    // The blotches belong to the corners of the world grid, so neighbouring
    // cells and lengths share them and no seam shows.
    const smoke = (x: number, y: number) =>
      burn
        ? 1 -
          burn *
            Math.max(0, Math.min(1, (y - 0.6) / 1.2)) *
            (0.35 + 0.65 * hash(Math.round(((u0 + x) / cu) * 3), Math.round((y / cv) * 3) + out * 17))
        : 1
    for (let j = 0; j < rows.length - 1; j++)
      for (let i = 0; i < cuts.length - 1; i++) {
        const a = cuts[i],
          b = cuts[i + 1],
          lo = rows[j],
          hi = rows[j + 1]
        const cell = Math.floor((u0 + (a + b) / 2) / cu),
          row = Math.floor((lo + hi) / 2 / cv)
        const ua = (u0 + a) / cu - cell,
          ub = (u0 + b) / cu - cell
        const va = lo / cv - row,
          vb = hi / cv - row
        const mu = (q: number) => (cell & 1 ? 1 - q : q),
          mv = (q: number) => (row & 1 ? q : 1 - q)
        const pts: Vec[] = [
          [a, lo, zAt(lo)],
          [b, lo, zAt(lo)],
          [b, hi, zAt(hi)],
          [a, hi, zAt(hi)],
        ]
        const uv: [number, number][] = [
          [mu(ua), mv(va)],
          [mu(ub), mv(va)],
          [mu(ub), mv(vb)],
          [mu(ua), mv(vb)],
        ]
        const k = 0.93 + 0.12 * hash(cell * 7 + out, row * 13 + Math.round(z0 * 10))
        const grad = [
          shade(lo) * smoke(a, lo),
          shade(lo) * smoke(b, lo),
          shade(hi) * smoke(b, hi),
          shade(hi) * smoke(a, hi),
        ]
        if (out > 0) m.face(pts, tint(col, k), skin, uv, grad)
        else
          m.face(
            [pts[1], pts[0], pts[3], pts[2]],
            tint(col, k),
            skin,
            [uv[1], uv[0], uv[3], uv[2]],
            [grad[1], grad[0], grad[3], grad[2]]
          )
      }
  }
  /** A level top from z0 to z1 along local x. */
  top(x0: number, x1: number, z0: number, z1: number, y: number, col: number, skin = Skin.Stone) {
    this.m.face(
      [
        [x0, y, z1],
        [x1, y, z1],
        [x1, y, z0],
        [x0, y, z0],
      ],
      col,
      skin,
      [
        [0, 0.2],
        [Math.min(1, (x1 - x0) / sheet[0]), 0.2],
        [Math.min(1, (x1 - x0) / sheet[0]), 0.2 + (z1 - z0) / sheet[1]],
        [0, 0.2 + (z1 - z0) / sheet[1]],
      ]
    )
  }
  /** An upright face across the wall at local x, from z0 to z1, with the
   * stone rows lined up as on the long faces. */
  cap(x: number, z0: number, z1: number, y0: number, y1: number, col: number, s: 1 | -1) {
    const [cu, cv] = sheet
    for (let k = Math.floor(y0 / cv); k * cv < y1; k++) {
      const lo = Math.max(y0, k * cv),
        hi = Math.min(y1, (k + 1) * cv)
      if (hi - lo < 0.005) continue
      const va = lo / cv - k,
        vb = hi / cv - k
      const pts: Vec[] = [
        [x, lo, z1],
        [x, lo, z0],
        [x, hi, z0],
        [x, hi, z1],
      ]
      const uv: [number, number][] = [
        [0.1, 1 - va],
        [0.1 + (z1 - z0) / cu, 1 - va],
        [0.1 + (z1 - z0) / cu, 1 - vb],
        [0.1, 1 - vb],
      ]
      this.m.face(
        s > 0 ? pts : [pts[1], pts[0], pts[3], pts[2]],
        col,
        Skin.Stone,
        s > 0 ? uv : [uv[1], uv[0], uv[3], uv[2]]
      )
    }
  }
  /** The end of a step of masonry where it stands above the next one. Each
   * band of the profile shows from the top of the lower step to its own. */
  riser(x: number, s: 1 | -1, below: (top: number) => number) {
    const bands: [number, number, number][] = [
      [-body - 0.06, -body, 0.42],
      [-body, 0.08, walk],
      [0.08, body, parapet],
      [body, body + 0.06, 0.42],
    ]
    for (const [z0, z1, top] of bands) {
      const y0 = Math.max(-0.9, below(top))
      if (top - y0 > 0.005) this.cap(x, z0, z1, y0, top, top > 0.5 ? pale : footing, s)
    }
  }

  /** Masonry curtain in level steps: courses stay horizontal on a slope and
   * the wall steps down with the ground, walk and footing too. The ends of a
   * length stand at the level of the ground where it meets the next one. */
  stone(p: Piece, x0: number, x1: number, ka: number, kb: number, openA: boolean, openB: boolean, wear = 0) {
    const r = new Random(p.w.id * 31 + 7)
    const g = (x: number) => this.ground(p.mid[0] + p.d[0] * x, p.mid[1] + p.d[1] * x)
    const level = (x: number) => Math.round(g(x) / course) * course
    let lo = Infinity,
      hi = -Infinity
    for (let i = 0; i <= 8; i++) {
      const y = g(x0 + ((x1 - x0) * i) / 8)
      lo = Math.min(lo, y)
      hi = Math.max(hi, y)
    }
    let k = Math.min(6, Math.ceil((hi - lo) / 0.3))
    if (level(x0) !== level(x1)) k = Math.max(k, 2)
    k = Math.max(1, k)
    const cuts = Array.from({ length: k + 1 }, (_, i) => x0 + ((x1 - x0) * i) / k)
    const steps = cuts.slice(1).map((b, i) => ({
      x0: cuts[i],
      x1: b,
      lift: i === 0 ? level(x0) : i === k - 1 ? level(x1) : level((cuts[i] + b) / 2),
      cut: undefined as number | undefined,
    }))
    if (k === 1) steps[0].lift = level(x0)
    // A breach: the longest step is thrown down to a ragged stump.
    if (wear > 1 && x1 - x0 > 1.2) {
      let at = 0
      steps.forEach((st, i) => {
        if (st.x1 - st.x0 > steps[at].x1 - steps[at].x0) at = i
      })
      const st = steps[at],
        c = (st.x0 + st.x1) / 2 + r.n(-0.15, 0.15) * (st.x1 - st.x0),
        w = Math.min(0.55, (st.x1 - st.x0) / 2 - 0.1)
      if (w > 0.2)
        steps.splice(
          at,
          1,
          { ...st, x1: c - w },
          { ...st, x0: c - w, x1: c + w, cut: r.n(0.85, 1.25) },
          { ...st, x0: c + w }
        )
    }
    const tops = (st: (typeof steps)[0]) => (top: number) =>
      st.cut === undefined ? top : top < 0.5 ? top : Math.min(top, st.cut)
    steps.forEach((st, i) => {
      const prev = steps[i - 1],
        next = steps[i + 1]
      // The neighbour's profile, seen from this step.
      const below = (o: (typeof steps)[0] | undefined, open: boolean) =>
        o ? (top: number) => tops(o)(top) + o.lift - st.lift : open ? () => -9 : undefined
      this.course(
        p,
        st,
        i === 0 ? ka : 0,
        i === steps.length - 1 ? kb : 0,
        below(prev, openA),
        below(next, openB),
        tops(st),
        r,
        wear
      )
    })
  }

  /** One level step of the curtain. */
  course(
    p: Piece,
    st: { x0: number; x1: number; lift: number; cut?: number },
    ka: number,
    kb: number,
    belowA: ((top: number) => number) | undefined,
    belowB: ((top: number) => number) | undefined,
    tops: (top: number) => number,
    r: Random,
    wear: number
  ) {
    const m = this.m,
      rich = this.rich,
      cut = st.cut
    this.span(p, st.x0, st.x1, ka, kb, (h, u0) => {
      this.lift = st.lift
      this.mode = 'mitre'
      const out = tops(parapet),
        inner = tops(walk)
      // Footing with a batter, green and dark where the rain splashes.
      this.face(-h, h, foot, body + 0.04, -0.9, 0.42, r.chance(0.5) ? mossy : footing, u0, 1, 0.45)
      this.face(-h, h, -foot, -body - 0.04, -0.9, 0.42, footing, u0, -1, 0.5)
      this.top(-h, h, body, body + 0.04, 0.42, tint(mossy, 0.9))
      this.top(-h, h, -body - 0.04, -body, 0.42, tint(footing, 1.05))
      // Ashlar up to the parapet outside, up to the walk inside.
      const soot = wear > 0 ? 0.86 : 1
      // Small things come by the metre, so short steps carry fewer.
      const per = (n: number) => Math.round(n * h + r.n(0, 0.99))
      const burn = wear > 0 ? 0.55 : 0
      this.face(-h, h, body, body, 0.42, out, tint(pale, soot), u0, 1, wear > 0 ? 0.6 : 0.82, Skin.Stone, burn)
      this.face(-h, h, -body, -body, 0.42, inner, tint(pale, 0.96 * soot), u0, -1, 0.75, Skin.Stone, burn * 0.6)
      if (cut === undefined) {
        this.face(-h, h, 0.08, 0.08, walk, parapet, tint(pale, 0.94), u0, -1, 0.9)
        this.top(-h, h, -body, 0.08, walk, tint(pale, 0.86))
        this.top(-h, h, 0.08, body + 0.02, parapet, coping)
      } else this.top(-h, h, -body, body, cut, tint(pale, 0.8))
      if (belowA) this.riser(-h, -1, belowA)
      if (belowB) this.riser(h, 1, belowB)
      this.mode = 'drape'
      if (cut !== undefined) {
        // Ragged stones on the stump, the rest thrown down on both sides.
        for (let i = 0; i < (rich ? 7 : 4); i++)
          m.box(
            r.n(-h + 0.1, h - 0.1),
            cut + r.n(0.02, 0.12),
            r.n(-body + 0.08, body - 0.08),
            r.n(0.16, 0.3),
            r.n(0.1, 0.2),
            r.n(0.14, 0.24),
            tint(pale, r.n(0.75, 0.95)),
            Skin.Stone,
            0.8
          )
        this.lift = null
        for (const s of [1, -1]) rubble(m, r, r.n(-h * 0.4, h * 0.4), s * r.n(0.6, 0.85), rich ? 8 : 4)
        this.lift = st.lift
      }
      // Merlons, every third with a loop, none quite like the next. A
      // battered length has lost some.
      const n = cut === undefined ? Math.max(1, Math.round((2 * h) / 0.56)) : 0,
        pitch = (2 * h) / Math.max(1, n)
      for (let i = 0; i < n; i++) {
        const x = -h + (i + 0.5) * pitch + r.n(-0.02, 0.02),
          w = pitch * r.n(0.54, 0.62),
          top = crest + r.n(-0.035, 0.02)
        if (wear > 0 && r.chance(0.3)) continue
        m.box(
          x,
          (parapet + top) / 2,
          body - 0.085,
          w,
          top - parapet,
          0.2,
          tint(pale, r.n(0.92, 1.04) * soot),
          Skin.Stone,
          0.86
        )
        m.box(x, top + 0.018, body - 0.085, w + 0.035, 0.04, 0.23, tint(coping, r.n(0.9, 1.0)), Skin.Stone, 0.9)
        if ((i + p.w.id) % 3 === 0) m.box(x, (parapet + top) / 2, body + 0.016, 0.036, 0.2, 0.02, 0x2f2a26)
      }
      // Proud and patched stones break the regular courses.
      for (let i = 0; i < per(rich ? 3.5 : 1.5); i++) {
        const y = r.n(0.55, 2.05)
        if (y > out - 0.1) continue
        m.box(
          r.n(-h + 0.15, h - 0.15),
          y,
          body + 0.012,
          r.n(0.16, 0.32),
          r.n(0.09, 0.15),
          0.03,
          tint(r.pick([pale, grey, coping, pale]), r.n(0.93, 1.06) * soot),
          Skin.Stone,
          0.9
        )
      }
      if (wear > 0) {
        // Cracks wander along the joints in short steps.
        for (let i = 0; i < per(rich ? 1.2 : 0.6); i++) {
          let x = r.n(-h + 0.2, h - 0.2),
            y = r.n(0.7, Math.max(0.8, out - 0.4))
          for (let k = 0; k < 4; k++) {
            const nx = x + r.n(-0.09, 0.09),
              ny = y + r.n(0.08, 0.16)
            m.beam([x, y, body + 0.006], [nx, ny, body + 0.006], 0.012, tint(0x4a433b, soot), 0.006)
            x = nx
            y = ny
          }
        }
      }
      if (rich) {
        // Moss on the footing, tufts and loose stones along the foot.
        for (let i = 0; i < per(2.5); i++)
          m.blob(
            r.n(-h, h),
            0.42,
            body + 0.03,
            r.n(0.07, 0.15),
            0.025,
            0.045,
            tint(0x5b6a2f, r.n(0.85, 1.15)),
            0.8,
            0.2
          )
        this.lift = null
        for (let i = 0; i < per(2); i++) {
          const s = r.chance(0.6) ? 1 : -1
          tussock(
            m,
            r.n(-h, h),
            0,
            s * r.n(0.42, 0.55),
            r.n(0.12, 0.2),
            p.w.id * 5 + i,
            tint(0x64813a, r.n(0.8, 1.15))
          )
        }
        for (let i = 0; i < per(wear > 0 ? 3 : 1); i++)
          m.blob(r.n(-h, h), 0.03, r.n(0.45, 0.6), r.n(0.05, 0.09), 0.04, 0.06, tint(grey, r.n(0.85, 1.1)), 0.7, 0.25)
        this.lift = st.lift
      }
      // The timber walk on the town side, on posts and knee braces.
      const deck = -body - 0.36
      if (cut === undefined) {
        m.box(0, walk - 0.03, (deck - body) / 2, 2 * h, 0.05, -deck - body + 0.01, tint(Oak, 0.92), Skin.Board, 0.8)
        m.box(0, walk - 0.08, deck + 0.04, 2 * h, 0.07, 0.07, Wood, Skin.Wood)
      }
      const posts = Math.max(1, Math.round((2 * h) / 1.0))
      for (let i = 0; i < posts && cut === undefined; i++) {
        const x = -h + ((i + 0.5) * 2 * h) / posts
        m.box(x, (walk - 0.5) / 2, deck + 0.04, 0.1, walk + 0.4, 0.1, tint(Wood, r.n(0.9, 1.08)), Skin.Wood, 0.7)
        m.beam([x, walk - 0.5, deck + 0.04], [x, walk - 0.1, -body - 0.01], 0.05, Wood)
      }
      if (rich && p.w.id % 6 === 1 && cut === undefined && st.x0 <= 0 && st.x1 >= 0) {
        // A ladder up to the walk.
        for (const s of [-1, 1])
          m.beam([0.3 * s, -0.3, deck - 0.62], [0.3 * s * 0.9, walk + 0.1, deck + 0.02], 0.045, Oak)
        for (let i = 1; i < 8; i++) {
          const t = i / 8
          m.box(0, t * walk, deck - 0.55 + t * 0.57, 0.52, 0.035, 0.035, Oak, Skin.Wood)
        }
      }
    })
  }

  /** Palisade: rough stakes of different girth, lean and height on an earth
   * bank, with rails and props on the town side. */
  timber(p: Piece, x0: number, x1: number, ka: number, kb: number, wear = 0) {
    const m = this.m,
      rich = this.rich,
      r = new Random(p.w.id * 17 + 3)
    this.span(p, x0, x1, ka, kb, (h, u0) => {
      // The bank thrown up from the ditch, lumpy and grown over. Its faces
      // look up a little more than they slope, so snow settles on it.
      this.mode = 'mitre'
      const across: [number, number, number][] = [
        [-0.62, -0.1, sod],
        [-0.34, 0.07, tint(soil, 1.08)],
        [-0.16, 0.15, soil],
        [0.18, 0.16, soil],
        [0.38, 0.07, tint(soil, 1.06)],
        [0.66, -0.1, sod],
      ]
      const n = Math.max(2, Math.round((2 * h) / 0.5))
      for (let i = 0; i < n; i++)
        for (let j = 0; j < across.length - 1; j++) {
          const lump = (k: number, q: number) => {
            const t = k / n
            const x = -h + 2 * h * t
            return 0.06 * Math.sin(t * Math.PI) * (hash(Math.round((u0 + x) * 3), q) - 0.5) * 2
          }
          const edge = (k: number, q: number) =>
            q === 0 || q === across.length - 1
              ? 0.18 * Math.sin((k / n) * Math.PI) * (hash(Math.round((u0 - h + (2 * h * k) / n) * 4), q + 7) - 0.5)
              : 0
          const pt = (k: number, q: number): Vec => [
            -h + (2 * h * k) / n,
            across[q][1] + lump(k, q),
            across[q][0] + edge(k, q),
          ]
          const [c0, c1] = [across[j][2], across[j + 1][2]]
          const slope = (across[j + 1][1] - across[j][1]) / (across[j + 1][0] - across[j][0])
          const up: Vec = [0, 1, -slope * 0.35]
          m.face(
            [pt(i, j + 1), pt(i + 1, j + 1), pt(i + 1, j), pt(i, j)],
            tint(j < 2 || j > 3 ? c0 : c1, r.n(0.92, 1.06)),
            Skin.Plain,
            undefined,
            undefined,
            [up, up, up, up]
          )
        }
      // Two split rails behind the stakes, joined at every bend.
      for (const y of [0.55, 1.2]) m.beam([-h, y, -0.17], [h, y, -0.17], 0.11, tint(Wood, r.n(0.9, 1.05)), 0.075)
      this.mode = 'drape'
      // Stakes side by side: girths first, then spread to fill the length.
      const girths: number[] = []
      let sum = 0
      while (sum < 2 * h) {
        const g = r.chance(0.15) ? r.n(0.155, 0.19) : r.n(0.075, 0.15)
        girths.push(g)
        sum += 2 * g + 0.012
      }
      const fit = (2 * h) / sum
      const sides = rich ? 7 : 5
      // A gap where the stakes were burnt or pulled down.
      const gap = wear > 1 ? [r.n(-h * 0.5, h * 0.2), 0] : null
      if (gap) gap[1] = gap[0] + r.n(0.5, 0.8)
      let at = -h
      const sway = r.n(0, 6)
      girths.forEach(girth => {
        const x = at + girth * fit
        at += (2 * girth + 0.012) * fit
        const z = r.n(-0.035, 0.035)
        // Neighbours lean together a little, as they settled in the bank.
        const lean: Vec = [0.045 * Math.sin((u0 + x) * 1.3 + sway) + r.n(-0.03, 0.03), 0, r.n(-0.045, 0.045)]
        let high = r.n(1.3, 1.9) + (r.chance(0.12) ? 0.16 : 0) - (r.chance(0.1) ? 0.22 : 0)
        const charred = wear > 0 && r.chance(wear > 1 ? 0.5 : 0.25)
        const bark = charred
          ? tint(0x43382e, r.n(0.85, 1.15))
          : r.chance(0.35)
            ? tint(0x857d6e, r.n(0.85, 1.12))
            : tint(r.chance(0.3) ? 0x8a6a48 : 0x775438, r.n(0.78, 1.18))
        if (gap && x > gap[0] && x < gap[1]) {
          // Burnt to a stump, or gone.
          if (r.chance(0.5)) return
          high = r.n(0.25, 0.6)
        } else if (wear > 0 && r.chance(0.08)) return
        const tip: Vec = [x + lean[0], high, z + lean[2]]
        m.tube([x, -0.45, z], tip, girth, girth * 0.92, bark, Skin.Wood, sides, false)
        // Splashed earth at the foot, and moss on some.
        const foot = r.n(0.14, 0.32)
        m.tube(
          [x, -0.06, z],
          [x + (lean[0] * foot) / high, foot, z + (lean[2] * foot) / high],
          girth * 1.04,
          girth * 1.0,
          r.chance(0.25) ? tint(0x5f6b36, r.n(0.85, 1.05)) : tint(0x5a4734, r.n(0.85, 1.1)),
          Skin.Wood,
          sides,
          false
        )
        if (high < 0.7 || r.chance(0.12)) {
          // Split or broken off.
          m.tube(
            tip,
            [tip[0], high + girth * 0.5, tip[2] + 0.02],
            girth * 0.92,
            girth * 0.55,
            tint(bark, high < 0.7 ? 0.6 : 1.15),
            Skin.Wood,
            sides,
            true
          )
          return
        }
        // Four or five strokes of the axe, never quite in the middle. The
        // point looks up, so snow lies on it in winter.
        const apex: Vec = [
          tip[0] + lean[0] * 0.4 + r.n(-0.04, 0.04),
          high + girth * r.n(1.0, 2.0),
          tip[2] + r.n(-0.04, 0.04),
        ]
        const cuts = r.chance(0.5) ? 4 : 5,
          turn = r.n(0, 1.5)
        for (let k = 0; k < cuts; k++) {
          const a = turn + (k * Math.PI * 2) / cuts,
            b = turn + ((k + 1) * Math.PI * 2) / cuts
          const pa: Vec = [
            tip[0] + Math.cos(a) * girth * 0.93,
            tip[1] - r.n(0, 0.04),
            tip[2] + Math.sin(a) * girth * 0.93,
          ]
          const pb: Vec = [
            tip[0] + Math.cos(b) * girth * 0.93,
            tip[1] - r.n(0, 0.04),
            tip[2] + Math.sin(b) * girth * 0.93,
          ]
          const mid = (a + b) / 2
          const side: Vec = [Math.cos(mid) * 0.8, 0.6, Math.sin(mid) * 0.8]
          m.face([pa, apex, pb], tint(bark, r.n(0.95, 1.1)), Skin.Wood, undefined, undefined, [side, [0, 1, 0], side])
        }
      })
      if (wear > 1 && gap)
        // Stakes thrown down outside the gap.
        for (let i = 0; i < 2; i++) {
          const x = r.n(gap[0], gap[1]),
            z = r.n(0.5, 0.9)
          m.beam([x - 0.6, 0.06, z], [x + 0.6, 0.1, z + r.n(-0.3, 0.3)], 0.12, tint(0x3a2f26, r.n(0.85, 1.1)))
        }
      // Props against the upper rail.
      const props = Math.max(1, Math.round((2 * h) / 1.2))
      for (let i = 0; i < props; i++) {
        const x = -h + ((i + 0.5) * 2 * h) / props
        m.beam([x, 0.05, -0.85], [x, 1.18, -0.24], 0.07, tint(Wood, r.n(0.85, 1.05)))
      }
      if (rich)
        for (let i = 0; i < 7; i++) {
          const s = i % 2 ? 1 : -1
          tussock(
            m,
            r.n(-h, h),
            0,
            s * r.n(0.45, 0.68),
            r.n(0.13, 0.2),
            p.w.id * 3 + i,
            tint(0x6a8a3c, r.n(0.8, 1.15))
          )
        }
    })
  }

  /** Half-round tower open to the town, standing level on its own footing. */
  shell(at: Point, yaw: number, id: number) {
    const m = this.m,
      r = new Random(id * 13 + 1),
      R = 0.72,
      n = this.rich ? 14 : 10
    let low = Infinity
    for (const [dx, dz] of [
      [0, 0],
      [R, 0],
      [-R, 0],
      [0, R],
    ])
      low = Math.min(
        low,
        this.ground(at[0] + dx * Math.cos(yaw) + dz * Math.sin(yaw), at[1] + dz * Math.cos(yaw) - dx * Math.sin(yaw))
      )
    this.mode = 'level'
    const top = parapet + 0.35
    m.at(at[0], low, at[1], yaw, () => {
      const ring = (k: number, rr: number): Vec => [
        Math.cos((k * Math.PI) / n) * rr,
        0,
        Math.sin((k * Math.PI) / n) * rr,
      ]
      const arc = Math.PI * R
      for (let k = 0; k < n; k++) {
        const a = ring(k, R),
          b = ring(k + 1, R),
          fa = ring(k, R + 0.08),
          fb = ring(k + 1, R + 0.08)
        const seg = arc / n / sheet[0]
        let u = ((k * arc) / n / sheet[0]) % 1
        if (u + seg > 1) u = 1 - seg
        const cv = sheet[1]
        const band = (y0: number, y1: number, p: Vec, q: Vec, col: number, g: number) => {
          for (let j = Math.floor(y0 / cv); j * cv < y1; j++) {
            const lo = Math.max(y0, j * cv),
              hi = Math.min(y1, (j + 1) * cv)
            const ga = g + (1 - g) * ((lo - y0) / (y1 - y0)),
              gb = g + (1 - g) * ((hi - y0) / (y1 - y0))
            m.face(
              [
                [q[0], lo, q[2]],
                [p[0], lo, p[2]],
                [p[0], hi, p[2]],
                [q[0], hi, q[2]],
              ],
              tint(col, 0.94 + 0.1 * hash(k, id)),
              Skin.Stone,
              [
                [u + seg, 1 - (lo / cv - j)],
                [u, 1 - (lo / cv - j)],
                [u, 1 - (hi / cv - j)],
                [u + seg, 1 - (hi / cv - j)],
              ],
              [ga, ga, gb, gb]
            )
          }
        }
        band(-1.0, 0.45, fa, fb, footing, 0.5)
        band(0.45, top, a, b, pale, 0.8)
        // The walk inside, level with the wall walk.
        const deck = [[0, walk, 0], b, a].map(q => [q[0] * 0.92, walk, q[2] * 0.92] as Vec)
        m.face(
          deck,
          tint(Oak, 0.9),
          Skin.Board,
          deck.map(q => [0.5 + q[0] / sheet[0], 0.5 + q[2] / sheet[1]])
        )
        if (k % 2 === 0) {
          const c = ring(k + 0.5, R + 0.01)
          m.at(c[0], 0, c[2], Math.PI / 2 - ((k + 0.5) * Math.PI) / n, () => {
            m.box(0, top + 0.17, -0.08, 0.26, 0.34, 0.2, tint(pale, r.n(0.92, 1.04)), Skin.Stone, 0.86)
            m.box(0, top + 0.36, -0.08, 0.3, 0.045, 0.24, coping, Skin.Stone)
            if (k % 4 === 2) m.box(0, 1.25, 0.012, 0.045, 0.32, 0.02, Ink)
          })
        }
      }
      m.box(0, 0.44, 0, 2 * R + 0.22, 0.03, 0.02, footing)
      for (const s of [-1, 1]) m.box(s * R, (top - 1.0) / 2, -0.04, 0.12, top + 1.0, 0.14, pale, Skin.Stone, 0.85)
    })
    this.mode = 'drape'
  }

  /** Poles, a plank and a ladder against the length the masons just set,
   * with stone or stakes still lying ready at its foot. */
  scaffold(p: Piece) {
    const m = this.m,
      r = new Random(p.w.id * 5 + 2),
      h = p.len / 2,
      stone = p.w.kind === 'stone',
      top = stone ? 1.25 : 0.9,
      z = stone ? -body - 0.55 : -0.7
    this.span(p, -h, h, 0, 0, () => {
      for (const x of [-h + 0.3, h - 0.3]) {
        for (const dz of [0, -0.45])
          m.beam([x, -0.1, z + dz], [x + r.n(-0.03, 0.03), top + 0.75, z + dz], 0.05, tint(0xa58a62, r.n(0.85, 1.05)))
        m.beam([x, top - 0.04, z + 0.06], [x, top - 0.04, z - 0.5], 0.04, Wood)
      }
      for (const dz of [0, -0.45])
        m.beam([-h + 0.22, top + 0.5, z + dz], [h - 0.22, top + 0.45, z + dz], 0.035, tint(0xa58a62, 0.9))
      for (let i = 0; i < 3; i++)
        m.box(0, top, z - 0.04 - i * 0.15, 2 * h - 0.5, 0.035, 0.14, tint(Oak, r.n(0.95, 1.1)), Skin.Board, 0.8)
      // A ladder up to the plank.
      for (const s of [-1, 1])
        m.beam([0.5 + 0.18 * s, 0, z - 1.05], [0.5 + 0.18 * s, top + 0.35, z - 0.42], 0.035, Oak)
      for (let i = 1; i < 6; i++) {
        const t = i / 6
        m.box(0.5, t * (top + 0.35), z - 1.05 + t * 0.63, 0.34, 0.03, 0.03, Oak, Skin.Wood)
      }
      if (stone) {
        for (let i = 0; i < 7; i++)
          m.box(
            -0.5 + (i % 4) * 0.2 + r.n(-0.03, 0.03),
            0.07 + Math.floor(i / 4) * 0.13,
            z - 0.9 + r.n(-0.05, 0.05),
            r.n(0.16, 0.22),
            0.12,
            r.n(0.12, 0.16),
            tint(pale, r.n(0.9, 1.05)),
            Skin.Stone,
            0.8
          )
        m.cylinder(-0.95, 0, z - 0.75, 0.17, 0.2, 0.2, tint(Oak, 0.85), 9, Skin.Wood, 0.7, false)
        m.cylinder(-0.95, 0.17, z - 0.75, 0.16, 0.16, 0.01, 0xd8d0c0, 9)
      } else
        for (let i = 0; i < 4; i++) {
          const y = 0.1 + (i > 2 ? 0.17 : 0)
          m.beam(
            [-0.9, y, z - 0.8 - (i % 3) * 0.2],
            [0.6, y, z - 0.85 - (i % 3) * 0.2],
            0.16,
            tint(0x775438, r.n(0.85, 1.05))
          )
        }
    })
  }

  /** Town gate: a stone tower with a vaulted passage, an oak storey and a
   * steep roof, so it reads as a gate from far off. */
  gate(p: Piece) {
    const wear = wearOf(p.w)
    const m = this.m,
      L = p.len,
      W = Math.min(2.5, L - 0.5),
      flank = (L - W) / 2
    // Flanks fill the rest of the length as wall of the kind next door.
    const stone = p.na === 'stone' || p.nb === 'stone'
    if (flank > 0.05) {
      if (stone) {
        this.stone(p, -L / 2, -W / 2 + 0.2, p.ka, 0, p.na !== 'stone', false, wear)
        this.stone(p, W / 2 - 0.2, L / 2, 0, p.kb, false, p.nb !== 'stone', wear)
      } else {
        this.timber(p, -L / 2, -W / 2 + 0.25, p.ka, 0, wear)
        this.timber(p, W / 2 - 0.25, L / 2, 0, p.kb, wear)
      }
    }
    // Level with the road at its middle, where the pitch kettle stands.
    const low = this.ground(...p.mid)
    this.mode = 'level'
    m.at(p.mid[0], low, p.mid[1], p.yaw, () => tower(m, p, W, this.rich, this.side, wear))
    this.mode = 'drape'
  }
}

/** A heap of thrown-down stones: a low mound with blocks lying every way. */
function rubble(m: HouseKit, r: Random, x: number, z: number, n: number) {
  m.blob(x, 0, z, 0.28, 0.1, 0.22, tint(grey, r.n(0.8, 0.95)), 0.7, 0.3, Skin.Stone)
  for (let i = 0; i < n; i++) {
    const a = r.n(0, tau),
      d = r.n(0, 0.32)
    m.at(x + Math.sin(a) * d, 0, z + Math.cos(a) * d * 0.8, r.n(0, tau), () =>
      m.box(
        0,
        0.1 - d * 0.18,
        0,
        r.n(0.15, 0.28),
        r.n(0.1, 0.18),
        r.n(0.14, 0.24),
        tint(r.pick([pale, grey, pale]), r.n(0.72, 0.95)),
        Skin.Stone,
        0.75
      )
    )
  }
}

/** The gate tower in its own frame: local +z looks out, the road runs along z. */
function tower(m: HouseKit, p: Piece, W: number, rich: boolean, side: number, wear: number) {
  const w = p.w,
    back = -0.8,
    front = 0.75,
    D = front - back,
    zc = (front + back) / 2,
    r = Math.min(0.68, W / 2 - 0.18),
    spring = 1.22,
    rise = 2.12,
    pier = W / 2 - r
  // Piers from deep in the ground to the fighting platform.
  for (const s of [-1, 1]) {
    masonry(m, s * (r + pier / 2), -1.2, zc, pier, 1.2 + rise, D, pale, 0.6)
    masonry(m, s * (r + pier / 2), -1.2, zc, pier + 0.1, 1.55, D + 0.1, footing, 0.45, 0.05)
  }
  const head = spring + r + 0.16
  masonry(m, 0, head, zc, 2 * r + 0.02, rise - head, D, pale, 0.9)
  arch(m, 0, spring, zc, r, 0.16, D + 0.02, 13, coping)
  // Spandrels between the arch and the stones above it, on both faces.
  for (const f of [front, back])
    for (const s of [-1, 1]) {
      const q = (k: number): Vec => {
        const u = (k * r) / 8
        return [s * u, spring + Math.sqrt(Math.max(0, (r + 0.16) ** 2 - u * u)), f + (f > 0 ? 0.001 : -0.001)]
      }
      for (let k = 0; k < 8; k++) {
        const a = q(k),
          b = q(k + 1)
        const pts: Vec[] = [a, b, [b[0], head, b[2]], [a[0], head, a[2]]]
        m.face(s * (f > 0 ? 1 : -1) > 0 ? pts : [pts[1], pts[0], pts[3], pts[2]], pale, Skin.Stone, [
          [0.5 + a[0] / sheet[0], 1 - a[1] / sheet[1]],
          [0.5 + b[0] / sheet[0], 1 - b[1] / sheet[1]],
          [0.5 + b[0] / sheet[0], 1 - head / sheet[1]],
          [0.5 + a[0] / sheet[0], 1 - head / sheet[1]],
        ])
      }
    }
  // Long and short corner stones.
  const q = new Random(w.id * 3 + 11)
  for (const sx of [-1, 1])
    for (const sz of [back, front])
      for (let i = 0; i < 7; i++) {
        const long = i % 2 === 0,
          a = long ? 0.34 : 0.2,
          b = long ? 0.2 : 0.34
        const y = 0.36 + i * 0.25
        m.box(
          sx * (W / 2 - a / 2 + 0.02),
          y + 0.12,
          sz + (sz > 0 ? 1 : -1) * (0.02 - b / 2),
          a,
          0.23,
          b,
          tint(coping, q.n(0.88, 1.02)),
          Skin.Plaster,
          0.92
        )
      }
  // Stone sill and the cart ruts through the passage.
  m.box(0, 0.01, zc, 2 * r - 0.06, 0.04, D + 0.2, tint(footing, 1.1), Skin.Stone, 0.8)
  // Leaves: open, they lie back against the passage; shut, they fill it.
  for (const s of [-1, 1]) {
    const hinge: Vec = [s * (r - 0.04), 0, front - 0.32]
    const turn = w.open ? s * -1.5 : 0
    m.at(hinge[0], 0.02, hinge[2], turn, () => {
      const leaf = r - 0.05,
        boards = 4
      for (let i = 0; i < boards; i++) {
        const x = (-s * ((i + 0.5) * leaf)) / boards
        // Each board stops under the vault where it stands.
        const across = Math.abs(hinge[0] + x * Math.cos(turn)) + 0.03
        const hgt = spring + Math.sqrt(Math.max(0, r * r - across * across)) - 0.06
        m.box(x, hgt / 2, 0, leaf / boards - 0.012, hgt, 0.06, tint(Oak, 0.88 + (i % 3) * 0.06), Skin.Wood, 0.65)
      }
      for (const y of [0.3, 0.95]) m.box(-s * leaf * 0.5, y, 0.04, leaf * 0.92, 0.055, 0.02, Metal)
      m.blob(-s * leaf * 0.82, 0.85, 0.06, 0.04, 0.04, 0.02, Gold)
    })
  }
  if (w.iron) {
    // Portcullis in its groove: lifted under the vault, or down to the sill.
    const y0 = w.open ? spring + 0.25 : 0
    for (let i = -4; i <= 4; i++) {
      const x = (i * r) / 4.6
      const lim = spring + Math.sqrt(Math.max(0, r * r - x * x))
      if (lim - y0 < 0.1) continue
      m.box(x, (y0 + lim) / 2, front - 0.16, 0.05, lim - y0, 0.05, Metal)
      m.cylinder(x, y0 - 0.1, front - 0.16, 0.004, 0.035, 0.11, Metal, 4)
    }
    for (const dy of [0.35, 0.85, 1.35])
      if (y0 + dy < spring + r - 0.1) m.box(0, y0 + dy, front - 0.16, 2 * r - 0.06, 0.05, 0.06, tint(Metal, 0.8))
  }
  // Lanterns and the arms of the town over the arch.
  for (const s of [-1, 1]) {
    sconce(m, s * (r + 0.3), 1.2, front)
    shield(m, s * (r + pier / 2), 1.78, front + 0.005, 0.8, side)
  }
  // Fighting platform with a parapet and a corbelled pitch hole at the front.
  m.box(0, rise + 0.03, zc, W + 0.08, 0.07, D + 0.08, tint(pale, 0.95), Skin.Stone)
  const n = Math.round(W / 0.5)
  for (let i = 0; i < n; i++) {
    const x = -W / 2 + ((i + 0.5) * W) / n
    if (Math.abs(x) < 0.35 || (wear > 0 && (i * 7 + w.id) % 3 === 0)) continue
    m.box(
      x,
      rise + 0.22,
      front - 0.06,
      (W / n) * 0.6,
      0.34,
      0.16,
      tint(pale, 0.96 + (i % 3) * 0.03),
      Skin.Stone,
      0.85
    )
  }
  for (const s of [-1, 1]) {
    m.box(s * 0.32, rise - 0.12, front + 0.12, 0.12, 0.2, 0.26, pale, Skin.Stone, 0.8)
    m.box(s * 0.32, rise - 0.28, front + 0.06, 0.1, 0.14, 0.14, pale, Skin.Stone, 0.8)
  }
  m.box(0, rise + 0.02, front + 0.16, 0.8, 0.06, 0.32, tint(pale, 0.92), Skin.Stone)
  // The oak storey and its roof, set back from the platform.
  const sw = W - 0.2,
    sd = 1.0,
    sz = back + 0.08 + sd / 2
  m.at(0, rise + 0.06, sz, 0, () => timbered(m, sw, 1.0, sd, 0.08, side, rich))
  m.at(0, rise + 1.06, sz, Math.PI / 2, () => {
    steep(m, sd + 0.16, sw + 0.16, 1.25, roofing(side), rich)
  })
  m.flag(sw / 2 - 0.25, rise + 1.06 + 1.1, sz, 0.62, side)
  // A lantern under the vault lights the passage at night.
  m.box(0, spring + r - 0.02, zc, 0.03, 0.2, 0.03, Metal)
  m.blob(0, spring + r - 0.2, zc, 0.06, 0.08, 0.06, 0xf2c46a, 0.9, 0.05)
  m.lamp(0, spring + r - 0.22, zc)
  if (wear > 0) {
    // Stones knocked from the parapet lie at the foot.
    rubble(m, q, -r - pier * 0.5, front + 0.55, rich ? 7 : 4)
  }
}

/** One part of a town's wall to build, cache and draw: a run of lengths or a gate. */
export interface Rampart {
  key: string
  /** Id of the gate, which picks as a whole. */
  gate?: number
  build: () => {
    kit: HouseKit
    picks: { id: number; at: Point; yaw: number; len: number; high: number; y: number }[]
  }
}

/** Runs of a few lengths each, in the order the masons built them, so a new
 * length changes only the last run. */
export function ramparts(
  walls: Wall[],
  home: Point,
  side: number,
  ground: Ground,
  detail: number,
  next?: { a: Point; b: Point }
): Rampart[] {
  const all = pieces(walls, home),
    rich = detail >= 2,
    out: Rampart[] = []
  const runs: Piece[][] = []
  for (const p of all) {
    if (p.w.kind === 'gate') {
      const g = p
      out.push({
        key: [
          'g',
          side,
          detail,
          g.w.id,
          g.a,
          g.b,
          g.w.open,
          g.w.iron,
          g.na,
          g.nb,
          g.ka.toFixed(2),
          g.kb.toFixed(2),
          ground(...g.mid).toFixed(2),
          wearOf(g.w),
        ].join(':'),
        gate: g.w.id,
        build: () => {
          const kit = new HouseKit()
          new Mason(kit, ground, rich, side).gate(g)
          kit.bend = undefined
          return { kit, picks: [] }
        },
      })
      continue
    }
    const last = runs.at(-1)
    if (!last || last.length >= 16) runs.push([p])
    else last.push(p)
  }
  // The length just set, while the masons go on to the next stake.
  const fresh = next && all.find(p => p.w.id === walls.at(-1)?.id && p.w.kind !== 'gate')
  if (fresh && [fresh.a, fresh.b].some(q => near(q, next.a) || near(q, next.b)))
    out.push({
      key: ['f', side, detail, fresh.w.id, fresh.w.kind, ground(...fresh.mid).toFixed(2)].join(':'),
      build: () => {
        const kit = new HouseKit()
        new Mason(kit, ground, rich, side).scaffold(fresh)
        kit.bend = undefined
        return { kit, picks: [] }
      },
    })
  runs.forEach((run, i) => {
    const key = run
      .map(p =>
        [
          p.w.id,
          p.w.kind,
          p.a,
          p.b,
          p.ka.toFixed(2),
          p.kb.toFixed(2),
          p.na,
          p.nb,
          p.tower,
          ground(...p.mid).toFixed(2),
          wearOf(p.w),
        ].join(',')
      )
      .join('|')
    out.push({
      key: ['r', side, i, detail, key].join(':'),
      build: () => {
        const kit = new HouseKit()
        const mason = new Mason(kit, ground, rich, side)
        const picks = []
        for (const p of run) {
          const h = p.len / 2
          const shut = (k?: Fort) => k === 'stone' || k === 'gate'
          if (p.w.kind === 'stone') mason.stone(p, -h, h, p.ka, p.kb, !shut(p.na), !shut(p.nb), wearOf(p.w))
          else mason.timber(p, -h, h, p.ka, p.kb, wearOf(p.w))
          if (p.tower === 'mid') mason.shell([p.mid[0] - p.d[1] * body, p.mid[1] + p.d[0] * body], p.yaw, p.w.id)
          else if (p.tower === 'b') {
            const a = p.yaw - p.bend / 2
            mason.shell([p.b[0] + Math.sin(a) * body * 0.6, p.b[1] + Math.cos(a) * body * 0.6], a, p.w.id)
          }
          picks.push({
            id: p.w.id,
            at: p.mid,
            yaw: p.yaw,
            len: p.len,
            high: p.w.kind === 'stone' ? crest : 1.8,
            y: ground(...p.mid),
          })
        }
        kit.bend = undefined
        return { kit, picks }
      },
    })
  })
  return out
}

/** A single length on flat ground, for the pale plan of a wall not yet built. */
export function lengthModel(w: Wall, side: number) {
  const kit = new HouseKit()
  const p: Piece = {
    w,
    a: [-1, 0],
    b: [1, 0],
    len: Math.hypot(w.b[0] - w.a[0], w.b[1] - w.a[1]),
    d: [1, 0],
    mid: [0, 0],
    yaw: 0,
    ka: 0,
    kb: 0,
    bend: 0,
  }
  p.a = [-p.len / 2, 0]
  p.b = [p.len / 2, 0]
  const mason = new Mason(kit, () => 0, false, side)
  if (w.kind === 'gate') {
    p.na = p.nb = 'stone'
    mason.gate(p)
  } else if (w.kind === 'stone') mason.stone(p, -p.len / 2, p.len / 2, 0, 0, true, true)
  else mason.timber(p, -p.len / 2, p.len / 2, 0, 0)
  kit.bend = undefined
  return kit
}
