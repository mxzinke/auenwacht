import { landName } from './names'
import type { App } from '../app'
import { type Point, clamp, dist, homes, mix, time } from '../state'
import { explored, season, seats } from '../realm'
import { hash, Random, tau, noise } from '../world/random'
import { action, escape, iconBtn, svg } from './icons'
import { placeNames } from './fief'
import { lordColours } from './feud'
import { plotMarks, unseen } from './plots'
import type { LandmarkKind } from '../world/landmarks'

const emblems: Record<LandmarkKind | 'home', string> = {
  home: 'M2 3h4v4h4V3h4v4h4V3h4v18H2ZM9 21v-6a3 3 0 0 1 6 0v6',
  ruin: 'M3 21V5h4v4h4V5h4v4h5l-3 5 4 2v5H3ZM7 13h2v3H7Z',
  abbey: 'M10 3h4m-2-2v6m-8 7 8-7 8 7v7H4Zm6 7v-4a2 2 0 1 1 4 0v4',
  hamlet: 'M2 12 12 3l10 9M5 10v11h14V10M9 21v-7h6v7',
  shrine: 'M12 2v18M6 7h12M6 21h12',
  camp: 'M1 21 14 2m9 19L10 2M1 21h22m-15 0 4-8 4 8',
  quarry: 'M3 10Q12-2 21 9Q13 4 5 13ZM12 6l8 14-3 1-7-13Z',
  port: 'M4 13h16l-3 5H7Zm8 0V2l7 8h-7M2 21q3-2 5 0t5 0 5 0 5 0',
}
const badge = (k: LandmarkKind | 'home') =>
  '<svg class="location" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linejoin="round" stroke-linecap="round"><path d="' +
  emblems[k] +
  '"/></svg>'
export function mapView(a: App) {
  const s = a.state,
    r = s.realm!,
    m = a.catalog.march!,
    g = a.catalog.ground
  const pct = ([x, z]: Point) =>
    'left:' + ((x - g.x0) * 100) / (g.w - 1) + '%;top:' + ((z - g.z0) * 100) / (g.h - 1) + '%'
  const goal = r.attack?.place
  const dot = (
    p: Point,
    act: string,
    label: string,
    k: LandmarkKind | 'home' | null,
    status: string,
    tip: string,
    legend = ''
  ) =>
    '<button type="button" class="cartouche ' +
    status +
    '" data-do="' +
    act +
    '" style="' +
    pct(p) +
    '" data-tip="' +
    escape(tip) +
    '" aria-label="' +
    escape(label) +
    '">' +
    (k ? badge(k) : svg('spark')) +
    (legend ? '<span>' + escape(legend) + '</span>' : '') +
    '</button>'
  const terrain = m.places
    .map((p, i) => {
      const v = r.visits[i]
      const remote = 'Unbekannter Ort ' + (i + 1)
      const caption = landName(a.town, p)
      const type = v.claimed && p.kind === 'ruin' ? 'home' : p.kind
      const tag =
        goal === i
          ? 'trouble'
          : v.claimed
            ? 'held'
            : v.burnt > s.tick
              ? 'trouble'
              : p.kind === 'camp'
                ? 'camp'
                : 'known'
      return v.known
        ? dot(
            p.at,
            'visit:' + i,
            caption,
            type,
            tag,
            caption + ' · ' + (type === 'home' ? 'Burg' : placeNames[p.kind]),
            caption
          )
        : dot(p.at, 'visit:' + i, remote, null, 'rumour', 'Bericht eines Reisenden · Erkunden')
    })
    .join('')
  const feud = r.feuds.current
  const lord = feud ? m.feuds.lords[feud.lord] : undefined
  const colour = lord ? ';--lord:' + lordColours[lord.key] : ''
  const hidden = unseen(s)
  const soldiers =
    s.squads
      .filter(u => u.hp && !hidden.has(u.id))
      .map(u =>
        feud?.attackers.includes(u.id)
          ? '<i class="map-unit lord" style="' + pct(u.at) + colour + '"></i>'
          : '<i class="map-unit side-' + u.side + '" style="' + pct(u.at) + '"></i>'
      )
      .join('') +
    (feud?.camp && lord && feud.stage !== 'marching'
      ? dot(
          feud.camp,
          'feud-look',
          'Lager von ' + lord.name,
          'camp',
          'feud-camp',
          'Lager von ' + lord.name,
          ''
        ).replace('style="', 'style="--lord:' + lordColours[lord.key] + ';')
      : '') +
    plotMarks(a, pct)
  const villages = seats(s).length
  const title =
    '<header class="dialog-top"><span></span><h2>Die Hirschmark</h2>' +
    iconBtn('dismiss', 'Schließen', 'close', 'tiny') +
    '</header>'
  const count = r.visits.filter(v => v.known).length
  const summary =
    season(s, m) +
    ' · ' +
    count +
    ' von ' +
    m.places.length +
    ' Orten entdeckt · ' +
    villages +
    (villages === 1 ? ' Burg' : ' Burgen')
  const hint = a.ids.length ? 'Wählt das Ziel Eurer Schar.' : 'Wählt einen Stern, um den Ort zu erkunden.'
  return (
    title +
    '<div class="map-subhead">' +
    summary +
    '</div><div class="atlas-frame"><div class="atlas"><canvas id="chart" width="1216" height="976" aria-label="Wege durch die Hirschmark"></canvas>' +
    terrain +
    dot(
      homes[0],
      'home',
      a.homeName,
      'home',
      goal === null && s.raid ? 'trouble' : 'held',
      'Zur Stammburg',
      a.homeName
    ) +
    soldiers +
    '<div class="rose"><i></i>N</div></div></div><div class="map-hint">' +
    svg('spark') +
    hint +
    (r.attack
      ? action(
          'map-relief',
          'Zur Gefahr',
          svg('sword') + ' Überfall ' + (r.attack.arrives > s.tick ? time(r.attack.arrives - s.tick) : ''),
          'choice primary',
          false,
          ''
        )
      : '') +
    '</div>'
  )
}
// Draw the actual navigation surface in two inks. Hills, green washes,
// forest marks and cart tracks are built from the same world data as play.
export function drawChart(a: App) {
  const el = document.querySelector<HTMLCanvasElement>('#chart')
  if (!el || el.dataset.ready) return
  const g = a.catalog.ground,
    r = a.state.realm!,
    land = a.world.landscape
  const cx = el.getContext('2d')!,
    w = el.width,
    h = el.height
  const px = (x: number) => (x - g.x0) * 4,
    py = (z: number) => (z - g.z0) * 4
  const pos = (p: Point): Point => [px(p[0]), py(p[1])]
  const fog = (x: number, z: number) => {
    const u = (x - g.x0) / 4,
      v = (z - g.z0) / 4
    const x0 = g.x0 + 4 * Math.floor(u),
      z0 = g.z0 + 4 * Math.floor(v)
    const f = (xx: number, zz: number) => Number(explored(r, g, xx, zz))
    return mix(mix(f(x0, z0), f(x0 + 4, z0), u % 1), mix(f(x0, z0 + 4), f(x0 + 4, z0 + 4), u % 1), v % 1)
  }
  const img = cx.createImageData(w, h),
    b = img.data
  const swatches = [
    [164, 179, 93],
    [78, 128, 68],
    [165, 145, 102],
    [191, 109, 66],
    [92, 154, 158],
    [206, 171, 83],
    [147, 127, 99],
    [179, 148, 106],
  ]
  const rnd = new Random(728)
  for (let j = 0, k = 0; j < h; j++)
    for (let i = 0; i < w; i++, k += 4) {
      const x = g.x0 + i / 4,
        z = g.z0 + j / 4,
        y = land.y(x, z),
        kind = land.zone(x, z)
      const hillshade = clamp(land.y(x - 0.6, z - 0.6) - y, -1, 1) * 32
      const coverage = fog(x, z),
        paper = 185 + 13 * noise(x * 0.12, z * 0.14) + 8 * noise(x * 0.39, z * 0.47)
      const pigment = swatches[kind]
      const edge = Math.min(i, j, w - i, h - j)
      const tone = hillshade + 16 * (hash(i, j) - 0.5) - 49 * Math.exp(-edge * 0.09)
      const contour = y > 3.1 && y % 1.6 < 0.11 ? -13 : 0
      const alpha = (kind === 4 ? 0.54 : kind === 1 ? 0.26 : 0.17) + coverage * (kind === 4 ? 0.4 : 0.66)
      for (let c = 0; c < 3; c++) b[k + c] = mix(paper + [29, -10, -63][c], pigment[c], alpha) + tone + contour
      b[k + 3] = 255
    }
  cx.putImageData(img, 0, 0)
  cx.lineCap = cx.lineJoin = 'round'
  for (let i = 0; i < 11000; i++) {
    const x = rnd.n(g.x0, g.x0 + g.w - 1),
      z = rnd.n(g.z0, g.z0 + g.h - 1),
      zone = land.zone(x, z)
    const u = px(x),
      v = py(z)
    if (zone === 1 && rnd.chance(0.51)) {
      const size = rnd.n(5, 11)
      cx.fillStyle = explored(r, g, x, z) ? '#163d2499' : '#5f542a54'
      cx.beginPath()
      cx.moveTo(u, v - size)
      cx.lineTo(u + size * 0.43, v - 1)
      cx.lineTo(u - size * 0.43, v - 1)
      cx.closePath()
      cx.fill()
      cx.fillRect(u - 0.63, v - 2, 1.26, 3)
    } else if (zone === 4) {
      cx.fillStyle = '#ffefa46b'
      cx.fillRect(u, v, rnd.n(2, 8), 1.25)
    } else if (zone === 6 && rnd.chance(0.26)) {
      cx.strokeStyle = '#5e441e69'
      cx.lineWidth = 1.5
      cx.beginPath()
      cx.moveTo(u - 7, v)
      cx.lineTo(u, v - 11)
      cx.lineTo(u + 8, v)
      cx.stroke()
    }
  }
  for (const way of g.ways) {
    cx.strokeStyle = '#84502097'
    cx.lineWidth = 2.3
    cx.setLineDash([6, 4])
    cx.beginPath()
    for (const p of way) cx.lineTo(...pos(p))
    cx.stroke()
  }
  cx.setLineDash([])
  for (const path of a.town.paving) {
    cx.strokeStyle = '#544d42'
    cx.lineWidth = 3.5
    cx.beginPath()
    for (const p of path) cx.lineTo(...pos(p))
    cx.stroke()
  }
  for (const { b } of seats(a.state)) {
    cx.fillStyle = '#103a7e12'
    cx.strokeStyle = '#344460c7'
    cx.lineWidth = 2.3
    cx.setLineDash([9, 6])
    cx.beginPath()
    cx.arc(...pos(b.at), a.catalog.march!.reach[b.rank] * 4, 0, tau)
    cx.fill()
    cx.stroke()
  }
  cx.lineWidth = 3.6
  for (const u of a.units) {
    if (!u.hp) continue
    const path = [u.at, ...u.path, ...u.trail.flatMap(t => t.way)]
    if (path.length > 1) {
      cx.strokeStyle = '#1a3e6dcc'
      cx.beginPath()
      for (const p of path) cx.lineTo(...pos(p))
      cx.stroke()
    }
  }
  cx.setLineDash([])
  cx.strokeStyle = '#583918aa'
  cx.lineWidth = 2
  cx.strokeRect(8, 8, w - 16, h - 16)
  const view = a.world.view
  if (dist([view.x, view.z], homes[0]) > 10) {
    cx.strokeStyle = '#fff5cf'
    cx.lineWidth = 3
    cx.beginPath()
    cx.arc(px(view.x), py(view.z), 12, 0, tau)
    cx.stroke()
  }
  el.dataset.ready = 'true'
  el.onclick = e => {
    const rect = el.getBoundingClientRect()
    const at: Point = [
      g.x0 + ((e.clientX - rect.left) / rect.width) * (g.w - 1),
      g.z0 + ((e.clientY - rect.top) / rect.height) * (g.h - 1),
    ]
    a.dismiss()
    a.world.lookAt(at, 47)
  }
}
