import { Kit } from './kit'
import { Skin } from './materials'
import { Dark, Metal, Oak, Wood, Straw, tint } from './palette'
import { tau } from './random'

/** The hand tools and field gear of the working day (crowd/daily.ts). A tool
 * held in two hands hangs from its upper grip down the -y axis, so a joint
 * from one hand through the other lays it along the arms. One-handed tools
 * stand up the +y axis from the fist, like those in equipment.ts. */

const ash = 0xb48a5a,
  steel = 0xb9bcc0,
  twine = 0xa98a5a,
  linen = 0xd9cdb0

/** The snath with its two grips, the blade at the foot pointing left and
 * lying flat when the snath leans forward at about forty degrees. */
function scythe() {
  const k = new Kit()
  k.tube([0, 0.02, 0], [0.02, -0.45, 0.01], 0.014, 0.015, ash, Skin.Wood, 6)
  k.tube([0.02, -0.45, 0.01], [0.0, -0.92, 0.0], 0.015, 0.016, ash, Skin.Wood, 6)
  for (const y of [-0.02, -0.4]) k.tube([0.01, y, 0], [0.01, y - 0.02, 0.1], 0.011, 0.011, Oak, Skin.Wood, 5)
  // The blade: a long shallow curve, thick at the back, a bright edge in front.
  const lean = 0.86
  const at = (s: number, w: number): [number, number, number] => [
    -0.4 * s,
    -0.93 + 0.02 * Math.sin(s * Math.PI) + w * Math.cos(lean),
    0.04 * Math.sin(s * Math.PI) + 0.05 * s * s + w * Math.sin(lean),
  ]
  for (let i = 0; i < 6; i++) {
    const a = i / 6,
      b = (i + 1) / 6
    const wa = 0.045 * (1 - a * 0.8),
      wb = 0.045 * (1 - b * 0.8)
    k.quad(at(a, 0), at(b, 0), at(b, wb), at(a, wa), tint(Metal, 1.1))
    k.quad(at(a, wa), at(b, wb), at(b, wb + 0.01), at(a, wa + 0.01), steel)
  }
  return k
}
/** A flail: the handstaff in the hands, the swipple hangs from its own joint. */
function flail() {
  const handle = new Kit(),
    swipple = new Kit()
  handle.tube([0, 0.05, 0], [0, -0.78, 0], 0.014, 0.016, ash, Skin.Wood, 6)
  handle.cylinder(0, -0.82, 0, 0.02, 0.02, 0.05, Dark, 6)
  swipple.tube([0, 0, 0], [0, -0.42, 0], 0.024, 0.022, Oak, Skin.Wood, 6)
  swipple.tube([0, 0.02, 0], [0, -0.04, 0], 0.026, 0.026, twine, Skin.Plain, 5)
  return { handle, swipple }
}
/** A two-tined hayfork, or the same with a sheaf on its tines. */
function fork(sheaf: boolean) {
  const k = new Kit()
  k.tube([0, 0.05, 0], [0, -0.95, 0], 0.014, 0.016, ash, Skin.Wood, 6)
  for (const x of [-0.035, 0.035]) {
    k.tube([0, -0.93, 0], [x, -1.0, 0.01], 0.008, 0.007, Metal, Skin.Plain, 4)
    k.tube([x, -1.0, 0.01], [x * 1.1, -1.17, 0.05], 0.007, 0.003, Metal, Skin.Plain, 4)
  }
  if (sheaf) bundle(k, [0, -1.12, 0.12], 0.9, Math.PI / 2)
  return k
}
/** A sheaf: stalks bound at the waist, ears at one end. */
function bundle(k: Kit, [x, y, z]: [number, number, number], s = 1, tilt = 0) {
  k.at(x, y, z, 0, () => {
    const c = Math.cos(tilt),
      q = Math.sin(tilt)
    const p = (u: number, r: number, a: number): [number, number, number] => [
      Math.sin(a) * r,
      u * c - Math.cos(a) * r * q,
      u * q + Math.cos(a) * r * c,
    ]
    for (let i = 0; i < 7; i++) {
      const a = (i * tau) / 7
      k.tube(p(-0.2 * s, 0.035 * s, a), p(0.1 * s, 0.03 * s, a), 0.022 * s, 0.02 * s, tint(Straw, 0.85 + 0.04 * i))
      k.blob(...p(0.15 * s, 0.045 * s, a + 0.3), 0.03 * s, 0.06 * s, 0.03 * s, tint(Straw, 1.05 + 0.03 * (i % 3)))
    }
    k.cylinder(0, -0.04 * s, 0, 0.05 * s, 0.05 * s, 0.03 * s, 0x9a7034, 7)
  })
}
/** The weeding hoe: a narrow blade across the end of the haft. */
function hoe() {
  const k = new Kit()
  k.tube([0, 0.05, 0], [0, -0.82, 0], 0.013, 0.015, ash, Skin.Wood, 6)
  k.box(0, -0.84, 0.05, 0.13, 0.012, 0.1, Metal)
  k.box(0, -0.84, 0.1, 0.13, 0.014, 0.008, steel)
  return k
}
/** A wooden hay rake with a row of pegs. */
function rake() {
  const k = new Kit()
  k.tube([0, 0.05, 0], [0, -0.92, 0], 0.012, 0.014, ash, Skin.Wood, 6)
  k.box(0, -0.94, 0, 0.36, 0.025, 0.025, Oak, Skin.Wood)
  for (let i = 0; i < 9; i++)
    k.tube([-0.16 + i * 0.04, -0.95, 0], [-0.16 + i * 0.04, -0.95, 0.06], 0.005, 0.004, Wood)
  return k
}
/** A spade with an iron-shod blade. */
function spade() {
  const k = new Kit()
  k.tube([0, 0.05, 0], [0, -0.66, 0], 0.014, 0.016, ash, Skin.Wood, 6)
  k.tube([-0.05, 0.04, 0], [0.05, 0.04, 0], 0.012, 0.012, ash, Skin.Wood, 5)
  k.box(0, -0.76, 0, 0.12, 0.2, 0.016, Oak, Skin.Board)
  k.box(0, -0.86, 0, 0.125, 0.03, 0.02, Metal)
  return k
}
/** The baker's peel: a long pole and a thin round board. */
function peel(loaf: boolean) {
  const k = new Kit()
  k.tube([0, 0.05, 0], [0, -1.05, 0], 0.012, 0.013, ash, Skin.Wood, 6)
  k.cylinder(0, -1.17, 0.012, 0.1, 0.1, 0.008, tint(Oak, 1.2), 10, Skin.Board)
  if (loaf) k.blob(0, -1.17, 0.045, 0.07, 0.07, 0.04, 0xc98a45, 0.82, 0.03, Skin.Plain, true)
  return k
}
/** Smith's tongs, gripping a glowing bar or empty. */
function tongs(hot: boolean) {
  const k = new Kit()
  for (const x of [-0.012, 0.012]) k.tube([x, -0.05, 0], [x * 0.3, 0.28, 0], 0.008, 0.007, Dark, Skin.Plain, 4)
  if (hot) k.box(0, 0.33, 0, 0.022, 0.12, 0.022, 0xff8a3a)
  return k
}
/** A sack of grain or flour, carried on the shoulder. */
function sack() {
  const k = new Kit()
  k.blob(0, 0, 0, 0.12, 0.22, 0.11, linen, 0.7, 0.06, Skin.Fabric, true)
  k.cylinder(0, 0.2, 0, 0.04, 0.03, 0.05, twine, 6)
  return k
}
/** A seed cloth slung from the shoulder, bulging at the left hip. */
function seedcloth() {
  const k = new Kit()
  k.blob(-0.12, 0.42, 0.12, 0.11, 0.08, 0.1, linen, 0.72, 0.05, Skin.Fabric, true)
  k.tube([-0.2, 0.44, 0.08], [0.1, 0.82, -0.02], 0.012, 0.012, linen, Skin.Fabric, 4)
  k.tube([0.1, 0.82, -0.02], [-0.2, 0.44, 0.16], 0.012, 0.012, linen, Skin.Fabric, 4)
  return k
}
/** A fishing net, hanging in folds from the hands or thrown open. */
function net() {
  const bundled = new Kit(),
    open = new Kit()
  bundled.blob(0, -0.12, 0, 0.09, 0.14, 0.06, 0x8f8a6a, 0.6, 0.05, Skin.Fabric, true)
  for (let i = 0; i < 12; i++) {
    const a = (i * tau) / 12,
      b = ((i + 1) * tau) / 12
    open.tri(
      [0, 0, 0],
      [Math.sin(a) * 0.5, -0.05, Math.cos(a) * 0.5],
      [Math.sin(b) * 0.5, -0.05, Math.cos(b) * 0.5],
      0x8f8a6a,
      Skin.Fabric
    )
    open.blob(Math.sin(a) * 0.5, -0.06, Math.cos(a) * 0.5, 0.015, 0.015, 0.015, Dark)
  }
  return { bundled, open }
}
/** The ard plough: share, mouldboard, beam to the yoke and two stilts.
 * Origin at the share on the ground, +z towards the ox. */
function plough() {
  const k = new Kit()
  k.beam([0, 0.02, 0.12], [0, 0.03, -0.32], 0.07, Oak, 0.05)
  k.box(0, 0.01, 0.18, 0.05, 0.03, 0.14, Metal)
  k.quad([0.03, 0.0, 0.08], [0.16, 0.0, -0.2], [0.14, 0.15, -0.25], [0.03, 0.14, 0.04], tint(Oak, 0.85), Skin.Board)
  k.beam([0, 0.04, 0.02], [0, 0.35, 0.36], 0.06, Wood)
  k.beam([0, 0.35, 0.36], [0, 0.55, 1.05], 0.055, Wood)
  for (const s of [-1, 1]) {
    k.beam([0.02 * s, 0.03, -0.25], [0.15 * s, 0.4, -0.62], 0.04, Oak)
    k.tube([0.15 * s, 0.4, -0.62], [0.17 * s, 0.46, -0.66], 0.022, 0.02, Dark, Skin.Wood, 5)
  }
  k.beam([-0.1, 0.22, -0.43], [0.1, 0.22, -0.43], 0.03, Oak)
  return k
}
/** A light wooden harrow, drawn on a rope over the shoulder. */
function harrow() {
  const k = new Kit()
  for (const x of [-0.32, -0.11, 0.11, 0.32]) k.box(x, 0.04, 0, 0.05, 0.05, 0.6, Oak, Skin.Wood)
  for (const z of [-0.25, 0.05, 0.27]) k.box(0, 0.06, z, 0.72, 0.04, 0.05, Wood, Skin.Wood)
  for (const x of [-0.32, -0.11, 0.11, 0.32])
    for (const z of [-0.2, 0, 0.2]) k.tube([x, 0.03, z], [x, -0.05, z + 0.02], 0.012, 0.006, Dark, Skin.Plain, 4)
  return k
}
/** The farm wagon's load of sheaves, its height scaled by how full it is. */
function sheaves() {
  const k = new Kit()
  for (let j = 0; j < 3; j++)
    for (let i = 0; i < 5; i++)
      for (const s of [-1, 1])
        bundle(k, [s * (0.2 - j * 0.03), 0.06 + j * 0.13, -0.6 + i * 0.3], 0.95, (s * Math.PI) / 2)
  return k
}
function billet() {
  const k = new Kit()
  k.tube([0, 0, 0], [0, 0.2, 0], 0.06, 0.058, 0x6a4a30, Skin.Wood, 7)
  k.cylinder(0, 0.2, 0, 0.058, 0.058, 0.004, 0xd0a670, 7)
  return k
}
/** A dough trough on its trestle, the dough lying in it. */
function trough() {
  const k = new Kit()
  for (const x of [-0.3, 0.3]) for (const z of [-0.12, 0.12]) k.box(x, 0.2, z, 0.04, 0.4, 0.04, Wood)
  k.box(0, 0.44, 0, 0.78, 0.1, 0.3, Oak, Skin.Board)
  k.blob(0, 0.5, 0, 0.26, 0.04, 0.1, 0xf1dcae, 0.8, 0.02, Skin.Plain, true)
  return k
}
/** A gutting board on two posts, a fish on it. */
function board() {
  const k = new Kit()
  for (const x of [-0.25, 0.25]) k.box(x, 0.2, 0, 0.05, 0.4, 0.05, Wood)
  k.box(0, 0.41, 0, 0.62, 0.035, 0.24, tint(Oak, 1.1), Skin.Board)
  k.blob(0.05, 0.445, 0, 0.12, 0.025, 0.04, 0x9fb0b6, 0.7, 0.03, Skin.Plain, true)
  return k
}
/** A chisel for the mason's left hand. */
function chisel() {
  const k = new Kit()
  k.tube([0, -0.04, 0], [0, 0.12, 0], 0.01, 0.008, Metal, Skin.Plain, 5)
  return k
}
/** A short stake and a rail for the fence. */
function stake() {
  const k = new Kit()
  k.tube([0, 0, 0], [0, 0.5, 0], 0.03, 0.026, Wood, Skin.Wood, 6)
  return k
}
/** A rope or trace one unit long down -y, stretched by its joint. */
function rope() {
  const k = new Kit()
  k.tube([0, 0, 0], [0, -1, 0], 0.008, 0.008, 0x8a6e48, Skin.Plain, 4, false)
  return k
}
/** The swingletree behind the ox and the yoke on its neck. */
function swingle() {
  const k = new Kit()
  k.tube([-0.21, 0, 0], [0.21, 0, 0], 0.018, 0.018, Oak, Skin.Wood, 5)
  k.beam([-0.22, 1.21 - 0.88, 1.21], [0.22, 1.21 - 0.88, 1.21], 0.06, Oak, 0.08)
  return k
}
/** A sapling with its root ball, for the forester to plant. */
function sapling() {
  const k = new Kit()
  k.blob(0, 0, 0, 0.07, 0.05, 0.07, 0x5a4030, 0.7, 0.04, Skin.Rock)
  k.tube([0, 0, 0], [0, 0.5, 0], 0.012, 0.006, 0x5a3a24, Skin.Wood, 5)
  for (let i = 0; i < 4; i++)
    k.blob(
      0,
      0.18 + i * 0.09,
      0,
      0.12 - i * 0.025,
      0.06,
      0.12 - i * 0.025,
      tint(0x3f5e2a, 0.9 + 0.06 * i),
      0.6,
      0.05,
      Skin.Leaves
    )
  return k
}

/** A clay bread oven on a stone plinth, its mouth towards +z, embers inside. */
function oven() {
  const k = new Kit()
  k.box(0, 0.15, 0, 0.78, 0.3, 0.8, 0x8d8273, Skin.Stone, 0.6)
  k.blob(0, 0.3, -0.02, 0.34, 0.3, 0.36, 0x9c8066, 0.7, 0.04, Skin.Plaster, true)
  // The mouth: a dark arch with the glow of the embers at its floor.
  k.box(0, 0.4, 0.33, 0.2, 0.18, 0.06, 0x1d1714)
  k.box(0, 0.33, 0.34, 0.15, 0.03, 0.06, 0xd2501a)
  k.box(0, 0.51, 0.35, 0.26, 0.04, 0.05, 0x5d4a3a, Skin.Stone)
  k.box(0.27, 0.31, 0.38, 0.2, 0.025, 0.1, tint(Oak, 0.9), Skin.Wood)
  return k
}

export function tackle() {
  const { handle, swipple } = flail()
  const { bundled, open } = net()
  return {
    scythe: scythe(),
    flail: handle,
    swipple,
    fork: fork(false),
    pitch: fork(true),
    hoe: hoe(),
    rake: rake(),
    spade: spade(),
    peel: peel(false),
    bread: peel(true),
    tongs: tongs(false),
    glowing: tongs(true),
    sack: sack(),
    seedcloth: seedcloth(),
    net: bundled,
    cast: open,
    plough: plough(),
    harrow: harrow(),
    sheaves: sheaves(),
    billet: billet(),
    trough: trough(),
    board: board(),
    chisel: chisel(),
    stake: stake(),
    sapling: sapling(),
    rope: rope(),
    swingle: swingle(),
    oven: oven(),
    sheaf: (() => {
      const k = new Kit()
      bundle(k, [0, 0, 0], 1)
      return k
    })(),
  }
}
