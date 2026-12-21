import { App } from './app'
import { desktop } from './engine'
import './ui/style.css'

async function start() {
  const game = new App()
  await game.boot()
  if (import.meta.env.PROD && !game.room && !desktop && window.isSecureContext && 'serviceWorker' in navigator) {
    navigator.serviceWorker
      .register('./sw.js', { scope: './' })
      .catch(error => console.warn('Offline-Speicher nicht verfügbar', error))
  }
}

start().catch(e => {
  console.error(e)
  const el = document.querySelector<HTMLElement>('#loading')!
  el.textContent = /webgl|context/i.test(String(e))
    ? 'Die Landkarte bleibt im Nebel. Versucht es von einem anderen Platz aus.'
    : 'Der Weg ins Tal ist versperrt. Versucht es noch einmal.'
  document.querySelector<HTMLElement>('#retry')!.hidden = false
})
