import * as T from 'three'
import { built, clamp, dist, homes, mix, type Point, type State } from '../state'
import type { Round, Herd, Soul } from './pastures'
import * as models from './animals'
import { Kit, type Vec } from './kit'
import type { Land } from './land'
import { frame, Part, type Cast } from './crowd/parts'
import { hash, smooth, tau } from './random'
import { Group, personKey, type Roster } from '../folk/roster'
import { Beasts } from './beasts'
import { Gait } from './beastRig'

type Kind = keyof typeof models.beasts | keyof typeof models.fowls
/** Everyone who can be spoken to is listed here, with feathers or without. */
interface Yard {
  roster: Roster
  clock: number
  frameNo: number
}
export const kinds = [...Object.keys(models.beasts), ...Object.keys(models.fowls)] as Kind[]
const surface = 0.052

const draught = { kind: 'heifer', seed: 2.3, size: 1.12 } as Soul
const turn = (a: number, b: number, t: number) => a + Math.atan2(Math.sin(b - a), Math.cos(b - a)) * t
/** The wild ones keep to themselves and cannot be spoken to. */
const shy = new Set<Kind>(['hare', 'fox', 'boar', 'wolf'])
/** A point `d` along a road and the heading there. Before the start the
 * road runs on into the wood. */
function along(road: Point[], d: number): [number, number, number] {
  let i = 0
  for (; i < road.length - 2 && d > dist(road[i], road[i + 1]); i++) d -= dist(road[i], road[i + 1])
  const a = road[i],
    b = road[i + 1],
    l = dist(a, b) || 1
  const f = i === road.length - 2 ? Math.min(d / l, 1) : d / l
  return [mix(a[0], b[0], f), mix(a[1], b[1], f), Math.atan2(b[0] - a[0], b[1] - a[1])]
}

export class Fauna {
  private readonly beast = {} as Record<
    keyof typeof models.beasts,
    { a: models.Beast; body: Part; head: Part; fore: Part; hind: Part; tail?: Part; far: Part }
  >
  private readonly fowl = {} as Record<
    keyof typeof models.fowls,
    { a: models.Fowl; body: Part; head: Part; leg?: Part; far: Part }
  >
  private readonly small: Record<'crow' | 'flyer' | 'swallow' | 'fish' | 'duckling', Part>
  private readonly wings: Record<'crow' | 'swallow' | 'hen', [Part, Part]>
  private readonly rings: Part[]
  private readonly eye = new T.Vector3()
  private crowd: number[] = []
  /** Where the wolves are, in pairs of x and z, for the herds to shy from. */
  private wolves: number[] = []
  private gone?: number
  private road?: Point[]
  private readonly pack = Array.from({ length: 6 }, (_, i): Soul => ({
    kind: 'wolf',
    round: { at: [], way: [], rest: [], yaw: [], total: 1, pace: 1 },
    seed: i * 13.7,
    size: [1.04, 0.96, 1, 0.9, 1.08, 0.94][i],
    lag: 0,
    fright: 0,
    flight: 0,
    dx: 0,
    dz: 0,
    wing: 0,
    shove: [0, 0],
  }))
  /** The skinned beasts from the pack; the rigid ones stay for the plainest
   * quality and until the pack has arrived. */
  readonly beasts: Beasts
  private skinned = false
  /** the pack creeps up on the farm */
  private stalk = 0
  private asked = false
  private t = 0
  private dt = 0
  private dusk = false
  private yard?: Yard
  private readonly group: Cast

  constructor(
    private land: Land,
    group: Cast,
    parts: Part[],
    mat: T.Material,
    private shadow: Part
  ) {
    this.beasts = new Beasts(group)
    this.group = group
    const make = (draw: (k: Kit) => void, max = 24, material = mat) => {
      const k = new Kit()
      draw(k)
      const part = new Part(group, k.geometry(), material, max)
      parts.push(part)
      return part
    }
    for (const [name, a] of Object.entries(models.beasts) as [keyof typeof models.beasts, models.Beast][])
      this.beast[name] = {
        a,
        body: make(k => a.body(k, true)),
        head: make(k => a.head(k, true)),
        fore: make(k => a.fore(k, true), 48),
        hind: make(k => a.hind(k, true), 48),
        tail: a.tail && make(k => a.tail!(k, true)),
        far: make(k => models.statue(k, a), 48),
      }
    const shank = make(k => models.shankFoot(k, 0.1), 64),
      web = make(k => models.shankFoot(k, 0.115, true), 24)
    for (const [name, a] of Object.entries(models.fowls) as [keyof typeof models.fowls, models.Fowl][])
      this.fowl[name] = {
        a,
        body: make(k => a.body(k, true)),
        head: make(k => a.head(k, true)),
        leg: a.leg && (name === 'goose' ? web : shank),
        far: make(k => models.statue(k, a), 48),
      }
    this.small = {
      crow: make(k => models.crow(k, true)),
      flyer: make(k => models.crow(k, false)),
      swallow: make(models.swallow),
      fish: make(models.fish, 4),
      duckling: make(models.duckling),
    }
    const pair = (l: number, w: number, tone: number, tip: number, n?: number) =>
      [-1, 1].map(s => make(k => models.wing(k, s, l, w, tone, tip, n))) as [Part, Part]
    this.wings = {
      crow: pair(0.25, 0.12, 0x343946, 0x23252e, 6),
      swallow: pair(0.15, 0.042, 0x2a3a60, 0x1f2a45, 4),
      hen: pair(0.17, 0.12, 0xa8673a, 0x64351f, 5),
    }
    // A ripple fades by moving through sheets of falling opacity.
    this.rings = [0.34, 0.24, 0.15, 0.08, 0.03].map(opacity => {
      const material = new T.MeshBasicMaterial({
        color: 0xcfe6ea,
        transparent: true,
        opacity,
        depthWrite: false,
        blending: T.AdditiveBlending,
      })
      const part = new Part(group, new T.RingGeometry(0.93, 1, 36).rotateX(-Math.PI / 2), material, 24)
      parts.push(part)
      return part
    })
  }
  // ------------------------------------------------------------ how they move

  private threat(x: number, z: number, reach: number, crowd = this.crowd) {
    let best = reach * reach,
      from = -1
    for (let i = 0; i < crowd.length; i += 2) {
      const d = (crowd[i] - x) ** 2 + (crowd[i + 1] - z) ** 2
      if (d < best) {
        best = d
        from = i
      }
    }
    return from < 0 ? undefined : ([crowd[from], crowd[from + 1], Math.sqrt(best)] as const)
  }
  private place(r: Round, time: number) {
    let t = ((time % r.total) + r.total) % r.total,
      walked = 0
    for (let i = 0; ; i++) {
      const last = i === r.at.length - 1
      const next = r.at[(i + 1) % r.at.length],
        walk = r.way[i] / r.pace
      if (t < walk || last) {
        if (t < walk) {
          const f = t / walk,
            s = t * r.pace
          return {
            x: mix(r.at[i][0], next[0], f),
            z: mix(r.at[i][1], next[1], f),
            yaw: r.yaw[i],
            gait: clamp(Math.min(t, walk - t) * 5),
            walked: walked + s,
            rest: 0,
          }
        }
      }
      t -= walk
      walked += r.way[i]
      if (t < r.rest[i] || last) {
        const f = smooth(clamp((t - r.rest[i] + 1.1) / 1.1))
        return {
          x: next[0],
          z: next[1],
          yaw: turn(r.yaw[i], r.yaw[(i + 1) % r.at.length], f),
          gait: 0,
          walked,
          rest: Math.min(t, r.rest[i] - t),
        }
      }
      t -= r.rest[i]
    }
  }
  private quadruped(
    s: Soul,
    x: number,
    y: number,
    z: number,
    yaw: number,
    gait: number,
    walked: number,
    grazing: number,
    lie: number,
    near: boolean,
    leap = 0
  ) {
    const { a, body, head, fore, hind, tail, far } = this.beast[s.kind as keyof typeof models.beasts]
    const t = this.t,
      l = a.legs[0][1],
      style = a.gait ?? 'walk'
    const beat = (walked * 2.6) / l
    // A hare bounds in arcs, a wolf runs with its belly low.
    const hop = style === 'hop' ? gait * Math.abs(Math.sin(beat * 0.5)) * 0.9 : 0,
      crouch = style === 'lope' ? gait * 0.07 : 0
    frame(x, y + (leap * 0.4 + hop - lie * 0.68 - crouch) * l, z, yaw, s.size)
    this.shadow.emit(
      0,
      0.025 + lie * l * 0.68 - leap * l * 0.4,
      0,
      0,
      0,
      0,
      a.legs[0][0] * 7,
      1,
      (a.legs[0][2] - a.legs[1][2]) * 2.3
    )
    if (this.skinned && this.beasts.has(s.kind)) {
      const p = this.beasts.pose
      p.reset()
      p.x = x
      p.y = y
      p.z = z
      p.yaw = yaw
      p.scale = s.size
      p.seed = s.seed
      p.time = t
      p.walked = walked
      p.gait = Math.max(gait, leap)
      p.style = leap ? Gait.lope : style === 'hop' ? Gait.hop : style === 'trot' ? Gait.trot : Gait.walk
      p.leap = leap
      p.graze = grazing
      p.lie = lie
      p.low = a.low ?? 0
      p.sleep = this.dusk ? lie : 0
      const idle = (1 - gait) * (1 - grazing)
      p.chew =
        s.kind === 'cow' || s.kind === 'heifer' || s.kind === 'sheep' || s.kind === 'goat'
          ? idle * smooth(clamp(Math.sin(t * 0.13 + s.seed) * 3))
          : 0
      p.look = idle * 0.55 * Math.sin(t * 0.37 + s.seed) * Math.sin(t * 0.13 + s.seed * 3)
      p.wag = s.kind === 'dog' ? 1 : 0
      // dogs and cats sit up for a while when nothing is going on
      p.sit =
        s.kind === 'dog' || s.kind === 'cat'
          ? idle * (1 - lie) * smooth(clamp(Math.sin(t * 0.09 + s.seed * 2) * 3))
          : 0
      // kids, fawns and piglets: small ones of a kind of grown beasts
      p.young = s.kind === 'goat' || s.kind === 'doe' || s.kind === 'boar' ? clamp((0.78 - s.size) / 0.3) : 0
      if (s.kind === 'wolf') {
        // a wolf creeps up low and tears at the kill
        p.crouch = this.stalk * (1 - leap)
        p.tear = grazing
      }
      this.beasts.commit(s.kind, this.eye, s)
      return
    }
    if (!near) return far.emit()
    const sway = Math.sin(beat) * 0.02 * gait,
      breath = 1 + 0.008 * Math.sin(t * 1.9 + s.seed)
    const bound = leap || (style === 'hop' ? gait : 0)
    const pitch = bound ? 0.22 * Math.cos(beat) * bound : grazing * 0.03
    body.emit(0, gait * 0.012 * l * Math.abs(Math.sin(beat)), 0, pitch, 0, sway, breath, 1, 1)
    const nibble = grazing * (0.045 * Math.sin(t * 5.3 + s.seed) + 0.05 * Math.sin(t * 0.9 + s.seed * 2))
    const look =
      (1 - grazing) * (1 - gait * 0.8) * 0.55 * Math.sin(t * 0.37 + s.seed) * Math.sin(t * 0.13 + s.seed * 3)
    head.emit(
      0,
      a.neck[0] * (1 - 0.13 * grazing),
      a.neck[1] + a.neck[0] * 0.05 * grazing,
      a.graze * grazing * 1.12 +
        nibble +
        gait * 0.05 * Math.sin(beat * 2) -
        leap * 0.16 +
        (a.low ?? 0) * (0.35 + 0.65 * gait) * (1 - grazing),
      look + grazing * 0.18 * Math.sin(t * 0.41 + s.seed)
    )
    a.legs.forEach(([hx, hy, hz], i) => {
      for (const d of [-1, 1]) {
        // Diagonal pairs at a walk, front and back pairs in a gallop and a hop.
        const phase = bound
          ? beat + i * (leap ? 2.5 : Math.PI) + d * 0.25 * leap
          : beat + (d * (i ? -1 : 1) > 0 ? 0 : Math.PI)
        const swing = Math.sin(phase) * gait * (leap ? 0.95 : bound ? 0.7 : style === 'trot' ? 0.5 : 0.42)
        const folded = lie * (i ? 1.28 : -1.36)
        // A trotting fox sets one paw in front of the other.
        const narrow = style === 'trot' ? 1 - 0.45 * gait : 1
        ;(i ? hind : fore).emit(
          d * (hx * narrow + lie * 0.02),
          hy + lie * 0.05 * l,
          hz,
          swing - folded * (i ? 1 : -1) * 1,
          0,
          0
        )
      }
    })
    const wag =
      s.kind === 'dog'
        ? Math.sin(t * 9 + s.seed) * 0.5
        : 0.22 * Math.sin(t * 1.4 + s.seed) * Math.max(0, Math.sin(t * 0.31 + s.seed)) * 2
    tail?.emit(0, a.rump[0], a.rump[1], leap ? -1.1 : 0, 0, wag)
  }
  private bird(
    s: Soul,
    x: number,
    y: number,
    z: number,
    yaw: number,
    gait: number,
    walked: number,
    peck: number,
    near: boolean,
    scratch = 0,
    flutter = 0
  ) {
    const { a, body, head, leg, far } = this.fowl[s.kind as keyof typeof models.fowls]
    const t = this.t
    const hop = flutter * (0.05 + 0.05 * Math.abs(Math.sin(t * 9 + s.seed)))
    frame(x, y + hop, z, yaw, s.size)
    if (leg) this.shadow.emit(0, 0.02 - hop, 0, 0, 0, 0, 0.21, 1, 0.3)
    if (!near) return far.emit()
    const beat = walked * 24,
      h = a.leg?.[1] ?? 0.03
    const tilt = peck * 0.36 - flutter * 0.25
    const c = Math.cos(tilt),
      n = Math.sin(tilt)
    const waddle = (s.kind === 'goose' ? 0.11 : 0.03) * gait * Math.sin(beat)
    body.emit(0, h * (1 - c), -h * n, tilt, 0, waddle)
    // The head stays put in the air and catches up in jerks while walking.
    const jerk = gait * 0.016 * Math.sin(beat * 2 + 0.6)
    const [ny, nz] = a.neck
    const dab = peck * (0.12 * Math.sin(t * 13 + s.seed) - 0.05)
    head.emit(
      -waddle * ny,
      h + (ny - h) * c - nz * n,
      -h * n * 0 + (ny - h) * n + nz * c + jerk,
      (a.peck - 0.36) * peck + dab + tilt,
      (1 - peck) *
        (1 - gait) *
        0.7 *
        Math.sign(Math.sin(t * 0.9 + s.seed)) *
        smooth(clamp(Math.abs(Math.sin(t * 0.9 + s.seed)) * 3))
    )
    if (leg)
      for (const d of [-1, 1])
        leg.emit(
          d * a.leg![0],
          h + Math.max(0, d * Math.cos(beat)) * gait * 0.018,
          a.leg![2],
          d * Math.sin(beat) * 0.62 * gait + (d > 0 ? scratch * (0.5 + 0.5 * Math.sin(t * 17)) : 0) + flutter * 0.6
        )
    if (flutter > 0.05)
      for (const i of [0, 1]) {
        const f = (0.4 + 0.75 * Math.sin(t * 34 + s.seed)) * flutter
        this.wings.hen[i].emit((i ? 1 : -1) * 0.055, 0.2, 0.03, 0, 0, i ? f : -f, 0.9)
      }
  }
  /** A startled beast hops and turns once. Returns how far along it is. */
  private startled(s: Soul, x: number, y: number, z: number, yaw: number, herd: number, n: number) {
    if (!this.yard || n > 99 || shy.has(s.kind)) return 0
    const { roster, clock, frameNo } = this.yard
    const fowl = s.kind in this.fowl
    const key = personKey(fowl ? Group.hen : Group.beast, kinds.indexOf(s.kind) * 1000 + herd, n)
    const height = fowl ? 0.34 : this.beast[s.kind as keyof typeof models.beasts].a.neck[0] * 1.15 * s.size
    roster.add(key, x, y, z, yaw, height, 0)
    const g = roster.guest(key)
    if (!g) return 0
    g.seen = frameNo
    const f = 1 - (g.until - clock) / (fowl ? 1.1 : 2.6)
    if (f >= 1) g.key = 0
    return f > 0 && f < 1 ? f : 0
  }
  /** Nobody stands inside another: whoever walks gives way, those at rest
   * barely budge. Works on last frame's places. */
  private jostle(h: Herd) {
    const { souls } = h,
      { dt, t } = this
    for (const s of souls) {
      if (!s.stood) continue
      const mine = this.girth(s),
        give = this.place(s.round, t + s.seed).gait ? 5 : 1.6
      let px = 0,
        pz = 0
      for (const o of souls) {
        if (o === s || !o.stood) continue
        const x = s.stood[0] - o.stood[0],
          z = s.stood[1] - o.stood[1],
          d = Math.hypot(x, z),
          deep = mine + this.girth(o) - d
        if (deep <= 0) continue
        // Two on the very same spot part along their own seeds.
        px += d > 0.01 ? (x / d) * deep : Math.sin(s.seed) * deep
        pz += d > 0.01 ? (z / d) * deep : Math.cos(s.seed) * deep
      }
      const ease = Math.exp(-dt * 0.12),
        k = Math.min(0.5, dt * give)
      let x = s.shove[0] * ease + px * k,
        z = s.shove[1] * ease + pz * k
      const far = Math.hypot(x, z),
        room = mine * 1.8
      if (far > room) {
        x *= room / far
        z *= room / far
      }
      s.shove[0] = x
      s.shove[1] = z
    }
  }
  private girth(s: Soul) {
    const legs = this.beast[s.kind as keyof typeof models.beasts]?.a.legs
    return legs ? (legs[0][2] - legs[1][2]) * 0.62 * s.size : 0.1
  }
  private herd(h: Herd, near: number, index: number) {
    const { land, t, dt } = this
    if (!h.swims && h.souls.length > 1) this.jostle(h)
    h.souls.forEach((s, n) => {
      if (h.swims) return this.paddle(s, near)
      const p = this.place(s.round, t + s.seed)
      const fowl = s.kind in this.fowl
      let { x, z, yaw, gait, walked } = p
      x += s.shove[0]
      z += s.shove[1]
      s.stood = [x, z]
      if (s.wild) {
        // Deer bolt into the wood and return once the path is quiet again.
        const hx = mix(x, s.wild[0], s.flight),
          hz = mix(z, s.wild[1], s.flight)
        const danger = this.threat(hx, hz, 4.6 + (n % 2)) ?? this.threat(hx, hz, 9, this.wolves)
        if (danger) s.fright = 9 + n
        else s.fright = Math.max(0, s.fright - dt)
        const way = dist([x, z], s.wild)
        const before = s.flight
        s.flight = clamp(s.flight + (s.fright > 0 ? (dt * 3.4) / way : (-dt * 0.42) / way))
        const running = s.flight > before,
          back = s.flight < before
        if (s.flight > 0) {
          const home = Math.atan2(x - s.wild[0], z - s.wild[1])
          yaw = running ? home + Math.PI : back ? home : home + 0.4 * n
          const moved = Math.abs(s.flight - before) > 0
          x = mix(x, s.wild[0], s.flight)
          z = mix(z, s.wild[1], s.flight)
          walked = s.flight * way
          gait = moved ? 1 : 0
          this.quadruped(s, x, land.y(x, z), z, yaw, gait, walked, 0, 0, this.close([x, z], near), running ? 1 : 0)
          return
        }
      } else if (fowl || s.kind === 'cat' || s.kind === 'sheep' || this.wolves.length) {
        // Herds bunch up and draw back before the wolves.
        const wolf = s.kind !== 'dog' && this.threat(x + s.dx, z + s.dz, 3.4, this.wolves)
        const reach = wolf ? 3.4 : s.kind === 'goose' ? 0.8 : s.kind === 'sheep' ? 1 : 0.72
        const foe =
          wolf ||
          (fowl || s.kind === 'cat' || s.kind === 'sheep' ? this.threat(x + s.dx, z + s.dz, reach) : undefined)
        const k = 1 - Math.exp(-dt * (foe ? 5 : 0.7))
        const a = foe ? Math.atan2(x + s.dx - foe[0], z + s.dz - foe[1]) : 0
        const push = foe ? (reach - foe[2]) * 1.6 : 0
        const ox = s.dx,
          oz = s.dz
        s.dx += ((foe ? s.dx + Math.sin(a) * push : 0) - s.dx) * k
        s.dz += ((foe ? s.dz + Math.cos(a) * push : 0) - s.dz) * k
        const far = Math.hypot(s.dx, s.dz),
          room = wolf ? 2.2 : 0.8
        if (far > room) {
          s.dx *= room / far
          s.dz *= room / far
        }
        const speed = Math.hypot(s.dx - ox, s.dz - oz) / Math.max(dt, 0.001)
        s.wing += (clamp(speed * 1.4 - 0.3) - s.wing) * Math.min(1, dt * 9)
        if (speed > 0.12) yaw = turn(yaw, Math.atan2(s.dx - ox, s.dz - oz), clamp(speed * 2))
        x += s.dx
        z += s.dz
        gait = Math.max(gait, clamp(speed * 4))
        walked += far * 3
      }
      const y = land.y(x, z),
        close = this.close([x, z], near)
      const f = close ? this.startled(s, x, y, z, yaw, index, n) : 0
      if (f && fowl) {
        yaw += f * 7.5
        this.bird(s, x, y + 0.62 * Math.sin(Math.PI * f), z, yaw, 0, 0, 0, close, 0, 1)
        return
      }
      if (f) {
        // Raise the head and look at whoever is asking.
        const face = Math.atan2(this.eye.x - x, this.eye.z - z)
        yaw = turn(yaw, face, smooth(clamp(f * 5)) * smooth(clamp((1 - f) * 5)))
        this.quadruped(s, x, y + 0.05 * Math.abs(Math.sin(f * 9)) * (1 - f), z, yaw, 0, 0, 0, 0, close)
        return
      }
      const busy = clamp(p.rest * 2)
      if (fowl) {
        const mood = Math.sin(t * 1.15 + s.seed * 5) + 0.45 * Math.sin(t * 2.7 + s.seed)
        const pecks = gait ? 0 : busy * smooth(clamp(mood * 2.6))
        const scratch = !gait && mood < -0.85 && s.kind !== 'goose' ? busy : 0
        this.bird(
          s,
          x,
          y,
          z,
          yaw,
          gait,
          walked,
          this.dusk ? 0 : pecks,
          close,
          scratch,
          s.kind === 'goose' ? 0 : s.wing
        )
        return
      }
      const mood = Math.sin(t * 0.21 + s.seed * 4) + 0.3 * Math.sin(t * 0.53 + s.seed)
      const hunter = s.kind === 'dog' || s.kind === 'cat'
      const lie =
        hunter || (n % 3 === 1 && s.kind !== 'pig' && s.kind !== 'goat') || this.dusk
          ? busy * smooth(clamp((p.rest - 1.4) * 0.9))
          : 0
      const grazing = gait || hunter ? 0 : busy * smooth(clamp(mood * 1.7 + 1.15)) * (1 - lie)
      this.quadruped(s, x, y, z, yaw, gait, walked, grazing, s.wild ? 0 : lie, close)
    })
  }
  private paddle(s: Soul, near: number) {
    const t = this.t
    const p = this.place(s.round, t + s.seed)
    const y = surface - 0.022 + 0.006 * Math.sin(t * 1.7 + s.seed)
    const dabble = p.gait ? 0 : smooth(clamp(Math.sin(t * 0.7 + s.seed * 3) * 3 - 1.6)) * clamp(p.rest * 2)
    this.bird(s, p.x, y, p.z, p.yaw, 0, 0, dabble, this.close([p.x, p.z], near))
    if (p.gait > 0.4) this.ripple(p.x, p.z, 0.16 + 0.05 * Math.sin(t * 5), 3)
    for (let i = 1; i <= s.lag; i++) {
      const q = this.place(s.round, t + s.seed - 0.45 - i * 0.42)
      frame(q.x + 0.02 * Math.sin(i * 5 + t), y + 0.012, q.z, q.yaw + 0.12 * Math.sin(t * 3 + i))
      this.small.duckling.emit()
    }
  }
  private ripple(x: number, z: number, r: number, sheet: number) {
    frame(x, surface + 0.006, z, 0)
    this.rings[Math.min(this.rings.length - 1, sheet)].emit(0, 0, 0, 0, 0, 0, r, 1, r)
  }
  private close(p: Point, near: number) {
    return (this.eye.x - p[0]) ** 2 + (this.eye.z - p[1]) ** 2 + (this.eye.y - this.land.y(...p)) ** 2 < near * near
  }
  private flap(part: 'crow' | 'swallow', beat: number, spread = 1) {
    const w = this.wings[part]
    w[0].emit(0, part === 'crow' ? 0.09 : 0.006, 0.015, 0, 0, -beat, spread)
    w[1].emit(0, part === 'crow' ? 0.09 : 0.006, 0.015, 0, 0, beat, spread)
  }
  private sky(state: State) {
    const { t, dt, eye, land } = this
    for (const r of this.land.pastures.rooks) {
      if (Math.hypot(r.at[0] - eye.x, r.at[1] - eye.z) > 42) continue
      const foe = this.threat(...r.at, 2)
      r.alarm = foe ? 7 + (r.seed % 5) : Math.max(0, r.alarm - dt)
      r.aloft = clamp(r.aloft + dt * (r.alarm > 0 ? 0.55 : -0.24))
      const f = smooth(r.aloft)
      const hop = Math.floor(t * 0.42 + r.seed),
        a = hash(hop, Math.floor(r.seed * 91)) * tau,
        b = hash(hop - 1, Math.floor(r.seed * 91)) * tau
      const g = clamp(((t * 0.42 + r.seed) % 1) * 5)
      const px = r.at[0] + 0.24 * mix(Math.sin(b), Math.sin(a), g),
        pz = r.at[1] + 0.24 * mix(Math.cos(b), Math.cos(a), g)
      const o = t * 0.9 + r.seed
      const x = px + Math.sin(o) * 2.7 * f,
        z = pz + Math.cos(o) * 2.7 * f
      if (f < 0.02) {
        const peck = g < 1 ? 0 : Math.max(0, Math.sin(t * 6 + r.seed)) * 0.6
        frame(x, land.y(x, z) + 0.05 + 0.07 * Math.sin(g * Math.PI), z, a, 1, peck)
        this.small.crow.emit()
        continue
      }
      frame(x, land.y(x, z) + 0.05 + f * (2.6 + (r.seed % 2)), z, o + Math.PI / 2, 1, -0.2 * (1 - f))
      this.small.flyer.emit()
      this.flap('crow', 0.12 + Math.sin(t * 11 + r.seed) * mix(0.8, 0.42, f))
    }
    const fade = (x: number, y: number, z: number, d: number) =>
      clamp((Math.hypot(eye.x - x, eye.y - y, eye.z - z) - d) / 4)
    // Jackdaws wheel around the keep and mostly glide.
    for (let i = 0; i < 5; i++) {
      const a = t * 0.17 + i * 1.31 + 0.2 * Math.sin(t * 0.1 + i),
        r = 7 + 1.9 * Math.sin(i * 2.4 + t * 0.07)
      const x = homes[0][0] + Math.sin(a) * r,
        z = homes[0][1] + Math.cos(a) * r,
        y = 9.4 + 1.2 * Math.sin(i * 1.7 + t * 0.12)
      const s = fade(x, y, z, 5)
      if (s < 0.02) continue
      frame(x, y, z, a + Math.PI / 2, 1.15 * s)
      const glide = smooth(clamp(Math.sin(t * 0.5 + i * 2) * 2 + 0.6))
      this.small.flyer.emit(0, 0, 0, 0, 0, -0.2)
      this.flap('crow', mix(Math.sin(t * 9 + i) * 0.6, 0.12, glide))
    }
    if (land.season.value === 3 || this.dusk) return
    // Swallows hunt low over the roofs in fast, tilting loops.
    const town = state.towns[0].buildings.filter(b => b && built(b))
    for (let i = 0; i < Math.min(7, 2 + town.length); i++) {
      const c = town[(i * 5) % Math.max(1, town.length)]?.at ?? homes[0]
      const w = t * 0.86 + i * 2.7
      const loop = (w: number): Vec => [
        c[0] + 4.3 * Math.sin(w) + 1.6 * Math.sin(2.3 * w + i),
        3.9 + 0.9 * Math.sin(1.7 * w + i) + 0.5 * Math.sin(3.1 * w),
        c[1] + 4.1 * Math.cos(0.83 * w) + 1.4 * Math.cos(2.1 * w + i),
      ]
      const p = loop(w),
        q = loop(w + 0.05)
      const y = p[1] + land.y(p[0], p[2])
      const s = fade(p[0], y, p[2], 2.5)
      if (s < 0.02) continue
      frame(p[0], y, p[2], Math.atan2(q[0] - p[0], q[2] - p[2]), 1.15 * s, clamp((p[1] - q[1]) * 1.4, -0.5, 0.5))
      this.small.swallow.emit()
      this.flap('swallow', Math.sin(t * 17 + i) * smooth(clamp(Math.sin(t * 1.3 + i) * 2 + 0.7)) * 0.7 + 0.14)
    }
  }
  private waters() {
    const { t, eye } = this
    if (this.land.season.value === 3) return
    this.land.pastures.ponds.forEach((pond, n) => {
      if (Math.hypot(pond.at[0] - eye.x, pond.at[1] - eye.z) > 40) return
      const slots = Math.min(5, 1 + Math.floor(pond.cells.length / 22))
      for (let i = 0; i < slots; i++) {
        const u = t / 6.4 + hash(n, i),
          k = Math.floor(u),
          age = (u - k) * 6.4
        const cell = pond.cells[Math.floor(hash(k * 7 + i, n * 13 + 5) * pond.cells.length)]
        const [x, z] = [cell[0] + hash(k, i) * 0.8 - 0.4, cell[1] + hash(i + 9, k) * 0.8 - 0.4]
        const circles = (x: number, z: number, age: number, size: number) => {
          for (let j = 0; j < 3; j++) {
            const a = age - j * 0.34
            if (a > 0 && a < 2.5) this.ripple(x, z, size * (0.05 + a * 0.3), Math.floor(a * 1.9))
          }
        }
        if (hash(k * 3 + 1, n * 5 + i) > 0.24) {
          circles(x, z, age, 0.8)
          continue
        }
        // Now and then one leaps after a fly.
        const yaw = hash(k, n) * tau,
          f = age / 0.72,
          l = 0.62
        circles(x, z, age, 0.9)
        circles(x + Math.sin(yaw) * l, z + Math.cos(yaw) * l, age - 0.72, 1.35)
        if (f >= 1) continue
        frame(
          x + Math.sin(yaw) * l * f,
          surface - 0.05 + 4 * f * (1 - f) * 0.36,
          z + Math.cos(yaw) * l * f,
          yaw,
          1.15,
          (f - 0.5) * 2.2
        )
        this.small.fish.emit(0, 0, 0, 0, Math.sin(t * 30) * 0.2)
      }
    })
  }

  /** Wolves come out of the wood along the road to a farm, feed there and
   * flee back. The rules move them once a second; the picture runs on at
   * their pace and eases towards each new step. */
  private hunt(state: State, near: number) {
    const pack = state.realm?.wild?.pack
    this.wolves = []
    if (!pack || pack.road.length < 2 || pack.count < 1) return (this.gone = undefined)
    const rate = pack.step === 'stalking' ? 0.62 : pack.step === 'fleeing' ? -1.9 : 0
    this.stalk = pack.step === 'stalking' ? 1 : 0
    if (this.gone === undefined || this.road !== pack.road) this.gone = pack.gone
    this.road = pack.road
    this.gone += rate * this.dt
    this.gone += (pack.gone + rate * 0.5 - this.gone) * (1 - Math.exp(-this.dt * 1.6))
    const { land, t } = this,
      end = pack.road.at(-1)!,
      fleeing = pack.step === 'fleeing'
    for (let i = 0; i < Math.min(pack.count, this.pack.length); i++) {
      const s = this.pack[i]
      // A loose file; the last ones hang back a little.
      const d = this.gone - i * 0.8 - (i % 2) * 0.35 + (fleeing ? 0.3 * i : 0)
      if (d < -2.2) continue
      let [x, z, heading] = along(pack.road, Math.max(0, d))
      x -= Math.sin(heading) * Math.max(0, -d)
      z -= Math.cos(heading) * Math.max(0, -d)
      const side = 0.45 * Math.sin(i * 2.3 + 1)
      x += Math.cos(heading) * side
      z -= Math.sin(heading) * side
      let yaw = fleeing ? heading + Math.PI : heading,
        gait = rate ? 1 : 0,
        grazing = 0
      if (pack.step === 'feeding') {
        // Round the kill at the end of the road, heads down.
        const a = i * 2.4 + 0.3
        x = end[0] + Math.sin(a) * 0.55
        z = end[1] + Math.cos(a) * 0.55
        yaw = a + Math.PI + 0.3 * Math.sin(t * 0.7 + i)
        grazing = 0.6 + 0.4 * Math.sin(t * 1.3 + i * 2)
      }
      this.wolves.push(x, z)
      const walked = (d + i * 3.1) * (fleeing ? -1 : 1)
      this.quadruped(s, x, land.y(x, z), z, yaw, gait, walked, grazing, 0, this.close([x, z], near), fleeing ? 1 : 0)
    }
  }
  /** A draught ox in front of a cart: the brown cow walking `walked` metres. */
  ox(x: number, y: number, z: number, yaw: number, walked: number, gait: number, near: boolean, t: number) {
    this.t = t
    if (this.skinned) this.beasts.begin(t)
    this.quadruped(draught, x, y, z, yaw, gait, walked, 0, 0, near)
  }
  update(state: State, t: number, dt: number, eye: T.Vector3, craft: number, crowd: number[], yard?: Yard) {
    this.yard = yard
    this.land.pastures.settle(state)
    this.t = t
    this.dt = Math.min(dt, 0.25)
    this.crowd = crowd
    this.eye.copy(eye)
    this.dusk = this.land.terrain.material.emissiveIntensity > 0.17
    const rich = [0.55, 0.75, 1, 1.25][craft]
    // the pack only once a quality shows it, and when the game is idle
    if (craft > 0 && !this.asked) {
      this.asked = true
      const go = () => void this.beasts.load().catch(e => console.warn('beasts', e))
      setTimeout(() => ('requestIdleCallback' in window ? requestIdleCallback(go, { timeout: 4000 }) : go()), 1800)
    }
    this.skinned = craft > 0 && this.beasts.active
    this.beasts.view = this.group.view
    this.beasts.sunlight = this.group.sunlight
    this.beasts.mirror = this.group.mirror
    this.beasts.begin(t)
    this.hunt(state, 25 * rich)
    this.land.pastures.herds.forEach((h, index) => {
      const large = !(h.souls[0].kind in this.fowl)
      const d = Math.hypot(h.at[0] - eye.x, h.at[1] - eye.z, eye.y) - h.reach
      if (d < (large ? 74 : 44) * Math.sqrt(rich)) this.herd(h, (large ? 25 : 15) * rich, index)
    })
    this.sky(state)
    this.waters()
    this.beasts.finish()
  }
}
