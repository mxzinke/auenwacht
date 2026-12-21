import type { App } from '../app'
import { action, iconBtn } from './icons'

export const windrose = `<nav id="windrose" aria-label="Blick über das Land">
  ${iconBtn('orbit:left', 'Blick nach links drehen · Q', 'orbitLeft')}
  ${action(
    'orbit:north',
    'Blick nach Norden · N',
    '<span id="needle"><i></i><b></b></span><strong>N</strong>',
    'rose-pin',
    false,
    'Ziehen zum Wenden und Neigen · Antippen für Norden'
  )}
  ${iconBtn('orbit:right', 'Blick nach rechts drehen · E', 'orbitRight')}
</nav>`

// A short tap turns one engraved mark. Holding the side buttons turns
// continuously. Dragging the compass needle also changes the pitch.
export class Windrose {
  private needle = document.getElementById('needle')!
  private down?: { id: number; x: number; y: number; at: number; direction: number; moved: boolean; last: number }
  private blockClick = false
  private turn = NaN
  constructor(private a: App) {
    const el = document.getElementById('windrose')!
    el.addEventListener('pointerdown', e => {
      if (e.button !== 0 || a.modal || a.intro || a.busy) return
      const button = (e.target as Element).closest('button')
      if (!button || this.down) return
      button.setPointerCapture(e.pointerId)
      const now = performance.now()
      const direction = button.dataset.do === 'orbit:north' ? 0 : button.dataset.do === 'orbit:left' ? -1 : 1
      this.blockClick = false
      this.down = { id: e.pointerId, x: e.clientX, y: e.clientY, at: now, direction, moved: false, last: now }
    })
    el.addEventListener('pointermove', e => {
      const d = this.down
      if (!d || d.id !== e.pointerId || d.direction || a.modal || a.intro || a.busy) return
      const dx = e.clientX - d.x,
        dy = e.clientY - d.y
      if (!d.moved && Math.hypot(dx, dy) < 5) return
      d.moved = true
      a.world.orbit(-dx * 0.0091, dy * 0.007)
      d.x = e.clientX
      d.y = e.clientY
    })
    const end = (e: PointerEvent) => {
      if (e.pointerId !== this.down?.id) return
      this.blockClick = this.down.moved
      this.down = undefined
    }
    for (const event of ['pointerup', 'pointercancel', 'lostpointercapture'] as const) el.addEventListener(event, end)
    el.addEventListener('click', e => {
      if (this.blockClick && e.detail !== 0) e.stopPropagation()
      this.blockClick = false
    })
    el.addEventListener('contextmenu', e => e.preventDefault())
    window.addEventListener('blur', () => {
      this.down = undefined
    })
  }
  draw() {
    const w = this.a.world
    if (this.a.busy || this.a.modal || this.a.intro) this.down = undefined
    const d = this.down,
      now = performance.now()
    if (d?.direction && now - d.at >= 255) {
      w.orbit(d.direction * Math.min(0.125, (now - d.last) / 1000) * 1.85)
      d.last = now
      d.moved = true
    }
    if (this.turn !== w.view.yaw) {
      this.turn = w.view.yaw
      this.needle.style.transform = 'rotate(' + this.turn + 'rad)'
    }
  }
}
