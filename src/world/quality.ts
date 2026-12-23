/** Independent costs. A large view distance need not imply supersampling
 * or a larger sunlight map. All choices affect rendering only. */
export const grades = ['low', 'normal', 'high', 'royal'] as const
export type Quality = (typeof grades)[number]
export const dials = ['clarity', 'flora', 'craft', 'shade', 'distance', 'water'] as const
export type Dial = (typeof dials)[number]
export type Level = 0 | 1 | 2 | 3
export type Detail = Record<Dial, Level>

export function appearance(q: Quality = 'normal', overrides?: Partial<Detail>): Detail {
  const fallback = grades.includes(q) ? grades.indexOf(q) : 1
  const level = (d: Dial) => ([0, 1, 2, 3].includes(overrides?.[d] ?? -1) ? overrides![d] : fallback)
  return Object.fromEntries(dials.map(key => [key, level(key)])) as Detail
}
export function grade(settings: Detail) {
  return dials.every(key => settings[key] === settings.clarity) ? grades[settings.clarity] : null
}

/** The same people, beasts, trees and houses on every grade: „Schlicht“ saves
 * pixels, light and reflections, never the look. Only machines that paint in
 * software keep the plainest models. */
export function furnished(d: Detail, software: boolean): Detail {
  const least = (level: Level) => (software ? level : (Math.max(1, level) as Level))
  return { ...d, craft: least(d.craft), flora: least(d.flora) }
}

/** Pixels of the screen (`ratio`), always as many as it has, and the part of
 * each side that is really drawn (`scale`). The rest is gathered over time,
 * see temporal.ts. Only very large displays get less than their own size.
 * Software rendering draws every pixel itself, and fewer of them. */
export function resolution(w: number, h: number, level: Level, software: boolean, maxSize: number, tablet: boolean) {
  const native = window.devicePixelRatio || 1
  const fit = (millions: number) => Math.sqrt((millions * 1e6) / (w * h))
  if (software) {
    const lower = [0.78, 1, 1.28, 1.77][level],
      upper = [0.88, 1.42, 2, 2.62][level]
    const wish = Math.min(upper, Math.max(lower, native * [0.75, 1, 1.09, 1.26][level]))
    return { ratio: Math.min(wish, fit([1.6, 2.4, 2.85, 3.8][level]), maxSize / Math.max(w, h)), scale: 1 }
  }
  const ratio = Math.min(Math.max(1, native), fit(tablet ? 5.8 : 9), maxSize / Math.max(w, h))
  const drawn = (tablet ? [0.9, 1.35, 1.8, 2.2] : [1, 1.5, 2.1, 2.7])[level]
  return { ratio, scale: Math.max(0.4, Math.min([0.55, 0.67, 0.75, 0.85][level], fit(drawn) / ratio)) }
}
