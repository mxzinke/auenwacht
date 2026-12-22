import type { App } from '../app'
import { nameField } from './names'
import { landChoice } from './lands'
import { action, svg, escape } from './icons'
import { season } from '../realm'
import { time } from '../state'

const sprig = `<svg class="sprig" viewBox="0 0 124 48" aria-hidden="true">
<g fill="none" stroke="currentColor" stroke-width="1.3">
 <path d="M121 41Q85 22 24 28Q12 30 3 26M103 34Q66 9 44 14Q33 17 42 21Q48 23 48 18M85 28Q60 31 44 39M75 26Q57 21 55 10"/>
 <path d="M119 41Q100 36 96 24Q93 17 99 14Q104 12 108 17Q113 29 99 24M72 28Q49 24 36 33M85 28Q72 11 76 8"/>
</g>
<g fill="currentColor">
<path d="M70 20Q44 13 53 2Q54 11 70 20M73 19Q76 4 87 5Q83 14 73 19M59 34Q47 47 36 42Q45 36 59 34M34 27Q17 18 10 20Q14 27 34 27M34 28Q28 38 14 36Q21 27 34 28M95 32Q84 36 81 45Q96 44 95 32"/>
<circle cx="43" cy="18" r="2"/><circle cx="99" cy="24" r="2.7"/><path d="M6 22L10 26 6 30 2 26Z"/>
</g></svg>`
export function arrival(a: App) {
  const s = a.state,
    m = a.catalog.march
  const resume = a.hasChronicle
  const where =
    s.realm && m
      ? season(s, m) + ' · Die Hirschmark'
      : s.mode === 'campaign'
        ? 'Die Grenzwacht'
        : s.mode === 'free'
          ? 'Freies Spiel'
          : 'Die Bannerwacht'
  const chapter = s.realm && m ? m.guide[s.realm.chapter] : undefined
  const aim = a.catalog.plans.find(p => p.kind === chapter)?.name
  const story = resume
    ? s.realm
      ? s.realm.attack
        ? 'Ein Bote wartet am Tor. Eure Wache wird gebraucht.'
        : aim
          ? 'Der Burgvogt hat Euren Platz am Feuer freigehalten. Als Nächstes steht der Bau „' + aim + '“ an.'
          : 'Die Kunde von Euren Taten reicht weit. Am Hof erwarten Euch neue Bitten und alte Freunde.'
      : 'Das Tal erwartet Euch. Oder zieht in die Hirschmark und gründet ein eigenes Lehen. Eure bisherige Partie bleibt in der Chronik.'
    : 'Der Winter ist vorüber. Vom Erbe Eures Hauses blieben ein Turm und eine treue Wache. Gebt den ersten Familien ein Heim und findet heraus, wer jenseits der Wälder zu Euch hält.'
  return `<section class="prologue" aria-label="Willkommen in Auenwacht">
    <div class="blazon">${sprig}<img src="./crest.svg" alt="">${sprig}</div>
    <h1>Auenwacht</h1>
    <div class="motto">Im Zeichen des Hirsches</div>
    <div class="arrival-letter">
      <h2>${resume ? 'Burg ' + escape(a.homeName) : 'Euer erstes Lehen'}</h2>
      <p>${escape(story)}</p>
      <div class="dateline"><span>${escape(resume ? where : 'Frühling 1204 · Die Hirschmark')}</span>${resume ? '<time>' + time(s.tick) + '</time>' : ''}</div>
    </div>
    ${resume ? '' : nameField(a.homeName, true) + landChoice(a)}
    ${action('enter', resume ? 'Weiterspielen' : 'Das Lehen antreten', svg(resume ? 'play' : 'home') + '<span>' + (resume ? 'Weiterspielen' : 'Das Lehen antreten') + '</span>' + svg('right'), 'oath', false, '')}
    ${resume && !s.realm ? action('start:realm', 'In die Hirschmark', svg('mark') + 'In die Hirschmark · neues Lehen', 'new-march', false, '') : ''}
    <div class="other-games">${action('dialog:new', 'Weitere Partien', svg('book') + 'Weitere Partien', '', false, '')}${action('dialog:lan', 'Zu zweit spielen', svg('people') + 'Zu zweit spielen', '', false, '')}</div>
    <div class="arrival-foot">
      ${action('dialog:menu', 'Hofrat', svg('crown') + 'Hofrat', '', false, '')}
      ${action('dialog:restore', 'Chronik', svg('book') + 'Chronik', '', false, '')}
      ${action('sound', a.settings.sound ? 'Klänge dämpfen' : 'Klänge wecken', svg(a.settings.sound ? 'sound' : 'mute') + (a.settings.sound ? 'Klänge an' : 'Klänge aus'), '', false, '')}
    </div></section>`
}
