import chronicle from '../docs/chroniken/Die-fuenf-Siegel.auen?raw'
import { LocalGame } from './engine'
import { attack, city, frame, prepare, views, village, winter } from './probeScenes'
import { openCard, watchCard } from './gpu/device'
import { Stopwatch } from './gpu/stopwatch'
import { effort, remember } from './world/device'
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

export async function probe() {
  const loading = document.querySelector<HTMLElement>('#loading')!
  loading.textContent = 'Leistungsprobe · Die Hirschmark wird vorbereitet …'
  const sim = await LocalGame.create('realm', 'march', chronicle)
  const state = await sim.frame()
  const catalog = await sim.catalog(state.land, state.seed)
  sim.dispose()
  const small = village(state)
  const canvas = document.querySelector<HTMLCanvasElement>('#view')!
  const card = await openCard()
  let lost = false
  watchCard(() => (lost = true))
  const work = (await effort(card)).toFixed(2) + ' ms'
  const world = new World(canvas, catalog, small, 0, appearance('low'))
  const { renderer } = world
  const large = city(state, world)
  const battle = attack(large)
  const snow = winter(battle)
  const status = document.createElement('div')
  status.style.cssText =
    'position:fixed;left:1rem;bottom:1rem;padding:.7rem 1rem;background:#112030ee;border-radius:.5rem;z-index:30'
  document.body.append(status)
  const splash = document.querySelector<HTMLElement>('#splash')!
  const lines = [
    'Auenwacht · Leistungsprobe WebGPU',
    card.name + ' · Rechenmaß ' + work,
    'Fenster ' + innerWidth + ' × ' + innerHeight + ' · Pixeldichte ' + devicePixelRatio,
    'Stufe\tSzene\tPixel\tgemalt\tBilder\tFPS\tMittel ms\tP95 ms\tP99 ms\t>50 ms\tProzessor ms\tGrafik ms\tam Stück ms',
  ]
  // Where the time of the graphics chip goes, grade by grade.
  const shares: string[] = []
  const calm: number[] = []
  for (let i = 0, last = await next(); i < 40; i++) {
    const now = await next()
    calm.push(now - last)
    last = now
  }
  calm.sort((a, b) => a - b)
  lines[1] += ' · Anzeige ' + Math.round(1000 / calm[calm.length >> 1]) + ' Hz'
  // Several pictures in a row, without waiting for the display.
  const finished = () => renderer.finished()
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
  try {
    for (const q of grades) {
      const pace: number[] = [],
        spent = new Map<string, number>()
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
        renderer.watch?.dispose()
        const watch = (renderer.watch = card.timed ? new Stopwatch(card) : undefined)
        const chip = () => watch?.times.get('') ?? []
        let last = await next(),
          start = last
        // Measure complete presented intervals. Never count the frame that
        // straddles the warm-up boundary, a resize or a hidden tab.
        while (last - start < warmup + duration || !ms.length) {
          if (lost) throw Error('Grafikgerät verloren')
          const elapsed = last - start,
            begun = performance.now()
          frame(world, s, index, elapsed / 1000, Math.min(0.25, (ms.at(-1) ?? 16.67) / 1000))
          const busy = performance.now() - begun
          const now = await next()
          if (interrupted) {
            ms.length = cpu.length = 0
            watch?.times.clear()
            start = now
            interrupted = false
          } else if (elapsed >= warmup) {
            ms.push(now - last)
            cpu.push(busy)
          } else watch?.times.clear()
          last = now
        }
        const { mean, p95, p99, stalls } = stats(ms)
        pace.push(mean)
        await finished()
        const begun = performance.now(),
          run = 12
        for (let i = 0; i < run; i++) frame(world, s, index, (duration + warmup) / 1000 + i / 60, 1 / 60)
        await finished()
        const row = (performance.now() - begun) / run
        for (const [name, ms] of watch?.times ?? [])
          spent.set(name, (spent.get(name) ?? 0) + stats([...ms]).mean / views.length)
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
            chip().length ? stats(chip()).mean.toFixed(1) : '–',
            row.toFixed(1),
          ].join('\t')
        )
      }
      const all = spent.get('')
      spent.delete('')
      if (all)
        shares.push(
          [
            labels[q],
            all.toFixed(1),
            ...[...spent]
              .sort((a, b) => b[1] - a[1])
              .slice(0, 12)
              .map(([name, ms]) => name + ' ' + ms.toFixed(1)),
          ].join('\t')
        )
      // A grade fits if it is fluid on the whole, not only if it never
      // misses a picture.
      if (pace.reduce((a, b) => a + b, 0) / pace.length < 22) choice = q
    }
  } catch (e) {
    // Report what was measured so far. A tablet that runs out of memory on
    // the richest grade has still told us everything about the others.
    console.warn('probe', e)
    lines.push(
      'Abgebrochen bei ' +
        (status.textContent ?? '').split(' · ').slice(1, 3).join(' · ') +
        ' · ' +
        (lost ? 'Das Gerät hat die Grafik beendet (Speicher).' : String(e))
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
  remember(choice)
  if (shares.length) lines.push('', 'Grafik im Schnitt aller Szenen, in ms', ...shares)
  lines.push('', 'Automatische Startstufe · ' + labels[choice])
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
    'Leistungsprobe · ' + 'Automatische Startstufe ' + labels[choice] + ' · Alle Daten bleiben auf diesem Gerät.',
    output,
    copy,
    back
  )
}
