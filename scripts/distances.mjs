import { studio, plates } from './studio.mjs'
import { writeFile } from 'node:fs/promises'
const prefix = process.argv[2] || '.local/distances'
const pan = process.env.PAN === '1'
const pictures = pan || process.env.PICTURES === '1'
const distances =
  process.env.DISTANCES?.split(',').map(Number) ??
  (pan ? [20, 23, 24, 25, 27, 30, 32, 36, 40, 41, 42, 44, 46, 49, 51, 54, 60] : [13, 24, 46, 78])
await studio(pan ? 448 : pictures ? 640 : 1920, pan ? 252 : pictures ? 360 : 1080, async (page, load) => {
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
  await page.evaluate(async separate => {
    await world.surfaces.ready
    if (separate) {
      const { glassOf } = await import('/src/world/materials.ts')
      const clear = world.clearRoofs.bind(world)
      world.clearRoofs = following => {
        clear(following)
        for (const b of world.models.values()) {
          const m = b.faces[0]
          if (!b.lowered && m?.material === world.material && m.geometry.groups.length === 2)
            m.material = [world.material, glassOf(world.material)]
        }
      }
    }
    world.pace.fixed = true
    window.city = scenes.city(game.state, world)
    world.refresh(city)
    world.forecast = { cloud: 0.1, rain: 0, wet: 0 }
  }, process.env.SEPARATE === '1')
  const results = []
  for (const q of (process.env.Q || (pictures ? 'low' : 'low,normal')).split(',')) {
    await page.evaluate(q => {
      if (q !== 'low') world.setQuality(look(q), city)
    }, q)
    for (const distance of distances) {
      const { png, ...row } = await page.evaluate(
        ({ q, distance, pictures, pan }) => {
          const { renderer: r, canvas } = world
          const camera = scenes.views[distance === 13 ? 2 : 1]
          Object.assign(world.goal, camera, {
            distance,
            tilt: pan ? 0.65 : distance === 13 ? 0.42 : distance === 24 ? 0.56 : distance === 46 ? 0.72 : 0.86,
          })
          world.updateCamera(0, true)
          const draw = r.renderBufferDirect
          const parts = {},
            calls = {},
            panes = {}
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
            const before = r.info.render.triangles,
              count = r.info.render.calls
            draw.call(this, camera, scene, geometry, mat, obj, group)
            const part = (parts[pass] ??= {})
            const issued = r.info.render.calls - count
            calls[pass] = (calls[pass] || 0) + issued
            if (group?.materialIndex === 1 && (kind === 'building' || kind === 'place')) {
              if (r.info.render.triangles - before !== group.count / 3) throw Error('Unvollständige Scheibe')
              panes[pass] = (panes[pass] || 0) + issued
            }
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
          return { q, distance, parts, calls, panes, first, warm: r.info.render.triangles }
        },
        { q, distance, pictures, pan }
      )
      if (png) await writeFile(prefix + '-' + q + distance + '.png', Buffer.from(png, 'base64'))
      console.log(JSON.stringify(row))
      results.push(row)
    }
  }
  if (!pictures) await writeFile(prefix + '.json', JSON.stringify(results, null, 2))
})
