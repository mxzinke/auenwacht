// Fixed studio views, including a renderer-only siege and a winter snapshot.
import { studio, plates } from './studio.mjs'
import { readFile, writeFile, mkdir } from 'node:fs/promises'
import { dirname } from 'node:path'

const prefix = process.argv[2] || '.local/seasons'
const pictures = process.env.PICTURES === '1'
const cpuOnly = !pictures && process.env.CPU_ONLY === '1'
const qualities = (process.env.Q || (pictures ? 'normal,high' : 'normal,high,low,royal')).split(',')
const siege = process.env.SIEGE === '1'
const profile = process.env.PROFILE === '1' && cpuOnly
const cold = siege && !pictures && !cpuOnly && process.env.COLD === '1'
const raw = await readFile(plates.town.save, 'utf8')
await mkdir(dirname(prefix), { recursive: true })
const all = {
  farm: plates.farm,
  town: plates.town,
  street: plates.street,
  wide: plates.wide,
  battle: { at: [-6, 26], d: 26, yaw: 0.25, tilt: 0.6 },
  rain: plates.rain,
  snow: plates.street,
}
// VIEWS=farm,street picks some; the farm is the scene for the beasts
const views = process.env.VIEWS
  ? Object.fromEntries(process.env.VIEWS.split(',').map(k => [k, all[k]]))
  : Object.fromEntries(Object.entries(all).filter(([k]) => k !== 'farm'))

const attacks = pictures
  ? { battle: all.battle, near: { at: [-7, 27], d: 6, yaw: 0.45, tilt: 0.32 }, far: { ...all.battle, d: 54 } }
  : cpuOnly
    ? { battle: all.battle, double: all.battle }
    : cold
      ? { build: all.battle, quiet: all.battle, assault: all.battle, double: all.battle }
      : { battle: all.battle, quiet: all.battle, assault: all.battle, double: all.battle }

async function start({ q, raw, pictures, prime }) {
  const proto = WebGL2RenderingContext.prototype,
    get = proto.getParameter
  proto.getParameter = function (p) {
    return p === this.RENDERER ? 'Census' : get.call(this, p)
  }
  if (!pictures)
    for (const key of [
      'drawElements',
      'drawArrays',
      'drawArraysInstanced',
      'drawElementsInstanced',
      'clear',
      'blitFramebuffer',
    ])
      proto[key] = () => {}
  const { attack, city } = await import('/src/probeScenes.ts')
  const now = performance.now.bind(performance)
  game.settings.quality = q
  game.settings.detail = look(q)
  const t = now()
  await game.solo('realm', raw, 101)
  game.paused = true
  game.busy = false
  game.modal = null
  await world.paints.decoded
  await world.surfaces?.ready
  world.pace.fixed = true
  const { renderer: r, people, canvas } = world,
    h = people.humans,
    gl = r.getContext()
  people.humansAsked = true
  r.info.autoReset = false
  const boot = now() - t
  let m
  const reset = () => {
    r.info.reset()
    m = { actors: 0, people: 0, fauna: 0, uploads: 0, bytes: 0, bones: 0, shader: 0, links: 0 }
  }
  reset()
  for (const [owner, key, label] of [
    [world, 'actors', 'actors'],
    [people, 'update', 'people'],
    [people.fauna, 'update', 'fauna'],
  ]) {
    if (!owner) continue
    const f = owner[key]
    owner[key] = function (...args) {
      const start = now()
      const v = f.apply(this, args)
      m[label] += now() - start
      return v
    }
  }
  for (const key of [
    'bufferData',
    'bufferSubData',
    'texSubImage2D',
    'compileShader',
    'linkProgram',
    'getProgramParameter',
    'getShaderInfoLog',
    'getProgramInfoLog',
  ]) {
    const fn = gl[key].bind(gl)
    gl[key] = (...a) => {
      if (key.startsWith('buffer')) {
        m.uploads++
        m.bytes += key === 'bufferData' ? a[1]?.byteLength || 0 : (a[4] || a[2].length) * a[2].BYTES_PER_ELEMENT
      } else if (key === 'texSubImage2D') {
        if (h && a.at(-1)?.buffer === h.data.buffer) m.bones += a[4] * a[5] * 16
      } else {
        const start = now(),
          v = fn(...a)
        if (key === 'linkProgram') m.links++
        m.shader += now() - start
        return v
      }
      return fn(...a)
    }
  }
  // Studio bypasses World.prepare. Isolate the same shared geometry upload.
  let infantry
  if (prime) {
    const stage = world.scene.clone(false)
    stage.background = null
    const camera = world.camera.clone()
    camera.layers.set(0)
    camera.position.set(0, 0, 3)
    camera.rotation.set(0, 0, 0)
    people.primeInfantry(stage, world.solidDepth)
    r.render(stage, camera)
    infantry = { ...m, calls: r.info.render.calls }
  }
  let army,
    s = game.state,
    yaw
  window.setup = (name, p) => {
    if (name === 'battle' || name === 'build') {
      s = attack(city(structuredClone(game.state), world))
      army = s.squads
      if (name === 'build') s.squads = []
      world.refresh(s)
    }
    // Change the squads on an existing town. Game updates ask refresh()
    // to check the geometry key before rendering the new snapshot.
    if (name === 'quiet') s = { ...s, squads: [] }
    if (name === 'assault') s.squads = army
    if (name === 'double') {
      s.squads = army.concat(
        army.map(u => ({
          ...u,
          id: u.id + 16,
          at: [u.at[0], u.at[1] + (u.side ? 2 : -2)],
          target: { ...u.target, id: u.target.id + 16 },
        }))
      )
    }
    if (name === 'quiet' || name === 'assault' || name === 'double') world.refresh(s, true)
    if (name === 'snow') {
      s = structuredClone(s)
      Object.assign(s.realm.sky, { snow: 90, kind: 'snow', since: s.tick - 1100, until: s.tick + 1500, wet: 0 })
      world.climate.last = -1
      // The pre-snowpack renderer has no sky.snow input. Feed its previous
      // painted snow uniform the same depth, leaving its old shaders intact.
      if (!world.snowfield) {
        const update = world.climate.update.bind(world.climate)
        world.climate.update = (...args) => {
          update(...args)
          world.climate.depth = 0.9
        }
      }
    }
    world.forecast = name === 'snow' ? undefined : (p.sky ?? { cloud: 0.1, rain: 0, wet: 0 })
    yaw = p.yaw
    Object.assign(world.goal, { x: p.at[0], z: p.at[1], distance: p.d, yaw, tilt: p.tilt })
    world.updateCamera(0, true)
    world.pass.invalidate()
    world.renderer.shadowMap.needsUpdate = true
  }
  window.frameAt = (i = 0) => {
    reset()
    if (pictures) performance.now = () => 7200 + (i * 1000) / 60
    world.goal.yaw = yaw + i * 0.0006
    const a = now()
    world.actors(s, s.tick + 0.6 + i / 6, 1 / 60, false)
    world.render(7.2 + i / 60, 1 / 60, 0, null, false, 0.45)
    const total = now() - a
    if (pictures) performance.now = now
    const { calls, triangles } = r.info.render
    return {
      ...m,
      total,
      calls,
      triangles,
      programs: r.info.programs.length,
      rows: h?.used || 0,
      ...(pictures || !calls
        ? {}
        : {
            roster: people.roster.size,
            outlined: people.outlined,
            rigid: people.parts.reduce(
              (n, part) => {
                n.eye += part.mesh.count
                n.sun += part.sunlight?.count || 0
                n.mirror += part.reflected?.count || 0
                return n
              },
              { eye: 0, sun: 0, mirror: 0 }
            ),
          }),
      depth: world.climate.depth,
      ...r.info.memory,
    }
  }
  window.activate = async () => {
    if (!h || q === 'low') return
    const a = now()
    reset()
    let peak = 0,
      last = now(),
      timer
    const sample = () => {
      const t = now()
      peak = Math.max(peak, t - last)
      last = t
      timer = setTimeout(sample, 4)
    }
    sample()
    try {
      await h.load()
      sampleEnd()
    } finally {
      clearTimeout(timer)
    }
    function sampleEnd() {
      peak = Math.max(peak, now() - last)
    }
    return { ...m, peak, elapsed: now() - a }
  }
  window.sample = () => {
    const orig = [r.render, r.setRenderTarget, r.clear]
    r.render = r.setRenderTarget = r.clear = () => {}
    const frames = Array.from({ length: 44 }, (_, i) => frameAt(i + 2)).slice(12)
    ;[r.render, r.setRenderTarget, r.clear] = orig
    const med = k => frames.map(f => f[k]).sort((a, b) => a - b)[16]
    if (gl.isContextLost()) throw Error('Context lost')
    return {
      actors: frames.reduce((n, f) => n + f.actors, 0) / frames.length,
      people: med('people'),
      fauna: med('fauna'),
      frame: med('total'),
      beasts: world.people.fauna?.beasts?.used ?? 0,
    }
  }
  return {
    boot,
    infantry,
    size: [canvas.width, canvas.height],
    parallel: !!gl.getExtension('KHR_parallel_shader_compile'),
  }
}
for (const q of qualities)
  await studio(pictures ? 800 : 1920, pictures ? 450 : 1080, async page => {
    const result = await page.evaluate(start, { q, raw, pictures, prime: cold && process.env.PRIME === '1' })
    console.log(q, result)
    if (cpuOnly) {
      // Run this mode in sequence on each revision to limit VM contention.
      // Same poses and frusta. No draw, shader compilation or GPU upload.
      await page.evaluate(
        async ({ q, beasts }) => {
          const h = world.people.humans
          if (h && q !== 'low') {
            h.prepare = undefined
            await h.load()
          }
          // BEASTS=0 keeps the rigid animals, as before the skinned ones
          const b = world.people.fauna?.beasts
          if (b && q !== 'low') {
            b.enabled = beasts
            if (beasts) {
              b.prepare = undefined
              await b.load()
            }
          }
        },
        { q, beasts: process.env.BEASTS !== '0' }
      )
      for (const [name, p] of Object.entries(siege ? attacks : views)) {
        result[name] = await page.evaluate(
          ({ name, p, siege }) => {
            setup(name, p)
            sample()
            if (siege) {
              // Wait for outstanding texture uploads before profiling JS.
              const gl = world.renderer.getContext()
              gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, new Uint8Array(4))
              sample()
            }
            const runs = Array.from({ length: siege ? 7 : 3 }, () => sample())
            return Object.fromEntries(
              Object.keys(runs[0]).map(k => [k, runs.map(r => r[k]).sort((a, b) => a - b)[runs.length >> 1]])
            )
          },
          { name, p, siege }
        )
        console.log(q, name, result[name])
        if (profile) {
          const cdp = await page.context().newCDPSession(page)
          await cdp.send('Profiler.enable')
          await cdp.send('Profiler.setSamplingInterval', { interval: 250 })
          await cdp.send('Profiler.start')
          await page.evaluate(() => {
            for (let i = 0; i < 5; i++) sample()
          })
          const { profile: trace } = await cdp.send('Profiler.stop')
          await cdp.detach()
          await writeFile(prefix + '-' + q + '-' + name + '.cpuprofile', JSON.stringify(trace))
        }
      }
      await writeFile(prefix + '-' + q + '.json', JSON.stringify(result, null, 2))
      return
    }
    if (!pictures) {
      result.plain = await page.evaluate(
        ({ p, cold }) => {
          setup(cold ? 'quiet' : 'street', p)
          frameAt()
          return frameAt(1)
        },
        { p: views.street, cold }
      )
    }
    result.pack = await page.evaluate(() => activate())
    if (!pictures) {
      result.first = await page.evaluate(() => {
        world.renderer.shadowMap.needsUpdate = true
        return frameAt(2)
      })
      console.log('pack', result.pack, result.first)
    }
    for (const [name, p] of Object.entries(siege ? attacks : views)) {
      const row = await page.evaluate(
        ({ name, p, pictures, siege }) => {
          setup(name, p)
          if (pictures && siege) {
            // Exercise a staggered update as well as a fresh pose.
            frameAt(0)
            frameAt(1)
            world.renderer.shadowMap.needsUpdate = true
            world.pass.invalidate()
          }
          const first = frameAt(pictures && siege ? 2 : 0)
          if (pictures) return { first, png: world.canvas.toDataURL().split(',')[1] }
          const warm = frameAt(1)
          return { first, warm, cpu: sample() }
        },
        { name, p, pictures, siege }
      )
      if (row.png) await writeFile(prefix + '-' + q + '-' + name + '.png', Buffer.from(row.png, 'base64'))
      delete row.png
      result[name] = row
      console.log(q, name, row.first.calls, row.first.triangles, row.first.depth, row.cpu)
    }
    if (!pictures && process.env.BROWSER !== 'webkit') {
      const cdp = await page.context().newCDPSession(page)
      await cdp.send('HeapProfiler.collectGarbage')
      result.heap = await cdp.send('Runtime.getHeapUsage')
    }
    await writeFile(prefix + '-' + q + '.json', JSON.stringify(result, null, 2))
  })
