/** What `effort` of src/world/device.ts measures on this machine. */
import { chromium } from 'playwright'
import { existsSync } from 'node:fs'
const env = process.env
const browser = await chromium.launch({
  executablePath: existsSync('/usr/bin/chromium') ? '/usr/bin/chromium' : undefined,
  args: ['--use-angle=gl-egl', '--ignore-gpu-blocklist'],
  env: { ...env, ...(env.GPU ? { LD_PRELOAD: env.GPU } : {}) },
})
const page = await browser.newPage()
await page.route('**/src/main.ts*', r => r.fulfill({ contentType: 'text/javascript', body: '' }))
await page.goto('http://localhost:' + (env.PORT || 5201) + '/')
console.log(
  await page.evaluate(async () => {
    const { effort, graphics, suggested } = await import('/src/world/device.ts')
    const gl = document.createElement('canvas').getContext('webgl2')
    return [graphics(gl), effort(gl), effort(gl), effort(gl), suggested()]
  })
)
await browser.close()
