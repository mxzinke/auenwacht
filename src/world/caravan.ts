// A two-wheeled cart, a draught horse and their tack. All parts face +Z.
// Limb angles and the wheel revolution are driven by ground distance.
import { Kit } from './kit'
import { wheel } from './details'
import { banner, Cream, Dark, Gold, Ink, Oak, Wood, Stone } from './palette'
import { Skin } from './materials'
export function caravan() {
  const cart = new Kit(),
    rim = new Kit(),
    horse = new Kit(),
    neck = new Kit(),
    haunch = new Kit(),
    leg = new Kit(),
    tail = new Kit()
  const coat = 0x9d542d,
    belly = 0xc47a41,
    leather = 0x452619
  const sacks = new Kit(),
    logs = new Kit(),
    rocks = new Kit()
  cart.box(0, 0.348, 0, 0.81, 0.11, 1.08, Wood, Skin.Board)
  for (const i of [-1, 1]) {
    cart.box(i * 0.39, 0.53, 0, 0.055, 0.34, 1.08, Oak, Skin.Board)
    cart.box(0, 0.54, i * 0.52, 0.81, 0.34, 0.06, Wood, Skin.Wood)
    cart.box(i * 0.388, 0.722, 0, 0.07, 0.07, 1.17, leather)
    cart.box(i * 0.319, 0.427, 1.13, 0.052, 0.054, 1.72, Oak)
    for (const j of [-1, 1]) {
      cart.box(i * 0.402, 0.546, j * 0.499, 0.063, 0.389, 0.072, Dark)
      sacks.blob(i * 0.195, 0.76, j * 0.25, 0.218, 0.24, 0.317, Cream, 0.63, 0.03)
      sacks.blob(i * 0.182, 0.984, j * 0.252, 0.071, 0.071, 0.086, 0xd1a66e)
      rocks.box(i * 0.177, 0.793, j * 0.236, 0.345, 0.216, 0.45, Stone, Skin.Stone, 0.74)
      cart.blob(i * 0.435, 0.63, j * 0.52, 0.032, 0.033, 0.032, Gold)
    }
  }
  for (const [x, y] of [
    [-0.216, 0.802],
    [0, 0.802],
    [0.216, 0.802],
    [-0.108, 0.99],
    [0.108, 0.99],
  ]) {
    logs.beam([x, y, -0.929], [x, y, 0.688], 0.195, Oak, 0.195, Skin.Board)
    logs.box(x, y, -0.939, 0.168, 0.168, 0.017, 0xdead6d)
  }
  for (const i of [-1, 1]) logs.box(0, 0.935, i * 0.4, 0.672, 0.328, 0.04, leather)
  cart.box(0, 0.325, 0, 1.13, 0.067, 0.088, Ink)
  cart.cylinder(0.37, 0.658, -0.475, 0.018, 0.019, 0.78, Oak, 6)
  cart.tri([0.37, 1.44, -0.477], [0.37, 1.246, -0.475], [0.33, 1.326, -0.824], banner(0))
  cart.tri([0.37, 1.427, -0.49], [0.37, 1.386, -0.49], [0.33, 1.326, -0.824], Gold)
  rim.at(0, 0, 0, Math.PI / 2, () => wheel(rim, 0, 0, 0, 0.317))
  horse.blob(0, 0.716, 0, 0.271, 0.313, 0.622, coat, 0.67, 0.026)
  horse.blob(0, 0.718, -0.375, 0.268, 0.303, 0.263, coat, 0.69, 0.018)
  horse.blob(0, 0.713, 0.318, 0.24, 0.289, 0.277, coat, 0.69, 0.023)
  horse.blob(0, 0.91, -0.037, 0.23, 0.115, 0.293, leather)
  horse.box(0, 0.733, -0.014, 0.562, 0.131, 0.17, leather)
  horse.box(0, 0.854, -0.001, 0.48, 0.04, 0.22, banner(0))
  for (const i of [-1, 1]) {
    horse.beam([0.257 * i, 0.765, 0.27], [0.26 * i, 0.56, 0.11], 0.06, leather)
    horse.beam([0.26 * i, 0.56, 0.11], [0.31 * i, 0.424, 0.15], 0.046, leather)
    horse.beam([0.22 * i, 0.951, 0.22], [0.268 * i, 0.76, 0.272], 0.083, leather)
    horse.blob(0.27 * i, 0.75, 0.274, 0.035, 0.043, 0.039, Gold)
  }
  // Neck pivots about the shoulder and leads into forehead and muzzle.
  neck.beam([0, 0, 0], [0, 0.37, 0.242], 0.237, coat, 0.22)
  neck.blob(0, 0.187, 0.119, 0.172, 0.252, 0.161, coat, 0.72, 0.01)
  neck.beam([0, 0.086, -0.142], [0, 0.436, 0.116], 0.108, Ink)
  neck.blob(0, 0.41, 0.243, 0.15, 0.197, 0.157, coat, 0.8, 0.026)
  neck.beam([0, 0.43, 0.257], [0, 0.207, 0.502], 0.174, belly, 0.146)
  neck.blob(0, 0.203, 0.501, 0.113, 0.09, 0.093, leather)
  neck.beam([0, 0.549, 0.353], [0, 0.293, 0.51], 0.037, Cream, 0.059)
  neck.beam([-0.113, 0.239, 0.497], [0.113, 0.239, 0.497], 0.04, leather)
  for (const i of [-1, 1]) {
    neck.tri([0.062 * i, 0.55, 0.215], [0.112 * i, 0.554, 0.302], [0.123 * i, 0.705, 0.22], coat)
    neck.blob(0.128 * i, 0.452, 0.341, 0.029, 0.026, 0.027, Ink)
    neck.blob(0.132 * i, 0.452, 0.352, 0.012, 0.013, 0.012, Cream)
    neck.beam([0.13 * i, 0.421, 0.247], [0.103 * i, 0.213, 0.465], 0.023, leather)
    neck.beam([0.103 * i, 0.213, 0.465], [0.23 * i, 0.058, -0.024], 0.016, Dark)
  }
  haunch.blob(0, -0.074, 0, 0.102, 0.164, 0.112, coat, 0.76, 0.012)
  haunch.beam([0, -0.031, 0], [0, -0.301, 0], 0.118, coat, 0.124)
  haunch.blob(0, -0.301, 0, 0.073, 0.085, 0.081, leather)
  leg.beam([0, 0, 0], [0, -0.266, 0.009], 0.066, leather, 0.073)
  leg.beam([0, -0.183, 0], [0, -0.27, 0.024], 0.074, 0xf5dfb7)
  leg.box(0, -0.283, 0.034, 0.101, 0.082, 0.141, Ink)
  tail.beam([0, 0, 0], [0, -0.35, -0.118], 0.103, Ink, 0.092)
  tail.beam([0, -0.3, -0.094], [0, -0.627, -0.076], 0.076, leather)
  return { cart, rim, horse, neck, haunch, leg, tail, sacks, logs, rocks, canopy: livery() }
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
