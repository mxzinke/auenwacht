import { desktop } from './engine'
import type { App } from './app'
import { doors } from './ui/doors'
import { lineTool, snap } from './ui/field'
import { built, dist, clamp, ranged, type Point, type Target } from './state'
import { nearestView, type Hit } from './world/world'
import { withinCroft } from './realm'
import { Group, groupOf, ownerOf } from './folk/roster'

type Drag = {
  at: Point
  last: Point
  button: number
  shift: boolean
  moved: boolean
  kind: 'box' | 'pan' | 'turn' | 'line'
}
type Pinch = { d: number; angle: number; at: Point }
const xy = (e: PointerEvent): Point => [e.clientX, e.clientY]

export class Input {
  private contacts = new Map<number, Point>()
  private drag?: Drag
  private pinch?: Pinch
  private keys = new Set<string>()
  private last?: Point
  constructor(
    private a: App,
    private canvas: HTMLCanvasElement
  ) {
    canvas.oncontextmenu = e => e.preventDefault()
    canvas.addEventListener('pointerdown', this.down)
    canvas.addEventListener('pointermove', this.move)
    canvas.addEventListener('pointerup', this.up)
    canvas.addEventListener('pointercancel', this.cancel)
    canvas.addEventListener('lostpointercapture', this.cancel)
    canvas.addEventListener('pointerleave', () => {
      if (!this.contacts.size) {
        this.last = undefined
        a.pointer = a.mark
      }
      a.folk.hover()
    })
    canvas.addEventListener(
      'wheel',
      e => {
        if (a.intro || a.modal || a.busy) return
        e.preventDefault()
        this.zoom(Math.exp(clamp(e.deltaY * (e.deltaMode === 1 ? 0.043 : 0.00144), -0.41, 0.41)), [
          e.clientX,
          e.clientY,
        ])
      },
      { passive: false }
    )
    // Extra buttons and other words for hands without a mouse.
    window.addEventListener(
      'pointerdown',
      e => {
        if (a.busy || a.touch === (e.pointerType === 'touch')) return
        a.touch = !a.touch
        a.hud.draw()
      },
      true
    )
    window.addEventListener('keydown', this.key)
    window.addEventListener('keyup', e => this.keys.delete(e.code))
    window.addEventListener('blur', () => this.clear())
  }
  clear() {
    this.keys.clear()
    this.contacts.clear()
    this.drag = this.pinch = undefined
    this.a.box = null
    this.last = undefined
    delete this.canvas.dataset.drag
  }
  private readPinch(): Pinch {
    const [a, b] = this.contacts.values()
    return { d: dist(a, b), angle: Math.atan2(b[1] - a[1], b[0] - a[0]), at: [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2] }
  }
  private down = (e: PointerEvent) => {
    if (this.a.intro || this.a.modal || this.a.busy) return
    e.preventDefault()
    this.canvas.setPointerCapture(e.pointerId)
    if (e.pointerType !== 'touch' && this.a.mark && e.button === 0 && !e.altKey) {
      this.a.mark = null
      this.a.hud.draw()
    }
    this.contacts.set(e.pointerId, xy(e))
    if (this.contacts.size > 1) {
      this.pinch = this.readPinch()
      this.drag = undefined
      this.a.box = null
      return
    }
    const at = (this.last = xy(e)),
      shift = e.shiftKey || e.ctrlKey
    const tool = this.a.tool
    const kind = e.button > 0 || e.altKey ? 'turn' : tool && lineTool(tool) ? 'line' : shift && !tool ? 'box' : 'pan'
    this.drag = { at, last: at, button: e.button, shift, moved: false, kind }
    this.a.pointer = this.a.world.groundAt(...at) ?? null
  }
  private pan(dx: number, dy: number) {
    const w = this.a.world
    const k = (2 * Math.tan((w.camera.fov * Math.PI) / 360) * w.view.distance) / innerHeight
    w.pan(-dx * k, (-dy * k) / Math.sin(w.view.tilt))
  }
  zoom(factor: number, anchor?: Point) {
    const w = this.a.world,
      v = w.goal
    const n = clamp(v.distance * factor, nearestView, 91)
    if (anchor) {
      const p = w.groundAt(...anchor)
      if (p) {
        const f = 1 - n / v.distance
        v.x += (p[0] - w.view.x) * f
        v.z += (p[1] - w.view.z) * f
      }
    }
    v.distance = n
  }
  private move = (e: PointerEvent) => {
    const a = this.a
    if (a.intro || a.modal || a.busy) return
    if (a.mark && !this.contacts.has(e.pointerId)) return
    const now = (this.last = xy(e))
    a.pointer = a.world.groundAt(...now) ?? null
    a.folk.hover(e.pointerType === 'mouse' && !this.contacts.size ? now : undefined)
    if (!this.contacts.has(e.pointerId)) return
    this.contacts.set(e.pointerId, now)
    const p = this.pinch
    if (this.contacts.size >= 2 && p) {
      const f = this.readPinch()
      this.zoom(p.d / Math.max(1, f.d), f.at)
      this.pan(f.at[0] - p.at[0], f.at[1] - p.at[1])
      const da = f.angle - p.angle
      if (Math.min(f.d, p.d) > 22) a.world.orbit(Math.atan2(Math.sin(da), Math.cos(da)), 0, a.world.groundAt(...p.at))
      this.pinch = f
      return
    }
    const d = this.drag
    if (!d) return
    if (!d.moved && dist(d.at, now) < (e.pointerType === 'touch' ? 9 : 5)) return
    d.moved = true
    const dx = now[0] - d.last[0],
      dy = now[1] - d.last[1]
    d.last = now
    if (d.kind === 'line') {
      const at = a.world.groundAt(...d.at)
      if (at && !a.from) {
        a.from = snap(at)
        a.hud.draw()
      }
    } else if (d.kind === 'box') {
      a.box = { x: d.at[0], y: d.at[1], u: now[0], v: now[1] }
    } else {
      this.canvas.dataset.drag = '1'
      if (d.kind === 'turn') {
        a.world.orbit(-dx * 0.006, dy * 0.004)
      } else {
        a.releaseView()
        this.pan(dx, dy)
      }
    }
  }
  private cancel = (e: PointerEvent) => {
    if (!this.contacts.delete(e.pointerId)) return
    this.drag = this.pinch = undefined
    if (e.pointerType === 'touch') {
      this.last = undefined
      this.a.pointer = this.a.mark
    }
    this.a.box = null
    delete this.canvas.dataset.drag
  }
  private up = (e: PointerEvent) => {
    const d = this.drag,
      a = this.a
    this.cancel(e)
    if (!d || a.modal || a.busy) return
    const [x, y] = xy(e)
    if (d.moved && d.kind === 'box') {
      const [u, v] = d.at
      const ids = a.units
        .filter(s => {
          if (!s.hp) return false
          const [px, py] = a.world.screen(
            a.world.people.stand(s),
            s.kind === 'rider' ? 1.1 : 0.6,
            a.world.landscape.soldierY(s)
          )
          return (px - x) * (px - u) <= 0 && (py - y) * (py - v) <= 0
        })
        .map(s => s.id)
      if (ids.length) a.selectUnits([...a.ids, ...ids])
    } else if (!d.moved || d.kind === 'line') {
      const at = a.world.groundAt(x, y)
      if (!at) return
      a.pointer = at
      if (a.tool) {
        if (d.button > 0) a.cancel()
        else if (e.pointerType === 'touch') a.touchPlace(snap(at))
        else void a.place(snap(at), d.shift)
      } else this.click(x, y, at, d.button, d.shift, e.pointerType === 'touch')
    }
    if (e.pointerType === 'touch') {
      this.last = undefined
      a.pointer = a.mark
    }
  }
  private hit(x: number, y: number, touch: boolean): Hit | undefined {
    const a = this.a
    let best: Hit | undefined
    let closest = Math.max(touch ? 28 : 17, (innerHeight * 0.72) / a.world.view.distance)
    for (const u of a.state.squads)
      if (u.hp) {
        const p = a.world.screen(
          a.world.people.stand(u),
          u.kind === 'rider' ? 1.1 : 0.66,
          a.world.landscape.soldierY(u)
        )
        const d = dist([x, y], p)
        if (d < closest) {
          closest = d
          best = { type: 'squad', side: u.side, id: u.id }
        }
      }
    return best ?? a.world.pick(x, y)
  }
  private click(x: number, y: number, at: Point, button: number, shift: boolean, touch: boolean) {
    const a = this.a
    if (a.hidden) {
      a.hidden = false
      a.hud.draw()
      return
    }
    let hit = this.hit(x, y, touch)
    // Selected companies keep their orders. Otherwise people come first.
    const person = button === 0 ? a.folk.at(x, y, touch) : undefined
    const unit = person && groupOf(person.key) === Group.soldier ? ownerOf(person.key) : undefined
    if (person && unit === undefined && !a.ids.length) {
      a.clear()
      a.folk.greet(person)
      a.hud.draw()
      return
    }
    const enlisted = a.state.squads.find(u => u.id === unit && u.hp > 0)
    if (enlisted && (enlisted.side === a.side || !a.ids.length)) {
      hit = { type: 'squad', side: enlisted.side, id: enlisted.id }
      a.folk.greet(person!, enlisted.side === a.side)
      if (enlisted.side !== a.side && a.state.realm) {
        a.clear()
        a.hud.draw()
        return
      }
    } else a.folk.close()
    if (!hit && !a.ids.length && button === 0 && a.state.realm) {
      const field = a.catalog.march!.crofts.find(f => a.state.realm!.visits[f.place].known && withinCroft(f, at))
      if (field) hit = { type: 'place', side: 0, index: field.place }
    }
    if (hit?.type === 'squad' && hit.side === a.side && button === 0) {
      const ids = shift ? (a.ids.includes(hit.id) ? a.ids.filter(i => i !== hit.id) : [...a.ids, hit.id]) : [hit.id]
      a.selectUnits(ids)
    } else if (a.ids.length && (button === 2 || touch || !hit || hit.side !== a.side)) {
      if (hit?.type === 'building' && hit.side === a.side && a.ids.length === 1) {
        const u = a.units.find(u => u.id === a.ids[0])
        const k = a.town.buildings[hit.index]?.kind
        if (u && ranged(u.kind) && u.kind !== 'gun' && (k === 'tower' || k === 'castle')) {
          void a.station(u.id, hit.index)
          return
        }
      }
      let target: Target | undefined
      if (hit && hit.side !== a.side) {
        if (hit.type === 'squad' || hit.type === 'wall') target = { kind: hit.type, id: hit.id }
        if (hit.type === 'building') {
          const b = a.state.towns[hit.side].buildings[hit.index]
          if (b?.kind === 'tower') target = { kind: 'tower', site: hit.index }
          else if (b?.kind === 'castle') target = { kind: 'castle' }
          else if (
            b &&
            built(b) &&
            !b.disruption &&
            a.catalog.plans.some(p => p.kind === b.kind && p.output !== null)
          )
            target = { kind: 'workshop', site: hit.index }
        }
      }
      void a.march(hit?.type === 'place' ? a.catalog.march!.places[hit.index].door : at, target, shift || a.extend)
    } else if (!hit || button !== 0) a.clear()
    else if (hit.type === 'squad') {
      a.hud.notify('Feindliche Schar · Ruft zuerst Eure Wache.')
    } else a.inspect(hit)
    a.hud.draw()
  }
  private key = (e: KeyboardEvent) => {
    // A browser fills the screen with F11 by itself, the native window asks here.
    if (desktop && e.key === 'F11') {
      e.preventDefault()
      if (!e.repeat) void this.a.act('full')
      return
    }
    if (e.key === 'Escape') {
      e.preventDefault()
      if (!e.repeat && !this.a.busy) this.a.cancel()
      return
    }
    if (
      (e.ctrlKey || e.metaKey) &&
      !e.shiftKey &&
      !e.altKey &&
      e.code === 'KeyS' &&
      !this.a.busy &&
      !this.a.intro &&
      !this.a.net &&
      !this.a.room
    ) {
      e.preventDefault()
      if (!e.repeat) void this.a.act('copy-book:-1')
      return
    }
    if (this.a.modal) {
      if (e.key === 'Tab') {
        const items = document.querySelectorAll<HTMLElement>('#dialog :is(button:enabled,a,input:not([hidden]))')
        if (items.length && document.activeElement === items[e.shiftKey ? 0 : items.length - 1]) {
          items[e.shiftKey ? items.length - 1 : 0].focus()
          e.preventDefault()
        }
      }
      return
    }
    if (this.a.intro || e.ctrlKey || e.metaKey || e.altKey || this.a.busy) return
    if (
      ['ArrowRight', 'ArrowLeft', 'ArrowUp', 'ArrowDown', 'KeyW', 'KeyS', 'KeyA', 'KeyD', 'KeyQ', 'KeyE'].includes(
        e.code
      )
    ) {
      this.keys.add(e.code)
      e.preventDefault()
    }
    if (e.repeat) return
    const hot: Record<string, string> = {
      Home: 'reset',
      KeyN: 'orbit:north',
      PageUp: 'orbit:above',
      PageDown: 'orbit:below',
      KeyH: 'hide',
      KeyB: 'door:build',
      KeyL: 'door:court',
      ...(this.a.state.realm ? { KeyM: 'dialog:map' } : {}),
      KeyG: 'troops',
      KeyF: this.a.following ? 'unfollow' : 'follow',
      Space: 'pause',
      Minus: 'zoom:out',
      Equal: 'zoom:in',
      NumpadAdd: 'zoom:in',
      NumpadSubtract: 'zoom:out',
      F1: 'dialog:help',
    }
    const i = Number(e.code.slice(5)) - 1
    if (/^Digit[789]$/.test(e.code)) {
      e.preventDefault()
      void this.a.act((e.shiftKey ? 'assign:' : 'recall:') + (i - 6))
      return
    }
    const act =
      e.code === 'KeyR' && this.a.tool
        ? 'turn'
        : e.code.startsWith('Digit') && doors[i] && (i < 4 || this.a.state.realm)
          ? 'door:' + doors[i]
          : hot[e.code]
    if (act) {
      e.preventDefault()
      void this.a.act(act)
    }
  }
  frame(dt: number) {
    const a = this.a
    if (a.intro || a.modal) return
    if (this.keys.size) {
      const k = (...s: string[]) => Number(s.some(q => this.keys.has(q)))
      const x = k('KeyD', 'ArrowRight') - k('KeyA', 'ArrowLeft')
      const y = k('KeyS', 'ArrowDown') - k('KeyW', 'ArrowUp')
      const delta = Math.min(0.09, dt),
        speed = delta * a.world.view.distance * 0.583
      if (x || y) a.releaseView()
      a.world.pan(x * speed, y * speed)
      a.world.orbit((k('KeyE') - k('KeyQ')) * delta * 1.53)
    }
    if (a.mark) a.pointer = a.mark
    else if (this.last && a.tool) a.pointer = a.world.groundAt(...this.last) ?? null
  }
}
