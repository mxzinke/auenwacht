import * as T from 'three'
import { Kit } from '../world/kit'
import { Skin } from '../world/materials'
import { Cream, Dark, Gold, Ink, Metal, Oak, Wood } from '../world/palette'

/** Which wardrobe suits a trade: straw hats in the field, a white cap in the
 * bakery. The card and the voice read the same number as the painter. */
const wardrobe: Record<string, number[]> = {
  woodcutter: [2],
  quarry: [4],
  farm: [6, 7, 0, 9],
  mill: [4],
  bakery: [1],
  mine: [2],
  fisher: [0],
  smithy: [8],
  stable: [0],
  market: [8],
  church: [4],
  house: [3, 6, 9, 2],
  gable: [7, 0, 3, 8, 9],
  mason: [4, 9],
  kiln: [2, 6],
  smelter: [8],
  armoury: [8, 3],
  powder: [5],
  drill: [3],
  minster: [4, 9, 0],
  sawmill: [2, 4],
  hops: [0, 6],
  brewery: [3, 8],
  tavern: [8, 1],
  vineyard: [6, 0],
  sheepfold: [2, 4],
  tannery: [2, 8],
  weaver: [1, 7],
}
export const outfits = (kind: string, i: number) => {
  const w = wardrobe[kind] ?? [6, 0]
  return w[i % w.length]
}

export function bench() {
  const k = new Kit()
  k.box(0, 0.231, 0, 0.94, 0.042, 0.245, Wood, Skin.Board)
  for (const s of [-1, 1]) {
    k.box(s * 0.37, 0.104, 0, 0.062, 0.222, 0.197, Oak, Skin.Wood)
    k.beam([s * 0.37, 0.12, -0.02], [s * 0.21, 0.212, -0.02], 0.031, Oak)
  }
  k.box(0, 0.104, 0, 0.7, 0.036, 0.034, Oak, Skin.Wood)
  return k
}
export function lamp() {
  const k = new Kit()
  k.tube([0, 0, 0], [0, -0.055, 0], 0.006, 0.006, Dark, Skin.Plain, 5)
  k.cylinder(0, -0.083, 0, 0.041, 0.014, 0.036, Metal, 6)
  k.cylinder(0, -0.171, 0, 0.031, 0.036, 0.09, 0xffe39a, 6)
  k.cylinder(0, -0.194, 0, 0.041, 0.041, 0.021, Metal, 6)
  for (const x of [-1, 1])
    for (const z of [-1, 1]) k.beam([x * 0.027, -0.18, z * 0.027], [x * 0.027, -0.075, z * 0.027], 0.007, Dark)
  return k
}
/** The village dog: body, tail and one leg. */
export function dog(): [Kit, Kit, Kit] {
  const coat = 0xb07a43,
    pale = 0xe9cfa2
  const k = new Kit()
  const soft = (x: number, y: number, z: number, w: number, h: number, d: number, c: number) =>
    k.blob(x, y, z, w, h, d, c, 0.8, 0.01, Skin.Plain, true)
  soft(0, 0.266, 0.118, 0.087, 0.102, 0.121, coat)
  soft(0, 0.275, -0.03, 0.077, 0.081, 0.146, coat)
  soft(0, 0.268, -0.156, 0.081, 0.087, 0.097, coat)
  soft(0, 0.232, 0.154, 0.057, 0.071, 0.077, pale)
  k.tube([0, 0.291, 0.164], [0, 0.402, 0.257], 0.066, 0.049, coat, Skin.Plain, 8)
  k.tube([0, 0.309, 0.176], [0, 0.331, 0.197], 0.068, 0.063, 0x9d3021, Skin.Plain, 8)
  soft(0, 0.431, 0.273, 0.064, 0.061, 0.069, coat)
  k.tube([0, 0.413, 0.303], [0, 0.399, 0.392], 0.042, 0.027, pale, Skin.Plain, 8)
  k.blob(0, 0.411, 0.401, 0.017, 0.014, 0.012, Ink)
  for (const s of [-1, 1]) {
    k.blob(s * 0.033, 0.448, 0.327, 0.01, 0.012, 0.009, Ink)
    soft(s * 0.063, 0.429, 0.247, 0.017, 0.056, 0.032, 0x71441f)
  }
  const tail = new Kit()
  tail.tube([0, 0, 0], [0, 0.092, -0.096], 0.023, 0.02, coat, Skin.Plain, 6)
  tail.tube([0, 0.092, -0.096], [0, 0.192, -0.091], 0.02, 0.008, pale, Skin.Plain, 6)
  const paw = new Kit()
  paw.tube([0, 0.02, 0], [0, -0.107, -0.013], 0.034, 0.021, coat, Skin.Plain, 6)
  paw.tube([0, -0.107, -0.013], [0, -0.203, 0.006], 0.021, 0.018, pale, Skin.Plain, 6)
  paw.blob(0, -0.208, 0.02, 0.022, 0.017, 0.033, Cream)
  return [k, tail, paw]
}
/** Lantern light on the road and the golden ring around whoever is spoken to. */
export function halo(plume: T.Texture) {
  const disc = new T.PlaneGeometry(1, 1).rotateX(-Math.PI * 0.5)
  const paint = new T.MeshBasicMaterial({
    map: plume,
    color: 0xffa640,
    transparent: true,
    opacity: 0.44,
    depthWrite: false,
    blending: T.AdditiveBlending,
  })
  const ring = new T.RingGeometry(0.297, 0.326, 44).rotateX(-Math.PI * 0.5)
  const gold = new T.MeshBasicMaterial({
    color: Gold,
    transparent: true,
    opacity: 0.78,
    depthWrite: false,
    polygonOffset: true,
    polygonOffsetFactor: -2,
    polygonOffsetUnits: -4,
  })
  return { disc, paint, ring, gold, dispose: () => [disc, paint, ring, gold].forEach(o => o.dispose()) }
}
