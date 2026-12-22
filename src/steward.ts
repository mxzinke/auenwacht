import type { App } from './app'
import { speak } from './audio'
import { counsel, type Line } from './folk/lines'
import { built, type State } from './state'
import { greatSite } from './ui/works'
import { today } from './ui/calendar'
import { nextNeed } from './ui/fief'

const steps = [
  'woodcutter',
  'quarry',
  'house',
  'farm',
  'mill',
  'bakery',
  'market',
  'mason',
  'mine',
  'kiln',
  'smelter',
  'smithy',
  'drill',
  'church',
]
/** What cannot wait, the most pressing first. The rest is small talk. */
const news = [
  'feud_march',
  'feud_camp',
  'feud_declare',
  'feud_lost',
  'feud_won',
  'feud_oath',
  'raid',
  'raid_lost',
  'raid_won',
  'hungry',
  'cold',
  'wages',
  'builder_lacks',
  'wedding',
  'feast',
  'title',
  'minster',
  'proud',
]
const gossip = ['first_snow', 'winter_coming', 'harvest', 'letter', 'poor', 'rich', 'night']
const minute = 60000

/** The steward's remarks. He notices what has just begun and says it once,
 * aloud and in the line above the valley. The rules know nothing of him. */
export class Vogt {
  /** The words on his lips, and the counsel for the present chapter. */
  remark?: Line
  step?: Line
  private world?: unknown
  private seen = new Set<string>()
  private due = new Map<string, number>()
  private said = new Map<string, number>()
  private quiet = 0
  private ends = 0
  private chapter = -1
  private stands = { castles: 0, standing: '', rescued: 0, raid: false, letter: '', minsters: 0 }

  watch(a: App) {
    const s = a.state,
      r = s.realm,
      now = performance.now()
    if (!r || a.net) return
    this.hush(now)
    const fresh = this.world !== a.world
    const active = this.conditions(a, s)
    if (fresh) {
      this.world = a.world
      this.due.clear()
      this.said.clear()
      this.remark = this.step = undefined
      this.chapter = a.desk.told < r.chapter ? -1 : r.chapter
      this.quiet = now + minute / 2
    } else for (const when of active) if (!this.seen.has(when)) this.due.set(when, now)
    this.seen = active
    if (!a.settings.tips || s.winner !== null) return this.due.clear()
    if (fresh && r.chapter === 0 && a.desk.told < 0) {
      this.chapter = 0
      this.step = counsel('step_woodcutter')
      void speak('steward_01').then(() => speak('steward_03'))
      return
    }
    if (fresh && s.tick > 600 && !r.attack && a.desk.told >= r.chapter) return this.tell(counsel('back'), now)
    this.teach(a, now)
    for (const when of [...news, ...gossip]) {
      const since = this.due.get(when)
      if (since === undefined) continue
      const pressing = news.includes(when)
      if (now - since > (pressing ? minute / 2 : 8000)) this.due.delete(when)
      else if (/^(raid|feud)/.test(when) || (now > this.quiet && (pressing || !a.tool))) {
        this.due.delete(when)
        if (now - (this.said.get(when) ?? -1e9) < (pressing ? 2 : 20) * minute) continue
        this.said.set(when, now)
        this.tell(counsel(when), now, !pressing)
        return
      }
    }
  }
  /** He stops talking after a while, even when time stands still in the
   * valley. True once, when he has just fallen silent. */
  hush(now: number) {
    if (!this.remark || now <= this.ends) return false
    this.remark = undefined
    return true
  }
  /** A new chapter is announced once its counsel can be read as well. */
  private teach(a: App, now: number) {
    const { chapter, attack } = a.state.realm!
    if (chapter === this.chapter || attack || a.tool) return
    if (chapter >= steps.length || a.desk.told >= chapter) {
      this.chapter = chapter
      return
    }
    const need = nextNeed(a)
    if (!need || need.roof || need.reason || need.index >= 0) return
    this.chapter = chapter
    this.step = counsel('step_' + steps[chapter])
    this.remark = undefined
    if (this.step) void speak(this.step.id)
    this.quiet = now + 20000
  }
  private tell(line: Line | undefined, now: number, chat = false) {
    if (!line) return
    this.remark = line
    this.ends = now + 3500 + line.text.split(' ').length * 380
    this.quiet = this.ends + (chat ? 3 * minute : 6000)
    void speak(line.id)
  }
  private conditions(a: App, s: State) {
    const r = s.realm!,
      old = this.stands,
      on = new Set<string>()
    const day = today(s.tick, a.catalog.march!.year)
    const stock = s.towns[0].stock.reduce((n, v) => n + v, 0)
    const stands = {
      castles: s.towns[0].buildings.reduce((n, b) => n + (b?.kind === 'castle' ? b.rank + 1 : 0), 0),
      standing: r.standing.name,
      rescued: r.rescued,
      raid: !!r.attack,
      letter: a.unread?.id ?? '',
      minsters: s.towns[0].buildings.filter(b => b?.kind === 'minster' && built(b)).length,
    }
    this.stands = stands
    if (stands.raid) on.add('raid')
    if (old.raid && !stands.raid) on.add(stands.rescued > old.rescued ? 'raid_won' : 'raid_lost')
    if (r.borough.short) on.add('hungry')
    if (r.borough.cold) on.add('cold')
    if (r.feast) on.add(r.feast.house === null ? 'feast' : 'wedding')
    if (stands.standing !== old.standing) on.add('title')
    if (stands.castles > old.castles) on.add('proud')
    if (stands.minsters > old.minsters) on.add('minster')
    // Feuds speak for themselves first. The steward comments once the letter is put away.
    const feud = r.feuds?.current,
      letter = r.feuds?.letter
    // Only when the letter could not open itself, say behind another dialog.
    if (
      feud?.stage === 'declared' &&
      !feud.defied &&
      letter &&
      a.desk.feud !== letter.id &&
      a.modal &&
      a.modal !== 'feud'
    )
      on.add('feud_declare')
    if (feud?.stage === 'gathered') on.add('feud_camp')
    if (feud?.stage === 'marching') on.add('feud_march')
    if (letter && !feud && a.modal !== 'feud') {
      const tone = ({ beaten: 'feud_won', triumph: 'feud_lost', oath: 'feud_oath' } as Record<string, string>)[
        letter.tone
      ]
      if (tone) on.add(tone)
    }
    if (s.towns[0].arrears > 0) on.add('wages')
    if (r.works?.lacks != null && greatSite(a) >= 0) on.add('builder_lacks')
    if (stands.letter && stands.letter !== old.letter) on.add('letter')
    if (day.season === 3) on.add('first_snow')
    if (day.season === 2) on.add(day.month === 10 ? 'winter_coming' : 'harvest')
    if (a.night > 0.6) on.add('night')
    if (stock > 720) on.add('rich')
    if (stock < 26 && s.tick > 3000) on.add('poor')
    return on
  }
}
