import { mkdirSync, readFileSync, readdirSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { build } from 'rolldown'
import type { Page } from '@playwright/test'
import script from '../src/folk/lines.json' with { type: 'json' }
import durations from '../src/voices.json' with { type: 'json' }
import sounds from '../src/sounds.json' with { type: 'json' }
import { expect, test } from '@playwright/test'
import { hearing, mischief, weapon } from '../src/hearing'
import { CAP, SHARP } from '../src/space'
import { Takes } from '../src/recordings'
import { choose } from '../src/folk/lines'
import type { World } from '../src/world/world'
import type { State } from '../src/state'
import { doing, postures, rounds, smithing } from '../src/world/labours'

test('Klang · Jede Aufnahme kommt einmal vor, auch an der Grenze keine Wiederholung', () => {
  const takes = new Takes()
  for (const bank of [[1], [1, 2], [1, 2, 3, 4, 5]]) {
    let last = 0
    for (let i = 0; i < 20; i++) {
      const cycle = bank.map(() => takes.pick(bank))
      expect([...cycle].sort()).toEqual(bank)
      if (bank.length > 1) expect(cycle[0]).not.toBe(last)
      last = cycle.at(-1)!
    }
  }
})

test('Klang · Ein genervter Räuber bleibt ein Räuber', () => {
  for (const trade of ['bandit', 'foe'])
    for (let i = 1; i <= 9; i++) {
      const line = choose('bandit_m', trade, new Set(['raid']), i)
      expect(line.voice).toBe('bandit_m')
      // His own trade's lines or those of any rogue, never the other's.
      expect([undefined, trade]).toContain([line.trade].flat()[0])
    }
})

test('Klang · Werkzeug, Kran, Übungsplatz und Lager folgen der sichtbaren Arbeit', () => {
  const world = {
    view: { x: 0, z: 0, distance: 18, yaw: 0 },
    landscape: { zone: () => 0, season: { value: 0 } },
    air: { rain: 0 },
  } as unknown as World
  const site = (kind: string, phase = 'working') => ({ kind, at: [2, 0], phase, on: true, travel: 1, waits: false })
  const crane = site('minster', 'building')
  const shops = [
    'mine',
    'quarry',
    'mason',
    'kiln',
    'smelter',
    'armoury',
    'powder',
    'bakery',
    'fisher',
    'sawmill',
    'brewery',
    'weaver',
    'sheepfold',
    'tavern',
    'press',
    'tannery',
  ]
  const drill = { side: 0, hp: 3, path: [], lesson: { site: 0 } }
  const state = {
    tick: 20,
    towns: [{ buildings: [site('drill', 'ready'), crane, ...shops.map(k => site(k))] }],
    squads: [drill],
    strikes: [],
    realm: { borough: { round: 1 }, feuds: { current: { stage: 'gathered', camp: [-4, 0], attackers: [] } } },
  } as unknown as State
  const { near, around } = hearing(world, state)
  expect(Object.keys(near).sort()).toEqual([...shops, 'camp', 'drill', 'crane'].sort())
  expect(near.camp!.pan).toBeLessThan(0)
  expect(near.mine!.pan).toBeGreaterThan(0)
  expect(near.mine!.beat!.every).toBeCloseTo((2 * Math.PI) / 4.8)
  expect(around.feud).toBe(true)
  expect(around.raid).toBe(false)
  expect(Object.keys(hearing(world, state, 20, 0).near)).toEqual(['camp'])
  crane.waits = true
  state.squads = []
  state.realm!.feuds.current!.stage = 'marching'
  const next = hearing(world, state)
  expect(Object.keys(next.near).sort()).toEqual(shops.sort())
  expect(next.around.raid).toBe(true)
  state.realm!.borough.round = 0
  expect(hearing(world, state).near.tavern).toBeUndefined()
  state.towns[0].buildings = [site('market', 'ready')] as unknown as State['towns'][number]['buildings']
  state.towns[0].hunger = 2
  expect(Object.keys(hearing(world, state).near)).toEqual(['market'])
  state.towns[0].hunger = 3
  expect(Object.keys(hearing(world, state).near)).toEqual(['lean'])
  world.view.x = 150
  expect(hearing(world, state).near).toEqual({})
})

test('Klang · Auf der Baustelle klingt der Hammer, wenn er sichtbar trifft', () => {
  const world = {
    view: { x: 0, z: 0, distance: 18, yaw: 0 },
    landscape: { zone: () => 0, season: { value: 0 } },
    air: { rain: 0 },
  } as unknown as World
  const duration = 300
  const house = { kind: 'house', at: [2, 0], phase: 'building', on: true, travel: 1, waits: false, duration, left: 0 }
  const state = { tick: 20, towns: [{ buildings: [house] }], squads: [], strikes: [] } as unknown as State
  const heard = new Set<string>()
  for (let left = duration; left > 0; left -= 2) {
    house.left = left
    const site = hearing(world, state).near.site!
    heard.add(site.work!)
    // A beat only while a hammer, a mallet or an adze is swung, and only for as long.
    if (site.beat) {
      expect(['hammer', 'mallet', 'hew']).toContain(site.work)
      expect(site.beat.every).toBeCloseTo((2 * Math.PI) / 4.8)
      expect((site.beat.until! - site.beat.at) / 1000).toBeGreaterThan(-site.beat.every)
    } else expect(['saw', 'still']).toContain(site.work)
  }
  expect([...heard].sort()).toEqual(['hammer', 'mallet', 'still'])
  house.waits = true
  expect(hearing(world, state).near.site).toBeUndefined()
})

test('Klang · Die Schläge der Handwerker fallen, wenn das Werkzeug unten ist', () => {
  const heard = new Set<string>()
  for (const shop of [smithing([1.6, 1.5]), rounds.woodcutter!, rounds.quarry!, rounds.mason!])
    for (let t = 0; t < 200; t += 0.37) {
      const job = doing(shop, t, 1.3)
      if (!job.every || job.next! >= job.left) continue
      heard.add(job.act)
      const height = (at: number) => postures[job.act](0, at + 1.3).right![1]
      const blow = t + job.next!
      // Down when it sounds, still high a moment before.
      expect(height(blow)).toBeLessThan(height(blow - job.every * 0.08))
      expect(height(blow)).toBeLessThan(height(blow + job.every * 0.06))
      expect(job.next!).toBeLessThanOrEqual(job.every)
    }
  expect([...heard].sort()).toEqual(['chop', 'dress', 'forge', 'hew'])
})

test('Klang · Geschosse treffen nach sechs Schritten und am Ziel ein', () => {
  const hit = { at: 100, from: [-5, 0], to: [4, 0] } as State['strikes'][number]
  for (const arm of ['ball', 'bolt', 'pitch', 'arrow'] as const) {
    const { sounds } = weapon({ ...hit, arm }, 102, 2)
    expect(sounds[0][3]).toBe(hit.from)
    expect(sounds[1][3]).toBe(hit.to)
    expect(sounds[1][2]).toBeCloseTo(0.2)
    expect(weapon({ ...hit, arm }, 107, 1).sounds[1][2]).toBe(0)
  }
  expect(weapon({ ...hit, arm: 'bolt' }, 100, 1).sounds.map(b => b[0])).toEqual(['bolt', 'boltHit', 'span'])
  expect(weapon({ ...hit, arm: 'ball' }, 100, 1).sounds.map(b => b[0])).toEqual(['shot', 'stone'])
  expect(weapon({ ...hit, arm: 'pitch' }, 100, 1).sounds.map(b => b[0])).toEqual(['boil', 'pour'])
  expect(weapon({ ...hit, arm: 'blade' }, 100, 1).sounds[0][2]).toBeCloseTo(0.1)
})

test('Klang · Umtriebe verraten sich erst, wenn jemand sie bemerkt hat', () => {
  const scene = (current: object | null, blazes: object[] = []) =>
    ({ realm: { plots: { current, blazes } }, towns: [{ buildings: [{}] }] }) as unknown as State
  const names = (a: State, b: State) => mischief(a, b).map(m => m[0])
  const thief = { id: 1, kind: 'thieves', step: 'creeping', at: [3, 0], seen: false, clue: 0 }
  expect(names(scene(null), scene(thief))).toEqual([])
  expect(names(scene(thief), scene({ ...thief, seen: true }))).toEqual(['alarmdog'])
  expect(names(scene({ ...thief, seen: true }), scene({ ...thief, seen: true }))).toEqual([])
  const cart = { ...thief, kind: 'casks', step: 'asking' }
  expect(names(scene(cart), scene(cart))).toEqual(['barrel'])
  expect(names(scene(cart), scene({ ...cart, clue: 1 }))).toEqual([])
  const fire = (heat: number) => scene(null, [{ site: 0, at: [2, 0], heat }])
  expect(names(fire(30), fire(32))).toEqual([])
  expect(names(fire(30), fire(24))).toEqual(['quench'])
  expect(names(fire(2), scene(null))).toEqual(['quench'])
  const pack = (step: string | null) =>
    ({ realm: { wild: { pack: step && { step, at: [9, 0] } } }, towns: [{ buildings: [] }] }) as unknown as State
  expect(names(pack(null), pack('stalking'))).toEqual(['howl'])
  expect(names(pack('stalking'), pack('stalking'))).toEqual([])
  expect(names(pack('stalking'), pack('feeding'))).toEqual(['alarmdog'])
  expect(names(pack('feeding'), pack('fleeing'))).toEqual([])
})

test('Klang · Textbuch, Laufzeiten und Aufnahmen sind vollständig', () => {
  const names = (folder: string) =>
    readdirSync('public/' + folder)
      .filter(file => file.endsWith('.mp3'))
      .map(file => file.slice(0, -4))
      .sort()
  // The steward speaks every line of his. The villagers may have lines that
  // nobody has recorded yet: they stay a speech bubble.
  const recorded = Object.keys(durations).sort()
  const lines = script.map(line => line.id)
  expect(recorded.filter(id => !lines.includes(id))).toEqual([])
  expect(lines.filter(id => id.startsWith('steward_') && !recorded.includes(id))).toEqual([])
  expect(Object.values(durations).every(seconds => seconds > 0)).toBe(true)
  expect(names('voice')).toEqual(recorded)
  const families = new Set(Object.values(sounds.shots).map(shot => shot.file))
  expect(names('sound')).toEqual([...Object.keys(sounds.beds), ...families].sort())
})

// ——— Raumklang: scenes rendered offline in the browser, measured without loudspeakers ———

type Stage = typeof import('./klang/stage')
test.describe('Raumklang', () => {
  test.describe.configure({ mode: 'serial' })
  let page: Page
  const stage = <K extends keyof Stage>(name: K, ...args: Parameters<Stage[K]>) =>
    page.evaluate(
      ([name, args]) =>
        (window as unknown as { Stage: Record<string, (...a: unknown[]) => unknown> }).Stage[name](...args),
      [name, args] as const
    ) as Promise<Awaited<ReturnType<Stage[K]>>>

  test.beforeAll(async ({ browser }) => {
    const { output } = await build({
      input: 'tests/klang/stage.ts',
      write: false,
      logLevel: 'silent',
      output: { format: 'iife', name: 'Stage' },
    })
    page = await browser.newPage()
    await page.setContent('<!doctype html><title>Klang</title>')
    await page.addScriptTag({ content: output[0].code })
    const shots = [
      'anvil',
      'anvilTap',
      'babble',
      'hammer',
      'hen',
      'hoof',
      'command',
      'sword',
      'shield',
      'thud',
      'shot',
    ]
    const files: Record<string, string> = {}
    for (const shot of shots) {
      const file = sounds.shots[shot as keyof typeof sounds.shots].file
      files[file] ??= readFileSync(`public/sound/${file}.mp3`).toString('base64')
    }
    for (const bed of ['wind', 'murmur']) files[bed] = readFileSync(`public/sound/${bed}.mp3`).toString('base64')
    files.steward_01 = readFileSync('public/voice/steward_01.mp3').toString('base64')
    await page.evaluate(files => (window as unknown as { Stage: Stage }).Stage.load(files), files)
  })
  test.afterAll(() => page?.close())

  test('Links bleibt links und rechts bleibt rechts, mit Kopfhörern wie mit Lautsprechern', async () => {
    const heard = await stage('sides')
    console.log('Seiten', JSON.stringify(heard))
    for (const ear of ['speakers', 'phones']) {
      const { left, middle, right } = {
        left: heard[ear + ' left'],
        middle: heard[ear + ' middle'],
        right: heard[ear + ' right'],
      }
      expect(left.left - left.right).toBeGreaterThan(6)
      expect(right.right - right.left).toBeGreaterThan(6)
      expect(Math.abs(middle.left - middle.right)).toBeLessThan(1)
    }
  })

  test('Mit der Entfernung leiser und dumpfer', async () => {
    const steps = await stage('distances')
    console.log('Entfernung', JSON.stringify(steps))
    for (let i = 1; i < steps.length; i++) {
      expect(steps[i].level).toBeLessThanOrEqual(steps[i - 1].level + 0.3)
      expect(steps[i].bright).toBeLessThan(steps[i - 1].bright)
    }
    // From 12 to 24 m the law of a point source, about 6 dB, measured below 1 kHz where air takes nothing.
    const [, , twelve, twentyFour, far] = steps
    expect(twelve.low - twentyFour.low).toBeGreaterThan(4.5)
    expect(twelve.low - twentyFour.low).toBeLessThan(7.5)
    expect(twelve.level - far.level).toBeGreaterThan(12)
    expect(steps[0].bright - far.bright).toBeGreaterThan(10)
  })

  test('Aus der Höhe Wind und Gemurmel, beim Anflug einzelne Stimmen und Hämmer', async () => {
    const h = await stage('heights')
    console.log('Anflug', JSON.stringify(h))
    expect(h.single.bottom - h.single.top).toBeGreaterThan(12)
    expect(h.murmur.top).toBeGreaterThan(h.single.top + 6)
    expect(h.murmur.bottom - h.murmur.top).toBeLessThan(12)
    expect(h.wind.top - h.wind.bottom).toBeGreaterThan(6)
  })

  test('Hinter der Kamera und hinter einem Haus gedämpft', async () => {
    const s = await stage('shelter')
    console.log('Abschirmung', JSON.stringify(s))
    expect(s.behind.level).toBeLessThan(s.front.level - 1.5)
    expect(s.behind.bright).toBeLessThan(s.front.bright - 2)
    expect(s.hidden.muffle).toBeGreaterThan(0.4)
    expect(s.hidden.level).toBeLessThan(s.open.level - 2.5)
    expect(s.hidden.bright).toBeLessThan(s.open.bright - 6)
  })

  test('Hall in der Gasse und im Burghof, keiner auf der Wiese, im Schnee trockener', async () => {
    const r = await stage('rooms')
    console.log('Raum', JSON.stringify(r))
    expect(r.meadow.room).toBe(0)
    // Energy of the room against the direct knock, in dB.
    expect(r.meadow.tail).toBeLessThan(-80)
    expect(r.lane.tail).toBeGreaterThan(-20)
    expect(r.yard.tail).toBeGreaterThan(r.lane.tail)
    expect(r['lane in snow'].tail).toBeLessThan(r.lane.tail - 3)
  })

  test('Spricht der Vogt, tritt der Rest sanft zurück, bei Bauern weniger', async () => {
    const d = await stage('ducking')
    console.log('Ducking', JSON.stringify(d))
    expect(d.lord).toBeGreaterThan(3)
    expect(d.villager).toBeGreaterThan(1)
    expect(d.villager).toBeLessThan(d.lord - 1.5)
    expect(Math.abs(d.back)).toBeLessThan(0.5)
    expect(d.fade).toBeGreaterThan(0.1)
    expect(d.step).toBeLessThan(1.5)
  })

  test('Feste Obergrenze, die Nächsten gewinnen, ein Haufen gleicher Hiebe bleibt eine Quelle', async () => {
    const c = await stage('crowd')
    console.log('Obergrenze', JSON.stringify(c))
    expect(c.cap).toBe(CAP)
    expect(c.most).toBeLessThanOrEqual(CAP)
    expect(c.heads).toBeLessThanOrEqual(SHARP)
    expect(c.sharpLasting).toBe(0)
    expect(c.weakestHeard).toBeGreaterThanOrEqual(c.loudestDropped)
    expect(c.crowd.started).toBe(1)
    expect(c.crowd.joined).toBe(29)
    expect(c.crowd.louder).toBeLessThan(4.5)
  })

  test('Verdrängen und Zurückkehren ohne Knacken', async () => {
    const f = await stage('fades')
    console.log('Blenden', JSON.stringify(f))
    expect(f.pushed).toBeLessThan(f.open - 30)
    expect(Math.abs(f.back - f.open)).toBeLessThan(1)
    // A 330 Hz tone moves at most 4.3 % of its peak per sample; a click jumps by far more.
    expect(f.jump).toBeLessThan(0.08)
  })

  test('Die Kamera dreht sich schnell, der Ton knistert nicht', async () => {
    const t = await stage('turns')
    console.log('Drehen', JSON.stringify(t))
    expect(t.speakers).toBeLessThan(0.08)
    expect(t.phones).toBeLessThan(0.08)
  })

  test('Kosten je Sekunde Klang', async () => {
    const ms = await stage('cost')
    console.log('Kosten (ms je s Klang)', JSON.stringify(ms))
    // Places set once a frame cost far less than gliding ones; one room far less than four.
    expect(ms['equalpower live']).toBeLessThan(ms['equalpower glide'])
    expect(ms['HRTF live']).toBeLessThan(ms['HRTF glide'])
    expect(ms.room1).toBeLessThan(ms.rooms4)
  })

  test('Hörproben', async () => {
    test.setTimeout(300000)
    const folder = process.env.PROBEN ?? test.info().outputPath()
    mkdirSync(folder, { recursive: true })
    const save = (name: string, probe: { wav: string }) =>
      writeFileSync(join(folder, name + '.wav'), Buffer.from(probe.wav, 'base64'))
    save('schmied-wandert-kopfhoerer', await stage('smith', true))
    save('schmied-wandert-lautsprecher', await stage('smith', false))
    save('anflug-markt-kopfhoerer', await stage('approach', true))
    save('anflug-markt-lautsprecher', await stage('approach', false))
    save('reitertrupp-kopfhoerer', await stage('riders', true))
    save('reitertrupp-lautsprecher', await stage('riders', false))
    const fight = await stage('battle', true)
    console.log('Gefecht', JSON.stringify(fight.stats))
    save('gefecht-kopfhoerer', fight)
    save('vogt-spricht', await stage('steward'))
    expect(fight.stats.started).toBeLessThan(fight.stats.joined)
  })
})
