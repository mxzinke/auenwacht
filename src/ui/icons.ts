import type { Kind, Fort, Goods } from '../state'

export function escape(text: unknown) {
  return String(text)
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
    .replace(/'/g, '&#39;')
}

const signs = {
  orbitLeft:
    '<path d="M8 5 3 10l5 4M4 10Q11 4 18 10C25 16 15 21 9 18"/><circle cx="12" cy="12" r="1" fill="currentColor"/>',
  orbitRight:
    '<path d="m16 5 5 5-5 4M20 10Q13 4 6 10C-1 16 9 21 15 18"/><circle cx="12" cy="12" r="1" fill="currentColor"/>',
  hammer: '<path d="m3.5 20.500 9.200-9.200M9.500 6.500l3-3q3 .2 5 2l3.500 3.500-3 3-2-1.300-1.700 1.700z"/>',
  letter:
    '<path d="M3 5.500h18v13H3zM3.500 6l8.500 7 8.500-7"/><circle cx="12" cy="13" r="2.300" fill="currentColor" stroke="none"/>',
  heart:
    '<path d="M12 20.500C5 15.500 2.500 12 2.500 8.500A4.700 4.700 0 0 1 12 6.700a4.700 4.700 0 0 1 9.500 1.800c0 3.500-2.500 7-9.500 12Z" fill="currentColor"/>',
  quill: '<path d="M20 3C12 3.500 7 8 5.500 15.500L4 21M5.500 15.500c6 .8 11.500-3 14.500-12.500M9 13l5-5"/>',
  tablet: '<path d="M4 3h16v18H4zM8 7h8m-8 4h8m-8 4h5"/>',
  map: '<path d="M2 5l7-3 6 3 7-3v17l-7 3-6-3-7 3zM9 2v17M15 5v17"/>',
  play: '<path d="M6 4L20 12 6 20Z" fill="currentColor"/>',
  pause: '<path d="M6 4h3.5v16H6zM14.5 4H18v16h-3.5z" fill="currentColor"/>',
  faster: '<path d="M3 5L12 12 3 19ZM12 5L21 12 12 19Z" fill="currentColor"/>',
  fastest: '<path d="M1 6L8 12 1 18ZM8.5 6L15.5 12 8.5 18ZM16 6L23 12 16 18Z" fill="currentColor"/>',
  share: '<path d="M12 15V2m-4 4 4-4 4 4M7 9H4v13h16V9h-3"/>',
  download: '<path d="M12 3v12m-5-5 5 5 5-5M4 16v5h16v-5"/>',
  up: '<path d="M5 15l7-7 7 7"/>',
  down: '<path d="M5 9l7 7 7-7"/>',
  right: '<path d="M9 5l7 7-7 7"/>',
  close: '<path d="m5 5 14 14M19 5 5 19"/>',
  check: '<path d="m4 12 5 5 11-11"/>',
  plus: '<path d="M12 5v14M5 12h14"/>',
  minus: '<path d="M5 12h14"/>',
  menu: '<path d="M3 6h18M3 12h18M3 18h18"/><path d="M5 4v4M18 10v4M8 16v4"/>',
  crown:
    '<path d="m3 7 4.9 4.4L12 4l4.1 7.4L21 7l-2.4 10H5.4Z"/><path d="M5.5 20h13M12 12v1"/><circle cx="2.9" cy="6.4" r=".7"/><circle cx="21.1" cy="6.4" r=".7"/><circle cx="12" cy="3.3" r=".8"/>',
  sound: '<path d="M3 9h4l5-4v14l-5-4H3ZM16 8a6 6 0 0 1 0 8M18.5 5a10 10 0 0 1 0 14"/>',
  mute: '<path d="M3 9h4l5-4v14l-5-4H3ZM16 9l6 6M22 9l-6 6"/>',
  sun: '<circle cx="12" cy="12" r="4.25" fill="currentColor"/><path d="M12 1v3m0 16v3M1 12h3m16 0h3M4 4l2.3 2.3m11.4 11.4L20 20M4 20l2.3-2.3M17.7 6.3 20 4"/>',
  moon: '<path d="M20 15a9 9 0 0 1-11-12A9.4 9.4 0 1 0 20 15Z" fill="currentColor"/>',
  eye: '<path d="M1.5 12C5 6.5 8.5 5 12 5s7 1.5 10.5 7C19 17.5 15.5 19 12 19S5 17.5 1.5 12Z"/><circle cx="12" cy="12" r="3.25"/>',
  people:
    '<circle cx="8.5" cy="7" r="3.5"/><path d="M1.5 20v-1a7 6 0 0 1 14 0v1M15 4a3.5 3.5 0 0 1 0 7m2 2a6 5 0 0 1 5 5v2"/>',
  center: '<path d="M3 8V3h5m8 0h5v5m0 8v5h-5m-8 0H3v-5"/><circle cx="12" cy="12" r="4"/>',
  full: '<path d="M3 9V3h6m6 0h6v6m0 6v6h-6m-6 0H3v-6"/>',
  home: '<path d="M3 4v17h18V4h-4v4h-3V4h-4v4H7V4zM10 21v-6a2 2 0 0 1 4 0v6"/>',
  aim: '<circle cx="12" cy="12" r="8"/><path d="M12 0v7m0 10v7M0 12h7m10 0h7"/><circle cx="12" cy="12" r="1"/>',
  info: '<circle cx="12" cy="12" r="9.5"/><path d="M10 11h2v6m-2 0h4m-2-10v.3"/>',
  help: '<circle cx="12" cy="12" r="9.5"/><path d="M9 9a3 3 0 1 1 4 2.8c-1 .4-1 1-1 1.8M12 17v.2"/>',
  expand: '<path d="M5 10V5h5m4 0h5v5m0 4v5h-5m-4 0H5v-5M4 4l6 6m4 4 6 6"/>',
  stop: '<path d="M6 6h12v12H6z" fill="currentColor"/>',
  sword: '<path d="m4 20 4-4M4 12l8 8m-4-7L18 3l3-.2-.3 3L11 16"/>',
  shield: '<path d="M12 2C8 5 6 5 3 5c0 10 2.5 13 9 17 6.5-4 9-7 9-17-3 0-5 0-9-3Zm0 1v18"/>',
  arrow: '<path d="M3 12h17m-6-6 6 6-6 6"/>',
  time: '<circle cx="12" cy="12" r="9"/><path d="M12 7v5l3 2"/>',
  mark: '<path d="M5 22V2m1 2q4-3 8-1t7 0v10q-4 2-7-1t-8 1"/>',
  reset: '<path d="M4 5v6h6M4 10a8.3 8.3 0 1 1 2 8"/>',
  save: '<path d="M4 3h12l5 5v13H4zM8 3v6h8V3M8 21v-7h9v7"/>',
  trade: '<path d="M2 7h18l-4-4M22 17H4l4 4"/>',
  book: '<path d="M2 4q6-2 10 1 4-3 10-1v16q-6-2-10 1-4-3-10-1zM12 5v16"/>',
  back: '<path d="M21 12H4m7-7-7 7 7 7"/>',
  spark: '<path d="m12 2 2.8 7.1 7.2 2.9-7.2 2.8L12 22l-2.8-7.2L2 12l7.2-2.9Z" fill="currentColor"/>',
}
export type Sign = keyof typeof signs
export const svg = (name: Sign) =>
  `<svg class="sign" aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round">${signs[name]}</svg>`
export function symbol(i: number, klass = 'relic') {
  return `<i class="${klass}" aria-hidden="true" style="background-position:${((i % 4) * 100) / 3}% ${(Math.floor(i / 4) * 100) / (klass === 'model' ? 5 : 3)}%"></i>`
}
export const art = (kind: Kind | Fort | 'road' | 'building' | 'rider') =>
  symbol(
    [
      'woodcutter',
      'quarry',
      'farm',
      'mill',
      'bakery',
      'mine',
      'house',
      'smithy',
      'tower',
      'castle',
      'market',
      'timber',
      'stone',
      'gate',
      'road',
      'building',
      'stable',
      'rider',
      'church',
      'gable',
      'fisher',
    ].indexOf(kind),
    'model'
  )
export const goodIcon = (i: number) =>
  i === 3
    ? '<svg class="relic" viewBox="0 0 38 38" aria-hidden="true"><path d="M17 11 11 4Q20 2 26 4L22 11Q43 34 21 35T17 11" fill="#dbba80" stroke="#432919" stroke-width="1.6"/><path d="M16 12Q3 33 19 33L23 27 20 12" fill="#efe9c9"/><path d="M14 11H24L25 16" stroke="#784221" stroke-width="3"/><path d="M11 29q5-6 13-4t11 6H11Z" fill="#fff6e2"/></svg>'
    : symbol([0, 1, 2, -1, 3, 4, 5, 6, 7][i])
export const goods = ['Holz', 'Stein', 'Korn', 'Mehl', 'Speise', 'Eisen', 'Taler', 'Einwohner', 'Wache']
export function cost(amounts: Goods, stock?: Goods) {
  return `<span class="cost">${amounts.map((n, i) => (n ? `<span class="${stock && stock[i] < n ? 'short' : ''}" aria-label="${n} ${goods[i]}">${goodIcon(i)}${n}</span>` : '')).join('')}</span>`
}
export const can = (price: Goods, stock: Goods) => price.every((n, i) => n <= stock[i])
export const describe = (price: Goods) => price.flatMap((n, i) => (n ? [`${n} ${goods[i]}`] : [])).join(' · ')
export const action = (act: string, label: string, content: string, klass = '', disabled = false, tip = label) =>
  `<button type="button" class="${klass}" data-do="${act}" aria-label="${escape(label)}" ${tip ? `data-tip="${escape(tip)}"` : ''} ${disabled ? 'disabled' : ''}>${content}</button>`
export const iconBtn = (act: string, label: string, sign: Sign, klass = '') =>
  action(act, label, svg(sign), 'icon-button ' + klass)
export const rule = '<div class="rule" aria-hidden="true"><i></i></div>'
export const toggle = (act: string, label: string, hint: string, on: boolean) =>
  '<button type="button" class="toggle" role="switch" aria-checked="' +
  on +
  '" data-do="' +
  act +
  '"><span><b>' +
  label +
  '</b>' +
  (hint ? '<small>' + hint + '</small>' : '') +
  '</span><i></i></button>'
