import { roofPlane, ridge as ridgeCap } from './shingles'
import { church } from './church'
import { minster } from './minster'
import { craft, crafts } from './crafts'
import { cellar, cellars } from './cellar'
import { gable } from './gable'
import { works } from './pits'
import { fisher } from './fisher'
import { stable } from './stable'
import { Kit, type Vec } from './kit'
import {
  HouseKit,
  barrel,
  crate,
  planter,
  spall,
  chimney,
  cart,
  windowBox,
  door,
  timber,
  well,
  lantern,
  wheel,
} from './details'
import { Wood, Dark, Oak, Stone, Gold, Plaster, tint, banner } from './palette'
import { Skin } from './materials'
import {
  type Fare,
  apple,
  basket,
  bolt,
  bucket,
  implement,
  ladder,
  log,
  onion,
  rope,
  rough,
  sack,
  tray,
} from './props'
import { blend, hewn, limb, paint, scaled, stone, weave } from './sculpt'
import { Random, tau } from './random'
import { clamp, type Kind } from '../state'

/** Pitched roof with kicked eaves. Separate verge, ridge tiles, plaster end
 * gables and timbers give each silhouette detail at every camera angle. */
export function roof(
  m: Kit,
  x: number,
  y: number,
  z: number,
  w: number,
  d: number,
  h: number,
  color: number,
  style = Skin.Tile,
  walls = Plaster
) {
  m.at(x, y, z, 0, () => {
    const r = w * 0.5,
      t = d * 0.5
    for (const s of [-1, 1]) {
      const v = 1.09
      const a: Vec = [-r * v, -0.095, s * (t + 0.2)],
        b: Vec = [r * v, -0.095, s * (t + 0.2)]
      const c: Vec = [r * v * 0.97, h, 0],
        u: Vec = [-r * v * 0.97, h, 0]
      roofPlane(m, a, b, c, u, color, style, s)
      // Strips follow the ridge when it sags.
      for (let i = 0; i < 6; i++) {
        const cut = (p: Vec, q: Vec, t: number) => blend(p, q, t / 6)
        m.quad(cut(a, b, i), cut(a, b, i + 1), cut(u, c, i + 1), cut(u, c, i), color, style, [0.8, 0.8, 1.06, 1.06])
      }
      m.beam(a, b, 0.12, Dark, 0.176)
      m.beam(a, u, 0.114, Wood, 0.14)
      m.beam(b, c, 0.114, Wood, 0.14)
      m.tri([s * r, 0, t], [s * r, 0, -t], [s * r, h, 0], walls, Skin.Plaster, [0.98, 0.93, 0.6])
      m.box(s * r, h * 0.49, 0, 0.105, h, 0.089, Wood)
      m.box(s * r, h * 0.37, 0, 0.107, 0.081, d * 0.62, Wood)
      for (const q of [-1, 1]) m.beam([s * r, 0.035, t * 0.82 * q], [s * r, h * 0.45, 0], 0.075, Wood)
    }
    if (style !== Skin.Straw) ridgeCap(m, [-w * 0.554, h + 0.029, 0], [w * 0.554, h + 0.029, 0], color)
    if (style === Skin.Straw) {
      // A rolled bundle of sedge rides the ridge, uneven like the coat below.
      const n = 10
      limb(
        m,
        Array.from({ length: n + 1 }, (_, i) => ({
          p: [(i / n - 0.5) * w * 1.1, h + 0.035 + 0.008 * Math.sin(i * 2.3), 0] as Vec,
          r: 0.094 + 0.012 * Math.sin(i * 1.7 + w),
          s: 0.074 + 0.009 * Math.cos(i * 2.9),
        })),
        8,
        Array.from({ length: n + 1 }, (_, i) =>
          scaled(
            blend(paint(color), paint(0x767a3e), 0.42 + 0.2 * Math.sin(i * 1.3 + w * 5)),
            0.82 + 0.07 * Math.sin(i * 4.1)
          )
        ),
        Skin.Straw
      )
    } else
      for (let i = 0; i < 6; i++)
        m.box(((i - 2.5) * w * 1.103) / 6, h + 0.025, 0, (w * 1.103) / 6, 0.115, 0.15, tint(color, 0.98), style)
  })
}
/** Hearth under a hood, anvil on its block, bellows and the slack tub. */
/** The open hearth before the smithy, waist high and clear of the door, and
 * the anvil on its block, its face at the height of the smith's knuckles. */
function forge(m: HouseKit) {
  const r = new Random(41)
  m.thing('hearth', () => {
    // Its footing goes down into the ground, so on a slope it stands on a plinth.
    m.box(0.22, -0.13, 1.4, 0.88, 0.3, 0.5, 0x6c645f, Skin.Stone)
    for (let j = 0; j < 3; j++)
      for (let i = 0; i < 3; i++)
        hewn(
          m,
          -0.1 + i * 0.29 + (j % 2) * 0.06,
          j * 0.14 - 0.04,
          1.4,
          0.3,
          0.15,
          0.5,
          0,
          r.pick([0x7b716a, 0x6c645f, 0x857a70]),
          i + j * 9
        )
    m.box(0.22, 0.41, 1.4, 0.86, 0.05, 0.42, 0x37302c)
    for (let i = 0; i < 14; i++) {
      const hot = i % 3
      m.blob(
        r.n(-0.06, 0.48),
        hot === 2 ? 0.435 : 0.45,
        1.4 + r.n(-0.13, 0.13),
        0.055,
        0.035,
        0.05,
        [0x2b2320, 0xff6a1e, 0xd2380e][hot],
        0.8,
        0.2,
        hot ? Skin.Plain : Skin.Rock
      )
    }
  })
  m.lamp(0.2, 0.8, 1.55)
  // The anvil left of the door, or right of the barrel where there is more
  // room and level ground; with a way on both sides it is left out (kit.ts).
  const room = (x: number, z: number) => Math.min(Kit.lane?.(x, z) ?? 1, 0.2 - Math.abs(Kit.ground?.(x, z) || 0) * 2)
  const ax = room(1.61, 1.54) > room(-1.28, 1.54) + 0.05 ? 2.89 : 0
  m.at(ax, 0, 0, 0, () =>
    m.thing('anvil', () => {
      log(m, [-1.28, -0.25, 1.54], [-1.28, 0.27, 1.54], 0.13, 6, 11)
      const steel = 0x55565a
      m.box(-1.28, 0.29, 1.54, 0.17, 0.035, 0.11, steel)
      m.box(-1.28, 0.33, 1.54, 0.085, 0.05, 0.065, steel)
      m.box(-1.29, 0.385, 1.54, 0.24, 0.06, 0.1, 0x66686b)
      limb(
        m,
        [
          { p: [-1.18, 0.39, 1.54], r: 0.04, s: 0.028 },
          { p: [-1.11, 0.395, 1.54], r: 0.03, s: 0.022 },
          { p: [-1.04, 0.41, 1.54], r: 0.006 },
        ],
        8,
        0x66686b
      )
    })
  )
  implement(m, 'hammer', [ax - 1.1, 0.02, 1.8], [ax - 1.05, 0.36, 1.66])
  bucket(m, ax - 1.62, 0, 1.68, 1.1)
}
function cottage(m: HouseKit, k: Kind, id: number, side: number, shop: boolean) {
  const rng = new Random(67 * id + 121)
  const farm = k === 'farm',
    smith = k === 'smithy',
    baker = k === 'bakery',
    house = k === 'house',
    wood = k === 'woodcutter'
  const high = house && id % 2 === 1,
    w = farm ? 3.15 : smith ? 3.03 : 2.66,
    d = farm ? 2.45 : 2.13,
    h = high ? 2.22 : farm ? 1.87 : 1.55
  const shade = wood
    ? 0x84522f
    : smith
      ? 0xaba69b
      : baker
        ? 0xffdfad
        : rng.pick([0xf5e2c4, 0xeecf94, 0xf2dab0, 0xf8e2c5])
  const color = smith
    ? 0x555966
    : farm
      ? 0xb8954f
      : wood
        ? 0x8b542c
        : baker
          ? 0xc05c32
          : id % 4 === 0
            ? 0xa3452a
            : 0xb95a33
  // The ridge has sunk between its gables and the frame leans a little.
  const sag = rng.n(0.035, 0.095),
    lean = rng.n(-0.013, 0.013)
  m.bend = ([x, y, z]) => {
    const t = clamp((y - h) / 1.3)
    return [x + lean * Math.max(0, y - 0.4), y - sag * t * Math.max(0, 1 - (x / (w * 0.52)) ** 2), z]
  }
  const shutter = rng.pick([0x456655, 0x48677a, 0x874737, 0x6a7951])
  m.box(0, 0.04, 0, w + 0.14, 0.71, d + 0.13, 0x92867a, Skin.Stone, 0.52)
  m.box(0, (h + 0.32) * 0.5, 0, w, h - 0.31, d, shade, wood ? Skin.Board : Skin.Plaster, 0.78)
  if (high) {
    m.box(0, 1.73, 0, w + 0.2, 1.04, d + 0.16, shade, Skin.Plaster, 0.82)
    m.box(0, 1.25, 0, w + 0.26, 0.12, d + 0.19, Dark, Skin.Wood)
  }
  const ridge = farm ? 1.62 : high ? 1.39 : 1.26
  roof(
    m,
    0,
    h,
    0,
    w + (high ? 0.25 : 0.12),
    d + (high ? 0.18 : 0.09),
    ridge,
    color,
    farm ? Skin.Straw : smith ? Skin.Slate : Skin.Tile,
    shade
  )
  for (let j = 0; j < 4; j++) {
    const width = j % 2 === 0 ? w : d
    const front = (j % 2 === 0 ? d : w) * 0.5
    m.at(0, 0, 0, (j * Math.PI) / 2, () => {
      m.box(0, h - 0.065, front + 0.04, width + 0.11, 0.124, 0.133, Dark, Skin.Wood)
      m.box(0, 0.424, front + 0.035, width, 0.093, 0.092, Wood, Skin.Wood)
      for (const s of [-1, 1]) {
        m.box(s * (width * 0.5 - 0.025), h * 0.53, front + 0.013, 0.129, h * 0.96, 0.117, Wood, Skin.Wood)
        if (high) {
          m.box(s * (width * 0.5 + 0.036), 1.75, front + 0.092, 0.114, 0.99, 0.114, Wood, Skin.Wood)
          m.beam([s * (width * 0.49), 2.13, front + 0.108], [s * (width * 0.19), 1.3, front + 0.108], 0.08, Wood)
          m.box(s * width * 0.286, 1.743, front + 0.072, 0.079, 0.99, 0.11, Dark, Skin.Wood)
        } else if (j !== 0 || s === 1) {
          m.beam(
            [s * (width * 0.48), h - 0.05, front + 0.025],
            [s * (width * 0.21), 0.46, front + 0.025],
            0.075,
            Wood
          )
        }
      }
      if (high) {
        windowBox(m, 0, 1.74, front + 0.1, 0.44, 0.55, shutter)
        if (j === 0 || j === 3) planter(m, 0, 1.41, front + 0.239)
      }
      if (!wood && !smith && (j + id) % 4 === 2)
        spall(m, width * (j % 2 ? -0.33 : 0.35), 0.62, front, 0.17, shade, id * 5 + j)
      if (!wood && !high && (j + id) % 5 === 1) spall(m, width * -0.36, h - 0.34, front, 0.13, shade, id * 3 + j)
      if (j === 0) {
        door(m, -width * 0.212, 0.016, front + 0.037, 0.54, 1.0, wood ? Oak : shutter)
        windowBox(m, 0.43, 0.85, front + 0.031, 0.45, 0.53, shutter)
        if (!baker && !shop) planter(m, 0.44, 0.55, front + 0.17)
        if (!high) {
          m.box(0, (h + 0.39) * 0.5, front + 0.043, 0.098, h - 0.36, 0.098, Wood)
        }
        lantern(m, -0.12, 1.06, front + 0.19)
      } else {
        windowBox(m, 0, 0.81, front + 0.034, 0.43, 0.55, j === 1 || j === 3 ? shutter : 0)
        if (j % 2 === 1) windowBox(m, 0, h + 0.39, front + (high ? 0.14 : 0.067), 0.31, 0.38)
      }
    })
  }
  if (house || baker) {
    // Dormer facing the street, lead flashing under the window.
    const x = -0.4,
      z = d * 0.31
    m.at(x, h + ridge * 0.54, z, Math.PI / 2, () => {
      m.box(0, 0, 0, 0.84, 0.62, 0.75, shade, Skin.Plaster)
      roof(m, 0, 0.26, 0, 0.9, 0.81, 0.44, color)
      m.at(0, 0, 0, -Math.PI / 2, () => windowBox(m, 0, -0.002, 0.43, 0.26, 0.32))
    })
    chimney(m, w * 0.33, h + 0.22, -0.32, ridge + 0.32, id % 3 !== 1 || baker)
  }
  if (baker || smith) {
    const c = baker ? 0x9e3b24 : banner(side)
    awning(m, -0.24, 1.43, d * 0.5, 1.92, 0.93, c)
    barrel(m, 1.12, 0, d * 0.5 + 0.3)
    if (smith) {
      chimney(m, -0.86, 1.36, -0.16, 2.4)
      forge(m)
    } else {
      // The lower shutter of the shop window folds down into the counter.
      const f = d * 0.5 + 0.07
      m.thing('counter', () =>
        rough(() => {
          m.box(0.43, 0.43, f + 0.22, 0.62, 0.026, 0.44, tint(Oak, 1.08), Skin.Wood)
          m.box(0.43, 0.405, f + 0.43, 0.62, 0.03, 0.03, tint(Oak, 0.85), Skin.Wood)
          for (const s of [-1, 1]) {
            m.beam([0.43 + s * 0.27, 0.2, f + 0.01], [0.43 + s * 0.27, 0.415, f + 0.36], 0.026, Wood)
            m.tube(
              [0.43 + s * 0.29, 0.75, f],
              [0.43 + s * 0.29, 0.445, f + 0.42],
              0.004,
              0.004,
              0x3a3634,
              Skin.Plain,
              4
            )
          }
        })
      )
      tray(m, 0.29, 0.445, f + 0.22, 0.26, 0.36, 'loaf', 3)
      tray(m, 0.57, 0.445, f + 0.22, 0.26, 0.36, 'loaf', 5)
      sack(m, 1.12, 0, f + 0.62, 0.9, { open: 0xf0e6cf })
    }
  }
  if (farm || wood) {
    // Trunks wait behind the house, the hay cart stands along the barn end
    // with its shafts to the yard, a spare wheel leans by the woodcutter's door.
    m.at(wood ? 0.1 : -0.2, 0, -d * 0.5 - 0.26, Math.PI / 2, () => timber(m, 0, 0, 0, wood ? 3 : 2))
    if (farm) cart(m, w * 0.5 + 0.66, 0, -0.32, -Math.PI / 2, 'hay')
    else {
      m.thing('wheel', () => wheel(m, 0.92, 0.29, d * 0.5 + 0.16, 0.28, 12, 1, -0.06))
      implement(m, 'axe', [1.22, 0.02, d * 0.5 + 0.34], [1.24, 0.42, d * 0.5 + 0.13])
    }
  } else {
    crate(m, -w * 0.5 - 0.26, 0, 0.78, 0.94)
    barrel(m, -w * 0.5 - 0.27, 0, 0.26, 1.1)
    if (house && !shop) barrel(m, 1.16, 0, d * 0.5 + 0.3)
  }
}
/** Sailcloth over two poles. It sags between them, is laced to the front
 * rail and ends in a scalloped valance that has seen a few summers. The
 * cloth falls a fifth of its depth, poles and rails are as thick as a wrist. */
export function awning(m: Kit, x: number, y: number, z: number, w: number, d: number, c: number) {
  const bands = 8,
    deep = 4,
    drop = 0.21 * d,
    pole = 0.024 + 0.012 * w
  const at = (u: number, v: number): Vec => [
    u * w,
    -drop * v -
      0.07 * d * Math.sin(Math.PI * v) * (0.7 + 0.3 * Math.cos(u * 6.28)) -
      0.03 * d * Math.cos(u * Math.PI) * v,
    v * d,
  ]
  m.at(x, y, z, 0, () => {
    for (const s of [-1, 1]) {
      m.beam([s * w * 0.475, -y, d * 0.97], [s * w * 0.468, -drop + 0.05, d * 0.95], pole, Wood)
      m.beam([s * w * 0.49, -0.06, 0], [s * w * 0.482, -drop - 0.02, d], pole * 0.85, Oak)
      m.beam([s * w * 0.475, -y * 0.5, d * 0.96], [s * w * 0.33, -drop - 0.03, d * 0.98], pole * 0.6, Wood)
    }
    m.tube([-w * 0.53, -drop - 0.04, d], [w * 0.53, -drop - 0.035, d], pole * 0.55, pole * 0.48, Wood, Skin.Wood, 7)
    // Each stripe is its own breadth of cloth, sewn along a shaded seam.
    for (let i = 0; i < bands; i++) {
      const a = i / bands - 0.5,
        b = a + 1 / bands
      const cloth = scaled(paint(i % 2 ? 0xe9d9b6 : c), 0.94 + 0.09 * Math.sin(i * 2.7 + x * 5))
      const points: Vec[] = [],
        tones: Vec[] = [],
        index: number[] = []
      for (let j = 0; j <= deep; j++)
        for (let k = 0; k < 3; k++) {
          const v = j / deep
          points.push(at(a + ((b - a) * k) / 2, v))
          tones.push(scaled(cloth, (k === 1 ? 1.04 : 0.9) * (1.05 - 0.2 * Math.sin(Math.PI * v))))
        }
      const hem = drop + 0.1 * d + 0.012 * Math.sin(i * 5)
      for (const [q, e] of [
        [0, hem - 0.02 * d],
        [0.5, hem + 0.05 * d],
        [1, hem - 0.02 * d],
      ]) {
        points.push([(a + (b - a) * q) * w, -e, d * 1.02 + 0.018 * Math.sin(i * 3 + q * 4)])
        tones.push(scaled(cloth, q === 0.5 ? 0.98 : 0.82))
      }
      for (let j = 1; j < points.length / 3; j++)
        for (let k = 0; k < 2; k++) {
          const p = (j - 1) * 3 + k
          index.push(p, p + 3, p + 4, p, p + 4, p + 1)
        }
      m.patch(
        points,
        index,
        tones,
        Skin.Fabric,
        0.3,
        points.map((_, q) => [0.1 + 0.2 * (q % 3), Math.floor(q / 3) / 6])
      )
    }
    m.finish(k => {
      for (let i = 0; i <= bands; i++) {
        const u = (i / bands - 0.5) * w
        k.tube(
          [u, -drop - 0.07 * d, d * 1.02],
          [u, -drop + 0.012, d * 0.985],
          0.007,
          0.007,
          0xb99d6d,
          Skin.Plain,
          4,
          false
        )
      }
      for (const s of [-1, 1]) rope(k, [s * w * 0.5, -drop, d], [s * w * 0.54, -y + 0.02, d * 1.16], 0.006)
      for (const s of [-1, 1])
        k.beam([s * w * 0.54, -y - 0.04, d * 1.16], [s * w * 0.545, -y + 0.06, d * 1.19], 0.018, Wood)
    })
  })
}
const fare: Fare[][] = [
  ['apple', 'pear', 'cabbage', 'pumpkin'],
  ['loaf', 'cheese', 'onion', 'loaf'],
  ['turnip', 'cabbage', 'apple', 'onion'],
]
/** Where the trader stands behind the counter of a stall and the buyer in
 * front of it, along the stall's own z. people.ts keeps them 1.92 and 1.12
 * from the middle of the market, the stalls stand at 1.69. */
export const stallPlaces = { trader: -0.23, buyer: 0.57 }
/** A market stall of 2.5 m: trestles with a counter at 0.85 m, two posts at
 * the back and an awning whose valance stays above a tall buyer's head. */
function stall(m: Kit, i: number, side: number) {
  const colour = [0xa93a28, banner(side), 0xcf9434][i],
    back = -0.42,
    top = 0.425
  m.thing('stall', () => {
    for (const s of [-1, 1]) m.beam([s * 0.6, -0.03, back], [s * 0.595, 1.3, back], 0.042, Wood)
    m.beam([-0.64, 1.24, back], [0.64, 1.245, back], 0.032, Oak)
    awning(m, 0, 1.3, back, 1.3, 0.95, colour)
    // The counter: three boards on two trestles, tilted a little towards the buyer.
    rough(() => {
      for (const s of [-1, 1]) {
        m.beam([s * 0.5, 0, 0.22], [s * 0.47, top - 0.02, 0.16], 0.03, Wood)
        m.beam([s * 0.5, 0, -0.1], [s * 0.47, top - 0.015, -0.04], 0.03, Wood)
        m.beam([s * 0.485, 0.14, -0.08], [s * 0.485, 0.14, 0.2], 0.022, Wood)
        m.beam([s * 0.47, top - 0.035, -0.09], [s * 0.47, top - 0.04, 0.25], 0.026, Wood)
      }
      for (let j = 0; j < 3; j++)
        m.box(
          0.01 * (j - 1),
          top - j * 0.006,
          -0.04 + j * 0.118,
          1.22 + 0.025 * (j % 2),
          0.018,
          0.114,
          tint(Oak, 0.86 + 0.09 * ((j * 3) % 4)),
          Skin.Wood,
          0.8
        )
    })
    // A cloth hung along the front of the counter, in the colour of the awning.
    for (let q = 0; q < 6; q++) {
      const u0 = -0.6 + q * 0.2,
        u1 = u0 + 0.2,
        z = 0.262 + 0.006 * Math.sin(q * 2.1)
      m.quad(
        [u0, top - 0.12, z + 0.008],
        [u1, top - 0.12, z + 0.008],
        [u1, top - 0.01, z],
        [u0, top - 0.01, z],
        tint(colour, q % 2 ? 0.86 : 1),
        Skin.Fabric
      )
    }
    for (let k = 0; k < 4; k++) tray(m, k * 0.29 - 0.435, top + 0.006, 0.08, 0.27, 0.27, fare[i][k], i * 4 + k + 1)
    // Stock under and behind the counter; the trader's place stays free.
    crate(m, -0.28, 0, 0.06, 0.96)
    sack(m, -0.44, 0, -0.28, 0.9, { open: [0xd9b870, 0xefe3cb, 0xa9743a][i] })
    sack(m, 0.4, 0, -0.3, 0.95, { lean: -0.05 })
    barrel(m, -0.83, 0, 0.0, 0.92)
    if (i === 1) {
      // Cloth hangs over a pole between the posts.
      m.tube([-0.6, 0.66, back + 0.05], [0.6, 0.66, back + 0.05], 0.012, 0.012, Wood, Skin.Wood, 5)
      for (let k = 0; k < 3; k++)
        bolt(m, -0.36 + k * 0.36, 0.66 + 0.035, back + 0.05, 0.034, 0.3, [0x3f5f86, 0x9b3428, 0x6d7a3a][k], 0, 0.24)
    }
    m.finish(k => {
      const bx = [0.52, -0.5, 0.5][i]
      basket(k, bx, 0, 0.44, 0.95)
      for (let q = 0; q < 9; q++) {
        const a = q * 2.4,
          l = 0.026 * Math.sqrt(q)
        apple(
          k,
          bx + Math.sin(a) * l,
          0.112 - q * 0.002,
          0.44 + Math.cos(a) * l,
          0.021,
          i === 1 ? 0xc09a3c : 0xa62c1e,
          q
        )
      }
      // Onions plaited into a string under the front rail.
      if (i !== 1) {
        k.tube([0.5, 1.07, 0.52], [0.5, 0.8, 0.52], 0.003, 0.003, 0xb79a68, Skin.Plain, 4, false)
        for (let q = 0; q < 8; q++)
          onion(
            k,
            0.5 + 0.012 * (q % 2 ? 1 : -1),
            1.03 - q * 0.03,
            0.52 + 0.006 * (q % 3),
            0.018,
            q % 3 ? 0xb8703a : 0xcf9a5c
          )
      }
    })
  })
}
function market(m: HouseKit, side: number) {
  well(m)
  for (let i = 0; i < 3; i++) {
    const a = (i * tau) / 3 - 0.54
    m.at(Math.sin(a) * 1.69, 0, Math.cos(a) * 1.69, a + Math.PI, () => stall(m, i, side))
  }
  // Lash the pennant above the ridge of the well, clear of the awnings.
  m.flag(-0.56, 1.64, 0, 0.76, side)
  m.finish(k => {
    // Cobbles that stand proud of the trodden square.
    const r = new Random(71)
    for (let i = 0; i < 70; i++) {
      const a = r.n(0, tau),
        l = 0.78 + 0.42 * r.next()
      stone(
        k,
        [Math.sin(a) * l, 0.004, Math.cos(a) * l],
        [r.n(0.05, 0.085), 0.026, r.n(0.05, 0.075)],
        tint(0xa3967e, r.n(0.8, 1.14)),
        { seed: i, detail: 1, facets: 6, moss: 0.1, base: -0.05 }
      )
    }
  })
}
function mill(m: HouseKit) {
  m.cylinder(0, -0.46, 0, 1.25, 1.04, 2.67, 0xd3c2a8, 14, Skin.Stone, 0.45)
  m.cylinder(0, 2.1, 0, 1.08, 0.87, 2.24, 0xffe6c6, 14, Skin.Plaster, 0.76)
  for (const h of [0.23, 2.03, 2.33, 4.14])
    m.cylinder(0, h, 0, h > 4 ? 0.97 : 1.174, h > 4 ? 0.97 : 1.166, 0.126, Dark, 14, Skin.Wood)
  m.cylinder(0, 4.25, 0, 1.25, 0.74, 0.55, 0xb74322, 16, Skin.Tile)
  m.cylinder(0, 4.78, 0, 0.75, 0.084, 0.88, 0xcd5427, 16, Skin.Tile)
  m.blob(0, 5.69, 0, 0.11, 0.17, 0.11, Gold)
  for (let i = 0; i < 14; i++) {
    const t = (tau * i) / 14
    m.at(0, 0, 0, t, () => {
      m.box(0, 2.12, 1.36, 0.74, 0.105, 0.71, Oak, Skin.Board)
      m.beam([0, 1.4, 1.12], [0, 2.09, 1.64], 0.082, Wood)
      m.box(0, 2.43, 1.65, 0.055, 0.59, 0.056, Wood)
      m.box(0, 2.71, 1.642, 0.77, 0.066, 0.059, Oak)
      if (i % 2 === 0) {
        m.beam([0, 2.13, 1.08], [0, 4.22, 0.86], 0.077, Wood)
        if (i !== 0) windowBox(m, 0, 1.075, 1.107, 0.306, 0.54, 0x547668)
      } else if (i % 3 === 0) windowBox(m, 0, 3.54, 0.93, 0.32, 0.56, 0, true)
    })
  }
  door(m, 0, 0, 1.239, 0.7, 1.19, 0x54745b)
  // The cap opens for the windshaft, which rests on a carved neck beam.
  m.box(0, 3.64, 1.06, 0.62, 0.13, 0.3, 0x5d3b22, Skin.Wood)
  m.box(0, 3.86, 0.96, 0.52, 0.46, 0.16, 0x2a1b12)
  for (const s of [-1, 1]) m.beam([s * 0.33, 3.6, 1.05], [s * 0.3, 4.28, 0.99], 0.09, Wood)
  m.tube([0, 3.86, 0.8], [0, 3.85, 1.96], 0.125, 0.105, 0x6d4526, Skin.Wood, 12)
  for (const z of [1.16, 1.42]) m.tube([0, 3.857, z], [0, 3.856, z + 0.05], 0.132, 0.13, 0x55504c, Skin.Plain, 14)
  m.sails = m.world([0, 3.85, 1.98])
  barrel(m, -0.96, 0, 1.16, 1.12)
  crate(m, -1.31, 0, 0.66)
  for (let i = 0; i < 4; i++)
    sack(m, 0.8 + (i % 2) * 0.3 + (i > 1 ? 0.12 : 0), i > 2 ? 0.3 : 0, 1.3 - i * 0.13, [1.05, 0.98, 1, 0.9][i], {
      lean: 0.04 * (i - 1.5),
      tone: 0xd9c8a4,
    })
  m.finish(k => {
    // A worn pair of millstones leans on the wall.
    for (const s of [0, 1])
      k.at(-1.05 - s * 0.16, 0, 1.36 + s * 0.02 - 0.02, -0.62, () => {
        const n = 16
        const { points, index } = weave(
          [
            [0.06, 0.045],
            [0.31, 0.045],
            [0.335, 0.03],
            [0.335, -0.03],
            [0.06, -0.045],
          ].map(([l, d]) =>
            Array.from({ length: n }, (_, i): Vec => {
              const a = (i * tau) / n
              const y = 0.32 + Math.sin(a) * l
              return [Math.cos(a) * l, y, d - y * 0.24]
            })
          )
        )
        k.patch(
          points,
          index.reverse(),
          points.map((_, i) =>
            scaled(paint(0xa89f90), [0.5, 0.95 + 0.14 * (i % 2), 1.15, 0.8, 0.6][Math.floor(i / n)])
          ),
          Skin.Rock,
          0.5
        )
      })
    implement(k, 'shovel', [1.36, 0, 1.24], [1.24, 0.75, 1.02])
    sack(k, 0.62, 0, 1.62, 0.78, { open: 0xf1e6cf })
  })
}
/** Four stocks, a lattice of hemlath and sailcloth reefed around it. The
 * leading board twists the sail, so it bellies out towards the wind. */
export function sails() {
  const m = new Kit()
  for (let i = 0; i < 4; i++) {
    const a = (i * tau) / 4
    const pt = (u: number, v: number, z = 0): Vec => [
      u * Math.cos(a) - v * Math.sin(a),
      v * Math.cos(a) + u * Math.sin(a),
      z,
    ]
    // Angle of weather: steep at the root, nearly flat at the tip.
    const pitch = (r: number) => 0.36 - 0.27 * ((r - 0.7) / 2.4)
    const on = (r: number, w: number, out = 0): Vec => pt(r, -w, -w * pitch(r) + out)
    limb(
      m,
      [
        { p: pt(0.04, 0, 0.03), r: 0.072 },
        { p: pt(1.5, 0, 0.03), r: 0.06 },
        { p: pt(3.14, 0.012, 0.045), r: 0.036 },
      ],
      8,
      0x5b3a22,
      Skin.Wood
    )
    const bars = 10,
      r0 = 0.74,
      r1 = 3.02
    const width = (r: number) => 0.46 + 0.16 * ((r - r0) / (r1 - r0))
    for (const f of [0.52, 1.02])
      m.tube(on(r0, width(r0) * f, -0.02), on(r1, width(r1) * f, -0.02), 0.014, 0.012, Oak, Skin.Wood, 5)
    for (let j = 0; j <= bars; j++) {
      const r = r0 + ((r1 - r0) * j) / bars
      m.tube(on(r, -0.12, -0.018), on(r, width(r) + 0.035, -0.018), 0.013, 0.011, 0x7d5633, Skin.Wood, 5)
    }
    m.quad(on(r0, -0.13), on(r1, -0.13), on(r1, -0.03), on(r0, -0.03), 0x8a6340, Skin.Board)
    // The cloth, laced along both sides. The miller has reefed it, so the
    // bare lattice shows at the tip, and the bars press through the canvas.
    const nu = 14,
      nv = 4,
      points: Vec[] = [],
      tones: Vec[] = [],
      index: number[] = [],
      canvas = paint(0xe6cf9c)
    for (let j = 0; j <= nu; j++)
      for (let k = 0; k <= nv; k++) {
        const u = j / nu,
          v = k / nv,
          r = r0 + 0.1 + (r1 - r0 - 0.12) * u * (0.84 - 0.2 * v)
        const belly = Math.sin(Math.PI * v) * ((j & 1 ? 0.066 : 0.034) + 0.014 * Math.sin(j * 1.1 + i))
        const slack = j === 0 ? 0.05 * Math.sin(v * Math.PI * 2 + i) : 0
        points.push(on(r + slack, width(r) * (0.04 + 0.95 * v), 0.012 + belly))
        const patch = (i + (j >> 1) * 3 + (k >> 1)) % 11 === 0 ? 0.76 : j & 1 ? 1.06 : 0.8
        tones.push(scaled(canvas, patch * (0.8 + 0.22 * Math.sin(Math.PI * v) + 0.06 * Math.sin(j * 1.9 + k + i))))
        if (j && k) {
          const p = j * (nv + 1) + k
          index.push(p - nv - 2, p - 1, p, p - nv - 2, p, p - nv - 1)
        }
      }
    m.patch(
      points,
      index,
      tones,
      Skin.Fabric,
      -0.4,
      points.map((_, q) => [Math.floor(q / (nv + 1)) / nu, (q % (nv + 1)) / nv])
    )
  }
  // Poll end: an oak block mortised for both stocks, wedged and iron-bound.
  m.box(0, 0, 0.03, 0.31, 0.31, 0.2, 0x6a4326, Skin.Wood)
  for (const z of [-0.05, 0.11]) {
    m.box(0, 0, z, 0.335, 0.335, 0.032, 0x514c48)
  }
  m.tube([0, 0, 0.1], [0, 0, 0.2], 0.11, 0.085, 0x7a4f2e, Skin.Wood, 12)
  m.tube([0, 0, 0.2], [0, 0, 0.235], 0.07, 0.04, 0x5e5954, Skin.Plain, 10)
  return m
}
export function house(
  kind: Kind,
  id: number,
  side: number,
  ornate = true,
  ends?: number[],
  shop = false,
  drop?: number,
  vein = 0
) {
  if (kind === 'gable') return gable(id, ornate, ends, shop)
  if (kind === 'fisher') return fisher(ornate, drop)
  if (kind === 'church') return church(side, ornate)
  if (kind === 'minster') return minster(side, ornate)
  if (kind === 'stable') return stable(side, ornate)
  const m = new HouseKit()
  if (kind === 'market') market(m, side)
  else if (kind === 'mill') mill(m)
  else if (kind === 'quarry' || kind === 'mine') works(m, kind === 'mine', vein)
  else if (crafts.includes(kind)) craft(m, kind, side, ornate)
  else if (cellars.includes(kind)) cellar(m, kind, side, ornate)
  else cottage(m, kind, id, side, shop)
  return m
}
export function construction() {
  const m = new HouseKit()
  m.box(0, -0.04, 0, 2.9, 0.45, 2.25, Stone, Skin.Stone, 0.7)
  for (const s of [-1, 1]) {
    for (const x of [-1.4, 0, 1.4]) m.box(x, 0.91, s * 1.11, 0.115, 1.9, 0.105, Wood)
    for (const y of [0.37, 1.46]) m.box(0, y, s * 1.11, 3.1, 0.085, 0.104, Oak)
    m.beam([-1.4, 0.15, 1.15 * s], [0, 1.37, 1.15 * s], 0.074, Oak)
    m.box(s * 1.4, 1.72, 0, 0.11, 0.17, 2.36, Wood)
  }
  timber(m, -1, 0, 1.46)
  crate(m, 0.91, 0.05, 1.21)
  sack(m, 0.42, 0, 1.52, 0.95)
  sack(m, 0.68, 0, 1.62, 0.9, { lean: -0.06 })
  ladder(m, [0.2, 0, 1.72], [0.12, 1.92, 1.16])
  implement(m, 'shovel', [1.24, 0, 1.46], [1.3, 0.82, 1.2])
  return m
}
