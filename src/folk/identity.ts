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
  | 'craftsman_f'
  | 'apprentice_f'
  | 'miller'
  | 'miller_f'
  | 'baker_f'
  | 'guard'
  | 'bandit_m'
  | 'old_f'
  | 'old_m'
  | 'child'
  | 'child_m'
  | 'monk'
  | 'merchant'
  | 'merchant_f'
  | 'noble_f'
  | 'fisher'
  | 'hunter_f'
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
    'tauscht Knöpfe',
    'mit Schorf am Knie',
    'versteckt sich gern',
    'kennt jeden Schleichweg',
    'übt das Pfeifen',
  ],
  young: [
    'heimlich verlobt',
    'spart für ein Pferd',
    'fällt anderen ins Wort',
    'kann schlecht warten',
    'möchte zur See',
  ],
  grown: [
    'spricht wenig',
    'bleibt beim ersten Gebot',
    'teilt das letzte Stück',
    'zupft am Ärmel',
    'zählt zweimal nach',
    'summt bei der Arbeit',
    'kennt die Sternbilder',
    'pfeift beim Lügen',
    'braucht einen Mittagsschlaf',
    'geht Gänsen aus dem Weg',
    'lacht schon beim Erzählen',
    'leiht jedem Werkzeug',
  ],
  old: [
    'kennt drei Fassungen vom selben Lied',
    'mit steifem Knie',
    'liest von den Lippen',
    'kennt noch den alten Grenzweg',
    'sitzt gern in der Tür',
  ],
}
/** What they are called and how they sound: him, her, and a young her if the
 * trade has apprentices. */
type Calling = readonly [string, string, Voice, Voice, Voice?]
const kinds: Partial<Record<string, Calling>> = {
  woodcutter: ['Holzfäller', 'Holzfällerin', 'craftsman', 'craftsman_f', 'apprentice_f'],
  quarry: ['Steinbrecher', 'Steinbrecherin', 'craftsman', 'craftsman_f'],
  farm: ['Bauer', 'Bäuerin', 'farmer_m', 'farmer_f', 'apprentice_f'],
  mill: ['Müller', 'Müllerin', 'miller', 'miller_f'],
  bakery: ['Bäcker', 'Bäckerin', 'craftsman', 'baker_f', 'apprentice_f'],
  mine: ['Bergknappe', 'Bergfrau', 'craftsman', 'craftsman_f', 'apprentice_f'],
  smithy: ['Schmied', 'Schmiedin', 'craftsman', 'craftsman_f', 'apprentice_f'],
  mason: ['Steinmetz', 'Steinmetzin', 'craftsman', 'craftsman_f'],
  kiln: ['Köhler', 'Köhlerin', 'craftsman', 'craftsman_f', 'apprentice_f'],
  smelter: ['Schmelzer', 'Schmelzerin', 'craftsman', 'craftsman_f', 'apprentice_f'],
  armoury: ['Waffenschmied', 'Waffenschmiedin', 'craftsman', 'craftsman_f', 'apprentice_f'],
  powder: ['Pulvermacher', 'Pulvermacherin', 'craftsman', 'craftsman_f', 'apprentice_f'],
  drill: ['Waffenmeister', 'Waffenmeisterin', 'guard', 'craftsman_f'],
  minster: ['Dombaumeister', 'Dombaumeisterin', 'monk', 'craftsman_f'],
  stable: ['Stallknecht', 'Stallmagd', 'farmer_m', 'farmer_f', 'apprentice_f'],
  hunter: ['Jäger', 'Jägerin', 'farmer_m', 'hunter_f'],
  fisher: ['Fischer', 'Fischerin', 'fisher', 'hunter_f'],
  market: ['Händler', 'Händlerin', 'merchant', 'merchant_f'],
  sawmill: ['Sägemüller', 'Sägemüllerin', 'craftsman', 'craftsman_f', 'apprentice_f'],
  hops: ['Hopfenbauer', 'Hopfenbäuerin', 'farmer_m', 'farmer_f', 'apprentice_f'],
  brewery: ['Brauer', 'Brauerin', 'craftsman', 'baker_f', 'apprentice_f'],
  tavern: ['Schankwirt', 'Schankwirtin', 'merchant', 'baker_f', 'apprentice_f'],
  vineyard: ['Winzer', 'Winzerin', 'farmer_m', 'farmer_f', 'apprentice_f'],
  press: ['Kellermeister', 'Kellermeisterin', 'craftsman', 'farmer_f', 'apprentice_f'],
  sheepfold: ['Schäfer', 'Schäferin', 'farmer_m', 'farmer_f', 'apprentice_f'],
  tannery: ['Gerber', 'Gerberin', 'craftsman', 'craftsman_f'],
  weaver: ['Weber', 'Weberin', 'craftsman', 'craftsman_f', 'apprentice_f'],
  barn: ['Speicherknecht', 'Speichermagd', 'farmer_m', 'farmer_f'],
}
/** Families without a workshop, with the craft their lines go by. */
const settlers: [craft: string, calling: Calling][] = [
  ['servant', ['Knecht', 'Magd', 'farmer_m', 'farmer_f', 'apprentice_f']],
  ['tailor', ['Schneider', 'Näherin', 'craftsman', 'craftsman_f', 'apprentice_f']],
  ['potter', ['Töpfer', 'Töpferin', 'craftsman', 'craftsman_f']],
  ['weaver', ['Weber', 'Weberin', 'craftsman', 'craftsman_f', 'apprentice_f']],
  ['herder', ['Hirte', 'Gänsemagd', 'farmer_m', 'farmer_f', 'apprentice_f']],
  ['pedlar', ['Krämer', 'Kräuterfrau', 'merchant', 'merchant_f']],
  ['carpenter', ['Zimmermann', 'Korbflechterin', 'craftsman', 'craftsman_f']],
  ['cooper', ['Küfer', 'Wäscherin', 'craftsman', 'craftsman_f', 'apprentice_f']],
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
  const settle = (t: Calling, kind: string) => {
    trade = t[female ? 1 : 0]
    voice = (female && age === 'young' && t[4]) || t[female ? 3 : 2]
    craft = kind
  }
  const [work, family] = pick(settlers, h >>> 5)
  switch (group) {
    case Group.worker: {
      const kind = s.towns[side].buildings[site]?.kind ?? ''
      const own = kinds[kind]
      settle(own ?? family, own ? kind : work)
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
      voice = female ? 'child' : 'child_m'
      break
    case Group.elder:
      female = false
      if (slot === 0) {
        age = 'old'
        voice = 'old_m'
        trade = pick(['Altbauer', 'Alter Müller', 'Austragsbauer'], h)
      } else settle(family, work)
      break
    case Group.walker:
      settle(family, work)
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
      if (group === Group.croft) {
        trade = female ? 'Schnitterin' : 'Ackermann'
        craft = 'farm'
      } else if (slot === 3) {
        trade = female ? 'Verwalterin' : 'Verwalter'
        voice = female ? 'noble_f' : 'merchant'
      } else settle(family, work)
      trade += ' in ' + village
      home = -1
      break
    }
    case Group.guest:
      settle(family, work)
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
      trade = female ? 'Gesandte' : 'Gesandter'
      voice = female ? 'merchant_f' : 'merchant'
      craft = 'envoy'
      home = -1
      break
    case Group.gossip:
      settle(family, work)
      break
    case Group.neighbour:
      settle(family, work)
      break
    case Group.soldier: {
      const u = s.squads.find(u => u.id === owner)
      female = false
      voice = 'guard'
      foe = !!u && u.side !== land.side
      if (foe) voice = 'bandit_m'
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
    trait: group === Group.steward ? 'verlegt oft den Federkiel' : pick(traits[age], hash(h, 5)),
    kin:
      home >= 0 && group !== Group.steward && trade !== 'Mönch' ? relative(key, seed, land, home, female, age) : '',
    site: at,
    side,
    foe,
  }
}

const wants: Partial<Record<Kind, string>> = {
  mill: 'Wartet auf Korn.',
  bakery: 'Wartet auf Mehl.',
  smithy: 'Wartet auf Eisen.',
  mason: 'Wartet auf Bruchstein.',
  kiln: 'Wartet auf Holz.',
  smelter: 'Wartet auf Erz und Kohle.',
  armoury: 'Wartet auf Eisen.',
  powder: 'Wartet auf Kohle und Taler.',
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
      text: s.realm ? 'Hält nach einem Fluchtweg Ausschau.' : 'Prägt sich die Wege ein.',
    }
  if (group === Group.couple)
    return { text: p.female ? 'Sucht in der Menge ihre Mutter.' : 'Zupft an seinem Kragen.' }
  if (s.realm?.attack && s.realm.attack.arrives <= s.tick)
    return {
      text: group === Group.soldier ? 'Wartet auf den ersten Befehl.' : 'Sucht Deckung vor den Räubern.',
      action: { label: 'Zum Überfall', act: 'look-raid' },
    }
  if (group === Group.soldier) {
    const u = s.squads.find(u => u.id === ownerOf(p.key))
    if (u && u.hp < 60) return { text: 'Braucht einen frischen Verband.', action: follow }
    return {
      text: u?.path.length
        ? 'Hält Schritt mit dem Trupp.'
        : pick(
            [
              'Späht den Weg entlang.',
              'Lockert den Kinnriemen.',
              'Hat die Würfel noch in der Faust.',
              'Wartet auf die Ablösung.',
              'Trägt ein Band von daheim am Arm.',
            ],
            p.key % 97
          ),
      action: follow,
    }
  }
  if (group === Group.driver) return { text: 'Hört ein Rad quietschen.', action: follow }
  if (group === Group.pilgrim) return { text: 'Schont die wund gelaufene Ferse.', action: follow }
  const b = p.site >= 0 ? s.towns[p.side].buildings[p.site] : null
  const kind = b ? b.kind : ''
  if (own && b && group === Group.worker) {
    const visit = goTo[kind] ? { label: goTo[kind]!, act: 'folk:visit:' + p.site } : undefined
    if (b.phase === 'building' || b.phase === 'arriving')
      return { text: 'Hilft noch auf der Baustelle.', action: visit }
    if (!b.on) return { text: 'Die Arbeit ruht.', action: visit }
    if (stuck(b)) return { text: wants[kind as 'mill'] ?? 'Hier stockt die Arbeit.', action: visit }
  }
  if (own && borough?.short)
    return {
      text: 'Hat zu wenig zu essen.',
      action: { label: 'Zu den Vorräten', act: 'panel:ledger' },
    }
  if (own && borough?.cold)
    return { text: 'Friert auch im Haus.', action: { label: 'Zu den Vorräten', act: 'panel:ledger' } }
  if (s.realm?.feast) return { text: 'Würde gern noch einmal tanzen.', action: follow }
  if (own && b && group === Group.worker && length(b.path) > 17)
    return {
      text: 'Weiter Weg zum Vorrat. Ein Markt in der Nähe würde helfen.',
      action: { label: 'Zu Fuß begleiten', act: 'folk:follow' },
    }
  const heart = own ? s.realm?.favour?.mood : undefined
  if (heart === 'sore' && group !== Group.steward && hash(p.key % 1e6, 11) % 2)
    return {
      text: p.female ? 'Sieht weg, als Ihr grüßt.' : 'Lässt den Hut auf.',
      action: { label: 'Was den Leuten fehlt', act: 'panel:ledger' },
    }
  const day = Math.floor(s.tick / 3000)
  const h = hash(p.key % 1e6, day)
  if (own && town.residents >= town.homes && h % 3 === 0 && p.age !== 'child')
    return {
      text: 'Im Ort wird der Wohnraum knapp.',
      action: { label: 'Häuser bauen', act: 'panel:build' },
    }
  if (land.night > 0.6)
    return {
      text: pick(['Gähnt und reibt sich die Augen.', 'Tastet nach dem Hausschlüssel.'], h),
      action: follow,
    }
  const season = march ? seasonIndex(s, march) % 4 : 1
  const chatter = [
    ...(p.age === 'child'
      ? [
          'Will noch mal um die Murmeln spielen.',
          'Hat die Finger voller Teig.',
          'Soll längst zu Hause sein.',
          'Trägt eine Schnecke namens Hildebrand mit sich herum.',
        ]
      : p.age === 'old'
        ? [
            'Würde gern die Füße hochlegen.',
            'Hat von früher zu erzählen.',
            'Beschwert sich über die neue Mode.',
            'Will den Enkeln das Würfeln beibringen.',
          ]
        : [
            'Hat noch einen Splitter im Daumen.',
            'Fragt nach dem Weg zum Brunnen.',
            'Vermisst einen Schuh.',
            'Bräuchte einen freien Nachmittag.',
            'Hat eine Bitte an Euch.',
            'Schuldet der Nachbarin ein Huhn.',
            'Kriegt die zweite Strophe nicht zusammen.',
            'Legt Geld für eine Ziege beiseite.',
            'Hat einen Liebesbrief in der Tasche.',
            'Muss noch einen Schlüssel zurückbringen.',
            'Hat beim Kegeln den Krug gewonnen.',
            'Überlegt, wer den Käse angeschnitten hat.',
            'Streitet um eine Handbreit Land am Zaun.',
            'Würde gern einmal auf die Burg.',
            'Klopft sich den Staub vom Ärmel.',
          ]),
    ...(heart === 'fond' ? ['Erzählt daheim von Eurem Besuch.', 'Winkt Euch schon von Weitem zu.'] : []),
    ...(season === 3 ? ['Stopft Stroh in die Schuhe.'] : []),
    ...(season === 0 ? ['Hält Ausschau nach den ersten Schwalben.'] : []),
    ...(season === 2 ? ['Hat die Taschen voller Äpfel.'] : []),
  ]
  return {
    text: group === Group.steward ? 'Sucht die Liste mit Euren Aufträgen.' : pick(chatter, h >>> 3),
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
  if (!own && s.realm?.attack && s.realm.attack.arrives <= s.tick) set.add('raid')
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
