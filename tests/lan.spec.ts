import { test, expect, type Page } from '@playwright/test'
import { spawn } from 'node:child_process'
import { existsSync } from 'node:fs'
import { once } from 'node:events'

const patience = Number(process.env.PATIENCE || 1)
const bin = process.env.AUENWACHT_HOST || 'target/release/auenwacht-lan'
const button = (page: Page, id: string) => page.locator('[data-do="' + id + '"]:visible').first()
const ready = async (page: Page) => {
  await expect(page.locator('#splash')).toBeHidden({ timeout: 45000 * patience })
  await expect(page.locator('#dock')).toBeVisible()
}

test('Zwei getrennte Browser spielen über den eingebetteten LAN-Gastgeber', async ({ browser }) => {
  test.skip(!existsSync(bin), 'Zuerst cargo build --release -p auenwacht-lan')
  const host = spawn(bin, [], { stdio: ['ignore', 'pipe', 'inherit'] })
  const options = { viewport: { width: 960, height: 620 } }
  const one = await browser.newContext(options),
    two = await browser.newContext(options)
  const blue = await one.newPage(),
    red = await two.newPage()
  const errors: string[] = []
  for (const p of [blue, red]) {
    p.on('pageerror', err => errors.push(err.message))
    await p.addInitScript(() => {
      localStorage.setItem('auenwacht.settings.1', JSON.stringify({ quality: 'low' }))
      localStorage.setItem('auenwacht.blind', '1')
    })
  }
  try {
    let output = ''
    for await (const part of host.stdout.iterator({ destroyOnReturn: false })) {
      output += part.toString()
      if (output.includes('Strg+C')) break
    }
    host.stdout.resume()
    const admin = output.match(/http:\/\/127\.0\.0\.1:\d+\/#host=\S+/)?.[0]
    const code = output.match(/Losung · (\w{6})/)?.[1]
    if (!admin || !code) throw Error('Keine Einladung aus dem LAN-Programm empfangen.')
    const entry = new URL(admin).origin + '/'
    await blue.goto(admin)
    await ready(blue)
    expect(blue.url()).toEqual(entry)
    await expect(blue.locator('#dialog')).toContainText('Einladungsbrief')
    await red.goto(entry)
    await ready(red)
    await red.getByLabel('Losung', { exact: true }).fill(code)
    await red.getByRole('button', { name: 'Eintritt erbitten' }).click()
    await expect(red.locator('#dialog')).toBeHidden({ timeout: 40000 * patience })
    await expect(blue.locator('#dialog')).toBeHidden({ timeout: 40000 * patience })
    await expect(red.locator('#realm')).toContainText('Rot')
    await expect(blue.locator('#realm')).toContainText('Blau')
    for (const p of [red, blue]) {
      await button(p, 'door:guard').click()
      await button(p, 'troops').click()
      await button(p, 'form:shield').click()
      await expect(button(p, 'form:shield')).toHaveClass(/lit/)
    }
    await two.setOffline(true)
    await expect(blue.locator('#status')).toContainText('Der Gegner fehlt')
    await two.setOffline(false)
    await expect(blue.locator('#status')).toBeEmpty()
    await red.reload()
    await ready(red)
    await expect(red.locator('#realm')).toContainText('Rot')
    await button(red, 'door:guard').click()
    await button(red, 'troops').click()
    await expect(button(red, 'form:shield')).toHaveClass(/lit/)
    await button(red, 'close').click()
    await button(red, 'door:court').click()
    await button(red, 'surrender').click()
    await button(red, 'confirm-surrender').click()
    await expect(blue.locator('#dialog h2')).toHaveText('Sieg')
    await expect(red.locator('#dialog h2')).toHaveText('Niederlage')
    expect(errors).toEqual([])
  } finally {
    await Promise.all([one.close(), two.close()])
    if (host.exitCode === null) {
      const ended = once(host, 'exit')
      host.kill('SIGINT')
      await ended
    }
  }
})
