import type { App } from '../app'
import { action, cost, can, describe, escape, svg, type Sign } from './icons'

export const btn = (id: string, label: string, primary = false, disabled = false, tip = '') =>
  action(id, label, label, 'choice' + (primary ? ' primary' : ''), disabled, tip)
export const row = (...items: string[]) => '<div class="row">' + items.join('') + '</div>'
export const note = (s: string) => '<p class="hint">' + s + '</p>'
export const band = (a: string, b: string) => '<div class="spread"><b>' + a + '</b><span>' + b + '</span></div>'
export const meter = (progress: number) =>
  '<span class="meter"><i style="width:' + Math.min(100, Math.max(0, progress * 100)) + '%"></i></span>'
export function card(head: string, body: string, cls = '') {
  return '<section class="edict ' + cls + '"><h3>' + head + '</h3>' + body + '</section>'
}
export function paid(
  a: App,
  id: string,
  label: string,
  price: number[],
  enabled = true,
  reason = '',
  primary = true
) {
  return (
    '<div class="payment">' +
    cost(price, a.town.stock) +
    action(
      id,
      label,
      label + reason,
      'choice' + (primary ? ' primary' : ''),
      !enabled || !can(price, a.town.stock),
      label + ' · ' + describe(price)
    ) +
    '</div>'
  )
}

/** The key keeps an open fold tied to its subject across live HUD updates. */
export function fold(key: string, title: string, body: string, sign: Sign = 'book', trailing = '') {
  return `<details class="foldout" data-fold="${escape(key)}"><summary>${svg(sign)}<b>${title}</b>${trailing}${svg('down')}</summary>${body}</details>`
}
