// Render menu miniatures straight from the procedural 3D models. Output is a
// single optional WebP atlas, reproducible without a modelling application.
import { software } from './browser.mjs'
import { createServer } from 'vite'
import { chromium, webkit } from 'playwright'
import { mkdir, writeFile } from 'node:fs/promises'
import { execFileSync } from 'node:child_process'
import { existsSync, readFileSync } from 'node:fs'

// The order of the sheet is that of src/ui/icons.ts.
const types = [
  ...readFileSync('src/ui/icons.ts', 'utf8')
    .match(/const sheet = \[([^\]]+)\]/)[1]
    .matchAll(/'(\w+)'/g),
].map(m => m[1])
const columns = 7,
  rows = 6
if (types.length > columns * rows) throw Error('Das Blatt ist voll')
const server = await createServer({ server: { port: 5194, host: '127.0.0.1' }, logLevel: 'error' })
await server.listen()
const browser = await (process.env.BROWSER === 'webkit'
  ? webkit.launch()
  : chromium.launch({
      executablePath: existsSync('/usr/bin/chromium') ? '/usr/bin/chromium' : undefined,
      args: software,
    }))
try {
  const page = await browser.newPage()
  await page.route('**/src/main.ts', route => route.fulfill({ contentType: 'text/javascript', body: '' }))
  await page.goto('http://127.0.0.1:5194')
  const url = await page.evaluate(
    async ([types, columns, rows]) => {
      const [T, { house, sails, construction }, { castle, fort, watchtower, bridge }, { paintKit, surfacesOf }] =
        await Promise.all([
          import('/node_modules/three/build/three.module.js'),
          import('/src/world/houses.ts'),
          import('/src/world/castle.ts'),
          import('/src/world/materials.ts'),
        ])
      // Cones on the poles and grapes on the terraces.
      const { almanac } = await import('/src/world/rising.ts')
      almanac.season = 2
      const { cavalry, LANCE_GRIP } = await import('/src/world/cavalry.ts')
      function knight() {
        const k = cavalry(0, true)
        return {
          mesh(mat) {
            const body = k.horse.mesh(mat)
            const add = (part, x = 0, y = 0, z = 0, rx = 0) => {
              const obj = part.mesh(mat)
              obj.position.set(x, y, z)
              obj.rotation.x = rx
              body.add(obj)
            }
            add(k.neck, 0, 0.79, 0.3)
            add(k.tail, 0, 0.86, -0.55)
            for (const x of [-0.153, 0.153])
              for (const z of [-0.341, 0.341]) {
                add(z > 0 ? k.fore : k.haunch, x, 0.62, z)
                add(k.leg, x, 0.319, z)
                add(k.hoof, x, 0.113, z)
              }
            add(k.rider)
            add(k.mail)
            add(k.shield)
            add(k.lance, ...LANCE_GRIP, 0.65)
            body.rotation.y = 0.42
            return body
          },
        }
      }
      // Drawn four times as large and scaled down, so battens and tiles stay fine.
      const res = 224,
        fine = res * 4,
        render = new T.WebGLRenderer({ alpha: true, antialias: true, preserveDrawingBuffer: true })
      render.setSize(fine, fine)
      render.shadowMap.enabled = true
      render.shadowMap.type = T.PCFShadowMap
      // Walls and palisades reach into the hill they stand on.
      const ground = new T.Plane(new T.Vector3(0, 1, 0), 0.02)
      const album = document.createElement('canvas')
      album.width = columns * res
      album.height = rows * res
      const page = album.getContext('2d')
      page.imageSmoothingQuality = 'high'
      const mat = paintKit()
      await surfacesOf(mat).ready
      const { FloraPaint } = await import('/src/world/canopy.ts')
      const flora = new FloraPaint(mat)
      await flora.decoded
      for (const [i, t] of types.entries()) {
        const sc = new T.Scene()
        const key = new T.DirectionalLight(0xffebce, 5.2)
        key.position.set(-9, 15, 13)
        key.castShadow = true
        key.shadow.mapSize.set(2048, 2048)
        key.shadow.radius = 3
        key.shadow.normalBias = 0.03
        sc.add(key, new T.HemisphereLight(0xeaf2ff, 0xc4ab90, 3))
        const kit =
          t === 'rider'
            ? knight()
            : t === 'castle'
              ? castle(0, false, false)
              : t === 'tower'
                ? watchtower(0)
                : t === 'building'
                  ? construction()
                  : t === 'road'
                    ? bridge()
                    : ['gate', 'timber', 'stone'].includes(t)
                      ? fort({ kind: t, a: [-1.6, 0], b: [1.6, 0], id: 5, open: false, hp: 100 }, 0)
                      : house(t, i, 0)
        const mesh = kit.mesh(mat)
        sc.add(mesh)
        if (kit.leaves && !kit.leaves.empty) {
          const leaves = kit.leaves.mesh(flora.leaves)
          leaves.customDepthMaterial = flora.depth
          mesh.add(leaves)
        }
        for (const motor of kit.motors ?? []) {
          if (motor.motion === 'glow') continue
          const part = motor.kit.mesh(mat)
          part.position.set(...motor.at)
          part.rotation.y = motor.yaw
          mesh.add(part)
        }
        if (kit.sails) {
          const blades = sails().mesh(mat)
          blades.position.set(...kit.sails)
          blades.rotation.z = 0.51
          mesh.add(blades)
        }
        mesh.traverse(o => (o.castShadow = o.receiveShadow = true))
        const wall = ['timber', 'stone', 'gate'].includes(t)
        render.clippingPlanes = wall ? [ground] : []
        const camera = new T.OrthographicCamera(-1, 1, 1, -1, 0.1, 175)
        const bounds = new T.Box3().setFromObject(mesh),
          at = bounds.getCenter(new T.Vector3())
        const wide = bounds.getBoundingSphere(new T.Sphere()).radius
        key.position.setLength(wide * 3).add(at)
        key.target.position.copy(at)
        sc.add(key.target)
        Object.assign(key.shadow.camera, { left: -wide, right: wide, top: wide, bottom: -wide, far: wide * 6 })
        camera.position.copy(at).add(new T.Vector3(16, 16, 30))
        camera.lookAt(at)
        camera.updateMatrixWorld()
        let b = new T.Box3(),
          v = new T.Vector3()
        mesh.traverse(obj => {
          if (!obj.geometry) return
          const a = obj.geometry.attributes.position
          for (let j = 0; j < a.count; j++) {
            v.fromBufferAttribute(a, j).applyMatrix4(obj.matrixWorld)
            if (wall) v.y = Math.max(0, v.y)
            v.applyMatrix4(camera.matrixWorldInverse)
            b.expandByPoint(v)
          }
        })
        const k = b.getCenter(v),
          s = b.getSize(new T.Vector3()),
          d = Math.max(s.x, s.y) * 0.539
        camera.left = k.x - d
        camera.right = k.x + d
        camera.top = k.y + d
        camera.bottom = k.y - d
        camera.updateProjectionMatrix()
        render.render(sc, camera)
        page.drawImage(render.domElement, (i % columns) * res, Math.floor(i / columns) * res, res, res)
      }
      return album.toDataURL('image/png')
    },
    [types, columns, rows]
  )
  await mkdir('.local', { recursive: true })
  await writeFile('.local/portraits.png', Buffer.from(url.split(',')[1], 'base64'))
  const format = ['-c:v', 'libwebp', '-quality', '88', '-compression_level', '6']
  execFileSync('ffmpeg', ['-v', 'error', '-y', '-i', '.local/portraits.png', ...format, 'src/art/portraits.webp'])
} finally {
  await browser.close()
  await server.close()
}
