import { Kit } from './kit'
import { Cream, Gold, Dark, Oak, Metal, Wood } from './palette'
import { Skin } from './materials'

export const rodLength = 1.62
export function fieldkit() {
  const quiver = new Kit(),
    axe = new Kit(),
    hammer = new Kit(),
    pick = new Kit(),
    sickle = new Kit(),
    hood = new Kit(),
    rod = new Kit(),
    line = new Kit()
  const steel = 0xceced2,
    hide = 0x6a3320
  // The leather lip turns in towards a recessed, dark mouth.
  quiver.tube([0.038, 0.337, -0.145], [-0.093, 0.666, -0.145], 0.04, 0.054, hide, Skin.Plain, 7, false)
  quiver.tube([-0.088, 0.654, -0.145], [-0.094, 0.669, -0.145], 0.056, 0.057, Oak, Skin.Plain, 7, false)
  quiver.tube([-0.094, 0.669, -0.145], [-0.091, 0.661, -0.145], 0.057, 0.046, 0x321f18, Skin.Plain, 7, false)
  quiver.tube([-0.091, 0.661, -0.145], [-0.064, 0.593, -0.145], 0.046, 0, 0x100b08, Skin.Plain, 7, false)
  for (let i = 0; i < 4; i++) {
    const h = 0.794 + (i % 2) * 0.042,
      x = -0.18 + 0.019 * i
    const z = -0.145 + 0.024 * Math.sin(2.4 * i)
    quiver.tube([x + 0.074, 0.617, z], [x, h, z], 0.0036, 0.0032, Oak, Skin.Plain, 3, false)
    quiver.tri([x, h, z], [x + 0.02, h - 0.048, z], [x - 0.011, h - 0.014, z], Cream)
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
  hood.cylinder(0, 0.689, 0, 0.174, 0.071, 0.074, 0x58402f, 12, Skin.Fabric)
  hood.blob(0, 0.725, -0.066, 0.133, 0.079, 0.09, 0x634731, 0.74, 0.042, Skin.Plain, true)
  hood.blob(0, 0.72, 0.126, 0.016, 0.018, 0.012, Gold)
  // A hazel rod with whipped joints. The line is a separate part, so it
  // hangs plumb from the tip however the angler lifts his arm.
  rod.tube([0, -0.2, 0], [0, 0.52, 0], 0.017, 0.013, Oak, Skin.Wood, 6)
  rod.tube([0, 0.52, 0], [0, rodLength, 0], 0.012, 0.004, Wood, Skin.Wood, 5)
  for (const y of [0.03, 0.51, 1]) rod.cylinder(0, y, 0, 0.018 - y * 0.006, 0.018 - y * 0.006, 0.03, Cream, 6)
  line.tube([0, 0, 0], [0, -1, 0], 0.0035, 0.0035, Cream, Skin.Plain, 3, false)
  return { quiver, axe, hammer, pick, sickle, hood, rod, line }
}
