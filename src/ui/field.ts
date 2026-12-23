import { waiting } from './works'
import { domains, explored, seats, buildingTime, masonry } from '../realm'
import type { App } from '../app'
import type { Tool } from './settings'
import {
  type Point,
  type Ground,
  clamp,
  dist,
  mirror,
  radius,
  beside,
  between,
  built,
  strength,
  type Kind,
  type Fort,
} from '../state'
import { hash, tau } from '../world/random'
import { time, bannerNames, engine, ranged } from '../state'
import { lordColours } from './feud'
import { blazeAt, plotDots, unseen } from './plots'

export const fortType = (t: Tool): t is Fort => t === 'timber' || t === 'stone' || t === 'gate'
export const lineTool = (t: Tool) => t === 'road' || fortType(t)
export const snap = (p: Point): Point => [Math.round(p[0] * 2) / 2, Math.round(p[1] * 2) / 2]
export const onGrid = ([x, z]: Point, g: Ground) => x >= g.x0 && x < g.x0 + g.w && z >= g.z0 && z < g.z0 + g.h
export function anchorIssue(a: App, p: Point, tool: Tool): string {
  if (
    !onGrid(p, a.catalog.ground) ||
    (a.catalog.march ? !domains(a.state, a.catalog.march, p) : mirror(p, a.side)[0] > (tool === 'road' ? 16 : 15.9))
  )
    return 'Jenseits Eurer Grenze'
  if ((tool === 'road' ? [4, 6] : [4, 6, 7]).includes(a.world.landscape.zone(...p))) return 'Hier ist kein Baugrund'
  return ''
}

function circle(ctx: CanvasRenderingContext2D, x: number, y: number, r: number, c: string) {
  ctx.fillStyle = c
  ctx.beginPath()
  ctx.arc(x, y, r, 0, tau)
  ctx.fill()
}
/* The round chart shows this many paces of the march; what lies beyond is dark forest. */
const SPAN = 300
const beyond = [34, 48, 46]
export class Minimap {
  private bg = document.createElement('canvas')
  private n = 400
  private last = ''
  private tracks?: number[]
  private fog = document.createElement('canvas')
  constructor(
    readonly node: HTMLCanvasElement,
    private a: App
  ) {
    this.bg.width = this.bg.height = node.width = node.height = this.n
    let down = false
    const focus = (e: PointerEvent) => {
      const r = node.getBoundingClientRect()
      const x = clamp((e.clientX - r.left) / r.width),
        y = clamp((e.clientY - r.top) / r.height)
      const p = this.coords(x, y)
      a.releaseView()
      a.world.lookAt(mirror(p, a.side))
    }
    node.onpointerdown = e => {
      down = true
      node.setPointerCapture(e.pointerId)
      focus(e)
    }
    node.onpointermove = e => {
      if (down) focus(e)
    }
    node.onlostpointercapture = () => {
      down = false
    }
    node.onpointerup = () => {
      down = false
    }
  }
  private coords(x: number, y: number): Point {
    return this.a.state.realm ? [(x - 0.5) * SPAN, (y - 0.5) * SPAN] : [16 + (x - 0.5) * 140, 2.5 + (y - 0.5) * 124]
  }
  private xy(p: Point): Point {
    const [x, z] = mirror(p, this.a.side)
    if (this.a.state.realm) return [this.n * (0.5 + x / SPAN), this.n * (0.5 + z / SPAN)]
    return [this.n * (0.5 + (x - 16) / 140), this.n * (0.5 + (z - 2.5) / 124)]
  }
  async paintBase() {
    const b = this.bg.getContext('2d')!,
      n = this.n
    const img = b.createImageData(n, n),
      pix = img.data,
      g = this.a.catalog.ground
    const land = this.a.world.landscape
    const palette = [
      [158, 172, 87],
      [67, 114, 58],
      [139, 138, 103],
      [185, 117, 63],
      [76, 159, 165],
      [206, 178, 77],
      [124, 130, 111],
      [171, 147, 101],
    ]
    let start = performance.now()
    for (let y = 0, i = 0; y < n; y++) {
      if (y % 8 === 0 && performance.now() - start > 16) {
        await new Promise(resolve => setTimeout(resolve, 0))
        start = performance.now()
      }
      for (let x = 0; x < n; x++, i += 4) {
        const p = mirror(this.coords(x / n, y / n), this.a.side)
        const z = land.zone(...p),
          l = land.y(...p)
        const height = (l - land.y(p[0] - 1, p[1] - 1)) * 36
        const c = palette[z]
        const tint = 12 * hash(x, y) + height + (z === 1 ? hash(x >> 2, y >> 2) * 23 : 1)
        const inside = onGrid(p, g)
        for (let j = 0; j < 3; j++) pix[i + j] = inside ? c[j] + tint : beyond[j] + 6 * hash(x, y)
        pix[i + 3] = 255
      }
    }
    b.putImageData(img, 0, 0)
    b.strokeStyle = '#c2a764'
    b.lineCap = 'round'
    b.lineWidth = this.a.state.realm ? 1.5 : 2.6
    for (const e of land.roads) {
      b.beginPath()
      b.moveTo(...this.xy(e.a))
      b.lineTo(...this.xy(e.b))
      b.stroke()
    }
    for (let i = 0; i < g.biome.length; i += this.a.state.realm ? 11 : 3)
      if (g.biome[i] === 1) {
        const [x, y] = this.xy([(i % g.w) + g.x0, Math.floor(i / g.w) + g.z0])
        b.fillStyle = '#284d2c99'
        b.beginPath()
        b.moveTo(x, y - 5)
        b.lineTo(x - 3, y + 1)
        b.lineTo(x + 3, y + 1)
        b.fill()
      }
  }
  draw() {
    const a = this.a,
      s = a.state,
      n = this.n,
      v = a.world.view
    const key = [s.tick >> 1, v.x, v.z, v.yaw, v.tilt, v.distance].join('_')
    if (this.last === key) return
    this.last = key
    const b = this.node.getContext('2d')!
    b.drawImage(this.bg, 0, 0)
    if (s.realm && a.catalog.march) {
      const { ground: g, march } = a.catalog
      // Mark genuinely unexplored districts, leaving a faint impression of relief.
      const w = Math.ceil(g.w / 4) + 2,
        h = Math.ceil(g.h / 4) + 2,
        fog = this.fog.getContext('2d')!
      const tracks = s.realm.tracks
      if (!this.tracks || tracks.length !== this.tracks.length || tracks.some((n, i) => this.tracks![i] !== n)) {
        this.tracks = tracks.slice()
        this.fog.width = w
        this.fog.height = h
        fog.fillStyle = '#1b2a2b'
        for (let z = 0; z < h; z++)
          for (let x = 0; x < w; x++)
            if (!explored(s.realm, g, g.x0 + (x - 1) * 4, g.z0 + (z - 1) * 4)) fog.fillRect(x, z, 1, 1)
      }
      const [left, top] = this.xy([g.x0 - 6, g.z0 - 6])
      const cell = (this.n * 4) / SPAN
      b.globalAlpha = 0.74
      b.drawImage(this.fog, left, top, w * cell, h * cell)
      b.globalAlpha = 1
      for (const [i, v] of s.realm.visits.entries()) {
        const [u, z] = this.xy(march.places[i].at)
        if (v.known) {
          const attacked = s.realm.attack?.place === i
          circle(b, u, z, attacked ? 13 : 7, attacked ? '#8f231a' : '#34261b')
          circle(b, u, z, 5, v.claimed ? '#7cd6ff' : '#ffe99a')
        } else circle(b, u, z, 2.6, '#e6d09bdb')
      }
      if (s.realm.parish.people) circle(b, ...this.xy(s.realm.parish.people.at), 4, '#fffacf')
      for (const wagon of s.realm.wagons) circle(b, ...this.xy(wagon.at), 4, '#ffb738')
    }
    const col = ['#48bcff', '#ff4b3b']
    s.towns.forEach((town, i) => {
      for (const site of town.buildings) {
        if (!site) continue
        const [x, y] = this.xy(site.at)
        const r = site.kind === 'castle' ? 11 : s.realm ? 2.5 : 4
        b.fillStyle = '#162720'
        b.fillRect(x - r - 1, y - r - 1, r * 2 + 2, r * 2 + 2)
        b.fillStyle = col[i]
        b.fillRect(x - r, y - r, r * 2, r * 2)
        if (site.kind === 'castle') {
          b.fillStyle = '#fff0c8'
          b.fillRect(x - 2, y - 8, 4, 16)
          b.fillRect(x - 8, y - 2, 16, 4)
        }
      }
      b.strokeStyle = col[i]
      b.lineWidth = 3
      for (const w of town.walls) {
        b.beginPath()
        b.moveTo(...this.xy(w.a))
        b.lineTo(...this.xy(w.b))
        b.stroke()
      }
    })
    s.banners?.posts.forEach((post, i) => {
      const [x, y] = this.xy(a.catalog.posts[i])
      b.save()
      b.translate(x, y)
      b.rotate(Math.PI / 4)
      b.fillStyle = '#351c08'
      b.fillRect(-12, -12, 24, 24)
      b.fillStyle = post.contested ? '#ffc458' : post.owner === null ? '#fff5cd' : col[post.owner]
      b.fillRect(-9, -9, 18, 18)
      b.restore()
    })
    const feud = s.realm?.feuds.current
    const banner = feud ? lordColours[a.catalog.march!.feuds.lords[feud.lord].key] : ''
    if (feud?.camp && feud.stage !== 'marching') {
      const [x, y] = this.xy(feud.camp)
      b.beginPath()
      b.moveTo(x, y - 13)
      b.lineTo(x - 12, y + 9)
      b.lineTo(x + 12, y + 9)
      b.closePath()
      b.fillStyle = '#2a1a10'
      b.fill()
      b.beginPath()
      b.moveTo(x, y - 9)
      b.lineTo(x - 8, y + 6)
      b.lineTo(x + 8, y + 6)
      b.closePath()
      b.fillStyle = banner
      b.fill()
    }
    const hidden = unseen(s)
    plotDots(a, p => this.xy(p), b)
    for (const u of s.squads)
      if (u.hp && !hidden.has(u.id)) {
        const [x, y] = this.xy(u.at)
        circle(b, x, y, 6, '#3b241b')
        circle(b, x, y, 4.2, feud?.attackers.includes(u.id) ? banner : col[u.side])
      }
    const w = innerWidth,
      h = innerHeight
    const corners = [
      [0, 0],
      [w, 0],
      [w, h],
      [0, h],
    ]
    b.beginPath()
    for (const [x, y] of corners) {
      const p = a.world.groundAt(x, y)
      if (p) b.lineTo(...this.xy(p))
    }
    b.closePath()
    b.fillStyle = 'rgba(255,244,198,.095)'
    b.fill()
    b.lineWidth = 3
    b.strokeStyle = '#fff8ce'
    b.stroke()
    const shade = b.createRadialGradient(n / 2, n / 2, n * 0.35, n / 2, n / 2, n * 0.5)
    shade.addColorStop(0, '#00000000')
    shade.addColorStop(1, '#0e201069')
    b.fillStyle = shade
    b.fillRect(0, 0, n, n)
  }
}

const zoneNames = ['Wiese', 'Wald', 'Steinvorkommen', 'Erzader', 'Wasser', 'Ackerboden', 'Fels', 'Brücke']
export function labelAt(a: App, at: Point) {
  const zone = a.world.landscape.zone(...at)
  return zone === 3 ? veinName(a.catalog.ground, at) : zoneNames[zone]
}

/** The march names the metal of each ore body. */
export const metals = ['Eisen', 'Kupfer', 'Silber']
export function veinName(g: Ground, p: Point) {
  const near = g.veins?.reduce<{ at: Point; metal: number } | undefined>(
    (best, v) => (!best || dist(v.at, p) < dist(best.at, p) ? v : best),
    undefined
  )
  return near && dist(near.at, p) < 9 ? metals[near.metal] + 'ader' : zoneNames[3]
}
export class Overlay {
  private ctx: CanvasRenderingContext2D
  private scale = 1
  /** What the last picture depended on, besides the camera. */
  private seen: unknown[] = []
  private readonly lens = new Float64Array(32)
  private drawnAt = 0
  constructor(
    private canvas: HTMLCanvasElement,
    private a: App
  ) {
    this.ctx = canvas.getContext('2d')!
  }
  private line(path: Point[], color: string, width = 2, dashes: number[] = []) {
    const c = this.ctx
    c.strokeStyle = color
    c.lineWidth = width
    c.setLineDash(dashes)
    c.beginPath()
    let draw = false
    for (const p of path) {
      if (!this.a.world.facing(p)) {
        draw = false
        continue
      }
      const q = this.a.world.screen(p, 0.08)
      if (draw) c.lineTo(...q)
      else c.moveTo(...q)
      draw = true
    }
    c.stroke()
    c.setLineDash([])
  }
  private ring(at: Point, r: number, color: string, fill: string, stroke = 2, level?: number) {
    const c = this.ctx
    c.beginPath()
    for (let i = 0; i <= 40; i++) {
      const t = (i * tau) / 40
      c.lineTo(...this.a.world.screen([at[0] + Math.cos(t) * r, at[1] + Math.sin(t) * r], 0.068, level))
    }
    c.closePath()
    c.strokeStyle = color
    c.fillStyle = fill
    c.lineWidth = stroke
    c.fill()
    c.stroke()
  }
  private label(p: Point, text: string, color: string, dy = 0) {
    if (!this.a.world.facing(p)) return
    const c = this.ctx
    const [x, y] = this.a.world.screen(p, dy)
    const w = c.measureText(text).width + 18
    c.beginPath()
    c.roundRect(x - w / 2, y - 11, w, 22, 4)
    c.fillStyle = '#121e23f5'
    c.fill()
    c.strokeStyle = color
    c.lineWidth = 1
    c.stroke()
    c.fillStyle = '#fff1d0'
    c.fillText(text, x, y + 0.5)
  }
  /** Labels move only with the camera, a new step or a choice. Between two
   * steps a still camera keeps the canvas, so the compositor keeps its
   * texture too. Anything under the hand is drawn every picture. */
  private unchanged() {
    const a = this.a
    if (a.tool || a.box || a.ping || a.from) {
      this.seen = []
      return false
    }
    const now = performance.now(),
      camera = a.world.camera
    const next = [a.state, a.selected, a.ids, a.panel, a.leaf, a.placeIndex, a.side, innerWidth, innerHeight]
    let same = now - this.drawnAt < 1000 && next.every((v, i) => v === this.seen[i])
    const m = camera.matrixWorld.elements,
      p = camera.projectionMatrix.elements
    for (let i = 0; i < 32; i++) {
      const value = i < 16 ? m[i] : p[i - 16]
      if (this.lens[i] === value) continue
      this.lens[i] = value
      same = false
    }
    this.seen = next
    if (!same) this.drawnAt = now
    return same
  }
  draw() {
    const c = this.ctx,
      a = this.a,
      s = a.state,
      w = innerWidth,
      h = innerHeight
    const scale = Math.min(2, devicePixelRatio)
    if (this.unchanged() && this.scale === scale) return
    if (this.canvas.width !== w * scale || this.canvas.height !== h * scale || this.scale !== scale) {
      this.scale = scale
      this.canvas.width = w * scale
      this.canvas.height = h * scale
      c.setTransform(scale, 0, 0, scale, 0, 0)
    }
    c.clearRect(0, 0, w, h)
    c.font = '600 13px "Source Sans 3", sans-serif'
    c.textAlign = 'center'
    c.textBaseline = 'middle'
    c.lineJoin = c.lineCap = 'round'
    if (a.tool || a.panel === 'build') {
      if (a.catalog.march) {
        for (const { b } of seats(s)) {
          const reach = a.catalog.march.reach[b.rank]
          const path: Point[] = Array.from({ length: 121 }, (_, i) => [
            b.at[0] + Math.cos((tau * i) / 120) * reach,
            b.at[1] + Math.sin((tau * i) / 120) * reach,
          ])
          this.line(path, '#ffeeb9db', 2.4, [11, 7])
        }
      } else {
        const border: Point[] = []
        for (let z = -38; z <= 43; z++) border.push([16, z])
        this.line(border, '#f5d477bc', 1.8, [7, 6])
      }
    }
    if (a.tool && ['mine', 'quarry', 'woodcutter', 'farm'].includes(a.tool)) {
      const zone = ({ mine: 3, quarry: 2, woodcutter: 1, farm: 5 } as Record<string, number>)[a.tool]
      const n = a.catalog.ground
      const placed: Point[] = []
      const view = a.world.view,
        near = [view.x, view.z] as Point
      const march = a.catalog.march
      const lands = march ? seats(s) : []
      for (let i = 0; i < n.biome.length; i++)
        if (n.biome[i] === zone) {
          const p: Point = [(i % n.w) + n.x0, Math.floor(i / n.w) + n.z0]
          if (
            march &&
            (dist(p, near) > view.distance * 0.72 ||
              (a.mark && dist(p, a.mark) > 8) ||
              !a.world.facing(p) ||
              !lands.some(({ b }) => dist(b.at, p) <= march.reach[b.rank] + 4))
          )
            continue
          if ((!march && mirror(p, a.side)[0] > 16) || placed.some(q => dist(p, q) < (zone === 1 ? 11 : 7))) continue
          placed.push(p)
          this.ring(p, zone === 3 || zone === 2 ? 7 : zone === 1 ? 5 : 4, '#ffe07ba9', '#e8c9521f', 1.3)
          this.label(p, zone === 3 ? veinName(n, p) : zoneNames[zone], '#d6b45e', 0.7)
        }
    }
    if (a.panel === 'paths' || a.tool === 'road') {
      for (const b of a.town.buildings) if (b?.travel && b.path.length > 1) this.line(b.path, '#f7d070bd', 2, [5, 6])
      for (const path of a.town.paving) this.line(path, '#cdffbcdb', 3.3)
    }
    if (a.selected?.type === 'building') {
      const b = s.towns[a.selected.side].buildings[a.selected.index]
      if (b) {
        this.ring(b.at, radius(b.kind) + 0.24, '#fee09a', '#ffe97c16')
        if (b.kind === 'tower') this.ring(b.at, 9.5, '#ffc460cc', '#ffc0560a', 1)
        if (b.kind === 'castle')
          this.ring(
            b.at,
            s.realm ? 8 + b.rank * 2 + Number(a.town.keep) * 2 : s.towns[a.selected.side].keep ? 14 : 10,
            '#edc85c8c',
            '#ffc05607',
            1
          )
        if (b.path.length > 1) this.line(b.path, b.travel ? '#ffe5a0de' : '#f67750', 2, [6, 5])
      }
    } else if (a.selected?.type === 'wall') {
      const id = a.selected.id
      const wall = s.towns[a.selected.side].walls.find(t => t.id === id)
      if (wall) this.line([wall.a, wall.b], '#ffe19acc', 6)
    }
    for (const b of a.town.buildings)
      if (b) {
        if (!built(b)) {
          const plan = a.catalog.plans.find(p => p.kind === b.kind)
          const seconds =
            b.waits && b.left <= 1
              ? waiting(a, b)
              : time(buildingTime(s, b, b.kind === 'castle' ? 250 : plan?.build || 0))
          this.label(b.at, seconds, '#ebc668', 2.4)
        } else if (b.masons) this.label(b.at, 'Ausbau · ' + time(masonry(s, b.masons)), '#e2cb8e', 6.9)
        else if (b.disruption) {
          const blaze = blazeAt(s, b.at)
          this.label(
            b.at,
            blaze ? 'Es brennt · ' + blaze.heat + ' %' : 'Überfall · ' + time(b.disruption),
            '#ff8760',
            3
          )
        } else if (!b.travel) this.label(b.at, 'Kein Weg', '#ed8c69', 3)
      }
    for (const town of s.towns)
      for (const b of town.buildings)
        if (b && built(b)) {
          const hp = b.kind === 'castle' ? town.castle : b.hp
          const max = b.kind === 'castle' ? a.catalog.castleHp + (town.keep ? a.catalog.keepGain : 0) : 120
          if (hp < max && hp > 0 && (!b.disruption || b.kind === 'castle')) {
            const [x, y] = a.world.screen(b.at, b.kind === 'castle' ? 8.1 : b.kind === 'tower' ? 6.4 : 3.26)
            c.fillStyle = '#192124'
            c.fillRect(x - 25, y - 3, 50, 7)
            c.fillStyle = hp < max * 0.3 ? '#ee663e' : '#ffb65f'
            c.fillRect(x - 24, y - 2, (48 * hp) / max, 5)
          }
        }
    for (const town of s.towns)
      for (const wall of town.walls) {
        const max = strength(a.catalog, wall)
        if (wall.hp >= max) continue
        const p = between(wall.a, wall.b, 0.5)
        const [x, y] = a.world.screen(p, wall.kind === 'gate' ? 3.76 : wall.kind === 'stone' ? 2.91 : 2.08)
        c.fillStyle = '#182328'
        c.fillRect(x - 16, y - 3, 32, 5)
        c.fillStyle = wall.hp < max * 0.35 ? '#ff7755' : '#ffd78f'
        c.fillRect(x - 15, y - 2, (30 * wall.hp) / max, 3)
      }
    s.banners?.posts.forEach((post, i) => {
      const at = a.catalog.posts[i],
        side = post.claimant ?? post.owner
      const [x, y] = a.world.screen(at)
      if (x < -250 || y < -250 || x > w + 250 || y > h + 300) return
      const color = post.contested ? '#ffbf57' : side === null ? '#ffe9ae' : side ? '#ff946d' : '#83d6ff'
      const note = post.contested
        ? ' · Umkämpft'
        : post.claimant !== null
          ? ' · ' + time(a.catalog.claimTicks - post.progress)
          : ''
      this.ring(at, a.catalog.postRadius, color + 'a0', color + '13', 1.8, a.world.landscape.walk(...at))
      // The arms, treasury and clock already occupy the top of the view.
      if (a.world.screen(at, 5.25)[1] < (w < 800 ? 104 : 96)) return
      this.label(at, bannerNames[i] + note, color, 5.25)
      if (post.progress > 0) {
        const [u, v] = a.world.screen(at, 5.25)
        c.fillStyle = '#182328'
        c.fillRect(u - 38, v + 12, 76, 6)
        c.fillStyle = color
        c.fillRect(u - 37, v + 13, (74 * post.progress) / a.catalog.claimTicks, 4)
      }
    })
    if (s.realm && a.catalog.march) {
      const { places } = a.catalog.march
      const camera = a.world.view
      const near = (p: Point) => dist([camera.x, camera.z], p) < camera.distance * 0.8 && a.world.facing(p)
      const height = { abbey: 6.8, ruin: 5.7, hamlet: 6.1, camp: 5.8, port: 6.2, quarry: 5.1, shrine: 4.7 }
      for (const [i, v] of s.realm.visits.entries()) {
        const p = places[i]
        if (!near(p.at) || a.tool || (p.kind === 'ruin' && v.claimed)) continue
        if (!v.known) {
          if (a.panel === 'place' && a.placeIndex === i) {
            this.ring(p.at, 4, '#f9d487d1', '#71381024')
            this.label(p.at, 'Unerkundet', '#efd497', 2)
          }
          continue
        }
        const danger = s.realm.attack?.place === i
        const color = danger ? '#e46535' : v.claimed ? '#8fd4ff' : '#eec788'
        if ((a.panel === 'place' && a.placeIndex === i) || danger) this.ring(p.at, 4.2, color, '#b5865d0c')
        this.label(
          p.at,
          p.name + (danger ? ' · In Gefahr' : v.burnt > s.tick ? ' · Geplündert' : ''),
          color,
          height[p.kind]
        )
      }
      const pilgrims = s.realm.parish.people
      if (pilgrims) {
        if (a.leaf === 'parish' && a.panel === 'goal')
          this.line([pilgrims.at, ...pilgrims.road], '#fff4c9', 2, [5, 6])
        if (pilgrims.wait && near(pilgrims.at))
          this.label(pilgrims.at, pilgrims.wait === 'danger' ? 'Bedrängte Pilger' : 'Kein Weg', '#edd187', 1.72)
      }
      for (const wagon of s.realm.wagons) {
        if (wagon.quest.task === 'watch') continue
        if ((a.leaf === 'requests' || (a.leaf === 'seals' && wagon.quest.seal !== undefined)) && a.panel === 'goal')
          this.line([wagon.at, ...wagon.road], '#f4c769c4', 2, [5, 6])
        if (near(wagon.at) && wagon.wait)
          this.label(
            wagon.at,
            wagon.wait === 'danger' ? 'Überfall' : wagon.wait === 'road' ? 'Kein Weg' : 'Wartet auf Geleit',
            '#f4c769',
            1.8
          )
      }
    }
    const ids = a.ids
    const showArmy =
      a.panel === 'army' || a.panel === 'squads' || s.raid || s.mode === 'duel' || s.mode === 'skirmish'
    const hidden = unseen(s)
    for (const u of s.squads)
      // Beyond the mist there is nothing left to mark. Nor what nobody has seen yet.
      if (
        u.hp &&
        !hidden.has(u.id) &&
        a.world.facing(u.at) &&
        dist(u.at, [a.world.view.x, a.world.view.z]) < 12 + a.world.view.distance * 0.7
      ) {
        const selected = ids.includes(u.id)
        const col = u.side === 0 ? '#9bddff' : '#ff875a'
        if (selected) {
          this.ring(
            u.at,
            u.kind === 'rider' ? 1.76 : 1.1,
            '#ffe076',
            '#f8df7357',
            2,
            u.entrance ? a.world.landscape.soldierY(u) : undefined
          )
          if (u.path.length) this.line([u.at, ...u.path], '#ffe076', 2, [6, 6])
          if (u.trail.length) {
            const ends = [u.path.at(-1) ?? u.at, ...u.trail.map(step => step.at)]
            let from = ends[0]
            for (const step of u.trail) {
              if (!step.way.length) break
              this.line([from, ...step.way], '#ffe8aebe', 1.8, [3, 6])
              from = step.way.at(-1)!
            }
            if (ids[0] === u.id)
              ends.forEach((p, i) => {
                const attack = i > 0 && u.trail[i - 1].target
                this.label(p, attack ? 'Angriff' : String(i + 1), attack ? '#f89d84' : '#ffce66', 0.42)
              })
          }
          if (u.kind === 'spear' && !u.holding && !u.target && (!u.path.length || u.post))
            this.ring(u.post ?? u.at, 6.5, '#b3edbe87', '#91ed9110', 1.2)
          if (ranged(u.kind))
            this.ring(
              u.at,
              (u.kind === 'gun' ? 14 : u.kind === 'crossbow' ? 9.5 : 8) + (u.entrance ? 3 : 0),
              '#fce5a499',
              '#ffdc7f10',
              1.2
            )
        }
        if (showArmy || selected || u.side !== a.side) {
          const [x, y] = a.world.screen(u.at, u.kind === 'rider' ? 2.42 : 1.54, a.world.landscape.soldierY(u))
          c.fillStyle = '#11212c'
          c.fillRect(x - 17, y - 5, 34, 6)
          c.fillStyle = selected ? '#ffe38b' : col
          c.fillRect(x - 16, y - 4, (32 * u.hp) / (engine(u.kind) ? 150 : 120), 3.7)
          if (u.charge) {
            c.fillStyle = u.charge >= 600 ? '#ffb431' : '#f8ead2'
            c.fillRect(x - 16, y + 2, (32 * u.charge) / 600, 2.4)
          }
          if (u.reforming) {
            c.fillStyle = '#f8c070'
            c.fillRect(x - 16, y + 2, 32 * (1 - u.reforming / 18), 2)
          }
          if (u.side !== a.side) {
            c.beginPath()
            c.moveTo(x - 4, y - 13)
            c.lineTo(x, y - 7)
            c.lineTo(x + 4, y - 13)
            c.fill()
          }
        }
      }
    if (a.tool === 'ring') {
      const { corners, closed, plan } = a.girdle
      if (corners?.length && !plan) {
        const p = a.pointer && !closed ? [snap(a.pointer)] : []
        const line = [...corners, ...p, ...(closed || corners.length > 1 ? [corners[0]] : [])]
        this.line(line, '#f5c66da8', 7)
        this.line(line, '#edffad', 2, [4, 5])
        corners.forEach((c, i) => this.ring(c, i ? 0.3 : 0.55, '#edffad', '#edffad66'))
      }
      const { spot, issue } = a.girdle
      if (spot) {
        this.ring(spot, 1.3, '#ff8b67', '#ff3e1a55')
        this.label(spot, issue, '#ff8b67', 1.8)
      }
    } else if (a.tool && a.pointer) {
      const p = snap(a.pointer),
        reason = a.planIssue,
        plan = a.plan
      const color = reason ? '#ff8b67' : plan?.blocked.length ? '#ffc256' : '#edffad'
      if (plan?.building?.path.length) this.line(plan.building.path, '#fcebb4', 2.4, [5, 6])
      for (const i of plan?.blocked ?? []) {
        const b = a.town.buildings[i]
        if (b) this.label(b.at, 'Weg wird gesperrt', '#ff9055', 3.3)
      }
      if (a.tool === 'gable') {
        const end = beside(p, a.facing ?? 0, a.frontage - 1)
        const phi = ((a.facing ?? 0) * Math.PI) / 4,
          c = Math.cos(phi),
          s = Math.sin(phi)
        const corner = ([x, z]: Point, d: number, h: number): Point => [x + c * d + s * h, z - s * d + c * h]
        const front = [corner(p, -1.23, 1.34), corner(end, 1.23, 1.34)]
        this.line([...front, corner(end, 1.23, -1.21), corner(p, -1.23, -1.21), front[0]], color, 2)
        this.line(front, color, 4)
        for (let i = 0; i < a.frontage; i++)
          this.ring(corner(beside(p, a.facing ?? 0, i), 0, 1.98), 0.228, color, color)
      } else if (!lineTool(a.tool)) {
        this.ring(p, radius(a.tool as Kind), color, reason ? '#ff3e1a47' : '#79e0684f')
      } else {
        this.ring(p, 0.36, color, color)
        if (a.from) {
          this.line([a.from, p], reason ? '#ff76569e' : '#f5c66da8', 9)
          this.line([a.from, p], color, 2, [4, 5])
        }
      }
      this.label(
        p,
        reason || a.toolText(p),
        color,
        lineTool(a.tool) ? 1.24 : a.tool === 'tower' || a.tool === 'mill' ? 6.5 : a.tool === 'gable' ? 4.95 : 3.84
      )
    }
    if (a.box) {
      const { x, y, u, v } = a.box
      c.fillStyle = '#ffde981f'
      c.strokeStyle = '#ffeaad'
      c.lineWidth = 1.5
      c.fillRect(x, y, u - x, v - y)
      c.strokeRect(x, y, u - x, v - y)
    }
    if (a.ping) {
      const d = (performance.now() - a.ping.ts) / 691
      if (d >= 1) a.ping = null
      else {
        c.globalAlpha = 1 - d
        this.ring(a.ping.at, 0.54 + d * 0.9, '#ffec92', '#ffe35d49', 3)
        c.globalAlpha = 1
      }
    }
    if (a.from && a.tool && a.pointer && lineTool(a.tool))
      this.ring(between(a.from, snap(a.pointer), 0.5), 0.09, '#f5d78e', '#ffdfa0')
  }
}
