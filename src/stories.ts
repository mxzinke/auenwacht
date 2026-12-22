// These are the same two ordinary saves offered for download. Only the key
// travels in a shared link. Reading a link never imports a stranger's file.
export const stories = [
  {
    key: 'saat',
    name: 'Die letzte Saat',
    place: 'Erlenheim',
    short: 'Ein Dorf, zwei Bitten und nur eine Scheune.',
    letter:
      'Die Wache hat Erlenheim gerettet. Jutta will die leere Scheune für den nächsten Winter rüsten. Sollen die Bauern dort Saatgut einlagern oder sollen die Schwestern eine Armenküche einrichten?',
    aim: 'Lest Juttas Brief und wählt eine Antwort. Solange der Wagen unterwegs ist, könnt Ihr ihn zurückrufen.',
    begin: 'Juttas Brief lesen',
    leaf: 'seals',
    book: () => import('../docs/chroniken/Die-letzte-Saat.auen?raw').then(m => m.default),
  },
  {
    key: 'siegel',
    name: 'Die fünf Siegel',
    place: 'Falkenstein',
    short: 'Zwei Burgen und ein Amt für ein ganzes Jahr.',
    letter:
      'Die fünf Häuser haben Euch zum Landvogt der Hirschmark gewählt. In Hirschfels und Falkenstein wartet die Wache auf Euer Wort. Für ein Jahr könnt Ihr Euch einer Sache verschreiben.',
    aim: 'Wählt ein Amt. Ihr könnt den Landfrieden wahren, die Häuser besuchen, Pilger begleiten oder die Spiele der Mark ausrichten.',
    begin: 'Zum Landtag',
    leaf: 'estate',
    book: () => import('../docs/chroniken/Die-fuenf-Siegel.auen?raw').then(m => m.default),
  },
] as const

export function requestedStory() {
  const url = new URL(location.href)
  const key = url.searchParams.get('chronik')
  const index = stories.findIndex(s => s.key === key)
  if (index >= 0) {
    // A reload after resuming a game must not repeat the invitation.
    url.searchParams.delete('chronik')
    history.replaceState(history.state, '', url)
  }
  return index
}
