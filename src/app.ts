import {
  annotations,
  books,
  carry,
  Ledger,
  newVolume,
  shelve,
  discard,
  keep,
  copied,
  lastCopy,
  passage,
  recover,
  volumes,
} from './chronicle'
import { requestedStory, stories } from './stories'
import { hearing } from './hearing'
import { Soundscape, type Mix } from './audio'
import {
  LocalGame,
  LanGame,
  frameOf,
  inRoom,
  estimate,
  type Estimate,
  type Frame,
  type Match,
  desktop,
} from './engine'
import type { DirectGame, Letter } from './letters'
import { portray } from './portraits'
import { Gate, forget, invitation, type Ticket } from './gate'
import { Edition } from './edition'
import { Cadence } from './cadence'
import { Input } from './input'
import { daylight } from './world/sunlight'
import { World, type Hit, type View } from './world/world'
import { remember } from './world/device'
import { watchCard } from './gpu/device'
import { appearance, type Quality } from './world/quality'
import {
  beside,
  built,
  companies,
  clamp,
  dist,
  homes,
  mirror,
  type Command,
  type Work,
  type Point,
  type Catalog,
  type State,
  type Job,
  type Kind,
  type Target,
  type Formation,
  type Mode,
  type School,
  engine,
} from './state'
import { Lots } from './lots'
import { suggest, lookupCompany, reliefOrder, law, readyCompany, type Leaf } from './ui/fief'
import type { Duty, Gift } from './realm'
import { Hud } from './ui/hud'
import { propose, stronghold } from './ui/names'
import { landNumber, newLand, requestedLand } from './ui/lands'
import {
  AUTO,
  SAVE,
  persist,
  preferences,
  read,
  write,
  type Panel,
  type Dialog,
  type Selection,
  type Tool,
  suggested,
  type Settings,
} from './ui/settings'
import { Girdle } from './ui/ring'
import { fortType, lineTool, anchorIssue, labelAt, snap } from './ui/field'
import { buildingName, deer, shoal } from './ui/panels'
import { describe } from './ui/icons'
import { doorOf, newDesk, readDesk, type Desk, type Door } from './ui/doors'
import { entrusted, heralded, isAdvice, settled, unfoldAdvice, type Matter } from './ui/post'
import { Parley } from './folk/parley'
import { hostAt, rallyPoint, watchFeud } from './ui/feud'
import { groundNote, stenchNote } from './ui/cellar'
import { lindenPick, lindenSeen, readCharter } from './ui/linden'
import { answered, plotHush, plotSpot, waitWord, watchPlots } from './ui/plots'
import { greatIssue } from './ui/build'
import { provisions } from './ui/borough'
import { metals } from './ui/field'
import { speak } from './audio'
import { Vogt } from './steward'

const error = (e: unknown) => (e instanceof Error ? e.message : String(e))
const nextPaint = () =>
  new Promise<void>(resolve => requestAnimationFrame(() => requestAnimationFrame(() => resolve())))
const splash = document.querySelector<HTMLElement>('#splash')!
const canvas = document.querySelector<HTMLCanvasElement>('#view')!
const progress = (step: number, title: string) => {
  const meter = document.querySelector<HTMLProgressElement>('#load-progress')!
  meter.value = step
  document.querySelector<HTMLElement>('#loading')!.textContent = title + ' …'
}

export class App {
  state!: State
  catalog!: Catalog
  world!: World
  private local!: LocalGame
  net?: Match
  letter?: Letter
  writing = false
  private draft = 0
  claimIn: number | null = null
  status: Frame['status'] | 'disconnected' = 'waiting'
  side = 0
  room = false
  /** The invitation from the link of a host in the same house. */
  ticket?: Ticket
  /** Why the way to that host failed, in one sentence. */
  gateError = ''
  intro = false
  hasChronicle = false
  /** Whether the next fresh realm is a quiet one. */
  private still = false
  /** The book that waits for a second word before it is thrown away. */
  doomed = -1
  story = -1
  ledger?: Ledger
  private volume = newVolume()
  private returnView?: View
  private invited = requestedLand()
  private saveWarning = false
  private booted = false
  private working = true
  private graphicsLost = false
  get busy() {
    return this.working || this.graphicsLost
  }
  set busy(value: boolean) {
    this.working = value
  }
  settings = preferences()
  readonly edition = new Edition()
  paused = false
  speed = 1
  hidden = false
  night = 0
  /** Hour angle of the sun, for the small heavens beside the date. */
  sun = 0.694
  touch = matchMedia('(pointer: coarse)').matches
  almanac = false
  /** The drawer with the wares beyond the daily four. */
  stores = false
  chartOpen = true
  savedAt = 0
  /** Which building shelf the player pulled out last. */
  shelf?: number
  desk: Desk = newDesk()
  greeted = false
  fresh = new Set<Door>()
  /** Decisions that wait for the lord, and the letter in hand. */
  open: Matter[] = []
  matter = ''
  panel: Panel | null = null
  nameSite = 0
  placeIndex = 0
  family = 0
  proposal: number | null = null
  petitionHouse: number | null = null
  leaf: Leaf = 'guide'
  party: number[] = []
  gift: Gift = 'fields'
  modal: Dialog | null = null
  selected: Selection | null = null
  gather?: number[]
  groups: number[][] = [[], [], []]
  extend = false
  tool: Tool | null = null
  facing?: number
  frontage = 1
  private leftEnd?: Point
  pointer: Point | null = null
  mark: Point | null = null
  from: Point | null = null
  plan?: Estimate
  planIssue = ''
  private forecastKey = ''
  readonly girdle = new Girdle(this)
  following?: { who: 'squad' | 'wagon' | 'pilgrim' | 'person'; id: number }
  ping: { at: Point; ts: number } | null = null
  box: { x: number; y: number; u: number; v: number } | null = null
  readonly hud = new Hud(this)
  readonly folk = new Parley(this)
  readonly vogt = new Vogt()
  private input = new Input(this, canvas)
  private sound = new Soundscape()
  private cadence = new Cadence()
  private lastListen = -1000
  private lastFrame = 0
  private spoke = { chapter: -1, tick: 0 }
  private stillLife = ''
  private elapsed = 0
  private lastTime = 0
  private lastPoll = 0
  private lastChange = 0
  private lastSave = 0
  private pendingSave?: () => void
  private lastUi = 0
  private fractional = 0
  private polling = false
  private pumping?: number
  private generation = 0
  /** Counts the worlds opened in this window. */
  get round() {
    return this.generation
  }
  readonly lots = new Lots(this)
  private erase = -1
  private reconnectSince = 0
  private portrayed = { volume: '', at: 0 }
  /** The player knows that the host has been silent for long. */
  stranded = false
  get town() {
    return this.state.towns[this.side]
  }
  get homeName() {
    return stronghold(this.state, this.side)
  }
  get nearbyCastle() {
    if (!this.state.realm || !this.world || this.intro) return 0
    const v = this.world.view
    let best = 0,
      nearest = 24
    this.town.buildings.forEach((b, i) => {
      if (b?.kind !== 'castle') return
      const d = dist([v.x, v.z], b.at)
      if (d < nearest) {
        nearest = d
        best = i
      }
    })
    return best
  }
  get letters() {
    return this.open.filter(m => !isAdvice(m)).length
  }
  get unread(): Matter | undefined {
    const waiting = this.open.filter(m => !this.desk.read.includes(m.id))
    return waiting.find(m => m.urgent) ?? waiting[0]
  }
  /** Sort what lies on the desk. Every new letter arrives with one bell. */
  sort(open: Matter[]) {
    const before = this.unread?.id
    this.open = open
    const next = this.unread
    if (next && next.id !== before && this.greeted && !this.intro && !this.modal) this.sound.cue('ready')
  }
  get units() {
    return this.state.squads.filter(u => u.side === this.side)
  }
  get ids() {
    return this.selected?.type === 'troops' ? this.selected.ids : []
  }
  private get running() {
    return !this.intro && !this.paused && !this.modal && !document.hidden && this.state.winner === null
  }

  private watchGraphics() {
    const label = document.querySelector<HTMLElement>('#loading')!
    const original = label.textContent
    let timeout: number | undefined
    watchCard(card => {
      if (!card) {
        if (this.graphicsLost) return
        const saved = this.autosave()
        this.graphicsLost = true
        this.input.clear()
        label.textContent = 'Die Landkarte wird wiederhergestellt …'
        splash.hidden = false
        // Only a successful local checkpoint allows an unattended reload.
        // Keep an unsaved session alive even if the driver is slow to return.
        if (saved)
          timeout = window.setTimeout(() => {
            passage.free = true
            if (this.graphicsLost) location.reload()
          }, 15000)
        return
      }
      clearTimeout(timeout)
      if (!this.world) return
      this.world.restoreGraphics()
      this.stillLife = ''
      this.lastFrame = this.lastTime = performance.now()
      this.graphicsLost = false
      label.textContent = original
      splash.hidden = !this.busy
    })
  }
  async boot() {
    this.booted = true
    this.watchGraphics()
    progress(1, 'Die Chronik wird geöffnet')
    await nextPaint()
    this.room = await inRoom()
    const invited = this.room ? null : invitation()
    if (invited) this.room = true
    const prev = this.room && !invited ? LanGame.resume() : null
    if (invited) {
      try {
        if ('error' in invited) throw Error(invited.error)
        this.ticket = invited.ticket
        await this.enterGate()
      } catch (e) {
        await this.solo('campaign')
        this.turnedAway(e)
      }
    } else if (prev) {
      try {
        await this.connect(prev)
      } catch {
        await prev.close()
        await this.solo('campaign')
        this.modal = 'join'
      }
    } else {
      if (!this.room) await recover()
      const latest = read(AUTO)
      if (!this.room && latest) {
        try {
          await this.solo('realm', latest)
          this.hasChronicle = true
        } catch {
          await this.solo('realm')
          this.hud.notify('Die letzte Seite der Chronik ist unleserlich.', true)
        }
      } else await this.solo(this.room ? 'campaign' : 'realm')
      if (this.room) this.modal = 'join'
      else if (this.state.winner === null) {
        this.arrival(this.hasChronicle)
        this.story = requestedStory()
        if (this.story >= 0) this.modal = 'story'
      }
    }
    progress(8, 'Das Licht wird gesetzt')
    await nextPaint()
    await this.world.prepare(this.state, this.catalog)
    progress(9, 'Die Wacht bezieht Stellung')
    await nextPaint()
    this.applySound()
    // A finger only counts as a gesture once it lifts.
    for (const ev of ['pointerdown', 'pointerup', 'keydown'])
      window.addEventListener(
        ev,
        () => {
          if (this.settings.sound) this.sound.unlock()
        },
        true
      )
    document.addEventListener('visibilitychange', () => {
      this.stillLife = ''
      this.lastTime = this.lastFrame = performance.now()
      if (document.hidden) this.autosave()
      // A hidden solo game stands still, so its clock need not wake the
      // machine. A duel keeps answering, or the host would call it a loss.
      if (document.hidden && !this.net) {
        clearInterval(this.pumping)
        this.pumping = undefined
      } else this.pumping ??= window.setInterval(this.pump, 36)
    })
    window.addEventListener('pagehide', () => this.autosave())
    // An invitation pasted into a tab where the game already runs.
    window.addEventListener('hashchange', () => {
      if (!location.hash.startsWith('#gast=')) return
      this.autosave()
      passage.free = true
      location.reload()
    })
    window.addEventListener('beforeunload', event => {
      if (passage.free || this.net || this.unkept < 1800) return
      this.autosave()
      event.preventDefault()
      // Whoever stays after all finds the pen ready.
      setTimeout(() => this.show('parting'), 300)
    })
    this.busy = false
    this.hud.draw()
    this.draw(performance.now())
    splash.hidden = !this.graphicsLost
    this.pumping = window.setInterval(this.pump, 36)
    setTimeout(() => {
      this.hud.openPages()
      void import('./letters').catch(() => {})
    }, 1500)
    if (import.meta.env.DEV) Object.assign(window, { game: this })
  }
  private arrival(resume: boolean) {
    this.intro = true
    this.hasChronicle = resume
    this.world.arrive(true)
  }
  private async solo(mode: Mode, save?: string, land?: number) {
    const fresh = mode === 'realm' && !save
    const seed = fresh ? (land ?? this.invited ?? newLand()) : undefined
    if (fresh) this.invited = undefined
    const game = await LocalGame.create(mode, this.settings.startLand, save, seed, fresh && this.still)
    const s = await game.frame()
    const c = await game.catalog(s.land, s.seed)
    await this.replace(game, c, s, 0)
    if (save) {
      // Control groups belong to the local player. The simulation neither
      // needs nor publishes them to the opposing side in a duel.
      const { id, view, groups: saved, desk } = annotations(save)
      // A chronicle without a desk: the letters already answered stay folded.
      const letter = s.realm?.feuds.letter
      const done = letter && (letter.tone !== 'declare' || s.realm?.feuds.current?.defied) ? letter.id : 0
      this.desk = readDesk(desk) ?? { ...newDesk(), told: 99, read: settled(s), feud: done }
      this.greeted = false
      this.volume = id ?? this.volume
      this.returnView = view
      if (view) {
        this.world.goal = { ...view }
        this.world.updateCamera(0, true)
      }
      if (Array.isArray(saved))
        this.groups = companies.map((_, i) =>
          this.units.filter(u => Array.isArray(saved[i]) && saved[i].includes(u.id)).map(u => u.id)
        )
    }
    if (s.winner !== null) this.modal = 'finish'
  }
  private async connect(net: Match) {
    const frame = await net.poll()
    const s = frame.state
    const game = await LocalGame.create('duel', s.land)
    const c = await game.catalog(s.land)
    await this.replace(game, c, s, frame.side, net)
    this.status = frame.status
    this.claimIn = frame.claim_in
    if (s.winner !== null) this.modal = 'finish'
    else if (this.status === 'waiting') this.modal = 'match'
  }
  private async replace(local: LocalGame, c: Catalog, s: State, side: number, net?: Match) {
    this.intro = false
    this.generation++
    this.pendingSave = undefined
    this.ledger?.stop()
    this.ledger = undefined
    this.saveWarning = false
    this.volume = newVolume()
    this.returnView = undefined
    this.placeIndex = this.family = 0
    this.leaf = 'guide'
    this.party = []
    this.gift = 'fields'
    this.groups = companies.map(() => [])
    this.clear()
    this.modal = null
    this.input.clear()
    this.local?.dispose()
    this.world?.dispose()
    this.local = local
    this.catalog = c
    this.state = s
    this.side = side
    this.net = net
    this.hidden = false
    this.paused = false
    this.speed = 1
    this.desk = newDesk()
    this.fresh.clear()
    this.greeted = this.almanac = this.stores = false
    this.open = []
    this.matter = ''
    this.shelf = undefined
    this.spoke = { chapter: -1, tick: 0 }
    // Studio and scene probes explicitly control when their worker starts.
    this.world = this.booted
      ? await World.load(canvas, c, s, side, this.settings.detail, progress, this.world)
      : new World(canvas, c, s, side, this.settings.detail)
    this.calm()
    await this.hud.bind()
    this.fractional = 0
    this.elapsed = s.tick * 0.1
    this.lastFrame = this.lastTime = this.lastChange = this.lastSave = performance.now()
    this.reconnectSince = this.lastPoll = 0
    this.stranded = false
    if (import.meta.env.DEV) Object.assign(window, { world: this.world, sim: local, s, cat: c })
  }
  /** Quiet troops and blood, if the renderer knows the wish. Older worlds simply do not. */
  private calm() {
    const w = this.world as unknown as { calm?: boolean; people?: { blood?: boolean } } | undefined
    if (w && 'calm' in w) w.calm = this.settings.calm
    if (w?.people && 'blood' in w.people) w.people.blood = this.settings.blood
  }
  private async transition(task: () => Promise<void>) {
    this.busy = true
    try {
      splash.hidden = false
      progress(1, 'Die Chronik wird geöffnet')
      await nextPaint()
      await task()
      progress(8, 'Das Licht wird gesetzt')
      await nextPaint()
      await this.world.prepare(this.state, this.catalog)
      progress(9, 'Die Wacht bezieht Stellung')
      await nextPaint()
      this.lastTime = performance.now()
    } catch (e) {
      this.fail(e)
    } finally {
      this.busy = false
      this.hud.draw()
      splash.hidden = !this.graphicsLost
    }
  }
  async join(code: string) {
    if (this.busy || this.net) return
    await this.transition(async () => {
      const net = await LanGame.join(code.trim().toUpperCase())
      try {
        await this.connect(net)
      } catch (e) {
        await net.close()
        throw e
      }
    })
  }
  private async enterGate() {
    const gate = new Gate(this.ticket!)
    try {
      await this.connect(await LanGame.enter(gate))
    } catch (e) {
      gate.close()
      throw e
    }
  }
  private async retryGate() {
    if (!this.ticket || this.busy || this.net) return
    await this.transition(async () => {
      try {
        await this.enterGate()
      } catch (e) {
        this.turnedAway(e)
      }
    })
  }
  private turnedAway(e: unknown) {
    this.gateError = error(e)
    this.modal = 'gate'
  }
  /** Back to the ordinary game of this browser, with its own chronicle. */
  private home() {
    forget()
    passage.free = true
    location.replace(location.pathname + location.search)
  }
  private foldLetters() {
    this.draft++
    this.letter?.close()
    this.letter = undefined
    this.writing = false
  }
  async exchange(text?: string) {
    if (this.busy || this.writing || this.net || this.room) return
    const draft = ++this.draft
    this.writing = true
    this.hud.draw()
    try {
      const existing = this.letter
      if (existing && text !== undefined) await existing.receive(text)
      const { startLand: land, truce, banners } = this.settings
      const letter = existing ?? (await (await import('./letters')).Letter.prepare({ land, truce, banners }, text))
      if (draft !== this.draft) {
        if (!existing) letter.close()
        return
      }
      this.letter = letter
      this.show('exchange')
      letter.watch(
        () => void this.playDirect(letter),
        () => this.hud.draw()
      )
    } catch (e) {
      if (draft === this.draft) this.fail(e)
    } finally {
      if (draft === this.draft) {
        this.writing = false
        this.hud.draw()
      }
    }
  }
  private async playDirect(letter: Letter) {
    if (this.letter !== letter || this.net) return
    this.draft++
    this.letter = undefined
    this.writing = false
    this.autosave()
    await this.transition(async () => {
      let game: DirectGame | undefined
      try {
        game = await (await import('./letters')).DirectGame.create(letter)
        await this.connect(game)
      } catch {
        if (game) await game.close()
        else letter.close()
        this.modal = 'lan'
        throw Error('Der Briefwechsel ist abgerissen. Ruft zum Zweikampf aufs Neue.')
      }
    })
  }
  async openPaper(file: File) {
    const draft = this.draft
    try {
      if (file.size > 16384) throw Error()
      const paper = await file.text()
      if (this.draft === draft && paper.trim()) return this.exchange(paper)
    } catch {
      this.fail('Der Bote vermag diesen Brief nicht zu lesen.')
    }
  }
  private async host() {
    this.autosave()
    await this.transition(async () => {
      const net = await LanGame.open(this.settings.startLand, this.settings.truce, this.settings.banners)
      try {
        await this.connect(net)
      } catch (e) {
        await net.close()
        throw e
      }
    })
  }
  private async leave() {
    if (this.ticket) {
      await this.net?.close()
      return this.home()
    }
    await this.transition(async () => {
      await this.net?.close()
      await this.solo('realm', read(AUTO) ?? undefined)
      if (!this.modal) this.modal = 'menu'
    })
  }
  private pack() {
    return JSON.stringify({
      ...this.state,
      groups: this.groups,
      volume: this.volume,
      desk: this.desk,
      view: this.intro ? this.returnView : this.world.goal,
      written: Date.now(),
    })
  }
  private warnScribe() {
    if (!this.saveWarning) {
      this.hud.notify('Wenig Platz in der Chronik. Nehmt eine Abschrift mit, bevor Ihr das Land verlasst.', true)
      this.saveWarning = true
    }
  }
  // Only the periodic save may wait. Serialize the latest snapshot once
  // there is room between frames, or after a bounded wait under load.
  private scheduleSave() {
    if (this.pendingSave) return
    const generation = this.generation
    const save = () => {
      if (this.pendingSave !== save) return
      this.pendingSave = undefined
      if (this.generation === generation) this.autosave()
    }
    this.pendingSave = save
    if (typeof requestIdleCallback === 'function') {
      const by = performance.now() + 1800
      const idle = (slot: IdleDeadline) => {
        if (this.pendingSave !== save) return
        const left = by - performance.now()
        if (slot.didTimeout || left <= 0 || slot.timeRemaining() >= 5) save()
        else requestIdleCallback(idle, { timeout: Math.ceil(left) })
      }
      requestIdleCallback(idle, { timeout: 1800 })
    } else {
      // WebKit without idle callbacks. Let the next paint finish first.
      const timeout = setTimeout(save, 1800)
      requestAnimationFrame(() => {
        clearTimeout(timeout)
        setTimeout(save, 0)
      })
    }
  }
  private autosave() {
    this.pendingSave = undefined
    if (!this.intro && !this.net && !this.room && !this.busy && this.state && this.state.winner === null) {
      const raw = this.pack()
      const saved = write(AUTO, raw)
      if (saved) this.savedAt = Date.now()
      else this.warnScribe()
      void keep(raw, this.volume)
      if (this.unkept > 18000 && !this.reminded && !this.modal && this.hud.silent) {
        this.reminded = true
        this.hud.notify('Diese Chronik liegt nur in Eurem Browser. Im Menü könnt Ihr sie als Datei sichern.')
      }
      const ledger = this.ledger
      if (ledger)
        void ledger.save(raw).catch(() => {
          if (this.ledger !== ledger) return
          this.ledger = undefined
          this.fail('Die Abschrift lässt sich nicht fortführen. Sichert bei den Chroniken eine neue.')
          this.hud.draw()
        })
      return saved
    }
    return false
  }

  private async changeChapter(mode: Mode, save?: string, land?: number) {
    if (this.net || this.room) return
    const previous = this.intro && !this.hasChronicle ? null : this.pack()
    await this.transition(async () => {
      await this.solo(mode, save, land)
      // Only rotate after the engine has accepted the new chronicle.
      // Keep local state intact on a failed or cancelled import.
      if (previous && !shelve(previous, this.volume)) this.warnScribe()
      if (!save && mode === 'realm') this.arrival(false)
      if (!this.intro && !write(AUTO, this.pack())) this.warnScribe()
    })
  }
  /** Ride on to another land before the first stone is laid. */
  private async explore(land?: number) {
    if (!this.intro || this.hasChronicle || !this.state.realm) return
    const field = () => document.querySelector<HTMLInputElement>('#inheritance')
    const name = field()?.value
    await this.changeChapter('realm', undefined, land)
    const next = field()
    if (next && name) next.value = name
  }
  async openBook(file: File) {
    if (this.busy || this.modal !== 'restore' || this.net || this.room) return
    try {
      if (!file.size || file.size > 2_000_000) throw Error()
      const raw = await file.text()
      if (this.modal === 'restore' && !this.busy) {
        await this.changeChapter('realm', raw)
        // It came from a file, so that file still holds everything up to here.
        copied(this.pack())
      }
    } catch {
      this.fail('Der Schreiber kann diese Abschrift nicht lesen.')
    }
  }
  private async bindBook() {
    if (this.net || this.room || this.intro || !['restore', 'parting'].includes(this.modal ?? '')) return
    if (this.ledger) {
      this.ledger.stop()
      this.ledger = undefined
      this.hud.notify('Die Abschrift bleibt erhalten. Der Schreiber legt die Feder nieder.')
    } else {
      const generation = this.generation
      try {
        const ledger = await Ledger.choose(this.pack())
        if (generation !== this.generation) return
        this.ledger = ledger
        this.hud.notify('Der Schreiber führt Eure Abschrift fort, solange Ihr in dieser Partie bleibt.')
      } catch (e) {
        if (e instanceof DOMException && e.name === 'AbortError') return
        this.fail('Wählt einen freien Namen mit der Endung .auen oder sichert eine einzelne Abschrift.')
      }
    }
    this.hud.draw()
  }
  private async copyBook(slot: number) {
    if (this.net || this.room) return
    const raw = slot < 0 ? this.pack() : books()[slot]
    if (!raw) return
    try {
      this.hud.notify(await carry(raw))
      if (this.modal === 'parting') this.dismiss()
      this.hud.draw()
    } catch {
      this.fail('Der Schreiber konnte die Abschrift nicht anfertigen.')
    }
  }
  private fail(e: unknown) {
    const detail = error(e)
    this.hud.notify(
      /(fetch|network|load failed|abort|timeout|TypeError|JSON)/i.test(detail)
        ? 'Der Bote kehrt ohne Antwort zurück. Prüft die Anschrift im Brief.'
        : detail,
      true
    )
    this.sound.cue('warning')
  }
  balance(name: string, value: number) {
    if (!Object.hasOwn(this.settings.mix, name) || !Number.isFinite(value)) return
    const level = clamp(Math.round(value), 0, 100)
    this.settings.mix[name as keyof Mix] = level
    if (name === 'song' && this.settings.music !== level > 0) this.settings.music = level > 0
    this.applySound()
    persist(this.settings)
  }
  private applySound() {
    this.sound.mix(this.settings.mix)
    this.sound.setEnabled(this.settings.sound)
    this.sound.setMusic(this.settings.music)
    this.sound.setPhones(this.settings.phones)
  }
  private accept(s: State) {
    const old = this.state,
      page = this.modal
    if (s.tick !== old.tick) this.lastChange = performance.now()
    this.remember(s)
    const last = old.log.at(-1)
    let cut = 0
    if (last)
      for (let i = s.log.length - 1; i >= 0; i--) {
        const v = s.log[i]
        if (v.tick === last.tick && v.text === last.text && v.side === last.side) {
          cut = i + 1
          break
        }
      }
    this.state = s
    if (s.realm && old.realm) {
      const parish = s.towns[0].buildings.find(b => b?.kind === 'church' && built(b))
      if (parish && !old.towns[0].buildings.some(b => b?.kind === 'church' && built(b))) this.sound.toll(true)
      if (parish && s.realm.feast?.house != null && !old.realm.feast) this.sound.toll(true)
      if (s.realm.parish.walks > old.realm.parish.walks) this.sound.toll(false)
    }
    this.sound.events(old, s, this.world.view, this.catalog.march?.tithe, this.net ? 1 : this.speed)
    for (const n of s.log.slice(cut))
      if (n.side === 2 || n.side === this.side) {
        // What arrives as a letter need not be shouted as well.
        if (!heralded(this, n)) this.hud.notify(n.text)
        this.sound.cue(n.cue)
      }
    if (s.winner !== null && old.winner === null) {
      this.modal = 'finish'
      this.sound.cue(s.winner === 2 ? 'click' : s.winner === this.side ? 'win' : 'lose')
    }
    const sel = this.selected
    if (sel?.type === 'wall' && !s.towns[sel.side].walls.some(w => w.id === sel.id)) this.clear()
    if (sel?.type === 'building' && !s.towns[sel.side].buildings[sel.index]) this.clear()
    if (sel?.type === 'troops') {
      sel.ids = sel.ids.filter(id => s.squads.some(u => u.id === id && u.hp))
      if (!sel.ids.length) this.clear()
    }
    if (this.gather) this.gather = this.gather.filter(id => this.units.some(u => u.id === id && u.hp))
    this.world.refresh(s, true)
    this.folk.watch(s)
    this.vogt.watch(this)
    watchFeud(this)
    watchPlots(this)
    const now = performance.now()
    // A letter halts the clock. No later step would come to lay it on the table.
    if (
      now - this.lastUi >= 170 ||
      this.modal !== page ||
      s.tick === old.tick ||
      this.paused ||
      s.winner !== null ||
      s.raid !== old.raid
    ) {
      this.hud.draw()
      this.lastUi = now
    }
  }
  /** The steward speaks for half a minute. Then his words become the one
   * quiet line above the valley. */
  private remember(s: State) {
    const chapter = s.realm?.chapter ?? -1
    if (chapter !== this.spoke.chapter) this.spoke = { chapter, tick: s.tick }
    else if (chapter > 0 && s.tick - this.spoke.tick > 360) this.desk.told = Math.max(this.desk.told, chapter)
  }
  // Simulation time and LAN heartbeats are independent of rendering cadence.
  private pump = async () => {
    const now = performance.now(),
      dt = clamp((now - this.lastTime) * 0.001, 0, 1.5)
    this.lastTime = now
    if (this.busy) return
    if (!this.net && this.running) this.fractional += dt * this.speed * this.catalog.hz
    if (this.polling) return
    // The host counts ten steps a second. Asking a little faster keeps each
    // of them fresh, and an answer without news is only a few bytes.
    const pause = this.status === 'disconnected' ? 850 : this.net?.eager ? 0 : 60
    if (this.net && now - this.lastPoll < pause) return
    const ticks = Math.min(100, Math.floor(this.fractional))
    if (!this.net && (!this.running || !ticks)) return
    this.polling = true
    this.lastPoll = now
    const gen = this.generation
    try {
      if (this.net) {
        const f = await this.net.poll()
        if (gen !== this.generation) return
        const changed = this.status !== f.status
        if (changed && f.status === 'playing' && this.modal === 'match') this.modal = null
        if (changed && f.status === 'playing') this.hud.notify('Beide Banner wehen. Der Zweikampf beginnt.')
        if (changed && f.status === 'closed' && f.state.winner === null) this.modal = 'match'
        const claimChanged = this.claimIn !== f.claim_in
        this.claimIn = f.claim_in
        this.status = f.status
        this.reconnectSince = 0
        this.stranded = false
        if (f.state.tick !== this.state.tick || changed || f.state.winner !== this.state.winner) this.accept(f.state)
        if (changed || claimChanged) this.hud.draw()
        for (const e of f.errors) this.fail(e)
      } else {
        this.fractional -= ticks
        const s = await this.local.frame(ticks)
        if (gen === this.generation && s.tick >= this.state.tick) this.accept(s)
        if (gen === this.generation && now - this.lastSave > 12000) {
          this.scheduleSave()
          this.lastSave = now
        }
      }
    } catch (e) {
      if (gen !== this.generation) return
      if (this.net) {
        if (!this.reconnectSince) this.reconnectSince = now
        if (this.status !== 'disconnected') {
          this.status = 'disconnected'
          this.hud.draw()
        }
        // The seat is taken or the host runs another edition. Asking again would not help.
        if (this.net.refused) {
          const why = this.net.refused
          await this.transition(async () => {
            await this.net?.close()
            await this.solo('campaign')
            this.turnedAway(Error(why))
          })
          return
        }
        if (!this.net.host && now - this.reconnectSince > 30000 && !this.modal && !this.stranded) {
          this.stranded = true
          this.show('match')
        }
        if (error(e).includes('Geleitbrief') && !this.net.host) {
          await this.leave()
          this.show('join')
          this.fail(e)
        }
      } else {
        this.paused = true
        this.fail(e)
      }
    } finally {
      this.polling = false
    }
  }
  releaseView() {
    if (!this.following) return
    this.following = undefined
    this.hud.draw()
  }
  private track() {
    const f = this.following
    if (!f) return
    const at =
      f.who === 'person'
        ? this.folk.whereabouts(f.id)
        : f.who === 'squad'
          ? this.state.squads.find(u => u.side === this.side && u.id === f.id && u.hp > 0)?.at
          : f.who === 'pilgrim'
            ? this.state.realm?.parish.people?.at
            : this.state.realm?.wagons.find(w => w.quest.id === f.id)?.at
    if (at) this.world.lookAt(at)
    else this.releaseView()
  }
  private paint(quality: Quality) {
    if (this.settings.auto) remember(quality)
    this.settings.quality = quality
    this.settings.detail = appearance(quality)
    this.world.setQuality(this.settings.detail, this.state)
    persist(this.settings)
  }
  private draw = (now: number) => {
    requestAnimationFrame(this.draw)
    if (this.busy || document.hidden) return
    const dt = clamp((now - this.lastFrame) / 1000, 0, 0.4)
    const s = this.state,
      w = this.world
    const interval = this.cadence.interval(now, {
      calm: this.paused && !this.intro,
      intro: this.intro,
      lively: !!this.following || s.raid || s.squads.some(u => u.hp > 0 && u.target),
      settled: w.settled,
    })
    if (dt < interval) return
    this.lastFrame = now
    // A book pauses a solo game. Keep the last painted background until
    // the reader changes the view or closes the book. Duels keep moving.
    if (this.modal && !this.net) {
      const signature = [
        this.generation,
        w.revision,
        innerWidth,
        innerHeight,
        s.tick,
        ...Object.values(this.settings.detail),
        ...Object.values(w.goal),
      ].join('/')
      if (signature === this.stillLife) return
      this.stillLife = signature
    } else this.stillLife = ''
    this.input.frame(dt)
    this.track()
    const speed = this.net ? (this.status === 'playing' ? 1 : 0) : this.running ? this.speed : 0
    const tick = s.tick + clamp((now - this.lastChange) * 0.01 * speed)
    this.elapsed += dt * (this.intro ? 1 : Math.max(0.25, speed))
    const sun = daylight(tick, w.calendar)
    this.night = sun.night
    this.sun = sun.angle
    this.blueprint()
    // Chosen companies keep a clearer outline behind houses and trees.
    w.people.chosen = this.ids
    w.actors(s, this.intro ? this.elapsed * 10 : tick, dt, !this.intro && !this.hidden)
    w.render(
      this.elapsed,
      dt,
      this.night,
      w.blueprint.group.visible && this.tool && !lineTool(this.tool)
        ? this.mark
        : this.selected?.type === 'building'
          ? (s.towns[this.selected.side].buildings[this.selected.index]?.at ?? null)
          : null,
      !!this.following,
      sun.angle
    )
    this.portray(now)
    this.folk.frame()
    if (this.vogt.hush(now) || plotHush(now)) this.hud.draw()
    this.hud.paint()
    // The ear follows look and tilt every frame; what there is to hear is gathered four times a second.
    if (this.settings.sound) this.sound.hear(w.view)
    if (this.settings.sound && now - this.lastListen > 245) {
      const { near, river, battle, around } = hearing(w, s, tick, speed, sun.angle)
      this.lastListen = now
      this.sound.setScene(river, battle, this.night, near, around)
    }
  }
  /** A picture for the shelf now and then, and a fresh one when a book opens. */
  private portray(now: number) {
    if (this.intro || this.net || this.room || this.tool || this.graphicsLost || !this.savedAt) return
    if (this.portrayed.volume !== this.volume) this.portrayed = { volume: this.volume, at: now - 170000 }
    if (now - this.portrayed.at < (this.modal ? 20000 : 180000)) return
    this.portrayed.at = now
    void portray(this.world.canvas, this.volume, volumes()).then(
      () => this.modal === 'restore' && this.hud.draw(),
      () => {}
    )
  }
  /** Villagers speak where they stand. */
  voice(id: string, at: Point) {
    if (!this.settings.sound) return
    const v = this.world.view,
      x = at[0] - v.x,
      z = at[1] - v.z
    const pan = clamp(((x * Math.cos(v.yaw) - z * Math.sin(v.yaw)) / v.distance) * 1.8, -1, 1)
    void this.sound.speak(id, { pan, distance: Math.hypot(x, z) + v.distance * 0.5, at })
  }
  async command(cmd: Command): Promise<boolean> {
    if (this.busy) return false
    if (this.net) {
      // When only the line falters, orders wait in the pouch and leave with the next rider.
      const falters = this.status === 'paused' && (this.net.direct || cmd.type === 'surrender')
      if (this.status !== 'playing' && !falters) {
        this.fail('Wartet, bis beide Burgherren zugegen sind.')
        return false
      }
      this.net.send(cmd)
      this.lastPoll = 0
      return true
    }
    const gen = this.generation
    try {
      const s = await this.local.frame(0, cmd)
      if (gen !== this.generation) return false
      if (s.tick >= this.state.tick) this.accept(s)
      return true
    } catch (e) {
      this.fail(e)
      return false
    }
  }
  clear() {
    this.proposal = this.petitionHouse = null
    this.following = undefined
    this.extend = false
    this.gather = undefined
    this.party = []
    this.facing = undefined
    this.frontage = 1
    this.leftEnd = undefined
    this.tool = this.selected = this.panel = this.from = this.box = this.ping = null
    this.pointer = this.mark = null
    this.plan = undefined
    this.forecastKey = this.planIssue = ''
    this.girdle.reset()
  }
  dismiss() {
    if (this.modal === 'finish' || this.busy || this.edition.applying) return
    this.foldLetters()
    this.modal = this.state.winner !== null ? 'finish' : null
    this.hud.draw()
  }
  cancel() {
    if (this.modal) this.dismiss()
    else if (this.hidden) this.hidden = false
    else if (this.following) this.releaseView()
    else if (this.tool === 'ring' && this.girdle.undo()) this.pointer = null
    else if (this.mark) this.pointer = this.mark = null
    else if (this.from) this.from = null
    else if (this.tool || this.panel || this.selected) this.clear()
    // One Escape too many after the last house is no wish for the menu.
    else if (!this.ping || performance.now() - this.ping.ts > 1600) this.show('menu')
    this.hud.draw()
  }
  private show(m: Dialog) {
    if (m !== 'exchange') this.foldLetters()
    this.input.clear()
    if (m === 'menu') this.autosave()
    if (m === 'view') void frameOf.whole().then(shown => shown !== undefined && this.hud.draw())
    if (m === 'linden') lindenSeen(this)
    this.modal = m
    this.almanac = false
    this.hud.draw()
  }
  /** Ticks played since the book last left the browser as a file. */
  get unkept() {
    const playing = !this.intro && !this.net && !this.room && this.state?.winner === null
    if (desktop || !playing || this.ledger) return 0
    return this.state.tick - (lastCopy(this.volume)?.tick ?? 0)
  }
  get copiedAt() {
    return lastCopy(this.volume)?.at
  }
  private reminded = false
  private mayLose = false
  /** Close the native window. An unsaved game asks for a second click. */
  private async quit() {
    const playing = !this.intro && !this.net && !this.room && this.state.winner === null
    if (playing && !this.autosave() && !this.mayLose) {
      this.mayLose = true
      this.fail('Der Schreiber kann Eure Chronik nicht sichern. Noch einmal, und das Spiel endet trotzdem.')
      return
    }
    if (playing) await keep(this.pack(), this.volume, true)
    this.foldLetters()
    await this.net?.close().catch(() => {})
    // Let the page hand its last notes to the disk.
    await new Promise(done => setTimeout(done, 400))
    await frameOf.leave()
  }
  private layAside() {
    if (this.modal === 'post') this.modal = null
  }
  private enterDoor(d: Door) {
    const inside = doorOf(this) === d && !this.tool
    if (this.modal) this.dismiss()
    this.clear()
    if (inside) return
    if (d === 'map') this.show(this.state.realm ? 'map' : 'menu')
    else if (d === 'court') {
      this.panel = 'goal'
      this.leaf = this.letters ? 'requests' : 'guide'
    } else this.panel = ({ build: 'build', folk: 'ledger', guard: 'army' } as const)[d]
  }
  private openPanel(p: Panel) {
    const isOpen = this.panel === p
    this.clear()
    if (!isOpen) this.panel = p
    this.hud.draw()
  }
  inspect(hit: Hit) {
    this.clear()
    if (hit.type === 'linden') return this.show('linden')
    this.selected = hit
    if (hit.type === 'place') {
      this.placeIndex = hit.index
      this.panel = 'place'
    } else if (hit.type === 'building') {
      const k = this.state.towns[hit.side].buildings[hit.index]?.kind
      this.panel = hit.side !== this.side ? 'site' : k === 'market' ? 'trade' : k === 'castle' ? 'castle' : 'site'
    } else if (hit.type === 'wall') this.panel = 'wall'
    this.hud.draw()
  }
  selectUnits(ids: number[]) {
    this.clear()
    const alive = this.units.filter(u => u.hp && ids.includes(u.id))
    if (alive.length) {
      this.selected = { type: 'troops', ids: alive.map(u => u.id) }
      this.panel = 'squads'
    }
    this.hud.draw()
  }
  private focus(where: string) {
    if (this.panel === 'goal') this.clear()
    const w = this.world
    if (where === 'enemy') w.lookAt(homes[1 - this.side], 44)
    if (where === 'home') w.lookAt(homes[this.side], 41)
    if (where === 'market')
      w.lookAt(this.town.buildings.find(b => b?.kind === 'market')?.at ?? mirror([-2, 1.8], this.side), 32)
    if (where === 'raid') {
      const u = this.state.squads.find(u => u.side !== this.side && u.hp && !u.garrison)
      if (u) w.lookAt(u.at, 47)
    }
  }
  async station(id: number, site: number) {
    const b = this.town.buildings[site]
    if (b && (await this.command({ type: 'station', id, site }))) {
      this.selectUnits([id])
      this.world.lookAt(b.at, site === 0 ? 30 : 21)
      this.world.goal.tilt = Math.max(0.68, this.world.goal.tilt)
    }
  }
  private group(slot: number, assign: boolean) {
    const saved = this.groups[slot]
    if (!saved) return
    if (assign) {
      if (!this.ids.length) {
        this.hud.notify('Wählt zuerst einen oder mehrere Trupps.', true)
        return
      }
      const disband = saved.length === this.ids.length && saved.every(id => this.ids.includes(id))
      this.groups[slot] = disband ? [] : [...this.ids]
      this.hud.notify(
        disband
          ? 'Die Schar der ' + companies[slot] + ' ist aufgelöst.'
          : 'Die ' + companies[slot] + ' folgen Eurem Ruf mit der ' + (slot + 7) + '.'
      )
      return
    }
    const first = this.units.find(u => u.hp && saved.includes(u.id))
    if (!first) {
      this.hud.notify(
        saved.length
          ? 'Diese Schar liegt im Lazarett.'
          : 'Teilt erst Trupps mit Umschalt und ' + (slot + 7) + ' ein.',
        true
      )
      return
    }
    const focus = this.panel === 'army' || (this.ids.length > 0 && this.ids.every(id => saved.includes(id)))
    this.selectUnits(saved)
    if (focus) this.world.lookAt(first.at)
  }
  async march(at: Point, target?: Target, extend = this.extend) {
    if (!this.ids.length) return
    if (await this.command({ type: extend ? 'waypoint' : 'march', ids: this.ids, at, target })) {
      this.ping = { at, ts: performance.now() }
      this.sound.cue('click')
    }
  }
  private blueprint() {
    const t = this.tool,
      ghost = this.world.blueprint
    if (t === 'ring') this.girdle.frame()
    this.world.stakes.propose(t === 'ring' && !this.modal ? (this.girdle.plan?.stakes ?? undefined) : undefined)
    this.lots.frame()
    const building = !!t && !lineTool(t) && t !== 'ring' && !this.hidden && !this.modal
    this.world.lots.show(building ? this.lots.list : undefined, this.pointer, this.night)
    if (t === 'ring' || !this.pointer || !t || this.hidden || this.modal) {
      ghost.hide()
      return
    }
    const p = lineTool(t) ? snap(this.pointer) : this.lots.settle(this.pointer),
      from = this.from
    const key = [
      this.generation,
      t,
      from,
      p,
      this.facing,
      this.frontage,
      this.town.stock,
      this.town.walls.length,
      this.town.buildings.length,
      Math.floor(this.state.tick / 6),
    ].join(':')
    if (lineTool(t) && !from) {
      this.forecastKey = ''
      this.plan = undefined
      this.planIssue = anchorIssue(this, p, t)
    } else if (key !== this.forecastKey) {
      if (this.forecastKey.split(':').slice(0, 6).join(':') !== key.split(':').slice(0, 6).join(':')) {
        this.planIssue = ''
        this.plan = undefined
      }
      this.forecastKey = key
      const command: Command =
        t === 'road'
          ? { type: 'road', a: from!, b: p }
          : fortType(t)
            ? { type: 'wall', kind: t, a: from!, b: p }
            : this.buildOrder(t, p)
      void estimate(this.state, this.side, command).then(
        plan => {
          if (this.forecastKey === key) {
            this.plan = plan
            this.planIssue = ''
            if (this.mark) this.hud.draw()
          }
        },
        reason => {
          if (this.forecastKey === key) {
            this.plan = undefined
            this.planIssue = error(reason)
            if (this.mark) this.hud.draw()
          }
        }
      )
    }
    if (t === 'road') ghost.hide()
    else ghost.show(t, p, from, this.plan, !!this.planIssue, this.facing, this.frontage)
  }
  private buildOrder(kind: Kind, at: Point): Command {
    return kind === 'gable'
      ? { type: 'street', at, facing: this.facing ?? this.side * 4, count: this.frontage }
      : { type: 'build', kind, at, facing: this.facing }
  }
  toolText(p: Point) {
    const t = this.tool
    if (!t) return ''
    const b = this.plan?.building
    if (t === 'gable')
      return (
        (this.frontage === 1 ? 'Giebelhaus' : this.frontage + ' Häuser') + ' · ' + this.frontage * 6 + ' Wohnplätze'
      )
    if (b)
      return (
        buildingName(this, b.kind) +
        ' · ' +
        (b.vein != null
          ? metals[b.vein] + 'ader · '
          : b.catch
            ? (b.kind === 'hunter' ? deer : shoal)(b.catch) + ' · '
            : groundNote(b.kind, b.rich)
              ? groundNote(b.kind, b.rich).split(' · ')[0] + ' · '
              : '') +
        Math.ceil(b.travel / 10) +
        (this.state.realm ? ' Sek. zum Lager' : ' Sek. zum Markt') +
        (stenchNote(this, b.kind, p) ? ' · ' + stenchNote(this, b.kind, p) : '')
      )
    if (!lineTool(t)) return buildingName(this, t as Kind) + ' · ' + labelAt(this, p)
    if (!this.from) return 'Anfang setzen'
    const d = dist(this.from, p),
      n = Math.ceil(d / 2)
    return (
      d.toFixed(1).replace('.', ',') +
      ' Schritt · ' +
      (this.plan
        ? describe(this.plan.price)
        : t === 'road'
          ? 'bis ' + Math.ceil(d / 3) + ' Stein'
          : t === 'gate'
            ? '3 Holz · 2 Stein'
            : t === 'stone'
              ? 2 * n + ' Stein'
              : n + ' Holz')
    )
  }
  // A finger covers the site during a tap. Leave the model and its price
  // in view until the player taps it again or approves the order above.
  touchPlace(at: Point) {
    if (!this.tool) return
    if (this.tool === 'ring') this.girdle.touch(at)
    else if (lineTool(this.tool) && !this.from) void this.place(at, false)
    else if (this.mark && dist(at, this.mark) < 0.53) void this.place(this.mark, false)
    else {
      this.leftEnd = undefined
      this.pointer = this.mark = lineTool(this.tool) ? at : this.lots.settle(at)
      this.hud.draw()
    }
  }
  async place(at: Point, repeat: boolean) {
    const t = this.tool
    if (!t) return
    if (t === 'ring') this.girdle.touch(at)
    else if (lineTool(t)) {
      if (!this.from) {
        const issue = anchorIssue(this, at, t)
        if (issue) {
          this.fail(issue)
          return
        }
        this.from = at
      } else {
        const a = this.from
        const cmd: Command = fortType(t) ? { type: 'wall', kind: t, a, b: at } : { type: 'road', a, b: at }
        if (await this.command(cmd)) {
          this.from = at
          if (this.mark === at) this.pointer = this.mark = null
        }
      }
    } else if (await this.command(this.buildOrder(t as Kind, (at = this.lots.settle(at))))) {
      if (!repeat || t === 'smithy' || t === 'stable') this.clear()
      this.ping = { at, ts: performance.now() }
    }
    this.hud.draw()
  }
  private async inscribe(site: number, id: string) {
    const field = document.getElementById(id) as HTMLInputElement | null
    if (!field) return false
    const name = field.value.trim().normalize('NFC').replace(/ +/g, ' ')
    if (name === stronghold(this.state, this.side, site)) return true
    if (!/^\p{L}+(?:[ -]\p{L}+)*$/u.test(name) || [...name].length > 22) {
      this.hud.notify(
        'Wählt bis zu 22 Buchstaben. Zwischen den Worten darf ein Abstand oder ein Bindestrich stehen.',
        true
      )
      field.focus()
      return false
    }
    const ok = await this.command({ type: 'name', site, name })
    if (!ok) field.focus()
    else this.autosave()
    return ok
  }
  private async enter() {
    if (!this.hasChronicle && this.intro && this.state.realm && !(await this.inscribe(0, 'inheritance'))) return
    const first = !this.hasChronicle
    this.intro = false
    this.modal = null
    this.world.arrive(false)
    if (first && !matchMedia('(prefers-reduced-motion: reduce)').matches) this.world.glide()
    if (this.hasChronicle && this.returnView) {
      this.world.goal = { ...this.returnView }
      this.world.updateCamera(0, true)
    }
    this.lastTime = this.lastFrame = performance.now()
    this.autosave()
  }
  async act(id: string) {
    // The valley may still be surveyed when somebody moves in. He waits.
    if (id === 'enter') for (let i = 0; this.busy && i < 200; i++) await new Promise(r => setTimeout(r, 50))
    if (this.busy || this.edition.applying) return
    const [key, v] = id.split(':'),
      n = Number(v)
    this.sound.cue('click')
    if (key !== 'hide') this.hidden = false
    if (key !== 'almanac') this.almanac = false
    if (key !== 'stores') this.stores = false
    switch (key) {
      case 'stores':
        this.stores = !this.stores
        break
      case 'explore':
        await this.explore(landNumber(v))
        break
      case 'temper':
        if (!!n !== !!this.state.calm && this.intro && !this.hasChronicle && this.state.realm) {
          this.still = !!n
          await this.explore(this.state.seed)
        }
        break
      case 'inspire':
        propose(this, v)
        break
      case 'rename':
        this.nameSite = n
        this.show('name')
        break
      case 'inscribe':
        if (this.modal === 'name' && (await this.inscribe(this.nameSite, 'castle-name'))) this.dismiss()
        break
      case 'enter':
        await this.enter()
        break
      case 'suggest':
        this.desk.told = Math.max(this.desk.told, this.state.realm?.chapter ?? -1)
        await suggest(this)
        break
      case 'heard':
        this.desk.told = Math.max(this.desk.told, this.state.realm?.chapter ?? 0)
        break
      case 'door':
        this.enterDoor(v as Door)
        break
      case 'shelf':
        if (this.panel !== 'build') this.clear()
        this.panel = 'build'
        this.shelf = n
        break
      case 'almanac':
        this.almanac = !this.almanac
        break
      case 'chart':
        this.chartOpen = !this.chartOpen
        break
      case 'pace':
        if (this.net) break
        this.speed = this.speed === 1 ? 2 : this.speed === 2 ? 4 : 1
        this.paused = false
        break
      case 'letter': {
        const name = id.slice(7)
        if (!this.open.some(m => m.id === name)) break
        if (!this.desk.read.includes(name)) this.desk.read = [...this.desk.read, name].slice(-200)
        this.matter = name
        this.show('post')
        break
      }
      case 'entrust': {
        const m = this.modal === 'post' && this.open.find(m => m.id === this.matter)
        const choice = m && entrusted(this, m)
        if (!choice) break
        await this.act(choice.act)
        if (!this.modal) this.hud.notify('Der Vogt wählt: ' + choice.label + '.')
        break
      }
      case 'wed':
        this.gift = id.split(':')[2] as Gift
        await this.act('serve:marry:' + n)
        break
      case 'book':
        if (this.modal) this.dismiss()
        this.clear()
        this.leaf = v as Leaf
        this.panel = 'goal'
        break
      case 'propose':
        if (this.leaf === 'seals' && (n === 0 || n === 1)) this.proposal = n
        break
      case 'appeal':
        this.clear()
        this.petitionHouse = n
        this.leaf = 'requests'
        this.panel = 'goal'
        break
      case 'seal':
      case 'family':
        this.clear()
        this.family = n
        this.leaf = key === 'seal' ? 'seals' : 'houses'
        this.panel = 'goal'
        break
      case 'gift':
        this.gift = v as Gift
        break
      case 'visit': {
        const p = this.catalog.march?.places[n]
        if (!p) break
        const ids = this.ids
        this.dismiss()
        this.inspect({ type: 'place', index: n, side: 0 })
        this.party = ids
        this.world.lookAt(p.at, 33)
        this.world.goal.tilt = 0.67
        break
      }
      case 'map-relief':
        this.dismiss()
        this.clear()
        if (this.state.realm?.attack) this.world.lookAt(this.state.realm.attack.goal, 37)
        break
      case 'look-raid':
      case 'relief':
      case 'repel':
      case 'send': {
        const attack = this.state.realm?.attack
        const inField = this.state.squads.find(u => u.id === n && u.side === 1)
        const at = key === 'send' ? this.catalog.march?.places[n]?.door : key === 'repel' ? inField?.at : attack?.goal
        if (!at) break
        if (key === 'look-raid') this.layAside()
        else {
          const ids = key === 'relief' ? reliefOrder(this) : this.ids.length ? this.ids : lookupCompany(this, at)
          if (!ids.length) {
            this.hud.notify('Die Wache erholt sich am Tor.', true)
            break
          }
          if (
            !(await this.command({
              type: 'march',
              at,
              ids,
              target: key === 'repel' ? { kind: 'squad', id: n } : undefined,
            }))
          )
            break
          this.layAside()
          this.hud.notify(key === 'relief' ? 'Die Wache eilt zu Hilfe.' : 'Die Wache bricht auf.')
        }
        if (key === 'send') {
          this.panel = 'place'
          this.placeIndex = n
        } else this.clear()
        this.world.lookAt(at, 39)
        this.world.goal.tilt = 0.78
        this.ping = { at, ts: performance.now() }
        break
      }
      case 'serve': {
        const i = Number(id.split(':')[2]),
          deed = law(v, i, this.gift, Number(id.split(':')[3]))
        if (!deed || !(await this.command({ type: 'deed', deed }))) break
        this.layAside()
        if (v === 'hear') {
          this.clear()
          this.leaf = 'requests'
          this.panel = 'goal'
          this.petitionHouse = i
        }
        if (v === 'seal') this.proposal = null
        if (v === 'tourney' || v === 'marry') {
          this.clear()
          this.world.toFeast(this.state)
          this.sound.cue('win')
        }
        if (v === 'claim' && this.catalog.march?.places[i]?.kind === 'ruin')
          this.world.lookAt(this.catalog.march.places[i].at, 29)
        break
      }
      case 'ease':
        await this.command({ type: 'deed', deed: { act: 'ease', on: !this.state.calm } })
        break
      case 'duty':
        await this.command({
          type: 'deed',
          deed: { act: 'steward', duty: v as Duty, on: !this.state.realm?.steward[v as Duty] },
        })
        break
      case 'folk': {
        const site = Number(id.split(':')[2])
        if (v === 'visit' && this.town.buildings[site]) {
          this.folk.close()
          this.inspect({ type: 'building', side: this.side, index: site })
          this.world.lookAt(this.town.buildings[site].at)
        } else if (v === 'follow' && this.folk.current) {
          const at = this.folk.whereabouts(this.folk.current)
          if (!at) break
          this.clear()
          this.world.lookAt(at, Math.min(this.world.goal.distance, 11))
          this.world.goal.tilt = Math.min(this.world.goal.tilt, 0.52)
          this.following = { who: 'person', id: this.folk.current }
        }
        break
      }
      case 'unfollow':
        this.releaseView()
        break
      case 'follow': {
        const id = n || this.ids[0]
        const u = this.units.find(u => u.id === id && u.hp)
        if (u) {
          this.clear()
          this.world.lookAt(u.at, 20)
          this.following = { who: 'squad', id }
        }
        break
      }
      case 'protect-pilgrims':
      case 'follow-pilgrims': {
        const w = this.state.realm?.parish.people
        if (!w) break
        if (key === 'protect-pilgrims') {
          const u = readyCompany(this, w.at)
          if (!u) {
            this.hud.notify('Die Wache erholt sich am Burgtor.', true)
            break
          }
          const bandit = this.state.squads.find(v => v.side === 1 && v.hp && dist(v.at, w.at) < 7)
          if (
            !(await this.command({
              type: 'march',
              ids: [u.id],
              at: bandit?.at ?? w.at,
              target: bandit ? { kind: 'squad', id: bandit.id } : undefined,
            }))
          )
            break
        }
        this.clear()
        this.world.lookAt(w.at, 16)
        this.world.goal.tilt = 0.54
        this.following = { who: 'pilgrim', id: w.place }
        break
      }
      case 'escort':
      case 'locate-wagon': {
        const w = this.state.realm?.wagons.find(q => q.quest.id === n)
        if (!w) break
        if (key === 'escort') {
          const guard = readyCompany(this, w.at)
          if (guard) await this.command({ type: 'deed', deed: { act: 'escort', id: n, squad: guard.id } })
        } else {
          this.clear()
          this.world.lookAt(w.at, 23)
          if (w.quest.task !== 'watch') this.following = { who: 'wagon', id: n }
        }
        break
      }
      case 'celebrate':
        this.clear()
        this.world.toFeast(this.state)
        break
      case 'home':
        this.dismiss()
        this.clear()
        this.world.reset()
        break
      case 'panel':
        if (this.modal) this.dismiss()
        this.openPanel(v as Panel)
        break
      case 'dialog':
        this.show(v as Dialog)
        break
      case 'close':
        this.clear()
        break
      case 'dismiss':
        this.dismiss()
        break
      case 'hide':
        if (this.modal) this.dismiss()
        this.hidden = !this.hidden
        break
      case 'pause':
        if (!this.net) this.paused = !this.paused
        break
      case 'speed':
        this.speed = n
        this.paused = false
        break
      case 'site': {
        const b = this.town.buildings[n]
        if (b) {
          if (this.modal) this.dismiss()
          this.inspect({ type: 'building', side: this.side, index: n })
          this.world.lookAt(b.at, Math.min(38, this.world.goal.distance))
        }
        break
      }
      case 'houses':
        if (this.tool === 'gable') {
          this.frontage = clamp(this.frontage + n, 1, 8)
          if (this.leftEnd && this.mark)
            this.pointer = this.mark = beside(this.leftEnd, this.facing ?? 0, 1 - this.frontage)
        }
        break
      case 'beside-left':
      case 'beside-right': {
        const b = this.town.buildings[n]
        if (b?.kind !== 'gable') break
        this.clear()
        this.tool = 'gable'
        this.facing = Math.round(((b.bearing ?? 0) * 4) / Math.PI) % 8
        const sign = key === 'beside-left' ? -1 : 1
        let next = beside(b.at, this.facing, sign)
        while (this.town.buildings.some(h => h?.kind === 'gable' && dist(h.at, next) < 0.1))
          next = beside(next, this.facing, sign)
        this.mark = this.pointer = next
        if (sign < 0) this.leftEnd = next
        this.world.lookAt(next, Math.max(14, this.world.goal.distance))
        break
      }
      case 'turn': {
        if (!this.tool || lineTool(this.tool)) break
        this.leftEnd = undefined
        const current =
          this.facing ?? Math.round(((this.plan?.building?.bearing ?? this.world.goal.yaw) * 4) / Math.PI)
        this.facing = (current + 9) % 8
        break
      }
      case 'build-here':
        if (this.mark) await this.place(this.mark, false)
        break
      case 'tool': {
        if (greatIssue(this, v as Kind) === 'Baumeister nötig') {
          this.show('masters')
          break
        }
        this.layAside()
        const from = this.tool && fortType(this.tool) && fortType(v as Tool) ? this.from : null
        this.clear()
        this.tool = v as Tool
        if (this.tool === 'gable') this.facing = this.side * 4
        // A narrow phone needs a wider view to see the whole ring.
        if (v === 'ring')
          this.world.lookAt(this.town.buildings[0]!.at, Math.max(this.touch ? 84 : 62, this.world.goal.distance))
        this.from = from
        break
      }
      case 'go':
        this.focus(v)
        break
      case 'orbit':
        if (v === 'north') this.world.goal.yaw = 0
        else if (v === 'above' || v === 'below') this.world.orbit(0, v === 'above' ? 0.152 : -0.152)
        else this.world.orbit(((v === 'left' ? -1 : 1) * Math.PI) / 6)
        break
      case 'zoom':
        this.input.zoom(v === 'in' ? 0.8 : 1.25)
        break
      case 'reset':
        this.releaseView()
        this.world.reset()
        break
      case 'assign':
      case 'recall':
        this.group(n, key === 'assign')
        break
      case 'gather':
        if (v === 'ready') this.selectUnits(this.gather ?? [])
        else this.gather = this.gather ? undefined : []
        break
      case 'extend':
        this.extend = !this.extend
        break
      case 'unit': {
        if (this.gather) {
          this.gather = this.gather.includes(n) ? this.gather.filter(id => id !== n) : [...this.gather, n]
          break
        }
        const u = this.units.find(u => u.id === n)
        if (u) {
          this.selectUnits([n])
          this.world.lookAt(u.at)
        }
        break
      }
      case 'station':
        await this.station(Number(id.split(':')[2]), n)
        break
      case 'withdraw':
        await this.command({ type: 'withdraw', id: n })
        break
      case 'troops':
        this.selectUnits(this.units.map(u => u.id))
        break
      case 'attack':
        await this.march(homes[1 - this.side], { kind: 'castle' })
        break
      case 'retreat':
        this.extend = false
        await this.march(mirror([-5, -4.25], this.side))
        break
      case 'form':
        await this.command({ type: 'form', ids: this.ids, formation: v as Formation })
        break
      case 'hold':
      case 'guard':
        this.extend = false
        await this.command({ type: key, ids: this.ids })
        break
      case 'toggle':
      case 'pave':
        await this.command({ type: key, site: n })
        break
      case 'demolish': {
        const b = this.town.buildings[n]
        if (b && built(b)) {
          this.erase = n
          this.show('erase')
        } else if (await this.command({ type: 'demolish', site: n })) this.clear()
        break
      }
      case 'confirm-farewell':
        this.dismiss()
        if (this.selected?.type === 'building' && this.selected.side === this.side)
          await this.command({ type: 'deed', deed: { act: 'leave', site: this.selected.index } })
        break
      case 'confirm-erase':
        this.dismiss()
        if (await this.command({ type: 'demolish', site: this.erase })) this.clear()
        break
      case 'appoint': {
        const master = this.catalog.march?.works.masters[n]
        if (!master || !(await this.command({ type: 'deed', deed: { act: 'appoint', master: n } }))) break
        void speak(master.key + '_01')
        this.dismiss()
        break
      }
      case 'dismiss-master':
        if (await this.command({ type: 'deed', deed: { act: 'dismiss' } })) this.dismiss()
        break
      case 'answer': {
        if (v === 'toast') {
          // A present, no answer: the letter stays open and shows the merry host.
          await this.command({ type: 'deed', deed: { act: 'toast', wine: id.split(':')[2] === 'wine' } })
          break
        }
        const plan = v === 'gate' || v === 'train' ? v : undefined
        if (!(await this.command({ type: 'deed', deed: { act: 'answer', pay: v === 'pay', plan } }))) break
        if (v !== 'pay') {
          this.dismiss()
          this.hud.notify(
            plan === 'gate'
              ? 'Der Vogt ruft die Wache ans Tor, sobald sie kommen.'
              : plan === 'train'
                ? 'Der Vogt lauert dem Proviantzug auf.'
                : 'Der Bote reitet mit Eurer Antwort davon. Sie ist kurz.'
          )
        }
        break
      }
      case 'heed':
        // A piece of advice at the end of a letter: put it away and go there.
        if (this.modal) this.dismiss()
        await this.act(id.slice(5))
        break
      case 'rally': {
        const ids = this.units.filter(u => u.hp && !engine(u.kind) && u.station === null).map(u => u.id)
        if (!ids.length) this.hud.notify('Die Wache erholt sich am Tor.', true)
        else if (await this.command({ type: 'march', ids, at: rallyPoint })) this.hud.notify('Alle Mann ans Tor!')
        break
      }
      case 'advice':
        unfoldAdvice()
        break
      case 'feud-look': {
        const f = this.state.realm?.feuds.current
        if (!f) break
        if (f.stage === 'declared') {
          this.show('feud')
          break
        }
        const at = hostAt(this, f)
        if (!at) break
        if (this.modal) this.dismiss()
        if (!this.ids.length) this.clear()
        this.world.lookAt(at, 30)
        this.world.goal.tilt = Math.max(this.world.goal.tilt, 0.62)
        break
      }
      case 'leaf':
      case 'bough':
        lindenPick(key, n)
        break
      case 'charter':
        readCharter(n)
        this.show('charter')
        break
      case 'bestow':
        // Sealed: back to the bough, where the letter now hangs.
        if (
          await this.command({ type: 'deed', deed: { act: 'bestow', guild: n, option: Number(id.split(':')[2]) } })
        ) {
          lindenPick('bough', n)
          this.show('linden')
        }
        break
      case 'trust': {
        const on = !this.state.realm?.linden.trusted[n]
        await this.command({ type: 'deed', deed: { act: 'entrust', guild: n, on } })
        break
      }
      case 'refine':
        await this.command({ type: 'deed', deed: { act: 'refine', site: n } })
        break
      case 'build-at':
        // Straight to the best place for this house, with nothing in the way.
        if (greatIssue(this, v as Kind) === 'Baumeister nötig') {
          this.show('masters')
          break
        }
        if (this.modal) this.dismiss()
        await this.lots.lead(v as Kind)
        break
      case 'lead':
        if (this.tool && !lineTool(this.tool)) await this.lots.lead(this.tool as Kind)
        break
      case 'parley':
        // Marked before the deed: the new state arrives before the command returns.
        answered(this, n)
        if (await this.command({ type: 'deed', deed: { act: 'parley', choice: n } })) this.dismiss()
        else answered(this, -1)
        break
      case 'plot-free':
      case 'plot-look': {
        const at = plotSpot(this, key === 'plot-free' ? 'den' : v, Number(id.split(':')[2]))
        if (this.modal) this.dismiss()
        if (!at) break
        // Companies in hand stay in hand, or the way there would cost them.
        if (!this.ids.length) this.clear()
        this.world.lookAt(at, key === 'plot-free' ? 34 : 26)
        this.world.goal.tilt = Math.max(this.world.goal.tilt, 0.62)
        break
      }
      case 'plot-wait':
        this.dismiss()
        this.hud.notify(waitWord(this))
        break
      case 'craft': {
        const recipe = Number(id.split(':')[2])
        const b = this.town.buildings[n]
        if (!b) break
        await this.command({ type: 'craft', site: n, recipe: recipe < 0 || b.craft === recipe ? null : recipe })
        break
      }
      case 'teach':
        await this.command({ type: 'teach', id: n, school: id.split(':')[2] as School })
        break
      case 'rework':
        await this.command({ type: 'rework', id: n, work: id.split(':')[2] as Work })
        break
      case 'ring':
        await this.girdle.act(v)
        break
      case 'petrify':
        if (await this.command({ type: 'petrify' })) this.hud.notify('Die Maurer holen Stein.')
        break
      case 'open':
      case 'raze':
      case 'remove':
        if (key === 'raze' && this.modal) this.dismiss()
        if ((await this.command({ type: key, id: n })) && key === 'raze') this.clear()
        break
      case 'trade':
        await this.command({ type: 'trade', deal: n })
        break
      case 'provide': {
        const p = provisions(this)
        for (let k = 0; p && k < p.times; k++) if (!(await this.command({ type: 'trade', deal: p.deal }))) break
        break
      }
      case 'equip':
        await this.command({ type: 'equip', id: n, job: id.split(':')[2] as Job })
        break
      case 'job':
        await this.command({ type: 'order', job: v as Job })
        break
      case 'cancel':
        await this.command({ type: 'cancel', slot: n })
        break
      case 'horn':
        if (await this.command({ type: 'horn' })) {
          this.clear()
          this.focus('raid')
        }
        break
      case 'envoy':
        await this.command({ type: 'envoy' })
        break
      case 'claim':
        if (this.net && this.status === 'paused' && this.claimIn === 0) {
          this.net.send({ type: 'claim' })
          this.lastPoll = 0
        }
        break
      case 'surrender':
        this.show('surrender')
        break
      case 'confirm-surrender':
        this.dismiss()
        await this.command({ type: 'surrender' })
        break
      case 'continue':
        if (await this.command({ type: 'continue' })) {
          this.clear()
          this.dismiss()
        }
        break
      case 'save': {
        const ok = write(SAVE, this.pack())
        this.hud.notify(
          ok ? 'Der Schreiber hat Eure Chronik versiegelt.' : 'Der Schreiber findet keinen Platz in der Chronik.',
          !ok
        )
        if (ok) {
          this.autosave()
          this.dismiss()
        }
        break
      }
      case 'excerpt':
        if (!this.room && !this.net && stories[n]) {
          this.story = n
          this.show('story')
        }
        break
      case 'story': {
        const sample = stories[this.story]
        if (this.modal !== 'story' || this.room || this.net || !sample) break
        const previous = this.intro && !this.hasChronicle ? null : this.pack()
        // The two sample chapters have no volume of their own. Keep the
        // player's active book before switching, even when storage is tight.
        if (previous && !shelve(previous)) {
          this.warnScribe()
          break
        }
        await this.transition(async () => {
          await this.solo('realm', await sample.book())
          this.panel = 'goal'
          this.leaf = sample.leaf
          this.world.lookAt([-6.3, -4.4], 39)
          this.world.goal.yaw = -0.307
          this.world.goal.tilt = 0.59
          this.world.updateCamera(0, true)
          if (!write(AUTO, this.pack())) this.warnScribe()
        })
        break
      }
      case 'start':
        if (v === 'realm' && this.intro && !this.hasChronicle && this.state.mode === 'realm') {
          await this.enter()
          break
        }
        await this.changeChapter(v as Mode)
        break
      case 'load': {
        const raw = books()[n]
        if (raw) await this.changeChapter('realm', raw)
        break
      }
      case 'bind-book':
        await this.bindBook()
        break
      case 'copy-book':
        await this.copyBook(n)
        break
      case 'drop-book':
        // The first tap asks, the second one does it.
        if (this.doomed === n) {
          discard(n)
          this.doomed = -1
        } else this.doomed = n
        break
      case 'read-book':
        document.getElementById('book-file')?.click()
        break
      case 'quit':
        await this.quit()
        break
      case 'probe':
        if (this.net) break
        this.autosave()
        passage.free = true
        location.assign('?probe')
        break
      case 'edition':
        if (v === 'later') this.edition.hide()
        if (v === 'check') await this.edition.check()
        if (v === 'install') await this.edition.install()
        if (v === 'adopt' && this.modal === 'herald' && !this.net && !this.letter) {
          if (!this.intro && !write(AUTO, this.pack())) {
            this.fail('Der Schreiber kann Eure Chronik nicht sichern. Die alte Ausgabe bleibt offen.')
            break
          }
          try {
            await this.edition.adopt()
          } catch (e) {
            const message = error(e)
            this.fail(
              /^(Der |Die |Schließt |Beendet )/.test(message)
                ? message
                : 'Der Herold konnte die Ausgabe nicht übernehmen.'
            )
          }
        }
        break
      case 'brief':
        if (v === 'write') await this.exchange()
        if (v === 'open') document.getElementById('letter-file')?.click()
        if (v === 'save') this.letter?.save()
        if (v === 'copy' && this.letter) {
          try {
            await navigator.clipboard.writeText(this.letter.paper)
            this.hud.notify('Die Abschrift ist bereit. Fügt sie in Euren Botenbrief ein.')
          } catch {
            this.hud.notify('Die Abschrift misslang. Wählt „Brief mitnehmen“.', true)
          }
        }
        if (v === 'share' && this.letter) {
          try {
            await navigator.share({ text: this.letter.paper })
          } catch (e) {
            if (!(e instanceof DOMException && e.name === 'AbortError'))
              this.hud.notify('Wählt „Brief mitnehmen“ und reicht den Brief selbst weiter.', true)
          }
        }
        break
      case 'host':
        await this.host()
        break
      case 'gate':
        if (v === 'retry') await this.retryGate()
        else this.home()
        break
      case 'link':
        try {
          await navigator.clipboard.writeText(this.net?.host?.link ?? '')
          this.hud.notify('Der Link ist abgeschrieben. Schickt ihn Eurem Gast.')
        } catch {
          this.hud.notify('Die Abschrift misslang. Zeigt dem Gast das Zeichen.', true)
        }
        break
      case 'leave':
        await this.leave()
        break
      case 'land':
        this.settings.startLand = v as Settings['startLand']
        break
      case 'truce':
        this.settings.truce = n
        break
      case 'rules':
        this.settings.banners = v === 'banner'
        break
      case 'banner':
        if (this.panel === 'goal') this.clear()
        this.world.goal.tilt = Math.max(this.world.goal.tilt, n === 1 ? 0.865 : 1.027)
        this.world.lookAt(this.catalog.posts[n], 36)
        break
      case 'take':
        await this.march(this.catalog.posts[n])
        break
      case 'sound':
      case 'music': {
        if (key === 'music') {
          this.settings.music = !this.settings.music || !this.settings.sound
          if (this.settings.music) this.settings.sound = true
        } else this.settings.sound = !this.settings.sound
        if (this.settings.sound) this.sound.unlock()
        this.applySound()
        this.sound.cue('ready')
        break
      }
      case 'ear':
        this.settings.phones = v === 'phones'
        this.applySound()
        break
      case 'full':
        try {
          await frameOf.whole(!frameOf.shown)
        } catch {
          this.hud.notify('Der Blick lässt sich hier nicht weiter öffnen.', true)
        }
        break
      case 'tips':
        this.settings.tips = !this.settings.tips
        break
      case 'calm':
        this.settings.calm = !this.settings.calm
        this.calm()
        break
      case 'blood':
        this.settings.blood = !this.settings.blood
        this.calm()
        break
      case 'quality':
        this.settings.auto = v === 'auto'
        this.paint(this.settings.auto ? suggested() : (v as Quality))
        break
    }
    if (['tips', 'calm', 'blood', 'quality', 'land', 'truce', 'rules', 'sound', 'music', 'ear'].includes(key))
      persist(this.settings)
    this.hud.draw()
  }
}
