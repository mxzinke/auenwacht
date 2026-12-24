import { suggested } from '../world/device'
export { suggested }
import { levels, type Mix } from '../audio'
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
  | 'guilds'
  | 'site'
  | 'wall'
  | 'squads'
  | 'goal'
  | 'place'
  | 'journal'
  | 'pact'
export type Dialog =
  | 'menu'
  | 'post'
  | 'about'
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
  | 'gate'
  | 'finish'
  | 'restore'
  | 'parting'
  | 'story'
  | 'name'
  | 'surrender'
  | 'erase'
  | 'farewell'
  | 'raze'
  | 'exit'
  | 'masters'
  | 'feud'
  | 'plot'
  | 'linden'
  | 'charter'
export type Tool = 'road' | 'ring' | Kind | Fort
export type Selection = Hit | { type: 'troops'; ids: number[] }
export type Picked = { at: Point; reason: string }
export interface Settings {
  quality: Quality
  /** The player has not chosen. The painter follows the machine. */
  auto: boolean
  detail: Detail
  mix: Mix
  sound: boolean
  music: boolean
  /** Headphones: the nearest sources go through a model of the head. */
  phones: boolean
  tips: boolean
  startLand: Land
  truce: number
  banners: boolean
  /** Troops sway and turn less. The renderer decides what that means. */
  calm: boolean
  /** Fights show blood: wounds, stains and pools. */
  blood: boolean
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
  const quality = suggested()
  const fallback: Settings = {
    quality,
    auto: true,
    detail: appearance(quality),
    mix: { ...levels },
    sound: true,
    music: true,
    phones: false,
    tips: true,
    startLand: 'aue',
    truce: 60,
    banners: true,
    calm: false,
    blood: true,
  }
  try {
    const stored = JSON.parse(read(PREFS) || '{}')
    const s = Object.fromEntries(
      Object.entries(fallback).map(([key, value]) => [key, stored[key] ?? value])
    ) as unknown as Settings
    // Earlier editions had no such choice. Respect a deliberate one.
    if (stored.auto === undefined) {
      s.auto = !stored.quality || stored.quality === 'normal'
    }
    if (s.auto) s.quality = quality
    // Until the valley got its voices, silence was the default and not a choice.
    if (stored.mix?.voices === undefined) s.sound = s.music = true
    const volume = s.mix
    s.mix = { ...levels }
    for (const key of Object.keys(levels) as (keyof Mix)[]) {
      if (Number.isFinite(volume?.[key])) s.mix[key] = Math.max(0, Math.min(100, Math.round(volume[key])))
    }
    s.detail = appearance(s.quality)
    return s
  } catch {
    return fallback
  }
}
export function persist(s: Settings) {
  write(PREFS, JSON.stringify(s))
}
