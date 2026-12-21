import type { Hour } from '../world/sunlight'
import type { Hit } from '../world/world'
import { appearance, type Detail, type Quality } from '../world/quality'
import type { Kind, Fort, Land, Point } from '../state'

export type Panel =
  | 'build'
  | 'paths'
  | 'trade'
  | 'army'
  | 'castle'
  | 'ledger'
  | 'site'
  | 'wall'
  | 'squads'
  | 'goal'
  | 'place'
  | 'journal'
  | 'pact'
export type Dialog =
  | 'menu'
  | 'map'
  | 'view'
  | 'install'
  | 'herald'
  | 'new'
  | 'help'
  | 'lan'
  | 'invite'
  | 'answer'
  | 'exchange'
  | 'match'
  | 'join'
  | 'finish'
  | 'restore'
  | 'name'
  | 'surrender'
  | 'abandon'
  | 'erase'
  | 'exit'
export type Tool = 'road' | Kind | Fort
export type Selection = Hit | { type: 'troops'; ids: number[] }
export type Picked = { at: Point; reason: string }
export interface Settings {
  quality: Quality
  detail: Detail
  sound: boolean
  music: boolean
  light: Hour
  tips: boolean
  startLand: Land
  truce: number
  banners: boolean
  speed: number
}
export const SAVE = 'auenwacht.game.1'
export const AUTO = 'auenwacht.auto.1'
const PREFS = 'auenwacht.settings.1'
export function read(key: string): string | null {
  try {
    return localStorage.getItem(key)
  } catch {
    return null
  }
}
export function write(key: string, data: string) {
  try {
    localStorage.setItem(key, data)
    return true
  } catch {
    return false
  }
}
export function preferences(): Settings {
  const fallback: Settings = {
    quality: 'normal',
    detail: appearance(),
    sound: false,
    music: false,
    light: 'cycle',
    tips: true,
    startLand: 'aue',
    truce: 60,
    banners: true,
    speed: 1,
  }
  try {
    const s: Settings = { ...fallback, ...JSON.parse(read(PREFS) || '{}') }
    s.detail = appearance(s.quality, s.detail === fallback.detail ? undefined : s.detail)
    return s
  } catch {
    return fallback
  }
}
export function persist(s: Settings) {
  write(PREFS, JSON.stringify(s))
}
