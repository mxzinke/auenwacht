/** Bones of a four-legged beast from what it is doing: the feet are planted
 * where they stand while the body passes over them (two-bone reach for each
 * leg, the cannon and pastern set by the step), the spine, neck, jaw, ears
 * and tail turned by hand. Plain arrays, no allocation per frame. */

export const BONES = [
  'root',
  'body',
  'hips',
  'spine',
  'chest',
  'neck1',
  'neck2',
  'head',
  'jaw',
  'ear_l',
  'ear_r',
  'tail1',
  'tail2',
  'tail3',
  'thigh_l',
  'shin_l',
  'hock_l',
  'hoof_l',
  'thigh_r',
  'shin_r',
  'hock_r',
  'hoof_r',
  'scap_l',
  'upper_l',
  'fore_l',
  'cannon_l',
  'toe_l',
  'scap_r',
  'upper_r',
  'fore_r',
  'cannon_r',
  'toe_r',
] as const
const I = Object.fromEntries(BONES.map((b, i) => [b, i])) as Record<(typeof BONES)[number], number>

export interface BeastBone {
  name: string
  parent: string | null
  head: [number, number, number]
}
export interface BeastShape {
  name?: string
  bones: BeastBone[]
  nose: [number, number, number]
  feet: { fore: [number, number, number]; hind: [number, number, number] }
}

export const enum Gait {
  walk,
  trot,
  hop,
  lope,
}

/** What the beast does this frame, filled by the fauna. */
export class Pose {
  x = 0
  y = 0
  z = 0
  yaw = 0
  scale = 1
  seed = 0
  time = 0
  /** metres walked: the step follows the ground covered, so feet hold */
  walked = 0
  /** 0 standing .. 1 moving */
  gait = 0
  style = Gait.walk
  /** flat out, fleeing */
  leap = 0
  graze = 0
  lie = 0
  sleep = 0
  sit = 0
  chew = 0
  look = 0
  nod = 0
  /** head carried low while moving (boar, wolf) */
  low = 0
  /** belly to the ground, stalking */
  crouch = 0
  /** pulling at something on the ground */
  tear = 0
  /** tail: 0 idle swish, 1 wagging */
  wag = 0
  /** 0 grown .. 1 newborn: the head drawn larger */
  young = 0
  reset() {
    this.gait = this.leap = this.graze = this.lie = this.sleep = this.sit = this.chew = 0
    this.look = this.nod = this.low = this.crouch = this.tear = this.wag = 0
    this.style = Gait.walk
  }
}

// ------------------------------------------------------------ small maths

const tmpV = new Float32Array(3)

function qmul(o: Float32Array, oi: number, a: Float32Array, ai: number, b: Float32Array, bi: number) {
  const ax = a[ai],
    ay = a[ai + 1],
    az = a[ai + 2],
    aw = a[ai + 3]
  const bx = b[bi],
    by = b[bi + 1],
    bz = b[bi + 2],
    bw = b[bi + 3]
  o[oi] = ax * bw + aw * bx + ay * bz - az * by
  o[oi + 1] = ay * bw + aw * by + az * bx - ax * bz
  o[oi + 2] = az * bw + aw * bz + ax * by - ay * bx
  o[oi + 3] = aw * bw - ax * bx - ay * by - az * bz
}
/** v rotated by q, into o */
function qrot(o: Float32Array, oi: number, q: Float32Array, qi: number, x: number, y: number, z: number) {
  const qx = q[qi],
    qy = q[qi + 1],
    qz = q[qi + 2],
    qw = q[qi + 3]
  const tx = 2 * (qy * z - qz * y),
    ty = 2 * (qz * x - qx * z),
    tz = 2 * (qx * y - qy * x)
  o[oi] = x + qw * tx + qy * tz - qz * ty
  o[oi + 1] = y + qw * ty + qz * tx - qx * tz
  o[oi + 2] = z + qw * tz + qx * ty - qy * tx
}
/** yaw about y, then pitch about x (nose down positive), then roll about z */
function qeuler(o: Float32Array, oi: number, pitch: number, yaw: number, roll: number) {
  if (!yaw && !roll) {
    o[oi] = Math.sin(pitch / 2)
    o[oi + 1] = o[oi + 2] = 0
    o[oi + 3] = Math.cos(pitch / 2)
    return
  }
  const cx = Math.cos(pitch / 2),
    sx = Math.sin(pitch / 2),
    cy = Math.cos(yaw / 2),
    sy = Math.sin(yaw / 2),
    cz = Math.cos(roll / 2),
    sz = Math.sin(roll / 2)
  // q = qy * qx * qz
  const x = cy * sx,
    y = sy * cx,
    z = -sy * sx,
    w = cy * cx
  o[oi] = x * cz + y * sz
  o[oi + 1] = y * cz - x * sz
  o[oi + 2] = w * sz + z * cz
  o[oi + 3] = w * cz - z * sz
}
/** the shortest turn taking unit a to the direction of b */
function qaim(o: Float32Array, oi: number, ax: number, ay: number, az: number, bx: number, by: number, bz: number) {
  const l = Math.sqrt(bx * bx + by * by + bz * bz) || 1
  bx /= l
  by /= l
  bz /= l
  const d = ax * bx + ay * by + az * bz
  if (d < -0.9999) {
    o[oi] = 1
    o[oi + 1] = o[oi + 2] = o[oi + 3] = 0
    return
  }
  const x = ay * bz - az * by,
    y = az * bx - ax * bz,
    z = ax * by - ay * bx,
    w = 1 + d
  const n = Math.sqrt(x * x + y * y + z * z + w * w)
  o[oi] = x / n
  o[oi + 1] = y / n
  o[oi + 2] = z / n
  o[oi + 3] = w / n
}
const clamp = (v: number, lo = 0, hi = 1) => (v < lo ? lo : v > hi ? hi : v)
const smooth = (t: number) => t * t * (3 - 2 * t)
const frac = (v: number) => v - Math.floor(v)

/** Knee between root and target, bending towards the pole; target is
 * pulled in if out of reach. All in o: [jx,jy,jz, tx,ty,tz]. */
function reach(
  o: Float32Array,
  rx: number,
  ry: number,
  rz: number,
  tx: number,
  ty: number,
  tz: number,
  a: number,
  b: number,
  px: number,
  py: number,
  pz: number
) {
  let dx = tx - rx,
    dy = ty - ry,
    dz = tz - rz
  let d = Math.sqrt(dx * dx + dy * dy + dz * dz) || 1e-6
  const most = (a + b) * 0.999,
    least = Math.abs(a - b) + 1e-4
  const k = d > most ? most / d : d < least ? least / d : 1
  dx *= k
  dy *= k
  dz *= k
  d *= k
  const ux = dx / d,
    uy = dy / d,
    uz = dz / d
  const along = (a * a - b * b + d * d) / (2 * d)
  const h = Math.sqrt(Math.max(0, a * a - along * along))
  const pd = px * ux + py * uy + pz * uz
  let sx = px - ux * pd,
    sy = py - uy * pd,
    sz = pz - uz * pd
  const sl = Math.sqrt(sx * sx + sy * sy + sz * sz) || 1
  sx /= sl
  sy /= sl
  sz /= sl
  o[0] = rx + ux * along + sx * h
  o[1] = ry + uy * along + sy * h
  o[2] = rz + uz * along + sz * h
  o[3] = rx + dx
  o[4] = ry + dy
  o[5] = rz + dz
}

// gait tables: cycle length in hip heights, stance share, lift, feet
// phases LF RF LH RH
const GAITS = [
  { cycle: 1.5, duty: 0.64, lift: 0.1, phase: [0.25, 0.75, 0, 0.5] },
  { cycle: 2.0, duty: 0.45, lift: 0.14, phase: [0, 0.5, 0.5, 0] },
  { cycle: 2.6, duty: 0.3, lift: 0.12, phase: [0.62, 0.68, 0, 0.06] },
  { cycle: 3.0, duty: 0.34, lift: 0.16, phase: [0.5, 0.6, 0, 0.1] },
]

const solved = new Float32Array(6)
/** sitting: the body raised this far, the hip joints brought down to this
 * share of their height */
const SIT_PITCH = 0.75,
  SIT_HIP = 0.38
const GRAZE_CHEST = 0.3,
  GRAZE_DROP = 0.16,
  // how the bend of grazing spreads over neck1, neck2 and the head
  GRAZE_NECK = [0.65, 0.25, 0.1]
// per leg (LF RF LH RH): shoulder blade, then the four bones of the leg
const LEGS = [
  [I.scap_l, I.upper_l, I.fore_l, I.cannon_l, I.toe_l],
  [I.scap_r, I.upper_r, I.fore_r, I.cannon_r, I.toe_r],
  [-1, I.thigh_l, I.shin_l, I.hock_l, I.hoof_l],
  [-1, I.thigh_r, I.shin_r, I.hock_r, I.hoof_r],
]

export class BeastRig {
  readonly count = BONES.length
  private readonly rest = new Float32Array(BONES.length * 3)
  private readonly parent = new Int8Array(BONES.length)
  /** rest direction of each leg bone to the next joint */
  private readonly dir = new Float32Array(BONES.length * 3)
  private readonly len = new Float32Array(BONES.length)
  readonly pos = new Float32Array(BONES.length * 3)
  readonly rot = new Float32Array(BONES.length * 4)
  private readonly local = new Float32Array(BONES.length * 4)
  readonly hip: number
  private readonly feet: Float32Array
  private readonly nose: Float32Array
  /** neck bend that brings the mouth to the grass */
  private readonly reachDown: number
  /** beasts on paws lie like a sphinx, forelegs out in front */
  readonly paws: boolean
  constructor(shape: BeastShape) {
    this.paws = /^(wolf|dog|cat|fox|hare)$/.test(shape.name ?? '')
    const at: Record<string, number> = {}
    shape.bones.forEach((b, i) => (at[b.name] = i))
    BONES.forEach((name, i) => {
      const b = shape.bones[at[name]]
      this.rest.set(b.head, i * 3)
      this.parent[i] = b.parent ? I[b.parent as keyof typeof I] : -1
    })
    this.feet = new Float32Array([...shape.feet.fore, ...shape.feet.hind])
    this.nose = new Float32Array(shape.nose)
    const chain = (a: number, b: number) => {
      const x = this.rest[b * 3] - this.rest[a * 3],
        y = this.rest[b * 3 + 1] - this.rest[a * 3 + 1],
        z = this.rest[b * 3 + 2] - this.rest[a * 3 + 2]
      const l = Math.sqrt(x * x + y * y + z * z)
      this.dir.set([x / l, y / l, z / l], a * 3)
      this.len[a] = l
    }
    for (const s of ['_l', '_r'] as const) {
      const n = (k: string) => I[(k + s) as keyof typeof I]
      chain(n('thigh'), n('shin'))
      chain(n('shin'), n('hock'))
      chain(n('hock'), n('hoof'))
      chain(n('upper'), n('fore'))
      chain(n('fore'), n('cannon'))
      chain(n('cannon'), n('toe'))
    }
    this.hip = this.rest[I.thigh_l * 3 + 1]
    // the least bend that brings the mouth down, or as far as it goes
    let lo = 0,
      hi = 0
    for (let a = 0, best = Infinity; a < 2.2; a += 0.05) {
      const m = this.mouth(a)
      if (m < best) {
        best = m
        hi = a
      }
    }
    for (let k = 0; k < 18; k++) {
      const mid = (lo + hi) / 2
      if (this.mouth(mid) > 0.02 * this.hip) lo = mid
      else hi = mid
    }
    this.reachDown = lo
  }
  /** height of the nose with the neck bent by a */
  private mouth(a: number) {
    const q = new Float32Array(4),
      r = new Float32Array(4),
      p = new Float32Array(3),
      t = new Float32Array(3)
    // grazing also tips the chest and lets the front down a little
    qeuler(q, 0, GRAZE_CHEST, 0, 0)
    qrot(t, 0, q, 0, ...this.offset(I.neck1, I.chest))
    for (let k = 0; k < 3; k++) p[k] = this.rest[I.chest * 3 + k] + t[k]
    p[1] -= GRAZE_DROP * this.hip
    const steps: [number, number][] = [
      [I.neck1, GRAZE_NECK[0]],
      [I.neck2, GRAZE_NECK[1]],
      [I.head, GRAZE_NECK[2]],
    ]
    for (let k = 0; k < 3; k++) {
      const [b, w] = steps[k]
      if (k > 0) {
        const pb = steps[k - 1][0]
        qrot(t, 0, q, 0, ...this.offset(b, pb))
        p[0] += t[0]
        p[1] += t[1]
        p[2] += t[2]
      }
      qeuler(r, 0, a * w, 0, 0)
      qmul(q, 0, q, 0, r, 0)
    }
    const n = this.nose
    qrot(t, 0, q, 0, n[0] - this.rest[I.head * 3], n[1] - this.rest[I.head * 3 + 1], n[2] - this.rest[I.head * 3 + 2])
    return p[1] + t[1] - 0.04 * this.hip
  }
  private offset(b: number, p: number): [number, number, number] {
    return [
      this.rest[b * 3] - this.rest[p * 3],
      this.rest[b * 3 + 1] - this.rest[p * 3 + 1],
      this.rest[b * 3 + 2] - this.rest[p * 3 + 2],
    ]
  }
  private turn(b: number, pitch: number, yaw: number, roll: number) {
    qeuler(this.local, b * 4, pitch, yaw, roll)
  }
  /** position and rotation of b from its parent and its local turn */
  private fk(b: number) {
    const p = this.parent[b],
      r = this.rest,
      P = this.pos,
      R = this.rot
    qrot(tmpV, 0, R, p * 4, r[b * 3] - r[p * 3], r[b * 3 + 1] - r[p * 3 + 1], r[b * 3 + 2] - r[p * 3 + 2])
    P[b * 3] = P[p * 3] + tmpV[0]
    P[b * 3 + 1] = P[p * 3 + 1] + tmpV[1]
    P[b * 3 + 2] = P[p * 3 + 2] + tmpV[2]
    qmul(R, b * 4, R, p * 4, this.local, b * 4)
  }
  /** bone b placed at (x, y, z), turned so its rest direction points to (tx, ty, tz) */
  private aim(b: number, x: number, y: number, z: number, tx: number, ty: number, tz: number) {
    const d = this.dir
    this.pos[b * 3] = x
    this.pos[b * 3 + 1] = y
    this.pos[b * 3 + 2] = z
    qaim(this.rot, b * 4, d[b * 3], d[b * 3 + 1], d[b * 3 + 2], tx - x, ty - y, tz - z)
  }

  pose(s: Pose) {
    const h = this.hip,
      g = clamp(s.gait),
      lie = clamp(s.lie),
      sit = clamp(s.sit),
      up = 1 - Math.max(lie, sit)
    const G = GAITS[s.style]
    const cycle = G.cycle * h
    const phase = s.walked / Math.max(s.scale, 0.1) / cycle
    const t = s.time + s.seed * 7.3
    const ph = phase * Math.PI * 2
    // body: a bob twice a step at a walk, a rocking canter, arcs for a hop
    let bob = 0,
      pitch = 0,
      roll = 0
    if (s.style === Gait.walk) bob = -0.012 * h * Math.cos(2 * ph)
    else if (s.style === Gait.trot) bob = 0.025 * h * Math.cos(2 * ph)
    else if (s.style === Gait.lope) {
      bob = 0.05 * h * Math.sin(ph)
      pitch = 0.09 * Math.sin(ph + 1.2)
    } else {
      bob = 0.14 * h * Math.max(0, Math.sin(ph - 0.6))
      pitch = 0.16 * Math.sin(ph - 1.2)
    }
    bob *= g
    pitch *= g
    roll = (s.style === Gait.walk ? 0.03 * Math.sin(ph) : 0) * g
    // lying: belly down, rolled a little onto one side
    const side = s.seed % 2 < 1 ? 1 : -1
    const sink = lie * 0.56 * h + s.crouch * 0.16 * h
    roll += lie * (this.paws ? 0.04 : 0.12) * side
    pitch += -sit * SIT_PITCH + s.crouch * 0.04
    this.local.fill(0)
    for (let i = 3; i < this.local.length; i += 4) this.local[i] = 1
    const P = this.pos,
      R = this.rot
    P[0] = 0
    P[1] = bob - sink
    P[2] = 0
    qeuler(R, 0, 0, 0, 0)
    this.turn(I.body, pitch, 0, roll)
    this.fk(I.body)
    if (sit) {
      // sitting pivots about the hip joints, which come down near the ground
      const r = this.rest,
        b = I.body * 3,
        th = I.thigh_l * 3
      const vy = r[th + 1] - r[b + 1],
        vz = r[th + 2] - r[b + 2],
        c = Math.cos(pitch),
        sn = Math.sin(pitch)
      P[b + 1] = mix(P[b + 1], r[th + 1] * SIT_HIP - (vy * c - vz * sn), sit)
      P[b + 2] = mix(P[b + 2], r[th + 2] + 0.05 * h - (vy * sn + vz * c), sit)
    }
    const flex = s.style >= Gait.hop ? 0.12 * Math.sin(ph) * g : 0
    this.turn(I.hips, -flex, 0, 0)
    this.fk(I.hips)
    this.turn(I.spine, flex * 0.5 + s.crouch * 0.03, 0, 0)
    this.fk(I.spine)
    this.turn(I.chest, flex * 0.5 + s.graze * GRAZE_CHEST, 0, 0)
    this.fk(I.chest)
    P[I.chest * 3 + 1] -= s.graze * GRAZE_DROP * h
    // neck and head
    const look = s.look * up * (1 - s.graze),
      breath = Math.sin(t * 1.7) * 0.012
    const graze = s.graze * this.reachDown
    const carry = s.low * (0.35 + 0.65 * g) + (s.style === Gait.walk ? 0.05 * Math.sin(2 * ph) * g : 0)
    const sleep = clamp(s.sleep)
    const tear = s.tear ? s.tear * (0.25 + 0.2 * Math.sin(t * 6)) : 0
    const lieHead = lie * (1 - sleep) * -0.25
    const nod = s.nod + carry + lieHead + breath + tear - s.leap * 0.25 + s.crouch * 0.35 + sit * SIT_PITCH * 0.9
    this.turn(I.neck1, graze * GRAZE_NECK[0] + nod * 0.5 + sleep * 0.5, look * 0.3 + sleep * 0.9 * side, 0)
    this.fk(I.neck1)
    this.turn(
      I.neck2,
      graze * GRAZE_NECK[1] + nod * 0.3 + sleep * 0.2,
      look * 0.3 + sleep * 0.8 * side,
      sleep * 0.3 * side
    )
    this.fk(I.neck2)
    this.turn(I.head, graze * GRAZE_NECK[2] + nod * 0.2 + sleep * 0.4, look * 0.4 + sleep * 0.5 * side, look * 0.15)
    this.fk(I.head)
    const chew = s.chew ? s.chew * Math.sin(t * 7.5) : 0,
      nibble = s.graze ? s.graze * Math.max(0, Math.sin(t * 9)) * 0.08 : 0
    this.turn(I.jaw, Math.abs(chew) * 0.06 + nibble + tear * 0.4, chew * 0.05, 0)
    this.fk(I.jaw)
    // ears: a flick now and then, laid back in flight
    for (let e = 0; e < 2; e++) {
      const b = e ? I.ear_r : I.ear_l,
        d = e ? -1 : 1
      const k = Math.floor(t * 0.4 + d * 0.3)
      const flick =
        frac(Math.sin(k * 12.9898 + d * 78.233) * 43758.5) < 0.3 ? Math.sin(frac(t * 0.4) * Math.PI * 2) : 0
      const back = s.leap * 0.8 + sleep * 0.4
      this.turn(b, 0, d * (-back * 0.9 + flick * 0.25), d * (flick * 0.2 - back * 0.3))
      this.fk(b)
    }
    // tail: lazy swishes, a wag, streaming out behind at a gallop
    const sw = s.wag
      ? Math.sin(t * 10) * 0.5 * s.wag
      : 0.3 * Math.sin(t * 1.4) * Math.max(0, Math.sin(t * 0.31 + s.seed)) * (1 - sleep)
    const lift = s.leap * 0.7 + g * (s.style === Gait.lope ? 0.25 : 0) - sit * 0.9
    this.turn(I.tail1, -lift, sw * 0.6, sw * 0.6)
    this.fk(I.tail1)
    this.turn(I.tail2, -lift * 0.3, sw * 0.5, sw * 0.5)
    this.fk(I.tail2)
    this.turn(I.tail3, 0, sw * 0.4, sw * 0.4)
    this.fk(I.tail3)
    // legs
    const narrow = s.style === Gait.trot ? 1 - 0.35 * g : 1
    for (let leg = 0; leg < 4; leg++) {
      const front = leg < 2,
        d = leg % 2 ? -1 : 1,
        f = this.feet,
        fo = front ? 0 : 3
      const q = frac(phase + G.phase[leg])
      const duty = G.duty
      let dz: number, lift2: number, fold: number
      const A = duty * cycle
      if (q < duty) {
        const u = q / duty
        dz = A * (0.5 - u)
        lift2 = 0
        fold = 0
      } else {
        const u = (q - duty) / (1 - duty)
        dz = A * (-0.5 + smooth(u))
        lift2 = G.lift * h * Math.sin(Math.PI * u)
        fold = Math.sin(Math.PI * Math.min(1, u * 1.15))
      }
      dz *= g
      lift2 *= g
      fold *= g
      // grazing: one fore foot forward
      if (front && s.graze && d === (s.seed % 3 < 1.5 ? 1 : -1)) dz += s.graze * 0.12 * h * up
      let fx = d * f[fo] * narrow,
        fy = lift2,
        fz = f[fo + 2] + dz
      let cannonTurn: number, pastern: number
      if (front) {
        cannonTurn = fold * 1.5
        pastern = fold * 0.9
      } else {
        cannonTurn = -fold * 0.45 + (dz / Math.max(cycle, 1e-3)) * -0.4
        pastern = fold * 0.9
      }
      // folded under the body when lying, sitting on the haunches
      if (lie && this.paws) {
        // forelegs stretched out ahead, hind legs drawn up beside the belly
        if (front) {
          fz = mix(fz, f[fo + 2] + 0.42 * h, lie)
          fx = mix(fx, d * f[fo] * 0.9, lie)
          fy = mix(fy, 0, lie)
          cannonTurn = mix(cannonTurn, -1.5, lie)
          pastern = mix(pastern, 0.15, lie)
        } else {
          fz = mix(fz, f[fo + 2] + 0.45 * h, lie)
          fx = mix(fx, d * f[fo] * (d === side ? 1.9 : 1.4), lie)
          cannonTurn = mix(cannonTurn, -1.45, lie)
          pastern = mix(pastern, 0.3, lie)
        }
      } else if (lie) {
        if (front) {
          fz = mix(fz, f[fo + 2] - 0.3 * h, lie)
          fx = mix(fx, d * f[fo] * 0.8, lie)
          fy = mix(fy, 0.02 * h, lie)
          cannonTurn = mix(cannonTurn, 2.6, lie)
          pastern = mix(pastern, 1.2, lie)
        } else {
          const out = d === side ? 1.6 : 1.1
          fz = mix(fz, f[fo + 2] + 0.55 * h, lie)
          fx = mix(fx, d * f[fo] * out, lie)
          cannonTurn = mix(cannonTurn, -1.3, lie)
          pastern = mix(pastern, 1.0, lie)
        }
      }
      if (sit) {
        if (front) fz = mix(fz, f[fo + 2] - 0.1 * h, sit)
        else {
          // on the haunches: hind feet forward, the shank flat on the ground
          fz = mix(fz, f[fo + 2] + 0.22 * h, sit)
          fx = mix(fx, d * f[fo] * 1.15, sit)
          cannonTurn = mix(cannonTurn, -1.45, sit)
          pastern = mix(pastern, 0.3, sit)
        }
      }
      const bones = LEGS[leg],
        scap = bones[0],
        top = bones[1],
        mid = bones[2],
        low = bones[3],
        toe = bones[4]
      if (front) {
        // the shoulder blade swings with the leg
        this.turn(scap, (-dz / Math.max(cycle, 1e-3)) * 0.25 * g, 0, 0)
        this.fk(scap)
        this.fk(top)
      } else this.fk(top)
      const r = this.rest
      // pastern: from the ground point up to the fetlock, folded in a swing
      let px = r[toe * 3] - d * f[fo],
        py = r[toe * 3 + 1] - f[fo + 1],
        pz = r[toe * 3 + 2] - f[fo + 2]
      turnX(py, pz, pastern)
      py = turned[0]
      pz = turned[1]
      const ex = fx + px,
        ey = fy + py,
        ez = fz + pz
      // cannon: from the fetlock up to the knee or hock
      const cx = r[low * 3] - r[toe * 3]
      turnX(r[low * 3 + 1] - r[toe * 3 + 1], r[low * 3 + 2] - r[toe * 3 + 2], cannonTurn)
      const cy = turned[0],
        cz = turned[1]
      const kx = ex + cx,
        ky = ey + cy,
        kz = ez + cz
      const ox = P[top * 3],
        oy = P[top * 3 + 1],
        oz = P[top * 3 + 2]
      reach(solved, ox, oy, oz, kx, ky, kz, this.len[top], this.len[mid], 0, front ? -0.2 : 0.2, front ? -1 : 1)
      const jx = solved[0],
        jy = solved[1],
        jz = solved[2],
        hx = solved[3],
        hy = solved[4],
        hz = solved[5]
      this.aim(top, ox, oy, oz, jx, jy, jz)
      this.aim(mid, jx, jy, jz, hx, hy, hz)
      this.aim(low, hx, hy, hz, ex, ey, ez)
      // the toe points from the fetlock to the ground point
      this.aimToe(toe, d, fo, ex, ey, ez, fx, fy, fz)
    }
  }
  private aimToe(
    b: number,
    d: number,
    fo: number,
    x: number,
    y: number,
    z: number,
    tx: number,
    ty: number,
    tz: number
  ) {
    const r = this.rest,
      f = this.feet
    const sx = d > 0 ? 1 : -1
    // rest direction from the fetlock to the ground point
    const ax = sx * f[fo] - r[b * 3],
      ay = f[fo + 1] - r[b * 3 + 1],
      az = f[fo + 2] - r[b * 3 + 2]
    const l = Math.sqrt(ax * ax + ay * ay + az * az) || 1
    this.pos[b * 3] = x
    this.pos[b * 3 + 1] = y
    this.pos[b * 3 + 2] = z
    qaim(this.rot, b * 4, ax / l, ay / l, az / l, tx - x, ty - y, tz - z)
  }
  /** World matrices (3x4 rows) of every bone times the inverse rest pose. */
  write(s: Pose, out: Float32Array, o: number) {
    const c = Math.cos(s.yaw) * s.scale,
      n = Math.sin(s.yaw) * s.scale,
      sc = s.scale
    const R = this.rot,
      P = this.pos,
      r = this.rest
    // head, jaw and ears (7..10) grow about the poll for the young
    const big = 1 + 0.38 * s.young,
      hx = P[21],
      hy = P[22],
      hz = P[23]
    for (let b = 0; b < this.count; b++, o += 12) {
      const x = R[b * 4],
        y = R[b * 4 + 1],
        z = R[b * 4 + 2],
        w = R[b * 4 + 3],
        k = b >= 7 && b <= 10 ? big : 1
      // rotation matrix of the bone
      const m00 = 1 - 2 * (y * y + z * z),
        m01 = 2 * (x * y - z * w),
        m02 = 2 * (x * z + y * w)
      const m10 = 2 * (x * y + z * w),
        m11 = 1 - 2 * (x * x + z * z),
        m12 = 2 * (y * z - x * w)
      const m20 = 2 * (x * z - y * w),
        m21 = 2 * (y * z + x * w),
        m22 = 1 - 2 * (x * x + y * y)
      const rx = r[b * 3],
        ry = r[b * 3 + 1],
        rz = r[b * 3 + 2]
      const px = k === 1 ? P[b * 3] : hx + (P[b * 3] - hx) * k,
        py = k === 1 ? P[b * 3 + 1] : hy + (P[b * 3 + 1] - hy) * k,
        pz = k === 1 ? P[b * 3 + 2] : hz + (P[b * 3 + 2] - hz) * k
      const tx = px - k * (m00 * rx + m01 * ry + m02 * rz),
        ty = py - k * (m10 * rx + m11 * ry + m12 * rz),
        tz = pz - k * (m20 * rx + m21 * ry + m22 * rz)
      // then the yaw about y, the scale and the place in the world
      const ck = c * k,
        nk = n * k,
        sk = sc * k
      out[o] = ck * m00 + nk * m20
      out[o + 1] = ck * m01 + nk * m21
      out[o + 2] = ck * m02 + nk * m22
      out[o + 3] = c * tx + n * tz + s.x
      out[o + 4] = sk * m10
      out[o + 5] = sk * m11
      out[o + 6] = sk * m12
      out[o + 7] = sc * ty + s.y
      out[o + 8] = -nk * m00 + ck * m20
      out[o + 9] = -nk * m01 + ck * m21
      out[o + 10] = -nk * m02 + ck * m22
      out[o + 11] = -n * tx + c * tz + s.z
    }
  }
}
function mix(a: number, b: number, t: number) {
  return a + (b - a) * t
}
const turned = new Float32Array(2)
function turnX(y: number, z: number, a: number) {
  const c = Math.cos(a),
    s = Math.sin(a)
  turned[0] = y * c - z * s
  turned[1] = y * s + z * c
}
