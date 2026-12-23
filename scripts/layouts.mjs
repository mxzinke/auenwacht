// Walks through every page on desktop and tablet sizes and lists what
// overlaps, leaves the screen, hides a button or is too small for a finger.
// Usage: PORT=5201 node scripts/layouts.mjs <folder for pictures> [size ...]
// with `npx vite --port 5201` running.
import { hardware, software } from './browser.mjs'
import { chromium } from 'playwright'
import { existsSync } from 'node:fs'
import { mkdir, readFile, writeFile } from 'node:fs/promises'

const sizes = {
  upright: { width: 820, height: 1180, touch: true },
  tablet: { width: 1180, height: 820, touch: true },
  small: { width: 1024, height: 768, touch: true },
  laptop: { width: 1366, height: 768 },
  narrow: { width: 900, height: 600 },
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
      'shelf:4',
      'shelf:5',
      'book:guide',
      'book:court',
      'book:annals',
      'book:parish',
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
      'site:1',
      'site:14',
      'site:25',
    ],
  },
  { save: book('Vor-der-Fehde'), acts: ['', 'dialog:feud', 'dialog:post'] },
  { save: book('Fass-am-Tor'), acts: ['', 'dialog:plot', 'dialog:post'] },
  { save: book('Kunz-hat-den-Baumeister'), acts: ['', 'dialog:plot'] },
  { save: book('Hunger'), acts: ['', 'stores', 'panel:castle'] },
]
const [folder, ...wanted] = process.argv.slice(2)
if (!folder) throw Error('node scripts/layouts.mjs <folder> [' + Object.keys(sizes).join(' | ') + ']')
await mkdir(folder, { recursive: true })

function inspect(touch) {
  const seen = e => {
    if (!e.checkVisibility({ contentVisibilityAuto: true })) return false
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
  const open = modal && document.querySelector('#shade').classList.contains('visible') && modal.children.length > 0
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
  const primary = [
    ...root.querySelectorAll('#dialog .choice.primary:enabled, #panel .choice.primary:enabled'),
  ].filter(seen)
  if (primary.length > 1) found.push(['mehrere Hauptaktionen', ...primary.map(label)])
  const scroller = e => {
    for (let p = e.parentElement; p && p !== document.body; p = p.parentElement)
      if (/auto|scroll/.test(getComputedStyle(p).overflowY + getComputedStyle(p).overflowX)) return p
  }
  for (const e of root.querySelectorAll('button,summary,input,select,a[href]')) {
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
    // A translated 44px button can measure a fraction of a pixel less.
    if (touch && Math.min(r.width, r.height) < 43.99 && e.type !== 'checkbox' && !e.matches('a'))
      found.push(['zu klein', label(e), Math.round(r.width) + '×' + Math.round(r.height)])
  }
  for (const e of root.querySelectorAll('b,p,span,small,h1,h2,h3,button,td,th,label')) {
    // Names on the map and marks on a leaf hang beside their sign on purpose.
    if (!seen(e) || !e.textContent.trim() || e.closest('svg') || e.matches('.cartouche, .leaf')) continue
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

// Count words in the current sheet, excluding numbers and ware names.
// Keep scrollable text in the total so a shorter viewport cannot improve it.
function measure({ act, goods }) {
  const selector = act.startsWith('dialog:')
    ? '#dialog'
    : act === 'stores'
      ? '#stores'
      : act === 'almanac'
        ? '#almanac'
        : act
          ? '#panel'
          : '#quest'
  const sheet = document.querySelector(selector)
  const { x, y, width, height } = sheet.getBoundingClientRect()
  const words = sheet.innerText.match(/\p{L}+(?:[-’]\p{L}+)*/gu) ?? []
  return {
    words: words.filter(w => !goods.includes(w)).length,
    overflow: Math.max(0, sheet.scrollHeight - sheet.clientHeight),
    box: [x, y, width, height].map(Math.round),
  }
}

const counts = []
const report = []
const browser = await chromium.launch({
  executablePath: process.env.CHROMIUM || (existsSync('/usr/bin/chromium') ? '/usr/bin/chromium' : undefined),
  args: process.env.GPU ? hardware : software,
  env: { ...process.env, ...(process.env.GPU ? { LD_PRELOAD: process.env.GPU } : {}) },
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
      await (await import('/src/gpu/device.ts')).openCard()
      const { App } = await import('/src/app.ts')
      window.game = new App()
      // App.draw schedules itself. Keep one still frame per paused game,
      // otherwise each screenshot starts yet another animation loop.
      window.paintOnce = game.draw
      game.draw = () => {}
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
    const goods = await page.evaluate(async () => (await import('/src/ui/icons.ts')).goods)
    for (const { save, acts } of tour) {
      const raw = await readFile(save, 'utf8')
      await page.evaluate(async raw => {
        await game.solo('realm', raw, 101)
        game.paused = true
        game.busy = false
        game.modal = null
        await game.hud.openPages?.()
      }, raw)
      // The fixture is saved just before the messenger knocks. A paused
      // game would otherwise show an empty letter (and a false overlap).
      const event = acts.find(act => act === 'dialog:plot' || act === 'dialog:feud')
      if (event)
        await page.evaluate(async event => {
          for (let i = 0; i < 120; i++) {
            const realm = game.state.realm
            if (
              event === 'dialog:feud'
                ? realm.feuds.letter?.tone === 'declare'
                : realm.plots.current?.step === 'asking'
            )
              return
            game.state = await game.local.frame(5)
          }
          throw Error('Bote fehlt · ' + event)
        }, event)
      const chapter = save.split('/').at(-1).replace('.auen', '')
      for (const act of acts) {
        await page.evaluate(async act => {
          game.modal = null
          game.panel = null
          game.stores = game.almanac = false
          if (act === 'dialog:post' && game.open.length) game.matter = game.open[0].id
          if (act === 'panel:squads') await game.act('unit:' + game.units.find(u => u.hp).id)
          else if (act) await game.act(act)
          game.hud.draw()
          if (!act) window.paintOnce(performance.now() + 16)
          else game.hud.paint()
          await document.fonts.ready
          await new Promise(ok => setTimeout(ok, 550))
          game.hud.draw()
        }, act)
        const file = [name, chapter, act.replace(':', '-') || 'offen'].join('_') + '.png'
        await page.screenshot({ path: folder + '/' + file, animations: 'disabled' })
        // The screenshot finishes any entrance transition before measuring.
        const found = await page.evaluate(inspect, touch)
        counts.push({ file, ...(await page.evaluate(measure, { act, goods })) })
        for (const f of found) {
          report.push([name, chapter, act, ...f])
          console.log([name, chapter, act || 'offen', ...f].join(' | '))
        }
      }
      await writeFile(folder + '/woerter.json', JSON.stringify(counts, null, 1))
    }
    await context.close()
  }
} finally {
  await browser.close()
  await writeFile(folder + '/woerter.json', JSON.stringify(counts, null, 1))
  await writeFile(folder + '/bericht.json', JSON.stringify(report, null, 1))
}
console.log(report.length + ' Stellen')
