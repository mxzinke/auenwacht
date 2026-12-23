import { type Building, type Point, mirror } from '../state'

/** The farm's cornfield through the year. The meadow shader (canopy.ts) and
 * the farmhands (crowd/daily.ts) read the same calendar and the same order
 * of work, so the earth turns, the corn falls and the sheaves stand exactly
 * where somebody is at work. */

/** Half the field across and along, and the grid nature.ts plants the corn on. */
export const FIELD = { w: 2.868, d: 1.996, step: [0.29, 0.289], cells: [20, 14] } as const
/** Year fractions from the first day of spring, the passes across the field
 * and the share of each pass spent at its end: turning the team on the
 * headland, whetting the scythe, filling the seed cloth. The plough turns
 * narrow strips, seed, harrow and scythe take a wider swath. */
export const YEAR = {
  plough: { at: [0.006, 0.125], lanes: 8, turn: 0.38 },
  sow: { at: [0.125, 0.23], lanes: 4, turn: 0.16 },
  harrow: { at: [0.14, 0.245], lanes: 4, turn: 0.1 },
  mow: { at: [0.56, 0.65], lanes: 4, turn: 0.16 },
  bind: { at: [0.575, 0.665], lanes: 4, turn: 0.12 },
  cart: { at: [0.675, 0.735], lanes: 4, turn: 0.15 },
} as const
export type Work = keyof typeof YEAR

/** The middle of the field of a farm. */
export function fieldOf(b: Building, side: number): Point {
  const c = mirror(b.at, side)
  return mirror([c[0] + 1.15, c[1] + 4.43], side)
}
/** How far along a round of work a spot of the field comes, 0 to 1: lane by
 * lane across the field, there and back. */
export function order(u: number, v: number, work: Work) {
  const { lanes, turn } = YEAR[work]
  const lane = Math.min(lanes - 1, Math.max(0, Math.floor(((v + FIELD.d) * lanes) / (2 * FIELD.d))))
  let a = Math.min(1, Math.max(0, (u + FIELD.w) / (2 * FIELD.w)))
  if (lane % 2) a = 1 - a
  return (lane + a * (1 - turn)) / lanes
}
/** Where the work stands at a share of the round: across and along the field,
 * the way it heads (+1 along x, -1 back), how far into the end of the pass
 * (`turn` 0 to 1, else 0) and the distance walked along the passes. */
export function front(o: number, work: Work) {
  const { lanes, turn } = YEAR[work]
  const k = Math.min(lanes - 1e-6, Math.max(0, o * lanes)),
    lane = Math.floor(k),
    s = k - lane
  const dir = lane % 2 ? -1 : 1,
    width = (2 * FIELD.d) / lanes
  const pass = 2 * FIELD.w
  const a = Math.min(1, s / (1 - turn))
  return {
    u: dir * (a * pass - FIELD.w),
    v: -FIELD.d + (lane + 0.5) * width,
    dir,
    lane,
    turn: s < 1 - turn ? 0 : (s - (1 - turn)) / turn,
    width,
  }
}
/** Progress of a piece of work at year fraction `f`: below 0 not begun, above 1 done. */
export function share(work: Work, f: number) {
  const [a, b] = YEAR[work].at
  return (f - a) / (b - a)
}
/** The year fraction the painter and the shader show at a tick. */
export function yearAt(tick: number, year: number | undefined, season: number) {
  return year ? (((tick / year) % 1) + 1) % 1 : (season + 0.5) / 4
}
/** The x scale of a farm stalk carries its cell on the field: from STALK to
 * STALK + SPREAD (the shader reads it back in `fieldCell`, near the corner
 * where nature.ts plants the stalks). */
export const STALK = 0.98,
  SPREAD = 0.12
export function stalk(i: number, j: number) {
  return STALK + (SPREAD * (i * FIELD.cells[1] + j + 0.5)) / (FIELD.cells[0] * FIELD.cells[1])
}

/** The same field, calendar and order for the meadow shader. */
const g = (x: number) => x.toFixed(4)
const at = (w: Work) => `vec3(${g(YEAR[w].at[0])},${g(YEAR[w].at[1])},${g(YEAR[w].lanes + YEAR[w].turn)})`
export const fieldGlsl = `
  float fieldOrder(vec2 p,float lanes,float turn){
    float lane=clamp(floor((p.y+${g(FIELD.d)})*lanes/${g(2 * FIELD.d)}),0.,lanes-1.);
    float a=clamp((p.x+${g(FIELD.w)})/${g(2 * FIELD.w)},0.,1.);
    a=mod(lane,2.)>.5?1.-a:a;
    return (lane+a*(1.-turn))/lanes;
  }
  /** When the work in w (from, to, lanes and the share of turning) reaches the spot p. */
  float fieldWhen(vec3 w,vec2 p){return w.x+(w.y-w.x)*fieldOrder(p,floor(w.z),fract(w.z));}
  vec2 fieldCell(float sx){
    float code=floor((sx-${g(STALK)})*${g((FIELD.cells[0] * FIELD.cells[1]) / SPREAD)});
    float i=floor(code/${g(FIELD.cells[1])});
    return vec2(-${g(FIELD.w)}+(i+.2)*${g(FIELD.step[0])},-${g(FIELD.d)}+(code-i*${g(FIELD.cells[1])}+.2)*${g(FIELD.step[1])});
  }
  const vec3 PLOUGH=${at('plough')};
  const vec3 HARROW=${at('harrow')};
  const vec3 MOW=${at('mow')};
  const vec3 BIND=${at('bind')};
  const vec3 CART=${at('cart')};
`
