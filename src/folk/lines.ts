import type { Voice } from './identity'
import book from './lines.json' with { type: 'json' }

export interface Line {
  id: string
  voice: string
  text: string
  mood: string
  when: string[]
  /** Only these crafts say it. Whoever has lines of his own trade prefers them. */
  trade?: string | string[]
}
const lines: Line[] = book
/** Remember the last few jokes, nobody laughs at them twice in a row. */
const told: string[] = []
const byVoice = new Map<string, Line[]>()
for (const l of lines) {
  const list = byVoice.get(l.voice)
  if (list) list.push(l)
  else byVoice.set(l.voice, [l])
}

export function choose(voice: Voice, trade: string, now: Set<string>, clicks: number): Line {
  const repertoire = byVoice.get(voice)!
  const own = (l: Line) => !!l.trade && (l.trade === trade || (Array.isArray(l.trade) && l.trade.includes(trade)))
  const fits = (l: Line) => !l.trade || own(l)
  if (clicks > 3) {
    const all = repertoire.filter(l => l.when[0] === 'tired' && fits(l))
    const specific = all.filter(own)
    const weary = specific.length ? specific : all
    if (weary.length) return tell(weary[(clicks - 4) % weary.length])
  }
  const danger = now.has('raid')
  let best = repertoire[0],
    score = -1
  for (const l of repertoire) {
    if (!fits(l)) continue
    // Strangers and wedding couples only speak for themselves.
    if (!l.trade && ['bandit', 'foe', 'envoy', 'bride', 'groom'].includes(trade)) continue
    const apt = l.when.some(w => now.has(w))
    if (!apt && l.when[0] !== 'any') continue
    let v = Math.random() + (apt ? 0.62 : 0) + (l.trade ? 0.47 : 0)
    if (apt && danger && (l.when.includes('raid') || l.when.includes('robbers'))) v += 2
    const age = told.lastIndexOf(l.id)
    if (age >= 0) v -= 3 * ((age + 1) / told.length)
    if (v > score || score === -1) {
      score = v
      best = l
    }
  }
  return tell(best)
}
function tell(l: Line) {
  told.push(l.id)
  if (told.length > 40) told.shift()
  return l
}
/** A line for the narrator, for example `step_mill` or `raid_won`. */
export function counsel(when: string) {
  const fitting = byVoice.get('steward')!.filter(l => l.when.includes(when))
  // What was said longest ago comes first, so that no two evenings sound alike.
  const age = (l: Line) => told.lastIndexOf(l.id) + Math.random() * 0.9
  return fitting.length ? tell(fitting.reduce((a, b) => (age(b) < age(a) ? b : a))) : undefined
}
