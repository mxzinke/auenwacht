import { Kit } from './kit'
import { tint } from './palette'
import { Random } from './random'
import { rubble, stone, strata } from './sculpt'
import { clamp } from '../state'

/** Three outcrops share one hand. A lode is a tilted, ore-bearing rib, a
 * shelf looks out of the slope in level beds, a stone has been left behind
 * by the ice. All of them stand in their own chips and grow moss on top. */
export function crag(seed: number, kind: 'lode' | 'shelf' | 'stone', detail = 1) {
  const k = new Kit(),
    r = new Random(seed)
  const fine = detail > 0
  const tone = kind === 'lode' ? 0x8f847a : kind === 'shelf' ? 0x9b958a : 0x99937f
  if (kind === 'stone') {
    stone(k, [0, 0.36, -0.04], [0.86, 0.66, 0.72], tone, {
      seed,
      detail: fine ? 5 : 3,
      facets: 10,
      moss: 0.5,
      beds: 3,
    })
    stone(k, [-0.72, 0.17, 0.33], [0.46, 0.36, 0.42], tint(tone, 0.95), {
      seed: seed + 3,
      detail: fine ? 3 : 2,
      moss: 0.4,
    })
    stone(k, [0.67, 0.12, 0.38], [0.38, 0.27, 0.35], tint(tone, 1.06), {
      seed: seed + 8,
      detail: fine ? 3 : 2,
      moss: 0.3,
    })
  } else {
    const ore = kind === 'lode'
    strata(k, {
      seed,
      at: [0, 0, 0],
      height: ore ? 1.06 : 0.92,
      beds: fine ? (ore ? 5 : 4) : 3,
      columns: fine ? 38 : 17,
      joints: 7,
      jut: 0.12,
      dip: ore ? [0.34, -0.1] : [0.05, 0.06],
      moss: 0.6,
      turf: !ore,
      vein: ore ? 1 : 0,
      colour: tone,
      foot: -0.75,
      reach: (a, t) => {
        const s = Math.sin(a),
          c = Math.cos(a)
        const oval = 1 / Math.sqrt((s / (ore ? 0.9 : 1.16)) ** 2 + (c / (ore ? 0.62 : 0.72)) ** 2)
        return oval * (1.02 - (ore ? 0.62 : 0.4) * t * t + 0.1 * Math.sin(a * 3 + seed) * clamp(t * 2))
      },
    })
    stone(k, [0.72, 0.1, 0.62], [0.33, 0.27, 0.3], tint(tone, 1.03), {
      seed: seed + 2,
      detail: fine ? 3 : 2,
      moss: 0.3,
    })
    stone(k, [-0.86, 0.08, 0.5], [0.29, 0.21, 0.24], tint(tone, 0.94), { seed: seed + 5, detail: 2, moss: 0.4 })
  }
  if (fine) rubble(k, r.n(-0.2, 0.2), -0.02, 0.84, 0.82, 0.24, 9, tint(tone, 1.05), seed)
  return k.geometry()
}
/** Fieldstones, one large with two companions leaning on it. */
export function boulders(seed: number, tone: number, detail = 1) {
  const k = new Kit()
  const fine = detail > 0
  stone(k, [0, 0.12, 0], [0.98, 0.78, 0.8], tone, { seed, detail: fine ? 5 : 3, facets: 11, moss: 0.35, base: -0.12 })
  stone(k, [-0.82, 0, 0.42], [0.52, 0.42, 0.5], tint(tone, 0.93), {
    seed: seed + 4,
    detail: fine ? 3 : 2,
    moss: 0.45,
    base: -0.12,
  })
  stone(k, [0.76, -0.04, 0.46], [0.41, 0.31, 0.46], tint(tone, 1.07), {
    seed: seed + 9,
    detail: fine ? 3 : 1,
    moss: 0.2,
    base: -0.12,
  })
  return k.geometry()
}
