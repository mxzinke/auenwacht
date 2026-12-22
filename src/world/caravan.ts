// A two-wheeled cart, a draught horse and their tack. All parts face +Z.
// Limb angles and the wheel revolution are driven by ground distance.
import { Kit } from './kit'
import { wheel } from './details'
import { banner, Cream, Gold, Oak, Wood, tint } from './palette'
import { bucket, log, rope, rough, sack } from './props'
import { hewn, limb, stone } from './sculpt'
import { Skin } from './materials'
import { steed } from './horse'
export const wheelRadius = 0.34
// The military supply wagon uses the same bed and load as the caravan.
// Fit only the pennon when a new lord appears during a battle.
const beds = new Map<boolean, { cart: Kit; sacks: Kit }>()
const deck = 0.4,
  l = 0.6
function bed() {
  const cart = new Kit(),
    sacks = new Kit(),
    w = 0.34
  rough(() => {
    for (let i = 0; i < 6; i++)
      cart.box(
        (i - 2.5) * 0.118,
        deck,
        0,
        0.11,
        0.036,
        l * 2 * (0.98 + 0.03 * (i % 2)),
        tint(Oak, 0.8 + 0.09 * ((i * 3) % 4)),
        Skin.Wood,
        0.8
      )
    for (const z of [-0.48, 0, 0.48]) cart.box(0, deck - 0.05, z, w * 2.1, 0.06, 0.07, Wood, Skin.Wood)
    for (const s of [-1, 1]) {
      for (let i = 0; i < 2; i++) {
        cart.box(
          s * (w + 0.02 + i * 0.024),
          deck + 0.105 + i * 0.125,
          0,
          0.022,
          0.108,
          l * 2.04,
          tint(Oak, 0.92 + 0.14 * ((i + s) & 1)),
          Skin.Wood,
          0.86
        )
        cart.box(
          0,
          deck + 0.105 + i * 0.125,
          s * (l + 0.012),
          w * 2 + i * 0.05,
          0.108,
          0.022,
          tint(Oak, 1.02 - 0.1 * i),
          Skin.Wood,
          0.86
        )
      }
      for (const z of [-0.88, 0, 0.88])
        cart.beam([s * (w + 0.036), deck - 0.07, z * l], [s * (w + 0.095), deck + 0.36, z * l], 0.042, Wood)
    }
    cart.box(0, wheelRadius, 0, w * 2 + 0.26, 0.075, 0.08, 0x5d3b22, Skin.Wood)
  })
  for (const s of [-1, 1]) {
    // Bent ash shafts reach along the horse and hang in its back band.
    limb(
      cart,
      [
        { p: [s * 0.25, deck - 0.06, -l], r: 0.03 },
        { p: [s * 0.26, deck - 0.05, l], r: 0.034 },
        { p: [s * 0.325, 0.47, 1.05], r: 0.03 },
        { p: [s * 0.322, 0.56, 1.6], r: 0.026 },
        { p: [s * 0.29, 0.58, 2.02], r: 0.018 },
      ],
      6,
      0x80543a,
      Skin.Wood
    )
    rope(cart, [s * 0.36, deck + 0.33, -0.6], [s * 0.36, deck + 0.32, 0.6], 0.012, 0.03)
    for (const z of [-0.36, 0, 0.36])
      sack(sacks, s * 0.17, deck + 0.015, z * 1.06, 1.06 - 0.09 * Math.abs(z + s * 0.1), {
        lean: s * 0.05,
        yaw: z * 6 + s,
        tone: z ? 0xc7ae82 : 0xd6bf94,
      })
  }
  sack(sacks, 0.02, deck + 0.24, -0.16, 0.92, { lean: 0.09, yaw: 1.3 })
  sack(sacks, -0.03, deck + 0.23, 0.2, 0.9, { lean: -0.07, yaw: 4.2 })
  // Pail and drag shoe swing under the bed, a small pennon flies above it.
  bucket(cart, 0.02, 0.08, -0.42, 0.9, false)
  cart.tube([0.02, 0.22, -0.42], [0.02, deck - 0.05, -0.44], 0.006, 0.006, 0x4f4a47)
  cart.cylinder(0.4, 0.66, -0.56, 0.018, 0.013, 0.8, Oak, 6)
  return { cart, sacks }
}
export function wagonBed(pennon: number) {
  let base = beds.get(Kit.soft)
  if (!base) beds.set(Kit.soft, (base = bed()))
  const cart = base.cart.copyFaces(),
    sacks = base.sacks
  cart.tri([0.4, 1.44, -0.56], [0.4, 1.246, -0.56], [0.36, 1.326, -0.9], pennon, Skin.Fabric)
  cart.tri([0.4, 1.427, -0.573], [0.4, 1.386, -0.573], [0.36, 1.326, -0.9], Gold)
  cart.box(0, deck + 0.3, -l - 0.03, 0.18, 0.03, 0.02, 0x4d2c1c)
  return { cart, sacks }
}
export function caravan(pennon = banner(0)) {
  const { cart, sacks } = wagonBed(pennon)
  const rim = new Kit(),
    logs = new Kit(),
    rocks = new Kit()
  for (let j = 0; j < 3; j++)
    for (let i = 0; i < 3 - j; i++) {
      const x = (i - (2 - j) / 2) * 0.206,
        y = deck + 0.115 + j * 0.172
      log(
        logs,
        [x, y, -0.96 + 0.05 * ((i * 2 + j) % 3)],
        [x, y, 0.72 - 0.06 * ((i + j) % 2)],
        0.1,
        i * 5 + j * 3 + 1,
        10
      )
    }
  for (const z of [-0.42, 0.36]) rope(logs, [-0.35, deck + 0.05, z], [0.35, deck + 0.05, z], 0.014, -0.62)
  for (const [x, y, z, a, k, t] of [
    [-0.16, 0, -0.33, 0.05, 0.42, 0],
    [0.17, 0, -0.3, -0.06, 0.46, 1],
    [-0.15, 0, 0.14, -0.04, 0.44, 2],
    [0.18, 0, 0.16, 0.08, 0.4, 3],
    [0.02, 0.22, -0.18, 0.2, 0.44, 4],
  ])
    hewn(rocks, x, deck + 0.02 + y, z, 0.31, 0.21, k, a, [0xb9ad97, 0xa89d8a, 0xc4b89f][t % 3], t + 2)
  stone(rocks, [0.04, deck + 0.1, 0.45], [0.13, 0.1, 0.09], 0xa89d8a, { seed: 3, detail: 2, moss: 0 })
  rim.at(0, 0, 0, Math.PI / 2, () => wheel(rim, 0, 0, 0, wheelRadius))
  return { cart, rim, ...steed(), sacks, logs, rocks, canopy: livery() }
}

// A striped tilt over the letter wagon. The cloth dips slightly between the
// three hazel hoops. A gold edge and blue points distinguish the royal dispatch.
function livery() {
  const k = new Kit(),
    azure = banner(0)
  const point = (i: number, j: number): [number, number, number] => {
    const t = (Math.PI * i) / 12
    return [Math.cos(t) * 0.447, 0.89 + Math.sin(t) * 0.495 - (j % 2 ? 0.034 : 0), -0.6 + j * 0.3]
  }
  for (let i = 0; i < 12; i++) {
    const color = i % 3 === 1 ? Cream : azure
    for (let j = 0; j < 4; j++)
      k.quad(point(i, j), point(i + 1, j), point(i + 1, j + 1), point(i, j + 1), color, Skin.Fabric)
    for (const j of [0, 2, 4]) {
      k.tube(point(i, j), point(i + 1, j), 0.016, 0.016, j === 2 ? Oak : Gold, Skin.Plain, 5, false)
    }
  }
  for (const s of [-1, 1]) {
    for (const z of [-0.57, 0, 0.57])
      k.tube([s * 0.38, 0.59, z], [s * 0.447, 0.89, z], 0.02, 0.022, Wood, Skin.Wood, 6)
    for (let j = 0; j < 6; j++) {
      const z = j * 0.2 - 0.6,
        x = s * 0.452
      k.quad([x, 0.807, z], [x, 0.91, z], [x, 0.91, z + 0.2], [x, 0.807, z + 0.2], azure, Skin.Fabric)
      k.tri([x, 0.81, z], [x, 0.738, z + 0.1], [x, 0.81, z + 0.2], azure, Skin.Fabric)
      k.blob(x, 0.81, z + 0.1, 0.012, 0.02, 0.02, Gold)
    }
    k.box(s * 0.454, 0.89, 0, 0.015, 0.022, 1.203, Gold)
    k.box(s * 0.415, 0.557, 0, 0.033, 0.254, 0.303, azure, Skin.Fabric)
    k.box(s * 0.434, 0.55, 0, 0.01, 0.044, 0.29, Gold)
    k.box(s * 0.436, 0.55, 0, 0.016, 0.217, 0.048, Gold)
  }
  // Wax and ribbon on the leather dispatch case facing the back of the cart.
  k.box(0, 0.575, -0.587, 0.383, 0.252, 0.088, 0x743c1f, Skin.Fabric)
  k.box(0, 0.6, -0.631, 0.065, 0.207, 0.022, Cream)
  k.blob(0, 0.557, -0.653, 0.061, 0.061, 0.018, 0xaa2b17)
  return k
}
