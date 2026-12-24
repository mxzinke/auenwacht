import { Kit, type Vec } from './kit'
import { Skin } from './materials'
import { tau } from './random'
import type { Land } from './land'
import type { Part } from './crowd/parts'
import { frame } from './crowd/parts'
import type { Fumes } from './fumes'
import { crow } from './animals'
import { hash } from './random'

/** What a fight leaves: blood sprayed in the direction of the blow and
 * fallen in drops, pools under the fallen that darken as they dry, wash
 * away in the rain and show red on snow; sparks of steel on steel, the
 * splinters of a lance. Only the look: nothing here is counted. */

const FRESH = 0x8a0d0a,
  DRY = 0x4c0907,
  WASHED = 0x6a3b2e,
  SNOWY = 0xa3120e
/** A flat blot of radius 1, ragged at the rim. */
function blot(colour: number, seed: number, lobes = 7) {
  const k = new Kit()
  const n = 18
  const rim: Vec[] = []
  for (let i = 0; i < n; i++) {
    const a = (i * tau) / n
    const r =
      0.72 +
      0.2 * Math.sin(a * lobes + seed) +
      0.12 * Math.sin(a * (lobes + 4) + seed * 2.3) +
      0.06 * Math.cos(a * 13)
    rim.push([Math.sin(a) * r, 0, Math.cos(a) * r])
  }
  for (let i = 0; i < n; i++) k.face([[0, 0.002, 0], rim[(i + 1) % n], rim[i]], colour, Skin.Plain)
  // a few drops thrown clear of the edge
  for (let j = 0; j < 4; j++) {
    const a = seed * 1.7 + j * 1.9,
      r = 1.05 + 0.25 * j
    const c: Vec = [Math.sin(a) * r, 0, Math.cos(a) * r],
      s = 0.08 + 0.03 * (j % 2)
    k.face([c, [c[0] + s, 0, c[2] + s * 0.4], [c[0] + s * 0.2, 0, c[2] - s]], colour, Skin.Plain)
  }
  return k
}
interface Drop {
  x: number
  y: number
  z: number
  vx: number
  vy: number
  vz: number
  born: number
  ground: number
  /** the size of the fleck it leaves, 0 for none */
  fleck: number
}
interface Mark {
  x: number
  z: number
  /** the ground under it and its slope, taken once */
  y: number
  tx: number
  tz: number
  yaw: number
  size: number
  grow: number
  born: number
  shape: number
}
/** A part cut off: flies off with the blow, rolls over and lies. */
interface Piece {
  kind: number
  x: number
  z: number
  y: number
  vx: number
  vz: number
  vy: number
  yaw: number
  spin: number
  born: number
}
/** Severed parts, model +y along the limb from the cut: hand, forearm, head. */
function pieces() {
  const skin = 0xc89077,
    sleeve = 0x6e5d45,
    raw = 0x6d0806
  const hand = new Kit()
  hand.blob(0, 0.035, 0, 0.022, 0.038, 0.012, skin)
  hand.blob(0, 0.002, 0, 0.016, 0.006, 0.012, raw)
  const arm = new Kit()
  arm.cylinder(0, 0, 0, 0.026, 0.022, 0.14, sleeve, 7, Skin.Fabric)
  arm.blob(0, 0.17, 0, 0.022, 0.038, 0.012, skin)
  arm.blob(0, 0.002, 0, 0.022, 0.006, 0.022, raw)
  const head = new Kit()
  head.blob(0, 0.06, 0.006, 0.045, 0.055, 0.05, skin)
  head.cylinder(0, 0.07, 0, 0.056, 0.03, 0.05, 0x7b7f84, 9)
  head.cylinder(0, 0.066, 0, 0.075, 0.075, 0.006, 0x6f7377, 9)
  head.blob(0, 0.004, 0, 0.026, 0.008, 0.026, raw)
  return [hand, arm, head]
}
interface Chip {
  x: number
  y: number
  z: number
  vx: number
  vy: number
  vz: number
  spin: number
  born: number
  life: number
}

export class Gore {
  private readonly drops: Drop[] = []
  private readonly marks: Mark[] = []
  private readonly chips: Chip[] = []
  private readonly sparks: { x: number; y: number; z: number; born: number; seed: number }[] = []
  private readonly drop: Part
  private readonly blots: Part[][]
  private readonly splinter: Part
  private readonly spark: Part
  private readonly cuts: Part[]
  private readonly cap: Part
  private readonly raven: Part
  private readonly glider: Part
  /** A broken shaft, the head in the body: +z out of the wound, 0.5 long. */
  readonly stake: Part
  private readonly pieces: Piece[] = []
  /** Chance in the picture comes from the place, never the clock, so a
   * loaded game and both machines of a duel show the same. */
  private seed = 1
  private reseed(x: number, z: number, k = 0) {
    this.seed = 1 + Math.floor(hash(Math.round(x * 997 + k * 131), Math.round(z * 991)) * 2147483640)
  }
  private rnd() {
    this.seed = (this.seed * 16807) % 2147483647
    return (this.seed - 1) / 2147483646
  }
  /** Off in the settings: no blood at all. */
  enabled = true
  constructor(
    make: (k: Kit, max?: number) => Part,
    private readonly land: Land,
    private readonly fumes: Fumes
  ) {
    const d = new Kit()
    // a drop drawn out along its flight
    d.blob(0, 0, 0, 0.008, 0.014, 0.008, FRESH, 0.6)
    this.drop = make(d, 160)
    // fresh, dried, washed and on snow, three shapes each
    this.blots = [FRESH, DRY, WASHED, SNOWY].map(c => [0, 1, 2].map(i => make(blot(c, i * 2.1 + 0.4, 5 + i), 48)))
    const s = new Kit()
    s.box(0, 0, 0, 0.012, 0.012, 0.09, 0xc49a63, Skin.Wood)
    this.splinter = make(s, 48)
    const k = new Kit()
    k.blob(0, 0, 0, 0.006, 0.006, 0.03, 0xffe7a0)
    this.spark = make(k, 64)
    this.cuts = pieces().map(p => make(p, 12))
    const c = new Kit()
    c.blob(0, 0, 0, 0.024, 0.016, 0.024, 0x420404)
    this.cap = make(c, 24)
    const w = new Kit()
    w.tube([0, 0, -0.1], [0, 0, 0.42], 0.011, 0.01, 0x8a6a45, Skin.Wood, 5, false)
    for (const a of [0, 2.2, 4.1])
      w.tri(
        [0, 0, 0.41],
        [Math.sin(a) * 0.011, Math.cos(a) * 0.011, 0.4],
        [Math.sin(a + 0.5) * 0.004, Math.cos(a + 0.5) * 0.004, 0.5],
        0xb08a5c
      )
    this.stake = make(w, 24)
    const r = new Kit()
    crow(r, true)
    this.raven = make(r, 12)
    const g = new Kit()
    crow(g, false)
    this.glider = make(g, 12)
  }
  /** After the fight the ravens come down to the fallen: one or two by a
   * body that has lain a while with nobody near, gliding in, hopping and
   * pecking; anybody coming close puts them up again. */
  ravens(t: number, bodies: { x: number; z: number; still: number; near: boolean; n: number }[]) {
    let k = 0
    for (const b of bodies) {
      for (let i = 0; i < 1 + (b.n % 2) && k < 12; i++, k++) {
        const seed = b.n * 1.37 + i * 2.9
        const down = b.near ? 0 : Math.min(1, Math.max(0, (b.still - 25 - i * 6) / 3))
        if (down <= 0) continue
        const a = hash(Math.floor(t * 0.4 + seed) + i * 31, b.n) * tau
        const x = b.x + Math.sin(seed) * 0.35,
          z = b.z + Math.cos(seed) * 0.35
        const y = this.land.walk(x, z)
        if (down < 1) {
          // gliding in from above in a wide turn
          const o = seed + down * 2
          frame(
            x - Math.sin(o) * 2 * (1 - down),
            y + 0.05 + 2.5 * (1 - down),
            z - Math.cos(o) * 2 * (1 - down),
            o + Math.PI / 2,
            1,
            -0.2
          )
          this.glider.emit()
          continue
        }
        const hop = (t * 0.4 + seed) % 1
        const peck = hop > 0.3 ? Math.max(0, Math.sin(t * 7 + seed)) * 0.7 : 0
        frame(
          x + Math.sin(a) * 0.08,
          y + 0.05 + 0.05 * Math.sin(Math.min(1, hop * 5) * Math.PI),
          z + Math.cos(a) * 0.08,
          a,
          1,
          peck
        )
        this.raven.emit()
      }
    }
  }
  /** The raw end of a stump; it pumps for a few seconds after the blow. */
  stump(clock: number, age: number, x: number, y: number, z: number, dx: number, dz: number) {
    if (!this.enabled) return
    frame(x, y, z, 0)
    this.cap.emit()
    if (age < 3 && hash(Math.floor(clock * 10), x * 31 + z * 17) < (age < 1 ? 0.5 : 0.15))
      this.spray(clock, x, y, z, dx * 0.3, dz * 0.3, 0.35 * (1 - age / 3))
  }
  /** A hand (0), forearm (1) or head (2) cut off, thrown along (dx, dz). */
  sever(clock: number, kind: number, x: number, y: number, z: number, dx: number, dz: number) {
    if (!this.enabled) return
    this.reseed(x, z, kind)
    if (this.pieces.length >= 24) this.pieces.shift()
    const v = 0.5 + this.rnd() * 0.5
    this.pieces.push({
      kind,
      x,
      y,
      z,
      vx: dx * v,
      vz: dz * v,
      vy: 0.6 + this.rnd() * 0.6,
      yaw: this.rnd() * tau,
      spin: 4 + this.rnd() * 5,
      born: clock,
    })
    this.spray(clock, x, y, z, dx, dz, 1.6)
  }
  /** Blood thrown from a wound along (dx, dz), the way the blow went. */
  spray(clock: number, x: number, y: number, z: number, dx: number, dz: number, power = 1) {
    if (!this.enabled) return
    this.reseed(x + dx, z + dz, y)
    const n = Math.round(22 * power)
    for (let i = 0; i < n && this.drops.length < 150; i++) {
      const a = (this.rnd() - 0.5) * 1.3,
        c = Math.cos(a),
        s = Math.sin(a)
      const v = (0.9 + this.rnd() * 1.8) * power
      this.drops.push({
        x,
        y,
        z,
        vx: (dx * c - dz * s) * v,
        vy: 0.1 + this.rnd() * 0.9,
        vz: (dz * c + dx * s) * v,
        born: clock,
        ground: this.land.walk(x, z),
        fleck: this.rnd() < 0.35 ? 0.025 + this.rnd() * 0.03 : 0,
      })
    }
  }
  /** A pool spreading under somebody lying still. */
  pool(clock: number, x: number, z: number, size: number, grow = 6) {
    if (!this.enabled) return
    this.mark(clock, x, z, size, grow)
  }
  private mark(clock: number, x: number, z: number, size: number, grow: number) {
    if (this.marks.length >= 120) this.marks.shift()
    const y = this.land.walk(x, z)
    const tx = Math.atan2(this.land.walk(x, z + 0.2) - y, 0.2),
      tz = -Math.atan2(this.land.walk(x + 0.2, z) - y, 0.2)
    this.marks.push({
      x,
      z,
      y,
      tx,
      tz,
      yaw: this.rnd() * tau,
      size,
      grow,
      born: clock,
      shape: Math.floor(this.rnd() * 3),
    })
  }
  /** Steel on steel. */
  clash(clock: number, x: number, y: number, z: number) {
    this.reseed(x, z, y)
    for (let i = 0; i < 7; i++) this.sparks.push({ x, y, z, born: clock, seed: this.rnd() * 100 })
    this.fumes.glow(clock, x, y, z, 0.05, 0xffd27a, 0.9)
  }
  /** A lance breaks: splinters fly on along the thrust. */
  shatter(clock: number, x: number, y: number, z: number, dx: number, dz: number) {
    this.reseed(x, z, 7)
    for (let i = 0; i < 9; i++) {
      const a = (this.rnd() - 0.5) * 2
      this.chips.push({
        x,
        y,
        z,
        vx: dx * (1 + this.rnd() * 2) + Math.cos(a) * 0.6,
        vy: 0.5 + this.rnd() * 1.8,
        vz: dz * (1 + this.rnd() * 2) + Math.sin(a) * 0.6,
        spin: this.rnd() * 20,
        born: clock,
        life: 1.6 + this.rnd(),
      })
    }
  }
  update(clock: number, wet: number, snow: number, eye: { x: number; z: number }, range: number) {
    const g = 9.8 * 0.5
    // drops fly, land and leave a fleck where they land
    for (let i = this.drops.length - 1; i >= 0; i--) {
      const d = this.drops[i],
        a = clock - d.born
      const y = d.y + d.vy * a - g * a * a
      const x = d.x + d.vx * a * 0.5,
        z = d.z + d.vz * a * 0.5
      if (y <= d.ground + 0.01 || a > 2) {
        if (this.enabled && d.fleck) this.mark(clock, x, z, d.fleck, 0.2)
        this.drops.splice(i, 1)
        continue
      }
      // stretched along the way it flies
      const vy = d.vy - 2 * g * a,
        h = Math.hypot(d.vx * 0.5, d.vz * 0.5)
      frame(x, y, z, Math.atan2(d.vx, d.vz))
      this.drop.emit(0, 0, 0, Math.atan2(h, vy), 0, 0, 1, 0.8 + Math.min(1, Math.hypot(h, vy) * 0.35), 1)
    }
    for (let i = this.sparks.length - 1; i >= 0; i--) {
      const s = this.sparks[i],
        a = clock - s.born
      if (a > 0.35) {
        this.sparks.splice(i, 1)
        continue
      }
      const h = s.seed
      const vx = Math.sin(h) * 1.6,
        vz = Math.cos(h * 1.3) * 1.6,
        vy = 0.6 + (h % 1) * 1.2
      frame(s.x + vx * a, s.y + vy * a - 4.9 * a * a, s.z + vz * a, Math.atan2(vx, vz))
      this.spark.emit(0, 0, 0, -Math.atan2(vy - 9.8 * a, Math.hypot(vx, vz)), 0, 0, 1, 1, 1 - a * 2)
    }
    for (let i = this.chips.length - 1; i >= 0; i--) {
      const c = this.chips[i],
        a = clock - c.born
      if (a > c.life + 20) {
        this.chips.splice(i, 1)
        continue
      }
      const ground = this.land.walk(c.x + c.vx * Math.min(a, c.life) * 0.4, c.z + c.vz * Math.min(a, c.life) * 0.4)
      const t = Math.min(a, (c.vy + Math.sqrt(c.vy * c.vy + 2 * 9.8 * Math.max(0, c.y - ground))) / 9.8)
      const x = c.x + c.vx * t * 0.4,
        z = c.z + c.vz * t * 0.4
      frame(x, Math.max(ground + 0.008, c.y + c.vy * t - 4.9 * t * t), z, c.spin)
      this.splinter.emit(0, 0, 0, t * c.spin, 0, t * 3)
    }
    // The parts cut off: thrown, they tumble and come to rest on their side.
    for (let i = this.pieces.length - 1; i >= 0; i--) {
      const c = this.pieces[i],
        a = clock - c.born
      if (a > 90 || !this.enabled) {
        this.pieces.splice(i, 1)
        continue
      }
      if ((eye.x - c.x) ** 2 + (eye.z - c.z) ** 2 > range) continue
      const ground = this.land.walk(c.x + c.vx * 0.3, c.z + c.vz * 0.3)
      const t = Math.min(a, (c.vy + Math.sqrt(c.vy * c.vy + 2 * g * 2 * Math.max(0, c.y - ground))) / (2 * g))
      const roll = Math.min(a, t + 0.4) - t
      const x = c.x + c.vx * (t + roll * 0.5) * 0.6,
        z = c.z + c.vz * (t + roll * 0.5) * 0.6
      const tumble = c.spin * (t + roll * 0.6)
      frame(x, Math.max(ground + (c.kind === 2 ? 0.05 : 0.02), c.y + c.vy * t - g * t * t), z, c.yaw + tumble * 0.2)
      // at rest it lies along the ground
      const lie = t < a ? Math.PI / 2 : tumble
      this.cuts[c.kind].emit(0, 0, 0, lie, 0, c.kind === 2 ? 0.3 : 0)
    }
    // Pools and flecks: fresh, then dark. Rain thins and washes them, new
    // snow shows them red until it covers them.
    for (let i = this.marks.length - 1; i >= 0; i--) {
      const m = this.marks[i],
        a = clock - m.born
      const life = 240 - wet * 170
      if (a > life) {
        this.marks.splice(i, 1)
        continue
      }
      if ((eye.x - m.x) ** 2 + (eye.z - m.z) ** 2 > range) continue
      const spread = m.grow > 0 ? 1 - Math.exp(-a / m.grow) : 1
      const washed = wet > 0.3 && a > 20
      const tint = snow > 0.3 ? 3 : washed ? 2 : a > 40 ? 1 : 0
      const fade = 1 - Math.max(0, a - life * 0.7) / (life * 0.3)
      const size = m.size * (0.35 + 0.65 * spread) * (washed ? 1.15 : 1) * Math.max(0.05, fade)
      frame(m.x, m.y + 0.006, m.z, 0)
      this.blots[tint][m.shape].emit(0, 0, 0, m.tx, m.yaw, m.tz, size, 1, size)
    }
  }
}
