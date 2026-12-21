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

function outfit(c: number, unit: boolean, robe = false) {
  const b = new Kit()
  b.cylinder(0, 0.307, 0, robe ? 0.207 : 0.156, 0.112, 0.166, tint(c, 0.86), 8, Skin.Plain, 0.64)
  b.cylinder(0, 0.457, 0, 0.117, 0.161, 0.212, c, 8)
  b.cylinder(0, 0.423, 0, 0.145, 0.131, 0.054, leather, 8)
  b.box(0, 0.447, 0.142, 0.051, 0.056, 0.028, Gold)
  b.cylinder(0, 0.671, 0, 0.121, 0.067, 0.067, white, 8)
  b.blob(0, 0.791, 0.015, 0.135, 0.147, 0.122, skin, 0.72)
  b.blob(0, 0.768, 0.134, 0.037, 0.036, 0.027, skin)
  if (unit) {
    b.cylinder(0, 0.817, 0, 0.153, 0.102, 0.116, iron, 9)
    b.cylinder(0, 0.931, 0, 0.106, 0.019, 0.053, iron, 9)
    b.cylinder(0, 0.808, 0, 0.177, 0.176, 0.041, Metal, 10)
    b.box(0, 0.793, 0.147, 0.024, 0.094, 0.035, iron)
    b.box(0, 0.994, -0.044, 0.034, 0.069, 0.136, c)
    b.box(0, 0.57, 0.147, 0.071, 0.178, 0.012, Cream)
    b.box(0, 0.559, 0.15, 0.142, 0.044, 0.014, Gold)
    for (const i of [-1, 1]) b.blob(i * 0.146, 0.642, 0, 0.088, 0.082, 0.113, Metal)
  } else if (robe) {
    b.blob(0, 0.856, -0.006, 0.151, 0.113, 0.148, 0xffedde)
    b.blob(0, 0.741, -0.092, 0.13, 0.128, 0.096, 0xdfd7bd)
    b.box(0, 0.536, 0.139, 0.118, 0.181, 0.019, white)
  } else {
    b.blob(0, 0.827, -0.042, 0.149, 0.124, 0.119, Dark)
    b.blob(0, 0.731, 0.088, 0.115, 0.092, 0.057, Oak)
    b.cylinder(0, 0.875, 0, 0.206, 0.169, 0.041, Straw, 10)
    b.cylinder(0, 0.904, 0, 0.126, 0.091, 0.077, 0xd19340, 9)
  }
  return b
}
function limb(leg: boolean, armoured = false) {
  const k = new Kit()
  if (leg) {
    k.box(0, -0.116, 0, 0.089, 0.224, 0.103, 0x594431)
    k.box(0, -0.284, 0, 0.096, 0.164, 0.119, Dark)
    k.box(0, -0.364, 0.043, 0.115, 0.092, 0.196, leather)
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

export class People {
  group = new T.Group()
  readonly colours = new T.Group()
  private parts: Part[] = []
  private bodies: Part[]
  private kit: Record<
    'leg' | 'arm' | 'soldier' | 'spear' | 'bow' | 'ram' | 'mail' | 'arrow' | 'chicken' | 'bird' | 'spark',
    Part
  >
  private guards: Part[]
  private obscured: T.InstancedMesh<T.BufferGeometry, T.MeshBasicMaterial>[]
  private wings: Part[]
  private shields: Part[]
  private loads: Part[]
  private shadow: Part
  private readonly shade: T.MeshBasicMaterial
  private readonly poses = new Map<number, { at: Point; yaw: number }>()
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
      opacity: 0.83,
      depthWrite: false,
    })
    this.shadow = new Part(this.group, new T.PlaneGeometry(1, 1).rotateX(-Math.PI * 0.5), this.shade, 246)
    this.parts.push(this.shadow)
    this.bodies = coats.map((c, i) => make(outfit(c, false, i % 2 === 1), 48))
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
      leg: make(limb(true), 420),
      arm: make(limb(false), 244),
      soldier: make(limb(false, true), 134),
      spear: make(spear()),
      bow: make(bow()),
      ram: make(ram(), 20),
      mail: make(mail()),
      arrow: make(arrow),
      chicken: make(chicken(), 12),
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
    strike = 0
  ) {
    const y = soldier?.entrance ? this.land.soldierY(soldier) : this.land.walk(...p),
      arm = soldier ? this.kit.soldier : this.kit.arm
    const scale = soldier ? 1.088 : 0.926 + 0.038 * (n % 3)
    const phase = t * 9.85 + n * 2.7
    const stride = 0.675 * pace * Math.sin(phase)
    frame(p[0], y + 0.034, p[1], yaw)
    this.shadow.emit(0, 0, 0, 0, 0, 0, 0.773, 0.6, 0.596)
    frame(p[0], y + 0.052 * pace * Math.abs(Math.sin(phase)), p[1], yaw, scale)
    if (soldier) this.guards[soldier.side].emit()
    else this.bodies[n % this.bodies.length].emit()
    for (const side of [1, -1]) {
      this.kit.leg.emit(side * 0.069, 0.423, 0, side * stride)
      arm.emit(
        side * 0.166,
        0.631,
        0.012,
        load === 4
          ? -1
          : side === 1 && soldier
            ? -0.697 - strike * 0.91
            : side === -1 && soldier
              ? 0.12
              : -side * stride * 0.74 - 0.092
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
  private company(u: Squad, t: number, dt: number) {
    const pose = this.poses.get(u.id) ?? { at: u.at, yaw: Math.atan2(...u.facing) }
    const yaw = Math.atan2(...u.facing)
    const d = dist(u.at, pose.at)
    const walking = u.path.length > 0 && (!u.cooldown || d > 0.06)
    pose.at = between(pose.at, u.at, u.entrance || d > 3 ? 1 : 1 - Math.exp(-dt * 13.4))
    pose.yaw += Math.atan2(Math.sin(yaw - pose.yaw), Math.cos(yaw - pose.yaw)) * (1 - Math.exp(-dt * 12.7))
    this.poses.set(u.id, pose)
    const strike = u.last > 0 ? Math.sin(clamp((t * 10 - u.last) / 6.7) * Math.PI) : 0
    const size = u.kind === 'ram' ? Math.ceil(u.hp / 50) : Math.ceil(u.hp / 40)
    const lift = u.kind === 'ram'
    if (lift) {
      frame(pose.at[0], this.land.walk(...pose.at), pose.at[1], pose.yaw)
      this.kit.ram.emit(0, 0, strike * 0.263)
      this.shadow.emit(0, 0.061, 0, 0, 0, 0, 1.67, 1, 2.314)
    }
    for (let i = 0; i < size; i++) {
      const s = i === 0 ? 0 : i === 1 ? -1 : 1
      const x =
        s *
        (u.entrance
          ? 0.52
          : lift
            ? 0.847
            : u.formation === 'shield'
              ? 0.376
              : u.formation === 'wedge'
                ? 0.463
                : 0.591)
      const z = u.entrance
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
      const paths = t.buildings.flatMap(b => (b && b.travel > 0 && b.path.length > 1 && built(b) ? [b.path] : []))
      if (paths.length < 3) continue
      for (let i = 0; i < Math.min(16, paths.length + 3); i++) {
        const path = [...paths[i % paths.length]].reverse().concat(paths[(i + 3) % paths.length].slice(1))
        this.wander.push({ path, distance: length(path), speed: 1.04 + (i % 4) * 0.164, offset: i * 0.31248 })
      }
    }
  }
  update(state: State, tick: number, dt: number, eye: T.Vector3) {
    for (const part of this.parts) part.mesh.count = 0
    const t = tick * 0.1
    this.refreshPaths(state)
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
          this.draw([b.at[0] + Math.sin(dx) * r, b.at[1] + Math.cos(dx) * r], dx + Math.PI, t, 0.37, n)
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
      b.mesh.instanceMatrix.needsUpdate = true
      b.mesh.visible = b.mesh.count > 0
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
