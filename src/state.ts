/** Rust wire format. All positions are x/z coordinates in metres, all time in simulation ticks. */
export type Point = [number, number]
export type Kind =
  | 'castle'
  | 'market'
  | 'woodcutter'
  | 'quarry'
  | 'farm'
  | 'mill'
  | 'bakery'
  | 'fisher'
  | 'mine'
  | 'house'
  | 'gable'
  | 'smithy'
  | 'stable'
  | 'church'
  | 'tower'
export type Job = 'spear' | 'bow' | 'rider' | 'ram' | 'shield' | 'mail' | 'keep' | 'infirmary' | 'repair'
export type Goods = number[]
export type Fort = 'timber' | 'stone' | 'gate'
export type Work = 'stone' | 'gate' | 'iron' | 'mend'
export type Mode = 'realm' | 'campaign' | 'free' | 'duel' | 'skirmish'
export type Land = 'aue' | 'forst' | 'march'
export type Formation = 'line' | 'shield' | 'wedge'
export type Target =
  { kind: 'squad' | 'wall'; id: number } | { kind: 'castle' } | { kind: 'tower' | 'workshop'; site: number }
export type Command =
  | { type: 'deed'; deed: import('./realm').Deed }
  | { type: 'build'; kind: Kind; at: Point; facing?: number }
  | { type: 'street'; at: Point; facing: number; count: number }
  | { type: 'demolish' | 'toggle' | 'pave'; site: number }
  | { type: 'name'; site: number; name: string }
  | { type: 'order'; job: Job }
  | { type: 'equip'; id: number; job: Job }
  | { type: 'cancel'; slot: number }
  | { type: 'trade'; deal: number }
  | { type: 'road'; a: Point; b: Point }
  | { type: 'wall'; kind: Fort; a: Point; b: Point }
  | { type: 'remove' | 'open'; id: number }
  | { type: 'rework'; id: number; work: Work }
  | { type: 'station'; id: number; site: number }
  | { type: 'withdraw'; id: number }
  | { type: 'march' | 'waypoint'; ids: number[]; at: Point; target?: Target }
  | { type: 'hold' | 'guard'; ids: number[] }
  | { type: 'form'; ids: number[]; formation: Formation }
  | { type: 'envoy' | 'horn' | 'surrender' | 'continue' }

export interface Building {
  guild?: { trade: number; left: number; made: number }
  name?: string
  rank: 0 | 1 | 2
  masons: number
  bearing: number | null
  kind: Kind
  phase: 'arriving' | 'building' | 'waiting' | 'returning' | 'working' | 'delivering' | 'ready'
  at: Point
  path: Point[]
  rich: boolean
  /** Fishers only: percentage of a full catch in the shared water. */
  catch?: number
  duration: number
  left: number
  travel: number
  hp: number
  on: boolean
  made: number
  disruption: number
}
export interface Wall {
  id: number
  kind: Fort
  a: Point
  b: Point
  hp: number
  open: boolean
  iron: boolean
  quiet_after: number
}
export const strength = (c: Catalog, w: Wall) => c.wallHp[w.iron ? 'iron' : w.kind]
export interface Town {
  stock: Goods
  produced: Goods
  spent: Goods
  buildings: (Building | null)[]
  walls: Wall[]
  paving: Point[][]
  queue: { job: Job; left: number; duration: number; recipient: number | null }[]
  castle: number
  under_fire: number
  keep: boolean
  infirmary: boolean
  homes: number
  residents: number
  seals: number
  envoy: number
}
export interface Squad {
  id: number
  side: number
  kind: 'spear' | 'bow' | 'rider' | 'ram'
  at: Point
  facing: Point
  hp: number
  shield: boolean
  mail: boolean
  path: Point[]
  formation: Formation
  target: Target | null
  trail: { at: Point; way: Point[]; target: Target | null }[]
  cooldown: number
  wounded: number
  garrison: boolean
  station: number | null
  entrance: Point | null
  post: Point | null
  holding: boolean
  charge: number
  reforming: number
  last: number
}
export interface Post {
  owner: number | null
  claimant: number | null
  progress: number
  contested: boolean
}
export const bannerNames = ['Nordbanner', 'Talbanner', 'Südbanner']
export const companies = ['Wölfe', 'Falken', 'Bären']
export interface State {
  realm?: import('./realm').Realm
  banners: { posts: Post[]; held: [number, number] } | null
  mode: Mode
  land: Land
  /** The drawing of the march. Absent in the first land. */
  seed?: number
  tick: number
  truce: number
  towns: [Town, Town]
  squads: Squad[]
  strikes: { from: Point; to: Point; side: number; ranged: boolean; at: number; damage: number; hit: Target }[]
  log: { tick: number; side: number; text: string; cue: import('./audio').Cue }[]
  wave: number
  next_wave: number
  raid: boolean
  winner: number | null
  ending: string
}
export interface Ground {
  ways: Point[][]
  w: number
  h: number
  x0: number
  z0: number
  cm: number[]
  biome: number[]
  roads: boolean[]
}
export interface Plan {
  kind: Kind
  price: Goods
  name: string
  work: number
  input: number | null
  output: number | null
  batch: number
  build: number
}
export interface Order {
  job: Job
  price: Goods
  name: string
  duration: number
  forge: boolean
}
export interface Catalog {
  march: import('./realm').March | null
  wallHp: Record<Fort | 'iron', number>
  mend: Record<Fort, Goods>
  work: Record<'stone' | 'gate' | 'iron', Goods>
  hz: number
  posts: Point[]
  postRadius: number
  claimTicks: number
  holdTicks: number
  castleHp: number
  keepGain: number
  envoyTicks: number
  net: {
    nodes: Point[]
    lanes: { a: number; b: number; length: number }[]
    routes: { nodes: number[]; lanes: number[]; length: number }[]
  }
  ground: Ground
  limit: number
  maxArmy: number
  plans: Plan[]
  orders: Order[]
  trades: { price: Goods; reward: Goods }[]
  pact: Goods[]
  goods: string[]
}
export const built = (b: Building) => b.phase !== 'arriving' && b.phase !== 'building'
/** The same half-step alignment as the surveyor in the simulation. */
export function beside([x, z]: Point, facing: number, index: number): Point {
  const [dx, dz] = [
    [2.5, 0],
    [2, -2],
    [0, -2.5],
    [-2, -2],
    [-2.5, 0],
    [-2, 2],
    [0, 2.5],
    [2, 2],
  ][facing]
  return [x + index * dx, z + index * dz]
}
export const radius = (k: Kind) =>
  k === 'castle'
    ? 5
    : k === 'gable' || k === 'fisher'
      ? 1.65
      : k === 'stable' || k === 'church'
        ? 2.45
        : k === 'market'
          ? 2.1
          : k === 'tower'
            ? 1.15
            : k === 'mill' || k === 'farm'
              ? 2.25
              : 1.85
export const homes: Point[] = [
  [-7.5, -10.9],
  [39.5, 15.9],
]
export const mirror = ([x, z]: Point, side: number): Point => (side ? [32 - x, 5 - z] : [x, z])
// The Rust terrain uses local coordinates for half-metre ties on each bank.
const round = (x: number) => (x < 0 ? -Math.round(-x) : Math.round(x))
export function gridPoint([x, z]: Point): Point {
  return x > 16 || (x === 16 && z > 2.5) ? [32 - round(32 - x), 5 - round(5 - z)] : [round(x), round(z)]
}
export function gridIndex(p: Point, g: Ground) {
  const [x, z] = gridPoint(p)
  return x < g.x0 || x >= g.x0 + g.w || z < g.z0 || z >= g.z0 + g.h ? -1 : (z - g.z0) * g.w + x - g.x0
}
export const dist = (a: Point, b: Point) => Math.hypot(a[0] - b[0], a[1] - b[1])
export const mix = (a: number, b: number, t: number) => a + (b - a) * t
export const between = (a: Point, b: Point, t: number): Point => [mix(a[0], b[0], t), mix(a[1], b[1], t)]
export const clamp = (n: number, min = 0, max = 1) => Math.min(max, Math.max(min, n))
export const segment = (p: Point, a: Point, b: Point) => {
  const x = b[0] - a[0],
    z = b[1] - a[1]
  return dist(p, between(a, b, clamp(((p[0] - a[0]) * x + (p[1] - a[1]) * z) / Math.max(x * x + z * z, 0.001))))
}
export const length = (path: Point[]) => path.slice(1).reduce((d, p, i) => d + dist(p, path[i]), 0)
export function along(path: Point[], t: number): Point {
  let d = clamp(t) * length(path)
  for (let i = 1; i < path.length; i++) {
    const len = dist(path[i - 1], path[i])
    if (d <= len) return between(path[i - 1], path[i], d / Math.max(0.0001, len))
    d -= len
  }
  return path.at(-1)!
}
export function time(ticks: number) {
  const secs = Math.max(0, Math.ceil(ticks / 10))
  return Math.floor(secs / 60) + ':' + String(secs % 60).padStart(2, '0')
}
