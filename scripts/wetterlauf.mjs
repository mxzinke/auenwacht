// Samples every climate and light value tick by tick over a whole year with
// a run of weather like the rules make it (sky.rs, without lightning), and
// prints the largest step per tick of each. Nothing but a stroke of
// lightning may step visibly: the seasons and the weather must blend.
// PORT=5342 node scripts/wetterlauf.mjs [out.json]
// HOUR=0.5 time of day (0.5 noon, 0.3 morning), SEED=1, LIMIT=0.015 the
// visible step per tick, EVERY=1 ticks between samples, SNOW=42 cover of the
// winter, YEARS=4 years of weather, TRACE=38640-38680 prints the values of
// these ticks.
import { studio, plates } from './studio.mjs'
import { writeFile } from 'node:fs/promises'

const env = process.env
const out = process.argv[2]
await studio(320, 200, async (page, load) => {
  await load(plates.town.save, 'normal', 1)
  const report = await page.evaluate(
    async ({ hour, seed, every, cover, years, trace }) => {
      const { daylight } = await import('/src/world/sunlight.ts')
      const s = game.state,
        w = world,
        year = w.landscape.march.year
      w.people.group.visible = false
      let rnd = seed * 9301 + 49297
      const random = () => (rnd = (rnd * 9301 + 49297) % 233280) / 233280
      const winterOf = t => t % year >= (year / 4) * 3
      const fair = ['clear', 'clouds', 'rain', 'thunder', 'gale', 'fog']
      const cold = ['clear', 'clouds', 'fog', 'snow', 'blizzard']
      const start = year * 3
      const sky = {
        kind: 'clear',
        since: start - 400,
        until: start + 300,
        wind: 14,
        wet: 0,
        snow: 0,
        ahead: null,
        bolts: [],
        next_bolt: 0,
        spells: 0,
      }
      s.realm.sky = sky
      const turn = (t, kind, ahead = null) => {
        Object.assign(sky, {
          kind,
          ahead,
          since: t,
          until: t + 300 + Math.floor(random() * 800),
          wind:
            kind === 'gale' || kind === 'blizzard' ? 70 + Math.floor(random() * 25) : 8 + Math.floor(random() * 30),
        })
      }
      const step = t => {
        // Once a second, as the rules do.
        const winter = winterOf(t)
        const since = t % year
        if (!winter) sky.snow = Math.max(0, sky.snow - 2)
        else {
          const floor = Math.floor((cover * Math.min(since - (year / 4) * 3, year / 24)) / (year / 24))
          const second = Math.floor(t / 10)
          const next =
            sky.kind === 'snow'
              ? sky.snow + (second % 2 === 0 ? 1 : 0)
              : sky.kind === 'blizzard'
                ? sky.snow + 1
                : sky.snow - (sky.snow > 0 && second % 10 === 0 ? 1 : 0)
          sky.snow = Math.min(100, Math.max(floor, next))
        }
        const wet = sky.wet
        sky.wet =
          sky.kind === 'rain'
            ? Math.min(80, wet + 3)
            : sky.kind === 'thunder'
              ? Math.min(100, wet + 5)
              : sky.kind === 'fog'
                ? wet
                : wet - (wet > 0 && Math.floor(t / 10) % 2 === 0 ? 1 : 0)
        const thawed = ['rain', 'thunder', 'gale'].includes(sky.kind)
          ? winter
          : ['snow', 'blizzard'].includes(sky.kind)
            ? !winter
            : false
        if (t < sky.until && !thawed) return
        const due = sky.ahead && (sky.ahead === 'blizzard' ? winter : !winter) ? sky.ahead : null
        if (due) return turn(t, due)
        const pool = winter ? cold : fair
        let kind = pool[Math.floor(random() * pool.length)]
        if (kind === sky.kind) kind = pool[Math.floor(random() * pool.length)]
        if (['thunder', 'gale', 'blizzard'].includes(kind)) turn(t, 'clouds', kind)
        else turn(t, kind)
      }
      const noon = 6000 * (1 - 0.694 / (2 * Math.PI)) + (hour - 0.5) * 6000
      const sample = () => {
        const c = w.climate,
          v = {}
        for (const k of [
          'cloud',
          'rain',
          'heavy',
          'dark',
          'snow',
          'fog',
          'wind',
          'wet',
          'pools',
          'depth',
          'litter',
          'leaves',
          'leafFall',
          'petals',
          'bow',
          'frost',
        ])
          if (typeof c[k] === 'number') v['climate.' + k] = c[k]
        const put = (name, x) => {
          if (typeof x === 'number') v[name] = x
          else if (x?.isColor) ['r', 'g', 'b'].forEach(k => (v[name + '.' + k] = x[k]))
          else if (x?.isVector2 || x?.isVector3 || x?.isVector4)
            ['x', 'y', 'z', 'w'].forEach(k => typeof x[k] === 'number' && (v[name + '.' + k] = x[k]))
        }
        for (const [k, u] of Object.entries(w.air.uniforms)) if (!/time|uWind/i.test(k)) put('air.' + k, u.value)
        // The glow inside the clouds is lightning.
        delete v['air.uCover.z']
        for (const k of ['power', 'ambient']) put('air.' + k, w.air[k])
        put('air.sky', w.air.sky)
        put('air.soil', w.air.soil)
        put('sun.color', w.sun.color)
        put('sun.intensity', w.sun.intensity)
        put('hemi.color', w.sky.color)
        put('hemi.ground', w.sky.groundColor)
        put('hemi.intensity', w.sky.intensity)
        put('mist', w.mist.color)
        if (w.paints?.leaf) put('leaf', w.paints.leaf.value)
        if (w.landscape.year) put('land.year', w.landscape.year.value)
        return v
      }
      const worst = {},
        context = (t, cal) => ({ tick: t, calendar: +cal.toFixed(4), kind: sky.kind, age: t - sky.since })
      const traced = []
      let prev = null,
        season = -1,
        lastKind = ''
      const kinds = new Set(),
        pairs = new Set()
      const t0 = performance.now()
      for (let t = start; t < start + year * years; t += every) {
        if (t % 10 === 0) step(t)
        s.tick = t
        // The world takes up a new season as the game does.
        const quarter = Math.floor((t % year) / (year / 4))
        if (quarter !== season) {
          season = quarter
          w.refresh(s)
        }
        w.actors(s, t, every / 10, false)
        const calendar = w.calendar ?? w.landscape.season.value
        const day = daylight(noon + Math.floor(t / 6000) * 6000, calendar)
        w.setNight(day.night, day.angle)
        const v = sample()
        const now = sky.ahead ? 'clouds→' + sky.ahead : sky.kind
        if (lastKind && now !== lastKind) pairs.add(lastKind + ' > ' + now)
        lastKind = now
        kinds.add(now)
        if (prev)
          for (const k in v) {
            // The fraction of the year runs round: 1 is 0 again.
            let d = Math.abs(v[k] - prev[k])
            if (k === 'leaf.x') d = Math.min(d, 1 - d)
            d /= Math.max(1, Math.abs(v[k])) * every
            if (!(k in worst) || d > worst[k].step) worst[k] = { step: d, ...context(t, calendar) }
          }
        prev = v
        if (t >= trace[0] && t <= trace[1])
          traced.push([t, sky.kind, sky.wet, sky.snow, ...Object.values(v).slice(0, 16)])
      }
      return {
        year,
        every,
        ms: Math.round(performance.now() - t0),
        kinds: [...kinds],
        pairs: pairs.size,
        worst,
        traced,
      }
    },
    {
      hour: +(env.HOUR ?? 0.5),
      seed: +(env.SEED ?? 1),
      every: +(env.EVERY ?? 1),
      cover: +(env.SNOW ?? 42),
      years: +(env.YEARS ?? 4),
      trace: (env.TRACE ?? '0-0').split('-').map(Number),
    }
  )
  for (const row of report.traced) console.log(row.map(x => (typeof x === 'number' ? +x.toFixed(4) : x)).join(' '))
  const limit = +(env.LIMIT ?? 0.015)
  const rows = Object.entries(report.worst).sort((a, b) => b[1].step - a[1].step)
  console.log(
    `Jahr ${report.year} Ticks, je ${report.every}, ${report.ms} ms; Wetter: ${report.kinds.join(', ')}; ${report.pairs} Wechselarten`
  )
  for (const [k, r] of rows.slice(0, 30))
    console.log(
      `${r.step > limit ? '!!' : '  '} ${k.padEnd(28)} ${r.step.toFixed(4)}  Tick ${r.tick} Kalender ${r.calendar} ${r.kind} +${r.age}`
    )
  const over = rows.filter(([, r]) => r.step > limit)
  console.log(
    over.length ? `${over.length} Werte springen über ${limit}.` : `Kein Wert springt über ${limit} je Tick.`
  )
  if (out) await writeFile(out, JSON.stringify(report, null, 1))
})
