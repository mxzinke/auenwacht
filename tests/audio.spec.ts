import { readdirSync } from 'node:fs'
import script from '../src/folk/lines.json' with { type: 'json' }
import durations from '../src/voices.json' with { type: 'json' }
import sounds from '../src/sounds.json' with { type: 'json' }
import { expect, test } from '@playwright/test'
import { hearing, mischief, weapon } from '../src/hearing'
import { Takes } from '../src/recordings'
import { choose } from '../src/folk/lines'
import type { World } from '../src/world/world'
import type { State } from '../src/state'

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
  for (let i = 1; i <= 9; i++) expect(choose('guard', 'bandit', new Set(['raid']), i).trade).toBe('bandit')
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
  const voices = script.map(line => line.id).sort()
  expect(Object.keys(durations).sort()).toEqual(voices)
  expect(Object.values(durations).every(seconds => seconds > 0)).toBe(true)
  expect(names('voice')).toEqual(voices)
  const families = new Set(Object.values(sounds.shots).map(shot => shot.file))
  expect(names('sound')).toEqual([...Object.keys(sounds.beds), ...families].sort())
})
