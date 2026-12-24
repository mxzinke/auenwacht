// Writes the shared pictures and shapes of both probes to proben/gut/.
// GPU=$PWD/.local/gpu/node.so node proben/ausfuhr/lauf.mjs [step ...]   (Vite running on 5201)
import { mkdir, writeFile, appendFile } from 'node:fs/promises'
import { execFileSync } from 'node:child_process'
import { rmSync } from 'node:fs'
import { studio } from '../../scripts/studio.mjs'
const out = 'proben/gut/'
await mkdir(out, { recursive: true })
const steps = process.argv.slice(2)
await studio(1280, 800, async (page, load) => {
  await page.exposeFunction('put', async (name, data) => {
    const more = name[0] === '+',
      path = out + (more ? name.slice(1) : name)
    await (more ? appendFile : writeFile)(path, Buffer.from(data, 'base64'))
  })
  await load('tests/chroniken/Voll.auen', 'high', 1)
  const report = await page.evaluate(async steps => {
    world.refresh(game.state)
    for (let i = 0; i < 300 && !world.flora?.catalogue?.some(s => s.cells.size); i++) await new Promise(r => setTimeout(r, 200))
    await new Promise(r => setTimeout(r, 4000))
    world.refresh(game.state)
    world.updateCamera(0, true)
    const a = await import('/proben/ausfuhr/seite.ts')
    return await a.run(steps)
  }, steps)
  console.log(JSON.stringify(report, null, 1))
})
for (const f of (await import('node:fs')).readdirSync(out).filter(f => f.endsWith('.rgba'))) {
  const [, name, size] = f.match(/^(.*)\.(\d+x\d+)\.rgba$/)
  execFileSync('convert', ['-size', size, '-depth', '8', 'rgba:' + out + f, ...(name === 'laub' ? [] : ['-alpha', 'off']), out + name + '.png'])
  rmSync(out + f)
}
