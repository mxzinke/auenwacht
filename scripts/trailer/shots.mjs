/** The storyboard. Every shot opens a chronicle, may prepare it with the rules
 * (`craft`), and then either lets the rules run at `speed` ticks a second or
 * shapes the state itself frame by frame (`step`). Camera values are fixed or
 * key frames [second, value]. sun 0 is noon, ±1.6 the horizon, π midnight. */
const guild = 'tests/chroniken/Zunft.auen',
  autumn = 'tests/chroniken/Zunft-im-Herbst.auen',
  tree = 'tests/chroniken/Linde.auen'
const clear = { cloud: 0.12, rain: 0, wet: 0 }

// A town with full stores and a stone ring, a year that suits the picture.
const walled = `
  const t = s.towns[0]
  t.stock = t.stock.map(n => Math.max(n, 190))
  s.realm.feuds.next = s.tick + 20
  s = await film.open(JSON.stringify(s))
  await film.order({ type: 'ring', points: [], kind: 'stone' })
`
// The declared feud against it, \`n\` ticks after the march. Our companies form up outside the gate.
const siege = n => `${walled}
  for (let i = 0; i < 400; i++) {
    s = await film.wait(10)
    if (s.realm.feuds.current?.stage === 'marching') break
    if (s.realm.feuds.current?.arrives - s.tick === 100 || s.realm.feuds.current?.arrives - s.tick === 95) {
      const ids = s.squads.filter(q => !q.side && q.hp > 0 && !q.garrison).map(q => q.id)
      await film.order({ type: 'march', ids, at: [-25, -5], target: null })
    }
  }
  await film.wait(${n})
`
export const shots = {
  // The keep alone at sunrise.
  morgen: {
    seed: 101,
    later: 1500,
    sec: 8,
    at: [-7.5, -10.5],
    d: [
      [0, 34],
      [8, 24],
    ],
    yaw: [
      [0, 2.75],
      [8, 2.45],
    ],
    tilt: [
      [0, 0.2],
      [8, 0.27],
    ],
    sun: [
      [0, 1.5],
      [8, 1.32],
    ],
    night: [
      [0, 0.12],
      [8, 0],
    ],
    sky: { cloud: 0.25, rain: 0, wet: 0 },
  },
  // House by house, from the thaw to late summer.
  wachsen: {
    save: guild,
    sec: 13,
    at: [
      [0, [-7.5, -9]],
      [13, [-8, -9]],
    ],
    d: [
      [0, 38],
      [13, 62],
    ],
    yaw: [
      [0, -0.85],
      [13, -0.15],
    ],
    tilt: [
      [0, 0.45],
      [13, 0.62],
    ],
    sun: [
      [0, -1.15],
      [13, 1.0],
    ],
    sky: clear,
    step: `
      const all = film.all ??= structuredClone(s)
      const castle = all.towns[0].buildings[0].at
      film.order2 ??= all.towns[0].buildings.map((b, i) => ({ i, d: b ? Math.hypot(b.at[0] - castle[0], b.at[1] - castle[1]) + (i * 7 % 5) : 0 }))
        .filter(v => all.towns[0].buildings[v.i]).sort((a, b) => a.d - b.d)
      const next = structuredClone(all)
      next.tick = all.tick + Math.round(1300 + 5200 * u)
      next.squads = []
      const n = film.order2.length
      const list = all.towns[0].buildings.map(() => null)
      film.order2.forEach(({ i }, k) => {
        const f = (u * 1.12 - 0.02 - (k / n) * 0.93) / 0.085
        const b = structuredClone(all.towns[0].buildings[i])
        if (k === 0 || f >= 1) list[i] = b
        else if (f > 0) list[i] = { ...b, phase: 'building', duration: 1000, left: Math.max(1, Math.round(1000 * (1 - f))), waits: false, made: 0 }
      })
      next.towns[0].buildings = list
      world.refresh(next)
      return next`,
  },
  markt: {
    save: guild,
    craft: 's.tick += 2600; return s',
    sec: 4,
    at: [
      [0, [-7, 1]],
      [4, [-6, -2]],
    ],
    d: 13,
    yaw: [
      [0, 0.75],
      [4, 0.45],
    ],
    tilt: 0.36,
    sun: 0.75,
    sky: clear,
  },
  muehle: {
    save: 'docs/chroniken/Die-letzte-Saat.auen',
    sec: 4,
    at: [-1, 5],
    d: [
      [0, 17],
      [4, 14],
    ],
    yaw: [
      [0, 0.1],
      [4, 0.45],
    ],
    tilt: 0.2,
    sun: 0.95,
    sky: clear,
  },
  schenke: {
    save: guild,
    craft: 's.tick += 5000; return s',
    sec: 4,
    at: [4, 1],
    d: [
      [0, 13],
      [4, 11],
    ],
    yaw: [
      [0, 0.6],
      [4, 0.25],
    ],
    tilt: 0.28,
    sun: 1.75,
    night: 0.42,
    sky: clear,
  },
  // One view, one year.
  jahr: {
    save: autumn,
    sec: 9,
    at: [-7.5, -7],
    d: 40,
    yaw: [
      [0, -0.55],
      [9, -0.35],
    ],
    tilt: 0.46,
    sun: 0.75,
    step: `
      const all = film.all ??= structuredClone(s)
      const year = 9600, q = 1.75 + u * 2.6
      const next = { ...all, tick: Math.round((Math.floor(all.tick / year) + q / 4) * year), squads: [] }
      const snow = Math.max(0, Math.min(1, (q - 2.85) / 0.3)) * Math.max(0, Math.min(1, (4.15 - q) / 0.3))
      next.realm = { ...all.realm, sky: { ...all.realm.sky, kind: snow > 0.2 && q < 3.6 ? 'snow' : 'clear', snow: Math.round(80 * snow), wet: 0, since: next.tick - 900, until: next.tick + 3000 } }
      world.forecast = undefined
      world.refresh(next)
      world.climate.depth = 0.62 * snow
      return next`,
  },
  // Tents and fires on the road.
  lager: {
    save: guild,
    craft: `${walled}
      for (let i = 0; i < 400; i++) { s = await film.wait(10); if (s.realm.feuds.current?.stage === 'gathered') break }
      await film.wait(200)`,
    sec: 6,
    at: [
      [0, [-42, 9]],
      [6, [-40, 7]],
    ],
    d: [
      [0, 13],
      [6, 17],
    ],
    yaw: [
      [0, 4.8],
      [6, 5.35],
    ],
    tilt: 0.3,
    sun: 2.6,
    night: 0.7,
    sky: clear,
  },
  anmarsch: {
    save: guild,
    craft: siege(22),
    sec: 5,
    at: [
      [0, [-37, 5]],
      [5, [-32, 0]],
    ],
    d: 15,
    yaw: [
      [0, 5.75],
      [5, 5.4],
    ],
    tilt: 0.38,
    sun: 1.0,
    sky: { cloud: 0.2, rain: 0, wet: 0 },
  },
  treffen: {
    save: guild,
    craft: siege(70),
    sec: 7,
    at: [-25, -4.5],
    d: [
      [0, 12.5],
      [7, 10],
    ],
    yaw: [
      [0, 5.27],
      [7, 5.12],
    ],
    tilt: 0.3,
    sun: 1.0,
    sky: { cloud: 0.2, rain: 0, wet: 0 },
  },
  brand: {
    save: 'tests/chroniken/Feuer-in-der-Pulvermuehle.auen',
    craft: 's.realm.plots.blazes[0].heat = 100; return s',
    sec: 5,
    at: [7, -3],
    d: [
      [0, 10],
      [5, 13],
    ],
    yaw: [
      [0, 2.2],
      [5, 2.6],
    ],
    tilt: 0.3,
    sun: 2.2,
    night: 0.85,
    sky: clear,
  },
  linde: {
    save: tree,
    craft: 's.realm.linden.opened = s.realm.linden.opened.map(t => t || s.tick - 500); return s',
    sec: 6,
    at: 'linden',
    d: [
      [0, 12],
      [6, 18],
    ],
    yaw: [
      [0, 4.95],
      [6, 4.5],
    ],
    tilt: 0.22,
    sun: 1.25,
    sky: clear,
  },
  diebe: {
    save: 'tests/chroniken/Diebe-am-Werk.auen',
    craft:
      'for (let i = 0; i < 300; i++) { s = await film.wait(10); if (s.realm.plots.current?.men.length) break } await film.wait(75)',
    sec: 5,
    at: 'thief',
    d: [
      [0, 12.5],
      [5, 11.5],
    ],
    yaw: [
      [0, 3.86],
      [5, 3.98],
    ],
    tilt: 0.35,
    sun: 3,
    night: 0.95,
    sky: clear,
  },
  nacht: {
    save: guild,
    craft: `${walled} s = await film.wait(1500); s.realm.feuds.current = null; s.squads = s.squads.filter(q => !q.side); return s`,
    sec: 10,
    at: [-8, -9],
    d: [
      [0, 30],
      [10, 62],
    ],
    yaw: [
      [0, 0.35],
      [10, -0.2],
    ],
    tilt: [
      [0, 0.3],
      [10, 0.5],
    ],
    sun: 3.1,
    night: 1,
    sky: clear,
  },
  kanone: {
    save: guild,
    craft: siege(222),
    sec: 5,
    at: [-32.5, 0.6],
    d: [
      [0, 9.5],
      [5, 10.5],
    ],
    yaw: [
      [0, 5.75],
      [5, 5.6],
    ],
    tilt: 0.34,
    sun: 1.1,
    sky: { cloud: 0.3, rain: 0, wet: 0 },
  },
  seite: {
    save: guild,
    craft: siege(150),
    sec: 6,
    at: [-23, -5],
    d: [
      [0, 14],
      [6, 10],
    ],
    yaw: [
      [0, 0.1],
      [6, 0.6],
    ],
    tilt: 0.28,
    sun: 1.0,
    sky: { cloud: 0.2, rain: 0, wet: 0 },
  },
}
