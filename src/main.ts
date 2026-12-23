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
  // A typed address of a host leads to http://, where WebGPU never works.
  if (!window.isSecureContext && location.protocol === 'http:' && (await (await import('./gate')).porch())) return
  // Read the invitation first: whatever fails later, the key leaves the address bar.
  if (location.hash.startsWith('#gast=')) (await import('./gate')).invitation()
  await (await import('./world/device')).measure()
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
  el.textContent = !/webgpu/i.test(String(e))
    ? 'Der Weg in die Hirschmark ist versperrt. Versucht es noch einmal.'
    : 'auenwacht' in window
      ? 'Eure Grafikkarte zeichnet hier nicht mit WebGPU. Ein neuer Grafiktreiber öffnet meist das Tor.'
      : 'Dieser Browser zeichnet noch nicht mit WebGPU. Chrome, Edge oder Safari ab Version 26 öffnen das Tor.'
  document.querySelector<HTMLElement>('#retry')!.hidden = false
})
