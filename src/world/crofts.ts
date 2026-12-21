import { furrow, type Croft } from '../realm'
import type { Point } from '../state'
import { barrel, crate } from './details'
import type { Instances } from './nature'
import type { Land } from './land'
import { Kit, type Vec } from './kit'
import { Skin } from './materials'
import { Bark, Oak, Straw, tint, Wood } from './palette'
import { Random, tau } from './random'

interface Crops {
  grain: Instances
  cabbage: Instances
  flax: Instances
  trees: Instances[]
  barren: Instances[]
}

/** Project every furrow on the same triangles that carry the workers.
 * The fallow strip, bundled sheaves and willows keep the plot identifiable
 * in winter, even after the last crop has been carted away. */
export function farmStrip(f: Croft, land: Land, crops: Crops, rich: boolean, sacked: boolean) {
  const season = land.season.value,
    winter = season === 3,
    autumn = season === 2
  const k = new Kit(),
    r = new Random(f.at[0] * 17191 + f.at[1] * 8491)
  const height = ([x, z]: Point, h = 0): Vec => [x, land.y(x, z) + h, z]
  const pos = (u: number, v: number, h = 0) => height(furrow(f, u, v), h)
  const garden = f.crop === 'cabbage',
    orchard = f.crop === 'apple'
  const soil = sacked ? 0x503824 : winter ? 0xbaa48a : garden ? 0x834f2c : 0x986237
  const rows = garden ? 6 : 9,
    span = 3.36 / rows
  // Each ridge has a lit side and a hollow instead of lying flat on the
  // land. Coarser views use wider, less numerous pieces of earth.
  if (!orchard)
    for (let j = 0; j < rows; j++) {
      const v = -1.68 + span * (j + 0.5)
      const sections = rich ? 23 : 12
      const part = (i: number, d: number) => {
        const u = -2.85 + (i * 5.7) / sections
        return pos(u, v + span * 0.5 * d + 0.018 * Math.sin(0.63 * i + (j + d * 0.5) * 11), d === 0 ? 0.077 : 0.016)
      }
      let a = part(0, -1),
        b = part(0, 0),
        c = part(0, 1)
      for (let i = 1; i <= sections; i++) {
        const d = part(i, -1),
          e = part(i, 0),
          g = part(i, 1)
        const color = tint(soil, r.n(0.875, 1.128))
        k.quad(a, b, e, d, color, Skin.Rock, [0.48, 1, 1, 0.48])
        k.quad(b, c, g, e, color, Skin.Rock, [1, 0.48, 0.48, 1])
        a = d
        b = e
        c = g
      }
      if (sacked || winter || (!garden && j === 4)) continue
      const number = garden ? 10 : 19
      for (let i = 0; i < number; i++) {
        const u = -2.84 + (5.68 * (i + 0.5)) / number
        const [x, y, z] = pos(u + r.n(-0.026, 0.026), v + r.n(-0.029, 0.026), 0.059)
        if (garden) {
          const scale = r.n(0.87, 1.12) * (season === 0 ? 0.78 : 1)
          if (!autumn || j > 0)
            crops.cabbage.add(x, y, z, r.n(-3, 3), scale, scale, r.pick([0xedffdf, 0xe9f9ff, 0xdbeeff, 0xfffcde]))
        } else if (f.crop === 'flax' && season < 2) {
          crops.flax.add(x, y, z, r.n(-1, 1), 1.12, r.n(0.84, 1.16) * (season === 0 ? 0.81 : 1))
        } else {
          const cut = autumn && (f.crop === 'flax' || (j < 3 && i < 14))
          const shade =
            season === 0
              ? f.crop === 'oats'
                ? 0xbee9b7
                : 0xd3f7cd
              : season === 1
                ? f.crop === 'oats'
                  ? 0xdaf6c4
                  : 0xfff0cb
                : 0xfff2db
          crops.grain.add(
            x,
            y,
            z,
            r.n(-0.353, 0.288),
            1.16,
            r.n(0.854, 1.116) * (cut ? 0.17 : season === 0 ? 0.74 : 1),
            shade
          )
        }
      }
    }
  if (orchard) {
    for (let i = 0; i < 3; i++)
      for (let j = 0; j < 2; j++) {
        const [x, y, z] = pos(-1.9 + i * 1.9, j * 1.79 - 0.87)
        const s = r.n(0.412, 0.514)
        ;(sacked ? crops.barren : crops.trees)[(i + j) % 2].add(
          x,
          y - 0.025,
          z,
          r.n(-3, 3),
          s,
          s * 1.1,
          autumn ? 0xffefa8 : 0xfffef5
        )
        land.orchard(x, z, 1.12)
        if (autumn && !sacked && rich)
          for (let m = 0; m < 3; m++) {
            const a = i * 4.391 + j * 3.481 + (m * tau) / 3,
              d = 0.284 + 0.126 * m
            const px = x + d * Math.cos(a),
              pz = z + d * Math.sin(a)
            k.blob(px, land.y(px, pz) + 0.037, pz, 0.042, 0.042, 0.042, 0xc7412a, 0.61, 0.038, Skin.Plain, true)
          }
      }
  }
  // A low hurdle of woven willow, leaving the side towards the village open.
  const home = land.march!.places[f.place].at
  const delta = (home[1] - f.at[1]) * Math.cos(f.angle) - (home[0] - f.at[0]) * Math.sin(f.angle)
  const edge = delta > 0 ? -1 : 1
  const hurdle = (u: number, v: number, du: number, dv: number, n: number) => {
    const h = (garden ? 0.45 : 0.38) * (sacked ? 0.56 : 1)
    const a = du === 0 ? 0.037 : 0,
      b = dv === 0 ? 0.037 : 0
    const point = (i: number, dy: number, w = 0) => pos(u + (du * i) / n + w * a, v + (dv * i) / n + w * b, dy)
    for (let i = 0; i <= n; i++)
      k.tube(point(i, -0.071), point(i, r.n(1.02, 1.22) * h), 0.036, 0.025, Bark, Skin.Wood, 5)
    const count = rich ? 6 : 3
    for (let j = 1; j <= count; j++) {
      const col = tint(j % 3 === 0 ? Wood : Oak, r.n(0.85, 1.31))
      const dh = (h * j) / (count + 1)
      for (let i = 0; i < n; i++) {
        if (sacked && (i === 1 || i === 2)) continue
        const sign = (i + j) % 2 ? 1 : -1
        k.tube(point(i, dh, sign), point(i + 1, dh, -sign), 0.017, 0.017, col, Skin.Wood, rich ? 5 : 3, false)
      }
    }
  }
  hurdle(-2.956, edge * 1.84, 5.91, 0, 13)
  hurdle(-2.956, edge * 1.84, 0, -edge * 3.43, 8)
  if (garden || orchard) hurdle(2.956, edge * 1.84, 0, -edge * 2.99, 7)
  if (!sacked) {
    if (autumn && !garden && !orchard) {
      for (let i = 0; i < 3; i++) {
        const [x, y, z] = pos(-2.04 + i * 0.87, -1.11 + 0.18 * Math.sin(i * 9), 0.064)
        k.cylinder(x, y, z, 0.348, 0.125, 0.623, Straw, 9, Skin.Straw)
        k.cylinder(x, y + 0.594, z, 0.134, 0.251, 0.235, 0xf1c55f, 9, Skin.Straw)
        k.cylinder(x, y + 0.474, z, 0.192, 0.172, 0.049, Wood, 9)
        if (rich)
          for (let j = 0; j < 18; j++) {
            const a = (j * tau) / 18,
              c = Math.cos(a),
              s = Math.sin(a)
            k.beam(
              [x + c * 0.31, y, z + s * 0.31],
              [x + c * 0.13, y + 0.544, z + s * 0.13],
              0.033,
              tint(Straw, r.n(0.7, 1.19))
            )
            k.beam(
              [x + c * 0.13, y + 0.544, z + s * 0.13],
              [x + c * 0.236, y + r.n(0.81, 0.939), z + s * 0.236],
              0.023,
              0xffce73
            )
          }
      }
    } else {
      const x = garden ? 2.45 : 2.55,
        v = -edge * 1.454
      if (garden || orchard) crate(k, ...pos(x, v, 0.035), 0.962)
      else barrel(k, ...pos(x, v, 0.04), 0.82)
    }
  }
  return k
}
