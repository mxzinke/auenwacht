import type { Squad, State } from '../state'
import { banner } from './palette'

/** Who a company marches for. 0 and 1 are the two houses of the map, from
 * 2 on the five lords of the feuds in the order of the catalogue. */
export type Sign = 'stag' | 'keep' | 'spoon' | 'raven' | 'thorn' | 'ham' | 'crown'
export interface Livery {
  coat: number
  /** Second colour: sleeves, hoods, the lower half of a banner. */
  trim: number
  field: number
  charge: number
  sign: Sign
  /** Robbers wear what they found. */
  ragged?: boolean
  /** The duke's men are all in iron. */
  iron?: boolean
  /** Rags in soot colours and a hood on every head. */
  dark?: boolean
}
export const heralds: Livery[] = [
  { coat: banner(0), trim: 0xe7a542, field: banner(0), charge: 0xffce6e, sign: 'stag' },
  { coat: banner(1), trim: 0xe7a542, field: banner(1), charge: 0xffce6e, sign: 'keep' },
  { coat: 0x56652f, trim: 0x7b5734, field: 0x4f6a32, charge: 0xe9dcc0, sign: 'spoon', ragged: true },
  { coat: 0x1e2b50, trim: 0x18181d, field: 0xd2d6d8, charge: 0x16161b, sign: 'raven' },
  { coat: 0x6c1531, trim: 0xeadfc4, field: 0x6c1531, charge: 0xeadfc4, sign: 'thorn' },
  { coat: 0x33291f, trim: 0xdca62a, field: 0xe2ad2c, charge: 0xa4503c, sign: 'ham' },
  { coat: 0x701b15, trim: 0x4b5157, field: 0x701b15, charge: 0x2b2d31, sign: 'crown', iron: true },
  // Night visitors: thieves and fire-raisers in soot-dark hoods.
  { coat: 0x2c2723, trim: 0x3b322a, field: 0x2c2723, charge: 0x4a3f33, sign: 'spoon', ragged: true, dark: true },
]
export const night = 7
export const lords = 5
/** Lord of the feud whose host this company belongs to, or the house. */
export function liveryOf(s: State, u: Squad) {
  const f = s.realm?.feuds.current
  if (u.side !== 1) return u.side
  if (f && f.attackers.includes(u.id)) return 2 + f.lord
  const c = s.realm?.plots?.convoy
  return c && c.guards.includes(u.id) ? 2 + c.lord : 1
}
