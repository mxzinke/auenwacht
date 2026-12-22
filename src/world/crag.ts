import { Kit, type Vec } from './kit'
import { tint } from './palette'
import { Random } from './random'
import { rubble, stone, strata } from './sculpt'
import { clamp } from '../state'

/** Three outcrops share one hand. A lode is a cluster of slabs with a
 * red seam, a shelf looks out of the slope in tilted beds, a stone has been
 * left behind by the ice. All of them stand in their own chips and grow moss on top. */
/** Seams by metal: iron rust, copper green, silver white. */
const seams = [0xa2603a, 0x4c9a78, 0xf0ede4]

export function crag(seed: number, kind: 'lode' | 'shelf' | 'stone', detail = 1, metal = 0) {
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
  } else if (kind === 'lode') {
    // Three slabs of one tilted rib with the red seam running through them.
    const block = (at: Vec, size: Vec, n: number, coarse: number, vein: number, moss: number) =>
      stone(k, at, size, tint(tone, 0.94 + 0.03 * (n % 4)), {
        seed: seed + n,
        detail: fine ? coarse + 1 : coarse - 1,
        facets: 8,
        beds: 3,
        base: -0.2,
        vein,
        seam: seams[metal],
        moss,
      })
    block([-0.08, 0.36, -0.12], [0.72, 0.84, 0.56], 1, 4, 1, 0.35)
    block([0.52, 0.2, 0.06], [0.5, 0.56, 0.5], 6, 3, 0.9, 0.3)
    block([-0.66, 0.12, 0.16], [0.42, 0.42, 0.44], 11, 3, 0.8, 0.4)
    block([0.12, 0.02, 0.56], [0.4, 0.26, 0.32], 14, 2, 1, 0)
    block([0.86, 0, 0.42], [0.26, 0.24, 0.26], 19, 2, 0.6, 0.2)
    // Copper weathers to ochre chips below the seam.
    if (metal === 1) rubble(k, 0.3, 0, 0.5, 0.5, 0.36, fine ? 10 : 5, 0xb08a3e, seed + 2)
  } else {
    // The rib breaks off steeply on the open side and runs into the hill
    // behind. Bedding shows, but upright joints have split it into blocks.
    strata(k, {
      seed,
      at: [0, 0, -0.06],
      height: 0.8,
      beds: 3,
      columns: fine ? 38 : 19,
      joints: 5,
      jut: 0.2,
      groove: fine ? 0.6 : 0.35,
      dip: [0.22, -0.12],
      moss: 0.6,
      turf: true,
      colour: tone,
      foot: -0.75,
      reach: (a, t) => {
        const s = Math.sin(a),
          c = Math.cos(a)
        const oval = 1 / Math.sqrt((s / 1.12) ** 2 + (c / 0.74) ** 2)
        const step = (c > 0 ? 0.62 : 0.18) + 0.2 * Math.sin(a * 2 + seed)
        return oval * (1.02 - step * t * t + 0.12 * Math.sin(a * 3 + seed) * clamp(t * 2))
      },
    })
    // Two great blocks have come away and lean against it.
    stone(k, [-0.74, 0.2, 0.12], [0.56, 0.5, 0.56], tint(tone, 0.98), {
      seed: seed + 11,
      detail: fine ? 4 : 2,
      facets: 8,
      moss: 0.45,
      beds: 2,
      base: -0.1,
    })
    stone(k, [0.42, 0.1, 0.4], [0.42, 0.34, 0.38], tint(tone, 1.04), {
      seed: seed + 17,
      detail: fine ? 3 : 2,
      moss: 0.35,
      base: -0.1,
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
