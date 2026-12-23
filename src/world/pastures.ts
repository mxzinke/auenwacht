import { built, dist, homes, mirror, mix, radius, segment, type Point, type State } from '../state'
import { withinCroft } from '../realm'
import type * as models from './animals'
import { fold } from './cellar'
import type { Land } from './land'
import { lindenSpot } from './linden'
import { hash, Random, tau } from './random'

type Kind = keyof typeof models.beasts | keyof typeof models.fowls
/** Seconds of life are derived from the clock alone: a round of short walks
 * and rests. Only fright is remembered, and it never touches the rules. */
export interface Round {
  at: Point[]
  /** Length of each leg and the rest that follows it. */
  way: number[]
  rest: number[]
  yaw: number[]
  total: number
  pace: number
}
export interface Soul {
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
  /** How far the neighbours have nudged this one aside, and where it stood last. */
  shove: Point
  stood?: Point
}
export interface Herd {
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
  hare: [0.5, 2, 9],
  fox: [0.55, 4, 12],
  boar: [0.3, 4, 13],
  wolf: [0.62, 3, 10],
  goose: [0.25, 3, 11],
  drake: [0.21, 2, 9],
  duck: [0.21, 2, 9],
}
const chick: [number, number, number] = [0.33, 1.1, 5]

export class Pastures {
  remote = false
  private key = ''
  herds: Herd[] = []
  private wild: Herd[] = []
  private forest = -1
  rooks: Rook[] = []
  ponds: { at: Point; cells: Point[] }[] = []
  constructor(
    private land: Land,
    ponds?: Pastures['ponds']
  ) {
    if (ponds) this.ponds = ponds
    else this.lakes()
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

  settle(state: State) {
    if (this.remote) return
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
    // Test only nearby obstacles on each short step of a grazing route.
    const lots = new Map<number, typeof buildings>(),
      curtains = new Map<number, typeof walls>()
    function register<T>(map: Map<number, T[]>, a: Point, b: Point, r: number, item: T) {
      for (let x = Math.floor((Math.min(a[0], b[0]) - r) / 8); x <= Math.floor((Math.max(a[0], b[0]) + r) / 8); x++)
        for (
          let z = Math.floor((Math.min(a[1], b[1]) - r) / 8);
          z <= Math.floor((Math.max(a[1], b[1]) + r) / 8);
          z++
        ) {
          const key = x * 100 + z
          const group = map.get(key)
          if (group) group.push(item)
          else map.set(key, [item])
        }
    }
    for (const b of buildings) register(lots, b.at, b.at, radius(b.kind) + 1.4, b)
    // Nobody grazes on the green under the linden.
    const court = lindenSpot(state, land)
    for (const w of walls) register(curtains, w.a, w.b, 0.55, w)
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
      if (court && dist(court, p) < 4.4) return false
      // Woodpiles, carts and benches stand round a house: keep clear of them.
      const block = Math.floor(x / 8) * 100 + Math.floor(z / 8)
      if (lots.get(block)?.some(b => dist(b.at, p) < radius(b.kind) + 0.62 + margin * 0.5)) return false
      if (curtains.get(block)?.some(w => segment(p, w.a, w.b) < 0.55)) return false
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
          shove: [0, 0],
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
            // Cattle and sheep stay off the village lanes.
            const test = (p: Point) => open(p, 0.62)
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
        if (goats) herd(goats, ['goat', 'goat', 'goat', 'dog'], 1.1, rnd, open).souls[2].size = 0.56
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
      // Few and far between: deer and foxes where the forest gives way to
      // grass, wild boar inside it, hares out on the meadows. All of them
      // keep far from any hearth and bolt for cover when someone comes.
      const wood = (p: Point) => {
        const [x, z] = p
        if (x < x0 + 2 || z < z0 + 2 || x > x0 + w - 3 || z > z0 + h - 3) return false
        const y = land.y(x, z)
        if (land.zone(x, z) !== 1 || y < 0.3 || y > 5) return false
        if (Math.abs(land.y(x + 0.4, z) - y) + Math.abs(land.y(x, z + 0.4) - y) > 0.35) return false
        return land.pathDistance(p, 1) > 0.6 && !homes.some(q => dist(p, q) < 14)
      }
      const cover = (p: Point, rnd: Random, reach = 4.6) => {
        const a = rnd.n(0, tau)
        return [0, 1, 2, 3, 4, 5, 6, 7]
          .map((j): Point => [p[0] + reach * Math.cos(a + (j * tau) / 8), p[1] + reach * Math.sin(a + (j * tau) / 8)])
          .find(q => land.zone(...q) === 1 && land.y(...q) > 0.3)
      }
      const flee = (family: Herd, to: Point, rnd: Random, far = 0.5) =>
        family.souls.forEach(s => {
          s.wild = [
            to[0] + (to[0] - family.at[0]) * far + rnd.n(-1, 1),
            to[1] + (to[1] - family.at[1]) * far + rnd.n(-1, 1),
          ]
        })
      for (let gx = x0 + 6; gx < x0 + w - 6; gx += 13)
        for (let gz = z0 + 6; gz < z0 + h - 6; gz += 13) {
          const rnd = seeded([gx, gz], 11)
          const roll = rnd.next(),
            deer = m ? 0.11 : 0.4,
            boar = deer + (m ? 0.05 : 0.15),
            fox = boar + (m ? 0.07 : 0.2)
          if (roll >= fox) continue
          for (let i = 0; i < 16; i++) {
            const p: Point = [gx + rnd.n(-5, 5), gz + rnd.n(-5, 5)]
            if (m?.places.some(q => dist(q.at, p) < 7)) break
            if (roll < deer || roll >= boar) {
              if (land.zone(...p) === 1 || !open(p, 0.8, 96)) continue
              const to = cover(p, rnd)
              if (!to || homes.some(q => dist(p, q) < 13)) continue
              if (roll >= boar) {
                // A fox trots along the edge of the wood, alone.
                flee(
                  herd(p, ['fox'], 1.2, rnd, q => open(q, 0.6, 140)),
                  to,
                  rnd
                )
                break
              }
              const family = herd(p, rnd.chance(0.5) ? ['stag', 'doe', 'doe'] : ['doe', 'doe'], 1.5, rnd, q =>
                open(q, 0.6, 120)
              )
              flee(family, to, rnd)
              if (family.souls.length > 2) family.souls[2].size = 0.66
              break
            }
            // Wild boar root under the trees: a sow or two with striped young.
            if (!wood(p)) continue
            const to = cover(p, rnd, 3.4) ?? p
            const lone = rnd.chance(0.25)
            const sounder = herd(
              p,
              Array.from({ length: lone ? 1 : 3 + Math.floor(rnd.n(0, 2.99)) }, (): Kind => 'boar'),
              1.3,
              rnd,
              wood
            )
            sounder.souls.forEach((s, j) => (s.size = lone ? 1.12 : j === 0 ? 1 : j === 1 ? 0.9 : rnd.n(0.38, 0.46)))
            flee(sounder, to, rnd, 0.8)
            break
          }
        }
      // Hares sit out in the open grass and along the edges of the fields.
      for (let gx = x0 + 4; gx < x0 + w - 4; gx += 11)
        for (let gz = z0 + 4; gz < z0 + h - 4; gz += 11) {
          const rnd = seeded([gx, gz], 17)
          if (!rnd.chance(m ? 0.1 : 0.3)) continue
          for (let i = 0; i < 10; i++) {
            const p: Point = [gx + rnd.n(-4.5, 4.5), gz + rnd.n(-4.5, 4.5)]
            if (land.zone(...p) === 1 || !open(p, 0.7, 60, undefined, true)) continue
            if (homes.some(q => dist(p, q) < 12) || m?.places.some(q => dist(q.at, p) < 6)) continue
            const run = rnd.n(0, tau)
            const to: Point = cover(p, rnd, 5) ?? [p[0] + Math.cos(run) * 5, p[1] + Math.sin(run) * 5]
            flee(
              herd(p, rnd.chance(0.3) ? ['hare', 'hare'] : ['hare'], 1.4, rnd, q =>
                open(q, 0.5, 80, undefined, true)
              ),
              to,
              rnd,
              0.2
            )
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
}
