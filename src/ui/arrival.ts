import { steward } from './steward'
import type { App } from '../app'
import { desktop } from '../engine'
import { nameField } from './names'
import { landChoice } from './lands'
import { temperChoice } from './temper'
import { action, svg, escape } from './icons'
import { today, yearOf } from './calendar'
import { MATURE } from './dialogs'

export function arrival(a: App) {
  const s = a.state,
    resume = a.hasChronicle
  const lead = resume
    ? '„' +
      a.homeName +
      '“ wartet auf Euch. Man schreibt den ' +
      today(s.tick, yearOf(a)).text +
      (s.realm?.attack ? ', und am Tor steht ein Bote, der nicht warten will.' : ', und der Vogt hat Feuer gemacht.')
    : 'Der Winter ist vorüber. Vom Erbe Eures Hauses blieben ein Turm, eine treue Wache und sehr viel Aussicht. Gebt der Burg einen Namen.'
  const urgent = s.raid || s.realm?.attack || s.realm?.borough.short || s.realm?.feuds.current?.stage === 'marching'
  const begin = resume ? 'Weiterspielen' : 'Das Lehen antreten'
  return `<section class="prologue" aria-label="Willkommen in Auenwacht">
    <img class="crest" src="./crest.svg" alt="">
    <h1>Auenwacht</h1>
    <div class="motto">Im Zeichen des Hirsches</div>
    <div class="lead">${steward(urgent ? 'stern' : s.realm?.feast ? 'pleased' : 'calm')}<p>${escape(lead)}</p></div>
    ${resume ? '' : nameField(a.homeName, true) + landChoice(a) + temperChoice(a)}
    ${action('enter', begin, begin + svg('right'), 'oath', false, '')}
    ${resume ? '' : '<p class="fine">' + MATURE + ' Blut und abgeschlagene Glieder lassen sich in den Einstellungen abschalten.</p>'}
    <nav class="crossroads">
      ${resume && !s.realm ? action('start:realm', 'In die Hirschmark', 'In die Hirschmark', 'quiet', false, '') : ''}
      ${action('dialog:new', 'Neue Partie', 'Neue Partie', 'quiet', false, '')}
      ${action('dialog:lan', 'Zu zweit', 'Zu zweit', 'quiet', false, '')}
      ${action('dialog:restore', 'Chroniken', 'Chroniken', 'quiet', false, '')}
      ${action('dialog:view', 'Einstellungen', 'Einstellungen', 'quiet', false, '')}
      ${desktop ? action('quit', 'Beenden', 'Beenden', 'quiet', false, '') : ''}
    </nav></section>`
}
