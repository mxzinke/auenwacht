import { built, dist, length, type Building, type Kind, type Point, type State } from '../state'
import type { March } from '../realm'
import { seasonIndex } from '../realm'
import { outfits } from './outfits'
import { Group, groupOf, ownerOf, personKey, slotOf } from './roster'

export type Voice =
  | 'steward'
  | 'farmer_m'
  | 'farmer_f'
  | 'craftsman'
  | 'miller'
  | 'baker_f'
  | 'guard'
  | 'old_f'
  | 'old_m'
  | 'child'
  | 'monk'
  | 'merchant'
  | 'noble_f'
  | 'fisher'
export type Age = 'child' | 'young' | 'grown' | 'old'

export interface Person {
  key: number
  name: string
  female: boolean
  age: Age
  voice: Voice
  /** The spoken lines of this trade, for those that only fit one. */
  craft: string
  trade: string
  trait: string
  kin: string
  /** The workplace or home on the map, if it belongs to the player. */
  site: number
  side: number
  foe: boolean
}
interface Land {
  state: State
  march: March | null
  side: number
  homeName: string
  night: number
}

const men =
  'Kunz Heinz Veit Götz Ulrich Wenzel Lorenz Matthes Barthel Eckhart Gerwin Hannes Jobst Klaus Lienhart Merten Niklas Ortwin Peter Ruprecht Seifried Thilo Utz Volkmar Wendel Bertram Dietmar Egon Friedel Gangolf Hartmut Ingram Jakob Korbinian Ludger Michel Oswald Poldi Reimar Sebald Tilman Urban Vinzenz Wolfram Adalbert Burkhard Clemens Emmerich Gunther Leonhard'.split(
    ' '
  )
const women =
  'Gerlind Hedwig Kunigunde Trude Walburga Agnes Barbara Christine Dorothea Else Fronika Gisela Hildegund Irmgard Jutta Käthe Lisbeth Margarete Notburga Ottilie Petronella Richild Sieglinde Trine Ursel Veronika Wiltrud Adelheid Brigitta Cäcilie Edeltraud Frieda Gertraud Helga Imma Justina Katrein Liebgard Mechthild Nele Osanna Apollonia Rosina Sabine Thekla Ute Vreni Wendelgard Afra Berchta'.split(
    ' '
  )
const manly =
  'Der Kurze|Der Lange|Der Stille|Der Schwarze|Der Rote|Der Jüngere|Ohneschuh|Kienspan|Dünnbier|Hasenfuß|Morgenrot|Sauerteig|Rübensack|Schluckspecht|Ohnesorg|Hinkebein|Buttermilch|Krautkopf|Lederstrumpf|Regenpfeifer|Siebenschläfer|Steinbeißer|Habenichts|Brummbart|Wackelzahn|Spätauf|Holunder|Zwiebel|Rosenbusch|Vogelsang|Haferkorn|Eichelhäher|Dreifinger|Pfannenstiel|Leisetritt|Kesselflick'.split(
    '|'
  )
const womanly =
  'Die Kleine|Die Lange|Die Schöne|Die Laute|Die Rote|Die Ältere|Wechselbalg|Flachskopf|Honigtopf|Sommerkleid|Gänseblum|Morgenrot|Haselnuss|Ohnesorg|Buttermilch|Holunder|Rosenbusch|Vogelsang|Haferkorn|Apfelbaum|Zwiebel|Nachtigall|Löffelstiel|Tausendschön|Immergrün|Regenbogen|Kornblum|Katzensprung|Nadelöhr|Frühauf|Schnatterer|Himmelreich|Sauerampfer|Goldammer|Federlein|Lindenblüt'.split(
    '|'
  )
const outlaws =
  'Krummfinger|Rotbart|Halsab|Einauge|Galgenstrick|Nimmersatt|Der Schlimme|Der weniger Schlimme|Schlagetot|Langfinger|Wolfszahn|Der Verlaufene'.split(
    '|'
  )
const traits: Record<Age, string[]> = {
  child: [
    'drei Käse hoch',
    'mit aufgeschürften Knien',
    'nie dort, wo man sucht',
    'Kennerin aller Pfützen',
    'auf Drachenjagd',
  ],
  young: [
    'bis über beide Ohren verliebt',
    'mit großen Plänen',
    'schnell mit der Zunge',
    'immer in Eile',
    'träumt vom Meer',
  ],
  grown: [
    'wortkarg',
    'stur wie ein Ochse',
    'gutmütig',
    'weiß alles besser',
    'zählt gern nach',
    'singt bei der Arbeit',
    'glaubt an den Mond',
    'niemals schuld',
    'schläft im Stehen',
    'fürchtet nur Gänse',
    'lacht über eigene Scherze',
    'großzügig mit Rat',
  ],
  old: [
    'älter als die Mühle',
    'hat alles schon gesehen',
    'hört nur, was gefällt',
    'dreimal totgesagt',
    'mit Meinung zu allem',
  ],
}
const kinds: Partial<Record<string, [string, string, Voice, Voice]>> = {
  woodcutter: ['Holzfäller', 'Holzfällerin', 'craftsman', 'farmer_f'],
  quarry: ['Steinbrecher', 'Steinbrecherin', 'craftsman', 'farmer_f'],
  farm: ['Bauer', 'Bäuerin', 'farmer_m', 'farmer_f'],
  mill: ['Müller', 'Müllerin', 'miller', 'farmer_f'],
  bakery: ['Bäcker', 'Bäckerin', 'craftsman', 'baker_f'],
  mine: ['Bergknappe', 'Bergfrau', 'craftsman', 'farmer_f'],
  smithy: ['Schmied', 'Schmiedin', 'craftsman', 'farmer_f'],
  mason: ['Steinmetz', 'Steinmetzin', 'craftsman', 'farmer_f'],
  kiln: ['Köhler', 'Köhlerin', 'craftsman', 'farmer_f'],
  smelter: ['Schmelzer', 'Schmelzerin', 'craftsman', 'farmer_f'],
  armoury: ['Waffenschmied', 'Waffenschmiedin', 'craftsman', 'farmer_f'],
  powder: ['Pulvermacher', 'Pulvermacherin', 'craftsman', 'farmer_f'],
  drill: ['Waffenmeister', 'Waffenmeisterin', 'guard', 'farmer_f'],
  minster: ['Dombaumeister', 'Dombaumeisterin', 'monk', 'farmer_f'],
  stable: ['Stallknecht', 'Stallmagd', 'farmer_m', 'farmer_f'],
  hunter: ['Jäger', 'Jägerin', 'farmer_m', 'farmer_f'],
  fisher: ['Fischer', 'Fischerin', 'fisher', 'farmer_f'],
  market: ['Händler', 'Händlerin', 'merchant', 'farmer_f'],
  sawmill: ['Sägemüller', 'Sägemüllerin', 'craftsman', 'farmer_f'],
  hops: ['Hopfenbauer', 'Hopfenbäuerin', 'farmer_m', 'farmer_f'],
  brewery: ['Brauer', 'Brauerin', 'craftsman', 'baker_f'],
  tavern: ['Schankwirt', 'Schankwirtin', 'merchant', 'baker_f'],
  vineyard: ['Winzer', 'Winzerin', 'farmer_m', 'farmer_f'],
  press: ['Kellermeister', 'Kellermeisterin', 'craftsman', 'farmer_f'],
  sheepfold: ['Schäfer', 'Schäferin', 'farmer_m', 'farmer_f'],
  tannery: ['Gerber', 'Gerberin', 'craftsman', 'farmer_f'],
  weaver: ['Weber', 'Weberin', 'craftsman', 'farmer_f'],
  barn: ['Speicherknecht', 'Speichermagd', 'farmer_m', 'farmer_f'],
}
/** The last word is the craft their lines go by. */
const settlers: [string, string, Voice, Voice, string][] = [
  ['Knecht', 'Magd', 'farmer_m', 'farmer_f', 'servant'],
  ['Schneider', 'Näherin', 'craftsman', 'farmer_f', 'tailor'],
  ['Töpfer', 'Töpferin', 'craftsman', 'farmer_f', 'potter'],
  ['Weber', 'Weberin', 'craftsman', 'farmer_f', 'weaver'],
  ['Hirte', 'Gänsemagd', 'farmer_m', 'farmer_f', 'herder'],
  ['Krämer', 'Kräuterfrau', 'merchant', 'farmer_f', 'pedlar'],
  ['Zimmermann', 'Korbflechterin', 'craftsman', 'farmer_f', 'carpenter'],
  ['Küfer', 'Wäscherin', 'craftsman', 'farmer_f', 'cooper'],
]
const guilds: [string, string][] = [
  ['Metzger', 'butcher'],
  ['Wagner', 'wagoner'],
  ['Steinmetz', 'quarry'],
]
const feminine = (look: number) => look % 2 === 1

export function hash(a: number, b = 0) {
  let h = (Math.imul(a | 0, 0x9e3779b1) ^ Math.imul((b + 0x5bd1) | 0, 0x85ebca6b)) >>> 0
  h = Math.imul(h ^ (h >>> 15), 0x2c1b3c6d) >>> 0
  h = Math.imul(h ^ (h >>> 12), 0x297a2d39) >>> 0
  return (h ^ (h >>> 15)) >>> 0
}
const pick = <T>(list: readonly T[], seed: number) => list[seed % list.length]
/** Every valley has its own families if the chronicle knows its seed. */
function origin(s: State) {
  const r = s as State & { seed?: number; realm?: { seed?: number } }
  return Number(r.realm?.seed ?? r.seed ?? 0) >>> 0
}

function christen(key: number, seed: number, female: boolean, age: Age, foe: boolean) {
  // Split the key: a float holds more digits than the hash may take.
  const h = hash(Math.floor(key / 100), (key % 100) * 7919 + seed)
  const first = pick(female ? women : men, h >>> 8)
  if (age === 'child') return pick(['Klein', 'Klein', 'Jung'], h) + ' ' + first
  const by = pick(foe ? outlaws : female ? womanly : manly, hash(h, 3))
  return first + ' ' + (/^(Der|Die) /.test(by) ? by[0].toLowerCase() + by.slice(1) : by)
}

function workplace(s: State, side: number, site: number) {
  const b = s.towns[side]?.buildings[site]
  return b ? (kinds[b.kind] ?? null) : null
}
/** A cheap family tie to somebody who can be found in the valley as well. */
function relative(key: number, seed: number, land: Land, side: number, female: boolean, age: Age) {
  const { state: s } = land
  const h = hash(key % 1e6, seed + groupOf(key) * 31)
  if (h % 5 < 2) return ''
  const works = s.towns[side].buildings.flatMap((b, i) => (b && kinds[b.kind] && built(b) ? [i] : []))
  const site = pick(works, h >>> 4)
  if (site === undefined) return ''
  const other = personKey(Group.worker, side * 1000 + site)
  if (other === key) return ''
  const b = s.towns[side].buildings[site]!
  const theirs = feminine(outfits(b.kind, site))
  const title = workplace(s, side, site)![theirs ? 1 : 0]
  const bond =
    age === 'child'
      ? female
        ? 'Tochter'
        : 'Sohn'
      : age === 'old'
        ? female
          ? 'Mutter'
          : 'Vater'
        : pick(female ? ['Schwester', 'Base', 'Schwägerin'] : ['Bruder', 'Vetter', 'Schwager'], h >>> 9)
  const name = christen(other, seed, theirs, 'grown', false).split(' ')[0]
  const ending = theirs ? '' : /^(Bauer|Bergknappe)$/.test(title) ? 'n' : 's'
  return `${bond} ${theirs ? 'der' : 'des'} ${title}${ending} ${name}`
}

export function identify(key: number, look: number, land: Land): Person {
  const { state: s, march } = land
  const group = groupOf(key),
    owner = ownerOf(key),
    slot = slotOf(key)
  const seed = origin(s)
  const side = owner >= 1000 && group !== Group.soldier && group !== Group.driver ? Math.floor(owner / 1000) : 0
  const site = owner % 1000
  const h = hash(Math.floor(key / 100), slot * 977 + seed)
  let female = feminine(look),
    age: Age = h % 4 === 0 ? 'young' : 'grown'
  let voice: Voice = female ? 'farmer_f' : 'farmer_m'
  let craft = '',
    trade = '',
    name = '',
    foe = false,
    home = side,
    at = -1
  const settle = (t: readonly [string, string, Voice, Voice, ...string[]], kind = '') => {
    trade = t[female ? 1 : 0]
    voice = t[female ? 3 : 2]
    craft = kind
  }
  const families = pick(settlers, h >>> 5)
  switch (group) {
    case Group.worker: {
      const kind = s.towns[side].buildings[site]?.kind ?? ''
      settle(kinds[kind] ?? families, kind)
      if (kind === 'church') {
        trade = 'Mönch'
        voice = 'monk'
      }
      at = site
      break
    }
    case Group.guild: {
      const g = guilds[s.towns[side].buildings[site]?.guild?.trade ?? 0] ?? guilds[0]
      female = false
      trade = g[0]
      craft = g[1]
      voice = 'craftsman'
      at = site
      break
    }
    case Group.steward:
      female = false
      name =
        (side === land.side ? 'Wendelin' : pick(['Balduin', 'Ansgar', 'Eberhard'], seed + side)) + ' von der Feder'
      trade = side === land.side ? 'Euer Vogt' : 'Vogt der Gegenseite'
      voice = 'steward'
      age = 'grown'
      break
    case Group.child:
      age = 'child'
      trade = female ? 'Mädchen aus dem Dorf' : 'Bub aus dem Dorf'
      voice = 'child'
      break
    case Group.elder:
      female = false
      if (slot === 0) {
        age = 'old'
        voice = 'old_m'
        trade = pick(['Altbauer', 'Alter Müller', 'Austragsbauer'], h)
      } else settle(families, families[4])
      break
    case Group.walker:
      settle(families, families[4])
      if (owner % 5 === 3) {
        female = (owner >> 2) % 2 === 1
        age = 'old'
        voice = female ? 'old_f' : 'old_m'
        trade = pick(
          female ? ['Hebamme', 'Großmutter', 'Kräuterfrau'] : ['Altbauer', 'Geschichtenerzähler', 'Alter Fuhrmann'],
          h
        )
      }
      break
    case Group.hamlet:
    case Group.croft: {
      const place = group === Group.croft ? march?.crofts[owner]?.place : owner
      const village = march?.places[place ?? 0]?.name ?? 'der Mark'
      if (group === Group.hamlet && slot === 3) trade = female ? 'Verwalterin' : 'Verwalter'
      else
        trade =
          group === Group.croft ? (female ? 'Schnitterin' : 'Ackermann') : pick(settlers, h >>> 5)[female ? 1 : 0]
      trade += ' in ' + village
      home = -1
      break
    }
    case Group.guest:
      settle(families, families[4])
      break
    case Group.couple: {
      const f = march?.nobles.houses[s.realm?.feast?.house ?? 0]
      // The painter dresses the first of the pair as the bride.
      female = owner === 0
      if (f) {
        const kinBride = /^(Ida|Alheyd|Elsbeth)$/.test(f.kin)
        name = kinBride === female ? f.kin + ' von ' + land.homeName : f.spouse
      }
      trade = female ? 'Braut' : 'Bräutigam'
      voice = female ? 'noble_f' : 'craftsman'
      craft = female ? 'bride' : 'groom'
      age = 'young'
      home = -1
      break
    }
    case Group.knight:
      female = false
      trade = 'Turnierritter'
      voice = 'guard'
      home = -1
      break
    case Group.pilgrim:
      female = false
      age = slot === 0 ? 'old' : 'grown'
      trade = 'Pilger'
      voice = 'monk'
      craft = 'pilgrim'
      home = -1
      break
    case Group.driver:
      female = false
      trade = 'Fuhrmann'
      voice = 'craftsman'
      craft = 'wagoner'
      break
    case Group.envoy:
      trade = 'Gesandter'
      voice = 'merchant'
      craft = 'envoy'
      home = -1
      break
    case Group.gossip:
      settle(families, families[4])
      break
    case Group.neighbour:
      settle(families, families[4])
      break
    case Group.soldier: {
      const u = s.squads.find(u => u.id === owner)
      female = false
      voice = 'guard'
      foe = !!u && u.side !== land.side
      const soldier =
        {
          spear: 'Spießträger',
          bow: 'Bogenschütze',
          rider: 'Reiter',
          ram: 'Rammbock',
          sword: 'Schwertknecht',
          halberd: 'Hellebardier',
          crossbow: 'Armbrustschütze',
          gun: 'Büchsenmeister',
        }[u?.kind ?? 'spear'] ?? 'Kriegsknecht'
      const feud = s.realm?.feuds?.current
      const lord = feud && u && feud.attackers.includes(u.id) ? land.march?.feuds.lords[feud.lord]?.key : undefined
      if (foe && lord) {
        // A feud is a lord's business. His men are no common robbers.
        trade = soldier + ' von ' + lord[0].toUpperCase() + lord.slice(1)
        craft = 'foe'
      } else if (foe && s.realm) {
        trade = 'Räuber'
        craft = 'bandit'
      } else {
        trade = soldier + (foe ? ' des Gegners' : ' im Trupp ' + owner)
        craft = foe ? 'foe' : u ? (u.lesson ? 'drill' : u.kind) : ''
      }
      home = -1
      break
    }
  }
  if (trade === 'Mönch') name = 'Bruder ' + christen(key, seed, false, 'grown', false).split(' ')[0]
  return {
    key,
    name: name || christen(key, seed, female, age, foe && !!s.realm),
    female,
    age,
    voice,
    craft,
    trade,
    trait:
      group === Group.steward
        ? 'hat immer recht'
        : pick(traits[age], hash(h, 5)).replace('Kennerin', female ? 'Kennerin' : 'Kenner'),
    kin:
      home >= 0 && group !== Group.steward && trade !== 'Mönch' ? relative(key, seed, land, home, female, age) : '',
    site: at,
    side,
    foe,
  }
}

const wants: Partial<Record<Kind, string>> = {
  mill: 'Wartet auf Korn und zählt derweil die Flügel.',
  bakery: 'Wartet auf Mehl. Der Ofen gähnt schon.',
  smithy: 'Wartet auf Eisen und hämmert auf dem Tisch herum.',
  mason: 'Wartet auf Bruchstein und klopft so lange die Wand ab.',
  kiln: 'Wartet auf Holz. Ein Köhler ohne Rauch ist nur ein Mann im Wald.',
  smelter: 'Wartet auf Erz und Kohle. Der Ofen wird schon kalt.',
  armoury: 'Wartet auf Eisen und schärft derweil die eigene Zunge.',
  powder: 'Wartet auf Kohle und Taler. Beides brennt ihm unter den Nägeln.',
}
const goTo: Partial<Record<string, string>> = {
  woodcutter: 'Zum Forsthaus',
  quarry: 'Zum Steinbruch',
  farm: 'Zum Kornhof',
  mill: 'Zur Mühle',
  bakery: 'Zur Backstube',
  mine: 'Zum Bergwerk',
  smithy: 'Zur Schmiede',
  mason: 'Zur Steinmetzhütte',
  kiln: 'Zur Köhlerei',
  smelter: 'Zur Schmelzhütte',
  armoury: 'Zur Waffenschmiede',
  powder: 'Zur Pulvermühle',
  drill: 'Zum Übungsplatz',
  minster: 'Zum Münster',
  stable: 'Zum Marstall',
  fisher: 'Zur Fischerhütte',
  hunter: 'Zum Jagdhaus',
}
export interface Mood {
  text: string
  action?: { label: string; act: string }
}
const stuck = (b?: Building | null) =>
  !!b && b.kind !== 'house' && b.kind !== 'gable' && (b.phase === 'waiting' || !b.on)

/** One sentence about how they are, and at most one thing the lord could do. */
export function mood(p: Person, land: Land): Mood {
  const { state: s, march, side } = land
  const group = groupOf(p.key)
  const follow = { label: 'Begleiten', act: 'folk:follow' }
  const town = s.towns[side],
    borough = s.realm?.borough
  const own = p.side === side && !p.foe && ![Group.couple, Group.knight, Group.envoy].includes(group as never)
  if (p.foe)
    return {
      text: s.realm
        ? 'Hätte lieber einen anderen Beruf, sagt er. Vielleicht.'
        : 'Mustert Euer Wams mit fachkundiger Verachtung.',
    }
  if (group === Group.couple)
    return { text: p.female ? 'Hat ihr Ja bisher nicht bereut.' : 'Sucht seit dem Ja seine Handschuhe.' }
  if (s.realm?.attack && s.realm.attack.arrives <= s.tick)
    return {
      text:
        group === Group.soldier
          ? 'Hat den Schild am Arm und das Herz in der Hose.'
          : 'Hat Angst vor den Räubern und will es nicht zugeben.',
      action: { label: 'Zum Überfall', act: 'look-raid' },
    }
  if (group === Group.soldier) {
    const u = s.squads.find(u => u.id === ownerOf(p.key))
    if (u && u.hp < 60) return { text: 'Ist verwundet und behauptet, es sei nur ein Kratzer.', action: follow }
    return {
      text: u?.path.length
        ? 'Marschiert und denkt ans Mittagessen.'
        : pick(
            [
              'Steht gut und denkt an Suppe.',
              'Hat den Schild poliert. Man soll es bitte bemerken.',
              'Würfelt nie im Dienst. Fragt lieber nicht nach.',
              'Hofft auf ruhige Nächte und bekommt Nachtwache.',
              'Hat der Mutter versprochen, warme Socken zu tragen.',
            ],
            p.key % 97
          ),
      action: follow,
    }
  }
  if (group === Group.driver) return { text: 'Kennt jedes Schlagloch beim Vornamen.', action: follow }
  if (group === Group.pilgrim) return { text: 'Hat Blasen an den Füßen und Frieden im Gemüt.', action: follow }
  const b = p.site >= 0 ? s.towns[p.side].buildings[p.site] : null
  const kind = b ? b.kind : ''
  if (own && b && group === Group.worker) {
    const visit = goTo[kind] ? { label: goTo[kind]!, act: 'folk:visit:' + p.site } : undefined
    if (b.phase === 'building' || b.phase === 'arriving')
      return { text: 'Baut noch am eigenen Arbeitsplatz und lobt jeden Balken.', action: visit }
    if (!b.on) return { text: 'Hat frei auf Befehl und weiß nicht, wohin mit den Händen.', action: visit }
    if (stuck(b))
      return { text: wants[kind as 'mill'] ?? 'Hat alles getan und keinen Platz mehr für die Ware.', action: visit }
  }
  if (own && borough?.short)
    return {
      text: 'Hat heute dünn gefrühstückt. Mittag fällt aus.',
      action: { label: 'Zu den Vorräten', act: 'panel:ledger' },
    }
  if (own && borough?.cold)
    return { text: 'Friert daheim und schläft im Mantel.', action: { label: 'Zu den Vorräten', act: 'panel:ledger' } }
  if (s.realm?.feast) return { text: 'Hat getanzt und spürt jetzt jeden Knochen. Es war es wert.', action: follow }
  if (own && b && group === Group.worker && length(b.path) > 17)
    return {
      text: 'Läuft weit bis zum Vorrat. Ein Markt in der Nähe wäre ein Segen.',
      action: { label: 'Zu Fuß begleiten', act: 'folk:follow' },
    }
  const heart = own ? s.realm?.favour?.mood : undefined
  if (heart === 'sore' && group !== Group.steward && hash(p.key % 1e6, 11) % 2)
    return {
      text: p.female
        ? 'Grüßt Euch, aber nur mit einer Augenbraue.'
        : 'Zieht den Hut vor Euch, aber nur einen Finger breit.',
      action: { label: 'Was den Leuten fehlt', act: 'panel:ledger' },
    }
  const day = Math.floor(s.tick / 3000)
  const h = hash(p.key % 1e6, day)
  if (own && town.residents >= town.homes && h % 3 === 0 && p.age !== 'child')
    return {
      text: 'Teilt das Bett mit zwei Vettern. Neue Häuser wären recht.',
      action: { label: 'Häuser bauen', act: 'panel:build' },
    }
  if (land.night > 0.6)
    return {
      text: pick(['Gehört längst ins Bett und weiß es.', 'Sucht den Heimweg und lobt den Mond.'], h),
      action: follow,
    }
  const season = march ? seasonIndex(s, march) % 4 : 1
  const chatter = [
    ...(p.age === 'child'
      ? [
          'Hat heute schon zweimal gewonnen und einmal geschummelt.',
          'Weiß genau, wo die Krapfen auskühlen.',
          'Soll seit einer Stunde daheim sein.',
          'Hat eine Schnecke in der Tasche. Sie heißt Hildebrand.',
        ]
      : p.age === 'old'
        ? [
            'Genießt die Sonne und das Mitreden.',
            'Wartet auf jemanden, der zuhört. Nun seid Ihr da.',
            'Hat gestern ein Wetter vorhergesagt und recht behalten.',
            'Zählt die Enkel und kommt jedes Mal auf eine andere Zahl.',
          ]
        : [
            'Ist zufrieden, würde es aber nie laut sagen.',
            'Hat gut geschlafen und erzählt es jedem.',
            'Sucht seit gestern einen Schuh.',
            'Wünscht sich einen Feiertag. Irgendeinen.',
            'Hält Euch für streng, aber gerecht. Meistens.',
            'Schuldet dem Müller ein Huhn und hofft, er vergisst es.',
            'Hat ein Lied im Kopf und nur die erste Zeile davon.',
            'Spart auf eine Ziege. Den Strick gibt es schon.',
            'Ist verliebt und stößt darum gegen Türen.',
            'Wollte heute pünktlich sein. Morgen vielleicht.',
            'Hat beim Kegeln gewonnen und kauft jetzt neue Freunde.',
            'Denkt über das Leben nach und über Käse.',
            'Hat Streit mit dem Nachbarn. Es geht um einen Zaun. Es geht immer um einen Zaun.',
            'Findet, die Burg könnte ruhig noch einen Turm vertragen.',
            'Erzählt daheim gewiss, dass Ihr gegrüßt habt.',
          ]),
    ...(heart === 'fond'
      ? ['Hat Euch ins Abendgebet aufgenommen, gleich nach der Kuh.', 'Will das nächste Kind nach Euch benennen.']
      : []),
    ...(season === 3 ? ['Sehnt sich nach dem Frühling und trockenen Socken.'] : []),
    ...(season === 0 ? ['Hat Frühlingsluft geschnuppert und pfeift jetzt.'] : []),
    ...(season === 2 ? ['Riecht nach Äpfeln und ist stolz darauf.'] : []),
  ]
  return {
    text: group === Group.steward ? 'Führt Buch über alles, auch über dieses Gespräch.' : pick(chatter, h >>> 3),
    action: group === Group.steward ? { label: 'Rat einholen', act: 'dialog:help' } : follow,
  }
}

/** Which situations the spoken lines may refer to right now. */
export function occasions(
  p: Person,
  land: Land,
  victory: boolean,
  proud: boolean,
  rain: boolean,
  snow: boolean,
  at?: Point
): Set<string> {
  const { state: s, march } = land
  const set = new Set<string>()
  const own = !p.foe
  // Mischief nearby: a roof on fire, a talking barrel, a sack of somebody else's flour.
  const plots = s.realm?.plots,
    plot = plots?.current
  const near = (q: Point) => !at || dist(q, at) < 20
  if (own && plots && (plots.blazes.some(b => near(b.at)) || (plot?.kind === 'torches' && plot.seen))) set.add('fire')
  if (own && plot?.kind === 'casks' && near(plot.at)) set.add('casks')
  if (!own && plot?.seen && plot.step !== 'asking' && plot.sack.some(n => n > 0)) set.add('sack')
  const pack = s.realm?.wild?.pack
  if (own && pack && pack.step !== 'fleeing' && near(pack.at)) set.add('wolves')
  // Robbers are robbers, a feud is the neighbour's men at arms.
  if (own && s.realm?.attack && s.realm.attack.arrives <= s.tick) set.add('raid').add('robbers')
  if (own && s.raid) set.add('raid')
  if (own && s.realm?.feuds?.current?.stage === 'marching') set.add('raid')
  if (own && victory) set.add('victory')
  if (s.realm?.borough?.short) set.add('hungry')
  if (s.realm?.borough?.cold) set.add('cold')
  if (s.realm?.feast) set.add(s.realm.feast.house === null ? 'feast' : 'wedding')
  if (march) {
    const season = seasonIndex(s, march) % 4
    if (season === 0) set.add('spring')
    if (season === 2 || (season === 1 && p.craft === 'farm')) set.add('harvest')
    if (season === 3) set.add('winter')
  }
  if (land.night > 0.6) set.add('night')
  if (rain) set.add('rain')
  if (snow) set.add('snow')
  if (own && proud) set.add('proud')
  // A new sign over the door, and the whole family stands taller.
  if (own && p.site >= 0 && s.towns[p.side]?.buildings[p.site]?.master) set.add('master')
  const stock = s.towns[land.side].stock.reduce((a, b) => a + b, 0)
  if (own && stock > 720) set.add('rich')
  if (own && s.realm && s.towns[land.side].stock[6] < 3 && s.tick > 3000) set.add('poor')
  return set
}
