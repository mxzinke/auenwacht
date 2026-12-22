import { studio, plates } from './studio.mjs'
import { writeFile } from 'node:fs/promises'
const prefix = process.argv[2] || '.local/distances'
const pictures = process.env.PICTURES === '1'
await studio(pictures ? 640 : 1920, pictures ? 360 : 1080, async (page, load) => {
  await page.evaluate(async pictures => {
    window.scenes = await import('/src/probeScenes.ts')
    const proto = WebGL2RenderingContext.prototype,
      get = proto.getParameter
    proto.getParameter = function (id) {
      return id === this.RENDERER ? 'Census' : get.call(this, id)
    }
    if (!pictures)
      for (const name of [
        'clear',
        'blitFramebuffer',
        'drawArrays',
        'drawElements',
        'drawArraysInstanced',
        'drawElementsInstanced',
      ])
        proto[name] = () => {}
  }, pictures)
  await load(plates.town.save, 'low')
  await page.evaluate(() => {
    world.pace.fixed = true
    window.city = scenes.city(game.state, world)
    world.refresh(city)
    world.forecast = { cloud: 0.1, rain: 0, wet: 0 }
  })
  const results = []
  for (const q of (process.env.Q || (pictures ? 'low' : 'low,normal')).split(',')) {
    await page.evaluate(q => {
      if (q !== 'low') world.setQuality(look(q), city)
    }, q)
    for (const distance of [13, 24, 46, 78]) {
      const { png, ...row } = await page.evaluate(
        ({ q, distance, pictures }) => {
          const { renderer: r, canvas } = world
          const camera = scenes.views[distance === 13 ? 2 : 1]
          Object.assign(world.goal, camera, {
            distance,
            tilt: distance === 13 ? 0.42 : distance === 24 ? 0.56 : distance === 46 ? 0.72 : 0.86,
          })
          world.updateCamera(0, true)
          const draw = r.renderBufferDirect
          const parts = {}
          r.renderBufferDirect = function (camera, scene, geometry, mat, obj, group) {
            let top = obj
            while (top.parent && top.parent !== world.scene) top = top.parent
            const kind =
              top === world.people.group
                ? 'people'
                : top === world.flora
                  ? obj.material === world.paints.leaves
                    ? 'trees'
                    : obj.material === world.paints.meadow
                      ? 'grass'
                      : 'nature'
                  : obj.userData.hit?.type || obj.name || 'other'
            const pass = camera === world.sun.shadow.camera ? 'shadow' : camera === world.camera ? 'scene' : 'other'
            const before = r.info.render.triangles
            draw.call(this, camera, scene, geometry, mat, obj, group)
            const part = (parts[pass] ??= {})
            part[kind] = (part[kind] || 0) + r.info.render.triangles - before
          }
          world.renderer.shadowMap.needsUpdate = true
          world.actors(city, city.tick + 0.6, 0.1)
          r.info.reset()
          world.render(7.2, 0.1, 0, null, false, 0.45)
          const first = r.info.render.triangles
          r.renderBufferDirect = draw
          if (pictures) return { png: canvas.toDataURL().split(',')[1], q, distance, first }
          world.goal.yaw += 0.007
          world.actors(city, city.tick + 0.7, 1 / 60)
          r.info.reset()
          world.render(7.21, 1 / 60, 0, null, false, 0.45)
          return { q, distance, parts, first, warm: r.info.render.triangles }
        },
        { q, distance, pictures }
      )
      if (png) await writeFile(prefix + '-' + q + distance + '.png', Buffer.from(png, 'base64'))
      console.log(JSON.stringify(row))
      results.push(row)
    }
  }
  if (!pictures) await writeFile(prefix + '.json', JSON.stringify(results, null, 2))
})
