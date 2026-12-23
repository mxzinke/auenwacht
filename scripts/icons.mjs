// Paint the crest as app icons with Chromium: node scripts/icons.mjs [folder]
import { chromium } from '@playwright/test'
import { readFileSync } from 'node:fs'
import { join } from 'node:path'

const dir = process.argv[2] || 'public'
const src = readFileSync('public/crest.svg', 'utf8')
const plate = src
  .replace(
    '<defs>',
    '<rect width="128" height="128" fill="#122630"/><g transform="translate(16 16) scale(.75)"><defs>'
  )
  .replace('</svg>', '</g></svg>')
const browser = await chromium.launch({ executablePath: process.env.CHROMIUM })
const page = await browser.newPage()
async function paint(svg, size, file) {
  await page.setViewportSize({ width: size, height: size })
  const data = 'data:image/svg+xml;base64,' + Buffer.from(svg).toString('base64')
  await page.setContent(`<body style="margin:0"><img src="${data}" width="${size}" height="${size}">`)
  await page.screenshot({ path: join(dir, file), omitBackground: true })
}
await paint(src, 192, 'icon-192.png')
await paint(src, 512, 'icon-512.png')
await paint(plate, 512, 'maskable.png')
await paint(plate, 180, 'apple-touch-icon.png')
await browser.close()
