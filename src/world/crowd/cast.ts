import * as T from 'three'
import { type State, type Point, type Squad, between, clamp, dist, mix, type Troop, type Arm } from '../../state'
import { Kit } from '../kit'
import { actorLayer } from '../visibility'
import { Land } from '../land'
import { Dark, Cream, banner } from '../palette'
import { tau } from '../random'
import { caravan } from '../caravan'
import { cavalry, LANCE_GRIP } from '../cavalry'
import { fieldkit, rodLength } from '../equipment'
import { Fauna } from '../fauna'
import { heralds } from '../liveries'
import * as M from '../mischief'
import * as W from '../weapons'
import * as S from '../smocks'
import { marker } from '../outline'
import { Fumes } from '../fumes'
import { Humans } from '../human'
import type { Stance } from '../humanPose'
import { aim } from '../combatPose'
import { attire, weathered, type Attire } from '../humanAttire'
import { greatHelm, wreath } from '../headwear'
import { identify } from '../../folk/identity'
import { bend, bounce, gesture as pose, Roster, type Mime } from '../../folk/roster'
import { bench, dog, halo, lamp, lampGlass } from '../../folk/props'
import { smooth } from '../random'
import type { Realm } from '../../realm'
import * as K from '../sitekit'
import { Cast, Figure, Mark, Part, type Wardrobe, base, frame, matrix, roles, seat } from './parts'
import {
  type Burn,
  type Mounted,
  type Spot,
  type Tool,
  type Wain,
  type Wield,
  type V3,
  cadence,
  cargo,
  gait,
  ram,
  roller,
  staff,
} from './common'

/** The people of the valley: the one place where a figure is posed, dressed
 * and handed to the skinned people (human.ts), with the walkers and riders
 * every other scene builds on. Scenes live in the layers above. */
/** A fighter's body for the next figure: where the feet stand (x, lift, z
 * in the figure's frame) and how the hips, shoulders and trunk turn. */
export interface Body {
  feet?: [V3, V3]
  twist: number
  hips: number
  bank: number
  blood: number
  roll: number
  /** CUT bits: parts cut off */
  cut?: number
}
/** A rider in the fight (combat.ts): the sword in the hand instead of the
 * lance, how much of the lance is left, thrown back by the impact, the
 * horse up on its hind legs, at the gallop. */
export interface Saddle {
  hand?: V3
  axis?: V3
  roll?: number
  lance: number
  jolt: number
  rear: number
  gallop: boolean
}
const grasp = new T.Matrix4(),
  tilted = new T.Euler(),
  stretch = new T.Vector3()

export abstract class Crowd {
  group = new Cast()
  readonly colours = new T.Group()
  protected parts: Part[] = []
  protected kit: Record<'bow' | 'ram' | 'roller' | 'arrow' | 'spark', Part>
  protected guards: Wardrobe[]
  protected pikes: Part[]
  protected readonly eye = new T.Vector3()
  protected range = 90
  protected finery = 31
  /** From here on a figure replays its recorded pose between fresh ones;
   * nearer on the plainest grade. Squared, like `range`. */
  protected sparse = 20 ** 2
  protected form: T.BufferGeometry
  /** Side 0, side 1, then the same for chosen companies. */
  protected outlines: Mark[]
  /** The selected companies, set by the app before every update. */
  chosen: readonly number[] = []
  /** Whether the company being drawn shows through walls: chosen, at a
   * target or with enemies close. In peace the hidden men stay hidden. */
  protected alert = false
  readonly fauna: Fauna
  /** Everyone in view, because beasts shy away from people. */
  protected readonly crowd: number[] = []
  protected shields: Part[]
  protected loads: Part[]
  protected goods: Part[]
  protected craft: Record<
    | 'saw'
    | 'paddle'
    | 'jug'
    | 'cup'
    | 'knife'
    | 'crook'
    | 'scraper'
    | 'yarn'
    | 'horse'
    | 'vat'
    | 'beam'
    | 'skeins'
    | 'bowl'
    | 'spoon'
    | 'empty'
    | 'ladle'
    | 'loaf'
    | 'table',
    Part
  >
  /** Townsfolk in the clothes the person card gives them. */
  protected readonly townsfolk: Wardrobe = { role: 'citizen' }
  /** The same at work: helpers, the merchant, the new trades. */
  protected readonly workwear: Wardrobe = { role: 'citizen' }
  protected coats = false
  protected shadow: Part
  protected readonly shade: T.MeshBasicMaterial
  protected readonly poses = new Map<
    number,
    {
      at: Point
      yaw: number
      walk: number
      couch: number
      men: number
      routed: boolean
      /** riders: the tick their charge struck home, and whether it was full */
      impact?: number
      charged?: boolean
    }
  >()
  protected readonly mounts: Mounted[] = []
  protected gear: Record<keyof ReturnType<typeof fieldkit>, Part>
  protected readonly carriages = new Map<number, { at: Point; yaw: number; distance: number }>()
  protected ceremony?: {
    pair: Wardrobe[]
    knights: Wardrobe[]
    sword: Part
    rose: Part
    wreaths: Part[]
    helms: Part[]
  }
  protected hitch?: Record<keyof ReturnType<typeof caravan>, Part>
  protected pilgrims?: { folk: Wardrobe[]; staff: Part }
  protected party?: { at: Point; yaw: number; id: number }
  protected wander: { path: Point[]; distance: number; speed: number; offset: number }[] = []
  protected lastPaths = ''
  protected lastSnapshot?: State
  protected steps: Point[][][] = []
  readonly roster = new Roster()
  /** Seconds on the painter's clock. It also runs while the game is paused. */
  clock = 0
  night = 0
  /** Rain from the sky painter (`air.rain`), 0 to 1. */
  rain = 0
  /** Where the court linden stands, and the queue before the castle kitchen. */
  linden: Point | null = null
  breadline: readonly Point[] = []
  /** How much people shelter: rain, or snow by the rules. */
  protected wet = 0
  /** Too wet, too cold or too dark to sit outside. */
  protected indoors = false
  /** The tavern is open while everybody drinks inside. */
  protected tapping = false
  cheering = 0
  hovered = 0
  speaker = 0
  frameNo = 0
  /** Blood in the picture, from the settings: off, no stains on anybody. */
  blood = true
  protected span = 0
  protected pulse = 0
  protected lastTick = 0
  protected poseClock = 0
  protected readonly figures = new Map<number, Figure>()
  /** Whether `who`, this far from the eye (squared), will only have his
   * recorded pose played again this frame; then it need not be worked out. */
  protected replays(who: number, d2: number) {
    if (d2 < this.sparse * 1.2 || who === this.humans.focus) return false
    const sample = this.figures.get(who)
    if (!sample?.valid || sample.frame !== this.frameNo - 1) return false
    const rate = d2 < 32 ** 2 ? 20 : d2 < 48 ** 2 ? 10 : 6
    return sample.phase === Math.floor(this.poseClock * rate + ((who * 17) % 31) / 31)
  }
  /** the recorded poses of the fallen lying still, by their number */
  protected readonly lying = new Map<number, Figure>()
  // What the next figure is about to be. Cleared again by every draw.
  protected who = 0
  /** the number of somebody lying still: his last pose is played again */
  protected still = 0
  /** fresh poses a second for him while he still stirs; none once he lies still */
  protected lull = 0
  protected small = false
  protected seated = false
  /** How much higher the seat is than a common bench. */
  protected high = 0
  protected lit = false
  protected mime?: Mime
  protected readonly elders: Wardrobe[] = [{ role: 'elder' }, { role: 'elder' }]
  protected readonly vogt: Wardrobe = { role: 'vogt', coat: 0x5a2a5c }
  protected props: { bench: Part; lamp: Part; glass: Part; dog: Part; tail: Part; paw: Part }
  protected glow: ReturnType<typeof halo>
  protected flame = new T.MeshBasicMaterial({ color: new T.Color(2.3, 1.2, 0.36) })
  protected marks: T.Mesh[]
  protected spots: Spot[] = []
  protected asleep = new Uint8Array(32)
  protected make: (k: Kit, max?: number) => Part
  protected readonly outfits = new Map<string, Wardrobe>()
  protected readonly dyed = new Map<string, Part>()
  readonly fumes: Fumes
  /** Skinned people from scripts/people: everybody. Until they are loaded
   * the valley shows nobody rather than somebody else. */
  readonly humans: Humans
  protected rec?: Stance
  protected humansAsked = false
  /** Attire by person, and the same against rain and cold by person * 4 + weather. */
  protected readonly folk = new Map<number, Attire>()
  protected readonly dressed = new Map<number, Attire>()
  protected card?: Parameters<typeof identify>[2]
  protected war: Record<string, Part>
  /** The models of the houses, by town * 1000 + site, for roofs on fire. */
  readonly roofs = new Map<number, T.Object3D>()
  protected readonly seat: Point = [0, 0]
  protected readonly burns = new Map<number, Burn>()
  protected readonly wains = new Map<number, Wain>()
  protected wain: { id: number; at: Point; yaw: number; tell: boolean; opened: number } | null = null
  protected train: { at: Point; yaw: number; walked: number; speed: number } | null = null
  protected readonly glows = new Float32Array(48)
  protected glowCount = 0
  protected herald = 0
  protected readonly seen = new Map<string, number>()
  protected readonly pours = new Map<string, number>()
  protected chips: { x: number; y: number; z: number; vx: number; vy: number; vz: number; born: number }[] = []
  protected masters: Wardrobe[] = []
  protected wield?: Wield
  protected body?: Body
  protected crouch = 0
  protected stoop = 0
  /** Feet on boards or a ladder at this height instead of the ground, for the next figure only. */
  protected perch = NaN
  /** Rungs climbed: both feet on the ladder, lifted in turn. Negative on the ground. */
  protected climbing = -1
  protected tools?: Record<'hammer' | 'mallet' | 'trowel' | 'peg' | 'block' | 'beam' | 'shingles' | 'mortar', Part>
  /** Head raised (positive) or lowered for the next figure only. */
  protected gaze = 0
  protected fall = 0
  /** On the head of the next figure: a captain's feather, a wreath, a crest. */
  protected crest?: Part
  /** The fallen: where the blow came from and where it struck (0 head, 1
   * arm, 2 trunk, 3 leg) decide how they go down. */
  protected fallen: {
    at: Point
    yaw: number
    born: number
    u: Squad
    l: number
    n: number
    from: Point
    aim: number
    side: number
    /** what struck him down, what it took off */
    arm?: Arm
    by?: Troop
    cut?: number
    /** the pool under him has been laid */
    pooled?: boolean
    /** where his stumps were when he was last posed */
    ends?: T.Vector3[]
  }[] = []
  protected dropped: { at: Point; yaw: number; born: number; l: number }[] = []
  protected camps = new Map<
    string,
    {
      fires: Point[]
      tents: { at: Point; yaw: number }[]
      carts: { at: Point; yaw: number }[]
      heart: Point
      yaw: number
    }
  >()

  constructor(
    protected land: Land,
    mat: T.Material,
    plume: T.Texture,
    protected envoyTicks: number
  ) {
    const make = (k: Kit, max?: number) => {
      const part = new Part(this.group, k.geometry(), mat, max)
      this.parts.push(part)
      return part
    }
    this.make = make
    this.humans = new Humans(this.group)
    this.fumes = new Fumes(plume)
    this.group.add(this.fumes)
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
    const [body, tail, paw] = dog()
    this.props = {
      bench: make(bench(), 24),
      lamp: make(lamp(), 16),
      glass: new Part(this.group, lampGlass().geometry(), this.flame, 16),
      dog: make(body, 4),
      tail: make(tail, 4),
      paw: make(paw, 16),
    }
    this.parts.push(this.props.glass)
    const glow = halo()
    this.marks = [0, 1].map(() => {
      const m = new T.Mesh(glow.ring, glow.gold)
      m.layers.set(actorLayer)
      m.visible = false
      this.group.add(m)
      return m
    })
    this.glow = glow
    if (land.march) {
      const rose = new Kit()
      rose.tri([-0.048, 0, 0.01], [0.057, -0.039, 0.02], [0, 0.076, 0], 0xf76f75)
      rose.tri([-0.012, 0.067, 0], [0.073, 0.022, 0.051], [0.038, 0.009, 0], 0xffcac1)
      const knights = [0x703778, 0xc17b20]
      this.ceremony = {
        pair: [
          { role: 'bride', female: true },
          { role: 'groom', coat: 0x1d4b77 },
        ],
        knights: knights.map(coat => ({ role: 'champion', coat, armoured: true })),
        sword: make(W.sword(), 2),
        rose: make(rose, 56),
        wreaths: [make(wreath(true), 1), make(wreath(false), 1)],
        helms: knights.map((c, i) => make(greatHelm(c, knights[1 - i]), 1)),
      }
      this.pilgrims = {
        folk: [0x815439, 0x446982, 0x6a764a].map((coat, i) => ({ role: 'pilgrim', coat, female: i === 1 })),
        staff: make(staff(), 3),
      }
      this.hitch = Object.fromEntries(
        Object.entries(caravan()).map(([k, part]) => [k, make(part, 12)])
      ) as NonNullable<typeof this.hitch>
    }
    this.guards = [0, 1].map(s => ({ role: 'guard', coat: banner(s), armoured: true, ink: s }))
    this.pikes = [0, 1].map(s => make(W.pike(s)))
    // Each company also goes into the outline mask, as one plain figure
    // per soldier. Only its hidden part gets a thin line (outline.ts).
    this.group.add(this.colours)
    const shape = new Kit()
    shape.cylinder(0, 0.348, 0, 0.129, 0.135, 0.355, Cream, 8)
    shape.blob(0, 0.87, 0, 0.093, 0.119, 0.1, Cream)
    for (const s of [-1, 1]) {
      shape.cylinder(s * 0.061, 0.05, 0, 0.046, 0.054, 0.336, Cream, 7)
      shape.cylinder(s * 0.151, 0.419, 0, 0.038, 0.049, 0.297, Cream, 7)
    }
    this.form = shape.geometry()
    this.outlines = [0, 1, 2, 3].map(i => new Mark(this.colours, this.group, this.form, marker(i % 2, i > 1)))
    this.shields = [0, 1].map(s => make(W.shield(s), 42))
    this.loads = [0, 1, 2, 3, 4, 5, 6].map(i => make(cargo(i), 75))
    this.goods = Array.from({ length: S.loads }, (_, i) => make(S.load(S.Load.Boards + i), 40))
    this.craft = {
      saw: make(S.saw(), 8),
      paddle: make(S.paddle(), 8),
      jug: make(S.jug(), 32),
      cup: make(S.jug(true), 32),
      knife: make(S.knife(), 8),
      crook: make(S.crook(), 8),
      scraper: make(S.scraper(), 8),
      yarn: make(S.yarn(), 8),
      horse: make(S.bench('horse'), 8),
      vat: make(S.bench('vat'), 8),
      beam: make(S.bench('beam'), 8),
      skeins: make(S.bench('skeins'), 8),
      bowl: make(S.bowl(), 16),
      spoon: make(S.spoon(), 4),
      empty: make(S.bowl(false), 16),
      ladle: make(S.ladle(), 4),
      loaf: make(S.loaf(), 12),
      table: make(S.breadTable(), 2),
    }
    this.tools = {
      hammer: make(K.hammer(), 16),
      mallet: make(K.mallet(), 8),
      trowel: make(K.trowel(), 16),
      peg: make(K.peg(), 8),
      block: make(K.block(), 16),
      beam: make(K.beam(), 16),
      shingles: make(K.shingles(), 16),
      mortar: make(K.mortar(), 16),
    }
    const arrow = new Kit()
    arrow.box(0, 0, 0, 0.028, 0.028, 0.776, Dark)
    arrow.box(0, 0, -0.334, 0.071, 0.036, 0.107, Cream)
    this.fauna = new Fauna(land, this.group, this.parts, mat, this.shadow)
    const spark = new Kit()
    spark.blob(0, 0, 0, 0.03, 0.063, 0.038, 0xffce61)
    this.kit = {
      bow: make(W.longbow()),
      ram: make(ram(), 20),
      roller: make(roller(), 16),
      arrow: make(arrow),
      spark: make(spark, 180),
    }
    const { kettle, bracket } = W.cauldron()
    const { cart, wheel: rim, block } = W.barrow()
    const goods = W.goods()
    const marks = W.badges()
    const chip = new Kit()
    chip.box(0, 0, 0, 0.05, 0.03, 0.04, 0x8a7a66)
    this.war = {
      stave: make(W.longbow(false), 24),
      shaft: make(W.shaft(), 96),
      sword: make(W.sword(), 24),
      gory: make(W.sword(true), 24),
      buckler: make(W.buckler(), 24),
      crossbow: make(W.crossbow(), 24),
      cord: make(W.cord(), 48),
      bolt: make(W.bolt(), 16),
      ball: make(W.ball(), 8),
      truck: make(W.truck(), 16),
      rammer: make(W.rammer(), 4),
      linstock: make(W.linstock(), 4),
      kettle: make(kettle, 4),
      bracket: make(bracket, 4),
      fire: make(W.campfire(), 4),
      log: make(W.log(), 24),
      pour: make(W.pour(), 4),
      chip: make(chip, 64),
      cart: make(cart, 8),
      block: make(block, 8),
      rim: make(rim, 16),
      pace: make(marks.pace, 8),
      blade: make(marks.blade, 8),
      wall: make(marks.wall, 8),
      ...Object.fromEntries(Object.entries(goods).map(([k, g]) => [k, make(g, 24)])),
    }
    const sacks = M.loot(),
      barrels = M.casks(),
      tied = M.stump()
    Object.assign(this.war, {
      torch: make(M.torch(), 8),
      empty: make(sacks.empty, 8),
      full: make(sacks.full, 8),
      shut: make(barrels.shut, 12),
      unshut: make(barrels.open, 12),
      lid: make(barrels.lid, 12),
      peek: make(barrels.peek, 2),
      rule: make(M.rule(), 2),
      stump: make(tied.stump, 2),
      bonds: make(tied.bonds, 2),
      pail: make(M.pail(), 16),
      rafters: make(M.rafters(), 4),
      sausages: make(M.sausages(), 2),
    })
  }
  /** Upload shared geometry on the loading stage. Keep all live instance
   * buffers untouched and clip these temporary meshes before rasterization. */
  primeInfantry(stage: T.Scene, depth: T.Material) {
    const parts = [...this.pikes, ...this.shields]
    for (const geometry of [this.form, ...parts.map(p => p.mesh.geometry)]) {
      const mesh = new T.Mesh(geometry, depth)
      mesh.frustumCulled = false
      mesh.position.y = -20
      stage.add(mesh)
    }
  }
  /** How many soldiers went into the outline mask this frame. */
  get outlined() {
    let n = 0
    for (const m of this.outlines) n += m.mesh.count
    return n
  }
  /** Lamplight that moves: where, and how wide it falls. */
  protected readonly torches: [number, number, number][] = []
  protected pool(x: number, z: number, size: number) {
    this.torches.push([x, z, size])
  }
  /** The ground takes the nearest of them into its own paint. */
  protected shine() {
    const { torches: lit, eye } = this,
      { pools } = this.land
    const far = ([x, z]: [number, number, number]) => (x - eye.x) ** 2 + (z - eye.z) ** 2
    if (lit.length > pools.value.length) lit.sort((a, b) => far(a) - far(b))
    pools.value.forEach((p, i) => {
      const l = lit[i]
      if (l) p.set(l[0], l[1], 4 / l[2] ** 2)
      else p.set(0, 0, 0)
    })
    lit.length = 0
  }
  /** A company's soldier into the outline mask, in the current frame. */
  protected outline(u: Squad, clothes: Wardrobe) {
    if (clothes.ink !== undefined && this.alert)
      this.outlines[clothes.ink + (this.chosen.includes(u.id) ? 2 : 0)].emit()
  }
  /** Things in a lord's colours, made the first time they are needed. */
  protected dye(key: string, kit: () => Kit, max = 16) {
    let part = this.dyed.get(key)
    if (!part) this.dyed.set(key, (part = this.make(kit(), max)))
    return part
  }
  /** The clothes of a company, by its kind and its lord. */
  protected outfit(kind: Troop, l: number, marked = true): Wardrobe {
    const plain = kind === 'spear' || kind === 'bow' || kind === 'ram' || kind === 'rider'
    if (plain && l < 2) return this.guards[l]
    const key = kind + ':' + l + (marked ? '' : '~')
    let w = this.outfits.get(key)
    if (w) return w
    const h = heralds[l]
    // robbers and gunners in their own clothes, crossbowmen in a jack
    const civil = (plain && h.ragged) || kind === 'gun'
    w = {
      role: 'guard',
      coat: h.coat,
      armoured: !civil && kind !== 'crossbow',
      // Nobody has noticed the night visitors yet: no outline through walls.
      ink: marked ? (l > 0 ? 1 : 0) : undefined,
    }
    this.outfits.set(key, w)
    return w
  }
  /** A hand to its grip, in the frame of the leaning body. */
  protected reach(d: number, x: number, y: number, z: number) {
    this.rec?.hand(d, x, y, z)
  }
  protected plant(d: number, stride: number, lift: number, drop: number, slant: number, pitch: number) {
    const z = d * stride
    this.rec?.foot(d, d * 0.061, 0.047 + lift + drop + slant, z, -z * lift * 21 + pitch, lift)
  }
  protected draw(
    p: Point,
    yaw: number,
    t: number,
    pace: number,
    n: number,
    soldier?: Squad,
    load?: number,
    strike = 0,
    costume?: Wardrobe,
    size = 1,
    gesture = 0,
    tool?: Tool,
    travelled?: number,
    infantry = false
  ) {
    const {
      who,
      small,
      seated,
      high,
      lit,
      wield,
      body,
      crouch,
      stoop,
      fall,
      crest,
      gaze,
      perch,
      climbing,
      still,
      lull,
    } = this
    let mime = this.mime,
      since = 9
    this.who = this.still = this.lull = 0
    this.small = this.seated = this.lit = false
    this.mime = this.wield = this.crest = this.body = undefined
    this.crouch = this.stoop = this.fall = this.gaze = this.high = 0
    this.perch = NaN
    this.climbing = -1
    const perched = !Number.isNaN(perch)
    const guest = who && this.roster.guests.length ? this.roster.guest(who) : undefined
    if (guest) {
      guest.seen = this.frameNo
      const talking = this.clock < guest.until
      if (guest.busy || seated) {
        guest.x = p[0]
        guest.z = p[1]
        guest.yaw = yaw
      } else guest.remember(p[0], p[1])
      if (talking) {
        if (!guest.busy && !seated) guest.stand(this.eye.x, this.eye.z, this.span)
        mime = guest.mime
        since = this.clock - guest.since
        if (!guest.busy) t = this.clock
        if (tool !== 'staff') tool = undefined
      } else if (guest.busy || seated || guest.hurry(p[0], p[1], yaw, Math.max(this.span, this.pulse))) guest.key = 0
      if (guest.key && !guest.busy && !seated) {
        p = [guest.x, guest.z]
        yaw = guest.yaw
        pace = guest.pace
        travelled = guest.walked
      }
    }
    const y = perched ? perch : soldier?.entrance ? this.land.soldierY(soldier) : this.land.walk(p[0], p[1])
    const distance = (this.eye.x - p[0]) ** 2 + (this.eye.z - p[1]) ** 2 + (this.eye.y - y - 0.53) ** 2
    if (distance > this.range) return
    this.crowd.push(p[0], p[1])
    const scale = size * (small ? 0.64 : 1) * (soldier ? 1.071 + 0.021 * (n % 3) : 0.923 + 0.029 * (n % 4))
    // Nobody until the people are loaded, never somebody else instead.
    if (!this.humans.active) return
    if (who) this.roster.add(who, p[0], y, p[1], yaw, scale * (seated ? 0.79 : small ? 1.06 : 1), n)
    // Keep selection and avoidance live. Cull before choosing attire,
    // solving limbs or building even the shadow disc. A wield callback
    // may also emit particles at a distant fire and must still run.
    if ((!wield || infantry) && !lit && !tool) {
      if (!this.group.figure(p[0], y + 0.55, p[1], 3.5 * Math.max(1, scale))) return
    }
    if (!mime && !soldier && this.clock < this.cheering && !seated && load === undefined && !tool) {
      mime = 'cheer'
      t = this.clock + n * 0.37
    }
    const clothes = costume ?? (soldier ? this.guards[soldier.side] : this.townsfolk)
    const tourney = clothes.role === 'champion'
    const guard = clothes.armoured ?? (!!soldier || tourney)
    const rec = this.humane(who, n, clothes, soldier, small)
    const dress = rec.attire!
    const headwear = crest ?? this.headwear(clothes)
    let sample: Figure | undefined
    if (
      still ||
      (distance >= this.sparse && who && who !== this.humans.focus && !guest && !fall && !lit && (!wield || infantry))
    ) {
      const book = still ? this.lying : this.figures,
        key = still || who
      sample = book.get(key)
      if (!sample) book.set(key, (sample = new Figure()))
      // Fast beats, tools and weapon swings retain the higher rate. At rest
      // breathing and gestures need fewer fresh poses than a running gait,
      // and far off, a few pixels high, a step needs fewer than near by.
      const rate =
        soldier || tool || pace > 0
          ? distance < 32 ** 2
            ? 20
            : distance < 48 ** 2
              ? 10
              : 6
          : distance < 32 ** 2
            ? 10
            : distance < 48 ** 2
              ? 6
              : 4
      const phase = still
        ? Math.floor(this.poseClock * lull)
        : Math.floor(this.poseClock * rate + ((who * 17) % 31) / 31)
      const far = distance > this.finery
      const flags = soldier ? (soldier.mail ? 1 : 0) | (soldier.shield ? 2 : 0) | (soldier.routed ? 4 : 0) : 0
      const previous = sample.frame
      sample.frame = this.frameNo
      if (
        sample.valid &&
        previous === this.frameNo - 1 &&
        sample.phase === phase &&
        sample.scale === scale &&
        sample.clothes === clothes &&
        sample.dress === dress &&
        sample.load === load &&
        sample.tool === tool &&
        sample.seated === seated &&
        sample.far === far &&
        sample.flags === flags
      ) {
        sample.play(p[0], y + high, p[1], yaw)
        if (soldier) {
          frame(p[0], y - sample.drop * scale, p[1], yaw, scale)
          this.outline(soldier, clothes)
        }
        rec.x = p[0]
        rec.y = y + high
        rec.z = p[1]
        rec.scale = scale
        this.humans.commit(this.eye, sample)
        this.group.endFigure()
        return
      }
      sample.valid = false
      sample.phase = phase
      sample.x = p[0]
      sample.y = y
      sample.z = p[1]
      sample.yaw = yaw
      sample.scale = scale
      sample.clothes = clothes
      sample.dress = dress
      sample.load = load
      sample.tool = tool
      sample.seated = seated
      sample.far = far
      sample.flags = flags
      sample.count = 0
      this.group.recording = sample
    }
    const breathing = Math.sin(t * 2.9 + n * 1.72)
    // In rain and storm people hurry: shorter, quicker steps, head down.
    const hurry = this.wet > 0.35 && !soldier && !seated && pace > 0.3 && clothes.role !== 'guard' ? 1 : 0
    // a skirt or a gown to the ankles takes shorter steps
    const reach = (dress.female || dress.gown ? 0.142 : 0.174) * (1 - 0.24 * hurry)
    const phase = (travelled === undefined ? t * 9.85 : (travelled * tau) / (4 * reach * scale)) + n * 2.7
    const step = Math.sin(phase),
      lift = Math.cos(phase)
    const stride = reach * pace * (Math.asin(step) * 0.525 + step * 0.175)
    const drop = 1.169 * stride * stride + crouch
    const swing = tool ? Math.max(0, Math.sin(t * 4.8 + n)) ** 0.45 : 0
    this.rec = rec
    if (sample) sample.drop = drop
    frame(p[0], y + 0.034, p[1], yaw)
    this.shadow.emit(0, 0, 0, 0, 0, 0, 0.607, 0.6, 0.495)
    const hop = mime ? bounce(mime, t) : 0
    const sink = seated ? this.humans.sink(dress.female) : 0
    const roll = body?.roll ?? 0
    frame(
      p[0],
      y + high + (hop - drop - sink) * scale + (fall + Math.abs(roll)) * 0.06,
      p[1],
      yaw,
      scale,
      -fall,
      roll
    )
    Object.assign(rec, { x: p[0], y: y + high, z: p[1], yaw, scale, fall, hop, look: n, seated, distance, roll })
    if (body)
      Object.assign(rec, {
        twist: body.twist,
        hips: body.hips,
        bank: body.bank,
        blood: body.blood,
        cut: body.cut ?? 0,
      })
    if (soldier) this.outline(soldier, clothes)
    if (lit) {
      this.pool(p[0], p[1], 3.4)
      this.props.lamp.emit(-0.183, 0.4, 0.08)
      this.props.glass.emit(-0.183, 0.4, 0.08)
    }
    const walking = Math.min(1, pace)
    if (seated) {
      // the feet on the ground before the seat, which may slope away
      const ahead = this.land.walk(p[0] + Math.sin(yaw) * 0.231 * scale, p[1] + Math.cos(yaw) * 0.231 * scale)
      const floor = clamp((ahead - y - high) / scale, -0.3, 0.1)
      for (const d of [1, -1]) rec.foot(d, 0.085 * d, 0.047 + drop + floor, 0.231, 0, 0)
    } else if (climbing >= 0)
      // On the rungs: both feet ahead, lifted one after the other.
      for (const d of [1, -1])
        this.plant(d, d * 0.085, 0.1 * (0.5 + 0.5 * Math.sin(climbing * Math.PI + (d > 0 ? 0 : Math.PI))), drop, 0, 0)
    else if (body?.feet && walking < 0.05)
      // A fighter's feet stand where the fight put them, on the ground below.
      for (const d of [1, -1]) {
        const [fx, up, fz] = body.feet[d > 0 ? 0 : 1]
        let slant = 0
        if (distance < 22 * 22) {
          const c = Math.cos(yaw),
            s = Math.sin(yaw)
          const height = this.land.walk(p[0] + scale * (fx * c + fz * s), p[1] + scale * (fz * c - fx * s))
          slant = clamp((height - y) / scale, -0.081, 0.086)
        }
        rec.foot(d, fx, 0.047 + up + drop + slant, fz, -fz * up * 12, up)
      }
    else
      for (const d of [1, -1]) {
        const up = 0.069 * walking * Math.max(0, d * lift) ** 1.39
        let slant = 0,
          pitch = 0
        if (!soldier?.entrance && !perched && distance < 22 * 22) {
          const x = p[0] + scale * d * (0.061 * Math.cos(yaw) + stride * Math.sin(yaw))
          const z = p[1] + scale * d * (stride * Math.cos(yaw) - 0.061 * Math.sin(yaw))
          const height = this.land.walk(x, z)
          slant = clamp((height - y) / scale, -0.081, 0.086)
          if (distance < 185) {
            const tip = this.land.walk(x + 0.107 * Math.sin(yaw), z + 0.107 * Math.cos(yaw))
            pitch = clamp(Math.atan2(height - tip, 0.107), -0.54, 0.54)
          }
        }
        this.plant(d, stride, up, drop, slant, pitch)
      }
    const settle = mime ? smooth(clamp(since / 0.3)) : 0
    const lean =
      (mime ? bend(mime, since, t) * settle : 0) +
      (load === undefined
        ? strike * 0.124 +
          (tool === 'sickle'
            ? 0.244 + 0.395 * (1 - swing)
            : tool && tool !== 'staff' && tool !== 'rod'
              ? 0.118 * (1 - swing)
              : 0.039 * walking)
        : load === 12 || load === 13 || load === S.Load.Cloth
          ? 0.013
          : load === S.Load.Boards || load === S.Load.Wool || load === S.Load.Leather
            ? 0.06
            : 0.119) +
      stoop +
      0.085 * hurry
    const sway = 0.036 * walking * step + 0.011 * breathing
    const waist = 0.458
    if (load === 12 || load === 13) {
      // The hand cart rolls on the ground, ahead of the leaning body.
      this.war.cart.emit(0, drop, 0, -lean * 0.4)
      if (load === 12) this.war.block.emit(0, drop, 0, -lean * 0.4)
      for (const s of [-1, 1])
        this.war.rim.emit(s * 0.31, 0.2 + drop, 0.62, (travelled ?? t) / 0.2, s < 0 ? Math.PI : 0)
    }
    base.matrix.multiply(matrix.makeTranslation(0, waist, 0))
    base.matrix.multiply(matrix.makeRotationX(lean))
    base.matrix.multiply(matrix.makeRotationZ(sway))
    base.matrix.multiply(matrix.makeTranslation(0, -waist, 0))
    if (soldier?.kind === 'bow') this.gear.quiver.emit()
    const look = 0.146 * Math.sin(t * 0.86 + n * 4.708) + 0.049 * Math.sin(t * 1.24 + n)
    const nod =
        0.041 * breathing - 0.74 * lean + (tool ? 0.126 : 0) + (mime ? 0.055 * Math.sin(t * 7.1) * settle : 0) - gaze,
      turn = look * (guard ? 0.79 : 1) * (1 - 0.7 * settle),
      tip = -sway * 0.46 + (mime === 'think' ? 0.13 * settle : 0)
    Object.assign(rec, { nod, turn, tip, lean, sway, breathing, drop, walking })
    if (load !== undefined && load !== 12 && load !== 13) this.burden(load).emit()
    // Whoever carries a weapon or a tool talks with the other hand.
    const free = tool || soldier || lit ? -1 : 1
    const hands = wield?.(strike, breathing, step * pace, lean, drop, distance > this.finery)
    for (const d of [1, -1]) {
      const advance = step * pace
      let x = d * 0.173,
        y = 0.388 + 0.024 * advance * advance,
        z = 0.041 - d * 0.118 * advance
      const x0 = x,
        y0 = y,
        z0 = z
      const held = hands?.[d === 1 ? 0 : 1]
      if (held) [x, y, z] = held
      else if (hands) {
        // The other hand is free.
      } else if (d === 1) {
        if (tool === 'plan' || tool === 'measure') {
          x = 0.17
          y = tool === 'plan' ? 0.5 + 0.02 * breathing : 0.47
          z = tool === 'plan' ? 0.2 : 0.16
          if (tool === 'plan') this.war.plan.emit(x - 0.05, y + 0.01, z + 0.02, 0.2, 0, 1.4)
          else this.war.rod.emit(x, y + 0.02, z + 0.02, 0.05 + 0.02 * breathing, 0, -0.06)
        } else if (tool === 'staff') {
          x = 0.193
          y = 0.548 + 0.025 * lift
          z = 0.218 - stride * 0.31
        } else if (tool === 'rod') {
          // Every now and then the angler strikes and lifts the line.
          const bite = Math.max(0, Math.sin(t * 0.46 + n)) ** 24
          const tilt = 1.02 - 0.42 * bite + 0.024 * breathing
          x = 0.118
          y = 0.482 + 0.05 * bite
          z = 0.236
          this.gear.rod.emit(x, y, z, tilt)
          const reach = y + rodLength * Math.cos(tilt)
          this.gear.line.emit(
            x,
            reach,
            z + rodLength * Math.sin(tilt),
            0.03 * breathing,
            0,
            0,
            1,
            reach + 0.38 - 0.35 * bite
          )
        } else if (tool === 'sickle') {
          x = 0.122 + 0.136 * Math.sin(t * 4.8 + n)
          y = 0.363 + 0.114 * swing
          z = 0.188 + 0.086 * swing
          this.gear.sickle.emit(x, y, z, 1.97 - 0.84 * swing, -0.59 + 0.47 * Math.sin(t * 4.8 + n), 0.33)
        } else if (tool) {
          x = 0.175
          y = 0.487 + 0.327 * swing
          z = 0.216 + 0.041 * swing
          this.gear[tool].emit(x, y, z, 1.94 - swing * 2.33)
        } else if (soldier?.kind === 'spear') {
          x = 0.186
          y = 0.563 + 0.051 * strike + 0.012 * breathing
          z = 0.189 + 0.102 * strike - 0.024 * advance
          this.pikeOf(this.herald).emit(
            x,
            y,
            z,
            0.082 + strike * 1.282 + 0.038 * advance + 0.011 * breathing,
            0,
            -0.029
          )
        } else if (tourney) {
          const lunge = clamp((gesture - 0.52) / 0.89)
          x = 0.182
          y = 0.514 + 0.175 * lunge
          z = 0.216 + 0.109 * lunge
          this.ceremony!.sword.emit(x, y, z, 0.28 + lunge * 1.415, 0, 0.096)
        }
      } else if (tool === 'rod') {
        x = 0.052
        y = 0.446
        z = 0.198
      } else if ((soldier?.shield && !soldier.routed) || tourney) {
        x = -0.136
        y = 0.565 + 0.019 * breathing + 0.061 * strike
        z = 0.179 + 0.039 * strike
        this.shieldOf(soldier ? this.herald : n % 2).emit(
          x - 0.004,
          y,
          z + 0.043,
          0.042 + strike * 0.138,
          -0.264 + 0.066 * advance,
          -0.063
        )
      }
      // a hand sent somewhere by a tool, weapon or shield grips
      const grip = x !== x0 || y !== y0 || z !== z0
      if (gesture > 0 && !tourney) {
        x = d * (0.191 + 0.081 * Math.sin(gesture))
        z = (costume ? 0.28 : 0.242) * Math.sin(gesture)
        y = 0.717 - 0.274 * Math.cos(gesture * 1.24)
      } else if (load === 4 || load === 6) {
        x = 0.096 * d
        y = 0.605
        z = 0.092
      } else if (load === 12 || load === 13) {
        x = 0.19 * d
        y = 0.44 + drop
        z = 0.07
      } else if (load === 8 || load === 10 || load === 11) {
        if (d === 1) {
          x = 0.16
          y = 0.7
          z = 0.06
        }
      } else if (load === S.Load.Boards || load === S.Load.Wool || load === S.Load.Leather) {
        if (d === 1) {
          x = 0.15
          y = 0.75
          z = load === S.Load.Boards ? 0.08 : -0.02
        }
      } else if (load === S.Load.Cloth) {
        x = 0.17 * d
        y = 0.5
        z = 0.2
      } else if (soldier?.kind === 'ram') {
        x = 0.168 * d
        y = 0.438
        z = 0.187
      }
      if (mime && !hands && !(d !== free && (tool || soldier || tourney)) && !(d < 0 && soldier?.shield)) {
        const h = pose(mime, d, d === free, t)
        x = mix(x, h.x, settle)
        y = mix(y, h.y, settle)
        z = mix(z, h.z, settle)
      }
      rec.held[d > 0 ? 0 : 1] = !!(held || load !== undefined || (d === 1 && (tool || lit)) || grip)
      this.reach(d, x, y, z)
    }
    if (this.humans.commit(this.eye, sample)) {
      if (headwear) headwear.attach(this.humans.crown)
      // the staff in the closed hand, wherever the arm could reach
      if (tool === 'staff') {
        grasp.makeRotationFromEuler(tilted.set(-0.112 + stride * 0.61, yaw, 0, 'YXZ'))
        grasp.scale(stretch.set(0.91 * scale, 1.08 * scale, 0.91 * scale)).setPosition(this.humans.fists[0])
        this.pilgrims!.staff.attach(grasp)
      }
    }
    this.group.endFigure()
    this.rec = undefined
  }
  /** A wreath for the bridal pair, a great helm for the knights at the tourney. */
  protected headwear(w: Wardrobe) {
    const c = this.ceremony
    if (!c) return undefined
    if (w.role === 'bride') return c.wreaths[0]
    if (w.role === 'groom') return c.wreaths[1]
    if (w.role === 'champion') return c.helms[c.knights.indexOf(w)]
    return undefined
  }
  /** The skinned person for this figure, in the attire the person card, the
   * company's livery or the costume gives them, and dressed for the weather. */
  protected humane(who: number, n: number, clothes: Wardrobe, soldier?: Squad, small = false) {
    // soldiers by livery and place in the company, not by the townsfolk's key
    const id = soldier ? -100000 - this.herald * 1000 - n : who || -1e6 - roles.indexOf(clothes.role) * 1e5 - n
    let dress = this.folk.get(id)
    if (!dress) this.folk.set(id, (dress = this.attire(who, n, clothes, id, soldier, small)))
    // rain brings out the hoods; a hard winter the hood of the townsfolk and
    // everyone's long coat, but not over armour or festive clothes
    const r = clothes.role
    if (!soldier && r !== 'pilgrim' && r !== 'bride' && r !== 'groom' && r !== 'champion') {
      const coat = this.coats,
        hood = this.wet > 0.35 || (clothes === this.townsfolk && this.land.season.value === 3)
      if (coat || hood) {
        const key = id * 4 + (coat ? 2 : 0) + (hood ? 1 : 0)
        let worn = this.dressed.get(key)
        if (!worn) this.dressed.set(key, (worn = weathered(dress, coat, hood)))
        dress = worn
      }
    }
    const s = this.humans.stance
    s.reset()
    s.kind = dress.female ? 1 : 0
    s.attire = dress
    s.key = who
    return s
  }
  protected attire(who: number, n: number, clothes: Wardrobe, id: number, soldier?: Squad, small = false): Attire {
    if (soldier) {
      const h = heralds[this.herald]
      // robbers and night visitors in what they have, the rest in padded coats
      return attire(n, false, '', id, 'grown', h.ragged || h.dark ? undefined : 'soldier', h.coat)
    }
    const r = clothes.role
    if (r === 'vogt' || r === 'master')
      return attire(n, !!clothes.female, '', who || n, 'grown', r, r === 'vogt' ? clothes.coat : undefined)
    if (r === 'pilgrim' || r === 'bride' || r === 'groom' || r === 'champion')
      return attire(
        n,
        !!clothes.female,
        '',
        who || n,
        r === 'bride' || r === 'groom' ? 'young' : 'grown',
        r,
        clothes.coat
      )
    let p: ReturnType<typeof identify> | undefined
    try {
      p = who && this.card ? identify(who, n, this.card) : undefined
    } catch {
      p = undefined
    }
    const age = small || p?.age === 'child' ? 'child' : p?.age === 'old' || r === 'elder' ? 'old' : 'grown'
    return attire(n, p ? p.female : n % 2 === 1, p?.craft, who, age)
  }

  // These are the painter's routes, replaced by refreshPaths after a build.
  // Position, facing, lane offset and step phase share the same distances.
  protected readonly routes = new WeakMap<Point[], number[]>()
  /** Somebody already drawn this frame stands on this spot. */
  protected taken(p: Point) {
    const r = this.roster
    for (let i = 0; i < r.size; i++) if ((r.list[i].x - p[0]) ** 2 + (r.list[i].z - p[1]) ** 2 < 0.06) return true
    return false
  }
  protected walk(
    path: Point[],
    d: number,
    t: number,
    n: number,
    back: boolean,
    load?: number,
    scale = 1,
    costume?: Wardrobe
  ) {
    let lengths = this.routes.get(path)
    if (!lengths) {
      lengths = [0]
      for (let i = 1; i < path.length; i++) lengths.push(lengths[i - 1] + dist(path[i - 1], path[i]))
      this.routes.set(path, lengths)
    }
    const distance = lengths[lengths.length - 1]
    const point = (t: number): Point => {
      const u = clamp(t) * distance
      for (let i = 1; i < path.length; i++) {
        if (u <= lengths[i])
          return between(path[i - 1], path[i], (u - lengths[i - 1]) / Math.max(0.0001, lengths[i] - lengths[i - 1]))
      }
      return [...path[path.length - 1]]
    }
    const p = point(d),
      q = point(d + (back ? -0.024 : 0.024))
    const yaw = Math.atan2(q[0] - p[0], q[1] - p[1])
    // Keep back loads on the outside of the lane, tapering into each doorway.
    const offset = load !== undefined && load < 7 ? 0.36 : n % 2 === 0 ? 0.266 : 0.141
    const taper = smooth(clamp((Math.min(d, 1 - d) * distance) / 0.869))
    const lane = offset * taper
    p[0] += Math.cos(yaw) * lane
    p[1] -= Math.sin(yaw) * lane
    // At a door or a store several may wait at once: step aside from
    // whoever already stands there, where one can tell them apart.
    if (taper < 1 && (this.eye.x - p[0]) ** 2 + (this.eye.z - p[1]) ** 2 < 900 && this.taken(p)) {
      const [x, z] = p
      for (const side of [0.3, -0.3, 0.6, -0.6]) {
        p[0] = x + Math.cos(yaw) * side
        p[1] = z - Math.sin(yaw) * side
        if (!this.taken(p)) break
      }
    }
    this.draw(p, yaw, t, scale, n, undefined, load, 0, costume, 1, 0, undefined, (back ? 1 - d : d) * distance)
  }
  protected rider(
    u: Squad,
    p: Point,
    yaw: number,
    t: number,
    rank: number,
    travel: number,
    stride: number,
    couch: number,
    l: number,
    act?: Saddle
  ) {
    // no horse without its rider while the people are still loading
    if (!this.humans.active) return
    const clothes = this.outfit('rider', l)
    const rec = this.humane(0, rank, clothes, u)
    // Horses have a substantial mesh. Only assemble the colours actually fielded.
    const h = (this.mounts[l] ??= Object.fromEntries(
      Object.entries(cavalry(l)).map(([key, k]) => {
        const part = new Part(
          this.group,
          k.geometry(),
          this.kit.bow.mesh.material as T.Material,
          ['leg', 'hoof', 'haunch', 'fore'].includes(key) ? 144 : 36
        )
        part.mesh.count = 0
        this.parts.push(part)
        return [key, part]
      })
    ) as Mounted)
    const offset = rank * 1.741 + u.id
    const fast = act ? act.gallop : u.formation === 'wedge'
    const up = act?.rear ?? 0
    if (up > 0.05) stride = 0
    const phase = travel * (fast ? cadence.canter : cadence.trot) + offset
    const rise = (fast ? 0.029 * Math.sin(phase) : 0.018 * Math.cos(phase * 2)) * stride
    const f = Math.sin(yaw) * 0.48,
      b = Math.cos(yaw) * 0.48
    const rear = this.land.walk(p[0] - f, p[1] - b),
      nose = this.land.walk(p[0] + f, p[1] + b)
    // up on the hind legs, about the hocks
    const pitch = clamp(Math.atan2(rear - nose, 0.96), -0.405, 0.405) - 0.75 * up
    frame(p[0], (nose + rear) * 0.5 + 0.017 + rise + 0.37 * Math.sin(0.75 * up), p[1], yaw, 1, pitch)
    const dy = stride * 0.015 * Math.sin(phase)
    // the rider's pelvis in the saddle, his own legs astride
    const ground = (nose + rear) * 0.5 + 0.017 + rise
    const distance = (this.eye.x - p[0]) ** 2 + (this.eye.z - p[1]) ** 2 + (this.eye.y - ground - 1.2) ** 2
    const sc = 1.088,
      pelvis = 0.5,
      root = 1.19 + dy - pelvis * sc
    seat.set(0, root, 0).applyMatrix4(base.matrix)
    this.shadow.emit(0, 0.025 - rise, 0, 0, 0, 0, 1.08, 1, 1.98)
    gait(h, this.land, t + offset, phase, stride, fast ? 'canter' : 'trot')
    h.rider.emit(0, dy)
    if (u.shield) h.shield.emit(0, dy)
    const lance = act?.lance ?? 1
    if (lance > 0)
      h.lance.emit(
        LANCE_GRIP[0],
        LANCE_GRIP[1] + dy,
        LANCE_GRIP[2],
        0.16 + couch * 1.37 + 0.034 * Math.cos(phase),
        0,
        couch * 0.12,
        1,
        lance
      )
    // Lean from the hip, leaving boots in stirrups and both hands on
    // their real grips.
    const lean = 0.035 + couch * 0.294 + stride * 0.033 * Math.sin(phase + 0.2) - (act?.jolt ?? 0) * 0.45 + up * 0.5
    const turn = (0.097 * Math.sin(t * 0.86 + offset) + 0.081 * (rank === 1 ? -1 : rank === 2 ? 1 : 0)) * (1 - couch)
    Object.assign(rec, { x: seat.x, y: seat.y + pitch * 0.06, z: seat.z, yaw, scale: sc, fall: -pitch, look: rank })
    Object.assign(rec, { mount: pelvis, lean, turn, nod: -lean * 0.76, walking: 0, drop: 0, distance })
    // boots in the stirrups, the lance fist and the rein hand, in the
    // rider's own frame
    for (const d of [1, -1]) rec.foot(d, (d * 0.35) / sc, (0.82 - root) / sc, 0.04 / sc, 0, 0)
    const sword = act?.hand
    if (sword && act.axis) {
      rec.hand(1, sword[0], sword[1], sword[2])
      const [a, c, e] = aim(act.axis, act.roll ?? 0)
      this.war.sword.emit(sword[0] * sc, root + sword[1] * sc, sword[2] * sc, a, c, e)
    } else rec.hand(1, LANCE_GRIP[0] / sc, (LANCE_GRIP[1] + dy - root) / sc, LANCE_GRIP[2] / sc)
    rec.hand(-1, -0.07 / sc, (1.2 + dy - root) / sc, 0.2 / sc)
    rec.held[0] = rec.held[1] = true
    this.humans.commit(this.eye)
    const hip = 1.183 + dy,
      waist = 0.453
    base.matrix.multiply(matrix.makeTranslation(0, hip, -0.03))
    base.matrix.multiply(matrix.makeRotationX(lean))
    base.matrix.multiply(matrix.makeScale(sc, sc, sc))
    base.matrix.multiply(matrix.makeTranslation(0, -waist, 0))
    this.outline(u, clothes)
  }
  protected pikeOf(l: number) {
    return l < 2 ? this.pikes[l] : this.dye('pike' + l, () => W.pike(l), 40)
  }
  protected shieldOf(l: number) {
    return l < 2 ? this.shields[l] : this.dye('shield' + l, () => W.shield(l), 40)
  }
  /** Loads by number: the old trades from 0, the crafts of 0.4 from 7. */
  protected burden(load: number) {
    if (load >= S.Load.Boards) return this.goods[load - S.Load.Boards]
    return load < 7 ? this.loads[load] : this.war[['charcoal', 'cask', 'bars', 'bundle', 'keg'][load - 7]]
  }
  /** True the first time a key is asked for. */
  /** True in the frame the painter's clock passes a beat of `rate` per second. */
  protected every(rate: number, phase = 0) {
    return Math.floor(this.clock * rate + phase) !== Math.floor((this.clock - this.span) * rate + phase)
  }
  /** Who the master builder is, by the one the realm has engaged. */
  protected builder(r: Realm) {
    const m = this.land.march
    if (r.works.master === null || !m) return undefined
    const key = m.works.masters[r.works.master]?.key
    if (!key) return undefined
    const n = key === 'gerlind' ? 3 : key === 'ulrich' ? 104 : 106
    const coat = key === 'gerlind' ? 0x6e2236 : key === 'ulrich' ? 0x3e5434 : 0x26304c
    return { n, w: (this.masters[n] ??= { role: 'master', coat, female: key === 'gerlind' }) }
  }
}
