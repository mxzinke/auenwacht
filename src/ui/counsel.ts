import { steward } from './steward'
import type { App } from '../app'
import { time, built } from '../state'
import { buildingTime } from '../realm'
import { action, can, escape, svg } from './icons'
import { knows } from './doors'
import { greatSite, waiting } from './works'
import { objective } from './panels'
import { nextNeed, reinforcements, reliefOrder } from './fief'
import { sealCount } from './diet'
import { chips, plotWord } from './plots'
import { barns, brim, hungerCard } from './granary'
import { leafLine } from './linden'
import { stewardLeads } from './feud'

/** What the steward says when a chapter of the foundation begins. */
const calls = [
  'Zuerst brauchen wir Holz.',
  'Nun Steine. Drüben liegt guter Fels.',
  'Die Leute rücken zusammen. Baut ihnen ein Haus.',
  'Der nächste Winter fragt nach Korn.',
  'Korn allein kaut sich schlecht. Eine Mühle muss her.',
  'Das Mehl wartet auf eine Backstube.',
  'Händler ziehen vorbei. Gebt ihnen einen Platz.',
  'Bruchstein ist schief. Ein Steinmetz macht Quader daraus.',
  'Im Berg schimmert Eisen. Setzt das Bergwerk an die Ader.',
  'Erz schmilzt nur mit Kohle. Ein Köhler gehört in den Wald.',
  'Erz und Kohle sind da. Nun eine Schmelzhütte.',
  'Eisen haben wir. Nun fehlt der Schmied.',
  'Die Wache braucht Drill. Baut einen Übungsplatz.',
  'Das Tal wünscht sich Glocken. Ernennt einen Baumeister für die Kirche.',
]
const roof = 'Für neue Leute fehlt noch ein Dach.'
const thanks = [
  'Das Forsthaus steht. Bald duftet es am Tor nach frischem Holz.',
  'Der Fels gibt nach. Die ersten Steine sind unterwegs.',
  'Rauch aus einem neuen Schornstein. Die Leute grüßen Euch jetzt zuerst.',
  'Das erste Korn steht in Garben. Die Krähen haben Euch bereits bemerkt.',
  'Die Flügel drehen sich. Der Müller behauptet, er habe den Wind bestellt.',
  'Riecht Ihr das? Frisches Brot. Die Wache steht plötzlich vor der Backstube.',
  'Der Markt ist eröffnet. Es wird gefeilscht, gelobt und ein wenig gelogen.',
  'Der Steinmetz klopft. Seine Quader sind gerader als manche Ausrede.',
  'Die Bergleute bringen Erz und sehr schwarze Hemden.',
  'Der Meiler raucht. Die Wäsche im Dorf ist jetzt grau, die Kohle schwarz.',
  'Das erste Metall fließt. Der Schmelzer hat dabei seine Brauen verloren.',
  'Der Amboss klingt. Eure Wache bekommt endlich etwas Scharfes in die Hand.',
  'Auf dem Übungsplatz wird gebrüllt. Das nennt man dort Unterricht.',
  'Die Glocke läutet. Von nun an steht Ihr auf eigenen Füßen.',
]

interface Word {
  say: string
  /** The order that follows from it, if there is one. */
  label?: string
  act?: string
  urgent?: boolean
  success?: boolean
  remark?: boolean
  detail?: string
}

function lines(a: App): Word {
  const s = a.state,
    r = s.realm
  if (!r) {
    const [name, goal, act] = objective(a)
    return { say: name, label: goal, act, urgent: s.raid }
  }
  const m = a.catalog.march!
  if (r.attack) {
    const raid = r.attack
    const name = raid.place === null ? a.homeName : m.places[raid.place].name
    const say = name + ' in Gefahr.',
      wait = raid.arrives - s.tick
    if (reinforcements(a)) return { say, label: 'Die Wache ist unterwegs', act: 'look-raid', urgent: true }
    if (r.steward.guard) return { say, label: 'Der Vogt ruft die Wache', act: 'look-raid', urgent: true }
    return reliefOrder(a).length
      ? { say, label: 'Hilfe senden' + (wait > 0 ? ' · ' + time(wait) : ''), act: 'relief', urgent: true }
      : { say, label: 'Trupps wählen', act: 'panel:army', urgent: true }
  }
  const feud = r.feuds.current
  if (feud?.stage === 'marching')
    return {
      say: m.feuds.lords[feud.lord].name + ' stürmt das Tor.',
      ...(stewardLeads(a)
        ? { label: 'Der Vogt führt die Wache', act: 'feud-look' }
        : { label: 'Alle Mann ans Tor', act: 'rally' }),
      urgent: true,
    }
  // Whoever is robbed does not want to hear about building sites.
  if (r.plots?.blazes.length) return { say: 'Es brennt!', label: 'Zum Feuer', act: 'plot-look:fire', urgent: true }
  const plot = r.plots?.current
  if (plot?.seen && plot.step !== 'asking')
    return {
      say:
        plot.kind === 'torches'
          ? 'Brandstifter im Dorf.'
          : plot.kind === 'casks'
            ? 'Feinde im Hof!'
            : 'Diebe im Dorf.',
      label: 'Hinsehen',
      act: 'plot-look:men',
      urgent: true,
    }
  if (r.borough.short)
    return { say: 'Die Speise reicht nicht für alle.', label: 'Zur Küche', act: 'panel:ledger', urgent: true }
  if (r.borough.cold)
    return { say: 'Die Stuben sind kalt.', label: 'Nach dem Holz sehen', act: 'panel:ledger', urgent: true }
  if (r.feast)
    return {
      say: r.feast.house === null ? 'Heute wird turniert.' : 'Im Burghof wird Hochzeit gefeiert.',
      label: 'Zum Fest',
      act: 'celebrate',
    }
  const need = nextNeed(a),
    wish = (need?.index ?? -1) < 0 && ambition(a)
  if (wish) return wish
  if (need) {
    const { plan, index, reason } = need
    if (index >= 0) {
      const b = a.town.buildings[index]!
      return {
        say: plan.name + ' im Bau.',
        // The last second of a stage lasts as long as the stone is on its way.
        label: b.waits && b.left <= 1 ? waiting(a, b) : 'Noch ' + time(buildingTime(s, b, plan.build)),
        act: 'site:' + index,
      }
    }
    const say = need.roof ? roof : calls[r.chapter]
    if (reason) return { say: plan.name, label: 'Vorräte fehlen', act: 'suggest', detail: reason }
    return { say, label: plan.name + ' planen', act: 'suggest' }
  }
  if (!r.visits[1].visited)
    return { say: 'Jenseits des Waldes steht eine alte Ruine.', label: 'Hinreiten', act: 'visit:1' }
  if (!r.visits[1].claimed)
    return { say: 'Hohenrain könnte wieder eine Burg werden.', label: 'Ansehen', act: 'visit:1' }
  if (!r.houses.some(h => h.ally))
    return { say: 'Gute Nachbarn sind die billigste Mauer.', label: 'Die Häuser der Mark', act: 'book:houses' }
  const seals = sealCount(r)
  if (seals >= 3 && !r.diet.charge)
    return { say: 'Der Landtag bietet Euch ein Amt.', label: 'Wählen', act: 'book:estate' }
  if (r.diet.charge && !r.diet.charge.done)
    return { say: m.diet.duties[r.diet.charge.kind].name + '.', label: 'Euer Amt', act: 'book:estate' }
  if (!r.houses.some(h => h.gift))
    return { say: 'Eine Hochzeit bindet fester als jedes Siegel.', label: 'Die Häuser', act: 'book:houses' }
  if (seals < 5) {
    const next = r.houses.findIndex((h, i) => h.ally && r.diet.seals[i] === null)
    return next < 0
      ? { say: seals + ' von fünf Siegeln sind Euer.', label: 'Einen Bund schließen', act: 'book:houses' }
      : {
          say: seals + ' von fünf Siegeln sind Euer.',
          label: 'Nach ' + m.nobles.houses[next].name,
          act: 'seal:' + next,
        }
  }
  return { say: 'Die Mark ist einig. Das hat lange niemand gesagt.', label: 'Zum Hof', act: 'book:requests' }
}

/** What the place has outgrown: full stores want a barn, and sometimes a
 * title waits for nothing but the wall. */
function ambition(a: App): Word | undefined {
  const t = a.town,
    s = a.state.realm!.standing
  const loft = a.catalog.plans.find(p => p.kind === 'barn')
  if (
    loft &&
    knows(a, 'barn') &&
    [0, 1, 2, 4].filter(i => brim(a, i)).length > 1 &&
    barns(a) < (a.catalog.march?.store.barns ?? 3) &&
    !t.buildings.some(b => b?.kind === 'barn' && !built(b)) &&
    can(loft.price, t.stock)
  )
    return { say: 'Die Kammern quellen über.', label: 'Speicher planen', act: 'build-at:barn' }
  const open = s.goals.filter(g => g.have < g.need)
  if (s.next && open.length === 1 && open[0].key === 'ring' && !t.survey?.stakes.length)
    return {
      say: 'Zum ' + s.next + ' fehlt Euch nur noch die Mauer.',
      label: 'Ringmauer abstecken',
      act: 'tool:ring',
    }
  return
}

/** Where a remark leads. Small talk has no button. */
function errand(a: App, about: string): Pick<Word, 'label' | 'act'> {
  const site = greatSite(a)
  const doors: Record<string, [string, string]> = {
    feud_declare: ['Zum Brief', 'feud-look'],
    feud_camp: ['Zum Lager', 'feud-look'],
    feud_march: ['Hinsehen', 'feud-look'],
    feud_lost: ['Zum Bericht', 'dialog:feud'],
    convoy: ['Zum Wagen', 'plot-look:convoy'],
    wolves: ['Zu den Wölfen', 'plot-look:wolves'],
    plot_fire: ['Zum Feuer', 'plot-look:fire'],
    plot_thieves: ['Hinsehen', 'plot-look:men'],
    plot_torches: ['Hinsehen', 'plot-look:men'],
    plot_casks: ['Antworten', 'dialog:plot'],
    plot_hostage: ['Zettel lesen', 'dialog:plot'],
    starving: ['Zur Küche', 'panel:ledger'],
    meals_low: ['Zur Küche', 'panel:ledger'],
    hungry: ['Zur Küche', 'panel:ledger'],
    cold: ['Zur Küche', 'panel:ledger'],
    wages: ['Zum Markt', 'panel:trade'],
    leaf: ['Zur Linde', 'dialog:linden'],
    letter_ready: ['Zur Linde', 'dialog:linden'],
    store_full: ['Zum Lager', 'stores'],
    vault_full: ['Zum Lager', 'stores'],
  }
  if (about === 'builder_lacks' && site >= 0) return { label: 'Zum Bau', act: 'site:' + site }
  const door = doors[about]
  return door ? { label: door[0], act: door[1] } : {}
}

/** The first steps are spoken in full. A word of thanks closes each one. */
function speech(a: App): (Word & { rest: string }) | undefined {
  const s = a.state,
    r = s.realm,
    remark = !a.net && a.vogt.remark?.text
  if (r && remark) {
    const stop = remark.search(/[.?!] /) + 1 || remark.length
    const now = lines(a),
      about = a.vogt.about
    // Nobody wants to hear about the weather while the gate is under attack.
    if (now.urgent && !/^(raid|feud|plot)/.test(about)) return
    return {
      ...(now.urgent ? now : errand(a, about)),
      say: remark.slice(0, stop),
      rest: remark.slice(stop).trim(),
      remark: true,
    }
  }
  if (!r || !a.settings.tips || r.attack || r.chapter > calls.length) return
  const first = a.town.buildings.find(b => b?.kind === 'woodcutter')
  const look = a.touch
    ? 'Ein Finger zieht das Land, zwei drehen es und holen es näher.'
    : 'Zieht das Land mit der Maus, dreht es mit der rechten Taste, das Rad führt Euch näher.'
  if (r.chapter === 0 && a.desk.told < 0) {
    if (a.tool === 'woodcutter')
      return {
        say: 'Hier vielleicht?',
        rest: 'Kurzer Weg, viel Holz. Dreht den Plan, wie es Euch gefällt, und gebt den Bau frei.',
      }
    if (!first && !a.tool)
      return {
        say: 'Willkommen auf ' + a.homeName + '.',
        rest: 'Das Tal gehört nun Euch. Die Mäuse im Kornspeicher leider auch. ' + (a.vogt.step?.text ?? ''),
        label: 'Zeigt mir einen Platz',
        act: 'suggest',
      }
    if (first && !built(first))
      return { success: true, say: 'Gut gewählt.', rest: look, label: 'Verstanden', act: 'heard' }
  }
  const need = nextNeed(a)
  if (r.chapter > 0 && a.desk.told < r.chapter && !a.tool && !need?.reason && (need?.index ?? -1) < 0) {
    const line = thanks[r.chapter - 1],
      stop = line.search(/[.?!] /) + 1 || line.length
    const say = line.slice(0, stop),
      more = line.slice(stop).trim()
    return {
      success: true,
      say,
      rest:
        (more && more + ' ') +
        (need?.roof
          ? roof
          : r.chapter < calls.length
            ? (a.vogt.step?.text ?? calls[r.chapter])
            : 'Auf der Karte warten Nachbarn, Ruinen und allerlei Gerede.'),
      label: need ? need.plan.name + ' planen' : 'Danke, Vogt',
      act: need ? 'suggest' : 'heard',
    }
  }
}

/** Match the recorded line while it lasts. The last remark's subject
 * can linger long after the steward has moved on to the next task. */
function expression(a: App, word: Word) {
  const mood = word.remark ? a.vogt.remark?.mood : undefined
  if (mood === 'solemn' || (word.remark && a.vogt.about === 'plot_escaped')) return 'sad'
  if (word.urgent || mood === 'urgent' || mood === 'worried' || mood === 'annoyed') return 'stern'
  if (mood === 'cheerful' || mood === 'proud' || a.state.realm?.feast || word.success) return 'pleased'
  return 'calm'
}

export function counsel(a: App) {
  const s = a.state
  if (a.net && !s.banners) return ''
  const words = speech(a)
  const word = words ?? lines(a)
  const hunger = hungerCard(a, !words && (!word.urgent || !!s.realm?.borough.short))
  const alarms = chips(a)
  const chip = plotWord(a) + alarms + hunger + (hunger ? '' : leafLine(a))
  if (words) {
    // A remark leads to what it speaks of. The next building waits below it,
    // and not at all while something has a deadline.
    const next =
      words.remark && !words.urgent && !alarms && !hunger && a.settings.tips && !a.tool ? lines(a) : undefined
    return (
      chip +
      '<div class="counsel speaking">' +
      steward(hunger ? 'stern' : expression(a, words)) +
      '<div><b>' +
      escape(words.say) +
      '</b><p>' +
      escape(words.rest) +
      '</p>' +
      (words.act ? action(words.act, words.label!, words.label! + svg('right'), 'task', false, '') : '') +
      '</div></div>' +
      (next?.act && next.act !== words.act
        ? action(
            next.act,
            next.say + ' ' + next.label,
            next.label! + svg('right'),
            'counsel next-task',
            false,
            next.say
          )
        : '')
    )
  }
  const counter =
    s.next_wave > 0 && !s.raid && s.mode === 'campaign'
      ? action(
          'panel:goal',
          'Zeit bis zum Angriff',
          svg('sword') + time(s.next_wave - s.tick),
          'countdown' + (s.next_wave - s.tick < 300 ? ' danger' : ''),
          false,
          'Zeit bis zum nächsten Angriff'
        )
      : ''
  const score = s.banners
    ? '<div class="banner-score">' +
      s.banners.posts
        .map((p, i) =>
          action(
            'banner:' + i,
            ['Nordbanner', 'Talbanner', 'Südbanner'][i],
            svg('mark') + ['N', 'M', 'S'][i],
            'flag side-' + (p.contested ? 'both' : (p.owner ?? 'none'))
          )
        )
        .join('') +
      '</div>'
    : ''
  if (hunger && (!word.urgent || s.realm?.borough.short)) return chip + counter + score
  if ((!a.settings.tips && !word.urgent) || (a.tool && !word.urgent)) return chip + counter + score
  return (
    action(
      word.act!,
      word.say + ' ' + word.label,
      steward(expression(a, word)) +
        '<span class="words"><b>' +
        escape(word.say) +
        '</b> <span>' +
        word.label +
        svg('right') +
        '</span></span>',
      'counsel task' + (word.urgent ? ' urgent' : ''),
      false,
      word.detail ?? ''
    ) +
    chip +
    counter +
    score
  )
}
