// Pieces of the mischief without a letter: torches and sacks of the night
// visitors, the cask merchant's barrels, the kidnapped master's stump, the
// bucket line and the enemy's supply cart. Grips sit at the origin.
import { Kit, type Vec } from './kit'
import { Dark, Oak, Wood, tint } from './palette'
import { Skin } from './materials'
import { tau } from './random'
import { barrel, bucket, neck, sack } from './props'
import { wagonBed } from './caravan'

const rag = 0x3a2a1e,
  rope = 0xa88c5c,
  soot = 0x1d1916

/** A pine torch: the grip at the origin, a pitch-soaked rag on top. */
export function torch() {
  const k = new Kit()
  k.cylinder(0, -0.1, 0, 0.013, 0.016, 0.52, Wood, 6, Skin.Wood)
  k.blob(0, 0.43, 0, 0.032, 0.05, 0.032, rag, 0.6, 0.25)
  for (let i = 0; i < 3; i++) k.blob(0, 0.4 + i * 0.03, 0, 0.036, 0.008, 0.036, tint(rag, 0.7))
  return k
}
/** Where the flame of a torch sits above the grip. */
export const flame = 0.5

/** A sack: rolled up and empty under the arm, or bulging on the back. */
export function loot() {
  const empty = new Kit(),
    full = new Kit()
  empty.at(0, 0, 0, 0, () => {
    empty.tube([-0.1, 0, 0], [0.1, 0, 0], 0.035, 0.035, 0xb59a6e, Skin.Fabric, 7)
    empty.blob(0.1, 0, 0, 0.03, 0.045, 0.04, 0xa68b62)
  })
  // The bulging sack hangs from the shoulder, its neck in the fist.
  sack(full, 0, 0.06 - neck * 1.25, -0.02, 1.25, { tone: 0xb8996a, lean: 0.12 })
  full.tube([0, -0.06, -0.02], [0, 0.03, 0.02], 0.02, 0.015, 0xa68b62, Skin.Fabric, 6)
  return { empty, full }
}

/** The merchant's barrels: shut, open, the loose lid and a face below it. */
/** Height of the barrels on the merchant's cart. */
export const cask = 0.462 * 0.6
export function casks() {
  const shut = new Kit(),
    open = new Kit(),
    lid = new Kit(),
    peek = new Kit()
  const s = 0.6,
    top = cask
  barrel(shut, 0, 0, 0, s, 0x8b6338)
  barrel(open, 0, 0, 0, s, 0x8b6338)
  open.cylinder(0, top - 0.02, 0, 0.078, 0.078, 0.006, 0x16110d, 12)
  lid.cylinder(0, 0, 0, 0.088, 0.088, 0.016, tint(Oak, 0.9), 12, Skin.Board)
  lid.box(0, 0.018, 0, 0.17, 0.008, 0.026, tint(Oak, 0.7), Skin.Wood)
  // Only the eyes catch the light under the lid.
  peek.blob(0, -0.02, 0, 0.08, 0.03, 0.08, 0x16110d)
  for (const x of [-1, 1]) {
    peek.blob(x * 0.032, 0.008, 0.052, 0.026, 0.02, 0.014, 0xf6efdc)
    peek.blob(x * 0.032, 0.008, 0.064, 0.011, 0.011, 0.006, 0x1a1410)
  }
  return { shut, open, lid, peek, top, span: 0.22 }
}

/** A folding rule of four ash slats, opened into a zigzag. */
export function rule() {
  const k = new Kit()
  let p: Vec = [0, 0, 0]
  for (let i = 0; i < 4; i++) {
    const a = 0.35 * (i % 2 ? -1 : 1)
    const q: Vec = [p[0] + Math.sin(a) * 0.075, p[1] + 0.012, p[2] + Math.cos(a) * 0.075]
    k.beam(p, q, 0.014, i % 2 ? 0xe2c27a : 0xd9b264, 0.004, Skin.Plain)
    k.blob(q[0], q[1], q[2], 0.006, 0.006, 0.006, 0x5a554f)
    p = q
  }
  return k
}

/** A sawn stump with a rope round it and round whoever sits on it. */
export function stump() {
  const k = new Kit(),
    bonds = new Kit()
  k.cylinder(0, 0, 0, 0.16, 0.14, 0.24, 0x6a4a30, 9, Skin.Wood)
  k.cylinder(0, 0.24, 0, 0.14, 0.13, 0.008, 0xc59a66, 9)
  for (let i = 0; i < 4; i++) {
    const a = (i * tau) / 4 + 0.4
    k.beam(
      [Math.sin(a) * 0.13, 0.05, Math.cos(a) * 0.13],
      [Math.sin(a) * 0.24, 0, Math.cos(a) * 0.24],
      0.04,
      0x5c3f28
    )
  }
  // Two turns of rope round the chest, tied behind to the stump.
  for (const y of [0.5, 0.56]) {
    const n = 12
    for (let i = 0; i < n; i++) {
      const a = (i * tau) / n,
        b = ((i + 1) * tau) / n
      bonds.tube(
        [Math.sin(a) * 0.13, y, Math.cos(a) * 0.1],
        [Math.sin(b) * 0.13, y, Math.cos(b) * 0.1],
        0.009,
        0.009,
        rope,
        Skin.Plain,
        4,
        false
      )
    }
  }
  bonds.tube([0, 0.5, -0.1], [0, 0.22, -0.17], 0.009, 0.009, rope, Skin.Plain, 4)
  return { stump: k, bonds }
}

/** A leather pail held by its bail. */
export function pail() {
  const k = new Kit()
  bucket(k, 0, -0.2, 0, 0.8)
  k.tube([-0.07, -0.06, 0], [0, 0, 0], 0.006, 0.006, Dark, Skin.Plain, 4)
  k.tube([0, 0, 0], [0.07, -0.06, 0], 0.006, 0.006, Dark, Skin.Plain, 4)
  return k
}

/** Charred rafters that stick out of a burnt roof. */
export function rafters() {
  const k = new Kit()
  for (let i = 0; i < 5; i++) {
    const x = (i - 2) * 0.32 + (i % 2 ? 0.05 : -0.04)
    k.beam([x, 0, -0.5], [x + 0.03, 0.5 - (i % 3) * 0.14, 0], 0.075, i % 2 ? soot : 0x2a221c, 0.075)
    k.beam([x, 0, 0.5], [x - 0.02, 0.46 - (i % 2) * 0.18, 0], 0.075, 0x241d18, 0.075)
  }
  k.beam([-0.72, 0.42, 0], [0.55, 0.36, 0], 0.085, soot, 0.085)
  return k
}

/** How far ahead of the axle the ox walks, between the shafts. */
export const ox = 1.58
/** An ox cart: the cart of the caravan and a yoke on the ox's neck. */
export function wagon(pennon: number) {
  const { cart, sacks } = wagonBed(pennon)
  const yoke = new Kit()
  yoke.beam([-0.26, 0.8, ox + 0.38], [0.26, 0.8, ox + 0.38], 0.06, Oak, 0.08)
  for (const x of [-0.14, 0.14])
    yoke.tube([x, 0.8, ox + 0.38], [x * 0.8, 0.6, ox + 0.44], 0.012, 0.012, 0x5a4a3a, Skin.Plain, 5)
  return { cart, sacks, yoke }
}

/** Strings of smoked sausages on a rack along the side of the bed. */
export function sausages() {
  const k = new Kit()
  for (const z of [-0.45, 0.45]) k.cylinder(-0.36, 0.4, z, 0.016, 0.014, 0.62, Wood, 6)
  k.beam([-0.36, 0.98, -0.45], [-0.36, 0.98, 0.45], 0.018, Wood, 0.018)
  for (let j = 0; j < 4; j++) {
    const z0 = -0.36 + j * 0.24
    for (let i = 0; i < 4; i++) {
      const y = 0.95 - i * 0.075,
        z = z0 + (i % 2 ? 0.02 : -0.02)
      k.tube([-0.36, y, z], [-0.37, y - 0.07, z + 0.01], 0.019, 0.017, i % 2 ? 0x8a3b26 : 0x7a3020, Skin.Plain, 6)
    }
  }
  return k
}
