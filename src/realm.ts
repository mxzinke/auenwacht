import {
  built,
  dist,
  type Troop,
  type Point,
  type State,
  type Kind,
  type Goods,
  type Fort,
  type Building,
  type Ground,
} from './state'
import type { LandmarkKind } from './world/landmarks'
/** The steward's three offices. He leads the watch, answers plain letters
 * and keeps the larder, each until his lord takes it back. */
export type Duty = 'guard' | 'court' | 'table'
export type Gift = 'fields' | 'forge' | 'trade'
export type Deed =
  | { act: 'claim'; place: number }
  | { act: 'raise' | 'leave'; site: number }
  | { act: 'settle'; site: number; option: number }
  | { act: 'alliance' | 'reconcile' | 'hear'; house: number }
  | { act: 'seal'; house: number; option: number }
  | { act: 'marry'; house: number; gift: Gift }
  | { act: 'tourney' }
  | { act: 'accept' | 'recall' | 'decline'; id: number }
  | { act: 'escort'; id: number; squad: number }
  | { act: 'charter' | 'found' | 'pledge' | 'fare' | 'grant'; option: number }
  | { act: 'pilgrimage'; place: number }
  | { act: 'return' }
  /** Turn the march into a quiet one, or back. */
  | { act: 'ease'; on: boolean }
  | { act: 'steward'; duty: Duty; on: boolean }
  | { act: 'appoint'; master: number }
  | { act: 'dismiss' }
  /** Without a `plan` the lord leads the watch himself. */
  | { act: 'answer'; pay: boolean; plan?: Tactic }
  /** 0 lets the barrels in or pays the ransom, 1 looks closer, 2 declines. */
  | { act: 'parley'; choice: number }
  /** Twenty casks of beer or ten of wine for the enemy, before he marches. */
  | { act: 'toast'; wine: boolean }
  /** Seal one of the two privileges of a guild. */
  | { act: 'bestow'; guild: number; option: number }
  /** Let a guild with a letter hang out its own signs. */
  | { act: 'entrust'; guild: number; on: boolean }
  /** Make this workshop a master's. */
  | { act: 'refine'; site: number }
export type LordKey = 'kunz' | 'wulf' | 'adelgund' | 'pankraz' | 'ottokar'
/** Which letter an enemy writes. The words are in folk/lines.json. */
export type Tone = 'declare' | 'paid' | 'beaten' | 'triumph' | 'oath'
/** Hold the gate, or take the supply train first. */
export type Tactic = 'gate' | 'train'
/** The bill of a battle. `breach`: what fell first, where and how soon. */
export interface Toll {
  stood: number[]
  fallen: number[]
  foes: number
  slain: number
  breach: [Fort, Point, number] | null
  lost: Goods
}
export interface Feud {
  lord: number
  stage: 'declared' | 'gathered' | 'marching'
  defied: boolean
  demand: Goods
  declared: number
  arrives: number
  until: number
  host: Troop[]
  camp: Point | null
  attackers: number[]
  /** They have had the lord's present and fight a quarter worse. */
  tipsy: boolean
  plan: Tactic | null
  toll: Toll
}

/** The court linden: what every guild has shown, and what it may ask for. */
export interface LindenBook {
  guilds: {
    name: string
    kinds: Kind[]
    /** `recipes`: what this letter changes in the workshops. */
    rights: {
      name: string
      gain: string
      cost: string
      recipes: { kind: Kind; index: number; input: Goods; batch: number }[]
    }[]
  }[]
  /** Five for each guild in order. Those without a guild stay hidden until they open. */
  leaves: { name: string; text: string; need: number; guild: number | null }[]
  /** Letters allowed by title, and leaves on a bough before its guild may ask. */
  letters: number[]
  asking: number
  /** Price of changing a letter, once a year. */
  renewal: Goods
  /** Renown for a full bough. */
  crown: number
  /** Deliveries, price and ticks for a master's sign. */
  proof: number
  sign: Goods
  refit: number
}
export interface Linden {
  /** Tick at which each leaf opened, 0 for a bud. */
  opened: number[]
  have: number[]
  /** Tick of the latest letter of each guild. */
  sealed: number[]
  trusted: boolean[]
}

export type AirKind = 'clear' | 'clouds' | 'rain' | 'thunder' | 'gale' | 'fog' | 'snow' | 'blizzard'
/** The weather by the rules. See crates/engine/src/realm/sky.rs. */
export interface Sky {
  kind: AirKind
  since: number
  until: number
  /** 0 to 100. */
  wind: number
  /** Wetness of the ground, 0 to 100. */
  wet?: number
  /** Snow on the ground, 0 to 100. */
  snow?: number
  /** What the gathering clouds will bring. */
  ahead: AirKind | null
  bolts: { tick: number; at: Point; hit: number | null }[]
}

/** Wolves on their way to a fold. See crates/engine/src/realm/wild.rs. */
export interface Pack {
  count: number
  step: 'stalking' | 'feeding' | 'fleeing'
  at: Point
  /** From the edge of the woods to the fold, and how far they have come. */
  road: Point[]
  gone: number
  site: number
  until: number
}

/** Mischief without a letter. See crates/engine/src/realm/plots.rs. */
export interface Plot {
  id: number
  kind: 'thieves' | 'casks' | 'torches' | 'hostage'
  step: 'creeping' | 'busy' | 'fleeing' | 'asking'
  begun: number
  until: number
  /** The door they are after, the wagon at the gate or the prison. */
  at: Point
  site: number | null
  place: number | null
  men: number[]
  band: number
  /** Somebody has raised the alarm. Say nothing before that. */
  seen: boolean
  toil: number
  sack: Goods
  /** Coins for the prisoner. Below zero they would rather pay you. */
  ransom: number
  clue: number
}
export interface Convoy {
  lord: number
  at: Point
  road: Point[]
  guards: number[]
  pace: number
  load: Goods
}
export interface Plots {
  count: number
  foiled: number
  current: Plot | null
  /** Burning roofs. At a heat of 100 they come down. */
  blazes: { site: number; at: Point; heat: number }[]
  convoy: Convoy | null
}

export interface Place {
  kind: LandmarkKind
  name: string
  at: Point
  door: Point
  house: number
  tale: string
  price: Goods
  yield: Goods
}
interface House {
  trust: number
  ally: boolean
  gift: Gift | null
  missions: number
  letter: number
}
interface Family {
  name: string
  spouse: string
  kin: string
  tale: string
  home: number
  tribute: Goods
}
export interface Croft {
  at: Point
  place: number
  angle: number
  crop: 'oats' | 'spelt' | 'flax' | 'apple' | 'cabbage'
}
export const plants = { oats: 'Hafer', spelt: 'Dinkel', flax: 'Flachs', apple: 'Apfelbäume', cabbage: 'Kohl' }
export function withinCroft(f: Croft, [x, z]: Point) {
  const c = Math.cos(f.angle),
    s = Math.sin(f.angle),
    a = x - f.at[0],
    b = z - f.at[1]
  return Math.abs(a * c + b * s) < 3.08 && Math.abs(b * c - a * s) < 2
}
export function furrow(f: Croft, u: number, v: number): Point {
  const c = Math.cos(f.angle),
    s = Math.sin(f.angle)
  return [f.at[0] + c * u - s * v, f.at[1] + s * u + c * v]
}
export type Need = { kind: 'protection' | 'keep' | 'service' | 'pilgrimage' } | { kind: 'building'; building: Kind }
interface Tale {
  place: number
  title: string
  letter: string
  needs: Need[]
  choices: { name: string; effect: string; price: Goods }[]
}
interface Charge {
  kind: number
  until: number
  houses: number
  defended: number
  posts: number
  holy: number
  alms: boolean
  judgments: number
  tourney: boolean
  done: boolean
}
export interface March {
  guilds: {
    price: Goods
    prestige: number
    step: number
    work: number
    limit: number
    names: string[]
    recipes: Goods[]
    dues: number
    term: number
  }
  /** Pickings per load from spring to winter. */
  seasons: { hops: number[]; vineyard: number[] }
  /** `cups`: guests per cask and meal. `coats`: people per bale of cloth. */
  borough: { cups: number; coats: number; meal: number; rounds: number; prices: number[][][] }
  diet: { tales: Tale[]; duties: { name: string; tale: string; prize: Goods }[]; winter: number }
  /** What kind of country this is, by name and in a sentence. */
  character: string
  outlook: string
  places: Place[]
  crofts: Croft[]
  reach: number[]
  upgrade: Goods[]
  prestige: number[]
  year: number
  harvest: number[]
  /** Sacks per load by season, for a lean, an ordinary and a fat year. */
  crops: number[][]
  tithe: number
  /** Ticks for the ring wall and for the stone castle. */
  work: number[]
  works: {
    masters: {
      key: 'ulrich' | 'gerlind' | 'anselm'
      name: string
      effect: string
      word: string
      fee: number
      wage: number
    }[]
    /** People who pay one coin together on each pay day. */
    tax: number
    /** Companies that ask for no wages. */
    household: number
    tuition: Goods
    lesson: number
  }
  sky: { kinds: AirKind[]; effects: string[]; spire: number }
  wild: { trot: number; flight: number }
  plots: { clues: string[]; patience: number; nerves: number; bounty: number }
  feuds: {
    lords: { key: LordKey; name: string; pride: number }[]
    notice: number[]
    muster: number
    toast: [number, number][]
    /** What is left of a drinker's strength, in percent, by severity. */
    sober: number
  }
  linden: LindenBook
  /** Room in the keep and per barn, the most barns, coins by castle rank, meals until hunger and flight. */
  store: { cellar: number; loft: number; barns: number; vault: number[]; hunger: [number, number] }
  /** People fed by one portion, by severity. */
  rations: number[]
  guide: Kind[]
  welcome: Goods[]
  parish: { price: Goods; works: Goods[]; duration: number }
  /** All titles, the lowest first. */
  titles: string[]
  /** Finished commissions after which each building is introduced. */
  unlocks: { kind: Kind; chapter: number; text: string }[]
  nobles: {
    houses: Family[]
    oath: Goods
    wedding: Goods
    letter: Goods
    tourney: Goods
    gifts: Goods[]
    duration: number
    cases: { title: string; tale: string; options: { name: string; price: Goods; income: Goods; glory: number }[] }[]
  }
}
export type Errand =
  | 'beams'
  | 'bread'
  | 'salt'
  | 'grain'
  | 'stone'
  | 'bells'
  | 'smith'
  | 'charity'
  | 'wool'
  | 'watch'
  | 'escort'
  | 'blades'
export interface Petition {
  id: number
  place: number
  task: Errand
  seal?: number
  price: Goods
  reward: Goods
  fame: number
}
export interface Wagon {
  quest: Petition
  brisk: boolean
  at: Point
  road: Point[]
  guard: number | null
  left: number
  duration: number
  wait: 'guard' | 'danger' | 'road' | null
}
export interface Visit {
  known: boolean
  visited: boolean
  claimed: boolean
  burnt: number
  done: number
}
export interface Pilgrims {
  place: number
  at: Point
  road: Point[]
  left: number
  duration: number
  wait: 'danger' | 'road' | null
}
export interface Steward extends Record<Duty, boolean> {
  /** Companies on the road in his name. They return to their post. */
  sorties: { squad: number; post: Point; cause: 'raid' | 'road' | 'escort' | 'return' }[]
  /** The errand he accepted himself. */
  errand: number | null
}
/** What the people think of their lord, from 0 to 100. */
export interface Favour {
  value: number
  trend: -1 | 0 | 1
  mood: 'sore' | 'calm' | 'fond'
  /** At most three, the strongest first. */
  reasons: { key: Regard; delta: number; text: string }[]
}
export type Regard =
  | 'bread'
  | 'warmth'
  | 'homes'
  | 'villages'
  | 'safety'
  | 'feast'
  | 'justice'
  | 'alms'
  | 'work'
  | 'tribute'
  | 'wages'
  | 'minster'
  | 'tavern'
  | 'coats'
  | 'stench'
/** The present title and everything the next one asks for. */
export interface Standing {
  rank: number
  /** Tick of the latest ceremony. */
  since: number
  name: string
  next: string | null
  goals: { key: 'fame' | 'ring' | 'castles' | 'allies' | 'favour'; text: string; have: number; need: number }[]
}
export interface Realm {
  steward: Steward
  favour: Favour
  standing: Standing
  works: {
    master: number | null
    unpaid: boolean
    stocked: boolean
    /** The first ware missing for the next stage. */
    lacks: number | null
  }
  feuds: {
    foes: { met: number; beaten: number; paid: number; sworn: boolean; smug: boolean }[]
    current: Feud | null
    next: number
    count: number
    letter: { id: number; lord: number; tone: Tone; tick: number; spoils: Goods; toll: Toll } | null
  }
  plots: Plots
  sky: Sky
  wild?: { pack: Pack | null; driven: number; lost: number }
  /** Buildings introduced so far. A hint for the menu, never a lock. */
  known: Kind[]
  linden: Linden
  guilds: { wares: number[]; until: number[]; taxes: number }
  /** `round`: 0 nothing, 1 beer, 2 wine in the tavern. `coats`: dressed for the winter. */
  borough: {
    round: 0 | 1 | 2
    coats: boolean
    serving: number
    next: number
    cold: boolean
    short: boolean
    trades: number[]
  }
  /** `crop`: -1 a lean year, 1 a fat one. The peasants know it in the second month of spring. */
  diet: { seals: (number | null)[]; honours: number[]; charge: Charge | null; rounds: number; crop: number }
  parish: {
    work: number | null
    until: number
    alms: number
    walks: number
    badges: number[]
    people: Pilgrims | null
  }
  renown: number
  chapter: number
  quests: number
  rescued: number
  visits: Visit[]
  houses: House[]
  annals: { tick: number; text: string; place: number | null }[]
  petitions: Petition[]
  wagons: Wagon[]
  attack: {
    camp: number | null
    bands: number
    place: number | null
    goal: Point
    arrives: number
    until: number
    attackers: number[]
    plunder: number
    limit: number
  } | null
  feast: { house: number | null; until: number; prize: Goods } | null
  next_feast: number
  decree: number | null
  chartered: number
  tracks: number[]
  changes: number
  offers_after: number
}
export const seats = (s: State) =>
  s.towns[0].buildings.flatMap((b, i) => (b && b.kind === 'castle' && built(b) ? [{ b, i }] : []))
export const domains = (s: State, m: March, p: Point, r = 0) =>
  seats(s).some(({ b }) => dist(b.at, p) + r <= m.reach[b.rank])
export const explored = (realm: Realm, g: Ground, x: number, z: number) => {
  const n = Math.round((x - g.x0) * 0.25) + Math.round((z - g.z0) * 0.25) * Math.ceil(g.w / 4)
  return (realm.tracks[n >>> 5] & (1 << (n % 32))) !== 0
}
export const seasons = ['Frühling', 'Sommer', 'Herbst', 'Winter']
export const seasonIndex = (s: State, m: March) => Math.floor(s.tick / (m.year / 4))
export const season = (s: State, m: March) =>
  seasons[seasonIndex(s, m) % 4] + ' ' + (1404 + Math.floor(s.tick / m.year))
export const rankName = ['Wohnturm', 'Palas', 'Steinburg']

export const masonry = (s: State, ticks: number) => (s.realm?.diet.seals[3] === 1 ? Math.ceil(ticks / 2) : ticks)
export function buildingTime(s: State, b: Building, building = 0) {
  if (b.phase === 'arriving') return b.left + masonry(s, building)
  return b.phase === 'building' ? masonry(s, b.left) : b.left
}
export function forging(s: State, forge: boolean, ticks: number) {
  return forge && s.realm?.diet.seals[3] === 0 ? Math.ceil(ticks / 2) : ticks
}
export function crop(s: State, m: March) {
  const at = seasonIndex(s, m) % 4
  return at === 3 && s.realm?.diet.seals[0] === 0 ? m.diet.winter : m.crops[(s.realm?.diet.crop ?? 0) + 1][at]
}
export function harvest(s: State, m: March) {
  const count = crop(s, m)
  return (
    season(s, m) +
    ' · Die Kornhöfe liefern ' +
    (count === 1 ? 'einen Sack' : count + ' Säcke') +
    ' je Fuhre. Im Winter leben die Leute von den Vorräten der Ernte.'
  )
}
