import { read, write } from './ui/settings'

/** A small view of every realm for the shelf of chronicles, by volume. */
const KEY = 'auenwacht.views.1'
const SIZE = [208, 130] as const
type Views = Record<string, string>

const views = (): Views => {
  try {
    return JSON.parse(read(KEY) || '{}') ?? {}
  } catch {
    return {}
  }
}
export function portrait(volume?: string) {
  const view = volume && views()[volume]
  return typeof view === 'string' && /^data:image\/jpeg;base64,[A-Za-z0-9+/=]+$/.test(view) ? view : undefined
}

/** Call right after the valley was painted: a WebGPU canvas is empty again as
 * soon as this task ends. The scaling stays on the graphics card. */
export async function portray(canvas: HTMLCanvasElement, volume: string, kept: Set<string>) {
  const [w, h] = SIZE
  const cut = Math.min(canvas.width / w, canvas.height / h) * 0.8
  const [cw, ch] = [Math.floor(w * cut), Math.floor(h * cut)]
  const shot = await createImageBitmap(canvas, (canvas.width - cw) >> 1, (canvas.height - ch) >> 1, cw, ch, {
    resizeWidth: w,
    resizeHeight: h,
    resizeQuality: 'high',
  })
  const sheet = document.createElement('canvas')
  sheet.width = w
  sheet.height = h
  sheet.getContext('2d')!.drawImage(shot, 0, 0)
  shot.close()
  const all = Object.entries(views()).filter(([id]) => id !== volume && kept.has(id))
  write(KEY, JSON.stringify(Object.fromEntries([...all, [volume, sheet.toDataURL('image/jpeg', 0.78)]])))
}
