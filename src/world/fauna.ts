import * as T from 'three'
import { built, clamp, dist, homes, mirror, mix, radius, segment, type Point, type State } from '../state'
import { withinCroft } from '../realm'
import * as models from './animals'
import { fold } from './cellar'
import { Kit, type Vec } from './kit'
import type { Land } from './land'
import { frame, Part, type Cast } from './people'
import { hash, Random, smooth, tau } from './random'
import { Group, personKey, type Roster } from '../folk/roster'

type Kind = keyof typeof models.beasts | keyof typeof models.fowls
/** Everyone who can be spoken to is listed here, with feathers or without. */
interface Yard {
  roster: Roster
  clock: number
  frameNo: number
}
export const kinds = [...Object.keys(models.beasts), ...Object.keys(models.fowls)] as Kind[]
const surface = 0.052

/** Seconds of life are derived from the clock alone: a round of short walks
 * and rests. Only fright is remembered, and it never touches the rules. */
interface Round {
  at: Point[]
  /** Length of each leg and the rest that follows it. */
  way: number[]
  rest: number[]
  yaw: number[]
  total: number
  pace: number
}
interface Soul {
  kind: Kind
  round: Round
  seed: number
  size: number
  /** Others follow the round of the first one in a line. */
  lag: number
  wild?: Point
  fright: number
  flight: number
  dx: number
  dz: number
  wing: number
}
interface Herd {
  at: Point
  reach: number
  souls: Soul[]
  swims?: boolean
}
interface Rook {
  at: Point
  seed: number
  alarm: number
  aloft: number
}
const paces: Partial<Record<Kind, [number, number, number]>> = {
  cow: [0.27, 7, 21],
  heifer: [0.27, 7, 21],
  sheep: [0.22, 5, 17],
  blackSheep: [0.22, 5, 17],
  goat: [0.33, 3, 11],
  pig: [0.24, 4, 13],
  dog: [0.62, 3, 16],
  cat: [0.36, 5, 24],
  stag: [0.36, 6, 18],
  doe: [0.36, 5, 16],
  goose: [0.25, 3, 11],
  drake: [0.21, 2, 9],
  duck: [0.21, 2, 9],
}
const chick: [number, number, number] = [0.33, 1.1, 5]
const draught = { kind: 'heifer', seed: 2.3, size: 1.12 } as Soul
const turn = (a: number, b: number, t: number) => a + Math.atan2(Math.sin(b - a), Math.cos(b - a)) * t

export class Fauna {
  private readonly beast = {} as Record<
    keyof typeof models.beasts,
    { a: models.Beast; body: Part; head: Part; fore: Part; hind: Part; tail?: Part; far: Part }
  >
  private readonly fowl = {} as Record<
    keyof typeof models.fowls,
    { a: models.Fowl; body: Part; head: Part; leg?: Part; far: Part }
  >
  private readonly small: Record<'crow' | 'flyer' | 'swallow' | 'fish' | 'duckling', Part>
  private readonly wings: Record<'crow' | 'swallow' | 'hen', [Part, Part]>
  private readonly rings: Part[]
  private key = ''
  private herds: Herd[] = []
  private wild: Herd[] = []
  private forest = -1
  private rooks: Rook[] = []
  private ponds: { at: Point; cells: Point[] }[] = []
  private readonly eye = new T.Vector3()
  private crowd: number[] = []
  private t = 0
  private dt = 0
  private dusk = false
  private yard?: Yard

  constructor(
    private land: Land,
    group: Cast,
    parts: Part[],
    mat: T.Material,
    private shadow: Part
  ) {
    const make = (draw: (k: Kit) => void, max = 24, material = mat) => {
      const k = new Kit()
      draw(k)
      const part = new Part(group, k.geometry(), material, max)
      parts.push(part)
      return part
    }
    for (const [name, a] of Object.entries(models.beasts) as [keyof typeof models.beasts, models.Beast][])
      this.beast[name] = {
        a,
        body: make(k => a.body(k, true)),
        head: make(k => a.head(k, true)),
        fore: make(k => a.fore(k, true), 48),
        hind: make(k => a.hind(k, true), 48),
        tail: a.tail && make(k => a.tail!(k, true)),
        far: make(k => models.statue(k, a), 48),
      }
    const shank = make(k => models.shankFoot(k, 0.1), 64),
      web = make(k => models.shankFoot(k, 0.115, true), 24)
    for (const [name, a] of Object.entries(models.fowls) as [keyof typeof models.fowls, models.Fowl][])
      this.fowl[name] = {
        a,
        body: make(k => a.body(k, true)),
        head: make(k => a.head(k, true)),
        leg: a.leg && (name === 'goose' ? web : shank),
        far: make(k => models.statue(k, a), 48),
      }
    this.small = {
      crow: make(k => models.crow(k, true)),
      flyer: make(k => models.crow(k, false)),
      swallow: make(models.swallow),
      fish: make(models.fish, 4),
      duckling: make(models.duckling),
    }
    const pair = (l: number, w: number, tone: number, tip: number, n?: number) =>
      [-1, 1].map(s => make(k => models.wing(k, s, l, w, tone, tip, n))) as [Part, Part]
    this.wings = {
      crow: pair(0.25, 0.12, 0x343946, 0x23252e, 6),
      swallow: pair(0.15, 0.042, 0x2a3a60, 0x1f2a45, 4),
      hen: pair(0.17, 0.12, 0xa8673a, 0x64351f, 5),
    }
    // A ripple fades by moving through sheets of falling opacity.
    this.rings = [0.34, 0.24, 0.15, 0.08, 0.03].map(opacity => {
      const material = new T.MeshBasicMaterial({
        color: 0xcfe6ea,
        transparent: true,
        opacity,
        depthWrite: false,
        blending: T.AdditiveBlending,
      })
      const part = new Part(group, new T.RingGeometry(0.93, 1, 36).rotateX(-Math.PI / 2), material, 24)
      parts.push(part)
      return part
    })
    this.lakes()
  }
  private lakes() {
    const g = this.land.g,
      found = new Map<string, Point[]>()
    for (let x = g.x0 + 2; x < g.x0 + g.w - 3; x++)
      for (let z = g.z0 + 2; z < g.z0 + g.h - 3; z++) {
        const deep = [0, 1, 2, 3, 4].every(i => {
          const a = (i * tau) / 4,
            r = i === 4 ? 0 : 1.1
          return this.land.y(x + Math.cos(a) * r, z + Math.sin(a) * r) < -0.17
        })
        // Nobody swims under a bridge.
        if (!deep || this.land.walk(x, z) > 0) continue
        const key = Math.floor(x / 13) + ',' + Math.floor(z / 13)
        if (!found.has(key)) found.set(key, [])
        found.get(key)!.push([x, z])
      }
    for (const cells of found.values()) {
      if (cells.length < 7) continue
      const at: Point = [
        cells.reduce((a, p) => a + p[0], 0) / cells.length,
        cells.reduce((a, p) => a + p[1], 0) / cells.length,
      ]
      this.ponds.push({ at, cells })
    }
  }

  // --------------------------------------------------------- where they live

  private settle(state: State) {
    const { land } = this
    const m = land.march,
      r = state.realm
    const burnt = m?.places.map((_, i) => !!r && r.visits[i].burnt > state.tick) ?? []
    const key = [
      land.shore.version,
      land.season.value,
      burnt.map(Number).join(''),
      ...state.towns.map(
        t => t.buildings.map(b => (b && built(b) ? b.kind + b.at.join() : '')).join('|') + t.walls.length
      ),
    ].join(';')
    if (key === this.key) return
    this.key = key
    const winter = land.season.value === 3
    const buildings = state.towns.flatMap(t => t.buildings.flatMap(b => (b ? [b] : [])))
    // The farm's own cornfield, as nature.ts lays it out.
    const fields = state.towns.flatMap((t, s) =>
      t.buildings.flatMap(b => {
        if (b?.kind !== 'farm') return []
        const [x, z] = mirror(b.at, s)
        return [mirror([x + 1.15, z + 4.43], s)]
      })
    )
    const walls = state.towns.flatMap(t => t.walls)
    const canopy = land.shore.image.data as Uint8Array
    const { x0, z0, w, h } = land.g
    const open = (p: Point, margin = 0.3, shade = 74, own?: Point, sown = false) => {
      const [x, z] = p
      if (x < x0 + 1 || z < z0 + 1 || x > x0 + w - 2 || z > z0 + h - 2) return false
      const y = land.y(x, z)
      if (y < 0.15 || y > 5) return false
      if (Math.abs(land.y(x + 0.4, z) - y) + Math.abs(land.y(x, z + 0.4) - y) > 0.4) return false
      const i = Math.floor(((x - x0) * 1024) / (w - 1)),
        j = Math.floor(((z - z0) * 860) / (h - 1))
      if (canopy[(j * 1024 + i) * 2 + 1] > shade) return false
      if (land.pathDistance(p, 1) < margin) return false
      if (homes.some(h => dist(h, p) < 5.4)) return false
      if (buildings.some(b => dist(b.at, p) < radius(b.kind) + 0.12 + margin * 0.5)) return false
      if (walls.some(w => segment(p, w.a, w.b) < 0.55)) return false
      if (m?.places.some(q => q.at !== own && dist(q.at, p) < 3.4)) return false
      if (fields.some(f => Math.abs(f[0] - x) < 3.2 && Math.abs(f[1] - z) < 2.4)) return false
      return sown || !m?.crofts.some(f => withinCroft(f, p))
    }
    type Test = (p: Point) => boolean
    const clear = (a: Point, b: Point, test: Test) => {
      const n = Math.ceil(dist(a, b) / 0.4)
      for (let i = 1; i <= n; i++) if (!test([mix(a[0], b[0], i / n), mix(a[1], b[1], i / n)])) return false
      return true
    }
    /** A closed round of a few stops around a centre. */
    const round = (at: Point, spread: number, stops: number, rnd: Random, test: Test, kind: Kind): Round => {
      const [pace, lo, hi] = paces[kind] ?? chick
      const points: Point[] = [at]
      for (let i = 0; i < stops * 7 && points.length < stops; i++) {
        const a = rnd.n(0, tau),
          l = spread * Math.sqrt(rnd.next())
        const p: Point = [at[0] + Math.cos(a) * l, at[1] + Math.sin(a) * l]
        if (clear(points[points.length - 1], p, test) && clear(p, at, test)) points.push(p)
      }
      const next = (i: number) => points[(i + 1) % points.length]
      const way = points.map((p, i) => dist(p, next(i))),
        rest = points.map(() => rnd.n(lo, hi))
      const yaw = points.map((p, i) =>
        way[i] > 0.01 ? Math.atan2(next(i)[0] - p[0], next(i)[1] - p[1]) : rnd.n(-3, 3)
      )
      return {
        at: points,
        way,
        rest,
        yaw,
        pace,
        total: way.reduce((a, b) => a + b, 0) / pace + rest.reduce((a, b) => a + b, 0),
      }
    }
    const herds: Herd[] = []
    const seat = (at: Point, from: number, to: number, rnd: Random, room: number, test: Test) => {
      for (let i = 0; i < 46; i++) {
        const a = rnd.n(0, tau),
          l = rnd.n(from, to) * (1 + (i > 30 ? 0.3 : 0))
        const p: Point = [at[0] + Math.cos(a) * l, at[1] + Math.sin(a) * l]
        const spacious = [0, 1, 2, 3, 4].every(j =>
          test([p[0] + Math.cos((j * tau) / 5) * room, p[1] + Math.sin((j * tau) / 5) * room])
        )
        if (test(p) && spacious) return p
      }
    }
    const herd = (at: Point, kinds: Kind[], spread: number, rnd: Random, test: Test, o: Partial<Herd> = {}) => {
      const souls: Soul[] = []
      const own = Math.min(spread, 0.42 * spread + 0.16)
      kinds.forEach((kind, i) => {
        // Everyone grazes on a patch of his own around the middle.
        let p: Point = at
        for (let j = 0; j < 4; j++) {
          const a = (i + j * 0.37) * 2.39996,
            l = spread * Math.sqrt((i + 0.35) / kinds.length) * (1 - j * 0.22)
          const q: Point = [at[0] + Math.cos(a) * l, at[1] + Math.sin(a) * l]
          if (!test(q)) continue
          p = q
          break
        }
        souls.push({
          kind,
          round: round(p, own, 5, rnd, test, kind),
          seed: rnd.n(0, 90),
          size: rnd.n(0.92, 1.07),
          lag: 0,
          fright: 0,
          flight: 0,
          dx: 0,
          dz: 0,
          wing: 0,
        })
      })
      const entry: Herd = { at, reach: spread, souls, ...o }
      herds.push(entry)
      return entry
    }
    const seeded = ([x, z]: Point, n = 0) =>
      new Random(Math.floor(hash(Math.round(x * 8) + n * 977, Math.round(z * 8)) * 4e9))
    const poultry: Kind[] = ['rooster', 'hen', 'speckled', 'hen', 'hen', 'speckled']

    for (const town of state.towns) {
      let houses = 0,
        pasture = false
      for (const b of town.buildings) {
        if (!b || !built(b)) continue
        const rnd = seeded(b.at),
          r = radius(b.kind)
        const yard = (kinds: Kind[], spread: number, n = 0) => {
          const at = seat(b.at, r + 0.45, r + 2, seeded(b.at, n), spread * 0.55, p => open(p, 0.16, 120))
          if (at) herd(at, kinds, spread, rnd, p => open(p, 0.12, 130))
        }
        if (b.kind === 'farm') {
          yard(poultry, 0.95, 1)
          yard(['pig', 'pig'], 0.8, 2)
          if (!pasture) {
            pasture = true
            const test = (p: Point) => open(p, 0.35)
            const fold = seat(b.at, 4, 10, seeded(b.at, 3), 1.7, test)
            if (fold)
              herd(fold, ['sheep', 'sheep', 'sheep', 'blackSheep', 'sheep', 'sheep', 'sheep', 'dog'], 2.1, rnd, test)
            const meadow = seat(b.at, 4, 12, seeded(b.at, 4), 1.4, p => test(p) && (!fold || dist(p, fold) > 4.6))
            if (meadow) herd(meadow, ['cow', 'heifer', 'cow'], 1.9, rnd, test)
          }
        } else if (b.kind === 'house' || b.kind === 'gable') {
          if (houses % 4 === 1) yard(['hen', 'speckled', 'hen'], 0.62)
          if (houses % 5 === 2) yard(['cat'], 0.7)
          houses++
        } else if (b.kind === 'woodcutter') yard(['goat'], 0.8)
        else if (b.kind === 'market' || b.kind === 'stable') yard(['dog'], 1.1)
        else if (b.kind === 'mill' || b.kind === 'bakery') yard(['cat'], 0.7)
        else if (b.kind === 'sheepfold') {
          // The flock stays inside the hurdles in front of the cote.
          const v = b.path.at(-2)
          const yaw = b.bearing ?? (v ? Math.atan2(v[0] - b.at[0], v[1] - b.at[1]) : 0)
          const [u, w] = fold.at
          const pen: Point = [
            b.at[0] + u * Math.cos(yaw) + w * Math.sin(yaw),
            b.at[1] - u * Math.sin(yaw) + w * Math.cos(yaw),
          ]
          const flock: Kind[] = ['sheep', 'sheep', 'blackSheep', 'sheep', 'sheep', 'sheep', 'sheep', 'goat', 'dog']
          herd(pen, flock, fold.reach * 0.8, rnd, p => dist(p, pen) < fold.reach)
        }
      }
    }
    const shores: Point[] = [homes[0]]
    if (!m) shores.push(homes[1])
    m?.places.forEach((q, i) => {
      if (burnt[i]) return
      if (q.kind === 'port' || q.kind === 'hamlet') shores.push(q.at)
      if (q.kind !== 'hamlet' && q.kind !== 'abbey') return
      const rnd = seeded(q.at)
      if (q.kind === 'hamlet') {
        const [x, z] = q.at
        const yard = (p: Point) =>
          p[0] > x - 1.72 && p[0] < x + 0.34 && p[1] > z + 2.6 && p[1] < z + 3.5 && land.y(...p) > 0.12
        herd([x - 0.72, z + 3.04], poultry.slice(0, 5), 0.62, rnd, yard)
        const goats = seat(q.at, 3.6, 6.5, rnd, 0.8, open)
        if (goats) herd(goats, ['goat', 'goat', 'dog'], 1.1, rnd, open)
        const pigs = seat(q.at, 3.6, 6, seeded(q.at, 1), 0.7, open)
        if (pigs) herd(pigs, ['pig', 'pig'], 0.8, rnd, open)
      }
      const fold = seat(q.at, 4.4, 9, seeded(q.at, 2), 1.4, open)
      if (fold)
        herd(
          fold,
          i % 2 && q.kind === 'hamlet'
            ? ['cow', 'heifer', 'cow']
            : ['sheep', 'sheep', 'blackSheep', 'sheep', 'sheep', 'sheep'],
          1.9,
          rnd,
          open
        )
    })
    const wet = ([x, z]: Point) =>
      [0, 1, 2, 3, 4, 5].some(
        j => land.y(x + 1.6 * Math.cos((j * tau) / 6), z + 1.6 * Math.sin((j * tau) / 6)) < -0.1
      )
    const near = new Set<(typeof this.ponds)[number]>()
    for (const at of shores) {
      // Geese keep to the bank of the pond next to their village.
      const waters = this.ponds.filter(q => dist(q.at, at) < 27).sort((a, b) => dist(a.at, at) - dist(b.at, at))
      if (waters[0]) near.add(waters[0])
      const test = (p: Point) => open(p, 0.12, 130) && land.y(...p) < 1.5
      for (const pond of waters.slice(0, 3)) {
        const rnd = seeded(pond.at, 5)
        const edge = pond.cells.filter(c => !pond.cells.some(q => q[0] === c[0] + 1 && q[1] === c[1]))
        const bank = [0, 1, 2, 3].reduce<Point | undefined>(
          (found, _) => found ?? seat(rnd.pick(edge), 0.8, 5, rnd, 0.45, p => test(p) && wet(p)),
          undefined
        )
        if (!bank) continue
        herd(bank, ['goose', 'goose', 'goose', 'goose', 'goose'], 1, rnd, test)
        break
      }
    }
    if (!winter)
      for (const pond of this.ponds) {
        const rnd = seeded(pond.at, 7)
        if (!rnd.chance(0.45) && !near.has(pond)) continue
        const deep = ([x, z]: Point) => land.y(x, z) < -0.13 && land.walk(x, z) < 0
        const at = rnd.pick(pond.cells)
        const flock = herd(at, ['drake', 'duck', 'duck', 'drake'], 1.5, rnd, deep, { swims: true, reach: 3 })
        // The brood of the first duck paddles behind her in a line.
        flock.souls[1].lag = rnd.chance(0.6) ? 4 + Math.floor(rnd.n(0, 2.9)) : 0
      }
    // The forest does not change when a house goes up, so its deer are
    // looked for once a season and only step back from new neighbours.
    if (this.forest !== land.season.value) {
      this.forest = land.season.value
      this.wild = []
      const farm = herds.splice(0)
      // Deer stand where the forest gives way to grass, far from any hearth.
      for (let gx = x0 + 6; gx < x0 + w - 6; gx += 13)
        for (let gz = z0 + 6; gz < z0 + h - 6; gz += 13) {
          const rnd = seeded([gx, gz], 11)
          if (!rnd.chance(m ? 0.24 : 0.8)) continue
          for (let i = 0; i < 16; i++) {
            const p: Point = [gx + rnd.n(-5, 5), gz + rnd.n(-5, 5)]
            if (land.zone(...p) === 1 || !open(p, 0.8, 96)) continue
            const a = rnd.n(0, tau)
            const wood = [0, 1, 2, 3, 4, 5, 6, 7]
              .map((j): Point => [p[0] + 4.6 * Math.cos(a + (j * tau) / 8), p[1] + 4.6 * Math.sin(a + (j * tau) / 8)])
              .find(q => land.zone(...q) === 1 && land.y(...q) > 0.3)
            if (!wood || homes.some(q => dist(p, q) < 13)) continue
            if (m?.places.some(q => dist(q.at, p) < 7)) continue
            const family = herd(
              p,
              rnd.chance(0.6) ? ['stag', 'doe', 'doe', 'doe'] : ['doe', 'doe', 'doe'],
              1.5,
              rnd,
              q => open(q, 0.6, 120)
            )
            family.souls.forEach((s, j) => {
              s.wild = [
                wood[0] + (wood[0] - p[0]) * 0.5 + rnd.n(-1, 1),
                wood[1] + (wood[1] - p[1]) * 0.5 + rnd.n(-1, 1),
              ]
              if (j === family.souls.length - 1) s.size = 0.66
            })
            break
          }
        }
      this.wild = herds.splice(0)
      herds.push(...farm)
    }
    herds.push(...this.wild.filter(h => !buildings.some(b => dist(b.at, h.at) < 7)))
    this.herds = herds
    this.rooks = []
    const perch = (at: Point, n: number, rnd: Random) => {
      for (let i = 0; i < n; i++) {
        const p: Point = [at[0] + rnd.n(-2, 2), at[1] + rnd.n(-1.5, 1.5)]
        if (land.y(...p) > 0.15) this.rooks.push({ at: p, seed: rnd.n(0, 50), alarm: 0, aloft: 0 })
      }
    }
    m?.crofts.forEach((f, i) => f.crop !== 'apple' && !(i % 3) && perch(f.at, 4, seeded(f.at, 3)))
  }

  // ------------------------------------------------------------ how they move

  private threat(x: number, z: number, reach: number) {
    let best = reach * reach,
      from = -1
    for (let i = 0; i < this.crowd.length; i += 2) {
      const d = (this.crowd[i] - x) ** 2 + (this.crowd[i + 1] - z) ** 2
      if (d < best) {
        best = d
        from = i
      }
    }
    return from < 0 ? undefined : ([this.crowd[from], this.crowd[from + 1], Math.sqrt(best)] as const)
  }
  private place(r: Round, time: number) {
    let t = ((time % r.total) + r.total) % r.total,
      walked = 0
    for (let i = 0; ; i++) {
      const last = i === r.at.length - 1
      const next = r.at[(i + 1) % r.at.length],
        walk = r.way[i] / r.pace
      if (t < walk || last) {
        if (t < walk) {
          const f = t / walk,
            s = t * r.pace
          return {
            x: mix(r.at[i][0], next[0], f),
            z: mix(r.at[i][1], next[1], f),
            yaw: r.yaw[i],
            gait: clamp(Math.min(t, walk - t) * 5),
            walked: walked + s,
            rest: 0,
          }
        }
      }
      t -= walk
      walked += r.way[i]
      if (t < r.rest[i] || last) {
        const f = smooth(clamp((t - r.rest[i] + 1.1) / 1.1))
        return {
          x: next[0],
          z: next[1],
          yaw: turn(r.yaw[i], r.yaw[(i + 1) % r.at.length], f),
          gait: 0,
          walked,
          rest: Math.min(t, r.rest[i] - t),
        }
      }
      t -= r.rest[i]
    }
  }
  private quadruped(
    s: Soul,
    x: number,
    y: number,
    z: number,
    yaw: number,
    gait: number,
    walked: number,
    grazing: number,
    lie: number,
    near: boolean,
    leap = 0
  ) {
    const { a, body, head, fore, hind, tail, far } = this.beast[s.kind as keyof typeof models.beasts]
    const t = this.t,
      l = a.legs[0][1]
    frame(x, y + leap * l * 0.4 - lie * l * 0.68, z, yaw, s.size)
    this.shadow.emit(
      0,
      0.025 + lie * l * 0.68 - leap * l * 0.4,
      0,
      0,
      0,
      0,
      a.legs[0][0] * 7,
      1,
      (a.legs[0][2] - a.legs[1][2]) * 2.3
    )
    if (!near) return far.emit()
    const beat = (walked * 2.6) / l
    const sway = Math.sin(beat) * 0.02 * gait,
      breath = 1 + 0.008 * Math.sin(t * 1.9 + s.seed)
    const pitch = leap ? 0.22 * Math.cos(beat) * leap : grazing * 0.03
    body.emit(0, gait * 0.012 * l * Math.abs(Math.sin(beat)), 0, pitch, 0, sway, breath, 1, 1)
    const nibble = grazing * (0.045 * Math.sin(t * 5.3 + s.seed) + 0.05 * Math.sin(t * 0.9 + s.seed * 2))
    const look =
      (1 - grazing) * (1 - gait * 0.8) * 0.55 * Math.sin(t * 0.37 + s.seed) * Math.sin(t * 0.13 + s.seed * 3)
    head.emit(
      0,
      a.neck[0] * (1 - 0.13 * grazing),
      a.neck[1] + a.neck[0] * 0.05 * grazing,
      a.graze * grazing * 1.12 + nibble + gait * 0.05 * Math.sin(beat * 2) - leap * 0.16,
      look + grazing * 0.18 * Math.sin(t * 0.41 + s.seed)
    )
    a.legs.forEach(([hx, hy, hz], i) => {
      for (const d of [-1, 1]) {
        // Diagonal pairs at a walk, front and back pairs in a gallop.
        const phase = leap ? beat + i * 2.5 + d * 0.25 : beat + (d * (i ? -1 : 1) > 0 ? 0 : Math.PI)
        const swing = Math.sin(phase) * gait * (leap ? 0.95 : 0.42)
        const folded = lie * (i ? 1.28 : -1.36)
        ;(i ? hind : fore).emit(
          d * (hx + lie * 0.02),
          hy + lie * 0.05 * l,
          hz,
          swing - folded * (i ? 1 : -1) * 1,
          0,
          0
        )
      }
    })
    const wag =
      s.kind === 'dog'
        ? Math.sin(t * 9 + s.seed) * 0.5
        : 0.22 * Math.sin(t * 1.4 + s.seed) * Math.max(0, Math.sin(t * 0.31 + s.seed)) * 2
    tail?.emit(0, a.rump[0], a.rump[1], leap ? -1.1 : 0, 0, wag)
  }
  private bird(
    s: Soul,
    x: number,
    y: number,
    z: number,
    yaw: number,
    gait: number,
    walked: number,
    peck: number,
    near: boolean,
    scratch = 0,
    flutter = 0
  ) {
    const { a, body, head, leg, far } = this.fowl[s.kind as keyof typeof models.fowls]
    const t = this.t
    const hop = flutter * (0.05 + 0.05 * Math.abs(Math.sin(t * 9 + s.seed)))
    frame(x, y + hop, z, yaw, s.size)
    if (leg) this.shadow.emit(0, 0.02 - hop, 0, 0, 0, 0, 0.21, 1, 0.3)
    if (!near) return far.emit()
    const beat = walked * 24,
      h = a.leg?.[1] ?? 0.03
    const tilt = peck * 0.36 - flutter * 0.25
    const c = Math.cos(tilt),
      n = Math.sin(tilt)
    const waddle = (s.kind === 'goose' ? 0.11 : 0.03) * gait * Math.sin(beat)
    body.emit(0, h * (1 - c), -h * n, tilt, 0, waddle)
    // The head stays put in the air and catches up in jerks while walking.
    const jerk = gait * 0.016 * Math.sin(beat * 2 + 0.6)
    const [ny, nz] = a.neck
    const dab = peck * (0.12 * Math.sin(t * 13 + s.seed) - 0.05)
    head.emit(
      -waddle * ny,
      h + (ny - h) * c - nz * n,
      -h * n * 0 + (ny - h) * n + nz * c + jerk,
      (a.peck - 0.36) * peck + dab + tilt,
      (1 - peck) *
        (1 - gait) *
        0.7 *
        Math.sign(Math.sin(t * 0.9 + s.seed)) *
        smooth(clamp(Math.abs(Math.sin(t * 0.9 + s.seed)) * 3))
    )
    if (leg)
      for (const d of [-1, 1])
        leg.emit(
          d * a.leg![0],
          h + Math.max(0, d * Math.cos(beat)) * gait * 0.018,
          a.leg![2],
          d * Math.sin(beat) * 0.62 * gait + (d > 0 ? scratch * (0.5 + 0.5 * Math.sin(t * 17)) : 0) + flutter * 0.6
        )
    if (flutter > 0.05)
      for (const i of [0, 1]) {
        const f = (0.4 + 0.75 * Math.sin(t * 34 + s.seed)) * flutter
        this.wings.hen[i].emit((i ? 1 : -1) * 0.055, 0.2, 0.03, 0, 0, i ? f : -f, 0.9)
      }
  }
  /** A startled beast hops and turns once. Returns how far along it is. */
  private startled(s: Soul, x: number, y: number, z: number, yaw: number, herd: number, n: number) {
    if (!this.yard || n > 99) return 0
    const { roster, clock, frameNo } = this.yard
    const fowl = s.kind in this.fowl
    const key = personKey(fowl ? Group.hen : Group.beast, kinds.indexOf(s.kind) * 1000 + herd, n)
    const height = fowl ? 0.34 : this.beast[s.kind as keyof typeof models.beasts].a.neck[0] * 1.15 * s.size
    roster.add(key, x, y, z, yaw, height, 0)
    const g = roster.guest(key)
    if (!g) return 0
    g.seen = frameNo
    const f = 1 - (g.until - clock) / (fowl ? 1.1 : 2.6)
    if (f >= 1) g.key = 0
    return f > 0 && f < 1 ? f : 0
  }
  private herd(h: Herd, near: number, index: number) {
    const { land, t, dt } = this
    h.souls.forEach((s, n) => {
      if (h.swims) return this.paddle(s, near)
      const p = this.place(s.round, t + s.seed)
      const fowl = s.kind in this.fowl
      let { x, z, yaw, gait, walked } = p
      if (s.wild) {
        // Deer bolt into the wood and return once the path is quiet again.
        const danger = this.threat(mix(x, s.wild[0], s.flight), mix(z, s.wild[1], s.flight), 4.6 + (n % 2))
        if (danger) s.fright = 9 + n
        else s.fright = Math.max(0, s.fright - dt)
        const way = dist([x, z], s.wild)
        const before = s.flight
        s.flight = clamp(s.flight + (s.fright > 0 ? (dt * 3.4) / way : (-dt * 0.42) / way))
        const running = s.flight > before,
          back = s.flight < before
        if (s.flight > 0) {
          const home = Math.atan2(x - s.wild[0], z - s.wild[1])
          yaw = running ? home + Math.PI : back ? home : home + 0.4 * n
          const moved = Math.abs(s.flight - before) > 0
          x = mix(x, s.wild[0], s.flight)
          z = mix(z, s.wild[1], s.flight)
          walked = s.flight * way
          gait = moved ? 1 : 0
          this.quadruped(s, x, land.y(x, z), z, yaw, gait, walked, 0, 0, this.close([x, z], near), running ? 1 : 0)
          return
        }
      } else if (fowl || s.kind === 'cat' || s.kind === 'sheep') {
        const reach = s.kind === 'goose' ? 0.8 : s.kind === 'sheep' ? 1 : 0.72
        const foe = this.threat(x + s.dx, z + s.dz, reach)
        const k = 1 - Math.exp(-dt * (foe ? 5 : 0.7))
        const a = foe ? Math.atan2(x + s.dx - foe[0], z + s.dz - foe[1]) : 0
        const push = foe ? (reach - foe[2]) * 1.6 : 0
        const ox = s.dx,
          oz = s.dz
        s.dx += ((foe ? s.dx + Math.sin(a) * push : 0) - s.dx) * k
        s.dz += ((foe ? s.dz + Math.cos(a) * push : 0) - s.dz) * k
        const far = Math.hypot(s.dx, s.dz)
        if (far > 0.8) {
          s.dx *= 0.8 / far
          s.dz *= 0.8 / far
        }
        const speed = Math.hypot(s.dx - ox, s.dz - oz) / Math.max(dt, 0.001)
        s.wing += (clamp(speed * 1.4 - 0.3) - s.wing) * Math.min(1, dt * 9)
        if (speed > 0.12) yaw = turn(yaw, Math.atan2(s.dx - ox, s.dz - oz), clamp(speed * 2))
        x += s.dx
        z += s.dz
        gait = Math.max(gait, clamp(speed * 4))
        walked += far * 3
      }
      const y = land.y(x, z),
        close = this.close([x, z], near)
      const f = close ? this.startled(s, x, y, z, yaw, index, n) : 0
      if (f && fowl) {
        yaw += f * 7.5
        this.bird(s, x, y + 0.62 * Math.sin(Math.PI * f), z, yaw, 0, 0, 0, close, 0, 1)
        return
      }
      if (f) {
        // Raise the head and look at whoever is asking.
        const face = Math.atan2(this.eye.x - x, this.eye.z - z)
        yaw = turn(yaw, face, smooth(clamp(f * 5)) * smooth(clamp((1 - f) * 5)))
        this.quadruped(s, x, y + 0.05 * Math.abs(Math.sin(f * 9)) * (1 - f), z, yaw, 0, 0, 0, 0, close)
        return
      }
      const busy = clamp(p.rest * 2)
      if (fowl) {
        const mood = Math.sin(t * 1.15 + s.seed * 5) + 0.45 * Math.sin(t * 2.7 + s.seed)
        const pecks = gait ? 0 : busy * smooth(clamp(mood * 2.6))
        const scratch = !gait && mood < -0.85 && s.kind !== 'goose' ? busy : 0
        this.bird(
          s,
          x,
          y,
          z,
          yaw,
          gait,
          walked,
          this.dusk ? 0 : pecks,
          close,
          scratch,
          s.kind === 'goose' ? 0 : s.wing
        )
        return
      }
      const mood = Math.sin(t * 0.21 + s.seed * 4) + 0.3 * Math.sin(t * 0.53 + s.seed)
      const hunter = s.kind === 'dog' || s.kind === 'cat'
      const lie =
        hunter || (n % 3 === 1 && s.kind !== 'pig' && s.kind !== 'goat') || this.dusk
          ? busy * smooth(clamp((p.rest - 1.4) * 0.9))
          : 0
      const grazing = gait || hunter ? 0 : busy * smooth(clamp(mood * 1.7 + 1.15)) * (1 - lie)
      this.quadruped(s, x, y, z, yaw, gait, walked, grazing, s.wild ? 0 : lie, close)
    })
  }
  private paddle(s: Soul, near: number) {
    const t = this.t
    const p = this.place(s.round, t + s.seed)
    const y = surface - 0.022 + 0.006 * Math.sin(t * 1.7 + s.seed)
    const dabble = p.gait ? 0 : smooth(clamp(Math.sin(t * 0.7 + s.seed * 3) * 3 - 1.6)) * clamp(p.rest * 2)
    this.bird(s, p.x, y, p.z, p.yaw, 0, 0, dabble, this.close([p.x, p.z], near))
    if (p.gait > 0.4) this.ripple(p.x, p.z, 0.16 + 0.05 * Math.sin(t * 5), 3)
    for (let i = 1; i <= s.lag; i++) {
      const q = this.place(s.round, t + s.seed - 0.45 - i * 0.42)
      frame(q.x + 0.02 * Math.sin(i * 5 + t), y + 0.012, q.z, q.yaw + 0.12 * Math.sin(t * 3 + i))
      this.small.duckling.emit()
    }
  }
  private ripple(x: number, z: number, r: number, sheet: number) {
    frame(x, surface + 0.006, z, 0)
    this.rings[Math.min(this.rings.length - 1, sheet)].emit(0, 0, 0, 0, 0, 0, r, 1, r)
  }
  private close(p: Point, near: number) {
    return (this.eye.x - p[0]) ** 2 + (this.eye.z - p[1]) ** 2 + (this.eye.y - this.land.y(...p)) ** 2 < near * near
  }
  private flap(part: 'crow' | 'swallow', beat: number, spread = 1) {
    const w = this.wings[part]
    w[0].emit(0, part === 'crow' ? 0.09 : 0.006, 0.015, 0, 0, -beat, spread)
    w[1].emit(0, part === 'crow' ? 0.09 : 0.006, 0.015, 0, 0, beat, spread)
  }
  private sky(state: State) {
    const { t, dt, eye, land } = this
    for (const r of this.rooks) {
      if (Math.hypot(r.at[0] - eye.x, r.at[1] - eye.z) > 42) continue
      const foe = this.threat(...r.at, 2)
      r.alarm = foe ? 7 + (r.seed % 5) : Math.max(0, r.alarm - dt)
      r.aloft = clamp(r.aloft + dt * (r.alarm > 0 ? 0.55 : -0.24))
      const f = smooth(r.aloft)
      const hop = Math.floor(t * 0.42 + r.seed),
        a = hash(hop, Math.floor(r.seed * 91)) * tau,
        b = hash(hop - 1, Math.floor(r.seed * 91)) * tau
      const g = clamp(((t * 0.42 + r.seed) % 1) * 5)
      const px = r.at[0] + 0.24 * mix(Math.sin(b), Math.sin(a), g),
        pz = r.at[1] + 0.24 * mix(Math.cos(b), Math.cos(a), g)
      const o = t * 0.9 + r.seed
      const x = px + Math.sin(o) * 2.7 * f,
        z = pz + Math.cos(o) * 2.7 * f
      if (f < 0.02) {
        const peck = g < 1 ? 0 : Math.max(0, Math.sin(t * 6 + r.seed)) * 0.6
        frame(x, land.y(x, z) + 0.05 + 0.07 * Math.sin(g * Math.PI), z, a, 1, peck)
        this.small.crow.emit()
        continue
      }
      frame(x, land.y(x, z) + 0.05 + f * (2.6 + (r.seed % 2)), z, o + Math.PI / 2, 1, -0.2 * (1 - f))
      this.small.flyer.emit()
      this.flap('crow', 0.12 + Math.sin(t * 11 + r.seed) * mix(0.8, 0.42, f))
    }
    const fade = (x: number, y: number, z: number, d: number) =>
      clamp((Math.hypot(eye.x - x, eye.y - y, eye.z - z) - d) / 4)
    // Jackdaws wheel around the keep and mostly glide.
    for (let i = 0; i < 5; i++) {
      const a = t * 0.17 + i * 1.31 + 0.2 * Math.sin(t * 0.1 + i),
        r = 7 + 1.9 * Math.sin(i * 2.4 + t * 0.07)
      const x = homes[0][0] + Math.sin(a) * r,
        z = homes[0][1] + Math.cos(a) * r,
        y = 9.4 + 1.2 * Math.sin(i * 1.7 + t * 0.12)
      const s = fade(x, y, z, 5)
      if (s < 0.02) continue
      frame(x, y, z, a + Math.PI / 2, 1.15 * s)
      const glide = smooth(clamp(Math.sin(t * 0.5 + i * 2) * 2 + 0.6))
      this.small.flyer.emit(0, 0, 0, 0, 0, -0.2)
      this.flap('crow', mix(Math.sin(t * 9 + i) * 0.6, 0.12, glide))
    }
    if (land.season.value === 3 || this.dusk) return
    // Swallows hunt low over the roofs in fast, tilting loops.
    const town = state.towns[0].buildings.filter(b => b && built(b))
    for (let i = 0; i < Math.min(7, 2 + town.length); i++) {
      const c = town[(i * 5) % Math.max(1, town.length)]?.at ?? homes[0]
      const w = t * 0.86 + i * 2.7
      const loop = (w: number): Vec => [
        c[0] + 4.3 * Math.sin(w) + 1.6 * Math.sin(2.3 * w + i),
        3.9 + 0.9 * Math.sin(1.7 * w + i) + 0.5 * Math.sin(3.1 * w),
        c[1] + 4.1 * Math.cos(0.83 * w) + 1.4 * Math.cos(2.1 * w + i),
      ]
      const p = loop(w),
        q = loop(w + 0.05)
      const y = p[1] + land.y(p[0], p[2])
      const s = fade(p[0], y, p[2], 2.5)
      if (s < 0.02) continue
      frame(p[0], y, p[2], Math.atan2(q[0] - p[0], q[2] - p[2]), 1.15 * s, clamp((p[1] - q[1]) * 1.4, -0.5, 0.5))
      this.small.swallow.emit()
      this.flap('swallow', Math.sin(t * 17 + i) * smooth(clamp(Math.sin(t * 1.3 + i) * 2 + 0.7)) * 0.7 + 0.14)
    }
  }
  private waters() {
    const { t, eye } = this
    if (this.land.season.value === 3) return
    this.ponds.forEach((pond, n) => {
      if (Math.hypot(pond.at[0] - eye.x, pond.at[1] - eye.z) > 40) return
      const slots = Math.min(5, 1 + Math.floor(pond.cells.length / 22))
      for (let i = 0; i < slots; i++) {
        const u = t / 6.4 + hash(n, i),
          k = Math.floor(u),
          age = (u - k) * 6.4
        const cell = pond.cells[Math.floor(hash(k * 7 + i, n * 13 + 5) * pond.cells.length)]
        const [x, z] = [cell[0] + hash(k, i) * 0.8 - 0.4, cell[1] + hash(i + 9, k) * 0.8 - 0.4]
        const circles = (x: number, z: number, age: number, size: number) => {
          for (let j = 0; j < 3; j++) {
            const a = age - j * 0.34
            if (a > 0 && a < 2.5) this.ripple(x, z, size * (0.05 + a * 0.3), Math.floor(a * 1.9))
          }
        }
        if (hash(k * 3 + 1, n * 5 + i) > 0.24) {
          circles(x, z, age, 0.8)
          continue
        }
        // Now and then one leaps after a fly.
        const yaw = hash(k, n) * tau,
          f = age / 0.72,
          l = 0.62
        circles(x, z, age, 0.9)
        circles(x + Math.sin(yaw) * l, z + Math.cos(yaw) * l, age - 0.72, 1.35)
        if (f >= 1) continue
        frame(
          x + Math.sin(yaw) * l * f,
          surface - 0.05 + 4 * f * (1 - f) * 0.36,
          z + Math.cos(yaw) * l * f,
          yaw,
          1.15,
          (f - 0.5) * 2.2
        )
        this.small.fish.emit(0, 0, 0, 0, Math.sin(t * 30) * 0.2)
      }
    })
  }

  /** A draught ox in front of a cart: the brown cow walking `walked` metres. */
  ox(x: number, y: number, z: number, yaw: number, walked: number, gait: number, near: boolean, t: number) {
    this.t = t
    this.quadruped(draught, x, y, z, yaw, gait, walked, 0, 0, near)
  }
  update(state: State, t: number, dt: number, eye: T.Vector3, craft: number, crowd: number[], yard?: Yard) {
    this.yard = yard
    this.settle(state)
    this.t = t
    this.dt = Math.min(dt, 0.25)
    this.crowd = crowd
    this.eye.copy(eye)
    this.dusk = this.land.terrain.material.emissiveIntensity > 0.17
    const rich = [0.55, 0.75, 1, 1.25][craft]
    this.herds.forEach((h, index) => {
      const large = !(h.souls[0].kind in this.fowl)
      const d = Math.hypot(h.at[0] - eye.x, h.at[1] - eye.z, eye.y) - h.reach
      if (d < (large ? 74 : 44) * Math.sqrt(rich)) this.herd(h, (large ? 25 : 15) * rich, index)
    })
    this.sky(state)
    this.waters()
  }
}
