import chronicle from '../docs/chroniken/Die-fuenf-Siegel.auen?raw'
import { LocalGame } from './engine'
import { attack, city, frame, prepare, views, village, winter } from './probeScenes'
import { effort, graphics, remember } from './world/device'
import { appearance, grades, type Quality } from './world/quality'
import { World } from './world/world'

const labels = { low: 'Schlicht', normal: 'Fein', high: 'Prächtig', royal: 'Königlich' }
const next = () => new Promise<number>(resolve => requestAnimationFrame(resolve))
const warmup = 600,
  duration = 4500

export function stats(ms: number[]) {
  ms.sort((a, b) => a - b)
  const pct = (q: number) => ms[Math.ceil(q * ms.length) - 1]
  const mean = ms.reduce((a, b) => a + b, 0) / ms.length
  return { mean, p95: pct(0.95), p99: pct(0.99), stalls: ms.filter(t => t > 50).length }
}

/** How long the graphics chip itself works on a picture. Tells how much room
 * is left where the display holds every picture back. Not all browsers do. */
class Stopwatch {
  private readonly ext
  private readonly open: WebGLQuery[] = []
  readonly times: number[] = []
  constructor(private gl: WebGL2RenderingContext) {
    this.ext = gl.getExtension('EXT_disjoint_timer_query_webgl2')
  }
  time(work: () => void) {
    const { gl, ext } = this
    // A few pictures at once are enough; the results come late.
    const query = ext && this.open.length < 8 ? gl.createQuery() : null
    if (query) gl.beginQuery(ext!.TIME_ELAPSED_EXT, query)
    work()
    if (query) {
      gl.endQuery(ext!.TIME_ELAPSED_EXT)
      this.open.push(query)
    }
    while (this.open.length && gl.getQueryParameter(this.open[0], gl.QUERY_RESULT_AVAILABLE)) {
      const done = this.open.shift()!
      if (!gl.getParameter(ext!.GPU_DISJOINT_EXT)) this.times.push(gl.getQueryParameter(done, gl.QUERY_RESULT) / 1e6)
      gl.deleteQuery(done)
    }
  }
}

export async function probe() {
  const loading = document.querySelector<HTMLElement>('#loading')!
  loading.textContent = 'Leistungsprobe · Die Hirschmark wird vorbereitet …'
  const sim = await LocalGame.create('realm', 'march', chronicle)
  const state = await sim.frame()
  const catalog = await sim.catalog(state.land, state.seed)
  sim.dispose()
  const small = village(state)
  const canvas = document.querySelector<HTMLCanvasElement>('#view')!
  let lost = false
  canvas.addEventListener('webglcontextlost', () => {
    lost = true
  })
  const chip = document.createElement('canvas').getContext('webgl2', { powerPreference: 'high-performance' }),
    work = chip ? effort(chip).toFixed(2) + ' ms' : '–'
  chip?.getExtension('WEBGL_lose_context')?.loseContext()
  const world = new World(canvas, catalog, small, 0, appearance('low'))
  world.pace.fixed = true
  const gl = world.renderer.getContext() as WebGL2RenderingContext
  const large = city(state, world)
  const battle = attack(large)
  const snow = winter(battle)
  const status = document.createElement('div')
  status.style.cssText =
    'position:fixed;left:1rem;bottom:1rem;padding:.7rem 1rem;background:#112030ee;border-radius:.5rem;z-index:30'
  document.body.append(status)
  const splash = document.querySelector<HTMLElement>('#splash')!
  const lines = [
    'Auenwacht · Leistungsprobe WebGL 2',
    graphics(gl) + ' · Rechenmaß ' + work,
    'Fenster ' + innerWidth + ' × ' + innerHeight + ' · Pixeldichte ' + devicePixelRatio,
    'Stufe\tSzene\tPixel\tgemalt\tBilder\tFPS\tMittel ms\tP95 ms\tP99 ms\t>50 ms\tProzessor ms\tGrafik ms\tam Stück ms',
  ]
  const calm: number[] = []
  for (let i = 0, last = await next(); i < 40; i++) {
    const now = await next()
    calm.push(now - last)
    last = now
  }
  calm.sort((a, b) => a - b)
  lines[1] += ' · Anzeige ' + Math.round(1000 / calm[calm.length >> 1]) + ' Hz'
  // Several pictures in a row, without waiting for the display.
  const pixel = new Uint8Array(4)
  const finished = () => gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, pixel)
  let choice: Quality = 'low',
    done = 0
  let interrupted = false
  const pause = () => {
    interrupted = true
  }
  document.addEventListener('visibilitychange', pause)
  window.addEventListener('resize', pause)
  // The same people, beasts and trees as in the game, from the first scene.
  await Promise.all([
    world.people.humans.load(),
    world.people.fauna.beasts.load(),
    world.paints.decoded,
    world.surfaces.ready,
  ]).catch(e => console.warn('probe', e))
  splash.hidden = true
  // ?probe=webgpu only compares the two doors to the graphics chip.
  const brief = new URLSearchParams(location.search).get('probe') === 'webgpu'
  try {
    for (const q of brief ? [] : grades) {
      const pace: number[] = []
      for (const [index, view] of views.entries()) {
        const s = view.name === 'Tiefschnee' ? snow : index === 0 ? small : index < 5 ? large : battle
        status.textContent =
          'Leistungsprobe · ' + labels[q] + ' · ' + view.name + ' · ' + ++done + ' / ' + views.length * grades.length
        await next()
        if (index === 0 && q !== 'low') world.setQuality(appearance(q), s)
        else if (index === 1 || index === 5) world.refresh(s)
        prepare(world, index)
        const ms: number[] = [],
          cpu: number[] = []
        const watch = new Stopwatch(gl)
        let last = await next(),
          start = last
        // Measure complete presented intervals. Never count the frame that
        // straddles the warm-up boundary, a resize or a hidden tab.
        while (last - start < warmup + duration || !ms.length) {
          if (lost || gl.isContextLost()) throw Error('WebGL context lost')
          const elapsed = last - start,
            begun = performance.now()
          watch.time(() => frame(world, s, index, elapsed / 1000, Math.min(0.25, (ms.at(-1) ?? 16.67) / 1000)))
          const busy = performance.now() - begun
          const now = await next()
          if (interrupted) {
            ms.length = cpu.length = watch.times.length = 0
            start = now
            interrupted = false
          } else if (elapsed >= warmup) {
            ms.push(now - last)
            cpu.push(busy)
          } else watch.times.length = 0
          last = now
        }
        const { mean, p95, p99, stalls } = stats(ms)
        pace.push(mean)
        finished()
        const begun = performance.now(),
          run = 12
        for (let i = 0; i < run; i++) frame(world, s, index, (duration + warmup) / 1000 + i / 60, 1 / 60)
        finished()
        const row = (performance.now() - begun) / run
        const drawn = world.drawn()
        lines.push(
          [
            labels[q],
            view.name,
            canvas.width + '×' + canvas.height,
            Math.round(drawn.x) + '×' + Math.round(drawn.y),
            ms.length,
            ...[1000 / mean, mean, p95, p99].map(n => n.toFixed(1)),
            stalls,
            stats(cpu).mean.toFixed(1),
            watch.times.length ? stats(watch.times).mean.toFixed(1) : '–',
            row.toFixed(1),
          ].join('\t')
        )
      }
      // The game gives up some pixels in the heaviest moments. A grade fits
      // if it is fluid on the whole, not only if it never misses a picture.
      if (pace.reduce((a, b) => a + b, 0) / pace.length < 22) choice = q
    }
    status.textContent = 'Leistungsprobe · WebGL und WebGPU im Vergleich'
    await next()
    const street = views.findIndex(v => v.name === 'Gasse')
    world.refresh(large)
    prepare(world, street)
    for (let i = 0; i < 20; i++) frame(world, large, street, i / 60, 1 / 60)
    finished()
    const { rows, draws, triangles } = await (await import('./compare')).compare(world)
    lines.push(
      '',
      'Vergleich · 1920×1080 · ' +
        draws.join(' + ') +
        ' Aufrufe · ' +
        (triangles / 1e6).toFixed(1) +
        ' Mio. Dreiecke',
      'Aufgabe\tProzessor ms\tfertiges Bild ms',
      ...rows.map(r => [r.name, ...[r.cpu, r.whole].map(n => (n >= 0 ? n.toFixed(2) : '–'))].join('\t'))
    )
  } catch (e) {
    // Report what was measured so far. A tablet that runs out of memory on
    // the richest grade has still told us everything about the others.
    console.warn('probe', e)
    lines.push(
      'Abgebrochen bei ' +
        (status.textContent ?? '').split(' · ').slice(1, 3).join(' · ') +
        ' · ' +
        (lost || gl.isContextLost() ? 'Das Gerät hat die Grafik beendet (Speicher).' : String(e))
    )
  } finally {
    document.removeEventListener('visibilitychange', pause)
    window.removeEventListener('resize', pause)
    status.remove()
    try {
      world.dispose()
    } catch (e) {
      console.warn('probe', e)
    }
    splash.hidden = false
  }
  if (!brief) {
    remember(choice)
    lines.push('', 'Automatische Startstufe · ' + labels[choice])
  }
  const output = document.createElement('textarea')
  output.readOnly = true
  output.setAttribute('aria-label', 'Messbericht')
  output.value = lines.join('\n')
  output.wrap = 'off'
  output.style.cssText =
    'display:block;width:100%;height:62dvh;margin:1rem auto;font:14px/1.5 monospace;user-select:text;padding:1rem;white-space:pre'
  const copy = document.createElement('button')
  copy.textContent = 'Bericht kopieren'
  copy.onclick = async () => {
    try {
      await navigator.clipboard.writeText(output.value)
      copy.textContent = 'Kopiert'
    } catch {
      output.focus()
      output.select()
      copy.textContent = 'Text markiert · bitte kopieren'
    }
  }
  const back = document.createElement('a')
  back.href = location.pathname
  back.textContent = 'Zum Spiel'
  back.style.cssText = 'margin-left:1rem;color:#ecbf69'
  splash.style.cssText = 'padding:5dvh 5vw;overflow:auto'
  splash.replaceChildren(
    'Leistungsprobe · ' +
      (brief ? '' : 'Automatische Startstufe ' + labels[choice] + ' · ') +
      'Alle Daten bleiben auf diesem Gerät.',
    output,
    copy,
    back
  )
}
