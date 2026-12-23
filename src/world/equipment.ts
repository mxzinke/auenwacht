import { Kit } from './kit'
import { Cream, Oak, Metal, Wood } from './palette'
import { Skin } from './materials'

export const rodLength = 1.62
export function fieldkit() {
  const quiver = new Kit(),
    axe = new Kit(),
    hammer = new Kit(),
    pick = new Kit(),
    sickle = new Kit(),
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
  // One unit is about 1.85 m. Felling axe and pick are swung with a long
  // helve, the forge hammer and the sickle with one hand.
  for (const tool of [axe, pick]) {
    tool.cylinder(0, -0.1, 0, 0.0125, 0.0115, 0.45, Wood, 6)
    tool.cylinder(0, -0.1, 0, 0.0155, 0.0135, 0.03, Wood, 6)
  }
  axe.box(0, 0.33, -0.004, 0.026, 0.044, 0.05, Metal)
  axe.box(0, 0.33, 0.042, 0.017, 0.052, 0.05, Metal)
  axe.box(0, 0.327, 0.077, 0.01, 0.08, 0.028, Metal)
  axe.box(0, 0.326, 0.096, 0.005, 0.096, 0.013, steel)
  pick.box(0, 0.335, 0, 0.03, 0.034, 0.05, Metal)
  pick.beam([0, 0.335, 0.015], [0, 0.326, 0.095], 0.023, Metal, 0.023, Skin.Plain)
  pick.beam([0, 0.327, 0.085], [0, 0.302, 0.16], 0.014, steel, 0.014, Skin.Plain)
  pick.beam([0, 0.335, -0.015], [0, 0.327, -0.09], 0.023, Metal, 0.023, Skin.Plain)
  pick.beam([0, 0.328, -0.08], [0, 0.306, -0.145], 0.016, steel, 0.026, Skin.Plain)
  hammer.cylinder(0, -0.06, 0, 0.0125, 0.011, 0.265, Wood, 6)
  hammer.box(0, 0.185, -0.004, 0.036, 0.04, 0.09, Metal)
  hammer.box(0, 0.185, 0.05, 0.042, 0.045, 0.022, steel)
  sickle.cylinder(0, -0.045, 0, 0.0135, 0.012, 0.1, Wood, 6)
  sickle.beam([0, 0.05, 0], [0, 0.13, 0.03], 0.012, Metal, 0.012, Skin.Plain)
  sickle.beam([0, 0.125, 0.026], [0, 0.185, 0.085], 0.007, steel, 0.022, Skin.Plain)
  sickle.beam([0, 0.182, 0.08], [0, 0.183, 0.15], 0.006, steel, 0.018, Skin.Plain)
  sickle.beam([0, 0.184, 0.146], [0, 0.15, 0.195], 0.005, steel, 0.012, Skin.Plain)
  // A hazel rod with whipped joints. The line is a separate part, so it
  // hangs plumb from the tip however the angler lifts his arm.
  rod.tube([0, -0.2, 0], [0, 0.52, 0], 0.017, 0.013, Oak, Skin.Wood, 6)
  rod.tube([0, 0.52, 0], [0, rodLength, 0], 0.012, 0.004, Wood, Skin.Wood, 5)
  for (const y of [0.03, 0.51, 1]) rod.cylinder(0, y, 0, 0.018 - y * 0.006, 0.018 - y * 0.006, 0.03, Cream, 6)
  line.tube([0, 0, 0], [0, -1, 0], 0.0035, 0.0035, Cream, Skin.Plain, 3, false)
  return { quiver, axe, hammer, pick, sickle, rod, line }
}
