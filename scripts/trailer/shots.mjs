/** The storyboard. Every shot opens a chronicle, may prepare it with the rules
 * (`craft`), and then either lets the rules run at `speed` ticks a second or
 * shapes the state itself frame by frame (`step`). Camera values are fixed or
 * key frames [second, value]. sun 0 is noon, ±1.6 the horizon, π midnight. */
const guild = 'tests/chroniken/Zunft.auen'
const clear = { cloud: 0.12, rain: 0, wet: 0 }

// Eckart's declared feud against a walled town, until `n` ticks after the march.
const siege = n => `
  const t = s.towns[0]
  t.stock = t.stock.map(n => Math.max(n, 190))
  s.realm.feuds.next = s.tick + 20
  s = await film.open(JSON.stringify(s))
  await film.order({ type: 'ring', points: [], kind: 'stone' })
  for (let i = 0; i < 400; i++) {
    s = await film.wait(10)
    if (s.realm.feuds.current?.stage === 'marching') break
  }
  await film.wait(${n})
`
export const shots = {
  wide: {
    save: guild,
    craft: siege(0),
    sec: 30,
    speed: 15,
    at: [-10, -8],
    d: 70,
    yaw: -0.3,
    tilt: 0.75,
    sun: 1.1,
    sky: clear,
  },
}
