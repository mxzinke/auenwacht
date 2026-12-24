import * as T from 'three'
import type { Attire } from './humanAttire'

/** The pose of one person as the old figure code describes it: a frame on
 * the ground, the drop and lean of the body, the head, two feet and two
 * hands. Coordinates are those of the figure before scaling, +z ahead. */
export class Stance {
  kind = 0
  look = 0
  /** roster key of the person, 0 for the unnamed */
  key = 0
  attire?: Attire
  x = 0
  y = 0
  z = 0
  yaw = 0
  scale = 1
  fall = 0
  hop = 0
  drop = 0
  lean = 0
  sway = 0
  breathing = 0
  walking = 0
  nod = 0
  turn = 0
  tip = 0
  /** In a fight: the hips and the shoulders turned against the frame, and
   * the body bent sideways. */
  hips = 0
  twist = 0
  bank = 0
  /** Falling over sideways, as `fall` does backwards. */
  roll = 0
  /** How much blood the clothes have taken, 0 to 1. */
  blood = 0
  /** Parts cut off, by CUT bits: gone from the skeleton, a stump left. */
  cut = 0
  seated = false
  /** in the saddle: the height of the pelvis; feet and hands are then given
   * in the figure's own frame, not the old figure's */
  mount = 0
  gripping = false
  distance = 0
  readonly feet = [new Float32Array(5), new Float32Array(5)]
  readonly hands = [new Float32Array(3), new Float32Array(3)]
  readonly held = [false, false]
  reset() {
    this.attire = undefined
    this.key = 0
    this.seated = this.gripping = false
    this.mount = 0
    this.held[0] = this.held[1] = false
    this.fall = this.hop = this.drop = this.lean = this.sway = this.nod = this.turn = this.tip = 0
    this.hips = this.twist = this.bank = this.roll = this.blood = this.cut = 0
  }
  foot(d: number, x: number, y: number, z: number, pitch: number, lift: number) {
    const f = this.feet[d > 0 ? 0 : 1]
    f[0] = x
    f[1] = y
    f[2] = z
    f[3] = pitch
    f[4] = lift
  }
  hand(d: number, x: number, y: number, z: number) {
    const h = this.hands[d > 0 ? 0 : 1]
    h[0] = x
    h[1] = y
    h[2] = z
  }
}

/** What a blow can take off: the weapon hand or forearm, the other hand or
 * forearm, the head. The bones from there on shrink to the joint. */
export const CUT = { hand: 1, arm: 2, offHand: 4, offArm: 8, head: 16 }
export const CUT_ROOTS: [string, number][] = [
  ['hand_l', CUT.hand],
  ['forearm_l', CUT.arm],
  ['hand_r', CUT.offHand],
  ['forearm_r', CUT.offArm],
  ['head', CUT.head],
]

export interface Bone {
  name: string
  parent: string | null
  head: [number, number, number]
}

/** A seated person's hip joint above the ground: on a common bench (0.25)
 * with the thigh under it. Men and women alike, whatever their legs. */
export const SEATED_HIP = 0.3

const OLD_WAIST = 0.458,
  OLD_FOOT = 0.047,
  // where the old figures let their hands hang
  OLD_REST = [0.173, 0.388, 0.041]

/** Ways to stand about: arms hanging, a hand at the belt, the thumbs hooked
 * into the belt, one thumb in the belt. Targets in the old frame, per side
 * (NaN: that hand hangs), with the pole the elbow points to and how far the
 * fingers close. */
const IDLE: { hand: [number, number, number][]; pole: [number, number, number]; curl: number }[] = [
  { hand: [], pole: [0.2, 0, -1], curl: 0.55 },
  {
    hand: [
      [0.098, 0.505, 0.022],
      [NaN, 0, 0],
    ],
    pole: [1, 0, -0.35],
    curl: 1.15,
  },
  {
    hand: [
      [0.068, 0.522, 0.066],
      [0.072, 0.518, 0.062],
    ],
    pole: [1, -0.1, -0.5],
    curl: 0.45,
  },
  {
    hand: [
      [0.07, 0.52, 0.064],
      [NaN, 0, 0],
    ],
    pole: [1, -0.1, -0.5],
    curl: 0.45,
  },
]
// hanging three times in eight, then a hand or the thumbs at the belt
const IDLE_MEN = [0, 0, 0, 1, 1, 2, 3, 3],
  IDLE_WOMEN = [0, 0, 0, 0, 1, 1, 3, 2]

const pole = new T.Vector3(),
  v1 = new T.Vector3(),
  v2 = new T.Vector3(),
  v3 = new T.Vector3(),
  v4 = new T.Vector3(),
  v5 = new T.Vector3(),
  q1 = new T.Quaternion(),
  q2 = new T.Quaternion(),
  e1 = new T.Euler(),
  m1 = new T.Matrix4(),
  m2 = new T.Matrix4(),
  // the old figure's leaned waist frame; its own matrix, aim() uses m1 and m2
  waist = new T.Matrix4(),
  basisA = new T.Matrix4(),
  basisB = new T.Matrix4()

/** Rotation taking (dir, pole) at rest to (dir, pole) now. */
function aim(out: T.Quaternion, restDir: T.Vector3, restPole: T.Vector3, dir: T.Vector3, pole: T.Vector3) {
  frame(basisA, restDir, restPole)
  frame(basisB, dir, pole)
  m2.copy(basisA).transpose()
  m1.multiplyMatrices(basisB, m2)
  return out.setFromRotationMatrix(m1)
}
const fx = new T.Vector3(),
  fy = new T.Vector3(),
  fz = new T.Vector3()
function frame(m: T.Matrix4, dir: T.Vector3, pole: T.Vector3) {
  fx.copy(dir).normalize()
  fy.copy(pole).addScaledVector(fx, -pole.dot(fx))
  if (fy.lengthSq() < 1e-10) fy.set(0, 0, 1).addScaledVector(fx, -fx.z)
  fy.normalize()
  fz.crossVectors(fx, fy)
  m.makeBasis(fx, fy, fz)
}

/** Two bones from a root towards a target, bending towards a pole. Writes
 * the joint position. Returns false if the target was out of reach. */
// IK for one limb is complete before the next starts. Keep its temporary
// vectors separate from the ankle targets and the basis used by aim().
const hinge = new T.Vector3(),
  end = new T.Vector3(),
  limb = new T.Vector3(),
  axis = new T.Vector3(),
  projection = new T.Vector3(),
  restAxis = new T.Vector3(),
  legPole = new T.Vector3()
const s1 = new T.Vector3(),
  s2 = new T.Vector3(),
  s3 = new T.Vector3()
function solve(root: T.Vector3, target: T.Vector3, a: number, b: number, pole: T.Vector3, joint: T.Vector3) {
  s1.subVectors(target, root)
  let d = s1.length()
  const reach = (a + b) * 0.999
  if (d > reach) {
    s1.multiplyScalar(reach / d)
    d = reach
  }
  d = Math.max(d, Math.abs(a - b) + 1e-4)
  const along = (a * a - b * b + d * d) / (2 * d)
  const h = Math.sqrt(Math.max(0, a * a - along * along))
  s2.copy(s1).normalize()
  s3.copy(pole).addScaledVector(s2, -pole.dot(s2))
  if (s3.lengthSq() < 1e-10) s3.set(0, 1, 0)
  s3.normalize()
  joint.copy(root).addScaledVector(s2, along).addScaledVector(s3, h)
  target.copy(root).add(s1)
}

/** Joint positions and orientations of one skeleton, filled from a stance. */
export class Rig {
  readonly count: number
  readonly parent: Int16Array
  readonly rest: T.Vector3[]
  readonly pos: T.Vector3[]
  readonly rot: T.Quaternion[]
  readonly index: Record<string, number> = {}
  private readonly restDir: T.Vector3[] = []
  private readonly legLength: number
  readonly hipHeight: number
  private readonly shoulderX: number
  private readonly ankleY: number
  private readonly fingerAxis: T.Vector3[] = []
  private readonly thumbAxis: T.Vector3[] = []
  private readonly f = new T.Matrix4()
  /** 1: grows in width with the build (body), 2: thicker all round (limbs),
   * 3: the head, larger in children */
  private readonly bulk: Uint8Array
  /** 1: the upper body narrows with `narrow` (chest, clavicles), 2: half
   * as much (the waist), 3: placed by the narrowed shoulders (upper arms) */
  private readonly upper: Uint8Array
  /** width of the upper body, about 0.9 for grown people, less for children */
  narrow = 1
  private readonly tmp = new T.Vector3()
  readonly world: T.Matrix4[]
  /** per bone, the CUT bits that take it off */
  private readonly cuts: Uint8Array
  constructor(bones: Bone[], points: Record<string, [number, number, number]>) {
    this.count = bones.length
    this.parent = new Int16Array(bones.length)
    bones.forEach((b, i) => (this.index[b.name] = i))
    this.rest = bones.map(b => new T.Vector3(...b.head))
    bones.forEach((b, i) => (this.parent[i] = b.parent ? this.index[b.parent] : -1))
    this.pos = bones.map(() => new T.Vector3())
    this.rot = bones.map(() => new T.Quaternion())
    this.world = bones.map(() => new T.Matrix4())
    this.cuts = new Uint8Array(bones.length)
    for (const [name, bit] of CUT_ROOTS) {
      const root = this.index[name]
      for (let i = 0; i < bones.length; i++)
        for (let j = i; j >= 0; j = this.parent[j]) if (j === root) this.cuts[i] |= bit
    }
    this.bulk = new Uint8Array(
      bones.map(b =>
        /^(pelvis|spine|chest|neck|thigh|calf|skirt)/.test(b.name)
          ? 1
          : /^(clavicle|upperarm|forearm)/.test(b.name)
            ? 2
            : b.name === 'head'
              ? 3
              : 0
      )
    )
    this.upper = new Uint8Array(
      bones.map(b =>
        /^(chest|clavicle)/.test(b.name) ? 1 : b.name === 'spine2' ? 2 : /^upperarm/.test(b.name) ? 3 : 0
      )
    )
    const child: Record<string, string> = {
      pelvis: 'spine1',
      spine1: 'spine2',
      spine2: 'chest',
      chest: 'neck',
      neck: 'head',
    }
    const at = (name: string) =>
      this.index[name] !== undefined ? this.rest[this.index[name]] : new T.Vector3(...points[name])
    for (const s of ['l', 'r']) {
      Object.assign(child, {
        ['clavicle_' + s]: 'upperarm_' + s,
        ['upperarm_' + s]: 'forearm_' + s,
        ['forearm_' + s]: 'hand_' + s,
        ['hand_' + s]: 'fingers_' + s,
        ['fingers_' + s]: 'tips_' + s,
        ['tips_' + s]: 'tips_end_' + s,
        ['thumb_' + s]: 'thumb_end_' + s,
        ['thigh_' + s]: 'calf_' + s,
        ['calf_' + s]: 'foot_' + s,
        ['foot_' + s]: 'toes_' + s,
        ['toes_' + s]: 'toes_end_' + s,
      })
    }
    child.head = 'head_end'
    bones.forEach((b, i) => {
      const c = child[b.name]
      this.restDir[i] = c ? at(c).clone().sub(this.rest[i]).normalize() : new T.Vector3(0, -1, 0)
    })
    const r = (n: string) => this.rest[this.index[n]]
    this.legLength = r('thigh_l').distanceTo(r('calf_l')) + r('calf_l').distanceTo(r('foot_l'))
    this.hipHeight = r('thigh_l').y
    this.shoulderX = r('upperarm_l').x
    this.ankleY = r('foot_l').y
    for (const s of ['l', 'r']) {
      // Fingers curl about the knuckle line, towards the palm.
      const dir = this.restDir[this.index['fingers_' + s]]
      const across = at('thumb_' + s)
        .clone()
        .sub(r('fingers_' + s))
      across.addScaledVector(dir, -across.dot(dir)).normalize()
      this.fingerAxis.push(across.clone().multiplyScalar(s === 'l' ? -1 : 1))
      const td = this.restDir[this.index['thumb_' + s]]
      this.thumbAxis.push(new T.Vector3().crossVectors(td, dir).normalize())
    }
  }
  get height() {
    return this.rest[this.index.head].y
  }
  private fk(i: number) {
    const p = this.parent[i]
    if (p < 0) return
    this.tmp.subVectors(this.rest[i], this.rest[p])
    // clavicles and upper arms sit closer in on a narrower chest
    if (this.narrow !== 1 && (this.upper[i] === 1 || this.upper[i] === 3) && i !== this.index.chest)
      this.tmp.x *= this.narrow
    this.tmp.applyQuaternion(this.rot[p])
    this.pos[i].copy(this.pos[p]).add(this.tmp)
  }
  private turnLocal(name: string, q: T.Quaternion) {
    const i = this.index[name]
    this.fk(i)
    this.rot[i].copy(this.rot[this.parent[i]]).multiply(q)
  }
  pose(s: Stance) {
    const I = this.index
    const step = s.feet[0][2] - s.feet[1][2]
    const liftL = s.feet[0][4],
      liftR = s.feet[1][4]
    // Root at the ground, everything else relative.
    this.pos[0].set(0, 0, 0)
    this.rot[0].identity()
    // Feet targets in this skeleton's terms.
    const ankles = [v4.set(0, 0, 0), v5.set(0, 0, 0)]
    for (let k = 0; k < 2; k++) {
      const f = s.feet[k]
      if (s.mount) ankles[k].set(f[0], f[1], f[2])
      else ankles[k].set(f[0] * 1.04, f[1] - s.drop - OLD_FOOT + this.ankleY, f[2])
    }
    // In a gown to the ankles one walks with shorter steps, or the legs
    // would come out from under it.
    if (s.attire?.gown && !s.seated) for (let k = 0; k < 2; k++) ankles[k].z *= 0.42
    // Pelvis: as low as the old drop, never so high the legs overstretch.
    const sink = s.mount ? this.hipHeight - s.mount : s.seated ? this.hipHeight - SEATED_HIP : 0
    let hip = this.hipHeight - s.drop - sink
    if (!s.seated && !s.mount)
      for (let k = 0; k < 2; k++) {
        const a = ankles[k]
        const hx = (k === 0 ? 1 : -1) * Math.abs(this.rest[I.thigh_l].x)
        const dxz = Math.hypot(a.x - hx, a.z - this.rest[I.thigh_l].z)
        const reach = this.legLength * 0.985
        hip = Math.min(hip, a.y + Math.sqrt(Math.max(0, reach * reach - dxz * dxz)))
      }
    // Standing people rest on one leg and change it now and then.
    const idle = s.seated || s.mount ? 0 : Math.max(0, 1 - s.walking * 3)
    const rest = Math.tanh(2.5 * Math.sin(performance.now() * 0.00019 + s.look * 2.39))
    hip -= 0.012 * idle * Math.abs(rest)
    // the free leg a little forward and out, not mirrored
    if (idle > 0) {
      const free = ankles[rest > 0 ? 1 : 0],
        d = rest > 0 ? -1 : 1,
        a = idle * Math.abs(rest)
      free.z += 0.028 * a
      free.x += d * 0.012 * a
    }
    const shift = 0.011 * Math.max(-1, Math.min(1, (liftR - liftL) / 0.04)) * s.walking + 0.019 * rest * idle
    const pelvisDrop = hip - this.hipHeight
    const twist = -1.1 * step * s.walking + 0.05 * rest * idle + s.hips,
      roll = -0.9 * (liftL - liftR) * s.walking + 0.05 * rest * idle
    e1.set(0, twist, roll, 'YXZ')
    q1.setFromEuler(e1)
    this.fk(I.pelvis)
    this.pos[I.pelvis].y += pelvisDrop
    this.pos[I.pelvis].x += shift
    this.rot[I.pelvis].copy(q1)
    // Lean and sway around the waist, the chest turns against the hips.
    // The walk's counter-turn undoes the hips; a fighter's shoulders lead
    // or lag them by `twist`.
    const counter = twist - s.hips
    e1.set(
      s.lean * 0.35,
      -counter * 0.55 - s.hips * 0.3 + s.twist * 0.3,
      s.sway * 0.4 - roll * 0.6 + s.bank * 0.4,
      'YXZ'
    )
    this.turnLocal('spine1', q1.setFromEuler(e1))
    e1.set(s.lean * 0.35, -counter * 0.45 - s.hips * 0.4 + s.twist * 0.35, s.sway * 0.3 + s.bank * 0.35, 'YXZ')
    this.turnLocal('spine2', q1.setFromEuler(e1))
    e1.set(
      s.lean * 0.3 - 0.012 * s.breathing,
      -counter * 0.3 - s.hips * 0.3 + s.twist * 0.35,
      s.sway * 0.3 + s.bank * 0.25,
      'YXZ'
    )
    this.turnLocal('chest', q1.setFromEuler(e1))
    // the head keeps to the foe whatever the shoulders do
    e1.set(s.nod * 0.4, s.turn * 0.4 - s.twist * 0.45, s.tip * 0.4 - s.bank * 0.4, 'XYZ')
    this.turnLocal('neck', q1.setFromEuler(e1))
    e1.set(s.nod * 0.6 + 0.012 * s.breathing, s.turn * 0.6 - s.twist * 0.4, s.tip * 0.6 - s.bank * 0.3, 'XYZ')
    this.turnLocal('head', q1.setFromEuler(e1))
    // Skirt panels follow the leading and trailing legs.
    // (set after the legs below)
    // Arms: old targets live in the leaned frame of the old body.
    waist.makeTranslation(0, OLD_WAIST - s.drop - sink, 0)
    m2.makeRotationX(s.lean)
    waist.multiply(m2)
    m2.makeRotationZ(s.sway)
    waist.multiply(m2)
    m2.makeTranslation(0, -OLD_WAIST, 0)
    waist.multiply(m2)
    // Standing about, a person keeps one way of holding the arms; it shows
    // only where the old figure let its hands hang.
    const hash = ((s.look * 2654435761 + s.key * 40503) >>> 0) % 16
    const way = IDLE[(s.attire?.female ? IDLE_WOMEN : IDLE_MEN)[hash & 7]]
    const flip = hash & 8 ? -1 : 1
    for (let k = 0; k < 2; k++) {
      const side = k === 0 ? 'l' : 'r',
        d = k === 0 ? 1 : -1
      // shoulders hang a little
      this.turnLocal('clavicle_' + side, q1.setFromAxisAngle(v2.set(0, 0, 1), -d * 0.1))
      const h = s.hands[k]
      const target = v1.set(h[0], h[1], h[2])
      pole.set(d * 0.2, 0, -1)
      let curl = 0.55
      if (!s.held[k]) {
        const resting = Math.hypot(h[0] - d * OLD_REST[0], h[1] - OLD_REST[1], h[2] - OLD_REST[2])
        // Free hands hang close beside the thighs, not out like the old ones.
        target.x -= d * (OLD_REST[0] - this.shoulderX * this.narrow - 0.011)
        target.z -= 0.006
        // the hand at the belt on one side or the other
        const own = way.hand[flip > 0 ? k : 1 - k]
        const w = idle * Math.max(0, Math.min(1, 1.6 - resting / 0.02))
        if (own && !isNaN(own[0]) && w > 0) {
          target.lerp(v3.set(own[0] * d, own[1], own[2]), w)
          pole.lerp(v3.set(way.pole[0] * d, way.pole[1], way.pole[2]), w)
          curl += (way.curl - curl) * w
        }
      }
      if (!s.mount) target.applyMatrix4(waist)
      this.arm(side, d, target, s.held[k], pole.normalize(), curl)
    }
    // Legs.
    for (let k = 0; k < 2; k++) {
      const side = k === 0 ? 'l' : 'r',
        d = k === 0 ? 1 : -1
      this.leg(side, d, ankles[k], s.feet[k][3], s.seated, !!s.mount)
    }
    const pitch = (side: string) => {
      const i = I['thigh_' + side]
      this.tmp.copy(this.restDir[i]).applyQuaternion(this.rot[i])
      return Math.atan2(this.tmp.z, -this.tmp.y)
    }
    const a = pitch('l'),
      b = pitch('r')
    // the panels go all the way with the legs, a seated lap a little further
    // (an open gown stays closed over the knees)
    const lap = s.seated && !s.attire?.gown ? 0.18 : 0
    this.turnLocal('skirt_front', q1.setFromAxisAngle(v2.set(1, 0, 0), -Math.max(0, a, b) * 1.0 - lap))
    this.turnLocal('skirt_back', q1.setFromAxisAngle(v2.set(1, 0, 0), -Math.min(0, a, b) * 1.0))
  }
  private arm(side: string, d: number, target: T.Vector3, held: boolean, pole: T.Vector3, free: number) {
    const I = this.index
    const u = I['upperarm_' + side],
      f = I['forearm_' + side],
      h = I['hand_' + side]
    this.fk(u)
    const a = this.rest[u].distanceTo(this.rest[f])
    const b = this.rest[f].distanceTo(this.rest[h]) + 0.03
    const shoulder = this.pos[u]
    // a grip keeps the elbow low, close to the body
    if (held) pole.set(d * 0.3, -1, -0.25).normalize()
    const elbow = hinge
    const t = end.copy(target)
    if (!held && free < 0.6) {
      // A swinging arm hangs nearly straight; the old figures' short arms
      // would make it bend at the elbow like a marionette's.
      const forward = Math.max(0, Math.min(1, (t.z - shoulder.z) / 0.15))
      const reach = (a + b) * (0.95 - 0.05 * forward)
      const off = t.sub(shoulder)
      const l = off.length()
      if (l > 1e-6 && l < reach) off.multiplyScalar(reach / l)
      t.add(shoulder)
    }
    solve(shoulder, t, a, b, pole, elbow)
    const restPole = restAxis.set(0, 0, -1)
    const dir = limb.subVectors(elbow, shoulder)
    const bend = axis.subVectors(t, shoulder).normalize()
    const bendPole = projection.copy(dir).addScaledVector(bend, -dir.dot(bend))
    const pl = bendPole.lengthSq() > 1e-8 ? bendPole.normalize() : pole
    aim(this.rot[u], this.restDir[u], restPole, dir, pl)
    this.fk(f)
    const dir2 = limb.subVectors(t, elbow)
    aim(this.rot[f], this.restDir[f], restPole, dir2, pl)
    this.fk(h)
    // A relaxed wrist bends slightly towards the palm; a grip is firmer.
    this.rot[h]
      .copy(this.rot[f])
      .multiply(q1.setFromAxisAngle(this.fingerAxis[side === 'l' ? 0 : 1], held ? 0.25 : 0.12))
    const curl = held ? 1.55 : free
    this.turnLocal('fingers_' + side, q1.setFromAxisAngle(this.fingerAxis[side === 'l' ? 0 : 1], curl))
    this.turnLocal('tips_' + side, q1.setFromAxisAngle(this.fingerAxis[side === 'l' ? 0 : 1], curl * 1.1))
    this.turnLocal('thumb_' + side, q1.setFromAxisAngle(this.thumbAxis[side === 'l' ? 0 : 1], held ? 0.8 : 0.15))
  }
  private leg(side: string, d: number, ankle: T.Vector3, footPitch: number, seated: boolean, astride = false) {
    const I = this.index
    const th = I['thigh_' + side],
      ca = I['calf_' + side],
      fo = I['foot_' + side]
    this.fk(th)
    const a = this.rest[th].distanceTo(this.rest[ca]),
      b = this.rest[ca].distanceTo(this.rest[fo])
    const hip = this.pos[th]
    // astride the knees go out round the horse's barrel
    const pole = (astride ? legPole.set(d, 0.1, 0.45) : legPole.set(d * 0.08, seated ? 0.4 : 0, 1)).normalize()
    const knee = hinge
    const t = end.copy(ankle)
    solve(hip, t, a, b, pole, knee)
    const restPole = restAxis.set(0, 0, 1)
    const bend = axis.subVectors(t, hip).normalize()
    const kp = projection.subVectors(knee, hip)
    kp.addScaledVector(bend, -kp.dot(bend))
    const pl = kp.lengthSq() > 1e-8 ? kp.normalize() : pole
    aim(this.rot[th], this.restDir[th], restPole, limb.subVectors(knee, hip), pl)
    this.fk(ca)
    aim(this.rot[ca], this.restDir[ca], restPole, limb.subVectors(t, knee), pl)
    this.fk(fo)
    e1.set(footPitch, d * 0.1, 0, 'YXZ')
    this.rot[fo].setFromEuler(e1)
    // Toes stay on the ground when the heel lifts.
    this.turnLocal('toes_' + side, q1.setFromAxisAngle(v2.set(1, 0, 0), Math.max(0, -footPitch) * 0.9))
  }
  /** The joint where the part holding bone i was cut off. */
  stump(i: number, cut: number) {
    let j = i
    while (this.parent[j] >= 0 && this.cuts[this.parent[j]] & cut) j = this.parent[j]
    return j
  }
  /** World skinning matrices: frame * bone * inverse bind. */
  matrices(s: Stance, out: Float32Array, offset: number, girth = 1, head = 1) {
    e1.set(-s.fall, s.yaw, s.roll, 'YXZ')
    q2.setFromEuler(e1)
    this.f.compose(
      v2.set(s.x, s.y + s.hop * s.scale + (s.fall + Math.abs(s.roll)) * 0.06, s.z),
      q2,
      v3.setScalar(s.scale)
    )
    for (let i = 0; i < this.count; i++) {
      const w = this.world[i]
      // [R | p] * T(-rest) = [R | p - R rest]: one product less
      w.makeRotationFromQuaternion(this.rot[i])
      const b = this.bulk[i],
        u = this.upper[i]
      const wide = u === 1 ? this.narrow : u === 2 ? 0.5 + 0.5 * this.narrow : 1
      if (b === 3 ? head !== 1 : (b && girth !== 1) || wide !== 1) {
        // [R S | p - R S rest]: wider about the bone's own head
        const g = b === 3 ? head : b === 1 ? girth : b === 2 ? 1 + (girth - 1) * 0.7 : 1
        v3.set(g * wide, b === 1 ? 1 : g, g)
        w.scale(v3)
      }
      // The rotation already includes body proportions. Apply the same
      // linear part to the inverse bind point, without another rotation.
      w.setPosition(v4.copy(this.rest[i]).applyMatrix4(w).negate().add(this.pos[i]))
      if (s.cut && this.cuts[i] & s.cut) w.makeScale(0, 0, 0).setPosition(this.pos[this.stump(i, s.cut)])
      w.premultiply(this.f)
      const e = w.elements,
        o = offset + i * 12
      // rows of the 3x4 part
      out[o] = e[0]
      out[o + 1] = e[4]
      out[o + 2] = e[8]
      out[o + 3] = e[12]
      out[o + 4] = e[1]
      out[o + 5] = e[5]
      out[o + 6] = e[9]
      out[o + 7] = e[13]
      out[o + 8] = e[2]
      out[o + 9] = e[6]
      out[o + 10] = e[10]
      out[o + 11] = e[14]
    }
  }
}

/** Left-multiply the packed 3x4 bone matrices by the same yaw and
 * displacement as the equipment. Leave the colours at the row end alone. */
export function moveBones(data: Float32Array, start: number, count: number, delta: T.Matrix4) {
  const e = delta.elements
  const dx = e[12],
    dy = e[13],
    dz = e[14],
    c = e[0],
    a = e[8]
  if (c === 1 && a === 0 && !dx && !dy && !dz) return
  for (let i = 0, o = start; i < count; i++, o += 12) {
    if (c !== 1 || a !== 0) {
      for (let k = o; k < o + 4; k++) {
        const x = data[k],
          z = data[k + 8]
        data[k] = c * x + a * z
        data[k + 8] = c * z - a * x
      }
    }
    data[o + 3] += dx
    data[o + 7] += dy
    data[o + 11] += dz
  }
}
