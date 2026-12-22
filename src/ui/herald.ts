import type { App } from '../app'
import { action, iconBtn, svg } from './icons'
export const landNames = { march: 'Hirschmark', aue: 'Flussaue', forst: 'Königsforst' }
export const offers = {
  mac: ['Für Euren Mac', 'Ausgabe für daheim laden'],
  linux: ['Für daheim', 'Ausgabe für Linux laden'],
  computer: ['Für daheim', 'Auf Mac und Linux spielen'],
  ipad: ['Auf dem iPad behalten', 'Zum Home-Bildschirm'],
  tablet: ['Für unterwegs', 'Zum Startbildschirm'],
}

export function heraldBanner(a: App) {
  const e = a.edition
  if (a.net || a.room || a.modal || !a.intro) return ''
  const note = e.ready
    ? !e.later && ['Neue Ausgabe', 'Botschaft des Herolds']
    : !e.hidden && e.suggest && offers[e.suggest]
  if (!note) return ''
  const [name, text] = note
  return (
    '<div class="herald">' +
    action(
      e.ready ? 'dialog:herald' : 'dialog:install',
      name + ' · ' + text,
      svg(e.ready ? 'mark' : 'download') + '<span><b>' + name + '</b><small>' + text + '</small></span>',
      'news',
      false,
      ''
    ) +
    iconBtn('edition:later', 'Hinweis schließen', 'close', 'tiny') +
    '</div>'
  )
}
