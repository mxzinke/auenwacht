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
  hunter: [2, 0],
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
