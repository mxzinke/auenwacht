import { steward } from './steward'
import { fold } from './folio'
import { landNames, offers } from './herald'
import { stories } from '../stories'
import { nameField, stronghold } from './names'
import { grades } from '../world/quality'
import { letterCard } from './post'
import { feudLetter } from './feud'
import { plotLetter } from './plots'
import { charterPage, lindenPage } from './lindenPages'
import { mastersDialog } from './works'
import { version } from '../../package.json'
import { mapView } from './cartography'
import { landTitle } from './lands'
import { temperSwitch } from './temper'
import qr from 'qrcode-generator'
import type { App } from '../app'
import { desktop, frameOf } from '../engine'
import { canExchange } from '../letters'
import { time } from '../state'
import { action, escape, iconBtn, svg, symbol, toggle, help as info, type Sign } from './icons'
import { books, canBind, SHELVES, summary } from '../chronicle'
import { portrait } from '../portraits'

const releases = 'https://github.com/mxzinke/auenwacht/releases/latest'
const modeNames = {
  realm: 'Das eigene Lehen',
  campaign: 'Die Grenzwacht',
  free: 'Freies Spiel',
  duel: 'Zweikampf',
  skirmish: 'Die Bannerwacht',
}
const button = (act: string, t: string, accent = false, icon?: Sign, disabled = false) =>
  action(act, t, (icon ? svg(icon) : '') + t, 'choice' + (accent ? ' primary' : ''), disabled, '')
const title = (t: string, prev: boolean | string = false, canClose = true) =>
  '<header class="dialog-top">' +
  (prev ? iconBtn('dialog:' + (prev === true ? 'menu' : prev), 'Zurück', 'back', 'tiny') : '') +
  '<h2>' +
  t +
  '</h2>' +
  (canClose ? iconBtn('dismiss', 'Schließen', 'close', 'tiny') : '') +
  '</header>'
function option(act: string, t: string, on: boolean) {
  return action(act, t, t, 'choice' + (on ? ' lit' : ''), false, '')
}
function mapChoice(a: App) {
  return (
    '<div class="maps">' +
    (['aue', 'forst'] as const)
      .map((l, i) =>
        action(
          'land:' + l,
          landNames[l],
          '<i class="map-image ' + l + '"></i><b>' + landNames[l] + '</b>',
          'map-option ' + (a.settings.startLand === l ? 'lit' : ''),
          false,
          i ? 'Weite Lichtungen und Waldflanken' : 'Eine Brücke und zwei Pässe'
        )
      )
      .join('') +
    '</div>'
  )
}
function library(a: App) {
  const list = books()
  const row = (i: number, caption: string) => {
    const page = summary(list[i], modeNames, landNames)
    if (!page) return ''
    if (i === a.doomed)
      return (
        '<div class="volume doomed"><b>' +
        escape(page.name) +
        ' löschen?</b>' +
        button('drop-book:-1', 'Behalten') +
        button('drop-book:' + i, 'Löschen', true, 'trash') +
        '</div>'
      )
    const view = portrait(page.id)
    return (
      '<div class="volume">' +
      action(
        'load:' + i,
        page.name + ' · ' + caption,
        (view ? '<img class="view" src="' + view + '" alt="">' : '<i class="view">' + svg('book') + '</i>') +
          '<span><b>' +
          escape(page.name) +
          '</b><small>' +
          escape((caption ? caption + ' · ' : '') + page.detail) +
          '</small></span>' +
          svg('right'),
        'item',
        false,
        page.stamp ? 'Geschrieben am ' + page.stamp : ''
      ) +
      iconBtn('copy-book:' + i, 'Abschrift mitnehmen · ' + page.name, 'download', 'copy-item') +
      (i === 1 ? '' : iconBtn('drop-book:' + i, 'Löschen · ' + page.name, 'trash', 'copy-item')) +
      '</div>'
    )
  }
  const pages =
    row(1, 'Zuletzt') +
    row(0, 'Festgehalten') +
    list
      .slice(2)
      .map((_, i) => row(i + 2, 'Früher'))
      .join('')
  const playing = !a.intro && !a.net
  return (
    title('Chroniken', !a.intro) +
    (pages
      ? '<div class="library">' + pages + '</div>'
      : '<p>Noch steht hier kein Buch. Eine Abschrift von einem anderen Gerät könnt Ihr gleich hier aufschlagen.</p>') +
    '<div class="row">' +
    button('read-book', 'Abschrift aufschlagen', !pages, 'book') +
    (playing ? button('copy-book:-1', 'Abschrift mitnehmen', false, 'download') : '') +
    '<input type="file" id="book-file" hidden></div>' +
    (playing
      ? '<div class="quiet-links">' +
        action('save', 'Diesen Stand festhalten', 'Diesen Stand festhalten', 'quiet', false, '') +
        (canBind
          ? action(
              'bind-book',
              a.ledger ? 'Mitschrift beenden' : 'Mitschrift führen',
              a.ledger ? 'Mitschrift beenden' : 'Mitschrift führen',
              'quiet',
              false,
              ''
            )
          : '') +
        '</div>'
      : '') +
    '<p class="fine">' +
    (a.ledger
      ? 'Der Schreiber führt „' + escape(a.ledger.name) + '“ mit, solange Ihr in dieser Partie bleibt.'
      : 'Der Schreiber sichert von allein und hebt die letzten ' +
        SHELVES +
        ' Partien auf. ' +
        (desktop
          ? 'Jede liegt auch als Datei bei den Daten des Spiels.'
          : 'Eine Abschrift gehört Euch und überdauert auch einen Umzug.')) +
    '</p>'
  )
}
function installation(a: App) {
  const e = a.edition
  let body: string
  if (e.installed) body = writ('Die Burg ist bezogen', '<p>Das Wappen ist bereits an Eurem Hof zu finden.</p>')
  else if (e.place === 'ipad') {
    body =
      writ(
        'Auenwacht auf dem iPad',
        '<p>Legt das Wappen auf den Home-Bildschirm. Fortan genügt eine Berührung, um in die Hirschmark zurückzukehren.</p>'
      ) +
      '<ol><li>Öffnet Auenwacht in <b>Safari</b>. Tippt auf <b class="share-mark">' +
      svg('share') +
      ' Teilen</b>.</li>' +
      '<li>Wählt nötigenfalls <b>Mehr anzeigen</b>, dann <b>Zum Home-Bildschirm</b>.</li>' +
      '<li>Lasst <b>Als Web-App öffnen</b> eingeschaltet, sofern Ihr die Wahl habt, und tippt auf <b>Hinzufügen</b>.</li></ol>' +
      '<p class="hint">Öffnet das Wappen einmal mit Zugang zum Netz. Beginnt dort Euren Feldzug oder nehmt eine Abschrift aus der Chronik mit.</p>'
  } else if (e.place === 'tablet') {
    body =
      writ(
        'Auenwacht für unterwegs',
        '<p>Holt das Wappen auf Eure Tafel. Dann betretet Ihr die Hirschmark mit einer Berührung.</p>'
      ) +
      (e.installRequest
        ? '<div class="row">' + button('edition:install', 'Wappen hinzufügen', true, 'home') + '</div>'
        : '<p>Öffnet die Auswahl neben der Anschrift und wählt <b>Zum Startbildschirm hinzufügen</b> oder <b>Installieren</b>.</p>') +
      '<p class="hint">Öffnet das Wappen einmal mit Zugang zum Netz. Danach könnt Ihr auch ohne Verbindung allein spielen.</p>'
  } else {
    const link = (asset: string, text: string, preferred: boolean) =>
      '<a class="choice' +
      (preferred ? ' primary' : '') +
      '" href="' +
      releases +
      '/download/' +
      asset +
      '" target="_blank" rel="noopener noreferrer">' +
      svg('download') +
      text +
      '</a>'
    const mac = link('Auenwacht-Mac.zip', 'Für Mac laden', e.place !== 'linux')
    const linux = link('Auenwacht-Linux-amd64.deb', 'Für Linux laden', e.place === 'linux')
    body =
      writ(
        'Die Ausgabe für daheim',
        '<p>Mit der eigenen Ausgabe könnt Ihr auch ohne Verbindung spielen. Für einen Zweikampf daheim genügen eine Anschrift und sechs Zeichen als Losung.</p>'
      ) +
      '<div class="row">' +
      (e.place === 'linux' ? linux + mac : mac + linux) +
      '</div>' +
      '<p class="hint"><b>Mac ab macOS 13</b> · Für Intel und Apple Silicon. Die Ausgabe trägt kein Siegel von Apple. Euer Mac kann ihr deshalb den Zutritt verwehren.</p>' +
      '<p class="hint"><b>Linux</b> · Für Debian und verwandte Ausgaben auf Rechnern von Intel und AMD.</p>' +
      '<p>Übertragt Eure Partie mit einer Abschrift aus der Chronik. Der Herold holt spätere Ausgaben selbst und wartet vor dem Einzug auf Euer Wort.</p>'
  }
  return title('Auf diesem Gerät', a.intro ? false : 'about') + body
}

function newEdition(a: App) {
  const e = a.edition
  if (e.applying)
    return title('Neue Ausgabe', false, false) + '<p>Die Chronik ist gesichert. Die neue Ausgabe hält Einzug …</p>'
  if (e.ready)
    return (
      title('Neue Ausgabe', 'about') +
      writ(
        'Eine neue Ausgabe',
        '<p>Die neue Ausgabe liegt bereit. Der Schreiber hält Eure Taten fest, bevor Ihr zurückkehrt.</p>'
      ) +
      (desktop
        ? '<p>Der Herold hat das Siegel geprüft. Beim Einzug kann Euer Rechner um Erlaubnis bitten.</p>'
        : '<p>Haltet nur dieses eine Fenster von Auenwacht offen. Ihr könnt auch alle Fenster schließen und später wiederkehren.</p>') +
      '<div class="row">' +
      button('dismiss', 'Später') +
      button('edition:adopt', 'Jetzt einziehen', true, 'home') +
      '</div>'
    )
  const info = e.checking
    ? 'Der Bote ist unterwegs …'
    : e.lastCheck === 'missed'
      ? 'Der Bote kehrte ohne Kunde zurück.'
      : 'Es liegt keine jüngere Ausgabe vor.'
  return (
    title('Der Herold', 'about') +
    writ('Kunde aus der Werkstatt', '<p>' + info + '</p>') +
    '<p>Bei Eurer Ankunft und von Zeit zu Zeit hält der Herold nach einer neuen Ausgabe Ausschau. Einen Zweikampf lässt er ungestört.</p>' +
    '<div class="row">' +
    button('dismiss', a.intro ? 'Zurück' : 'Zurück ins Land') +
    button('edition:check', 'Boten schicken', true, 'mark', e.checking) +
    '</div>'
  )
}

const styles = ['Schlicht', 'Fein', 'Prächtig', 'Königlich']
/** The game shows drastic violence and blood and is meant for grown-ups. */
export const MATURE = 'Auenwacht zeigt Kämpfe mit drastischer Gewalt und Blut und richtet sich an Erwachsene.'
const channels: [string, string][] = [
  ['song', 'Saitenspiel'],
  ['land', 'Welt'],
  ['voices', 'Stimmen'],
  ['signals', 'Kampf'],
]
function settings(a: App) {
  const s = a.settings
  const mix = s.mix as unknown as Record<string, number | undefined>
  return (
    title('Einstellungen', !a.intro) +
    '<h3>Bild</h3><div class="segments">' +
    ['auto', ...grades]
      .map((v, i) =>
        option('quality:' + v, i ? styles[i - 1] : 'Automatisch', i ? !s.auto && s.quality === v : s.auto)
      )
      .join('') +
    '</div>' +
    '<div class="spread">' +
    (s.auto ? '<b>' + styles[grades.indexOf(s.quality)] + '</b>' : '') +
    info(s.auto ? 'Der Maler richtet sich nach Eurem Gerät.' : 'Stockt das Bild, genügt oft eine Stufe weniger.') +
    (a.net
      ? ''
      : action(
          'probe',
          'Bild messen',
          svg('time') + ' Bild messen · ≈ 3 min',
          'choice',
          false,
          'Sichert die Partie und ermittelt die passende Stufe.'
        )) +
    '</div>' +
    toggle('blood', 'Blut', 'Blut, Wunden und abgeschlagene Glieder', s.blood) +
    '<p class="fine">' +
    MATURE +
    '</p>' +
    toggle('sound', 'Klang', '', s.sound) +
    '<div class="tuning' +
    (s.sound ? '' : ' off') +
    '">' +
    channels
      .filter(([key]) => mix[key] !== undefined)
      .map(
        ([key, label]) =>
          '<label><span>' +
          label +
          '</span><input aria-label="' +
          label +
          '" type="range" min="0" max="100" step="1" value="' +
          (key === 'song' && !s.music ? 0 : mix[key]) +
          '" data-tune="' +
          key +
          '" ' +
          (s.sound ? '' : 'disabled') +
          '></label>'
      )
      .join('') +
    '<div class="segments">' +
    option('ear:speakers', 'Lautsprecher', !s.phones) +
    option('ear:phones', 'Kopfhörer', s.phones) +
    '</div></div><h3>Bedienung</h3>' +
    (a.net ? '' : temperSwitch(a)) +
    toggle('tips', 'Hinweise', 'Der Vogt nennt Euch den nächsten Schritt.', s.tips) +
    (a.world && 'calm' in a.world
      ? toggle('calm', 'Ruhige Bewegung', 'Trupps schwanken und schwenken weniger.', s.calm)
      : '') +
    (frameOf.possible ? toggle('full', 'Vollbild', '', frameOf.shown) : '')
  )
}
const entry = (act: string, sign: Sign, label: string, note = '') =>
  action(
    act,
    label,
    svg(sign) + '<span><b>' + label + '</b>' + (note ? '<small>' + note + '</small>' : '') + '</span>',
    'entry',
    false,
    ''
  )
const clock = (at: number) => {
  const d = new Date(at)
  const today = d.toDateString() === new Date().toDateString()
  return today
    ? d.toLocaleTimeString('de-DE', { hour: '2-digit', minute: '2-digit' }) + ' Uhr'
    : d.toLocaleDateString('de-DE', { day: 'numeric', month: 'short' })
}
function menu(a: App) {
  const named = !a.intro && (!a.net || a.status === 'playing')
  return (
    '<header class="menu-top"><img src="./crest.svg" alt=""><h2>' +
    (named ? escape(stronghold(a.state, a.side, a.nearbyCastle)) : 'Auenwacht') +
    '</h2>' +
    (named && a.state.realm ? '<small>' + landTitle(a) + '</small>' : '') +
    (named ? action('rename:' + a.nearbyCastle, 'Name ändern', 'Umbenennen', 'quiet', false, '') : '') +
    iconBtn('dismiss', 'Schließen', 'close', 'tiny') +
    '</header><nav class="entries">' +
    entry('dismiss', 'play', a.intro ? 'Zurück' : 'Weiterspielen') +
    (a.net
      ? entry('dialog:match', 'people', 'Zum Zweikampf')
      : entry('dialog:new', 'mark', 'Neue Partie') +
        entry('dialog:lan', 'people', 'Zu zweit') +
        entry('dialog:restore', 'book', 'Chroniken')) +
    (named && !a.net && !desktop
      ? entry(
          'copy-book:-1',
          'download',
          'Als Datei sichern',
          a.ledger ? 'Läuft mit' : a.copiedAt ? 'Zuletzt ' + clock(a.copiedAt) : 'Noch keine Datei'
        )
      : '') +
    (named && !a.net ? entry('hide', 'eye', 'Nur zuschauen', '') : '') +
    entry('dialog:view', 'menu', 'Einstellungen') +
    (a.edition.ready && !a.net ? entry('dialog:herald', 'spark', 'Neue Ausgabe', 'Liegt bereit') : '') +
    entry('dialog:about', 'info', 'Über das Spiel') +
    (desktop ? entry('quit', 'leave', 'Spiel beenden') : '') +
    '</nav><p class="fine">' +
    (a.net
      ? 'Der Zweikampf geht derweil weiter.'
      : a.savedAt
        ? 'Gesichert · ' + clock(a.savedAt)
        : 'Automatische Sicherung') +
    '</p>'
  )
}
const licences = {
  Auenwacht: 'Auenwacht',
  Three: 'Three.js',
  Rust: 'Rust',
  Electron: 'Electron',
  QRCodeGenerator: 'QR Code Generator',
  Alegreya: 'Alegreya',
  Cinzel: 'Cinzel',
  SourceSans3: 'Source Sans 3',
  Klang: 'Klänge und Stimmen',
}
function about(a: App) {
  const e = a.edition,
    local = !a.net && !a.room
  return (
    title('Über das Spiel', true) +
    '<nav class="entries">' +
    entry('dialog:help', 'help', 'Rat des Burgvogts', 'Alle Handgriffe') +
    (local && e.suggest ? entry('dialog:install', 'download', offers[e.suggest][0], offers[e.suggest][1]) : '') +
    (local
      ? entry(
          'dialog:herald',
          e.ready ? 'spark' : 'mark',
          e.ready ? 'Neue Ausgabe' : 'Nach Neuem fragen',
          e.ready ? 'Liegt bereit' : ''
        )
      : '') +
    '<details class="entry"><summary>' +
    svg('tablet') +
    '<span><b>Lizenzen</b></span></summary><div>' +
    Object.entries(licences)
      .map(([file, name]) => '<a href="./licenses/' + file + '.txt" target="_blank" rel="noopener">' + name + '</a>')
      .join('') +
    '</div></details></nav><p class="fine">Auenwacht ' +
    version +
    '</p>'
  )
}
function fresh(a: App) {
  const tale = (act: string, name: string, note: string, picture: number) =>
    action(act, name, symbol(picture) + '<span><b>' + name + '</b></span>' + svg('right'), 'item', false, note)
  return (
    title('Neue Partie', !a.intro) +
    '<div class="scenarios main-story">' +
    tale(
      'start:realm',
      'Das eigene Lehen',
      'Ein Wohnturm, die weite Hirschmark und so viel Zeit, wie Ihr wollt.',
      12
    ) +
    '</div><h3>Chroniken</h3><div class="scenarios">' +
    stories.map((s, i) => tale('excerpt:' + i, s.name, s.short, i ? 13 : 2)).join('') +
    '</div><h3>Tal</h3>' +
    mapChoice(a) +
    '<div class="scenarios">' +
    tale(
      'start:campaign',
      'Die Grenzwacht',
      'Schließt einen Pakt, haltet drei Angriffen stand oder nehmt die Gegenburg.',
      11
    ) +
    tale('start:skirmish', 'Die Bannerwacht', 'Streitet mit dem Vogt von Rotenfels um drei Banner.', 7) +
    tale('start:free', 'Freies Spiel', 'Volle Speicher, kein Feind. Nur Euer eigenes Horn ruft zur Schlacht.', 8) +
    '</div><p class="fine">Bisherige Partie → Chroniken</p>'
  )
}

function writ(heading: string, body: string, seal = true, sender = 'Hirschfels') {
  return (
    '<article class="writ"><h3>' +
    heading +
    '</h3>' +
    body +
    (seal
      ? '<footer><span>Gegeben zu ' + escape(sender) + '</span><i class="seal" aria-hidden="true"></i></footer>'
      : '') +
    '</article>'
  )
}

function help(a: App) {
  return (
    title('Rat des Burgvogts', a.intro ? false : 'about') +
    writ(
      steward() + 'An die Herrschaft von ' + escape(a.homeName),
      a.state.realm
        ? '<p>Mein Rat? Erst ein Forsthaus am Waldrand. Von schöner Aussicht allein wird kein Balken gerade.</p>'
        : a.state.mode === 'campaign'
          ? '<p>Am Tor steht die Wache, doch der Schmied fehlt uns noch. Weist ihm die Wiese östlich der Burg zu. Gebt ihm Eisen und Eichenholz für die ersten Schilde.</p><p>In der Grenzwacht bleiben uns vier Minuten, bis der Vogt von Rotenfels seine Schar entsendet.</p>'
          : a.state.mode === 'free'
            ? '<p>Baut in Frieden. Wollt Ihr Euch im Kampf erproben, so stoßt bei der Wache ins Horn.</p>'
            : a.state.banners
              ? '<p>Haltet mit Eurer Wache zwei der drei Banner. Eure Zeit zählt, solange Ihr die Mehrheit haltet. Ihr könnt auch das feindliche Tor brechen.</p>'
              : '<p>Schützt Euer Tor und erobert die Gegenburg. Ein Rammbock bricht Stein, braucht aber Geleit.</p>',
      true,
      a.homeName
    ) +
    '<div class="guide">' +
    fold(
      'input',
      'Handgriffe',
      '<p>Symbole mit der Maus überfahren oder lange drücken. Ein Tipp auf das Fragezeichen erklärt die Tafel.</p><dl><dt>Über das Land</dt><dd>Ziehen oder W A S D</dd><dt>Blick wenden</dt><dd>Q und E, rechte Maustaste ziehen oder zwei Finger drehen</dd><dt>Blick neigen</dt><dd>Windrose auf und ab ziehen oder Bild auf und Bild ab</dd><dt>Nach Norden</dt><dd>Windrose antippen oder N</dd><dt>Näher heran</dt><dd>Rad oder zwei Finger</dd><dt>Mit der Schar ziehen</dt><dd>Trupp wählen und F drücken. F erneut oder ziehen, um den Blick zu lösen.</dd><dt>Mehrere Trupps</dt><dd>Wache und Schar bilden oder Umschalt und wählen</dd><dt>Schar einteilen</dt><dd>Umschalt und 7, 8 oder 9</dd><dt>Schar rufen</dt><dd>7, 8 oder 9</dd><dt>Weiteres Ziel</dt><dd>Marschweg verlängern oder Umschalt und rechte Taste</dd><dt>Bauplan drehen</dt><dd>R</dd><dt>Weiterbauen</dt><dd>Umschalt halten</dd><dt>Bauen, Volk, Wache, Hof, Karte</dt><dd>1 bis 5</dd><dt>Alle zur Wacht</dt><dd>G</dd><dt>Zeit anhalten</dt><dd>Leertaste · nur allein</dd><dt>Zum Burghof</dt><dd>Pos1</dd><dt>Zurück</dt><dd>Esc oder rechte Taste</dd><dt>Freie Sicht</dt><dd>H</dd></dl>',
      'menu'
    ) +
    fold(
      'building',
      'Bauen & Versorgung',
      '<h3>Vom Korn zum Laib</h3><p>Die Bauern bringen Korn, der Müller mahlt Mehl, die Backstube liefert Brot. Am Ufer bringen die Fischer Speise ohne Umweg. Wählt ein Haus, um den Weg seiner Träger zu sehen. Pflaster spart Zeit. Bei einer Erzader lohnt sich eine Mine.</p><h3>Vom Baugrund</h3><p>Weist dem Bauherrn mit dem Finger eine Stelle zu. Vor dem ersten Spatenstich zeigt er Euch Haus und Weg. Dreht den Bauplan mit dem runden Pfeil oder mit R. Tippt auf „Bauen“ oder noch einmal auf denselben Grund.</p><h3>Von Mauern und Toren</h3><p>Zieht die Mauer von einem Pfosten zum nächsten. Wählt das Torhaus, setzt das Tor und führt die Mauer am selben Pfosten weiter. Wählt ein Mauerstück, um ein Tor einzusetzen oder es auszubessern. Der Schmied liefert das Fallgitter. Eure Träger dürfen auch bei geschlossenem Tor zum Markt.</p>',
      'hammer'
    ) +
    fold(
      'fighting',
      'Wache',
      '<h3>Vom Schmied</h3><p>Wählt einen Trupp, dann Schild oder Kettenhemd. Schilde fangen Pfeile ab, Kettenhemden mildern jeden Treffer und machen den Marsch mühsamer. Liegt schon ein Stück auf dem Amboss, könnt Ihr es einem Trupp zuteilen.</p><h3>Von Speeren und Bögen</h3><p>Ruft Eure Wache. Ein Wink mit der rechten Taste oder ein Fingertipp schickt sie an ihr Ziel. Weist Eurer Schar einen Gegner, ein Tor oder eine Werkstatt als Ziel. Schützen sehen vom Hügel weiter. Im Wald bieten die Bäume Deckung.</p><p>Auf Wache fangen Speerträger Feinde binnen sechseinhalb Schritt ab. Mit „Halten“ bleiben sie an Ort und Stelle. Beim Wechsel der Schlachtordnung ruhen die Waffen kurz. Ein Überfall bringt bis zu sechs Waren und legt die Arbeit für 45 Sekunden lahm.</p><h3>Auf den Zinnen</h3><p>Wählt einen fertigen Wachturm oder den ausgebauten Wehrgang und ruft die Bogenschützen hinauf. Ein Trupp findet Deckung und schießt drei Schritt weiter. Fällt der Turm, sind die Männer verwundet. Ein neuer Marschbefehl ruft sie ins Feld zurück.</p>' +
        (a.state.realm
          ? ''
          : '<h3>Die Bannerwacht</h3><p>Haltet zwei der drei Banner für insgesamt zwei Minuten. Speere und Bögen brauchen acht ungestörte Sekunden, um ein Banner zu hissen. Umkämpfte Banner zählen für niemanden. Auch das Tor der Gegenburg bringt den Sieg.</p>'),
      'shield'
    ) +
    (a.state.realm
      ? fold(
          'realm',
          'Hirschmark & Hof',
          '<h3>Über die Hirschmark</h3><p>Die Karte zeigt Euch Sterne. Wählt einen davon und entsendet die Wache, um den Ort zu erkunden. An einer Ruine könnt Ihr eine weitere Burg gründen. Gebt jeder Burg unter „Burg“ ihren eigenen Namen.</p><h3>Vom Hof und von den Häusern</h3><p>Am Hof liegen Eure Briefe. Was eilt, kommt mit rotem Siegel an den Rand des Tisches. Erfüllt Bitten, rettet Dörfer und schließt Bündnisse. Wo Ihr nicht selbst entscheiden wollt, entscheidet der Vogt. Baut den Wohnturm zum Palas aus, damit der Saal ein Hochzeitsfest aufnehmen kann.</p><h3>Vom Herzen des Volkes</h3><p>Das Herz neben den Vorräten zeigt, wie die Leute von Euch denken. Volle Teller, warme Stuben, sichere Wege und gerechte Urteile öffnen es. Dann ziehen Familien rascher zu, und die Arbeit geht leichter von der Hand. Unter „Volk“ erfahrt Ihr die Gründe.</p><h3>Vom Ritter zum Fürsten</h3><p>Am Hof steht unter „Rat“, was zum nächsten Titel fehlt. Einen Titel nimmt Euch niemand wieder ab.</p><h3>Vom Erz zum Schwert</h3><p>Der Steinmetz haut Quader. Ein Bergwerk an einer Ader fördert Eisen-, Kupfer- oder Silbererz, der Köhler brennt Kohle, die Schmelzhütte macht Metall daraus. Wählt eine Werkstatt, um ihr Werk festzulegen. Sonst entscheidet der Meister nach dem Lager.</p><h3>Vom Baumeister</h3><p>Kirche, Münster und Burgausbau brauchen einen Baumeister. Er nimmt Handgeld und alle zwei Minuten Lohn und holt jeden Abschnitt erst aus dem Lager, wenn er beginnt. Fehlt etwas, ruht der Bau. Mitten im Bau wechselt man ihn nicht.</p><h3>Von Fehden</h3><p>Ein Fehdebrief nennt Tag, Forderung und Heer. Zahlt Ihr, ist Ruhe bis zum nächsten Brief. Sonst lagert das Heer sichtbar an der Straße und lässt sich dort stellen, ehe es marschiert. Beim ersten Mal führt der Vogt die Wache vor, danach steht Ihr selbst am Tor. Wer oft genug verliert, schwört Urfehde.</p><h3>Von Sold und Drill</h3><p>Alle zwei Minuten will die Wache Sold. Bleibt er aus, kämpft sie schlechter, und beim zweiten Mal zieht ein Trupp ab. Auf dem Übungsplatz lernt jeder Trupp eine Schule. Über dem Tor hilft ein Pechkessel, jeder Guss kostet ein Pech.</p>',
          'crown'
        )
      : '') +
    '</div>' +
    '<div class="row">' +
    button('dismiss', a.intro ? 'Zurück' : a.state.realm ? 'Ins Land' : 'Ins Tal', true, 'check') +
    '</div>'
  )
}

function homeLink() {
  return (
    '<div class="row"><a class="choice" href="' +
    releases +
    '" target="_blank" rel="noopener noreferrer">Auenwacht für daheim holen ' +
    svg('arrow') +
    '</a></div>'
  )
}

function receiveLetter(a: App, reply: boolean) {
  const name = reply ? 'Antwort' : 'Einladung'
  const submit = reply ? 'Antwort lesen' : 'Antwort verfassen'
  return (
    '<form id="letter-form"><label class="paper-slot"><input id="letter-text" type="text" autocomplete="off" spellcheck="false" maxlength="16384" aria-label="' +
    name +
    '" required placeholder="Hier die ' +
    name +
    ' einfügen"><span>Der Brief liegt bereit</span></label>' +
    '<input type="file" id="letter-file" accept=".txt,text/plain" hidden><div class="row">' +
    button('brief:open', 'Brief holen', false, 'book', a.writing) +
    '<button type="submit" class="choice primary" ' +
    (a.writing ? 'disabled' : '') +
    '>' +
    (a.writing ? 'Die Feder kratzt …' : submit) +
    '</button></div></form>'
  )
}

function letters(a: App) {
  const l = a.letter
  if (!l)
    return (
      title('Einladung lesen') +
      writ(
        'An die Wache von Rotenfels',
        '<p>Nehmt nur eine Einladung an, die Euch ein vertrauter Burgherr überbracht hat.</p>'
      ) +
      '<p>Fügt die Abschrift ein und verfasst Eure Antwort. Habt Ihr den ganzen Brief erhalten, wählt <b>Brief holen</b>.</p>' +
      receiveLetter(a, false) +
      '<div class="row">' +
      button('dialog:lan', 'Zurück') +
      '</div>'
    )
  if (l.failed)
    return (
      title('Der Bote kehrt um') +
      writ(
        'Kein Weg zur Gegenburg',
        '<p>Prüft, ob Ihr denselben Zugang daheim nutzt. Bleiben die Tore zu, wählt den Zweikampf mit Losung.</p>'
      ) +
      '<div class="row">' +
      button('dialog:lan', 'Zum Zweikampf', true) +
      '</div>' +
      homeLink()
    )
  const { land, truce, banners } = l.rules
  const heading = title(l.side ? 'Antwort von Rotenfels' : 'Einladung aus Hirschfels')
  const letter = writ(
    banners ? 'Die Bannerwacht' : 'Das Burgduell',
    '<p>Wir treffen uns ' +
      (land === 'forst' ? 'im Königsforst' : 'in der Flussaue') +
      '. ' +
      (truce
        ? 'Der Burgfrieden währt ' + (truce === 60 ? 'eine Minute.' : truce / 60 + ' Minuten.')
        : 'Die Wache darf sogleich ausrücken.') +
      ' ' +
      (banners
        ? 'Haltet zwei Banner für insgesamt zwei Minuten oder brecht das feindliche Tor.'
        : 'Wer das gegnerische Tor bricht, gewinnt.') +
      '</p>',
    true,
    l.side ? 'Rotenfels' : 'Hirschfels'
  )
  if (l.sent) return heading + letter + '<p class="fine">Die Wache wartet auf Rotenfels …</p>'
  return (
    heading +
    letter +
    '<p>' +
    (l.side
      ? 'Sendet dem Gastgeber Eure Antwort. Lasst diese Tafel offen, bis die Banner wehen.'
      : 'Sendet Eurem Gast die Einladung. Er wählt unter <b>Zu zweit</b> den Eintrag <b>Einladung lesen</b>. Lasst diese Tafel offen.') +
    '</p><div class="row">' +
    button('brief:copy', 'Abschrift nehmen', true, 'book') +
    button('brief:save', 'Brief mitnehmen') +
    (typeof navigator.share === 'function' ? button('brief:share', 'Teilen') : '') +
    '</div>' +
    '<p class="hint">Gebt die Abschrift in einer Nachricht weiter oder überbringt den ganzen Brief.</p>' +
    (l.side
      ? '<p class="fine">Der Herold wartet auf Hirschfels …</p>'
      : '<h3>Antwort des Gastes</h3>' + receiveLetter(a, true))
  )
}

function lan(a: App) {
  const heading = title('Zu zweit', !a.intro)
  if (a.room)
    return (
      heading +
      writ(
        'Am Tor von Rotenfels',
        '<p>Ihr tragt eine Einladung bei Euch. Nennt dem Torwächter die Losung des Gastgebers.</p>'
      ) +
      '<div class="row">' +
      button(a.ticket ? 'dialog:gate' : 'dialog:join', 'Zum Tor', true) +
      '</div>'
    )
  if (!desktop && a.modal !== 'invite') {
    return (
      heading +
      (canExchange()
        ? writ(
            'Zwei Burgen, zwei Briefe',
            '<p>Spielt Ihr beide daheim am selben Anschluss? Schickt einander Einladung und Antwort. Sobald die Antwort eintrifft, rückt die Wache aus.</p>'
          ) +
          '<div class="row">' +
          button('dialog:invite', 'Gast einladen', true, 'people') +
          button('dialog:answer', 'Einladung lesen', false, 'book') +
          '</div><p class="hint">Gebt die Briefe nur einander. Schließt Ihr das Tal, endet auch der Zweikampf.</p>'
        : '') +
      '<h3>Mit kurzer Losung</h3><p>In der Fassung für daheim genügt <b>Zu zweit</b> und <b>Gast einladen</b>. Der Gast folgt der Anschrift und nennt die Losung. So kann er auch nach einer Unterbrechung zurückkehren.</p>' +
      homeLink()
    )
  }
  return (
    heading +
    '<h3>Schauplatz</h3>' +
    mapChoice(a) +
    '<h3>Worum streitet Ihr?</h3>' +
    '<div class="row">' +
    option('rules:castle', 'Burgduell', !a.settings.banners) +
    option('rules:banner', 'Bannerwacht', a.settings.banners) +
    '</div>' +
    '<p class="hint">' +
    (a.settings.banners
      ? 'Haltet zwei von drei Bannern für insgesamt zwei Minuten oder brecht das feindliche Tor.'
      : 'Wer das gegnerische Burgtor bricht, gewinnt.') +
    '</p>' +
    '<h3>Burgfrieden zu Beginn</h3>' +
    '<div class="row">' +
    [0, 60, 180, 300]
      .map(v => option('truce:' + v, v ? v / 60 + ' Min.' : 'Keiner', a.settings.truce === v))
      .join('') +
    '</div>' +
    (desktop
      ? '<p class="hint">Spielt im vertrauten Kreis daheim. Wer Euren Zugang teilt, kann die Botschaften mitlesen. Der Schreiber behält Euer bisheriges Werk im Buch.</p>'
      : '<p class="hint">Schreibt dem Gast eine Einladung. Lasst das Tal offen, während Ihr die Antwort einholt.</p>') +
    '<div class="row">' +
    (desktop
      ? button('host', 'Gast einladen', true, 'people')
      : button('dialog:lan', 'Zurück') +
        button('brief:write', a.writing ? 'Die Feder kratzt …' : 'Brief verfassen', true, 'book', a.writing)) +
    '</div>'
  )
}

const seals = new Map<string, string>()
function seal(text: string) {
  if (!seals.has(text)) {
    const q = qr(0, 'M')
    q.addData(text)
    q.make()
    seals.set(text, q.createSvgTag({ cellSize: 4, margin: 16, scalable: true }))
  }
  return seals.get(text)!
}
/** The guest's camera opens the game's https page with the way here in the
 * fragment. The mark is the invitation itself. Typed, the short address and
 * the code lead to the same page. */
function gateway(link: string, urls: string[]) {
  const short = urls.map(u => u.replace(/^http:\/\//, '').replace(/\/$/, ''))
  return (
    '<div class="address"><span class="cipher wide" aria-hidden="true" data-link="' +
    escape(link) +
    '">' +
    seal(link) +
    '</span><span>Mit der Kamera öffnen oder tippen<b>' +
    short.map(escape).join('<br>') +
    '</b></span></div>'
  )
}

function match(a: App) {
  const host = a.net?.host,
    waiting = a.status === 'waiting'
  let html = title(waiting ? 'Einladungsbrief' : a.state.banners ? 'Die Bannerwacht' : 'Das Burgduell')
  html +=
    '<p class="fine">' +
    (a.side ? 'Rot · ' : 'Blau · ') +
    escape(a.homeName) +
    ' · ' +
    landNames[a.state.land] +
    ' · ' +
    time(a.state.tick) +
    '</p>'
  if (a.net?.direct && a.status !== 'playing') {
    return (
      html +
      writ(
        a.status === 'closed' ? 'Die Tore sind geschlossen' : 'Die Wache wartet',
        a.status === 'closed'
          ? '<p>Die Burgen erreichen einander nicht mehr. Ruft zu einem neuen Zweikampf. Eure Chronik bleibt Euch erhalten.</p>'
          : '<p>Die Waffen ruhen, bis die Boten wieder beide Burgen erreichen.</p>'
      ) +
      '<div class="row">' +
      (a.status === 'closed'
        ? button('leave', 'Zur eigenen Burg', true)
        : button('dismiss', 'Zur Karte', true) + button('dialog:exit', 'Verlassen')) +
      '</div>'
    )
  }
  if (host && (waiting || a.status === 'paused'))
    html += writ(
      'An den Gast von ' + escape(stronghold(a.state, 1)),
      host.link
        ? gateway(host.link, host.urls) +
            '<p class="password">Die Losung lautet <b>' +
            escape(host.code) +
            '</b></p>' +
            '<div class="row">' +
            button('link:copy', 'Link abschreiben', false, 'book') +
            '</div>'
        : '<p>Der Bote findet keinen Weg. Prüft, ob Ihr beide daheim denselben Zugang nutzt. Öffnet die Burg dann aufs Neue.</p>',
      true,
      a.homeName
    )
  else if (waiting)
    html += writ(
      'Die Wacht erwartet Euch',
      '<p>Die Einladung nennt Anschrift und Losung für Euren Gast. Behaltet den eigenen Brief für Euch.</p>'
    )
  if (a.status === 'paused') {
    html +=
      '<p>Die Gegenburg schweigt. Kehrt die Gegenseite zurück, geht der Streit weiter. Nach zwei Minuten Wartezeit könnt Ihr den Sieg beanspruchen.</p>'
    if (a.claimIn !== null)
      html +=
        '<div class="row">' +
        button(
          'claim',
          a.claimIn ? 'Wartezeit · ' + time(10 * a.claimIn) : 'Sieg beanspruchen',
          true,
          undefined,
          a.claimIn > 0
        ) +
        '</div>'
  } else if (a.status === 'disconnected')
    html += a.stranded
      ? '<p>Der Gastgeber antwortet nicht mehr. Hat er seine Burg geschlossen, ist der Zweikampf vorbei.</p>'
      : '<p>Der Bote hat die Gegenburg noch nicht erreicht. Er versucht es erneut.</p>'
  else if (!waiting)
    html +=
      '<p>' +
      (a.state.banners
        ? 'Haltet zwei Banner für insgesamt zwei Minuten oder brecht das feindliche Tor.'
        : 'Brecht das Tor der Gegenburg.') +
      ' Bleibt ein Burgherr fünf Sekunden aus, ruht der Streit.</p>'
  return (
    html +
    '<div class="row">' +
    button('dismiss', 'Zur Karte', true) +
    (a.status === 'playing' || a.status === 'paused' ? button('surrender', 'Aufgeben') : '') +
    (host || waiting || a.status === 'disconnected'
      ? button('dialog:exit', host ? 'Burg schließen' : 'Verlassen')
      : '') +
    '</div>'
  )
}
function finish(a: App) {
  const s = a.state,
    won = s.winner === a.side,
    draw = s.winner === 2
  const story: Record<string, string> = {
    absence: won
      ? 'Die Gegenburg blieb zwei Minuten ohne Antwort. Der Rat spricht Euch den Sieg zu.'
      : 'Der Rat hat Eurem Widersacher in Eurer Abwesenheit den Sieg zugesprochen.',
    draw: 'Beide Tore fielen im selben Augenblick. Die Häuser schließen Frieden.',
    surrender: won ? 'Die Gegenburg hat die Waffen gestreckt.' : 'Ihr habt die Waffen gestreckt.',
    pact: 'Drei Siegel bekräftigen den Handelspakt. Das Tal ist frei vom Zoll.',
    castle: won
      ? 'Das Tor der Gegenburg ist gefallen. Eure Banner wehen über dem Tal.'
      : 'Euer Burgtor ist gefallen. Die Wache zieht sich zurück.',
    banners: won
      ? 'Eure Wache hielt die Banner. Der Rat vertraut Euch die Pässe an.'
      : 'Die Banner der Gegenburg beherrschen das Tal.',
    defense: 'Die dritte Schar ist geschlagen. Euer Tor hat standgehalten.',
  }
  return (
    title(draw ? 'Unentschieden' : won ? 'Sieg' : 'Niederlage', false, false) +
    writ(
      steward(draw ? 'calm' : won ? 'pleased' : 'sad') + 'Der Herold verkündet',
      '<p>' + escape(story[s.ending]) + '</p>'
    ) +
    '<p class="fine">' +
    modeNames[s.mode] +
    ' · ' +
    landNames[s.land] +
    ' · ' +
    time(s.tick) +
    '</p>' +
    '<div class="row">' +
    (a.net
      ? button('leave', a.net.host ? 'Burg schließen' : 'Verlassen', true)
      : button('continue', 'In Frieden weiterbauen', true) + button('dialog:new', 'Neue Partie')) +
    '</div>'
  )
}
export function dialog(a: App) {
  switch (a.modal) {
    case 'map':
      return mapView(a)
    case 'install':
      return installation(a)
    case 'herald':
      return newEdition(a)
    case 'menu':
      return menu(a)
    case 'view':
      return settings(a)
    case 'about':
      return about(a)
    case 'post':
      return letterCard(a)
    case 'feud':
      return feudLetter(a)
    case 'plot':
      return plotLetter(a)
    case 'linden':
      return lindenPage(a)
    case 'charter':
      return charterPage(a)
    case 'masters':
      return mastersDialog(a)
    case 'new':
      return fresh(a)
    case 'help':
      return help(a)
    case 'name':
      return (
        title('Der Name Eurer Burg') +
        '<form id="name-form"><p>' +
        (a.nameSite
          ? 'Der Kartenschreiber wartet auf den Namen Eurer neuen Burg.'
          : 'So heißt Eure Stammburg auf dem Wappen und in der Chronik.') +
        '</p>' +
        nameField(stronghold(a.state, a.side, a.nameSite)) +
        '<p class="fine">Bis zu 22 Buchstaben. Der runde Pfeil bringt Euch einen Vorschlag.</p><div class="row wide">' +
        button('dismiss', 'Zurück') +
        '<button type="submit" class="choice primary">Namen besiegeln</button></div></form>'
      )
    case 'story': {
      const s = stories[a.story]
      return (
        title(s.name) +
        writ('Aus der Chronik von Hirschfels', '<p>' + s.letter + '</p>', true, s.place) +
        '<p>' +
        s.aim +
        '</p><div class="row wide">' +
        button('story', s.begin, true, 'book') +
        button('dismiss', 'Zurück') +
        '</div>' +
        '<p class="fine">' +
        (a.intro && !a.hasChronicle
          ? 'Ihr beginnt mitten in einer Partie. Wer mit einem Wohnturm anfangen möchte, wählt „Zurück“.'
          : 'Der Schreiber legt Eure bisherige Partie zu den Chroniken. Dort findet Ihr sie wieder.') +
        '</p>'
      )
    }
    case 'restore':
      return library(a)
    case 'parting':
      return (
        title('Nehmt die Chronik mit') +
        '<p>Der Browser bewahrt sie auf, bis jemand ihn aufräumt. Als Datei gehört sie Euch.</p><div class="row wide">' +
        button('copy-book:-1', 'Als Datei sichern', true, 'download') +
        (canBind ? button('bind-book', 'Laufend mitschreiben', false, 'book') : '') +
        button('dismiss', 'Weiterspielen') +
        '</div>'
      )
    case 'answer':
    case 'exchange':
      return letters(a)
    case 'invite':
    case 'lan':
      return lan(a)
    case 'match':
      return a.net ? match(a) : lan(a)
    case 'join':
      return (
        title('Am Tor von Rotenfels', false, false) +
        writ(
          'Der Torwächter fragt',
          '<p>Wie lautet die Losung? Sechs Zeichen stehen im Brief des Gastgebers.</p>',
          false
        ) +
        '<form id="join-form"><input id="join-code" autocomplete="off" autocapitalize="characters" maxlength="6" minlength="6" aria-label="Losung" required placeholder="ABC234"><div class="row wide"><button class="choice primary" type="submit">Eintritt erbitten ' +
        svg('arrow') +
        '</button></div></form><div class="row">' +
        button('dismiss', 'Alleine spielen') +
        '</div>'
      )
    case 'gate':
      return (
        title('Am Tor von Rotenfels', false, false) +
        writ('Der Bote kehrt um', '<p>' + escape(a.gateError) + '</p>', false) +
        '<div class="row">' +
        (a.ticket ? button('gate:retry', 'Erneut versuchen', true) : '') +
        button('gate:home', 'Alleine spielen', !a.ticket) +
        '</div>'
      )
    case 'finish':
      return finish(a)
    case 'surrender':
      return (
        title('Aufgeben?') +
        '<p>Die Gegenburg gewinnt den Zweikampf.</p><div class="row">' +
        button('dismiss', 'Abbrechen') +
        button('confirm-surrender', 'Aufgeben', true) +
        '</div>'
      )
    case 'exit':
      return !a.net?.host && !a.net?.direct
        ? title('Burg verlassen?') +
            (a.net?.gated
              ? '<p>Mit dem Einladungsbrief könnt Ihr zurückkehren, solange die Tore offen stehen.</p><div class="row">'
              : '<p>Mit der Losung könnt Ihr zurückkehren, solange die Tore offen stehen.</p><div class="row">') +
            button('dismiss', 'Zurück') +
            button('leave', 'Verlassen', true) +
            '</div>'
        : title('Burg schließen?') +
            '<p>Damit endet der Zweikampf für beide Seiten. Kein Schreiber hält ihn fest.</p><div class="row">' +
            button('dismiss', 'Zurück') +
            button('leave', 'Schließen', true) +
            '</div>'
    case 'farewell':
      return (
        title('Die Familie ziehen lassen?') +
        '<p>Das Haus bleibt stehen. Drei Plätze werden frei. Die Mittel für den Einzug und die begonnene Arbeit erhaltet Ihr nicht zurück.</p><div class="row">' +
        button('dismiss', 'Behalten') +
        button('confirm-farewell', 'Ziehen lassen', true) +
        '</div>'
      )
    case 'raze': {
      const sel = a.selected
      return (
        title('Ganzen Zug abtragen?') +
        '<p>Alle verbundenen Abschnitte und Tore kommen weg. Die Hälfte des Materials kehrt zurück, bei beschädigten Stücken weniger.</p><div class="row">' +
        button('dismiss', 'Stehen lassen') +
        (sel?.type === 'wall' ? button('raze:' + sel.id, 'Abtragen', true) : '') +
        '</div>'
      )
    }
    case 'erase':
      return (
        title('Gebäude abreißen?') +
        '<p>Die Bauleute bergen die Hälfte des Holzes und der Steine. Der Platz wird sofort frei.</p><div class="row">' +
        button('dismiss', 'Abbrechen') +
        button('confirm-erase', 'Abreißen', true) +
        '</div>'
      )
    default:
      return ''
  }
}
