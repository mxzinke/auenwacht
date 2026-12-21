import { Kit } from './kit'
import { Cream, Gold, Dark, Oak, Metal, Wood, tint } from './palette'
import { Skin } from './materials'

export function fieldkit() {
  const quiver = new Kit(),
    axe = new Kit(),
    hammer = new Kit(),
    pick = new Kit(),
    sickle = new Kit(),
    hood = new Kit(),
    pouch = new Kit()
  const steel = 0xceced2,
    hide = 0x6a3320
  quiver.beam([0.053, 0.286, -0.182], [-0.115, 0.686, -0.19], 0.131, hide)
  quiver.beam([-0.102, 0.641, -0.19], [-0.12, 0.688, -0.19], 0.148, Gold)
  for (let i = 0; i < 5; i++) {
    const h = 0.812 + (i % 2) * 0.049,
      x = -0.202 + 0.021 * i
    const z = -0.181 + 0.047 * Math.sin(2.4 * i)
    quiver.beam([x + 0.081, 0.625, z], [x, h, z], 0.011, Oak)
    quiver.tri([x, h, z], [x + 0.026, h - 0.065, z], [x - 0.025, h - 0.018, z], Cream)
  }
  for (const tool of [axe, pick, hammer, sickle]) {
    tool.cylinder(0, -0.116, 0, 0.022, 0.021, 0.473, Wood, 6)
    tool.cylinder(0, -0.068, 0, 0.026, 0.026, 0.107, Dark, 7)
    tool.cylinder(0, 0.307, 0, 0.029, 0.03, 0.032, Gold, 6)
  }
  axe.box(0, 0.341, 0, 0.07, 0.057, 0.091, Metal)
  axe.beam([0, 0.319, 0.035], [0, 0.362, 0.158], 0.078, Metal, 0.068)
  axe.beam([0, 0.268, 0.136], [0, 0.416, 0.158], 0.046, steel, 0.037)
  pick.beam([0, 0.311, -0.209], [0, 0.355, -0.03], 0.035, steel)
  pick.box(0, 0.349, 0, 0.058, 0.078, 0.152, Metal)
  pick.beam([0, 0.355, 0.046], [0, 0.298, 0.243], 0.038, steel)
  hammer.box(0, 0.342, 0, 0.108, 0.107, 0.243, Metal)
  hammer.box(0, 0.342, 0.136, 0.096, 0.088, 0.054, steel)
  sickle.beam([0, 0.343, 0], [0, 0.444, 0.157], 0.04, steel)
  sickle.beam([0, 0.444, 0.157], [0, 0.417, 0.312], 0.033, steel)
  sickle.tri([0, 0.423, 0.291], [0, 0.414, 0.332], [0, 0.347, 0.389], steel)
  const hue = 0x9b5632
  pouch.box(0.137, 0.371, 0.073, 0.086, 0.093, 0.092, hue, Skin.Plain, 0.68)
  pouch.box(0.138, 0.399, 0.082, 0.092, 0.049, 0.097, tint(hue, 1.28))
  pouch.blob(0.141, 0.393, 0.132, 0.013, 0.012, 0.014, Gold)
  hood.cylinder(0, 0.628, 0, 0.184, 0.076, 0.124, 0x523c2a, 9)
  hood.blob(0, 0.759, -0.045, 0.159, 0.196, 0.146, 0x5d452f, 0.7, 0.038, Skin.Plain, true)
  hood.box(0, 0.627, 0.171, 0.039, 0.037, 0.021, Gold)
  return { quiver, axe, hammer, pick, sickle, hood, pouch }
}
export function boot() {
  const k = new Kit()
  k.cylinder(0, -0.14, 0, 0.051, 0.056, 0.158, Dark, 7)
  k.cylinder(0, -0.056, 0, 0.061, 0.061, 0.028, Oak, 7)
  k.blob(0, -0.148, 0.033, 0.071, 0.061, 0.122, 0x6c351d, 0.72, 0.01, Skin.Plain, true)
  k.box(0, -0.181, 0.041, 0.108, 0.025, 0.17, 0x34211b)
  return k
}
