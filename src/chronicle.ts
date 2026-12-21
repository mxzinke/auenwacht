import { invoke } from '@tauri-apps/api/core'
import { desktop } from './engine'
import { AUTO, SAVE, read, write } from './ui/settings'
import { stronghold } from './ui/names'
import { time, type State } from './state'
import type { View } from './world/world'

const SHELF = 'auenwacht.shelf.1'
type Volume = State & { volume?: string; groups?: number[][]; view?: View; written?: number }

export const newVolume = () =>
  Array.from(crypto.getRandomValues(new Uint32Array(3)))
    .map(n => n.toString(36))
    .join('-')

export function annotations(raw: string) {
  const v: Volume = JSON.parse(raw)
  const id = typeof v.volume === 'string' && /^[a-z0-9-]{1,48}$/.test(v.volume) ? v.volume : undefined
  const p = v.view
  const view =
    p && [p.x, p.z, p.yaw, p.tilt, p.distance].every(n => Number.isFinite(n) && Math.abs(n) < 1000)
      ? { x: p.x, z: p.z, yaw: p.yaw, tilt: p.tilt, distance: p.distance }
      : undefined
  return { id, view, groups: v.groups }
}

function archives(): string[] {
  try {
    const a = JSON.parse(read(SHELF) || '[]')
    return Array.isArray(a) ? a.filter(s => typeof s === 'string').slice(0, 3) : []
  } catch {
    return []
  }
}

// Slots 0 and 1 retain the original seal and autosave keys. Store the
// three most recently played other realms as one atomic replacement.
export function books() {
  return [read(SAVE), read(AUTO), ...archives()]
}
export function shelve(previous: string, active?: string) {
  const last = annotations(previous).id
  const rest = archives().filter(t => {
    try {
      const id = annotations(t).id
      return t !== previous && (!id || (id !== last && id !== active))
    } catch {
      return false
    }
  })
  const history = [previous, ...rest].slice(0, 3)
  while (history.length) {
    if (write(SHELF, JSON.stringify(history))) return true
    history.pop()
  }
  return false
}

export function summary(
  data: string | null,
  modes: Record<State['mode'], string>,
  lands: Record<State['land'], string>
) {
  try {
    if (!data) return
    const s: Volume = JSON.parse(data)
    if (
      !Object.hasOwn(modes, s.mode) ||
      !Object.hasOwn(lands, s.land) ||
      s.mode === 'duel' ||
      !Number.isFinite(s.tick)
    )
      return
    const r = s.realm
    const castles = s.towns[0].buildings.filter(b => b?.kind === 'castle').length
    const state = r
      ? lands[s.land] +
        ' · ' +
        castles +
        ' ' +
        (castles === 1 ? 'Burg' : 'Burgen') +
        ' · ' +
        r.quests +
        (r.quests === 1 ? ' Bitte' : ' Bitten')
      : modes[s.mode] + ' · ' + lands[s.land]
    const date = typeof s.written === 'number' && Number.isFinite(s.written) ? new Date(s.written) : undefined
    const stamp =
      date && !Number.isNaN(date.valueOf())
        ? date.toLocaleString('de-DE', { dateStyle: 'short', timeStyle: 'short' })
        : ''
    return { name: stronghold(s), detail: state + ' · ' + time(s.tick), stamp }
  } catch {
    return
  }
}

export async function carry(book: string) {
  if (desktop) {
    await invoke('save_chronicle', { book })
    return 'Die Abschrift liegt im Ordner „Downloads“.'
  }
  const link = document.createElement('a')
  link.download = 'Auenwacht-' + stronghold(JSON.parse(book)).replace(/[^\p{L}-]+/gu, '-') + '.auen'
  const url = URL.createObjectURL(new Blob([book], { type: 'application/octet-stream' }))
  link.href = url
  document.body.appendChild(link)
  link.click()
  link.remove()
  setTimeout(() => URL.revokeObjectURL(url), 60000)
  return 'Bringt die Abschrift zum anderen Gerät und wählt dort „Chronik“ und „Abschrift lesen“.'
}
