import './ui/base.css'
import './ui/hud.css'
import './ui/sheets.css'
import './ui/letters.css'
import './ui/arrival.css'
import './ui/crafts.css'
import './ui/linden.css'
import './ui/granary.css'
import './ui/weather.css'
import './ui/touch.css'

async function start() {
  if (new URLSearchParams(location.search).has('probe')) return (await import('./probe')).probe()
  const { App } = await import('./app')
  const game = new App()
  await game.boot()
  if (!game.room)
    game.edition.watch(
      () => {
        if (!game.busy) game.hud.draw()
      },
      () => !game.net && !game.letter && !game.writing && !game.busy
    )
}

start().catch(e => {
  console.error(e)
  const el = document.querySelector<HTMLElement>('#loading')!
  el.textContent = /webgl|context/i.test(String(e))
    ? 'Die Landkarte bleibt im Nebel. Versucht es von einem anderen Platz aus.'
    : 'Der Weg in die Hirschmark ist versperrt. Versucht es noch einmal.'
  document.querySelector<HTMLElement>('#retry')!.hidden = false
})
