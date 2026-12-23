import type { App } from './app'
import { speak } from './audio'
import { counsel, type Line } from './folk/lines'
import { built, type State } from './state'
import { greatSite } from './ui/works'
import { today } from './ui/calendar'
import { nextNeed } from './ui/fief'
import { plotNews, plotStand, type PlotStand } from './ui/plots'
import { asking, openedCount } from './ui/linden'
import { brim, mealsLeft } from './ui/granary'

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
  'toast',
  'raid',
  'raid_lost',
  'raid_won',
  'plot_fire',
  'plot_hostage',
  'plot_torches',
  'plot_thieves',
  'plot_casks',
  'convoy',
  'convoy_won',
  'plot_foiled',
  'plot_foiled_torches',
  'plot_foiled_casks',
  'plot_escaped',
  'wolves',
  'wolves_fed',
  'wolves_driven',
  'starving',
  'fed_again',
  'meals_low',
  'hungry',
  'cold',
  'wages',
  'builder_lacks',
  'stench',
  'tavern_dry',
  'lean_year',
  'fat_year',
  'letter_ready',
  'master',
  'leaf',
  'store_full',
  'vault_full',
  'wedding',
  'feast',
  'title',
  'minster',
  'proud',
]
/** Minutes before the same thing may be said again. Full barns and an empty
 * pot come and go with every meal, and he is no chatterbox. */
const rare: Record<string, number> = { meals_low: 10, starving: 6, store_full: 30, vault_full: 30, leaf: 4 }
const gossip = ['first_snow', 'winter_coming', 'harvest', 'letter', 'poor', 'rich', 'night']
const minute = 60000

/** The steward's remarks. He notices what has just begun and says it once,
 * aloud and in the line above the valley. The rules know nothing of him. */
export class Vogt {
  /** The words on his lips, and the counsel for the present chapter. */
  remark?: Line
  /** What the remark is about, so that its button can lead there. */
  about = ''
  step?: Line
  // The next game may stay paused before its first observation. Never
  // keep an entire disposed scene alive during that time.
  private scene?: number
  private seen = new Set<string>()
  private due = new Map<string, number>()
  private said = new Map<string, number>()
  private quiet = 0
  private ends = 0
  speakingUntil = 0
  private chapter = -1
  private stands: {
    castles: number
    standing: string
    rescued: number
    raid: boolean
    letter: string
    minsters: number
    plots?: PlotStand
    hunger?: number
    leaves?: number
    asking?: number
    masters?: number
    crop?: number
    wild?: { pack: boolean; driven: number; lost: number }
  } = { castles: 0, standing: '', rescued: 0, raid: false, letter: '', minsters: 0 }

  private async say(id: string) {
    // The recording may start late, be queued or stay silent.
    const seconds = await speak(id)
    if (seconds) this.speakingUntil = performance.now() + seconds * 1000
  }

  watch(a: App) {
    const s = a.state,
      r = s.realm,
      now = performance.now()
    if (!r || a.net) return
    this.hush(now)
    const fresh = this.scene !== a.world.scene.id
    const active = this.conditions(a, s)
    if (fresh) {
      this.scene = a.world.scene.id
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
      void this.say('steward_01').then(() => this.say('steward_03'))
      return
    }
    if (fresh && s.tick > 600 && !r.attack && a.desk.told >= r.chapter) return this.tell(counsel('back'), now)
    this.teach(a, now)
    for (const when of [...news, ...gossip]) {
      const since = this.due.get(when)
      if (since === undefined) continue
      const pressing = news.includes(when)
      if (now - since > (pressing ? minute / 2 : 8000)) this.due.delete(when)
      else if (/^(raid|feud|plot|convoy)/.test(when) || (now > this.quiet && (pressing || !a.tool))) {
        this.due.delete(when)
        if (now - (this.said.get(when) ?? -1e9) < (rare[when] ?? (pressing ? 2 : 20)) * minute) continue
        this.said.set(when, now)
        this.tell(counsel(when), now, !pressing)
        this.about = when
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
    if (this.step) void this.say(this.step.id)
    this.quiet = now + 20000
  }
  private tell(line: Line | undefined, now: number, chat = false) {
    if (!line) return
    this.remark = line
    this.about = ''
    this.ends = now + 3500 + line.text.split(' ').length * 380
    this.quiet = this.ends + (chat ? 3 * minute : 6000)
    void this.say(line.id)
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
      plots: plotStand(r),
      hunger: s.towns[0].hunger,
      leaves: r.linden ? openedCount(a) : 0,
      asking: r.linden ? (a.catalog.march?.linden?.guilds.filter((_, g) => asking(a, g)).length ?? 0) : 0,
      masters: s.towns[0].buildings.filter(b => b?.master).length,
      crop: r.diet.crop,
      wild: { pack: !!r.wild?.pack, driven: r.wild?.driven ?? 0, lost: r.wild?.lost ?? 0 },
    }
    this.stands = stands
    // He calls for the watch only where he does not send it himself.
    if (stands.raid && !r.steward.guard) on.add('raid')
    if (old.raid && !stands.raid) on.add(stands.rescued > old.rescued ? 'raid_won' : 'raid_lost')
    if (r.borough.short) on.add('hungry')
    if (r.borough.cold) on.add('cold')
    if (r.feast) on.add(r.feast.house === null ? 'feast' : 'wedding')
    if (stands.standing !== old.standing) on.add('title')
    if (stands.castles > old.castles) on.add('proud')
    if (stands.minsters > old.minsters) on.add('minster')
    for (const cue of plotNews(a, stands.plots, old.plots)) on.add(cue)
    // Wolves: when they come out of the woods, and how it ended.
    if (old.wild) {
      if (stands.wild.lost > old.wild.lost) on.add('wolves_fed')
      else if (stands.wild.driven > old.wild.driven) on.add('wolves_driven')
      else if (stands.wild.pack && !old.wild.pack) on.add('wolves')
    }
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
    // The present for the enemy camp, once it is on its way.
    if (feud?.tipsy) on.add('toast')
    if (r.favour.reasons.some(x => x.key === 'stench')) on.add('stench')
    const tavern = s.towns[0].buildings.some(b => b?.kind === 'tavern' && built(b) && b.on && b.travel)
    if (tavern && r.borough.round === 0 && s.towns[0].stock[20] < 2 && s.towns[0].stock[22] < 2) on.add('tavern_dry')
    // The pantry, the barns and the chest.
    const hunger = a.catalog.march?.store.hunger ?? [3, 6]
    if (stands.hunger >= hunger[0]) on.add('starving')
    else if (mealsLeft(a) < 2 && s.tick > 600) on.add('meals_low')
    if ((old.hunger ?? 0) >= hunger[0] && stands.hunger === 0) on.add('fed_again')
    if ([0, 1, 2, 4].some(i => brim(a, i))) on.add('store_full')
    if (brim(a, 6)) on.add('vault_full')
    // The linden, the letters and the signs: only what has just happened.
    if (old.leaves !== undefined && stands.leaves > old.leaves) on.add('leaf')
    if (old.asking !== undefined && stands.asking > old.asking) on.add('letter_ready')
    if (old.masters !== undefined && stands.masters > old.masters) on.add('master')
    if (old.crop !== undefined && stands.crop !== old.crop && stands.crop)
      on.add(stands.crop < 0 ? 'lean_year' : 'fat_year')
    if (r.works?.lacks != null && greatSite(a) >= 0) on.add('builder_lacks')
    if (stands.letter && stands.letter !== old.letter) on.add('letter')
    if (a.world.climate.depth > 0.1) on.add('first_snow')
    if (day.season === 2) on.add(day.month === 10 ? 'winter_coming' : 'harvest')
    if (a.night > 0.6) on.add('night')
    if (stock > 720) on.add('rich')
    if (s.towns[0].stock[6] < 3 && s.tick > 3000) on.add('poor')
    return on
  }
}
