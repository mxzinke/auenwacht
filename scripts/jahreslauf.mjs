// Time lapse of one camera through the year: does a change of season jump?
// node scripts/jahreslauf.mjs <out-prefix>   (Vite running, PORT=…)
// STEP=0.02 (share of the year per picture), NEAR=0.004 finer steps around
// each change of season, VIEW={"at":[-14,8],"d":24,"yaw":0.6,"tilt":0.45},
// HOOK=<js> runs after each refresh, SNOW=42 snow cover of the winter (0 to 100, as the rules keep it), Q=normal, W=640 H=400, SHEET=path writes a contact sheet, F=0.1,0.6 picks fractions.
// Prints the mean difference between neighbouring pictures (0–255 per channel)
// and compares the steps across a change of season with all others.
import { studio, plates } from './studio.mjs'
import { mkdir, writeFile } from 'node:fs/promises'
import { dirname } from 'node:path'

const prefix = process.argv[2] || '.local/jahr/'
const env = process.env
const step = +(env.STEP || 0.02),
  near = +(env.NEAR || 0)
const view = env.VIEW ? JSON.parse(env.VIEW) : { at: [-14, 8], d: 24, yaw: 0.6, tilt: 0.45 }
await mkdir(dirname(prefix + 'x'), { recursive: true })
// Fractions of the year from the first day of spring.
const marks = new Set()
const mark = f => marks.add(Math.round((((f % 1) + 1) % 1) * 1000) / 1000)
for (let i = 0; i * step < 1 - 1e-9; i++) mark(i * step)
if (near) for (const edge of [0, 0.25, 0.5, 0.75]) for (let k = -3; k <= 3; k++) mark(edge + k * near)
// Begin in late winter, so the step into spring lies inside the series.
const order = f => (f - 0.86 + 1) % 1
const fractions = env.F ? env.F.split(',').map(Number) : [...marks].sort((a, b) => order(a) - order(b))
await studio(+(env.W || 640), +(env.H || 400), async (page, load) => {
  // SwiftShader draws, but the world takes the path of a real graphics
  // card unless SOFTWARE=1 (composite.ts tells them apart by this name).
  if (env.SOFTWARE !== '1')
    await page.evaluate(() => {
      const proto = WebGL2RenderingContext.prototype,
        get = proto.getParameter
      proto.getParameter = function (p) {
        const v = get.call(this, p)
        return typeof v === 'string' && /swiftshader/i.test(v) ? 'ANGLE (Intel, Mesa Intel(R) HD Graphics P530)' : v
      }
    })
  await load(plates.town.save, env.Q || 'normal', 1)
  const frames = []
  for (const f of fractions) {
    const shot = await page.evaluate(
      async ({ f, view, cover, hook }) => {
        const s = game.state,
          year = world.landscape.march.year
        // A late year, so every season has been reached at least once.
        const tick = Math.round(year * (f >= 0.86 ? 3 + f : 4 + f))
        s.tick = tick
        // Snow as the rules keep it: it settles over the first sixth of
        // winter and goes within a minute of spring (sky.rs).
        const since = tick % year,
          start = (year / 4) * 3
        const winter = since >= start
        const settled = cover * Math.min(1, (since - start) / (year / 24))
        const melt = Math.max(0, cover - (2 * since) / 10)
        const sky = s.realm.sky
        Object.assign(sky, {
          kind: 'clear',
          since: tick - 4000,
          until: tick + 4000,
          wind: 12,
          ahead: null,
          bolts: [],
        })
        sky.snow = Math.round(winter ? settled : melt)
        sky.wet = 0
        world.forecast = undefined
        world.refresh(s)
        world.lookAt(view.at, view.d)
        world.goal.yaw = view.yaw
        world.goal.tilt = view.tilt
        world.people.group.visible = false
        world.pace.fixed = true
        if (hook) (0, eval)(hook)
        world.renderer.setSize(innerWidth, innerHeight, false)
        world.updateCamera(0, true)
        world.pass.invalidate()
        world.movingUntil = 0
        // The sun stands at the same hour but higher in summer: aim it anew.
        world.shadowAngle = -1
        // Twice, so the climate settles from the previous picture.
        for (let k = 0; k < 2; k++) {
          world.actors(s, tick + k * 0.5, 0.1, false)
          world.air.uniforms.uWind.value.w = 0
          world.render(7.2, 0.1, 0, null, false, 0.45)
        }
        const canvas = world.canvas
        const flat = document.createElement('canvas')
        flat.width = canvas.width
        flat.height = canvas.height
        const g = flat.getContext('2d')
        g.drawImage(canvas, 0, 0)
        const data = g.getImageData(0, 0, flat.width, flat.height).data
        let diff = 0
        if (window.lastFrame) {
          const a = window.lastFrame
          for (let i = 0; i < data.length; i += 4)
            diff += Math.abs(data[i] - a[i]) + Math.abs(data[i + 1] - a[i + 1]) + Math.abs(data[i + 2] - a[i + 2])
          diff /= (data.length / 4) * 3
        }
        window.lastFrame = data
        ;(window.lapse ??= []).push(flat)
        return {
          png: canvas.toDataURL('image/png').split(',')[1],
          diff,
          season: world.landscape.season.value,
          snow: world.climate.depth,
        }
      },
      { f, view, cover: +(env.SNOW ?? 42), hook: env.HOOK }
    )
    const name = prefix + String(Math.round(f * 1000)).padStart(4, '0') + '.png'
    await writeFile(name, Buffer.from(shot.png, 'base64'))
    frames.push({ f, diff: shot.diff, season: shot.season, snow: +shot.snow.toFixed(3) })
    console.log(f.toFixed(3), 'season', shot.season, 'snow', shot.snow.toFixed(2), 'diff', shot.diff.toFixed(2))
  }
  // A step across a change of season against the steps within one.
  const span = x => (x.f - x.from + 1) % 1
  const steps = frames.slice(1).map((x, i) => ({ ...x, from: frames[i].f, across: x.season !== frames[i].season }))
  const inner = steps.filter(x => !x.across).map(x => x.diff / span(x))
  const across = steps.filter(x => x.across)
  const median = inner.sort((a, b) => a - b)[Math.floor(inner.length / 2)]
  console.log('\nÄnderung je Prozent des Jahres, Median innerhalb:', (median / 100).toFixed(2))
  for (const x of across)
    console.log(
      'Wechsel',
      x.from.toFixed(3),
      '→',
      x.f.toFixed(3),
      'Sprung',
      x.diff.toFixed(2),
      'je Prozent',
      (x.diff / span(x) / 100).toFixed(2)
    )
  await writeFile(prefix + 'sprung.json', JSON.stringify({ view, frames, median }, null, 2))
  if (env.SHEET) {
    const png = await page.evaluate(
      ({ fractions }) => {
        const frames = window.lapse,
          cols = 8,
          w = 320,
          h = Math.round((frames[0].height / frames[0].width) * w)
        const rows = Math.ceil(frames.length / cols)
        const sheet = document.createElement('canvas')
        sheet.width = cols * w
        sheet.height = rows * (h + 18)
        const g = sheet.getContext('2d')
        g.fillStyle = '#111'
        g.fillRect(0, 0, sheet.width, sheet.height)
        g.font = '13px sans-serif'
        const names = ['Frühling', 'Sommer', 'Herbst', 'Winter']
        frames.forEach((c, i) => {
          const x = (i % cols) * w,
            y = Math.floor(i / cols) * (h + 18)
          g.drawImage(c, x, y + 18, w, h)
          const f = fractions[i]
          g.fillStyle = '#eee'
          g.fillText(
            (f * 100).toFixed(1) +
              ' % · ' +
              names[Math.floor(f * 4) % 4] +
              ' ' +
              Math.round((f * 4 - Math.floor(f * 4)) * 100) +
              ' %',
            x + 4,
            y + 13
          )
        })
        return sheet.toDataURL('image/png').split(',')[1]
      },
      { fractions }
    )
    await writeFile(env.SHEET, Buffer.from(png, 'base64'))
  }
})
