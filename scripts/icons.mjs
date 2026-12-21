import { execFileSync } from 'node:child_process'
import { readFileSync, writeFileSync, mkdirSync, copyFileSync } from 'node:fs'

const dir = '.local/icons'
mkdirSync(dir, { recursive: true })
const src = readFileSync('public/crest.svg', 'utf8')
const plate = src
  .replace(
    '<defs>',
    '<rect width="128" height="128" fill="#122630"/><g transform="translate(16 16) scale(.75)"><defs>'
  )
  .replace('</svg>', '</g></svg>')
writeFileSync(dir + '/plate.svg', plate)
function exportIcons(svg, size) {
  execFileSync('node_modules/.bin/tauri', ['icon', svg, '-o', dir, ...size.flatMap(v => ['-p', String(v)])])
}
exportIcons('public/crest.svg', [192, 512])
for (const size of [192, 512]) copyFileSync(dir + '/' + size + 'x' + size + '.png', 'public/icon-' + size + '.png')
exportIcons(dir + '/plate.svg', [180, 512])
copyFileSync(dir + '/512x512.png', 'public/maskable.png')
copyFileSync(dir + '/180x180.png', 'public/apple-touch-icon.png')
