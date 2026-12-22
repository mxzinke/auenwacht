import { stories } from '../stories'
import { nameField, stronghold } from './names'
import { grades, grade, dials, type Dial } from '../world/quality'
import { mapView } from './cartography'
import { landTitle } from './lands'
import qr from 'qrcode-generator'
import type { App } from '../app'
import { desktop } from '../engine'
import { canExchange } from '../letters'
import { time, type Land } from '../state'
import { action, escape, iconBtn, rule, svg, symbol, type Sign } from './icons'
import { books, canBind, summary } from '../chronicle'

const releases = 'https://github.com/mxzinke/auenwacht/releases/latest'
const landNames = { march: 'Hirschmark', aue: 'Flussaue', forst: 'Königsforst' }
const modeNames = {
  realm: 'Das eigene Lehen',
  campaign: 'Die Grenzwacht',
  free: 'Freies Spiel',
  duel: 'Zweikampf',
  skirmish: 'Die Bannerwacht',
}
export const landscapeName = (s: Land) => landNames[s]
const button = (act: string, t: string, accent = false, icon?: Sign, disabled = false) =>
  action(act, t, (icon ? svg(icon) : '') + t, 'choice' + (accent ? ' primary' : ''), disabled, '')
const back = () => iconBtn('dialog:menu', 'Zurück', 'back', 'tiny')
const title = (t: string, prev = false, canClose = true) =>
  '<header class="dialog-top">' +
  (prev ? back() : '<span></span>') +
  '<h2>' +
  t +
  '</h2>' +
  (canClose ? iconBtn('dismiss', 'Schließen', 'close', 'tiny') : '<span></span>') +
  '</header>' +
  rule
function option(act: string, t: string, on: boolean) {
  return action(act, t, t, 'choice' + (on ? ' lit' : ''), false, '')
}
function mapChoice(a: App) {
  return (
    '<h3>Schauplatz</h3><div class="maps">' +
    (['aue', 'forst'] as const)
      .map((l, i) =>
        action(
          'land:' + l,
          landNames[l],
          '<i class="map-image ' +
            l +
            '"></i><b>' +
            landNames[l] +
            '</b><small>' +
            (i ? 'Weite Lichtungen und Waldflanken' : 'Eine Brücke und zwei Pässe') +
            '</small>',
          'map-option ' + (a.settings.startLand === l ? 'lit' : ''),
          false,
          ''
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
    const name = caption + (caption === 'Burg' ? ' ' : ' · ') + page.name
    return (
      '<div class="volume">' +
      action(
        'load:' + i,
        name,
        symbol(i === 0 ? 15 : i === 1 ? 14 : 13) +
          '<span><b>' +
          escape(name) +
          '</b><small>' +
          escape(page.detail) +
          '</small></span>' +
          svg('right'),
        'item',
        false,
        page.stamp ? 'Geschrieben am ' + page.stamp : ''
      ) +
      iconBtn('copy-book:' + i, 'Abschrift mitnehmen · ' + page.name, 'book', 'copy-item') +
      '</div>'
    )
  }
  const previous = list
    .slice(2)
    .map((_, i) => row(i + 2, 'Burg'))
    .join('')
  const pages = row(1, 'Zuletzt') + row(0, 'Versiegelt') + (previous ? '<h3>Frühere Partien</h3>' + previous : '')
  return (
    title('Die Chronik', true) +
    (pages
      ? '<div class="scenarios library">' +
        pages +
        '</div><p class="fine">Wählt eine Partie zum Weiterspielen. Das Buch daneben gibt Euch eine Abschrift.</p>'
      : writ(
          'Das erste Blatt',
          '<p>Hier bewahrt der Schreiber Eure Partien auf. Wollt Ihr ein Lehen von einem anderen Gerät übernehmen, bringt die Abschrift mit.</p>',
          false
        )) +
    '<div class="row wide">' +
    (a.intro ? '' : button('copy-book:-1', 'Abschrift sichern', false, 'download')) +
    button('read-book', 'Abschrift lesen', true, 'mark') +
    '<input type="file" id="book-file" hidden></div>' +
    (canBind && !a.intro
      ? '<div class="row wide">' +
        button('bind-book', a.ledger ? 'Abschrift abschließen' : 'Abschrift fortführen', false, 'book') +
        '</div><p class="fine">' +
        (a.ledger
          ? 'Der Schreiber erneuert „' +
            escape(a.ledger.name) +
            '“ alle zwölf Sekunden, solange Ihr in dieser Partie bleibt.'
          : 'Wählt „Abschrift fortführen“ und einen eigenen Platz. Der Schreiber erneuert diese Abschrift alle zwölf Sekunden, bis Ihr die Partie verlasst.') +
        '</p>'
      : '<p class="fine">Bewahrt die Abschrift bei Euren eigenen Schriften auf. Sie bleibt erhalten, auch wenn die Chronik hier verloren geht.</p>')
  )
}
const offers = {
  mac: ['Für Euren Mac', 'Ausgabe für daheim laden'],
  linux: ['Für daheim', 'Ausgabe für Linux laden'],
  computer: ['Für daheim', 'Auf Mac und Linux spielen'],
  ipad: ['Auf dem iPad behalten', 'Zum Home-Bildschirm'],
  tablet: ['Für unterwegs', 'Zum Startbildschirm'],
}

export function heraldBanner(a: App) {
  const e = a.edition
  if (a.net || a.room || a.panel || a.tool || a.modal || a.state.raid) return ''
  const note = e.ready
    ? !e.later && ['Neue Ausgabe', 'Botschaft des Herolds']
    : !e.hidden && (a.intro || a.state.tick < 260) && e.suggest && offers[e.suggest]
  if (!note) return ''
  const [name, text] = note
  return (
    '<div class="plate herald">' +
    action(
      e.ready ? 'dialog:herald' : 'dialog:install',
      name + ' · ' + text,
      symbol(e.ready ? 13 : 12) + '<span><b>' + name + '</b><small>' + text + ' ' + svg('right') + '</small></span>',
      'news',
      false,
      ''
    ) +
    iconBtn('edition:later', 'Hinweis schließen', 'close', 'tiny') +
    '</div>'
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
  return (
    title('Das Wappen von Auenwacht') +
    body +
    '<div class="row wide">' +
    button('dismiss', a.intro ? 'Zurück' : 'Zurück ins Land', false, 'play') +
    '</div>'
  )
}

function newEdition(a: App) {
  const e = a.edition
  if (e.applying)
    return title('Der Herold', false, false) + '<p>Die Chronik ist gesichert. Die neue Ausgabe hält Einzug …</p>'
  if (e.ready)
    return (
      title('Der Herold') +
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
    title('Der Herold') +
    writ('Kunde aus der Werkstatt', '<p>' + info + '</p>') +
    '<p>Bei Eurer Ankunft und von Zeit zu Zeit hält der Herold nach einer neuen Ausgabe Ausschau. Einen Zweikampf lässt er ungestört.</p>' +
    '<div class="row">' +
    button('dismiss', a.intro ? 'Zurück' : 'Zurück ins Land') +
    button('edition:check', 'Boten schicken', true, 'mark', e.checking) +
    '</div>'
  )
}

const styles = ['Schlicht', 'Fein', 'Prächtig', 'Königlich']
const refinements: Record<Dial, [string, string]> = {
  clarity: ['Feine Linien', 'Scharfe Umrisse und feine Muster'],
  flora: ['Wald und Wiesen', 'Zweige, Kräuter und Blütenteppiche'],
  craft: ['Baukunst', 'Schnitzwerk, Erker und Zierat'],
  shade: ['Licht und Schatten', 'Schatten der Dächer und Bäume'],
  distance: ['Fernsicht', 'Hügel und Wälder in der Ferne'],
  water: ['Seen und Flüsse', 'Wellen, Lichtspiele und Spiegelungen'],
}
function choiceOfStyles(a: App) {
  const active = grade(a.settings.detail)
  return grades.map((v, i) => option('quality:' + v, styles[i], active === v)).join('')
}
function picture(a: App) {
  const detail = a.settings.detail,
    preset = grade(detail)
  return (
    title('Die Kunst des Malers', true) +
    '<p>Wählt ein Gewand für die ganze Mark oder verfeinert einzelne Züge. Stockt der Ritt, genügt oft eine Stufe weniger bei den feinen Linien.</p>' +
    '<div class="row wide">' +
    choiceOfStyles(a) +
    '</div><div class="strokes">' +
    dials
      .map(d => {
        const [label, hint] = refinements[d]
        return (
          '<div class="brush"><span><b>' +
          label +
          '</b><small>' +
          hint +
          '</small></span><div class="row">' +
          grades
            .map((_, i) =>
              action(
                'detail:' + d + ':' + i,
                label + ' · ' + styles[i],
                ['I', 'II', 'III', 'IV'][i],
                'choice' + (detail[d] === i ? ' lit' : ''),
                false,
                styles[i]
              )
            )
            .join('') +
          '</div></div>'
        )
      })
      .join('') +
    '</div><div class="row wide">' +
    button('dialog:menu', 'Hofrat', false, 'back') +
    button('dismiss', 'Ins Land blicken', true, 'play') +
    '</div><p class="fine">' +
    (preset ? styles[grades.indexOf(preset)] : 'Nach Eurem Belieben') +
    ' · Der Maler bewahrt Eure Wahl.</p>'
  )
}
function menu(a: App) {
  const s = a.settings
  return (
    title('Der Hofrat') +
    (!a.intro && (!a.net || a.status === 'playing')
      ? '<div class="named-seat"><span>' +
        svg('home') +
        escape(stronghold(a.state, a.side, a.nearbyCastle)) +
        '</span>' +
        button('rename:' + a.nearbyCastle, 'Name ändern') +
        '</div>'
      : '') +
    '<div class="row wide">' +
    (a.net
      ? button('dialog:match', 'Zum Zweikampf', true, 'people')
      : button('dialog:new', 'Neue Partie', true, 'mark') + button('dialog:lan', 'Duell', false, 'people')) +
    button('dialog:help', 'Burgvogt', false, 'help') +
    '</div>' +
    (!a.net
      ? '<h3>Die Chronik</h3><div class="row">' +
        (a.intro ? '' : button('save', 'Versiegeln', false, 'book')) +
        button('dialog:restore', 'Aufschlagen', false, 'reset') +
        (a.intro ? '' : button('copy-book:-1', 'Abschrift sichern', true, 'download')) +
        '</div>' +
        (a.intro
          ? ''
          : '<p class="fine">' +
            (a.ledger
              ? 'Der Schreiber führt „' + escape(a.ledger.name) + '“ fort.'
              : 'Das Siegel bleibt hier. Eine Abschrift könnt Ihr selbst aufbewahren.') +
            '</p>' +
            (a.state.realm ? '<p class="fine">Euer Land steht auf der Karte als ' + landTitle(a) + '.</p>' : ''))
      : '') +
    '<h3>Unter freiem Himmel</h3><div class="row">' +
    (['dawn', 'day', 'dusk', 'night', 'cycle'] as const)
      .map((l, i) => option('light:' + l, ['Morgen', 'Mittag', 'Abend', 'Nacht', 'Lauf der Sonne'][i], l === s.light))
      .join('') +
    '</div>' +
    '<h3>Die Kunst des Malers</h3><div class="row presets">' +
    choiceOfStyles(a) +
    '</div><div class="row">' +
    button('dialog:view', grade(s.detail) ? 'Einzeln verfeinern' : 'Nach Eurem Belieben', !grade(s.detail)) +
    (document.fullscreenEnabled ? iconBtn('full', 'Weite Sicht', 'full') : '') +
    '</div>' +
    '<h3>Am Hofe</h3><div class="row">' +
    option('sound', 'Klänge', s.sound) +
    option('music', 'Spielmann', s.music && s.sound) +
    option('tips', 'Rat des Vogts', s.tips) +
    '</div>' +
    (s.sound
      ? '<div class="tuning">' +
        (['voices', 'song', 'land', 'signals'] as const)
          .map(
            (name, i) =>
              '<label><span>' +
              ['Stimmen', 'Musik', 'Dorf und Land', 'Befehle und Gefecht'][i] +
              '</span><input aria-label="' +
              ['Stimmen', 'Musik', 'Dorf und Land', 'Befehle und Gefecht'][i] +
              '" type="range" min="0" max="100" step="1" value="' +
              s.mix[name] +
              '" data-tune="' +
              name +
              '" ' +
              (name === 'song' && !s.music ? 'disabled' : '') +
              '></label>'
          )
          .join('') +
        '</div>'
      : '') +
    (!a.net && !a.room
      ? '<div class="row wide">' +
        (a.edition.suggest ? button('dialog:install', offers[a.edition.suggest][0], false, 'home') : '') +
        button('dialog:herald', a.edition.ready ? 'Neue Ausgabe' : 'Herold', a.edition.ready, 'mark') +
        '</div>'
      : '') +
    '<div class="row wide">' +
    button(
      'dismiss',
      a.intro ? 'Zurück' : a.state.realm ? 'Zurück ins Land' : 'Zurück ins Tal',
      true,
      a.intro ? 'back' : 'play'
    ) +
    '</div>' +
    '<p class="fine">' +
    (a.net ? 'Der Zweikampf geht derweil weiter.' : 'Während Ihr Rat haltet, ruht die Zeit.') +
    '</p>'
  )
}
function fresh(a: App) {
  return (
    title('Ein neues Kapitel', true) +
    '<h3>Ein Land ohne Ende</h3><div class="scenarios">' +
    action(
      'start:realm',
      'Das eigene Lehen',
      symbol(12) +
        '<span><b>Die Hirschmark</b><small>Beginnt mit einem Wohnturm. Entdeckt fremde Höfe, gründet Burgen und verbindet die Häuser.</small></span>' +
        svg('right'),
      'item',
      false,
      ''
    ) +
    '</div>' +
    mapChoice(a) +
    '<h3>Kurze Partien</h3><div class="scenarios">' +
    action(
      'start:campaign',
      'Die Grenzwacht',
      symbol(11) +
        '<span><b>Die Grenzwacht</b><small>Schließt einen Pakt, wehrt drei Angriffe ab oder nehmt die Gegenburg.</small></span>' +
        svg('right'),
      'item',
      false,
      ''
    ) +
    action(
      'start:skirmish',
      'Die Bannerwacht',
      symbol(13) +
        '<span><b>Die Bannerwacht</b><small>Streitet mit dem Vogt von Rotenfels um drei Banner im Tal.</small></span>' +
        svg('right'),
      'item',
      false,
      ''
    ) +
    action(
      'start:free',
      'Freies Spiel',
      symbol(8) +
        '<span><b>Freies Spiel</b><small>Baut in Frieden mit vollen Speichern. Nur Euer Horn ruft zur Schlacht.</small></span>' +
        svg('right'),
      'item',
      false,
      ''
    ) +
    action(
      'dialog:lan',
      'Zweikampf',
      symbol(12) +
        '<span><b>Zweikampf</b><small>Ladet einen Gast in die Gegenburg. Wählt Burgduell oder Bannerwacht.</small></span>' +
        svg('right'),
      'item',
      false,
      ''
    ) +
    '</div>' +
    '<h3>Mitten im Geschehen</h3><div class="scenarios">' +
    stories
      .map((s, i) =>
        action(
          'excerpt:' + i,
          s.name,
          symbol(i === 0 ? 0 : 12) +
            '<span><b>' +
            s.name +
            '</b><small>' +
            s.short +
            '</small></span>' +
            svg('right'),
          'item',
          false,
          ''
        )
      )
      .join('') +
    '</div>' +
    '<p class="fine">Der Schreiber bewahrt die drei letzten Partien und Eure versiegelte Chronik auf.</p>'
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
    title('Rat des Burgvogts', true) +
    writ(
      'An die Herrschaft von ' + escape(a.homeName),
      a.state.realm
        ? '<p>Am Anfang steht nur Euer Wohnturm. Oben links findet Ihr meinen ersten Auftrag. Wählt <b>Forsthaus planen</b>, prüft meinen Vorschlag am Waldrand und gebt den Bau frei. Ihr könnt auch selbst einen anderen Ort wählen.</p><p>Ruft Erlenheim um Hilfe, so wählt <b>Hilfe senden</b>. Eure Wache findet den Weg. Auch wenn Ihr zu spät kommt, könnt Ihr dem Dorf mit einer Fuhre helfen.</p>'
        : a.state.mode === 'campaign'
          ? '<p>Am Tor steht die Wache, doch der Schmied fehlt uns noch. Weist ihm die Wiese östlich der Burg zu. Gebt ihm Eisen und Eichenholz für die ersten Schilde.</p><p>In der Grenzwacht bleiben uns vier Minuten, bis der Vogt von Rotenfels seine Schar entsendet.</p>'
          : a.state.mode === 'free'
            ? '<p>Baut in Frieden. Wollt Ihr Euch im Kampf erproben, so ruft im Buch des Vogts mit dem Horn zum Angriff.</p>'
            : a.state.banners
              ? '<p>Haltet mit Eurer Wache zwei der drei Banner. Eure Zeit zählt, solange Ihr die Mehrheit haltet. Ihr könnt auch das feindliche Tor brechen.</p>'
              : '<p>Schützt Euer Tor und erobert die Gegenburg. Ein Rammbock bricht Stein, braucht aber Geleit.</p>',
      true,
      a.homeName
    ) +
    '<div class="guide">' +
    (a.state.realm
      ? '<h3>Über die Hirschmark</h3><p>Die Karte zeigt Euch Sterne. Wählt einen davon und entsendet die Wache, um den Ort zu erkunden. An einer Ruine könnt Ihr eine weitere Burg gründen. Gebt jeder Burg unter „Burg“ ihren eigenen Namen.</p><h3>Vom Rat und von den Häusern</h3><p>Im Hofbuch findet Ihr unter „Aufbau“ den nächsten Auftrag. Erfüllt Bitten, rettet Dörfer und schließt Bündnisse. Baut den Wohnturm zur Ringburg aus, damit der Saal ein Hochzeitsfest aufnehmen kann. Unter „Hof“ sprecht Ihr Recht.</p>'
      : '') +
    '<h3>Vom Korn zum Laib</h3><p>Die Bauern bringen Korn, der Müller mahlt Mehl, die Backstube liefert Brot. Am Ufer bringen die Fischer Speise ohne Umweg. Wählt ein Haus, um den Weg seiner Träger zu sehen. Pflaster spart Zeit. Bei einer Erzader lohnt sich eine Mine.</p>' +
    '<h3>Vom Baugrund</h3><p>Weist dem Bauherrn mit dem Finger eine Stelle zu. Vor dem ersten Spatenstich zeigt er Euch Haus und Weg. Dreht den Bauplan mit dem runden Pfeil oder mit R. Tippt auf „Bauen“ oder noch einmal auf denselben Grund.</p><h3>Von Mauern und Toren</h3><p>Zieht die Mauer von einem Pfosten zum nächsten. Wählt das Torhaus, setzt das Tor und führt die Mauer am selben Pfosten weiter. Wählt ein Mauerstück, um ein Tor einzusetzen oder es auszubessern. Der Schmied liefert das Fallgitter. Eure Träger dürfen auch bei geschlossenem Tor zum Markt.</p>' +
    '<h3>Vom Schmied</h3><p>Wählt einen Trupp, dann Schild oder Kettenhemd. Schilde fangen Pfeile ab, Kettenhemden mildern jeden Treffer und machen den Marsch mühsamer. Liegt schon ein Stück auf dem Amboss, könnt Ihr es einem Trupp zuteilen.</p><h3>Von Speeren und Bögen</h3><p>Ruft Eure Wache. Ein Wink mit der rechten Taste oder ein Fingertipp schickt sie an ihr Ziel. Weist Eurer Schar einen Gegner, ein Tor oder eine Werkstatt als Ziel. Schützen sehen vom Hügel weiter. Im Wald bieten die Bäume Deckung.</p>' +
    '<p>Auf Wache fangen Speerträger Feinde binnen sechseinhalb Schritt ab. Mit „Halten“ bleiben sie an Ort und Stelle. Beim Wechsel der Schlachtordnung ruhen die Waffen kurz. Ein Überfall bringt bis zu sechs Waren und legt die Arbeit für 45 Sekunden lahm.</p>' +
    '<h3>Auf den Zinnen</h3><p>Wählt einen fertigen Wachturm oder den ausgebauten Wehrgang und ruft die Bogenschützen hinauf. Ein Trupp findet Deckung und schießt drei Schritt weiter. Fällt der Turm, sind die Männer verwundet. Ein neuer Marschbefehl ruft sie ins Feld zurück.</p>' +
    '<h3>Die Bannerwacht</h3><p>Haltet zwei der drei Banner für insgesamt zwei Minuten. Speere und Bögen brauchen acht ungestörte Sekunden, um ein Banner zu hissen. Umkämpfte Banner zählen für niemanden. Auch das Tor der Gegenburg bringt den Sieg.</p>' +
    '<h3>Handgriffe</h3><dl><dt>Über das Land</dt><dd>Ziehen oder W A S D</dd><dt>Blick wenden</dt><dd>Pfeile an der Windrose, Q und E, rechte Maustaste ziehen oder zwei Finger drehen</dd><dt>Blick neigen</dt><dd>Windrose auf und ab ziehen oder Bild auf und Bild ab</dd><dt>Nach Norden</dt><dd>Windrose antippen oder N</dd><dt>Näher heran</dt><dd>Rad oder zwei Finger</dd><dt>Mit der Schar ziehen</dt><dd>Trupp wählen und F drücken. F erneut oder ziehen, um den Blick zu lösen.</dd><dt>Mehrere Trupps</dt><dd>Wache und Schar bilden oder Umschalt und wählen</dd><dt>Schar einteilen</dt><dd>Umschalt und 7, 8 oder 9</dd><dt>Schar rufen</dt><dd>7, 8 oder 9</dd><dt>Weiteres Ziel</dt><dd>Marschweg verlängern oder Umschalt und rechte Taste</dd><dt>Bauplan drehen</dt><dd>R</dd><dt>Weiterbauen</dt><dd>Umschalt halten</dd><dt>Ämter</dt><dd>1 bis 6</dd><dt>Alle zur Wacht</dt><dd>G</dd><dt>Zeit anhalten</dt><dd>Leertaste · nur allein</dd><dt>Zum Burghof</dt><dd>Pos1</dd><dt>Zurück</dt><dd>Esc oder rechte Taste</dd><dt>Freie Sicht</dt><dd>H</dd></dl></div>' +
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
      : 'Sendet Eurem Gast die Einladung. Er wählt unter <b>Duell</b> den Eintrag <b>Einladung lesen</b>. Lasst diese Tafel offen.') +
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
  const heading = title('Der Zweikampf', true)
  if (a.room)
    return (
      heading +
      writ(
        'Am Tor von Rotenfels',
        '<p>Ihr tragt eine Einladung bei Euch. Nennt dem Torwächter die Losung des Gastgebers.</p>'
      ) +
      '<div class="row">' +
      button('dialog:join', 'Zum Tor', true) +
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
      '<h3>Mit kurzer Losung</h3><p>In der Fassung für daheim genügt <b>Duell</b> und <b>Gast einladen</b>. Der Gast folgt der Anschrift und nennt die Losung. So kann er auch nach einer Unterbrechung zurückkehren.</p>' +
      homeLink()
    )
  }
  return (
    heading +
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
function address(url: string) {
  // The mark contains only the address. It never includes a seat key or the invitation word.
  if (!seals.has(url)) {
    const q = qr(0, 'M')
    q.addData(url)
    q.make()
    seals.set(url, q.createSvgTag({ cellSize: 4, margin: 16, scalable: true }))
  }
  return (
    '<div class="address"><span class="cipher" aria-hidden="true">' +
    seals.get(url) +
    '</span><span>Zur Gegenburg<b>' +
    escape(url) +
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
        ? button('leave', 'Zum Hofrat', true)
        : button('dismiss', 'Zur Karte', true) + button('dialog:exit', 'Verlassen')) +
      '</div>'
    )
  }
  if (host && (waiting || a.status === 'paused'))
    html += writ(
      'An den Gast von ' + escape(stronghold(a.state, 1)),
      host.urls.length
        ? '<p>Folgt der Anschrift und nennt dem Torwächter die Losung.</p>' +
            host.urls.map(address).join('') +
            '<p class="password">Die Losung lautet <b>' +
            escape(host.code) +
            '</b></p>'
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
    html += '<p>Der Bote hat die Gegenburg noch nicht erreicht. Er versucht es erneut.</p>'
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
    writ('Der Herold verkündet', '<p>' + escape(story[s.ending]) + '</p>') +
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
      return picture(a)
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
          : 'Der Schreiber legt Eure bisherige Partie in die Chronik. Unter „Aufschlagen“ könnt Ihr zurückkehren.') +
        '</p>'
      )
    }
    case 'restore':
      return library(a)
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
            '<p>Mit der Losung könnt Ihr zurückkehren, solange die Tore offen stehen.</p><div class="row">' +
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
