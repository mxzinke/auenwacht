import type { Kind, Fort, Goods, Job } from '../state'

export function escape(text: unknown) {
  return String(text)
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
    .replace(/'/g, '&#39;')
}

const signs = {
  lock: '<rect x="4" y="10" width="16" height="11" rx="2"/><path d="M7 10V7a5 5 0 0 1 10 0v3m-5 4v3"/>',
  trash: '<path d="M3 6h18M9 6V3h6v3m4 0-1 15H6L5 6m5 4v7m4-7v7"/>',
  bed: '<path d="M2 5v15m20 0v-7H2m0 4h20M6 13V9h3a2 2 0 0 1 2 2v2m1-4h6a4 4 0 0 1 4 4"/>',
  mail: '<path d="M8 3 2 6l2 6 3-1-1 10h12l-1-10 3 1 2-6-6-3q-4 6-8 0Z"/><path d="m9 10 1.5 2L12 10l1.5 2 1.5-2m-6 5 1.5 2 1.5-2 1.5 2 1.5-2"/>',
  path: '<circle cx="5" cy="18" r="2"/><circle cx="19" cy="6" r="2"/><path d="M7 18h10a3 3 0 0 0 0-6H7a3 3 0 0 1 0-6h10"/>',
  chest: '<path d="M3 10V8q0-4 4-4h10q4 0 4 4v12H3V10h18M7 4v16M17 4v16m-5-10v4"/>',
  bond: '<path d="M10 15 7 18a3 3 0 1 1-4-4l5-5a3 3 0 0 1 4 0m2 0 3-3a3 3 0 1 1 4 4l-5 5a3 3 0 0 1-4 0m-4 1 8-8"/>',
  bow: '<path d="M3 5q16-1 16 16L3 5Zm1 15L21 3m-6 1 6-1-1 6"/>',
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
  left: '<path d="M15 5l-7 7 7 7"/>',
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
  leave: '<path d="M10 3H4v18h6M9 12h12m-5-5 5 5-5 5"/>',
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
  // The painted wares lie four by four, the houses seven by six.
  const [columns, rows] = klass === 'model' ? [7, 6] : [4, 4]
  const x = ((i % columns) * 100) / (columns - 1),
    y = (Math.floor(i / columns) * 100) / (rows - 1)
  return `<i class="${klass}" aria-hidden="true" style="background-position:${x}% ${y}%"></i>`
}
const ink = 'stroke="#432919" stroke-width="1.6" stroke-linejoin="round"'
const rock = (fill: string, shine: string, flecks: string) =>
  `<path d="M5 27Q4 18 11 14q5-7 13-5 9 2 10 11 2 9-7 12-11 3-18 0-4-2-4-5Z" fill="${fill}" ${ink}/><path d="M9 17q4-6 12-6 7 0 10 6-8-3-12 1-5-2-10-1Z" fill="${shine}"/>${flecks}`
const dot = (x: number, y: number, r: number, c: string) => `<circle cx="${x}" cy="${y}" r="${r}" fill="${c}"/>`
/** Painted wares of the crafts, drawn like the flour sack. The first seven
 * live in the atlas. */
const painted: Record<number, string> = {
  3: '<path d="M17 11 11 4Q20 2 26 4L22 11Q43 34 21 35T17 11" fill="#dbba80" stroke="#432919" stroke-width="1.6"/><path d="M16 12Q3 33 19 33L23 27 20 12" fill="#efe9c9"/><path d="M14 11H24L25 16" stroke="#784221" stroke-width="3"/><path d="M11 29q5-6 13-4t11 6H11Z" fill="#fff6e2"/>',
  7: `<path d="M5 15 19 8l14 7-14 7Z" fill="#e4dccb" ${ink}/><path d="M5 15l14 7v12L5 27Z" fill="#b9ae99" ${ink}/><path d="M19 22l14-7v12l-14 7Z" fill="#938775" ${ink}/><path d="M8 21l3 1.5M9 25l4 2M23 26l6-3M24 30l4-2M12 13l5 2.5" stroke="#6e6252" stroke-width="1.1"/>`,
  8: rock(
    '#7a6f63',
    '#978b7d',
    dot(14, 22, 2.4, '#b9542c') +
      dot(23, 18, 2, '#9a3f22') +
      dot(26, 26, 2.6, '#c4643a') +
      dot(17, 29, 1.6, '#9a3f22')
  ),
  9: rock(
    '#6f6a5f',
    '#8d8778',
    dot(13, 23, 2.4, '#3fae8f') +
      dot(23, 17, 1.9, '#7fd8bb') +
      dot(25, 26, 2.6, '#2f8f74') +
      dot(17, 29, 1.6, '#c77a3c')
  ),
  10: rock(
    '#55525c',
    '#76727e',
    dot(14, 22, 2.2, '#f2f5f8') +
      dot(24, 17, 1.6, '#cfd6df') +
      dot(26, 26, 2.5, '#e7ecf2') +
      dot(17, 29, 1.4, '#b9c2ce')
  ),
  11: '<path d="M4 29l4-9 8-2 4 6-2 8-9 1Z" fill="#2b2523" stroke="#120d0b" stroke-width="1.5" stroke-linejoin="round"/><path d="M16 17l7-8 9 3 2 10-7 5-8-3Z" fill="#332c29" stroke="#120d0b" stroke-width="1.5" stroke-linejoin="round"/><path d="M17 33l3-8 9-1 5 5-3 5-10 1Z" fill="#241f1d" stroke="#120d0b" stroke-width="1.5" stroke-linejoin="round"/><path d="M8 21l4 3m11-14 2 7 7 1M21 26l4 4" stroke="#5f5752" stroke-width="1.3"/>',
  12: `<path d="M9 15l14-4 8 5-14 4Z" fill="#f2ad70" ${ink}/><path d="M9 15l8 5-1 8-9-6Z" fill="#b8652f" ${ink}/><path d="M17 20l14-4-1 7-14 5Z" fill="#d9864a" ${ink}/><path d="M13 15l9-2.5" stroke="#ffe0bd" stroke-width="1.4"/>`,
  13: `<path d="M8 13h22l-3 20H11Z" fill="#8b5b33" ${ink}/><path d="M9.5 20h19M10.5 28h17" stroke="#3d2a1b" stroke-width="1.8"/><ellipse cx="19" cy="13" rx="11" ry="3.6" fill="#161110" ${ink}/><path d="M27 14q1 6-.5 9t-1.8-2q0-4 2.3-7Z" fill="#161110"/><path d="M8 13Q19-1 30 13" stroke="#5a4334" stroke-width="1.5"/>`,
  14: `<path d="M10 7q-3 12 0 24h17q3-12 0-24Z" fill="#a8703f" ${ink}/><path d="M9.2 13h18.6M9.2 25h18.6" stroke="#4b3320" stroke-width="2"/><ellipse cx="18.5" cy="7" rx="8.5" ry="2.6" fill="#7b4f2b" ${ink}/><path d="M24 34q2-6 6-6 4 1 5 6Z" fill="#1f1b19"/><circle cx="31" cy="25" r="1" fill="#1f1b19"/>`,
  15: '<path d="M8 34 27 6" stroke="#6b4423" stroke-width="2.8" stroke-linecap="round"/><path d="M23 12q9 0 11 9-6-4-13-2Z" fill="#d4dbe1" stroke="#432919" stroke-width="1.4" stroke-linejoin="round"/><path d="M22 13l-5-2 2-3Z" fill="#aab3bb" stroke="#432919" stroke-width="1.2"/><path d="M26 7l5-5-1 7Z" fill="#e6ebef" stroke="#432919" stroke-width="1.2" stroke-linejoin="round"/>',
  16: '<path d="M17 9h4v24h-4Z" fill="#8b5a32" stroke="#432919" stroke-width="1.5"/><path d="M4 16Q19 5 34 16" stroke="#5c3a1e" stroke-width="3.2" stroke-linecap="round"/><path d="M4.500 16 19 23l14.500-7" stroke="#efe5cd" stroke-width="1.1"/><path d="M15.500 6h7l-1 3h-5Z" fill="#9aa3ab" stroke="#432919" stroke-width="1.2"/><path d="M19 23v6" stroke="#2f241c" stroke-width="1.4"/>',
  18: `<path d="M4 24l26-8 4 3-26 8Z" fill="#d9a468" ${ink}/><path d="M4 24l4 3v4l-4-3Z" fill="#a8743f" ${ink}/><path d="M8 27l26-8v4L8 31Z" fill="#c08a52" ${ink}/><path d="M6 16l24-7 4 3-24 7Z" fill="#e3b57b" ${ink}/><path d="M10 19l24-7v4l-24 7Z" fill="#c99659" ${ink}/><path d="M14 22l14-4M12 13l12-3.5" stroke="#8a5a2e" stroke-width="1"/>`,
  19: `<path d="M19 4q9 5 8 16-1 10-8 14-7-4-8-14-1-11 8-16Z" fill="#8cc152" ${ink}/><path d="M12 13q7 3 14 0M11 20q8 4 16 0M13 27q6 3 12 0" stroke="#5d8a2f" stroke-width="1.5" fill="none"/><path d="M19 4q2-3 5-2" stroke="#5d8a2f" stroke-width="1.6" fill="none"/>`,
  20: `<path d="M8 12h18v20q-9 3-18 0Z" fill="#c9862f" ${ink}/><path d="M26 15h3q4 0 4 5t-4 6h-3" stroke="#432919" stroke-width="2.4" fill="none"/><path d="M7 12q0-6 5-5 2-4 7-2 5-3 8 2 3 1 1 5Z" fill="#fff6e2" ${ink}/><path d="M12 17v12M17 17v13M22 17v12" stroke="#a96a22" stroke-width="1.3"/>`,
  21: `<path d="M19 6q3-3 7-2" stroke="#5d8a2f" stroke-width="1.8" fill="none"/><path d="M21 5q6-1 8 4-5 1-8-4Z" fill="#7fb24a" stroke="#432919" stroke-width="1"/>${[
    [13, 11],
    [19, 11],
    [25, 11],
    [16, 17],
    [22, 17],
    [13, 23],
    [19, 23],
    [25, 23],
    [16, 29],
    [22, 29],
    [19, 34],
  ]
    .map(([x, y]) => `<circle cx="${x}" cy="${y - 1}" r="3.6" fill="#7d3f8f" stroke="#3a1c43" stroke-width="1"/>`)
    .join('')}`,
  22: `<path d="M15 4h8v7q6 4 6 11v12H9V22q0-7 6-11Z" fill="#6b1f2e" ${ink}/><path d="M9 22h20v7H9Z" fill="#efe5cd" stroke="#432919" stroke-width="1.2"/><path d="M14.500 2h9v3h-9Z" fill="#8b5a32" ${ink}/><path d="M13 14q-2 3-2 6" stroke="#b9506a" stroke-width="1.5" fill="none"/>`,
  23: `<path d="M9 26q-5-1-4-6 0-5 5-5 1-6 7-6 5-3 9 1 6 0 6 6 4 2 3 6-1 5-6 5-3 4-9 3-5 2-9-1Z" fill="#f4efe3" ${ink}/><path d="M12 19q3-3 6 0t6 0M11 25q4-3 8 0t7-1" stroke="#c9bfa8" stroke-width="1.4" fill="none"/>`,
  24: `<path d="M10 6q4 3 9 1 5 2 9-1 1 6 4 8-3 5-1 10-3 5-3 11-5-2-9 0-4-2-9 0 0-6-3-11 2-5-1-10 3-2 4-8Z" fill="#a06a3d" ${ink}/><path d="M14 14q5 3 10 0M13 24q6 3 12 0" stroke="#7a4b26" stroke-width="1.3" fill="none"/>`,
  25: `<path d="M6 13q13-6 26 0v14q-13-6-26 0Z" fill="#8a4e26" ${ink}/><ellipse cx="6" cy="20" rx="3.6" ry="7" fill="#6e3b1b" ${ink}/><path d="M6 15q2 5 0 10" stroke="#a96a3c" stroke-width="1.3" fill="none"/><path d="M14 11v15M22 11v15" stroke="#c9a368" stroke-width="2"/>`,
  26: `<path d="M5 14l22-6 6 4-22 6Z" fill="#6f8fc2" ${ink}/><path d="M5 14l6 4v14l-6-4Z" fill="#41608f" ${ink}/><path d="M11 18l22-6v14l-22 6Z" fill="#557ab0" ${ink}/><path d="M14 21l16-4.500M14 26l16-4.500" stroke="#a9c1e4" stroke-width="1.2"/>`,
  17: '<g transform="rotate(38 19 19)"><path d="M17.200 3h3.600v21h-3.600Z" fill="#e2e7eb" stroke="#432919" stroke-width="1.4"/><path d="M17.200 3 19 .5 20.800 3Z" fill="#e2e7eb"/><path d="M19 4v19" stroke="#aab4bd" stroke-width="1"/><path d="M11.500 23.500h15v3h-15Z" fill="#c08f34" stroke="#432919" stroke-width="1.3"/><path d="M17.700 26.500h2.600v6h-2.600Z" fill="#5b3720"/><circle cx="19" cy="34" r="2.100" fill="#c08f34" stroke="#432919" stroke-width="1.2"/></g>',
}
/** Pieces of the drill ground and the gun founders that are no wares. */
const gear = {
  gun: `<path d="M5 17 27 9l3 7-22 8Z" fill="#5e6167" ${ink}/><path d="M27 9l5-1 1 6-3 2Z" fill="#43464b" ${ink}/><circle cx="13" cy="27" r="6" fill="#8b5a32" ${ink}/><circle cx="13" cy="27" r="1.6" fill="#432919"/><path d="M13 21v12M7 27h12" stroke="#5c3a1e" stroke-width="1.2"/>`,
  antlers:
    '<path d="M19 33V21M19 23Q9 22 8 8M9.500 16Q5 15 4 10M12 20Q7 21 5 18M19 23Q29 22 30 8M28.500 16Q33 15 34 10M26 20Q31 21 33 18" fill="none" stroke="#5a3c12" stroke-width="5" stroke-linecap="round"/><path d="M19 33V21M19 23Q9 22 8 8M9.500 16Q5 15 4 10M12 20Q7 21 5 18M19 23Q29 22 30 8M28.500 16Q33 15 34 10M26 20Q31 21 33 18" fill="none" stroke="#e8c88e" stroke-width="2.4" stroke-linecap="round"/>',
  cross:
    '<path d="M16 3h6v9h9v6h-9v17h-6V18H7v-6h9Z" fill="#e0b54a" stroke="#5a3c12" stroke-width="1.6" stroke-linejoin="round"/>',
}
const picture = (body: string, klass = 'relic') =>
  `<svg class="${klass}" viewBox="0 0 38 38" aria-hidden="true">${body}</svg>`
/** Rendered from the houses themselves by scripts/portraits.mjs, in this order. */
const sheet = [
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
  'mason',
  'kiln',
  'smelter',
  'armoury',
  'drill',
  'powder',
  'minster',
  'sawmill',
  'hops',
  'brewery',
  'tavern',
  'vineyard',
  'press',
  'sheepfold',
  'tannery',
  'weaver',
  'barn',
  'hunter',
]
export const art = (kind: Kind | Fort | 'road' | 'building' | 'rider') => {
  const at = sheet.indexOf(kind)
  return symbol(at < 0 ? sheet.indexOf('building') : at, 'model')
}
export const goodIcon = (i: number) => (painted[i] ? picture(painted[i]) : symbol([0, 1, 2, -1, 3, 4, 5][i] ?? 15))
export const gearIcon = (k: keyof typeof gear) => picture(gear[k])
/** Residents and the watch, which the HUD counts beside the wares. */
export const folkIcon = () => symbol(6)
export const helmIcon = () => symbol(7)
/** Every company and every order of the castle, as a small picture. */
export function jobImage(job: Job) {
  return job === 'keep' || job === 'repair'
    ? symbol(12)
    : job === 'infirmary'
      ? art('house')
      : job === 'rider'
        ? art('rider')
        : job === 'ram'
          ? art('timber')
          : job === 'gun'
            ? gearIcon('gun')
            : job === 'cauldron'
              ? goodIcon(13)
              : job === 'sword' || job === 'halberd' || job === 'crossbow'
                ? goodIcon(job === 'sword' ? 17 : job === 'halberd' ? 15 : 16)
                : symbol(job === 'shield' ? 11 : job === 'spear' || job === 'mail' ? 7 : 8)
}
export const goods = [
  'Holz',
  'Stein',
  'Korn',
  'Mehl',
  'Speise',
  'Eisen',
  'Taler',
  'Quader',
  'Eisenerz',
  'Kupfererz',
  'Silbererz',
  'Holzkohle',
  'Kupfer',
  'Pech',
  'Pulver',
  'Hellebarden',
  'Armbrüste',
  'Schwerter',
  'Bretter',
  'Hopfen',
  'Bier',
  'Trauben',
  'Wein',
  'Wolle',
  'Häute',
  'Leder',
  'Tuch',
]
export function cost(amounts: Goods, stock?: Goods) {
  return `<span class="cost">${amounts.map((n, i) => (n ? `<span class="${stock && stock[i] < n ? 'short' : ''}" ${hint(n + ' ' + goods[i] + (stock && stock[i] < n ? ' · Vorrat ' + stock[i] : ''))}>${goodIcon(i)}${n}</span>` : '')).join('')}</span>`
}
export const can = (price: Goods, stock: Goods) => price.every((n, i) => n <= stock[i])
export const describe = (price: Goods) => price.flatMap((n, i) => (n ? [`${n} ${goods[i]}`] : [])).join(' · ')
export const action = (act: string, label: string, content: string, klass = '', disabled = false, tip = label) =>
  `<button type="button" class="${klass}" data-do="${act}" aria-label="${escape(label)}" ${tip ? `data-tip="${escape(tip)}"` : ''} ${disabled ? 'disabled' : ''}>${content}</button>`
export const iconBtn = (act: string, label: string, sign: Sign, klass = '') =>
  action(act, label, svg(sign), 'icon-button ' + klass)
export const rule = '<div class="rule" aria-hidden="true"><i></i></div>'

export const hint = (text: string) => `aria-label="${escape(text)}" data-tip="${escape(text)}"`
export const help = (text: string) =>
  `<button type="button" class="icon-button explain" ${hint(text)}>${svg('help')}</button>`
export const stat = (icon: Sign, label: string, value: string | number = '', short = false) =>
  `<span class="stat${short ? ' short' : ''}" ${hint(label + (value !== '' ? ' · ' + value : ''))}>${svg(icon)}${escape(value)}</span>`
export const stats = (...parts: string[]) => '<div class="stats">' + parts.join('') + '</div>'
export const beds = (free: number, need = 0) =>
  !need && free < 0
    ? stat(
        'bed',
        'Schlafen im Stroh und ziehen niemandem das Bett weg. Neue Familien kommen erst mit neuen Häusern',
        -free + ' ohne Bett',
        true
      )
    : stat('bed', 'Freie Wohnplätze' + (need ? ' / benötigt' : ''), need ? free + '/' + need : free, free < need)
export const toggle = (act: string, label: string, hintText: string, on: boolean, caption = label) =>
  `<button type="button" class="toggle" role="switch" aria-checked="${on}" data-do="${act}" aria-label="${escape(label)}" data-tip="${escape([label, hintText].filter(Boolean).join(' · '))}"><b>${caption}</b><i></i></button>`
