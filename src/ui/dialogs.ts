import qr from 'qrcode-generator'
import type { App } from '../app'
import { desktop } from '../engine'
import { time, type State, type Land } from '../state'
import { action, escape, iconBtn, rule, svg, symbol, type Sign } from './icons'
import { AUTO, read, SAVE } from './settings'

const releases = 'https://github.com/mxzinke/auenwacht/releases/latest'
const landNames = { aue: 'Flussaue', forst: 'Königsforst' }
const modeNames = { campaign: 'Die Grenzwacht', free: 'Freies Spiel', duel: 'Zweikampf', skirmish: 'Die Bannerwacht' }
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
function saved(key: string) {
  const raw = read(key)
  if (!raw) return ''
  try {
    const s: State = JSON.parse(raw)
    return modeNames[s.mode] + ' · ' + landNames[s.land] + ' · ' + time(s.tick)
  } catch {
    return ''
  }
}
function menu(a: App) {
  const s = a.settings
  return (
    title('Der Hofrat') +
    '<div class="row wide">' +
    (a.net
      ? button('dialog:match', 'Zum Zweikampf', true, 'people')
      : button('dialog:new', 'Neue Partie', true, 'mark') + button('dialog:lan', 'Duell', false, 'people')) +
    button('dialog:help', 'Burgvogt', false, 'help') +
    '</div>' +
    (!a.net
      ? '<h3>Die Chronik</h3><div class="row">' +
        button('save', 'Versiegeln', false, 'book') +
        button('dialog:restore', 'Aufschlagen', false, 'reset', !saved(AUTO) && !saved(SAVE)) +
        '</div>'
      : '') +
    '<h3>Unter freiem Himmel</h3><div class="row">' +
    (['day', 'dusk', 'night', 'cycle'] as const)
      .map((l, i) => option('light:' + l, ['Tag', 'Abend', 'Nacht', 'Lauf der Sonne'][i], l === s.light))
      .join('') +
    '</div>' +
    '<h3>Blick über das Tal</h3><div class="row">' +
    (['low', 'normal', 'high'] as const)
      .map((v, i) => option('quality:' + v, ['Schlicht', 'Fein', 'Prächtig'][i], s.quality === v))
      .join('') +
    (document.fullscreenEnabled ? iconBtn('full', 'Weite Sicht', 'full') : '') +
    '</div>' +
    '<h3>Am Hofe</h3><div class="row">' +
    option('sound', 'Klänge', s.sound) +
    option('music', 'Spielmann', s.music && s.sound) +
    option('tips', 'Rat des Vogts', s.tips) +
    '</div>' +
    '<div class="row wide">' +
    button('dismiss', 'Zurück ins Tal', true, 'play') +
    '</div>' +
    '<p class="fine">' +
    (a.net ? 'Der Zweikampf geht derweil weiter.' : 'Während Ihr Rat haltet, ruht das Tal.') +
    '</p>'
  )
}
function fresh(a: App) {
  return (
    title('Ein neues Kapitel', true) +
    mapChoice(a) +
    '<h3>Wählt Euren Weg</h3><div class="scenarios">' +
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
    '<p class="fine">Nur die versiegelte Chronik bleibt Euch erhalten.</p>'
  )
}

function writ(heading: string, body: string, seal = true) {
  return (
    '<article class="writ"><h3>' +
    heading +
    '</h3>' +
    body +
    (seal ? '<footer><span>Gegeben zu Auenwacht</span><i class="seal" aria-hidden="true"></i></footer>' : '') +
    '</article>'
  )
}

function help() {
  return (
    title('Rat des Burgvogts', true) +
    writ(
      'An die Herrschaft von Auenwacht',
      '<p>Am Tor steht die Wache, doch der Schmied fehlt uns noch. Weist ihm die Wiese östlich der Burg zu. Gebt ihm Eisen und Eichenholz für die ersten Schilde.</p><p>In der Grenzwacht bleiben uns vier Minuten, bis der Vogt von Rotenfels seine Schar entsendet.</p>'
    ) +
    '<div class="guide"><h3>Vom Korn zum Laib</h3><p>Die Bauern bringen Korn, der Müller mahlt Mehl, die Backstube liefert Brot. Wählt ein Haus, um den Weg seiner Träger zu sehen. Pflaster spart Zeit. Bei einer Erzader lohnt sich eine Mine.</p>' +
    '<h3>Vom Baugrund</h3><p>Weist dem Bauherrn mit dem Finger eine Stelle zu. Vor dem ersten Spatenstich zeigt er Euch Haus und Weg. Dreht den Bauplan mit dem runden Pfeil oder mit R. Tippt auf „Bauen“ oder noch einmal auf denselben Grund.</p><h3>Von Mauern und Toren</h3><p>Zieht die Mauer von einem Pfosten zum nächsten. Wählt das Torhaus, setzt das Tor und führt die Mauer am selben Pfosten weiter. Wählt ein Mauerstück, um ein Tor einzusetzen oder es auszubessern. Der Schmied liefert das Fallgitter. Eure Träger dürfen auch bei geschlossenem Tor zum Markt.</p>' +
    '<h3>Vom Schmied</h3><p>Wählt einen Trupp, dann Schild oder Kettenhemd. Schilde fangen Pfeile ab, Kettenhemden mildern jeden Treffer und machen den Marsch mühsamer. Liegt schon ein Stück auf dem Amboss, könnt Ihr es einem Trupp zuteilen.</p><h3>Von Speeren und Bögen</h3><p>Ruft Eure Wache. Ein Wink mit der rechten Taste oder ein Fingertipp schickt sie an ihr Ziel. Weist Eurer Schar einen Gegner, ein Tor oder eine Werkstatt als Ziel. Schützen sehen vom Hügel weiter. Im Wald bieten die Bäume Deckung.</p>' +
    '<p>Auf Wache fangen Speerträger Feinde binnen sechseinhalb Schritt ab. Mit „Halten“ bleiben sie an Ort und Stelle. Beim Wechsel der Schlachtordnung ruhen die Waffen kurz. Ein Überfall bringt bis zu sechs Waren und legt die Arbeit für 45 Sekunden lahm.</p>' +
    '<h3>Auf den Zinnen</h3><p>Wählt einen fertigen Wachturm oder den ausgebauten Wehrgang und ruft die Bogenschützen hinauf. Ein Trupp findet Deckung und schießt drei Schritt weiter. Fällt der Turm, sind die Männer verwundet. Ein neuer Marschbefehl ruft sie ins Feld zurück.</p>' +
    '<h3>Die Bannerwacht</h3><p>Haltet zwei der drei Banner für insgesamt zwei Minuten. Speere und Bögen brauchen acht ungestörte Sekunden, um ein Banner zu hissen. Umkämpfte Banner zählen für niemanden. Auch das Tor von Rotenfels bringt den Sieg.</p>' +
    '<h3>Handgriffe</h3><dl><dt>Über das Land</dt><dd>Ziehen oder W A S D</dd><dt>Blick wenden</dt><dd>Rechts ziehen oder Q / E</dd><dt>Näher heran</dt><dd>Rad oder zwei Finger</dd><dt>Mehrere Trupps</dt><dd>Umschalt und wählen oder umrahmen</dd><dt>Bauplan drehen</dt><dd>R</dd><dt>Weiterbauen</dt><dd>Umschalt halten</dd><dt>Ämter</dt><dd>1 bis 6</dd><dt>Alle zur Wacht</dt><dd>G</dd><dt>Zeit anhalten</dt><dd>Leertaste · nur allein</dd><dt>Zum Burghof</dt><dd>Pos1</dd><dt>Zurück</dt><dd>Esc oder rechte Taste</dd><dt>Freie Sicht</dt><dd>H</dd></dl></div>' +
    '<div class="row">' +
    button('dismiss', 'Ins Tal', true, 'check') +
    '</div>'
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
  if (!desktop)
    return (
      heading +
      writ(
        'Zwei Burgen, zwei Herren',
        '<p>Fordert einen Gast bei Euch daheim zum Zweikampf heraus. Einer von Euch nimmt Auenwacht, der andere Rotenfels.</p>'
      ) +
      '<ol><li>Holt Euch unten die Fassung für daheim und öffnet sie.</li>' +
      '<li>Wählt <b>Duell</b>, dann <b>Gast einladen</b>. Zeigt Eurem Gast den Brief mit Anschrift und Losung.</li>' +
      '<li>Euer Gast folgt der Anschrift und nennt die Losung. Nun erheben sich beide Banner.</li></ol>' +
      '<p class="hint">Teilt denselben Zugang daheim. Wer ihn mit Euch teilt, kann Eure Botschaften mitlesen.</p>' +
      '<div class="row"><a class="choice primary" href="' +
      releases +
      '" target="_blank" rel="noopener noreferrer">Auenwacht für daheim holen ' +
      svg('arrow') +
      '</a></div>'
    )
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
    '<p class="hint">Spielt im vertrauten Kreis daheim. Wer Euren Zugang teilt, kann die Botschaften mitlesen. Der Schreiber behält Euer bisheriges Werk im Buch.</p>' +
    '<div class="row">' +
    button('host', 'Gast einladen', true, 'people') +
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
    (a.side ? 'Rot · Rotenfels' : 'Blau · Auenwacht') +
    ' · ' +
    landNames[a.state.land] +
    ' · ' +
    time(a.state.tick) +
    '</p>'
  if (host && (waiting || a.status === 'paused'))
    html += writ(
      'An den Gast von Rotenfels',
      host.urls.length
        ? '<p>Folgt der Anschrift und nennt dem Torwächter die Losung.</p>' +
            host.urls.map(address).join('') +
            '<p class="password">Die Losung lautet <b>' +
            escape(host.code) +
            '</b></p>'
        : '<p>Der Bote findet keinen Weg. Prüft, ob Ihr beide daheim denselben Zugang nutzt. Öffnet die Burg dann aufs Neue.</p>'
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
    html += '<p>Der Bote hat Auenwacht noch nicht erreicht. Er versucht es erneut.</p>'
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
    case 'menu':
      return menu(a)
    case 'new':
      return fresh(a)
    case 'help':
      return help()
    case 'restore':
      return (
        title('Die Chronik', true) +
        [SAVE, AUTO]
          .map((k, i) => {
            const name = i ? 'Letzte Niederschrift' : 'Versiegelte Chronik',
              info = saved(k)
            return (
              '<div class="scenarios">' +
              action(
                'load:' + i,
                name,
                symbol(i ? 14 : 15) +
                  '<span><b>' +
                  name +
                  '</b><small>' +
                  escape(info || 'Noch unbeschrieben') +
                  '</small></span>' +
                  svg('right'),
                'item',
                !info,
                ''
              ) +
              '</div>'
            )
          })
          .join('')
      )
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
      return !a.net?.host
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
