import * as T from 'three'
import { Skin, cells, glassOf } from './materials'
import { tint } from './palette'
import { tau } from './random'

export type Vec = [number, number, number]
type UV = [number, number]
export type FineWork = (target: Kit, royal: boolean) => void
/** The outline of one loose thing: its centre in the frame of the whole kit,
 * the half sizes along its own axes, turned by `yaw`, and its lowest and
 * highest point. clearance.ts checks them against walls, ways and ground. */
export interface Thing {
  kind: string
  at: Vec
  yaw: number
  half: [number, number]
  lo: number
  hi: number
  /** Where it meets the ground: its lowest point, or 0 for a post driven in. */
  foot: number
}
export const plus = (a: Vec, b: Vec): Vec => [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
const delta = (a: Vec, b: Vec): Vec => [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
const times = (a: Vec, k: number): Vec => [a[0] * k, a[1] * k, a[2] * k]
const cross = (a: Vec, b: Vec): Vec => [
  a[1] * b[2] - a[2] * b[1],
  a[2] * b[0] - a[0] * b[2],
  a[0] * b[1] - a[1] * b[0],
]
const dot = (a: Vec, b: Vec) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
const unit = (a: Vec) => times(a, 1 / (Math.hypot(...a) || 1))
export function radial(x: number, y: number, z: number, r: number, a: number): Vec {
  return [x + Math.sin(a) * r, y, z + Math.cos(a) * r]
}
const linear = Array.from({ length: 256 }, (_, i) => new T.Color((i << 16) | (i << 8) | i).r)
const uv: UV[] = [
  [0, 1],
  [1, 1],
  [1, 0],
  [0, 0],
]
const up: Vec = [0, 1, 0]
/** Welded spheres of increasing fineness. Lumpy bodies get their normals
 * from the displaced surface, so sacks, loaves and boulders look modelled
 * instead of folded from paper. */
const spheres = [0, 1, 2, 3].map(detail => {
  const src = new T.IcosahedronGeometry(1, detail).getAttribute('position')
  const seen = new Map<string, number>()
  const points: Vec[] = [],
    index: number[] = []
  for (let i = 0; i < src.count; i++) {
    const p: Vec = [src.getX(i), src.getY(i), src.getZ(i)]
    const key = p.map(n => Math.round(n * 1e4)).join()
    let id = seen.get(key)
    if (id === undefined) {
      seen.set(key, (id = points.length))
      points.push(p)
    }
    index.push(id)
  }
  return { points, index }
})
/** Oak, spruce and bark tones. Parts painted in them carry a grain even
 * where a builder only asked for a colour. */
const timbered = new Map<number, boolean>()
function woody(c: number) {
  let known = timbered.get(c)
  if (known === undefined) {
    const r = (c >> 16) & 255,
      g = (c >> 8) & 255,
      b = c & 255
    const hue = (g - b) / Math.max(1, r - b)
    known = r > g && g > b && r < 0xb0 && r > 1.45 * b && r - b > 24 && hue > 0.2 && hue < 0.62
    timbered.set(c, known)
  }
  return known
}
const hash = (n: number) => {
  const s = Math.sin(n * 127.1) * 43758.5453
  return s - Math.floor(s)
}
/** One sheet of the atlas covers this many metres. */
const span: Partial<Record<Skin, UV>> = {
  [Skin.Wood]: [1.5, 0.44],
  [Skin.Stone]: [1.7, 1.55],
  [Skin.Rock]: [1.3, 1.3],
}
const defaultUv: UV[] = [
  [0, 1],
  [1, 1],
  [0.5, 0],
]

/** Some drivers paint a surface black when its texture coordinate is the
 * same in every corner. Such a sheet is moved a little under its points. */
const still = (uvs: UV[]) => uvs.every(q => q[0] === uvs[0][0] && q[1] === uvs[0][1])

/** Small construction kit. Geometry is written straight into a single draw
 * buffer, including windows, beams, roof tiles, arches and their local frames. */
type Door = { at: Vec; yaw: number; w: number }
/** Ways to move a thing that does not fit: towards the house, then along it. */
const nudges = [
  [0, 0],
  [0.07, 0],
  [0.14, 0],
  [0.21, 0],
  [0, 0.15],
  [0, -0.15],
  [0.1, 0.3],
  [0.1, -0.3],
]
export class Kit {
  private coords: number[] = []
  private normal: number[] = []
  private colors: number[] = []
  private tex: number[] = []
  private indices: number[] = []
  /** Per vertex: offset to the point a part grows from, and its kind. */
  private anchors: number[] = []
  /** While set, every face grows from this point of the current frame:
   * leaves, blossom and snow that come and go with the year (canopy.ts). */
  anchor?: { at: Vec; kind: number }
  private origin: Vec = [0, 0, 0]
  private sin = 0
  private cos = 1
  private scale = 1
  /** Worn edges on beams and ashlar, finer turned work. */
  static soft = true
  /** While set, every outermost `thing` leaves its outline here. */
  static tally: Thing[] | null = null
  /** Height of the ground over the floor of the kit at a point of it, NaN
   * where the house itself stands. Set while a house is raised. */
  static ground: ((x: number, z: number) => number) | null = null
  /** How far a point of the kit lies from the nearest way, while set. A
   * house's own way counts only outside its doorstep: nobody walks the rest. */
  static lane: ((x: number, z: number) => number) | null = null
  /** Fittings a house can do without where a way runs through their place. */
  static readonly spare = new Set(['table', 'timber', 'firewood', 'trough', 'haystack', 'stook', 'stall', 'anvil'])
  /** Small things nobody leaves standing on a way. */
  static readonly loose = new Set(['barrel', 'crate', 'sack', 'basket', 'bucket', 'tool', 'ladder', 'bale', 'block'])
  /** Decks and stages built so far in this house: what stands on them
   * keeps its height and may stand over water. */
  static decks: Thing[] = []
  /** What already stands on the floor of this house: a thing moved to fit
   * must not move into one of them. */
  static placed: Thing[] = []
  /** Of those, the ones moved to fit: nothing may be built into them later. */
  private static moved = new WeakSet<Thing>()
  /** The doors of the house whose fine work is being done. */
  private static doors: Door[] | null = null
  /** Things that follow the ground by themselves, post by post. */
  static readonly follows = new Set(['fence'])
  private static within = false
  readonly work: FineWork[] = []
  /** Lets an old house settle: moves finished vertices, never the frames. */
  bend?: (p: Vec) => Vec
  /** Defer expensive joinery until the viewer is within a few houses.
   * Capture only this coordinate frame, never the source vertex arrays. */
  finish(work: FineWork) {
    const origin = this.origin,
      angle = Math.atan2(this.sin, this.cos),
      scale = this.scale,
      bend = this.bend,
      // Fine work inside a thing moves with it; loose fine work finds the ground itself.
      ground = Kit.within ? null : Kit.ground,
      lane = Kit.within ? null : Kit.lane,
      placed = Kit.placed,
      doors = (this as { doors?: Door[] }).doors ?? Kit.doors
    this.work.push((k, royal) => {
      const was = [Kit.ground, Kit.lane, Kit.placed, Kit.doors] as const
      k.bend = bend
      Kit.ground = ground
      Kit.lane = lane
      Kit.placed = placed
      Kit.doors = doors
      try {
        k.at(...origin, angle, () => work(k, royal), scale)
      } finally {
        ;[Kit.ground, Kit.lane, Kit.placed, Kit.doors] = was
        k.bend = undefined
      }
    })
  }
  /** Build one loose thing, a cart or a barrel, along the current axes.
   * With `Kit.ground` set, a thing on the floor of the yard is let down
   * onto the ground, or left out where it would hang over a bank. */
  thing(kind: string, build: () => void) {
    if ((!Kit.tally && !Kit.ground && !Kit.lane) || Kit.within) return build()
    const from = this.coords.length,
      faces = this.indices.length,
      jobs = this.work.length
    Kit.within = true
    try {
      build()
    } finally {
      Kit.within = false
    }
    if (this.coords.length === from) return
    const o = this.origin,
      c = this.cos,
      s = this.sin,
      lo = [Infinity, Infinity, Infinity],
      hi = [-Infinity, -Infinity, -Infinity]
    for (let i = from; i < this.coords.length; i += 3) {
      const dx = this.coords[i] - o[0],
        dz = this.coords[i + 2] - o[2]
      const p = [dx * c - dz * s, this.coords[i + 1], dx * s + dz * c]
      for (let a = 0; a < 3; a++) {
        lo[a] = Math.min(lo[a], p[a])
        hi[a] = Math.max(hi[a], p[a])
      }
    }
    const u = (lo[0] + hi[0]) / 2,
      v = (lo[2] + hi[2]) / 2
    const half: [number, number] = [(hi[0] - lo[0]) / 2, (hi[2] - lo[2]) / 2]
    const at = (x: number, z: number): [number, number] => [o[0] + x * c + z * s, o[2] + z * c - x * s]
    let foot = Math.max(lo[1], 0)
    const drop = () => {
      this.coords.length = this.normal.length = from
      this.colors.length = from
      this.tex.length = (from / 3) * 2
      this.anchors.length = Math.min(this.anchors.length, (from / 3) * 4)
      this.indices.length = faces
      this.work.length = jobs
    }
    const [x0, z0] = at(u, v)
    const decked = Kit.decks.some(
      d => lo[1] > d.lo - 0.02 && Math.abs(x0 - d.at[0]) < d.half[0] && Math.abs(z0 - d.at[2]) < d.half[1]
    )
    const way = decked || kind === 'deck' ? null : Kit.loose.has(kind) || Kit.spare.has(kind) ? Kit.lane : null
    const ground =
      decked || kind === 'deck' || !(lo[1] < 0.03 && lo[1] > -0.2) || Kit.follows.has(kind) ? null : Kit.ground
    // How far the thing must be raised where it stands moved by (ox, oz),
    // or null where it cannot stand: on a way, over a bank, in a wall.
    const settle = (ox: number, oz: number, moved: boolean): number | null => {
      const point = (a: number, b: number): [number, number] => {
        const [px, pz] = at(u + a * half[0], v + b * half[1])
        return [px + ox, pz + oz]
      }
      // Moved, it keeps out of the others and of the way in at a door; even
      // where it was put, it keeps out of one moved there before.
      const doors = moved && lo[1] < 0.5 ? ((this as { doors?: Door[] }).doors ?? Kit.doors ?? []) : []
      const blocks = [
        ...(lo[1] < 0.03 ? Kit.placed.filter(t => moved || Kit.moved.has(t)) : []),
        ...doors.map(d => ({
          at: [d.at[0] + 0.32 * Math.sin(d.yaw), 0, d.at[2] + 0.32 * Math.cos(d.yaw)],
          yaw: d.yaw,
          half: [d.w / 2 + 0.03, 0.27],
        })),
      ]
      if (blocks.length)
        for (const t of blocks) {
          const tc = Math.cos(t.yaw),
            ts = Math.sin(t.yaw)
          for (const a of [-1, 0, 1])
            for (const b of [-1, 0, 1]) {
              const [px, pz] = point(a, b),
                dx = px - t.at[0],
                dz = pz - t.at[2]
              if (Math.abs(dx * tc - dz * ts) < t.half[0] && Math.abs(dx * ts + dz * tc) < t.half[1]) return null
            }
        }
      if (way && lo[1] < 0.03) {
        let on = 0
        // A stall or a pile needs a finer net than a bucket: a way may cross its corner.
        const net = half[0] + half[1] > 0.5 ? [-0.7, -0.35, 0, 0.35, 0.7] : [-0.7, 0, 0.7]
        for (const a of net) for (const b of net) if (way(...point(a, b)) < -0.04) on++
        if (on >= 2) return null
      }
      if (!ground) return 0
      const all = [
        [0, 0],
        [-1, -1],
        [1, -1],
        [1, 1],
        [-1, 1],
      ].map(([a, b]) => ground(...point(a * 0.85, b * 0.85)))
      const under = all.filter(h => !Number.isNaN(h))
      // Moved, it must not go in at a wall.
      if (moved && under.length < 5) return null
      // Against the wall of an open shed only the samples outside count.
      if (under.length < 3) return 0
      const low = Math.min(...under),
        high = Math.max(...under),
        // A thing may sink into a slope by a third of its height, hang over it by a finger.
        sink = Math.max(0.06, 0.28 * (hi[1] - Math.max(lo[1], 0)))
      // Over a bank or against a step: better not there at all.
      if (high - low > sink + 0.035 || low < -0.3 || low > 0.16) return null
      // The grid rounds off the edges of a terrace: never far below the middle either.
      const middle = under.length === 5 ? under[0] - 0.03 - 0.1 * (half[0] + half[1]) : low,
        base = Math.min(low + 0.035, Math.max(low, high - sink, middle))
      // The floor of the house lies a little over the ground, its yard on it.
      return base - Math.max(lo[1], 0)
    }
    // Where it does not fit, it moves up to a hand's breadth towards the
    // house, or a little along its wall.
    const reach = Math.hypot(x0, z0),
      ux = reach > 0.3 ? -x0 / reach : 0,
      uz = reach > 0.3 ? -z0 / reach : 0
    let ox = 0,
      oz = 0,
      lift: number | null = null
    for (const [r, t] of reach > 0.3 ? nudges : [[0, 0]]) {
      const dx = ux * r - uz * t,
        dz = uz * r + ux * t
      lift = settle(dx, dz, r > 0 || t !== 0)
      if (lift === null) continue
      ox = dx
      oz = dz
      break
    }
    if (lift === null) return drop()
    if (Math.abs(lift) <= 0.015) lift = 0
    if (lift || ox || oz) {
      const dy = lift
      const shift = (k: Kit, start: number) => {
        for (let j = start; j < k.coords.length; j += 3) {
          k.coords[j] += ox
          k.coords[j + 1] += dy
          k.coords[j + 2] += oz
        }
      }
      shift(this, from)
      for (let i = jobs; i < this.work.length; i++) {
        const job = this.work[i]
        this.work[i] = (k, royal) => {
          const start = k.coords.length
          job(k, royal)
          shift(k, start)
        }
      }
      lo[1] += lift
      hi[1] += lift
      foot += lift
    }
    const x = x0 + ox,
      z = z0 + oz
    const outline: Thing = { kind, at: [x, 0, z], yaw: Math.atan2(s, c), half, lo: lo[1], hi: hi[1], foot }
    Kit.tally?.push(outline)
    if (kind === 'deck') Kit.decks.push(outline)
    else if (outline.lo < 0.03 && !Kit.follows.has(kind)) {
      Kit.placed.push(outline)
      if (ox || oz) Kit.moved.add(outline)
    }
  }
  /** Copy finished faces only. No pending detail work or transform state. */
  copyFaces() {
    const k = new Kit()
    k.coords = this.coords.slice()
    k.normal = this.normal.slice()
    k.colors = this.colors.slice()
    k.tex = this.tex.slice()
    k.indices = this.indices.slice()
    k.anchors = this.anchors.slice()
    return k
  }
  /** Repaint every vertex of one skin: glass behind boards, plaster made fresh. */
  reskin(from: Skin, to: Skin, gain = 1, tone?: number, mix = 1) {
    const fx = from % cells,
      fy = Math.floor(from / cells),
      dx = (to % cells) - fx,
      dy = Math.floor(to / cells) - fy
    const c = tone === undefined ? null : [linear[(tone >> 16) & 255], linear[(tone >> 8) & 255], linear[tone & 255]]
    for (let i = 0; i < this.tex.length / 2; i++) {
      const u = this.tex[2 * i] * cells,
        v = this.tex[2 * i + 1] * cells
      if (Math.floor(u) !== fx || Math.floor(v) !== fy) continue
      this.tex[2 * i] = (u + dx) / cells
      this.tex[2 * i + 1] = (v + dy) / cells
      for (let k = 0; k < 3; k++) {
        const was = this.colors[3 * i + k]
        this.colors[3 * i + k] = Math.min(1, (c ? was + (c[k] - was) * mix : was) * gain)
      }
    }
  }
  /** Bounds of each unbroken run of one skin, such as the panes of windows. */
  runs(skin: Skin): [Vec, Vec][] {
    const fx = skin % cells,
      fy = Math.floor(skin / cells),
      n = this.tex.length / 2,
      out: [Vec, Vec][] = []
    let lo: Vec | null = null,
      hi: Vec = [0, 0, 0]
    for (let i = 0; i <= n; i++) {
      const on = i < n && Math.floor(this.tex[2 * i] * cells) === fx && Math.floor(this.tex[2 * i + 1] * cells) === fy
      if (on) {
        const p: Vec = [this.coords[3 * i], this.coords[3 * i + 1], this.coords[3 * i + 2]]
        if (!lo) {
          lo = [...p]
          hi = [...p]
        } else
          for (let k = 0; k < 3; k++) {
            lo[k] = Math.min(lo[k], p[k])
            hi[k] = Math.max(hi[k], p[k])
          }
      } else if (lo) {
        out.push([lo, hi])
        lo = null
      }
    }
    return out
  }
  get heading() {
    return Math.atan2(this.sin, this.cos)
  }
  get empty() {
    return this.coords.length === 0
  }

  world([x, y, z]: Vec): Vec {
    const o = this.origin,
      s = this.scale
    return [o[0] + (x * this.cos + z * this.sin) * s, o[1] + y * s, o[2] + (z * this.cos - x * this.sin) * s]
  }
  at(x: number, y: number, z: number, yaw: number, build: () => void, scale = 1) {
    const old = this.origin,
      c = this.cos,
      s = this.sin
    this.origin = this.world([x, y, z])
    this.cos = c * Math.cos(yaw) - s * Math.sin(yaw)
    this.sin = s * Math.cos(yaw) + c * Math.sin(yaw)
    this.scale *= scale
    build()
    this.scale /= scale
    this.origin = old
    this.cos = c
    this.sin = s
  }
  face(points: Vec[], color: number, skin = Skin.Plain, uvs = uv, grad?: number[], normals?: Vec[]) {
    // Heraldic shields, gables and signs are convex polygons as well as
    // triangles and quads. Give an untextured outline a complete UV ring.
    if (uvs === uv && points.length > 4)
      uvs = points.map((_, i) => {
        const a = (i * tau) / points.length
        return [0.5 + 0.46 * Math.cos(a), 0.5 + 0.46 * Math.sin(a)]
      })
    else if (still(uvs)) uvs = points.map((_, i) => [uvs[0][0] + (i % 3) * 0.03, uvs[0][1] + ((i + 1) % 2) * 0.03])
    const fi = this.coords.length / 3
    const n = unit(cross(delta(points[1], points[0]), delta(points[2], points[0])))
    const tx = skin % cells,
      ty = Math.floor(skin / cells)
    const r = linear[(color >> 16) & 255],
      g = linear[(color >> 8) & 255],
      b = linear[color & 255]
    const anchor = this.anchor
    let pivot: Vec | undefined
    if (anchor || this.anchors.length) {
      for (let n = this.anchors.length / 4; n < fi; n++) this.anchors.push(0, 0, 0, 1)
      if (anchor) {
        const q = this.world(anchor.at)
        pivot = this.bend?.(q) ?? q
      }
    }
    for (let i = 0; i < points.length; i++) {
      const p = this.world(points[i])
      const [x, y, z] = this.bend?.(p) ?? p
      this.coords.push(x, y, z)
      if (pivot) this.anchors.push(pivot[0] - x, pivot[1] - y, pivot[2] - z, anchor!.kind)
      else if (this.anchors.length) this.anchors.push(0, 0, 0, 1)
      const normal = normals?.[i] ?? n
      this.normal.push(
        normal[0] * this.cos + normal[2] * this.sin,
        normal[1],
        normal[2] * this.cos - normal[0] * this.sin
      )
      const k = grad?.[i] ?? 1
      this.colors.push(r * k, g * k, b * k)
      this.tex.push((tx + 0.009 + 0.982 * uvs[i][0]) / cells, (ty + 0.009 + 0.982 * uvs[i][1]) / cells)
      if (i >= 2) this.indices.push(fi, fi + i - 1, fi + i)
    }
  }
  tri(a: Vec, b: Vec, c: Vec, col: number, skin = Skin.Plain, grad?: number[]) {
    this.face([a, b, c], col, skin, defaultUv, grad)
  }
  quad(a: Vec, b: Vec, c: Vec, d: Vec, col: number, skin = Skin.Plain, grad?: number[]) {
    this.face([a, b, c, d], col, skin, uv, grad)
  }
  /** Cut a piece out of the sheet at its true size. The grain always runs
   * along the first pair of corners, and no two boards show the same knot. */
  private cut(at: Vec, l: number, w: number, skin: Skin): UV[] {
    const size = span[skin]
    if (!size) return uv
    const k = this.scale
    const u = Math.min(1, (l * k) / size[0]),
      v = Math.min(1, (w * k) / size[1])
    const [x, y, z] = this.world(at)
    const a = hash(x * 3.1 + y * 7.3 + z * 1.9) * (1 - u),
      b = hash(x * 5.7 + y * 2.3 + z * 9.1 + l) * (1 - v)
    return [
      [a, b + v],
      [a + u, b + v],
      [a + u, b],
      [a, b],
    ]
  }
  box(x: number, y: number, z: number, w: number, h: number, d: number, col: number, skin = Skin.Plain, ao = 1) {
    if (skin === Skin.Plain && woody(col)) skin = Skin.Wood
    const half: Vec = [w * 0.5, h * 0.5, d * 0.5]
    const least = Math.min(w, h, d) * this.scale
    const cut = !Kit.soft || least < 0.05 || skin === Skin.Glass ? 0 : Math.min(0.019, least * 0.17) / this.scale
    const grain = skin === Skin.Wood ? half.indexOf(Math.max(...half)) : -1
    const wood = grain >= 0
    if (wood) col = tint(col, 0.94 + 0.12 * hash(x * 11 + y * 17 + z * 23 + w))
    const at = (v: Vec): Vec => [x + v[0], y + v[1], z + v[2]]
    const light = (v: Vec) => (ao === 1 || v[1] > 0 ? 1 : ao)
    const corner = (axis: number, sign: number, u: number, su: number, v: number, sv: number) => {
      const p: Vec = [0, 0, 0]
      p[axis] = sign * half[axis]
      p[u] = su * (half[u] - cut)
      p[v] = sv * (half[v] - cut)
      return p
    }
    for (let axis = 0; axis < 3; axis++) {
      // u runs along the wall (or along the grain), v upwards.
      let u = axis === 0 ? 2 : 0,
        v = axis === 1 ? 2 : 1
      if (wood && grain === v) [u, v] = [v, u]
      const end = wood && axis === grain
      for (const s of [-1, 1]) {
        const right = (u + 1) % 3 === v && (v + 1) % 3 === axis ? s : -s
        const ring = [
          corner(axis, s, u, -right, v, -1),
          corner(axis, s, u, right, v, -1),
          corner(axis, s, u, right, v, 1),
          corner(axis, s, u, -right, v, 1),
        ]
        const middle: Vec = [x, y, z]
        middle[axis] += s * half[axis]
        const sheet = end
          ? this.cut(middle, 0.04 / this.scale, 2 * half[v], skin)
          : this.cut(middle, 2 * half[u], 2 * half[v], skin)
        this.face(ring.map(at), end ? tint(col, 1.12) : col, skin, sheet, ao === 1 ? undefined : ring.map(light))
      }
    }
    if (!cut) return
    // A rubbed arris catches the light along every edge.
    const worn = tint(col, wood || skin === Skin.Stone || skin === Skin.Rock ? 1.17 : 1.05)
    const patch: UV[] = [
      [0.3, 0.52],
      [0.7, 0.52],
      [0.7, 0.48],
      [0.3, 0.48],
    ]
    for (let axis = 0; axis < 3; axis++) {
      const u = (axis + 1) % 3,
        v = (axis + 2) % 3
      for (const su of [-1, 1])
        for (const sv of [-1, 1]) {
          const a = corner(u, su, axis, -1, v, sv),
            b = corner(u, su, axis, 1, v, sv),
            c = corner(v, sv, axis, 1, u, su),
            e = corner(v, sv, axis, -1, u, su)
          const nu: Vec = [0, 0, 0],
            nv: Vec = [0, 0, 0]
          nu[u] = su
          nv[v] = sv
          const line = su * sv > 0 ? [b, a, e, c] : [a, b, c, e]
          this.face(line.map(at), worn, skin, patch, ao === 1 ? undefined : line.map(light), [nu, nu, nv, nv])
        }
    }
    for (const a of [-1, 1])
      for (const b of [-1, 1])
        for (const c of [-1, 1]) {
          const p = [corner(0, a, 1, b, 2, c), corner(1, b, 0, a, 2, c), corner(2, c, 0, a, 1, b)]
          const n: Vec[] = [
            [a, 0, 0],
            [0, b, 0],
            [0, 0, c],
          ]
          if (a * b * c < 0) {
            p.reverse()
            n.reverse()
          }
          this.face(p.map(at), worn, skin, patch, ao === 1 ? undefined : p.map(light), n)
        }
  }
  beam(a: Vec, b: Vec, w: number, col: number, d = w, skin = Skin.Wood) {
    const dir = unit(delta(b, a))
    const u = unit(cross(dir, Math.abs(dir[1]) > 0.98 ? [0, 0, 1] : up)),
      v = cross(dir, u)
    const least = Math.min(w, d) * this.scale
    const cut = !Kit.soft || least < 0.05 ? 0 : Math.min(0.02, least * 0.2) / this.scale
    const length = Math.hypot(...delta(b, a))
    if (skin === Skin.Wood) col = tint(col, 0.93 + 0.14 * hash(a[0] * 11 + a[1] * 17 + b[2] * 23 + length))
    // Hewn timbers have eight sides: four faces and four worn arrises.
    const point = (su: number, sv: number, onU: boolean): Vec =>
      plus(times(u, su * (w * 0.5 - (onU ? 0 : cut))), times(v, sv * (d * 0.5 - (onU ? cut : 0))))
    const ring: { p: Vec; n: Vec }[] = []
    for (const [su, sv, first] of [
      [1, 1, false],
      [-1, 1, true],
      [-1, -1, false],
      [1, -1, true],
    ] as [number, number, boolean][]) {
      // Walk around in one direction: +v, -u, -v, +u.
      const nv = times(v, sv),
        nu = times(u, su)
      const pair = [
        { p: point(su, sv, true), n: nu },
        { p: point(su, sv, false), n: nv },
      ]
      ring.push(...(first ? [pair[1], pair[0]] : pair))
    }
    for (let i = 0; i < 8; i++) {
      const p = ring[i],
        q = ring[(i + 1) % 8]
      const edge = i % 2 === 0
      if (edge && !cut) continue
      const wide = edge ? 0.03 / this.scale : i % 4 === 1 ? w : d
      const quad = [plus(q.p, a), plus(q.p, b), plus(p.p, b), plus(p.p, a)]
      this.face(
        quad,
        edge ? tint(col, 1.18) : col,
        skin,
        this.cut(quad[0], length, wide, skin),
        undefined,
        edge ? [q.n, q.n, p.n, p.n] : [p.n, p.n, p.n, p.n]
      )
    }
    const cap = ring.filter((_, i) => cut || i % 2 === 0).map(r => r.p)
    const flat: UV[] = cap.map((_, i) => [0.45 + 0.02 * Math.cos(i), 0.5 + 0.3 * Math.sin((i * tau) / cap.length)])
    this.face(cap.map(p => plus(p, a)).reverse(), tint(col, 1.08), skin, flat)
    this.face(
      cap.map(p => plus(p, b)),
      tint(col, 1.16),
      skin,
      flat
    )
  }
  /** A smooth tapered shaft along an arbitrary segment. The two circles
   * share their normals, but keep the cap edges sharp. */
  tube(a: Vec, b: Vec, r: number, t: number, colour: number, skin = Skin.Plain, sides = 8, caps = true) {
    const vector = delta(b, a)
    const length = Math.hypot(...vector)
    if (length < 0.00001) return
    const axis = times(vector, 1 / length)
    const u = unit(cross(axis, Math.abs(axis[1]) > 0.96 ? [0, 0, 1] : up)),
      v = cross(axis, u)
    const perp = (j: number) => plus(times(u, Math.cos((j * tau) / sides)), times(v, Math.sin((j * tau) / sides)))
    const tilt = times(axis, (r - t) / length)
    for (let i = 0; i < sides; i++) {
      const n = perp(i),
        m = perp(i + 1)
      const l = plus(a, times(n, r)),
        p = plus(a, times(m, r))
      const q = plus(b, times(m, t)),
        h = plus(b, times(n, t))
      const nn = unit(plus(n, tilt)),
        nm = unit(plus(m, tilt))
      this.face(
        [l, p, q, h],
        colour,
        skin,
        [
          [0, i / sides],
          [0, (i + 1) / sides],
          [1, (i + 1) / sides],
          [1, i / sides],
        ],
        undefined,
        [nn, nm, nm, nn]
      )
      if (caps && r > 0.0001) this.tri(a, p, l, colour)
      if (caps && t > 0.0001) this.tri(b, h, q, colour)
    }
  }
  cylinder(
    x: number,
    y: number,
    z: number,
    r0: number,
    r1: number,
    h: number,
    col: number,
    n = 10,
    skin = Skin.Plain,
    ao = 0.84,
    cap = true
  ) {
    if (skin === Skin.Plain && woody(col)) skin = Skin.Wood
    const wood = skin === Skin.Wood
    const big = Math.max(r0, r1) * this.scale
    // Small turned things are round. Walls and towers keep their planned
    // facets, which carry posts, windows and courses of stone.
    const fine = Kit.soft && n > 5 && n < 16 && big > 0.06 && big < 0.72 && skin !== Skin.Slate && skin !== Skin.Tile
    const m = fine ? 2 : 1
    const slope = (r0 - r1) / Math.max(h, 0.0001)
    const faceted = n < 6
    const normal = (t: number): Vec => unit([Math.sin(t), slope, Math.cos(t)])
    for (let i = 0; i < n * m; i++) {
      const t = (i * tau) / (n * m),
        t2 = ((i + 1) * tau) / (n * m)
      const a = radial(x, y, z, r0, t),
        b = radial(x, y, z, r0, t2)
      const c = radial(x, y + h, z, r1, t2),
        d = radial(x, y + h, z, r1, t)
      const repeat = skin === Skin.Stone || skin === Skin.Slate ? Math.max(1, Math.floor(n / 3)) : 1
      const l = ((i / m) % repeat) / repeat,
        r = l + 1 / (repeat * m)
      const stave = wood ? tint(col, 0.9 + 0.2 * hash(Math.floor(i / m) * 3.7 + x * 5 + z * 3)) : col
      const v = wood ? hash(Math.floor(i / m) * 1.7 + y + x) * 0.7 : 0
      const lo = h * this.scale > 1.4 ? 0 : 0.5 - (h * this.scale) / 2.8
      this.face(
        [a, b, c, d],
        stave,
        skin,
        wood
          ? [
              [lo, v + 0.15 * (i % m)],
              [lo, v + 0.15 * (i % m) + 0.3 / m],
              [1 - lo, v + 0.15 * (i % m) + 0.3 / m],
              [1 - lo, v + 0.15 * (i % m)],
            ]
          : [
              [l, 1],
              [r, 1],
              [r, 0],
              [l, 0],
            ],
        [ao, ao, 1, 1],
        faceted ? undefined : [normal(t), normal(t2), normal(t2), normal(t)]
      )
      if (cap && r1 > 0.001) this.tri([x, y + h, z], d, c, wood ? tint(col, 1.1) : col, skin)
    }
  }
  blob(
    x: number,
    y: number,
    z: number,
    w: number,
    h: number,
    d: number,
    col: number,
    ao = 0.72,
    roughness = 0.08,
    skin = Skin.Plain,
    round = false
  ) {
    const size = Math.max(w, h, d) * this.scale
    const level = Math.max(0, (size > 0.3 ? 3 : size > 0.115 ? 2 : size > 0.034 ? 1 : 0) - (Kit.soft ? 0 : 1))
    const { points, index } = spheres[level]
    const surface = points.map(([a, b, c]): Vec => {
      const k = 1 + roughness * Math.sin(a * 4 + b * 9 + c * 14 + x * 7 + z * 9)
      return [x + a * w * k, y + b * h * k, z + c * d * k]
    })
    const normals: Vec[] = points.map(p => (round ? unit([p[0] / w, p[1] / h, p[2] / d]) : [0, 0, 0]))
    if (!round) {
      for (let i = 0; i < index.length; i += 3) {
        const [a, b, c] = [surface[index[i]], surface[index[i + 1]], surface[index[i + 2]]]
        const n = cross(delta(b, a), delta(c, a))
        for (let j = 0; j < 3; j++) normals[index[i + j]] = plus(normals[index[i + j]], n)
      }
      for (let i = 0; i < normals.length; i++) normals[i] = unit(normals[i])
    }
    const f = (p: Vec) => ao + (1 - ao) * (0.5 + 0.5 * p[1])
    for (let i = 0; i < index.length; i += 3) {
      const ids = [index[i], index[i + 1], index[i + 2]]
      this.face(
        ids.map(j => surface[j]),
        col,
        skin,
        skin === Skin.Plain || level === 0
          ? defaultUv
          : ids.map(j => [0.5 + 0.48 * points[j][0], 0.5 - 0.48 * (points[j][1] * 0.7 + points[j][2] * 0.7) * 0.99]),
        ids.map(j => f(points[j])),
        ids.map(j => normals[j])
      )
    }
  }
  /** Modelled surfaces: every point carries its own pigment, neighbouring
   * faces share a normal unless they meet at a sharper angle than `crease`
   * (a cosine). Hewn stone keeps its arrises, fleece and sackcloth flow. */
  patch(points: Vec[], index: number[], pigment: Vec[], skin = Skin.Plain, crease = -1, uvs?: UV[]) {
    const count = index.length / 3
    if (uvs && still(uvs))
      uvs = points.map(([x, y, z]) => [
        uvs![0][0] + 0.04 * Math.sin(7 * x + 3 * y),
        uvs![0][1] + 0.04 * Math.sin(7 * z + 5 * y),
      ])
    const flat: Vec[] = []
    const fans: number[][] = points.map(() => [])
    for (let i = 0; i < count; i++) {
      const [a, b, c] = [index[3 * i], index[3 * i + 1], index[3 * i + 2]]
      flat.push(cross(delta(points[b], points[a]), delta(points[c], points[a])))
      fans[a].push(i)
      fans[b].push(i)
      fans[c].push(i)
    }
    const facing = flat.map(unit)
    const tx = skin % cells,
      ty = Math.floor(skin / cells)
    const fold = (n: number) => Math.abs((((n % 2) + 2) % 2) - 1)
    // Without its own chart a face takes the sheet from the side it looks to,
    // so the grain is never drawn out into streaks.
    const charted = !!uvs || skin === Skin.Plain
    // Keep stone projections in the same frame as the normals. A mirrored
    // repeat can fold back inside a triangle and pinch the grain to a line.
    let rock: Vec[] | undefined
    if (!charted && skin === Skin.Rock) {
      const bounds = new T.Box3()
      const v = new T.Vector3()
      for (const point of points) bounds.expandByPoint(v.fromArray(point))
      const size = bounds.getSize(v)
      const scale = 1 / Math.max(1.3, size.x, size.y, size.z)
      const centre = bounds.getCenter(v)
      rock = points.map(([x, y, z]) => [
        0.5 + (x - centre.x) * scale,
        0.5 + (y - centre.y) * scale,
        0.5 + (z - centre.z) * scale,
      ])
    }
    const sides = facing.map(n => (charted ? 0 : Math.abs(n[1]) > 0.74 ? 1 : Math.abs(n[0]) > Math.abs(n[2]) ? 0 : 2))
    const anchor = this.anchor
    let pivot: Vec | undefined
    if (anchor || this.anchors.length) {
      for (let n = this.anchors.length / 4; n < this.coords.length / 3; n++) this.anchors.push(0, 0, 0, 1)
      if (anchor) {
        const q = this.world(anchor.at)
        pivot = this.bend?.(q) ?? q
      }
    }
    const corners = points.map((): { n: Vec; id: number; side: number }[] => [])
    const corner = (at: number, face: number) => {
      const known = corners[at]
      const side = sides[face]
      if (crease <= -1) {
        const same = known.find(k => k.side === side)
        if (same) return same.id
      }
      let sum: Vec = [0, 0, 0]
      for (const f of fans[at])
        if (f === face || crease <= -1 || dot(facing[f], facing[face]) > crease) sum = plus(sum, flat[f])
      const n = unit(sum)
      for (const k of known) if (k.side === side && dot(k.n, n) > 0.996) return k.id
      const id = this.coords.length / 3
      known.push({ n, id, side })
      const spot = this.world(points[at])
      const [x, y, z] = this.bend?.(spot) ?? spot
      this.coords.push(x, y, z)
      if (pivot) this.anchors.push(pivot[0] - x, pivot[1] - y, pivot[2] - z, anchor!.kind)
      else if (this.anchors.length) this.anchors.push(0, 0, 0, 1)
      this.normal.push(n[0] * this.cos + n[2] * this.sin, n[1], n[2] * this.cos - n[0] * this.sin)
      const p = pigment[at]
      this.colors.push(...p.map(v => Math.max(0, v) ** 2.2))
      const [u, v] = uvs
        ? uvs[at]
        : rock
          ? [rock[at][side === 0 ? 2 : 0], rock[at][side === 1 ? 2 : 1]]
          : skin === Skin.Plain
            ? [0.3 + 0.4 * fold(x + 0.37 * y), 0.3 + 0.4 * fold(z + 0.53 * y)]
            : side === 1
              ? [fold((x + 0.4) / 1.3), fold((z + 0.7) / 1.3)]
              : [fold(((side ? x : z + 0.55) + y * 0.07) / 1.3), fold(y / 1.3)]
      this.tex.push((tx + 0.009 + 0.982 * u) / cells, (ty + 0.009 + 0.982 * v) / cells)
      return id
    }
    for (let i = 0; i < count; i++) {
      if (dot(flat[i], flat[i]) < 1e-16) continue
      for (let j = 0; j < 3; j++) this.indices.push(corner(index[3 * i + j], i))
    }
  }
  /** Where the next part begins, for `clip` and `extent`. */
  mark() {
    return { v: this.coords.length / 3, i: this.indices.length }
  }
  /** Lowest and highest point of everything built since `from`. */
  extent(from = { v: 0, i: 0 }) {
    const lo: Vec = [Infinity, Infinity, Infinity],
      hi: Vec = [-Infinity, -Infinity, -Infinity]
    for (let i = from.v * 3; i < this.coords.length; i += 3)
      for (let a = 0; a < 3; a++) {
        lo[a] = Math.min(lo[a], this.coords[i + a])
        hi[a] = Math.max(hi[a], this.coords[i + a])
      }
    return { lo, hi }
  }
  /** Take away everything above a level, as on a building site. Cut walls
   * get a fresh course on top, so they read as solid and not as paper. */
  clip(level: (x: number, z: number) => number, from = { v: 0, i: 0 }, course = 0.085) {
    const c = this.coords,
      n = this.normal,
      col = this.colors,
      t = this.tex
    const keep = this.indices.splice(from.i)
    const mix = (a: number, b: number, f: number, arr: number[], size: number) => {
      for (let k = 0; k < size; k++) arr.push(arr[a * size + k] + (arr[b * size + k] - arr[a * size + k]) * f)
    }
    const add = (a: number, b: number, f: number) => {
      const id = c.length / 3
      mix(a, b, f, c, 3)
      mix(a, b, f, n, 3)
      mix(a, b, f, col, 3)
      mix(a, b, f, t, 2)
      return id
    }
    const tops: { a: Vec; b: Vec; out: Vec; tone: Vec; uv: [number, number] }[] = []
    for (let q = 0; q < keep.length; q += 3) {
      const ids = [keep[q], keep[q + 1], keep[q + 2]]
      const h = level(
        (c[ids[0] * 3] + c[ids[1] * 3] + c[ids[2] * 3]) / 3,
        (c[ids[0] * 3 + 2] + c[ids[1] * 3 + 2] + c[ids[2] * 3 + 2]) / 3
      )
      const up = ids.map(i => c[i * 3 + 1] <= h)
      const count = up.filter(Boolean).length
      if (count === 3) {
        this.indices.push(...ids)
        continue
      }
      if (count === 0) continue
      // Walk the corners in order and cut every edge that crosses the level.
      const ring: number[] = [],
        cuts: number[] = []
      for (let k = 0; k < 3; k++) {
        const a = ids[k],
          b = ids[(k + 1) % 3]
        if (up[k]) ring.push(a)
        if (up[k] !== up[(k + 1) % 3]) {
          const ya = c[a * 3 + 1],
            yb = c[b * 3 + 1]
          const id = add(a, b, (h - ya) / (yb - ya))
          ring.push(id)
          cuts.push(id)
        }
      }
      for (let k = 2; k < ring.length; k++) this.indices.push(ring[0], ring[k - 1], ring[k])
      const nx = n[ids[0] * 3],
        ny = n[ids[0] * 3 + 1],
        nz = n[ids[0] * 3 + 2]
      if (cuts.length !== 2 || Math.abs(ny) > 0.45) continue
      const p = (i: number): Vec => [c[i * 3], c[i * 3 + 1], c[i * 3 + 2]]
      const a = p(cuts[0]),
        b = p(cuts[1])
      if (Math.hypot(a[0] - b[0], a[2] - b[2]) < 0.14) continue
      const l = Math.hypot(nx, nz) || 1
      tops.push({
        a,
        b,
        out: [nx / l, 0, nz / l],
        tone: [col[cuts[0] * 3], col[cuts[0] * 3 + 1], col[cuts[0] * 3 + 2]],
        uv: [t[cuts[0] * 2], t[cuts[0] * 2 + 1]],
      })
    }
    for (const { a, b, out, tone, uv } of tops) {
      // Each facing gets its own height, so corners never flicker.
      const lift = 0.004 * (1 + (Math.round(Math.atan2(out[0], out[2]) / (Math.PI / 2)) & 3))
      const id = c.length / 3
      for (const [p, s, k] of [
        [a, 0, 0],
        [b, 0, 1],
        [b, 1, 2],
        [a, 1, 3],
      ] as [Vec, number, number][]) {
        c.push(p[0] - out[0] * course * s, p[1] + lift, p[2] - out[2] * course * s)
        n.push(0, 1, 0)
        col.push(tone[0] * 0.92, tone[1] * 0.9, tone[2] * 0.86)
        t.push(uv[0] + (k === 1 || k === 2 ? 0.004 : 0), uv[1] + (k > 1 ? 0.004 : 0))
      }
      this.indices.push(id, id + 1, id + 2, id, id + 2, id + 3)
    }
  }
  /** With a skin given, its triangles move to the end as a second group. */
  geometry(apart?: Skin) {
    const g = new T.BufferGeometry()
    g.setAttribute('position', new T.Float32BufferAttribute(this.coords, 3))
    g.setAttribute('normal', new T.Float32BufferAttribute(this.normal, 3))
    g.setAttribute('color', new T.Float32BufferAttribute(this.colors, 3))
    g.setAttribute('uv', new T.Float32BufferAttribute(this.tex, 2))
    if (this.anchors.length) {
      for (let n = this.anchors.length / 4; n < this.coords.length / 3; n++) this.anchors.push(0, 0, 0, 1)
      g.setAttribute('anchor', new T.Float32BufferAttribute(this.anchors, 4))
    }
    let index = this.indices
    if (apart !== undefined) {
      const fx = apart % cells,
        fy = Math.floor(apart / cells)
      const rest: number[] = [],
        own: number[] = []
      for (let i = 0; i < index.length; i += 3) {
        const v = index[i]
        const mine = Math.floor(this.tex[2 * v] * cells) === fx && Math.floor(this.tex[2 * v + 1] * cells) === fy
        ;(mine ? own : rest).push(index[i], index[i + 1], index[i + 2])
      }
      if (own.length) {
        index = rest.concat(own)
        g.addGroup(0, rest.length, 0)
        g.addGroup(rest.length, own.length, 1)
      }
    }
    g.setIndex(index)
    g.computeBoundingSphere()
    return g
  }
  mesh(mat: T.Material, cast = true, receive = true) {
    const pane = glassOf(mat)
    const g = this.geometry(pane ? Skin.Glass : undefined)
    const mesh = new T.Mesh(g, pane && g.groups.length ? [mat, pane] : mat)
    mesh.castShadow = cast
    mesh.receiveShadow = receive
    return mesh
  }
}
