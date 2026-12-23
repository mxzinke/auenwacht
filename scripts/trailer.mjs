/** Films the trailer frame by frame with the real rules and renderer.
 * node scripts/trailer.mjs <outdir> [shot ...]     (Vite running, see docs/AUSGABEN.md)
 * FPS=30 W=1920 H=1080 Q=royal, STILL=1 writes one picture per second instead of film.
 * GPU=<shared object> is preloaded, as in scripts/gpu.mjs. The cut is scripts/trailer.sh. */
import { hardware, software } from './browser.mjs'
import { spawn } from 'node:child_process'
import { existsSync } from 'node:fs'
import { mkdir, readFile, writeFile } from 'node:fs/promises'
const { shots } = await import(process.env.SHOTS || './trailer/shots.mjs')
import { chromium } from 'playwright'

const [out = '.local/trailer/', ...names] = process.argv.slice(2)
const env = process.env,
  FPS = +(env.FPS || 30),
  W = +(env.W || 1920),
  H = +(env.H || 1080),
  still = env.STILL === '1'
await mkdir(out, { recursive: true })
const browser = await chromium.launch({
  executablePath: env.CHROMIUM || (existsSync('/usr/bin/chromium') ? '/usr/bin/chromium' : undefined),
  args: [...(env.GPU ? hardware : software), '--disable-gpu-vsync', '--disable-dev-shm-usage'],
  env: { ...env, ...(env.GPU ? { LD_PRELOAD: env.GPU } : {}) },
})
try {
  for (const [name, shot] of Object.entries(shots)) {
    if (names.length && !names.includes(name)) continue
    const begin = Date.now()
    const page = await browser.newPage({ viewport: { width: W, height: H } })
    page.setDefaultTimeout(600000)
    page.on('pageerror', e => console.error(name, e.message))
    page.on('console', m => m.type() === 'error' && console.error(name, m.text().slice(0, 600)))
    await page.route('**/src/main.ts*', r => r.fulfill({ contentType: 'text/javascript', body: '' }))
    await page.routeWebSocket(/.*/, () => {})
    await page.goto('http://localhost:' + (env.PORT || 5201) + '/')
    const save = shot.save ? await readFile(shot.save, 'utf8') : null
    await page.evaluate(
      async ({ save, seed, quality, craft }) => {
        const [{ LocalGame }, { World }, { appearance }] = await Promise.all([
          import('/src/engine.ts'),
          import('/src/world/world.ts'),
          import('/src/world/quality.ts'),
        ])
        document.getElementById('splash').hidden = true
        const run = body => new (Object.getPrototypeOf(async function () {}).constructor)('s', 'film', body)
        const film = (window.film = {
          open: async text => {
            film.sim?.dispose()
            film.sim = await LocalGame.create('realm', 'march', text ?? undefined, seed)
            return (film.state = await film.sim.frame())
          },
          order: async c => (film.state = await film.sim.frame(0, c)),
          wait: async n => (film.state = await film.sim.frame(n)),
          run,
        })
        let s = await film.open(save)
        // Preparations run on the rules alone, long before the camera rolls.
        if (craft) {
          const changed = await run(craft)(s, film)
          if (changed) s = await film.open(JSON.stringify(changed))
          else s = film.state
        }
        const catalog = await film.sim.catalog(s.land, s.seed)
        const world = (window.world = new World(document.querySelector('#view'), catalog, s, 0, appearance(quality)))
        await world.paints.decoded
        await world.surfaces?.ready
        await world.people.humans.load()
        await world.people.fauna.beasts.load()
      },
      { save, seed: shot.seed ?? 101, quality: env.Q || 'royal', craft: shot.craft?.toString() }
    )
    const frames = Math.round(shot.sec * FPS)
    const pipe =
      !still &&
      spawn(
        'ffmpeg',
        `-loglevel error -y -f image2pipe -framerate ${FPS} -c:v mjpeg -i - -c:v libx264 -preset fast -crf 12 -pix_fmt yuv420p ${out}/${name}.mp4`.split(
          ' '
        ),
        { stdio: ['pipe', 'inherit', 'inherit'] }
      )
    for (let k = -40; k < frames; k++) {
      // Forty frames before the shot let the picture gather and people walk.
      const keep = k >= 0 && (!still || k % FPS === 0)
      const data = await page.evaluate(
        async ({ k, fps, shot, keep, step }) => {
          const { film, world } = window
          const t = Math.max(0, k / fps),
            u = t / shot.sec,
            soft = x => x * x * (3 - 2 * x)
          const between = (list, at) => {
            // Key frames [time, value]; numbers or points, eased between them.
            let i = list.findIndex(([when]) => when > at)
            if (i === 0) return list[0][1]
            if (i < 0) return list.at(-1)[1]
            const [a, x] = list[i - 1],
              [b, y] = list[i],
              f = list.length > 2 || shot.ease ? soft((at - a) / (b - a)) : (at - a) / (b - a)
            return Array.isArray(x) ? x.map((v, j) => v + (y[j] - v) * f) : x + (y - x) * f
          }
          const key = v => (Array.isArray(v) && Array.isArray(v[0]) ? between(v, t) : v)
          film.start ??= film.state.tick
          let state = film.state
          if (step) {
            film.step ??= new Function('s', 'u', 't', 'film', 'world', step)
            state = film.step(state, u, t, film, world) ?? state
            film.clock = state.tick
          } else {
            const clock = film.start + ((k + 40) / fps) * (shot.speed ?? 10)
            const due = Math.floor(clock) - state.tick
            if (due > 0) {
              state = await film.wait(due)
              // Another time of the year, for the eye alone.
              world.refresh(shot.later ? { ...state, tick: state.tick + shot.later } : state)
            }
            if (shot.later) state = { ...state, tick: state.tick + shot.later }
            film.clock = clock + (shot.later ?? 0)
          }
          if (shot.sky) world.forecast = shot.sky
          const place = {
            linden: () => world.linden,
            // The hand behind a plot, wherever it creeps.
            thief: () =>
              state.squads.find(q => state.realm.plots.current?.men.includes(q.id))?.at ??
              state.realm.plots.current?.at,
          }[shot.at]
          const [x, z] = place ? (film.place ??= place()) : key(shot.at)
          Object.assign(world.goal, { x, z, distance: key(shot.d), yaw: key(shot.yaw), tilt: key(shot.tilt) })
          world.updateCamera(0, true)
          for (const _ of world.quarters.ready());
          if (k === -40) world.pass.invalidate()
          world.movingUntil = 0
          world.actors(state, film.clock, 1 / fps, false)
          world.render(20 + k / fps, 1 / fps, key(shot.night ?? 0), null, false, key(shot.sun ?? 0.45))
          return keep ? world.canvas.toDataURL('image/jpeg', 0.96).split(',')[1] : ''
        },
        {
          k,
          fps: FPS,
          keep,
          step: shot.step,
          shot: { ...shot, craft: undefined, step: undefined },
        }
      )
      if (!data) continue
      const bytes = Buffer.from(data, 'base64')
      if (still) await writeFile(`${out}/${name}-${String(k / FPS).padStart(2, '0')}.jpg`, bytes)
      else if (!pipe.stdin.write(bytes)) await new Promise(done => pipe.stdin.once('drain', done))
    }
    if (pipe) {
      pipe.stdin.end()
      await new Promise(done => pipe.on('close', done))
    }
    await page.close()
    console.log(name, frames, 'Bilder in', Math.round((Date.now() - begin) / 1000), 's')
  }
} finally {
  await browser.close()
}
