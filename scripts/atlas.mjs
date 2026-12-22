// Bakes the two sheets every wall, roof and coat is dressed in:
// src/art/surfaces.webp (colour) and src/art/relief.webp. Painted from
// scripts/art/atlas.ts and the scans of scripts/surfaces.sh. Needs
// ImageMagick. Run it after changing either: node scripts/atlas.mjs
import { createServer } from 'vite'
import { chromium } from 'playwright'
import { execFileSync } from 'node:child_process'
import { existsSync } from 'node:fs'
const server = await createServer({ server: { port: 5195, host: '127.0.0.1' }, logLevel: 'error' })
await server.listen()
const browser = await chromium.launch({
  executablePath: existsSync('/usr/bin/chromium') ? '/usr/bin/chromium' : undefined,
})
try {
  const page = await browser.newPage()
  await page.route('**/src/main.ts', route => route.fulfill({ contentType: 'text/javascript', body: '' }))
  await page.goto('http://127.0.0.1:5195')
  const sheets = await page.evaluate(async () => (await import('/scripts/art/atlas.ts')).bake())
  // Leaves need clean edges, slopes need their colour channels unblurred.
  const quality = {
    surfaces: ['-quality', '90', '-define', 'webp:alpha-quality=95,webp:exact=true,webp:method=6'],
    relief: ['-quality', '90', '-define', 'webp:use-sharp-yuv=1,webp:method=6'],
  }
  for (const [name, url] of Object.entries(sheets)) {
    const target = `src/art/${name}.webp`
    execFileSync('convert', ['png:-', ...quality[name], target], { input: Buffer.from(url.split(',')[1], 'base64') })
    if (process.env.PNG)
      execFileSync('convert', ['png:-', `${process.env.PNG}/${name}.png`], {
        input: Buffer.from(url.split(',')[1], 'base64'),
      })
    console.log(target)
  }
} finally {
  await browser.close()
  await server.close()
}
