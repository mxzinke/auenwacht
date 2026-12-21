import {App} from './app'
import {desktop} from './engine'
import './ui/style.css'

async function start(){
  const game=new App()
  await game.boot()
  if(import.meta.env.PROD&&!game.room&&!desktop&&window.isSecureContext&&'serviceWorker' in navigator){
    navigator.serviceWorker.register('./sw.js',{scope:'./'}).catch(error=>console.warn('Offline-Speicher nicht verfügbar',error))
  }
}

start().catch(e=>{
  console.error(e)
  const el=document.querySelector<HTMLElement>('#loading')!
  el.textContent=/webgl|context/i.test(String(e))?'Für die 3D-Karte wird WebGL 2 benötigt. Aktiviere die Grafikbeschleunigung und lade das Spiel neu.':'Die Karte konnte nicht geladen werden. '+String(e)
  document.querySelector<HTMLElement>('#retry')!.hidden=false
})
