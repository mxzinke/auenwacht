import { portrait } from './works'

type Expression = 'calm' | 'pleased' | 'stern' | 'sad'

const paintings = { calm: 'vogt', pleased: 'vogt_froh', stern: 'vogt_ernst', sad: 'vogt_still' }

export function steward(expression: Expression = 'calm') {
  return `<span class="steward"><img src="${portrait(paintings[expression])}" alt="Burgvogt"></span>`
}
