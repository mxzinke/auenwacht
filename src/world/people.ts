import * as T from 'three'
import {
  type State,
  type Point,
  type Building,
  type Squad,
  between,
  clamp,
  length,
  along,
  dist,
  mix,
  built,
  radius,
} from '../state'
import { Kit } from './kit'
import { Land } from './land'
import { Dark, Metal, Wood, Gold, Oak, Straw, Stone, Ink, Cream, tint, banner } from './palette'
import { Skin } from './materials'
import { tau } from './random'
import { caravan } from './caravan'
import { cavalry, LANCE_GRIP } from './cavalry'
import { fieldkit, boot } from './equipment'
import { robes, tourneySword } from './fair'
import { smooth } from './random'
import type { Pilgrims, Wagon } from '../realm'

const leather = 0x5f3521,
  skin = 0xe6a16c,
  iron = 0xa7adb2,
  white = 0xe4ddbb
const coats = [0xa84c28, 0x437857, 0x367494, 0x99394a, 0x8e6931, 0x6c5a95]
const off = new T.Object3D(),
  base = new T.Object3D(),
  matrix = new T.Matrix4()

/** Articulated parts are re-used, one instanced draw per distinct part. */
class Part {
  mesh: T.InstancedMesh
  constructor(parent: T.Group, geometry: T.BufferGeometry, material: T.Material, capacity = 150) {
    this.mesh = new T.InstancedMesh(geometry, material, capacity)
    this.mesh.instanceMatrix.setUsage(T.DynamicDrawUsage)
    this.mesh.frustumCulled = false
    this.mesh.layers.set(1)
    this.mesh.receiveShadow = true
    this.mesh.castShadow = material instanceof T.MeshLambertMaterial
    parent.add(this.mesh)
  }
  emit(x = 0, y = 0, z = 0, rx = 0, ry = 0, rz = 0, s = 1, sy = s, sz = s) {
    if (this.mesh.count >= this.mesh.instanceMatrix.count) return
    off.position.set(x, y, z)
    off.rotation.set(rx, ry, rz)
    off.scale.set(s, sy, sz)
    off.updateMatrix()
    this.mesh.setMatrixAt(this.mesh.count++, matrix.multiplyMatrices(base.matrix, off.matrix))
  }
}

function frame(x: number, y: number, z: number, yaw: number, s = 1, tilt = 0) {
  base.position.set(x, y, z)
  base.rotation.set(tilt, yaw, 0, 'YXZ')
  base.scale.setScalar(s)
  base.updateMatrix()
}

function outfit(c: number, unit: boolean, robe = false, noble = false) {
  const b = new Kit()
  b.cylinder(0, 0.307, 0, robe ? 0.207 : 0.156, 0.112, 0.166, tint(c, 0.86), 8, Skin.Plain, 0.64)
  b.cylinder(0, 0.457, 0, 0.117, 0.161, 0.212, c, 8)
  b.cylinder(0, 0.423, 0, 0.145, 0.131, 0.054, leather, 8)
  b.box(0, 0.447, 0.142, 0.051, 0.056, 0.028, Gold)
  b.cylinder(0, 0.671, 0, 0.121, 0.067, 0.067, white, 8)
  b.blob(0, 0.791, 0.015, 0.135, 0.147, 0.122, skin, 0.72, 0.012, Skin.Plain, true)
  b.blob(0, 0.732, 0.073, 0.094, 0.066, 0.074, tint(skin, 0.93), 0.81, 0.024, Skin.Plain, true)
  for (const s of [-1, 1]) {
    b.blob(s * 0.051, 0.795, 0.132, 0.013, 0.017, 0.012, 0x453222)
    b.box(s * 0.052, 0.824, 0.127, 0.046, 0.012, 0.016, 0x643e29)
    b.blob(s * 0.121, 0.775, 0.015, 0.022, 0.034, 0.028, skin)
  }
  b.box(0, 0.731, 0.145, 0.041, 0.009, 0.011, 0x9a533a)
  b.blob(0, 0.768, 0.134, 0.037, 0.036, 0.027, skin)
  if (unit) {
    b.cylinder(0, 0.424, 0, 0.153, 0.151, 0.021, Gold, 11)
    b.quad(
      [-0.116, 0.289, -0.179],
      [0.124, 0.289, -0.179],
      [0.145, 0.651, -0.089],
      [-0.145, 0.651, -0.089],
      tint(c, 0.73),
      Skin.Fabric
    )
    b.cylinder(0, 0.817, 0, 0.153, 0.102, 0.116, iron, 9)
    b.cylinder(0, 0.931, 0, 0.106, 0.019, 0.053, iron, 9)
    b.cylinder(0, 0.818, 0, 0.177, 0.176, 0.027, Metal, 11)
    b.cylinder(0, 0.834, 0, 0.152, 0.151, 0.013, Gold, 11)
    for (const i of [-1, 1]) {
      b.box(i * 0.118, 0.762, 0.066, 0.044, 0.126, 0.068, Metal)
      b.blob(i * 0.139, 0.762, 0.072, 0.016, 0.018, 0.016, Gold)
    }
    b.box(0, 0.793, 0.147, 0.024, 0.094, 0.035, iron)
    b.box(0, 0.994, -0.044, 0.034, 0.069, 0.136, c)
    b.box(0, 0.57, 0.147, 0.071, 0.178, 0.012, Cream)
    b.box(0, 0.559, 0.15, 0.142, 0.044, 0.014, Gold)
    for (const i of [-1, 1]) b.blob(i * 0.146, 0.642, 0, 0.088, 0.082, 0.113, Metal)
  } else if (robe) {
    b.cylinder(0, 0.093, 0, 0.209, 0.154, 0.274, tint(c, 0.864), 10, Skin.Fabric, 0.74)
    b.cylinder(0, 0.108, 0, 0.213, 0.209, 0.022, Cream, 10)
    b.quad(
      [-0.143, 0.125, 0.146],
      [0.14, 0.125, 0.146],
      [0.105, 0.438, 0.137],
      [-0.105, 0.438, 0.137],
      white,
      Skin.Fabric
    )
    b.blob(0, 0.876, -0.019, 0.151, 0.104, 0.149, 0xffedde, 0.84, 0.022, Skin.Plain, true)
    b.blob(0, 0.741, -0.092, 0.13, 0.128, 0.096, 0xdfd7bd)
    b.box(0, 0.536, 0.139, 0.118, 0.181, 0.019, white)
  } else {
    b.blob(0, 0.827, -0.042, 0.149, 0.124, 0.119, Dark)
    b.blob(0, 0.698, 0.079, 0.097, 0.072, 0.063, Oak, 0.7, 0.012, Skin.Plain, true)
    if (noble) return b
    b.cylinder(0, 0.875, 0, 0.206, 0.169, 0.041, Straw, 10)
    b.cylinder(0, 0.904, 0, 0.126, 0.091, 0.077, 0xd19340, 11, Skin.Straw)
    b.cylinder(0, 0.91, 0, 0.131, 0.118, 0.023, tint(c, 0.81), 11)
  }
  return b
}
function wayfarer(i: number) {
  const wool = [0x815439, 0x446982, 0x6a764a][i]
  const k = outfit(wool, false, false, true)
  k.cylinder(0, 0.153, 0, 0.197, 0.153, 0.186, tint(wool, 0.78), 11, Skin.Fabric, 0.75)
  k.cylinder(0, 0.153, 0, 0.194, 0.194, 0.02, Oak, 11, Skin.Fabric, 0.78)
  k.cylinder(0, 0.548, 0, 0.234, 0.118, 0.145, tint(wool, 1.08), 12, Skin.Fabric, 0.741)
  k.cylinder(0, 0.879, 0, 0.213, 0.194, 0.018, leather, 12)
  k.cylinder(0, 0.89, 0, 0.14, 0.08, 0.113, wool, 10, Skin.Fabric)
  k.cylinder(0, 0.898, 0, 0.145, 0.131, 0.035, Oak, 11)
  k.blob(0.046, 0.939, 0.131, 0.028, 0.03, 0.013, Cream)
  k.beam([-0.127, 0.417, 0.108], [0.075, 0.677, 0.125], 0.039, Dark, 0.03, Skin.Fabric)
  k.box(-0.126, 0.39, 0.109, 0.137, 0.119, 0.06, leather, Skin.Fabric)
  k.box(-0.126, 0.391, 0.144, 0.023, 0.023, 0.015, Gold)
  k.box(0.093, 0.558, 0.168, 0.02, 0.093, 0.017, Cream)
  k.box(0.093, 0.57, 0.17, 0.061, 0.018, 0.017, Cream)
  k.blob(0, 0.548, -0.161, 0.161, 0.129, 0.117, 0xa27b48)
  k.beam([-0.14, 0.64, -0.18], [0.14, 0.64, -0.18], 0.101, Cream, 0.113, Skin.Fabric)
  return k
}
function staff() {
  const k = new Kit()
  k.cylinder(0, -0.485, 0, 0.017, 0.021, 1.142, Wood, 7, Skin.Wood)
  k.blob(0, 0.66, 0, 0.036, 0.038, 0.036, Oak)
  k.cylinder(0, 0.59, 0, 0.024, 0.021, 0.027, Gold, 7)
  k.cylinder(0, -0.49, 0, 0.02, 0.021, 0.074, Metal, 6)
  return k
}
function limb(leg: boolean, armoured = false) {
  const k = new Kit()
  if (leg) {
    k.cylinder(0, -0.217, 0, 0.049, 0.067, 0.219, 0x694831, 8)
    k.blob(0, -0.208, 0.009, 0.055, 0.048, 0.061, 0x533629)
  } else {
    k.box(0, -0.103, 0, 0.103, 0.188, 0.113, armoured ? Metal : 0xe9c392)
    k.box(0, -0.223, 0.022, 0.091, 0.131, 0.103, armoured ? 0x807d73 : skin)
    k.blob(0, -0.283, 0.055, 0.06, 0.065, 0.057, armoured ? leather : skin)
  }
  return k
}
function spear() {
  const k = new Kit()
  k.cylinder(0, -0.483, 0, 0.019, 0.017, 1.51, Wood, 5)
  k.cylinder(0, 1.02, 0, 0.056, 0.005, 0.241, iron, 5)
  k.box(0, 0.939, 0, 0.137, 0.074, 0.022, 0xb35e23)
  return k
}
function buckler(side: number) {
  const k = new Kit()
  const b = banner(side)
  k.box(0, 0, 0, 0.334, 0.382, 0.061, Gold)
  k.box(0, 0, 0.022, 0.297, 0.337, 0.061, b)
  k.tri([-0.166, -0.19, 0.01], [0, -0.34, 0.01], [0.166, -0.19, 0.01], Gold)
  k.tri([-0.144, -0.166, 0.021], [0, -0.301, 0.021], [0.144, -0.166, 0.021], b)
  k.box(0, 0, 0.063, 0.042, 0.343, 0.013, Cream)
  k.box(0, 0, 0.063, 0.31, 0.043, 0.013, Cream)
  k.blob(0, 0, 0.075, 0.061, 0.061, 0.035, Gold)
  return k
}
function bow() {
  const m = new Kit()
  m.beam([0, 0.469, 0], [0, 0.144, 0.139], 0.032, Oak)
  m.beam([0, 0.144, 0.139], [0, -0.144, 0.139], 0.032, Oak)
  m.beam([0, -0.144, 0.139], [0, -0.469, 0], 0.032, Oak)
  m.beam([0, -0.467, 0], [0, 0.467, 0], 0.009, Cream)
  return m
}
function mail() {
  const k = new Kit()
  k.cylinder(0, 0.464, 0, 0.124, 0.17, 0.185, 0x888a90, 8, Skin.Stone)
  k.cylinder(0, 0.345, 0, 0.162, 0.144, 0.092, 0x747579, 8, Skin.Stone)
  return k
}
function ram() {
  const m = new Kit()
  for (const s of [-1, 1]) {
    m.box(s * 0.408, 0.31, 0, 0.14, 0.12, 1.78, Wood)
    for (const v of [-1, 1]) {
      m.beam([s * 0.406, 0.236, v * 0.664], [s * 0.23, 1.151, v * 0.681], 0.099, Oak)
      m.blob(s * 0.483, 0.208, 0.594 * v, 0.088, 0.213, 0.213, Dark)
      m.beam([0, 0.723, v * 0.5], [s * 0.254, 1.073, v * 0.686], 0.039, Metal)
    }
    m.quad(
      [s * 0.768, 0.983, 0.964],
      [s * 0.768, 0.983, -0.949],
      [0, 1.435, -0.949],
      [0, 1.435, 0.964],
      Oak,
      Skin.Board
    )
  }
  m.box(0, 0.647, 0.157, 0.272, 0.261, 2.573, Wood, Skin.Wood)
  m.box(0, 0.647, 1.43, 0.321, 0.315, 0.38, Metal)
  return m
}
function cargo(kind: number) {
  const k = new Kit()
  if (kind === 0) {
    for (let i = 0; i < 3; i++) k.box(0, 0.574 + i * 0.084, -0.226, 0.645, 0.084, 0.093, i === 1 ? Oak : Wood)
  } else if (kind === 1 || kind === 5) {
    k.box(0, 0.493, -0.24, 0.39, 0.205, 0.28, Wood, Skin.Board)
    k.blob(0.037, 0.646, -0.24, 0.143, 0.111, 0.134, kind === 5 ? iron : Stone)
  } else if (kind === 2) {
    k.cylinder(0, 0.453, -0.201, 0.103, 0.193, 0.483, Straw, 7, Skin.Straw)
    k.box(0, 0.609, -0.231, 0.266, 0.052, 0.23, Wood)
  } else if (kind === 4) {
    k.box(0, 0.53, 0.285, 0.45, 0.16, 0.267, Oak, Skin.Board)
    for (const s of [-1, 1]) k.blob(0.104 * s, 0.649, 0.308, 0.112, 0.082, 0.09, Gold)
  } else {
    k.blob(0, 0.557, -0.186, 0.151, 0.22, 0.123, Cream)
    k.blob(0, 0.779, -0.187, 0.08, 0.063, 0.073, Cream)
  }
  return k
}
const freight: Partial<Record<Building['kind'], number>> = {
  woodcutter: 0,
  quarry: 1,
  farm: 2,
  mill: 3,
  bakery: 4,
  mine: 5,
}

function chicken() {
  const m = new Kit()
  m.blob(0, 0.183, 0, 0.11, 0.105, 0.15, 0xffe6c6)
  m.blob(0, 0.285, 0.101, 0.063, 0.071, 0.073, Cream)
  m.blob(0, 0.35, 0.095, 0.037, 0.038, 0.045, 0xbb3322)
  m.box(0, 0.288, 0.177, 0.047, 0.034, 0.055, Gold)
  for (const s of [-1, 1]) m.beam([s * 0.041, 0.12, 0], [s * 0.041, 0, 0.013], 0.016, Gold)
  m.tri([0, 0.184, -0.065], [0, 0.216, -0.209], [0, 0.347, -0.168], Wood)
  return m
}

type Mounted = Record<keyof ReturnType<typeof cavalry>, Part>
type Mount = Pick<Mounted, 'neck' | 'tail' | 'haunch' | 'horse' | 'leg'>
// Animate from distance travelled, never render-frame count. At a walk the
// four hooves touch down in succession. A trotting pair steps diagonally,
// with the rear outside hoof leading into the canter in a wedge.
function gait(h: Mount, t: number, phase: number, stride: number, gait: 'walk' | 'trot' | 'canter') {
  const fast = gait === 'canter'
  h.horse.emit()
  h.neck.emit(
    0,
    0.79,
    0.3,
    (fast ? 0.082 : 0.052) * Math.cos(phase * (fast ? 1 : 2)) * stride + 0.034 * Math.sin(t * 1.35),
    0.084 * Math.sin(t * 1.91)
  )
  h.tail.emit(
    0,
    0.86,
    -0.55,
    0.09 + 0.093 * Math.sin(phase) + (fast ? 0.24 : 0.04) * stride,
    0,
    0.19 * Math.cos(t * 2.7)
  )
  for (const i of [-1, 1])
    for (const end of [-1, 1]) {
      const shift = fast
        ? (i < 0 ? 1.95 : 0) + (end < 0 ? 1.95 : 0)
        : (i < 0 ? Math.PI : 0) + (end < 0 ? Math.PI * (gait === 'walk' ? 0.56 : 1) : 0)
      const cycle = phase + shift
      const bend = Math.max(0, Math.sin(cycle)) * (fast ? 0.937 : 0.73) * end * stride
      const theta = (fast ? 0.66 : 0.465) * Math.cos(cycle) * stride - 0.42 * bend
      const x = 0.153 * i,
        z = 0.341 * end
      h.haunch.emit(x, 0.62, z, theta)
      h.leg.emit(x, 0.62 - 0.301 * Math.cos(theta), z - 0.301 * Math.sin(theta), theta + bend)
    }
}

export class People {
  group = new T.Group()
  readonly colours = new T.Group()
  private parts: Part[] = []
  private bodies: Part[]
  private kit: Record<
    'leg' | 'boot' | 'arm' | 'soldier' | 'spear' | 'bow' | 'ram' | 'mail' | 'arrow' | 'chicken' | 'bird' | 'spark',
    Part
  >
  private guards: Part[]
  private obscured: T.InstancedMesh<T.BufferGeometry, T.MeshBasicMaterial>[]
  private wings: Part[]
  private shields: Part[]
  private loads: Part[]
  private shadow: Part
  private readonly shade: T.MeshBasicMaterial
  private readonly poses = new Map<number, { at: Point; yaw: number; walk: number; couch: number }>()
  private readonly mounts: Mounted[] = []
  private gear: Record<keyof ReturnType<typeof fieldkit>, Part>
  private readonly carriages = new Map<number, { at: Point; yaw: number; distance: number }>()
  private ceremony?: { pair: Part[]; knights: Part[]; sword: Part; rose: Part }
  private hitch?: Record<keyof ReturnType<typeof caravan>, Part>
  private pilgrims?: { folk: Part[]; staff: Part }
  private party?: { at: Point; yaw: number; id: number }
  private wander: { path: Point[]; distance: number; speed: number; offset: number }[] = []
  private lastPaths = ''

  constructor(
    private land: Land,
    mat: T.Material,
    plume: T.Texture,
    private envoyTicks: number
  ) {
    const make = (k: Kit, max?: number) => {
      const part = new Part(this.group, k.geometry(), mat, max)
      this.parts.push(part)
      return part
    }
    this.shade = new T.MeshBasicMaterial({
      map: plume,
      color: 0x171418,
      transparent: true,
      opacity: 0.47,
      depthWrite: false,
    })
    this.shadow = new Part(this.group, new T.PlaneGeometry(1, 1).rotateX(-Math.PI * 0.5), this.shade, 246)
    this.parts.push(this.shadow)
    this.gear = Object.fromEntries(
      Object.entries(fieldkit()).map(([k, part]) => [k, make(part, 250)])
    ) as typeof this.gear
    this.bodies = coats.map((c, i) => make(outfit(c, false, i % 2 === 1), 48))
    if (land.march) {
      const bride = outfit(0xf7ecc9, false, true),
        groom = outfit(0x154783, false, false, true),
        rose = new Kit()
      robes(bride, groom)
      rose.tri([-0.048, 0, 0.01], [0.057, -0.039, 0.02], [0, 0.076, 0], 0xf76f75)
      rose.tri([-0.012, 0.067, 0], [0.073, 0.022, 0.051], [0.038, 0.009, 0], 0xffcac1)
      this.ceremony = {
        pair: [make(bride, 1), make(groom, 1)],
        knights: [make(outfit(0x6a367e, true), 1), make(outfit(0xe58423, true), 1)],
        sword: make(tourneySword(), 2),
        rose: make(rose, 56),
      }
      this.pilgrims = { folk: [0, 1, 2].map(n => make(wayfarer(n), 1)), staff: make(staff(), 3) }
      this.hitch = Object.fromEntries(
        Object.entries(caravan()).map(([k, part]) => [k, make(part, 12)])
      ) as NonNullable<typeof this.hitch>
    }
    this.guards = [0, 1].map(s => make(outfit(banner(s), true), 42))
    // Share each company's poses with a flat heraldic silhouette. The
    // reversed depth test only colours soldiers *behind* the landscape.
    // Draw this before people so it never shows through another soldier.
    this.group.add(this.colours)
    const shape = new Kit()
    shape.cylinder(0, 0.35, 0, 0.196, 0.185, 0.326, Cream, 8)
    shape.blob(0, 0.82, 0, 0.168, 0.184, 0.16, Cream)
    for (const s of [-1, 1]) {
      shape.box(s * 0.085, 0.196, 0, 0.126, 0.343, 0.142, Cream)
      shape.box(s * 0.211, 0.536, 0, 0.087, 0.266, 0.114, Cream)
    }
    const form = shape.geometry()
    this.obscured = this.guards.map(({ mesh }, side) => {
      const ink = new T.MeshBasicMaterial({
        color: side ? 0xff7357 : 0x65ceff,
        transparent: true,
        opacity: 0.54,
        fog: false,
        depthWrite: false,
        depthFunc: T.GreaterDepth,
      })
      const mark = new T.InstancedMesh(form, ink, mesh.instanceMatrix.count)
      mark.instanceMatrix = mesh.instanceMatrix
      mark.frustumCulled = false
      mark.layers.set(2)
      this.colours.add(mark)
      return mark
    })
    this.shields = [0, 1].map(s => make(buckler(s), 42))
    this.loads = [0, 1, 2, 3, 4, 5].map(i => make(cargo(i), 75))
    const arrow = new Kit()
    arrow.box(0, 0, 0, 0.028, 0.028, 0.776, Dark)
    arrow.box(0, 0, -0.334, 0.071, 0.036, 0.107, Cream)
    const bird = new Kit()
    bird.blob(0, 0, 0, 0.051, 0.041, 0.143, 0x283044)
    bird.blob(0, 0.031, 0.123, 0.039, 0.037, 0.052, 0x343349)
    bird.tri([0, 0.021, 0.194], [0.019, 0.032, 0.144], [-0.019, 0.032, 0.144], Gold)
    this.wings = [-1, 1].map(s => {
      bird.tri([0, 0, -0.081], [s * 0.078, -0.007, -0.234], [s * 0.041, 0.007, -0.055], Ink)
      const wing = new Kit()
      wing.quad([0, 0, 0.067], [0.208 * s, 0.011, 0.078], [0.172 * s, -0.013, -0.059], [0, 0, -0.082], 0x384051)
      wing.tri([0.208 * s, 0.011, 0.078], [0.42 * s, 0.025, -0.103], [0.172 * s, -0.013, -0.059], 0x33394d)
      return make(wing, 5)
    })
    const spark = new Kit()
    spark.blob(0, 0, 0, 0.03, 0.063, 0.038, 0xffce61)
    this.kit = {
      leg: make(limb(true), 620),
      boot: make(boot(), 620),
      arm: make(limb(false), 458),
      soldier: make(limb(false, true), 134),
      spear: make(spear()),
      bow: make(bow()),
      ram: make(ram(), 20),
      mail: make(mail()),
      arrow: make(arrow),
      chicken: make(chicken(), 144),
      bird: make(bird, 22),
      spark: make(spark, 180),
    }
  }
  private draw(
    p: Point,
    yaw: number,
    t: number,
    pace: number,
    n: number,
    soldier?: Squad,
    load?: number,
    strike = 0,
    costume?: Part,
    size = 1,
    gesture = 0,
    tool?: 'axe' | 'pick' | 'hammer' | 'sickle' | 'staff'
  ) {
    const y = soldier?.entrance ? this.land.soldierY(soldier) : this.land.walk(...p),
      arm = soldier ? this.kit.soldier : this.kit.arm
    const scale = size * (soldier ? 1.088 : 0.926 + 0.038 * (n % 3))
    const phase = t * 9.85 + n * 2.7
    const stride = 0.578 * pace * Math.sin(phase)
    const swing = tool ? Math.max(0, Math.sin(t * 4.8 + n)) ** 0.45 : 0
    frame(p[0], y + 0.034, p[1], yaw)
    this.shadow.emit(0, 0, 0, 0, 0, 0, 0.773, 0.6, 0.596)
    frame(p[0], y - 0.021 * pace * Math.abs(Math.sin(phase)), p[1], yaw, scale)
    if (soldier?.kind === 'bow') this.gear.quiver.emit()
    if (!soldier && !costume) {
      this.gear.pouch.emit()
      if (this.land.season.value === 3) this.gear.hood.emit()
    }
    if (costume) costume.emit()
    else if (soldier) this.guards[soldier.side].emit()
    else this.bodies[n % this.bodies.length].emit()
    for (const side of [1, -1]) {
      const knee = 0.916 * pace * Math.max(0, -side * Math.cos(phase))
      const hip = side * stride - knee * 0.56
      this.kit.leg.emit(side * 0.069, 0.414, 0, hip)
      this.kit.boot.emit(side * 0.069, 0.414 - 0.212 * Math.cos(hip), -0.212 * Math.sin(hip), hip + knee)
      arm.emit(
        side * 0.166,
        0.631,
        0.012,
        tool === 'staff' && side === 1
          ? -0.896 + stride * 0.27
          : tool && side === 1
            ? -0.623 - swing * 1.36
            : gesture > 0
              ? -gesture
              : load === 4
                ? -1
                : side === 1 && soldier
                  ? -0.697 - strike * 0.91
                  : side === -1 && soldier
                    ? 0.12
                    : -side * stride * 0.74 - 0.092,
        0,
        gesture > 0 ? side * 0.385 : 0
      )
    }
    if (tool === 'staff') {
      const theta = 0.896 - stride * 0.27
      this.pilgrims!.staff.emit(
        0.166,
        0.631 - 0.275 * Math.cos(theta) + 0.041 * Math.sin(theta),
        0.012 + 0.275 * Math.sin(theta) + 0.042 * Math.cos(theta),
        -0.12 + 0.44 * stride
      )
    } else if (tool) {
      const theta = 0.623 + swing * 1.36
      this.gear[tool].emit(
        0.166,
        0.631 - 0.275 * Math.cos(theta) + 0.041 * Math.sin(theta),
        0.012 + 0.275 * Math.sin(theta) + 0.042 * Math.cos(theta),
        2.44 - theta
      )
    }
    if (load !== undefined) this.loads[load].emit()
    if (soldier) {
      if (soldier.shield) this.shields[soldier.side].emit(-0.216, 0.508, 0.147, 0, -0.28)
      if (soldier.mail) this.kit.mail.emit()
      if (soldier.kind === 'spear') this.kit.spear.emit(0.235, 0.531, 0.195, 0.184 + strike * 1.1)
      if (soldier.kind === 'bow') this.kit.bow.emit(0.163, 0.578, 0.194, -0.225 + strike * 0.326, 0.14)
    }
  }

  private walk(path: Point[], d: number, t: number, n: number, back: boolean, load?: number, scale = 1) {
    const p = along(path, d),
      q = along(path, clamp(d + (back ? -0.024 : 0.024)))
    const yaw = Math.atan2(q[0] - p[0], q[1] - p[1])
    const lane = n % 2 === 0 ? 0.266 : 0.141
    p[0] += Math.cos(yaw) * lane
    p[1] -= Math.sin(yaw) * lane
    this.draw(p, yaw, t, scale, n, undefined, load)
  }
  private rider(
    u: Squad,
    p: Point,
    yaw: number,
    t: number,
    offset: number,
    travel: number,
    stride: number,
    couch: number
  ) {
    // Horses have a substantial mesh. Only assemble the colours actually fielded.
    const h = (this.mounts[u.side] ??= Object.fromEntries(
      Object.entries(cavalry(u.side)).map(([key, k]) => {
        const part = new Part(
          this.group,
          k.geometry(),
          this.kit.spear.mesh.material as T.Material,
          key === 'leg' || key === 'haunch' ? 144 : 36
        )
        part.mesh.count = 0
        this.parts.push(part)
        return [key, part]
      })
    ) as Mounted)
    const fast = u.formation === 'wedge'
    const phase = travel * (fast ? 4.12 : 5.2) + offset
    const rise = (fast ? 0.029 * Math.sin(phase) : 0.018 * Math.cos(phase * 2)) * stride
    const f = Math.sin(yaw) * 0.48,
      b = Math.cos(yaw) * 0.48
    const rear = this.land.walk(p[0] - f, p[1] - b),
      nose = this.land.walk(p[0] + f, p[1] + b)
    const pitch = clamp(Math.atan2(rear - nose, 0.96), -0.405, 0.405)
    frame(p[0], (nose + rear) * 0.5 + 0.017 + rise, p[1], yaw, 1, pitch)
    this.shadow.emit(0, 0.025 - rise, 0, 0, 0, 0, 1.08, 1, 1.98)
    gait(h, t + offset, phase, stride, fast ? 'canter' : 'trot')
    const dy = stride * 0.015 * Math.sin(phase)
    h.rider.emit(0, dy)
    if (u.mail) h.mail.emit(0, dy)
    if (u.shield) h.shield.emit(0, dy)
    h.lance.emit(
      LANCE_GRIP[0],
      LANCE_GRIP[1] + dy,
      LANCE_GRIP[2],
      0.16 + couch * 1.37 + 0.034 * Math.cos(phase),
      0,
      couch * 0.12
    )
  }
  private company(u: Squad, t: number, dt: number) {
    const pose = this.poses.get(u.id) ?? { at: u.at, yaw: Math.atan2(...u.facing), walk: 0, couch: 0 }
    const yaw = Math.atan2(...u.facing)
    const d = dist(u.at, pose.at)
    const walking = u.path.length > 0 && (!u.cooldown || d > 0.06)
    const previous = pose.at
    pose.at = between(pose.at, u.at, u.entrance || d > 3 ? 1 : 1 - Math.exp(-dt * 13.4))
    pose.yaw += Math.atan2(Math.sin(yaw - pose.yaw), Math.cos(yaw - pose.yaw)) * (1 - Math.exp(-dt * 12.7))
    this.poses.set(u.id, pose)
    const strike = u.last > 0 ? Math.sin(clamp((t * 10 - u.last) / 6.7) * Math.PI) : 0
    const size = u.kind === 'ram' ? Math.ceil(u.hp / 50) : Math.ceil(u.hp / 40)
    const lift = u.kind === 'ram'
    const mounted = u.kind === 'rider'
    if (mounted) {
      pose.walk += dist(previous, pose.at)
      const thrust = u.last > 0 ? clamp(1 - (t * 10 - u.last - 2) / 6) : 0
      pose.couch += (Math.max(thrust, clamp((u.charge - 210) / 390)) - pose.couch) * (1 - Math.exp(-dt * 12.7))
    }
    if (lift) {
      frame(pose.at[0], this.land.walk(...pose.at), pose.at[1], pose.yaw)
      this.kit.ram.emit(0, 0, strike * 0.263)
      this.shadow.emit(0, 0.061, 0, 0, 0, 0, 1.67, 1, 2.314)
    }
    for (let i = 0; i < size; i++) {
      const s = i === 0 ? 0 : i === 1 ? -1 : 1
      const x =
        s *
        (mounted
          ? u.formation === 'shield'
            ? 0.738
            : 1.04
          : u.entrance
            ? 0.52
            : lift
              ? 0.847
              : u.formation === 'shield'
                ? 0.376
                : u.formation === 'wedge'
                  ? 0.463
                  : 0.591)
      const z = mounted
        ? s === 0
          ? 0
          : u.formation === 'wedge'
            ? -1.42
            : -0.13
        : u.entrance
          ? i === 0
            ? 0.285
            : -0.16
          : lift
            ? i === 0
              ? -1.27
              : 0.186
            : s === 0
              ? 0
              : u.formation === 'wedge'
                ? -0.747
                : -0.093
      const p: Point = [
        pose.at[0] + x * Math.cos(pose.yaw) + z * Math.sin(pose.yaw),
        pose.at[1] + z * Math.cos(pose.yaw) - x * Math.sin(pose.yaw),
      ]
      if (mounted) {
        this.rider(u, p, pose.yaw, t, i * 1.741 + u.id, pose.walk, walking ? 1 : 0, pose.couch)
        continue
      }
      this.draw(p, pose.yaw, t, walking ? 1 : 0.013, u.id * 3 + i, u, undefined, strike)
    }
  }
  private refreshPaths(state: State) {
    const key = state.towns
      .map(t => t.buildings.map(b => (b && built(b) ? b.path.slice(-2).join() : '')).join(';'))
      .join('|')
    if (key === this.lastPaths) return
    this.lastPaths = key
    this.wander = []
    for (const t of state.towns) {
      if (t.buildings.length < 3) continue
      const paths = t.buildings.flatMap(b =>
        b &&
        b.travel > 0 &&
        b.path.length > 1 &&
        built(b) &&
        (!this.land.march || (b.kind !== 'castle' && length(b.path) < 32))
          ? [b.path]
          : []
      )
      if (paths.length < (this.land.march ? 1 : 3)) continue
      for (let i = 0; i < Math.min(16, paths.length + 3); i++) {
        // Never join paths across different depots or through a castle.
        const route = paths[i % paths.length]
        const peers = paths.filter(p => p !== route && dist(p[0], route[0]) < 0.25)
        const path = peers.length ? [...route].reverse().concat(peers[(i + 2) % peers.length].slice(1)) : route
        if (length(path) < 0.6) continue
        this.wander.push({ path, distance: length(path), speed: 1.04 + (i % 4) * 0.164, offset: i * 0.31248 })
      }
    }
  }
  private celebrate(s: State, tick: number) {
    const c = this.ceremony,
      f = this.land.fair,
      feast = s.realm?.feast
    if (!c || !f || !feast || !this.land.march) return
    const t = tick * 0.1,
      r = f.size
    const at = (x: number, z: number): Point => [f.center[0] + x * r, f.center[1] + z * r]
    const age = clamp(1 - (feast.until - tick) / this.land.march.nobles.duration)
    const x0 = smooth(clamp(age / 0.16)),
      spin = smooth(clamp((age - 0.31) / 0.089))
    const turn = Math.max(0, age - 0.31) * tau * 4.45
    if (f.wedding) {
      // The procession, exchange of vows and the first dance run on
      // the same clock as the feast and resume correctly after loading.
      for (let j = 0; j < 2; j++) {
        const d = j * 2 - 1
        const x = d * (0.368 + 0.124 * spin) * Math.cos(turn)
        const z = 2.3 - 3.1 * x0 + spin * 1.59 - d * 0.481 * Math.sin(turn)
        const yaw = Math.PI + d * 1.571 * smooth(clamp((age - 0.11) * 12)) + turn
        const pace = age < 0.16 ? 0.683 : spin * 0.52
        this.draw(at(x, z), yaw, t, pace, j, undefined, undefined, 0, c.pair[j], r * 1.082, x0 * 0.91)
      }
      for (let j = 0; j < 34; j++) {
        const q = (t * 0.47 + j * 0.2758) % 1
        const x = Math.cos(5.43 * j) * 1.59 + Math.sin(7 * q + j) * 0.31,
          z = -0.34 + Math.sin(2.94 * j) * 1.48
        const a = at(x, z)
        frame(a[0], this.land.walk(...a) + r * (1 - q) * 2.22, a[1], t * 3 + j, r, 4 * q)
        c.rose.emit()
      }
    } else {
      // Practice blades alternate blows. No company receives damage.
      for (let j = 0; j < 2; j++) {
        const d = j * 2 - 1
        const lunge = Math.max(0, d * Math.sin(t * 3.1))
        const x = d * (0.769 - 0.281 * lunge),
          z = d * 0.47 * Math.sin(t * 1.32)
        const p = at(x, z)
        const yaw = Math.atan2(-x, -z)
        this.draw(p, yaw, t, 0.19, j, undefined, undefined, 0, c.knights[j], r * 1.16, 0.52 + 0.89 * lunge)
        c.sword.emit(0.241, 0.438 + 0.21 * lunge, 0.245, 0.35 + lunge * 1.43, 0, 0.096)
        this.shields[j].emit(-0.246, 0.531, 0.199, 0, -0.185)
      }
    }
    for (let i = 0; i < 10; i++) {
      const side = i % 2 === 0 ? -1 : 1,
        j = Math.floor(i * 0.5)
      const phase = t * 0.486 + (i * tau) / 10
      const dance = f.wedding ? spin : 0
      const x = mix(side * (f.wedding ? 1.374 : 2.016), Math.sin(phase) * 1.594, dance)
      const z = mix(-1.342 + j * 0.789, 0.685 + Math.cos(phase) * 1.59, dance)
      const yaw = mix(-side * 1.571, phase + Math.PI, dance)
      this.draw(
        at(x, z),
        yaw,
        t,
        0.162 + dance * 0.55,
        i,
        undefined,
        undefined,
        0,
        undefined,
        r,
        0.275 + Math.max(0, Math.sin(t * 3.06 + j * 0.52)) * 1.49
      )
    }
  }
  private walkToChurch(w: Pilgrims, t: number, subtick: number, dt: number) {
    if (!this.pilgrims) return
    const next = w.road[0],
      moving = !w.wait && !!next
    const target = moving ? between(w.at, next, clamp((0.102 * subtick) / Math.max(0.001, dist(w.at, next)))) : w.at
    const yaw = next ? Math.atan2(next[0] - w.at[0], next[1] - w.at[1]) : 0
    if (!this.party || this.party.id !== w.place || dist(this.party.at, target) > 3)
      this.party = { id: w.place, at: target, yaw }
    const q = this.party
    q.at = between(q.at, target, 1 - Math.exp(-dt * 12))
    q.yaw += Math.atan2(Math.sin(yaw - q.yaw), Math.cos(yaw - q.yaw)) * (1 - Math.exp(-dt * 8))
    const dx = Math.cos(q.yaw),
      dz = Math.sin(q.yaw)
    this.pilgrims.folk.forEach((coat, i) => {
      const x = [-0.178, 0.206, -0.152][i],
        z = -i * 0.637
      this.draw(
        [q.at[0] + x * dx + z * dz, q.at[1] - x * dz + z * dx],
        q.yaw,
        t,
        moving ? 0.81 : 0,
        26 + i,
        undefined,
        undefined,
        0,
        coat,
        1,
        0,
        'staff'
      )
    })
  }
  private haul(w: Wagon, t: number, subtick: number, dt: number) {
    const h = this.hitch
    if (!h || w.quest.task === 'watch') return
    const next = w.road[0],
      moving = !w.wait && !!next
    const target = moving ? between(w.at, next, clamp((0.115 * subtick) / Math.max(0.001, dist(w.at, next)))) : w.at
    const angle = next ? Math.atan2(next[0] - w.at[0], next[1] - w.at[1]) : 0
    const pose = this.carriages.get(w.quest.id) ?? { at: target, yaw: angle, distance: 0 }
    const at = between(pose.at, target, dist(pose.at, target) > 2 ? 1 : 1 - Math.exp(-dt * 12))
    pose.distance += dist(pose.at, at)
    if (moving)
      pose.yaw += Math.atan2(Math.sin(angle - pose.yaw), Math.cos(angle - pose.yaw)) * (1 - Math.exp(-dt * 6))
    pose.at = at
    this.carriages.set(w.quest.id, pose)
    // The shafts follow the slope between the axle and the horse. The
    // lower limbs bend on the return stroke of a four-beat walking gait.
    const { yaw, distance } = pose,
      sx = Math.sin(yaw),
      sz = Math.cos(yaw)
    const xy = (x: number, z: number): Point => [at[0] + x * sz + z * sx, at[1] + z * sz - x * sx]
    const p = xy(0, 1.58),
      y = this.land.walk(...at),
      front = this.land.walk(...p)
    const pitch = Math.atan2(y - front, 1.58)
    frame(at[0], y + 0.022, at[1], yaw, 1, pitch)
    this.shadow.emit(0, 0.026, 0, 0, 0, 0, 1.66, 1, 1.56)
    h.cart.emit()
    const cargo = w.quest.task === 'beams' ? h.logs : w.quest.task === 'stone' ? h.rocks : h.sacks
    cargo.emit()
    for (const i of [-1, 1]) h.rim.emit(0.482 * i, 0.325, 0, distance / 0.317)
    const stride = moving ? 1 : 0,
      phase = distance * 5.49,
      rise = 0.016 * Math.cos(phase * 2) * stride
    frame(p[0], front + 0.014 + rise, p[1], yaw, 1, pitch)
    this.shadow.emit(0, 0.027, 0, 0, 0, 0, 1.05, 1, 2.1)
    gait(h, t, phase, stride, 'walk')
    this.draw(xy(-0.643, 1.693), yaw, t, stride, 4)
  }
  update(state: State, tick: number, dt: number, eye: T.Vector3) {
    for (const part of this.parts) part.mesh.count = 0
    const t = tick * 0.1
    this.refreshPaths(state)
    if (state.realm?.feast) this.celebrate(state, tick)
    for (const id of this.carriages.keys())
      if (!state.realm?.wagons.some(w => w.quest.id === id)) this.carriages.delete(id)
    if (state.realm?.parish.people) this.walkToChurch(state.realm.parish.people, t, tick - state.tick, dt)
    else this.party = undefined
    for (const w of state.realm?.wagons ?? []) this.haul(w, t, tick - state.tick, dt)
    this.wander.forEach(({ path, distance, speed, offset }, i) => {
      const phase = ((t * speed) / distance + offset) % 2
      this.walk(path, phase < 1 ? phase : 2 - phase, t, i, phase > 1)
    })
    state.towns.forEach((town, side) => {
      town.buildings.forEach((b, i) => {
        if (!b || b.disruption || !b.travel || b.path.length < 2) return
        const n = i * 31 + side + 6
        const d = clamp(1 - (b.left + state.tick - tick) / b.duration)
        if (b.phase === 'delivering') this.walk(b.path, 1 - d, t, n, true, freight[b.kind])
        if (b.phase === 'returning')
          this.walk(b.path, d, t, n, false, b.kind === 'mill' ? 2 : b.kind === 'bakery' ? 3 : undefined)
        if (b.phase === 'arriving') this.walk(b.path, d, t, n, false, 0)
        if (b.phase === 'building') {
          const a = t * 0.95
          this.draw([b.at[0] + Math.cos(a) * 1.851, b.at[1] + Math.sin(a) * 1.84], -a, t, 1, n)
        }
        if (b.phase === 'working' && b.on && b.kind !== 'house') {
          const a = Math.sin(t * 0.81 + n),
            dx = 0.14 + a * 0.443 + side * Math.PI
          const r = radius(b.kind) * 0.798
          const job =
            b.kind === 'farm'
              ? 'sickle'
              : b.kind === 'woodcutter'
                ? 'axe'
                : b.kind === 'mine' || b.kind === 'quarry'
                  ? 'pick'
                  : b.kind === 'smithy'
                    ? 'hammer'
                    : undefined
          const bearing = (b.bearing ?? side * Math.PI) + dx - side * Math.PI
          this.draw(
            [b.at[0] + Math.sin(bearing) * r, b.at[1] + Math.cos(bearing) * r],
            bearing + Math.PI,
            t,
            0.37,
            n,
            undefined,
            undefined,
            0,
            undefined,
            1,
            0,
            job
          )
        }
        if (b.kind === 'farm' && built(b))
          for (let j = 0; j < 4; j++) {
            const a = t * 0.86 + j * 1.616
            const p: Point = [b.at[0] + Math.cos(a) * 1.857, b.at[1] - 1.71 + Math.sin(a) * 0.56]
            frame(p[0], this.land.y(...p), p[1], -a, 0.972, 0.27 * Math.sin(a * 6))
            this.kit.chicken.emit()
          }
      })
      if (town.envoy > 0) {
        const path: Point[] = [
          [-2, 1.8],
          [5.3, 1.95],
          [11, 2.5],
          [21, 2.5],
          [26.7, 3.05],
          [34, 3.2],
          [38.6, 10.4],
        ]
        for (let i = 0; i < 3; i++)
          this.walk(path, clamp(1 - town.envoy / this.envoyTicks - i * 0.023), t, 5 + i, false, i)
      }
    })
    for (const id of this.poses.keys()) if (!state.squads.some(q => q.id === id && q.hp)) this.poses.delete(id)
    for (const u of state.squads) if (u.hp > 0) this.company(u, t, dt)
    for (const s of state.strikes) {
      const f = clamp((tick - s.at) / 6)
      const d = dist(s.from, s.to),
        p = between(s.from, s.to, f)
      const yaw = Math.atan2(s.to[0] - s.from[0], s.to[1] - s.from[1])
      const archer = state.squads.find(u => u.entrance && u.side === s.side && dist(u.at, s.from) < 0.03)
      const y0 = archer
        ? this.land.soldierY(archer) + 0.71
        : this.land.walk(...s.from) +
          (state.towns[s.side].buildings.some(b => b && dist(b.at, s.from) < 0.02) ? 3.9 : 0.72)
      const y1 = this.land.walk(...s.to) + 0.54
      const arc = Math.min(d * 0.34, 2.29)
      if (s.ranged && f < 1) {
        frame(p[0], mix(y0, y1, f) + 4 * f * (1 - f) * arc, p[1], yaw)
        this.kit.arrow.emit(0, 0, 0, -Math.atan2(y1 - y0 + 4 * arc * (1 - 2 * f), d))
      }
      const age = tick - s.at - (s.ranged ? 6 : 1)
      if (age >= 0 && age < 4)
        for (let j = 0; j < 5; j++) {
          frame(s.to[0], y1, s.to[1], (j * tau) / 5)
          this.kit.spark.emit(0, 0.189 * Math.sin(age * 0.72), age * 0.084, 0.45)
        }
    }
    for (let i = 0; i < 5; i++) {
      const t0 = t * 0.168 + i * 0.077
      const x = -3 + Math.sin(t0) * 12 + i * 0.84,
        y = 10 + Math.sin(i + t0),
        z = -10 + Math.cos(t0) * 8 - i * 0.81
      const fade = clamp((Math.hypot(eye.x - x, eye.y - y, eye.z - z) - 6) / 6)
      if (fade <= 0.01) continue
      const flap = Math.sin(t * 10.4 + i) * 0.762
      frame(x, y, z, Math.atan2(12 * Math.cos(t0), -8 * Math.sin(t0)), 0.87 * fade)
      this.kit.bird.emit(0, 0, 0, 0, 0, 0.147)
      this.wings[0].emit(0, 0, 0, 0, 0, 0.147 - flap)
      this.wings[1].emit(0, 0, 0, 0, 0, 0.147 + flap)
    }
    for (const b of this.parts) {
      b.mesh.visible = b.mesh.count > 0
      if (!b.mesh.visible) continue
      const a = b.mesh.instanceMatrix
      a.clearUpdateRanges()
      a.addUpdateRange(0, b.mesh.count * 16)
      a.needsUpdate = true
    }
    this.obscured.forEach((mark, i) => {
      mark.count = this.guards[i].mesh.count
      mark.visible = mark.count > 0
    })
  }
  dispose() {
    this.shade.dispose()
    for (const mark of this.obscured) mark.material.dispose()
  }
}
