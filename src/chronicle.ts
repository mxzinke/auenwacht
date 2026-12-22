import { trialName } from './ui/trial'
import { invoke } from '@tauri-apps/api/core'
import { desktop } from './engine'
import { AUTO, SAVE, read, write } from './ui/settings'
import { stronghold } from './ui/names'
import { time, type State } from './state'
import type { View } from './world/world'

const SHELF = 'auenwacht.shelf.1'
type Volume = State & { volume?: string; groups?: number[][]; view?: View; written?: number; desk?: unknown }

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
  return { id, view, groups: v.groups, desk: v.desk }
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
        (r.quests === 1 ? ' Bitte' : ' Bitten') +
        ' · ' +
        trialName(s.trial)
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

const bookName = (book: string) => 'Auenwacht-' + stronghold(JSON.parse(book)).replace(/[^\p{L}-]+/gu, '-') + '.auen'

export async function carry(book: string) {
  if (desktop) {
    await invoke('save_chronicle', { book })
    return 'Die Abschrift liegt im Ordner „Downloads“.'
  }
  const link = document.createElement('a')
  link.download = bookName(book)
  const url = URL.createObjectURL(new Blob([book], { type: 'application/octet-stream' }))
  link.href = url
  document.body.appendChild(link)
  link.click()
  link.remove()
  setTimeout(() => URL.revokeObjectURL(url), 60000)
  return 'Bewahrt ' + link.download + ' gut auf. „Chroniken“ und „Abschrift lesen“ bringen Euch zurück.'
}

// A separate opt-in destination for this session. Keep the handle only
// in memory. Never carry it over into another game, restore or duel.
type Picker = (options: {
  id: string
  suggestedName: string
  types: { description: string; accept: Record<string, string[]> }[]
}) => Promise<FileSystemFileHandle>

const picker = (window as Window & { showSaveFilePicker?: Picker }).showSaveFilePicker
export const canBind = !desktop && typeof picker === 'function' && window.self === window.top

export class Ledger {
  private last = ''
  private tail = Promise.resolve()
  private open = true

  private constructor(private file: FileSystemFileHandle) {}
  get name() {
    return this.file.name
  }
  stop() {
    this.open = false
  }

  static async choose(raw: string) {
    if (!picker) throw Error()
    const file = await picker.call(window, {
      id: 'auenwacht',
      suggestedName: bookName(raw),
      types: [{ description: 'Chronik von Auenwacht', accept: { 'application/octet-stream': ['.auen'] } }],
    })
    if (!file.name.toLowerCase().endsWith('.auen')) throw Error()
    const folio = new Ledger(file)
    const previous = await file.getFile()
    // Opening the same chronicle again is useful. A newer or unrelated
    // file must never be replaced, even if the system dialog allowed it.
    if (previous.size) {
      if (previous.size > 2_000_000) throw Error()
      folio.last = await previous.text()
      const a = annotations(folio.last),
        b = annotations(raw)
      const tick = JSON.parse(folio.last).tick
      if (!a.id || a.id !== b.id || !Number.isInteger(tick) || tick > JSON.parse(raw).tick) throw Error()
    }
    await folio.save(raw)
    return folio
  }

  save(raw: string) {
    const next = this.tail.then(async () => {
      if (!this.open) return
      const old = await this.file.getFile()
      if (old.size > 2_000_000 || (await old.text()) !== this.last) throw Error()
      // The filesystem publishes the complete replacement on close.
      const writer = await this.file.createWritable()
      try {
        await writer.write(raw)
        await writer.close()
        this.last = raw
      } catch (e) {
        await writer.abort().catch(() => undefined)
        throw e
      }
    })
    this.tail = next.catch(() => this.stop())
    return next
  }
}
