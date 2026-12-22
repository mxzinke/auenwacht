import * as T from 'three'

/** The pose of one person as the old figure code describes it: a frame on
 * the ground, the drop and lean of the body, the head, two feet and two
 * hands. Coordinates are those of the figure before scaling, +z ahead. */
export class Stance {
  kind = 0
  look = 0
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
  seated = false
  gripping = false
  distance = 0
  readonly feet = [new Float32Array(5), new Float32Array(5)]
  readonly hands = [new Float32Array(3), new Float32Array(3)]
  readonly held = [false, false]
  reset() {
    this.seated = this.gripping = false
    this.held[0] = this.held[1] = false
    this.fall = this.hop = this.drop = this.lean = this.sway = this.nod = this.turn = this.tip = 0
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

export interface Bone {
  name: string
  parent: string | null
  head: [number, number, number]
}

const OLD_WAIST = 0.458,
  OLD_SHOULDER = 0.139,
  OLD_FOOT = 0.047

const v1 = new T.Vector3(),
  v2 = new T.Vector3(),
  v3 = new T.Vector3(),
  v4 = new T.Vector3(),
  v5 = new T.Vector3(),
  q1 = new T.Quaternion(),
  q2 = new T.Quaternion(),
  e1 = new T.Euler(),
  m1 = new T.Matrix4(),
  m2 = new T.Matrix4(),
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
  private readonly hipHeight: number
  private readonly shoulderX: number
  private readonly ankleY: number
  private readonly fingerAxis: T.Vector3[] = []
  private readonly thumbAxis: T.Vector3[] = []
  private readonly f = new T.Matrix4()
  private readonly tmp = new T.Vector3()
  readonly world: T.Matrix4[]
  constructor(bones: Bone[], points: Record<string, [number, number, number]>) {
    this.count = bones.length
    this.parent = new Int16Array(bones.length)
    bones.forEach((b, i) => (this.index[b.name] = i))
    this.rest = bones.map(b => new T.Vector3(...b.head))
    bones.forEach((b, i) => (this.parent[i] = b.parent ? this.index[b.parent] : -1))
    this.pos = bones.map(() => new T.Vector3())
    this.rot = bones.map(() => new T.Quaternion())
    this.world = bones.map(() => new T.Matrix4())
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
    this.tmp.subVectors(this.rest[i], this.rest[p]).applyQuaternion(this.rot[p])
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
      ankles[k].set(f[0] * 1.04, f[1] - s.drop - OLD_FOOT + this.ankleY, f[2])
    }
    // Pelvis: as low as the old drop, never so high the legs overstretch.
    const sink = s.seated ? 0.187 : 0
    let hip = this.hipHeight - s.drop - sink
    if (!s.seated)
      for (let k = 0; k < 2; k++) {
        const a = ankles[k]
        const hx = (k === 0 ? 1 : -1) * Math.abs(this.rest[I.thigh_l].x)
        const dxz = Math.hypot(a.x - hx, a.z - this.rest[I.thigh_l].z)
        const reach = this.legLength * 0.985
        hip = Math.min(hip, a.y + Math.sqrt(Math.max(0, reach * reach - dxz * dxz)))
      }
    // Standing people rest on one leg and change it now and then.
    const idle = s.seated ? 0 : Math.max(0, 1 - s.walking * 3)
    const rest = Math.tanh(2.5 * Math.sin(performance.now() * 0.00019 + s.look * 2.39))
    hip -= 0.009 * idle * Math.abs(rest)
    const shift = 0.011 * Math.max(-1, Math.min(1, (liftR - liftL) / 0.04)) * s.walking + 0.014 * rest * idle
    const pelvisDrop = hip - this.hipHeight
    const twist = -1.1 * step * s.walking + 0.05 * rest * idle,
      roll = -0.9 * (liftL - liftR) * s.walking + 0.05 * rest * idle
    e1.set(0, twist, roll, 'YXZ')
    q1.setFromEuler(e1)
    this.fk(I.pelvis)
    this.pos[I.pelvis].y += pelvisDrop
    this.pos[I.pelvis].x += shift
    this.rot[I.pelvis].copy(q1)
    // Lean and sway around the waist, the chest turns against the hips.
    e1.set(s.lean * 0.35, -twist * 0.55, s.sway * 0.4 - roll * 0.6, 'YXZ')
    this.turnLocal('spine1', q1.setFromEuler(e1))
    e1.set(s.lean * 0.35, -twist * 0.45, s.sway * 0.3, 'YXZ')
    this.turnLocal('spine2', q1.setFromEuler(e1))
    e1.set(s.lean * 0.3 - 0.012 * s.breathing, -twist * 0.3, s.sway * 0.3, 'YXZ')
    this.turnLocal('chest', q1.setFromEuler(e1))
    e1.set(s.nod * 0.4, s.turn * 0.4, s.tip * 0.4, 'XYZ')
    this.turnLocal('neck', q1.setFromEuler(e1))
    e1.set(s.nod * 0.6 + 0.012 * s.breathing, s.turn * 0.6, s.tip * 0.6, 'XYZ')
    this.turnLocal('head', q1.setFromEuler(e1))
    // Skirt panels follow the leading and trailing legs.
    // (set after the legs below)
    // Arms: old targets live in the leaned frame of the old body.
    m1.makeTranslation(0, OLD_WAIST - s.drop - sink, 0)
    m2.makeRotationX(s.lean)
    m1.multiply(m2)
    m2.makeRotationZ(s.sway)
    m1.multiply(m2)
    m2.makeTranslation(0, -OLD_WAIST, 0)
    m1.multiply(m2)
    for (let k = 0; k < 2; k++) {
      const side = k === 0 ? 'l' : 'r',
        d = k === 0 ? 1 : -1
      this.turnLocal('clavicle_' + side, q1.identity())
      const h = s.hands[k]
      const target = v1.set(h[0], h[1], h[2])
      if (!s.held[k]) {
        // Free hands hang closer to a real body than to the old wide one.
        target.x -= d * (OLD_SHOULDER - this.shoulderX) * 0.9
        target.z -= 0.012
      }
      target.applyMatrix4(m1)
      this.arm(side, d, target, s.held[k])
    }
    // Legs.
    for (let k = 0; k < 2; k++) {
      const side = k === 0 ? 'l' : 'r',
        d = k === 0 ? 1 : -1
      this.leg(side, d, ankles[k], s.feet[k][3], s.seated)
    }
    const pitch = (side: string) => {
      const i = I['thigh_' + side]
      this.tmp.copy(this.restDir[i]).applyQuaternion(this.rot[i])
      return Math.atan2(this.tmp.z, -this.tmp.y)
    }
    const a = pitch('l'),
      b = pitch('r')
    this.turnLocal('skirt_front', q1.setFromAxisAngle(v2.set(1, 0, 0), -Math.max(0, a, b) * 0.85))
    this.turnLocal('skirt_back', q1.setFromAxisAngle(v2.set(1, 0, 0), -Math.min(0, a, b) * 0.85))
  }
  private arm(side: string, d: number, target: T.Vector3, held: boolean) {
    const I = this.index
    const u = I['upperarm_' + side],
      f = I['forearm_' + side],
      h = I['hand_' + side]
    this.fk(u)
    const a = this.rest[u].distanceTo(this.rest[f])
    const b = this.rest[f].distanceTo(this.rest[h]) + 0.03
    const shoulder = this.pos[u]
    // The elbow points out and back, as the old figures solved it.
    const pole = new T.Vector3(d * 0.5, -0.3, -1).normalize()
    const elbow = new T.Vector3()
    const t = target.clone()
    if (!held) {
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
    const restPole = new T.Vector3(0, 0, -1)
    const dir = elbow.clone().sub(shoulder)
    const bend = new T.Vector3().subVectors(t, shoulder).normalize()
    const bendPole = elbow.clone().sub(shoulder).addScaledVector(bend, -elbow.clone().sub(shoulder).dot(bend))
    const pl = bendPole.lengthSq() > 1e-8 ? bendPole.normalize() : pole
    aim(this.rot[u], this.restDir[u], restPole, dir, pl)
    this.fk(f)
    const dir2 = t.clone().sub(elbow)
    aim(this.rot[f], this.restDir[f], restPole, dir2, pl)
    this.fk(h)
    // A relaxed wrist bends slightly towards the palm; a grip is firmer.
    this.rot[h]
      .copy(this.rot[f])
      .multiply(q1.setFromAxisAngle(this.fingerAxis[side === 'l' ? 0 : 1], held ? 0.25 : 0.12))
    const curl = held ? 1.25 : 0.35
    this.turnLocal('fingers_' + side, q1.setFromAxisAngle(this.fingerAxis[side === 'l' ? 0 : 1], curl))
    this.turnLocal('tips_' + side, q1.setFromAxisAngle(this.fingerAxis[side === 'l' ? 0 : 1], curl * 1.1))
    this.turnLocal('thumb_' + side, q1.setFromAxisAngle(this.thumbAxis[side === 'l' ? 0 : 1], held ? 0.5 : 0.15))
  }
  private leg(side: string, d: number, ankle: T.Vector3, footPitch: number, seated: boolean) {
    const I = this.index
    const th = I['thigh_' + side],
      ca = I['calf_' + side],
      fo = I['foot_' + side]
    this.fk(th)
    const a = this.rest[th].distanceTo(this.rest[ca]),
      b = this.rest[ca].distanceTo(this.rest[fo])
    const hip = this.pos[th]
    const pole = new T.Vector3(d * 0.08, seated ? 0.4 : 0, 1).normalize()
    const knee = new T.Vector3()
    const t = ankle.clone()
    solve(hip, t, a, b, pole, knee)
    const restPole = new T.Vector3(0, 0, 1)
    const bend = new T.Vector3().subVectors(t, hip).normalize()
    const kp = knee.clone().sub(hip)
    kp.addScaledVector(bend, -kp.dot(bend))
    const pl = kp.lengthSq() > 1e-8 ? kp.normalize() : pole
    aim(this.rot[th], this.restDir[th], restPole, knee.clone().sub(hip), pl)
    this.fk(ca)
    aim(this.rot[ca], this.restDir[ca], restPole, t.clone().sub(knee), pl)
    this.fk(fo)
    e1.set(footPitch, d * 0.1, 0, 'YXZ')
    this.rot[fo].setFromEuler(e1)
    // Toes stay on the ground when the heel lifts.
    this.turnLocal('toes_' + side, q1.setFromAxisAngle(v2.set(1, 0, 0), Math.max(0, -footPitch) * 0.9))
  }
  /** World skinning matrices: frame * bone * inverse bind. */
  matrices(s: Stance, out: Float32Array, offset: number) {
    e1.set(-s.fall, s.yaw, 0, 'YXZ')
    q2.setFromEuler(e1)
    this.f.compose(v2.set(s.x, s.y + s.hop * s.scale + s.fall * 0.06, s.z), q2, v3.setScalar(s.scale))
    for (let i = 0; i < this.count; i++) {
      const w = this.world[i]
      // [R | p] * T(-rest) = [R | p - R rest]: one product less
      w.makeRotationFromQuaternion(this.rot[i])
      w.setPosition(v4.copy(this.rest[i]).applyQuaternion(this.rot[i]).negate().add(this.pos[i]))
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
