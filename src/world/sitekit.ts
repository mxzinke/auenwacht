/** What the masons and carpenters hold: their tools and the loads they carry.
 * Each is made around the grip of the hand at the origin; tools point along
 * +y from the grip, loads lie centred on it. */
import { Kit } from './kit'
import { Skin } from './materials'
import { Metal, Oak, Wood, tint } from './palette'
import { hewn } from './sculpt'

const ash = 0xa47f52,
  steel = 0xb9bcc0

/** A carpenter's hammer: a short helve, the head 0.2 up. */
export function hammer() {
  const k = new Kit()
  k.cylinder(0, -0.08, 0, 0.016, 0.014, 0.29, ash, 6, Skin.Wood)
  k.box(0, 0.2, 0.01, 0.045, 0.045, 0.13, Metal)
  k.box(0, 0.2, 0.085, 0.04, 0.04, 0.03, steel)
  return k
}
/** A wooden mallet for pegs. */
export function mallet() {
  const k = new Kit()
  k.cylinder(0, -0.08, 0, 0.016, 0.014, 0.29, ash, 6, Skin.Wood)
  k.tube([0, 0.2, -0.075], [0, 0.2, 0.075], 0.05, 0.05, 0x9a7448, Skin.Wood, 8)
  return k
}
/** The mason's trowel, its blade ahead of the grip. */
export function trowel() {
  const k = new Kit()
  k.cylinder(0, -0.02, 0, 0.015, 0.013, 0.09, ash, 6, Skin.Wood)
  k.beam([0, 0.07, 0], [0, 0.1, 0.03], 0.008, Metal)
  k.tri([-0.045, 0.1, 0.03], [0.045, 0.1, 0.03], [0, 0.1, 0.17], steel)
  k.tri([0.045, 0.1, 0.03], [-0.045, 0.1, 0.03], [0, 0.1, 0.17], steel)
  return k
}
/** A stake with a sharpened foot, held at its head. */
export function peg() {
  const k = new Kit()
  k.box(0, -0.08, 0, 0.035, 0.16, 0.035, 0xb08a5a, Skin.Wood)
  k.beam([0, -0.16, 0], [0, -0.21, 0], 0.03, 0x9a7448, 0.004)
  return k
}
/** A squared stone, carried against the belly. */
export function block() {
  const k = new Kit()
  hewn(k, 0, -0.07, 0, 0.22, 0.14, 0.16, 0.05, tint(0xcdbf9f, 0.97), 7)
  return k
}
/** A squared beam on the shoulder, along +z, the grip at its middle. */
export function beam() {
  const k = new Kit()
  k.beam([0, 0, -0.62], [0, 0, 0.62], 0.075, tint(0xb08454, 0.95), 0.07)
  for (const z of [-0.62, 0.62]) k.box(0, 0, z, 0.072, 0.067, 0.004, 0xd4b07a, Skin.Plain)
  return k
}
/** A bound bundle of riven shingles. */
export function shingles() {
  const k = new Kit()
  k.box(0, 0, 0, 0.2, 0.12, 0.32, tint(0xa98a62, 1.02), Skin.Board, 0.6)
  for (const z of [-0.1, 0.1]) k.box(0, 0, z, 0.21, 0.125, 0.02, 0x6b5235, Skin.Plain)
  return k
}
/** A pail of mortar, hanging from its handle. */
export function mortar() {
  const k = new Kit()
  k.cylinder(0, -0.2, 0, 0.075, 0.065, 0.15, tint(Oak, 0.9), 10, Skin.Board)
  k.cylinder(0, -0.068, 0, 0.066, 0.066, 0.008, 0xd9d4c6, 10, Skin.Plaster)
  k.tube([-0.072, -0.055, 0], [0, 0, 0], 0.005, 0.005, Wood, Skin.Plain, 4)
  k.tube([0, 0, 0], [0.072, -0.055, 0], 0.005, 0.005, Wood, Skin.Plain, 4)
  return k
}
