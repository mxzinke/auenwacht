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
  | 'mason'
  | 'kiln'
  | 'smelter'
  | 'armoury'
  | 'drill'
  | 'powder'
  | 'minster'
  | 'sawmill'
  | 'hops'
  | 'brewery'
  | 'tavern'
  | 'vineyard'
  | 'press'
  | 'sheepfold'
  | 'tannery'
  | 'weaver'
  | 'barn'
  | 'hunter'
/** The kinds of company that march, and the pieces the smith makes for them. */
export type Troop = 'spear' | 'bow' | 'rider' | 'ram' | 'sword' | 'halberd' | 'crossbow' | 'gun'
export type Job = Troop | 'shield' | 'mail' | 'keep' | 'infirmary' | 'repair' | 'cauldron'
/** Lessons of the drill ground: stand firm, march fast, strike hard. */
export type School = 'wall' | 'pace' | 'blade'
export type Goods = number[]
export type Fort = 'timber' | 'stone' | 'gate'
export type Work = 'stone' | 'gate' | 'iron' | 'mend' | 'cauldron'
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
  | { type: 'teach'; id: number; school: School }
  | { type: 'craft'; site: number; recipe: number | null }
  | { type: 'cancel'; slot: number }
  | { type: 'trade'; deal: number }
  | { type: 'road'; a: Point; b: Point }
  | { type: 'wall'; kind: Fort; a: Point; b: Point }
  /** Without corners the master builder proposes the line. */
  | { type: 'ring'; kind: Fort; points: Point[] }
  | { type: 'petrify' | 'halt' }
  | { type: 'remove' | 'open' | 'raze'; id: number }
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
  /** Percentage of a full catch in the shared water, or of the deer left around a hunter. */
  catch?: number
  duration: number
  left: number
  travel: number
  hp: number
  on: boolean
  made: number
  /** Mines of the march: 0 iron, 1 copper, 2 silver. */
  vein?: number
  /** The recipe the player settled on. Without one the master decides. */
  craft?: number
  /** The recipe in work, or the finished stages of a church. */
  doing: number
  /** No masons, no master builder or no material yet. */
  waits: boolean
  /** Finished deliveries. At `march.linden.proof` the house may hang out the master's sign. */
  loads: number
  /** Ticks left on the scaffold for that sign. The house rests meanwhile. */
  refit: number
  master: boolean
  /** Hunger has driven the family away for now. The house stands empty. */
  gone?: boolean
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
  cauldron: boolean
  quiet_after: number
}
/** A length of town wall that is marked out but not built. */
export interface Stake {
  a: Point
  b: Point
  kind: Fort
  /** The palisade it replaces. */
  over: number | null
}
export const strength = (c: Catalog, w: Wall) => c.wallHp[w.iron ? 'iron' : w.kind]
export interface Town {
  stock: Goods
  produced: Goods
  spent: Goods
  buildings: (Building | null)[]
  walls: Wall[]
  survey: { stakes: Stake[]; left: number; lacks: number | null }
  paving: Point[][]
  queue: { job: Job; left: number; duration: number; recipient: number | null }[]
  castle: number
  under_fire: number
  keep: boolean
  infirmary: boolean
  /** Pitch over the castle gate. */
  cauldron: boolean
  /** Gangs of masons, each building one house at a time. */
  gangs: number
  /** Pay days in a row without enough coins. */
  arrears: number
  /** Short meals in a row. See `march.store.hunger`. */
  hunger: number
  /** Room for each ware, and for coins. Gifts and booty may lie on top. */
  space: number
  vault: number
  /** The privilege of each guild, or null without a letter. */
  charters: (number | null)[]
  homes: number
  residents: number
  seals: number
  envoy: number
}
export interface Squad {
  id: number
  side: number
  kind: Troop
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
  school?: School
  lesson?: { school: School; site: number; left: number }
  /** Beaten companies. Two make a proven company, five a veteran one. */
  feats: number
  /** Running for home after a lost battle. */
  routed: boolean
}
/** What flew: `ball` from a gun, `pitch` from a cauldron. */
export type Arm = 'blade' | 'arrow' | 'bolt' | 'ball' | 'pitch'
export const valour = (u: Squad) => Number(u.feats >= 2) + Number(u.feats >= 5)
export const engine = (k: Troop) => k === 'ram' || k === 'gun'
export const ranged = (k: Troop) => k === 'bow' || k === 'crossbow' || k === 'gun'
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
  /** 0 gentle, 1 knightly, 2 iron. */
  trial: number
  towns: [Town, Town]
  squads: Squad[]
  strikes: {
    from: Point
    to: Point
    side: number
    ranged: boolean
    at: number
    damage: number
    hit: Target
    arm: Arm
    by: number
  }[]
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
  /** Ore bodies of the march. */
  veins?: { at: Point; metal: number }[]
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
  recipes: Recipe[]
  /** Churches only. The material of a stage is taken when it begins. */
  stages: { name: string; price: Goods; work: number }[]
}
export interface Recipe {
  name: string
  input: Goods
  output: number
  batch: number
  work: number
  /** Left to himself the master stops at this stock. */
  enough: number
}
export interface Order {
  job: Job
  price: Goods
  name: string
  duration: number
  forge: boolean
  march: boolean
  wage: number
}
export interface Catalog {
  march: import('./realm').March | null
  wallHp: Record<Fort | 'iron', number>
  mend: Record<Fort, Goods>
  work: Record<'stone' | 'gate' | 'iron' | 'cauldron', Goods>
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
      : k === 'stable' || k === 'church' || k === 'vineyard' || k === 'sheepfold'
        ? 2.45
        : k === 'market'
          ? 2.1
          : k === 'tavern' || k === 'brewery' || k === 'barn'
            ? 2
            : k === 'tower'
              ? 1.15
              : k === 'mill' || k === 'farm' || k === 'drill' || k === 'hops'
                ? 2.25
                : k === 'minster'
                  ? 4.4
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
