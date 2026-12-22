// Walks through every page on desktop and tablet sizes and lists what
// overlaps, leaves the screen, hides a button or is too small for a finger.
// Usage: PORT=5201 node scripts/layouts.mjs <folder for pictures> [size ...]
// with `npx vite --port 5201` running.
import { chromium } from 'playwright'
import { existsSync } from 'node:fs'
import { mkdir, readFile, writeFile } from 'node:fs/promises'

const sizes = {
  upright: { width: 820, height: 1180, touch: true },
  tablet: { width: 1180, height: 820, touch: true },
  small: { width: 1024, height: 768, touch: true },
  laptop: { width: 1366, height: 768 },
  desktop: { width: 1920, height: 1080 },
}
const book = name => 'tests/chroniken/' + name + '.auen'
const tour = [
  {
    save: book('Linde'),
    acts: [
      '',
      'panel:army',
      'panel:trade',
      'panel:castle',
      'panel:ledger',
      'panel:guilds',
      'panel:squads',
      'panel:paths',
      'shelf:0',
      'shelf:1',
      'shelf:2',
      'shelf:3',
      'book:seals',
      'book:estate',
      'book:houses',
      'book:requests',
      'almanac',
      'stores',
      'dialog:menu',
      'dialog:view',
      'dialog:linden',
      'dialog:charter',
      'dialog:masters',
      'dialog:map',
      'dialog:help',
      'dialog:about',
      'dialog:new',
      'site:0',
      'site:3',
    ],
  },
  { save: book('Vor-der-Fehde'), acts: ['', 'dialog:feud', 'dialog:post'] },
  { save: book('Fass-am-Tor'), acts: ['', 'dialog:plot', 'dialog:post'] },
  { save: book('Hunger'), acts: ['', 'stores', 'panel:castle'] },
]
const [folder, ...wanted] = process.argv.slice(2)
if (!folder) throw Error('node scripts/layouts.mjs <folder> [' + Object.keys(sizes).join(' | ') + ']')
await mkdir(folder, { recursive: true })

function inspect(touch) {
  const seen = e => {
    const r = e.getBoundingClientRect(),
      s = getComputedStyle(e)
    return r.width > 1 && r.height > 1 && s.visibility !== 'hidden' && s.display !== 'none' && +s.opacity > 0.05
  }
  const label = e =>
    (e.dataset.act || e.id || e.className?.baseVal || e.className || e.tagName) +
    ' „' +
    (e.getAttribute('aria-label') || e.textContent || '').replace(/\s+/g, ' ').trim().slice(0, 40) +
    '“'
  const found = []
  const modal = document.querySelector('#dialog')
  const open = modal && seen(document.querySelector('#shade')) && modal.children.length > 0
  const blocks = [
    ...document.querySelectorAll('#head,#quest,#herald,#status,#post,#dock,#panel,#tools,#map-box,#almanac'),
  ]
    .filter(e => seen(e) && (e.children.length || e.textContent.trim()))
    .filter(e => getComputedStyle(e).pointerEvents !== 'none' || e.id === 'head')
  if (!open)
    for (let i = 0; i < blocks.length; i++)
      for (let j = i + 1; j < blocks.length; j++) {
        const a = blocks[i],
          b = blocks[j]
        if (a.contains(b) || b.contains(a)) continue
        const p = a.getBoundingClientRect(),
          q = b.getBoundingClientRect()
        const w = Math.min(p.right, q.right) - Math.max(p.left, q.left),
          h = Math.min(p.bottom, q.bottom) - Math.max(p.top, q.top)
        if (w > 3 && h > 3) found.push(['überlappt', a.id + ' / ' + b.id, Math.round(w) + '×' + Math.round(h)])
      }
  const root = open ? modal : document.body
  const scroller = e => {
    for (let p = e.parentElement; p && p !== document.body; p = p.parentElement)
      if (/auto|scroll/.test(getComputedStyle(p).overflowY + getComputedStyle(p).overflowX)) return p
  }
  for (const e of root.querySelectorAll('button,input,select,a[href]')) {
    if (!seen(e) || e.disabled || e.type === 'file') continue
    const r = e.getBoundingClientRect(),
      box = scroller(e)?.getBoundingClientRect(),
      x = (r.left + r.right) / 2,
      y = (r.top + r.bottom) / 2
    if (box && (y < box.top || y > box.bottom || x < box.left || x > box.right)) continue
    if (r.left < -1 || r.right > innerWidth + 1 || r.top < -1 || r.bottom > innerHeight + 1)
      found.push(['außerhalb', label(e)])
    const top = document.elementFromPoint(x, y)
    if (top && !e.contains(top) && !top.contains(e) && !e.closest('label')?.contains(top))
      found.push(['verdeckt', label(e), 'von ' + label(top)])
    // Links inside a sentence and the needle's wider reach are fine.
    if (touch && Math.min(r.width, r.height) < 40 && e.type !== 'checkbox' && !e.matches('a, .rose-pin'))
      found.push(['zu klein', label(e), Math.round(r.width) + '×' + Math.round(r.height)])
  }
  for (const e of root.querySelectorAll('b,p,span,small,h1,h2,h3,button,td,th,label')) {
    if (!seen(e) || !e.textContent.trim() || e.closest('svg')) continue
    const s = getComputedStyle(e)
    if (s.display !== 'inline' && e.scrollWidth > e.clientWidth + 2)
      found.push([
        s.textOverflow === 'ellipsis' ? 'gekürzt' : 'zu breit',
        label(e),
        e.scrollWidth + ' > ' + e.clientWidth,
      ])
  }
  return [...new Map(found.map(f => [f.join(), f])).values()]
}

const report = []
const browser = await chromium.launch({
  executablePath: process.env.CHROMIUM || (existsSync('/usr/bin/chromium') ? '/usr/bin/chromium' : undefined),
  args: ['--enable-unsafe-swiftshader', '--use-angle=swiftshader', '--ignore-gpu-blocklist'],
})
try {
  for (const name of wanted.length ? wanted : Object.keys(sizes)) {
    const { touch = false, ...viewport } = sizes[name]
    const context = await browser.newContext({ viewport, hasTouch: touch, isMobile: touch })
    const page = await context.newPage()
    page.setDefaultTimeout(240000)
    page.on('pageerror', e => {
      report.push([name, 'Fehler', e.message])
      console.error(e)
    })
    await page.route('**/src/main.ts*', route => route.fulfill({ contentType: 'text/javascript', body: '' }))
    await page.routeWebSocket(/.*/, () => {})
    await page.goto('http://localhost:' + (process.env.PORT || 5201) + '/')
    await page.evaluate(async touch => {
      const { App } = await import('/src/app.ts')
      window.game = new App()
      game.touch = touch
      game.settings.quality = 'low'
      game.settings.detail = (await import('/src/world/quality.ts')).appearance('low', { clarity: 0.5 })
      document.getElementById('splash').hidden = true
      for (const sheet of [
        'base',
        'hud',
        'sheets',
        'letters',
        'arrival',
        'crafts',
        'linden',
        'granary',
        'weather',
        'touch',
      ])
        await import('/src/ui/' + sheet + '.css')
      await document.fonts.ready
    }, touch)
    for (const { save, acts } of tour) {
      const raw = await readFile(save, 'utf8')
      await page.evaluate(async raw => {
        await game.solo('realm', raw, 101)
        game.paused = true
        game.busy = false
        game.modal = null
        await game.hud.openPages?.()
      }, raw)
      const chapter = save.split('/').at(-1).replace('.auen', '')
      for (const act of acts) {
        await page.evaluate(async act => {
          game.modal = null
          game.panel = null
          game.stores = game.almanac = false
          if (act) await game.act(act)
          game.hud.draw()
          game.draw(performance.now())
          await new Promise(ok => setTimeout(ok, 350))
          game.hud.draw()
        }, act)
        const found = await page.evaluate(inspect, touch)
        const file = [name, chapter, act.replace(':', '-') || 'offen'].join('_') + '.png'
        await page.screenshot({ path: folder + '/' + file, animations: 'disabled' })
        for (const f of found) {
          report.push([name, chapter, act, ...f])
          console.log([name, chapter, act || 'offen', ...f].join(' | '))
        }
      }
    }
    await context.close()
  }
} finally {
  await browser.close()
  await writeFile(folder + '/bericht.json', JSON.stringify(report, null, 1))
}
console.log(report.length + ' Stellen')
