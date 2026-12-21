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

// Include a modest amount of supersampling on non-Retina screens. Protect
// large or very wide displays from allocating overly large render targets.
export function resolution(w: number, h: number, level: Level, software: boolean, maxSize: number, tablet: boolean) {
  const native = window.devicePixelRatio || 1
  const cap = software ? [1.6, 2.4, 2.85, 3.8] : tablet ? [2.1, 3.4, 4.6, 5.8] : [3.1, 5.2, 8.5, 12.4]
  const lower = [0.78, 1, 1.28, 1.77][level],
    upper = [0.88, 1.42, 2, 2.62][level]
  const target = Math.min(upper, Math.max(lower, native * [0.75, 1, 1.09, 1.26][level]))
  return Math.min(target, Math.sqrt((cap[level] * 1e6) / (w * h)), maxSize / Math.max(w, h))
}
