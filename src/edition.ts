import { passage } from './chronicle'
import { invoke } from '@tauri-apps/api/core'
import { desktop } from './engine'
import { read, write } from './ui/settings'

type Place = 'mac' | 'linux' | 'computer' | 'ipad' | 'tablet'
const HIDE = 'auenwacht.herold.1'
type InstallRequest = Event & { prompt: () => Promise<{ outcome?: string }> }

function place(): Place | null {
  if (desktop) return null
  const touch = navigator.maxTouchPoints > 0 || 'ontouchend' in document
  const ua = navigator.userAgent
  // iPadOS often presents a desktop Mac user agent.
  if (/iPad/.test(ua) || (touch && (navigator.platform === 'MacIntel' || /Macintosh/.test(ua)))) return 'ipad'
  if (/iPhone|iPod|Android.*Mobile/.test(ua)) return null
  if (/Android/.test(ua) || (touch && Math.min(screen.width, screen.height) >= 680)) return 'tablet'
  if (/Macintosh|Mac OS X/.test(ua)) return 'mac'
  if (/Linux (x86_64|amd64)/.test(ua)) return 'linux'
  return 'computer'
}

const standalone = () =>
  window.matchMedia('(display-mode: standalone)').matches ||
  Boolean((navigator as Navigator & { standalone?: boolean }).standalone)

export class Edition {
  readonly place = place()
  installed = standalone()
  hidden = read(HIDE) === this.place
  ready = false
  later = false
  checking = false
  applying = false
  lastCheck: 'none' | 'current' | 'missed' = 'none'
  installRequest?: InstallRequest
  private registration?: ServiceWorkerRegistration
  /** The worker of the very first visit is no news, however late Safari
   * reports that it has stopped waiting. */
  private first?: ServiceWorker | null
  private last = 0
  private redraw = () => {}
  private mayCheck = () => true

  get suggest() {
    return this.installed ? null : this.place
  }

  hide() {
    if (this.ready) this.later = true
    else if (this.place) {
      this.hidden = true
      write(HIDE, this.place)
    }
    this.redraw()
  }
  async install() {
    const offer = this.installRequest
    this.installRequest = undefined
    if (!offer) return
    try {
      const result = await offer.prompt()
      if (result?.outcome === 'accepted') this.installed = true
    } catch {
      /* The browser menu remains available. */
    }
    this.redraw()
  }

  watch(redraw: () => void, mayCheck: () => boolean) {
    this.redraw = redraw
    this.mayCheck = mayCheck
    if (!desktop) {
      window.addEventListener('beforeinstallprompt', e => {
        if (this.place !== 'tablet') return
        e.preventDefault()
        this.installRequest = e as InstallRequest
        this.redraw()
      })
      window.addEventListener('appinstalled', () => {
        this.installed = true
        this.redraw()
      })
    }
    const check = () => {
      if (!document.hidden && this.mayCheck() && Date.now() - this.last > 5 * 60000) void this.check()
    }
    document.addEventListener('visibilitychange', check)
    window.addEventListener('online', () => {
      if (this.mayCheck()) void this.check()
    })
    window.setInterval(check, 45 * 60000)
    check()
  }
  private newEdition() {
    const waiting = this.registration?.waiting
    if (!waiting || waiting === this.first || waiting.state !== 'installed') return
    if (!navigator.serviceWorker.controller || this.applying) return
    this.ready = true
    this.redraw()
  }
  private async checkWeb() {
    if (!import.meta.env.PROD || !window.isSecureContext || !('serviceWorker' in navigator)) return
    if (!this.registration) {
      const greenhorn = !navigator.serviceWorker.controller
      const r = await navigator.serviceWorker.register('./sw.js', { scope: './', updateViaCache: 'none' })
      this.registration = r
      if (greenhorn && !r.active) this.first = r.installing ?? r.waiting
      const follow = () => {
        r.installing?.addEventListener('statechange', () => this.newEdition())
        this.newEdition()
      }
      r.addEventListener('updatefound', follow)
      follow()
    } else await this.registration.update()
    this.newEdition()
  }
  async check() {
    if (this.checking || this.ready || !this.mayCheck()) return
    this.checking = true
    this.last = Date.now()
    this.redraw()
    try {
      if (desktop) this.ready = await invoke<boolean>('check_edition')
      else await this.checkWeb()
      this.lastCheck = 'current'
    } catch {
      this.lastCheck = 'missed'
    } finally {
      this.checking = false
      this.redraw()
    }
  }

  async adopt() {
    if (!this.ready || this.applying || !this.mayCheck()) return
    this.applying = true
    this.redraw()
    try {
      if (desktop) {
        await invoke('adopt_edition')
        return
      }
      const pending = this.registration?.waiting
      if (!pending) {
        passage.free = true
        location.reload()
        return
      }
      await new Promise<void>((resolve, reject) => {
        const channel = new MessageChannel()
        const cleanup = () => {
          channel.port1.close()
          clearTimeout(timer)
          navigator.serviceWorker.removeEventListener('controllerchange', done)
        }
        const done = () => {
          cleanup()
          resolve()
        }
        const fail = (text: string) => {
          cleanup()
          reject(Error(text))
        }
        const timer = window.setTimeout(() => fail('Schließt das Spiel und kehrt zurück.'), 15000)
        navigator.serviceWorker.addEventListener('controllerchange', done)
        channel.port1.onmessage = event => {
          if (event.data === 'others') fail('Schließt zuerst alle anderen Fenster von Auenwacht.')
        }
        pending.postMessage('auenwacht:adopt', [channel.port2])
      })
      passage.free = true
      location.reload()
    } catch (e) {
      if (desktop) this.ready = false
      this.applying = false
      this.later = false
      this.lastCheck = 'missed'
      this.redraw()
      throw e
    }
  }
}
