import { built, dist, type Point, type State, type Kind, type Goods, type Ground } from './state'
import type { LandmarkKind } from './world/landmarks'
export type Gift = 'fields' | 'forge' | 'trade'
export type Deed =
  | { act: 'claim'; place: number }
  | { act: 'raise'; site: number }
  | { act: 'alliance' | 'reconcile'; house: number }
  | { act: 'marry'; house: number; gift: Gift }
  | { act: 'tourney' }
  | { act: 'accept' | 'recall' | 'decline'; id: number }
  | { act: 'escort'; id: number; squad: number }
  | { act: 'charter' | 'found'; option: number }
  | { act: 'pilgrimage'; place: number }
  | { act: 'return' }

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
export interface March {
  places: Place[]
  crofts: Croft[]
  reach: number[]
  upgrade: Goods[]
  prestige: number[]
  year: number
  harvest: number[]
  tithe: number
  work: number
  guide: Kind[]
  welcome: Goods[]
  parish: { price: Goods; works: Goods[]; duration: number }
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
  price: Goods
  reward: Goods
  fame: number
}
export interface Wagon {
  quest: Petition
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
export interface Realm {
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
  seasons[seasonIndex(s, m) % 4] + ' ' + (1204 + Math.floor(s.tick / m.year))
export const rankName = ['Wohnturm', 'Ringburg', 'Steinburg']

export function crop(s: State, m: March) {
  return m.harvest[seasonIndex(s, m) % 4]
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
