// Render menu miniatures straight from the procedural 3D models. Output is a
// single optional WebP atlas, reproducible without a modelling application.
import { createServer } from 'vite'
import { chromium } from 'playwright'
import { writeFile } from 'node:fs/promises'
import { existsSync } from 'node:fs'
const server = await createServer({ server: { port: 5194, host: '127.0.0.1' }, logLevel: 'error' })
await server.listen()
const browser = await chromium.launch({
  executablePath: existsSync('/usr/bin/chromium') ? '/usr/bin/chromium' : undefined,
  args: ['--enable-unsafe-swiftshader'],
})
try {
  const page = await browser.newPage()
  await page.route('**/src/main.ts', route => route.fulfill({ contentType: 'text/javascript', body: '' }))
  await page.goto('http://127.0.0.1:5194')
  const url = await page.evaluate(async () => {
    const [T, { house, sails, construction }, { castle, fort, watchtower, bridge }, { paintKit, surfacesOf }] =
      await Promise.all([
        import('/node_modules/three/build/three.module.js'),
        import('/src/world/houses.ts'),
        import('/src/world/castle.ts'),
        import('/src/world/materials.ts'),
      ])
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
    const res = 224,
      render = new T.WebGLRenderer({ alpha: true, antialias: true, preserveDrawingBuffer: true })
    render.setSize(res * 4, res * 6)
    render.setScissorTest(true)
    const mat = paintKit()
    await surfacesOf(mat).ready
    const types = [
      'woodcutter',
      'quarry',
      'farm',
      'mill',
      'bakery',
      'mine',
      'house',
      'smithy',
      'tower',
      'castle',
      'market',
      'timber',
      'stone',
      'gate',
      'road',
      'building',
      'stable',
      'rider',
      'church',
      'gable',
      'fisher',
    ]
    for (const [i, t] of types.entries()) {
      const sc = new T.Scene()
      const key = new T.DirectionalLight(0xffebce, 2.77)
      key.position.set(-4, 7, 5)
      sc.add(key, new T.HemisphereLight(0xfffcfa, 0xbfb3a7, 1.67))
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
      if (kit.sails) {
        const blades = sails().mesh(mat)
        blades.position.set(...kit.sails)
        blades.rotation.z = 0.51
        mesh.add(blades)
      }
      const camera = new T.OrthographicCamera(-1, 1, 1, -1, 0.1, 175)
      const bounds = new T.Box3().setFromObject(mesh),
        at = bounds.getCenter(new T.Vector3())
      camera.position.copy(at).add(new T.Vector3(16, 16, 30))
      camera.lookAt(at)
      camera.updateMatrixWorld()
      let b = new T.Box3(),
        v = new T.Vector3()
      mesh.traverse(obj => {
        if (!obj.geometry) return
        const a = obj.geometry.attributes.position
        for (let j = 0; j < a.count; j++) {
          v.fromBufferAttribute(a, j).applyMatrix4(obj.matrixWorld).applyMatrix4(camera.matrixWorldInverse)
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
      render.setViewport((i % 4) * res, (5 - (i >> 2)) * res, res, res)
      render.setScissor((i % 4) * res, (5 - (i >> 2)) * res, res, res)
      render.render(sc, camera)
    }
    return render.domElement.toDataURL('image/webp', 0.94)
  })
  await writeFile('src/art/portraits.webp', Buffer.from(url.split(',')[1], 'base64'))
} finally {
  await browser.close()
  await server.close()
}
