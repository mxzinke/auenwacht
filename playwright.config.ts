import { defineConfig } from '@playwright/test'
import { existsSync } from 'node:fs'
import { software } from './scripts/browser.mjs'

const port = process.env.PORT || '4173'
// Rules and pages are on trial here, so the valley itself stays unpainted.
// Tests that look at the picture take `auenwacht.blind` back.
const simple = JSON.stringify({ quality: 'low', auto: false })
// A busy machine needs more of it.
const patience = Number(process.env.PATIENCE || 1)
const local = 'http://127.0.0.1:' + port + '/'

export default defineConfig({
  testDir: './tests',
  workers: 1,
  timeout: 150000 * patience,
  expect: { timeout: 20000 * patience },
  reporter: 'list',
  use: {
    actionTimeout: 20000 * patience,
    baseURL: process.env.DEMO_URL || local,
    viewport: { width: 1280, height: 800 },
    storageState: {
      cookies: [],
      origins: [
        {
          origin: (process.env.DEMO_URL || local).replace(/^(https?:\/\/[^/]+).*/, '$1'),
          localStorage: [
            { name: 'auenwacht.settings.1', value: simple },
            { name: 'auenwacht.blind', value: '1' },
          ],
        },
      ],
    },
    browserName: 'chromium',
    launchOptions: {
      executablePath: process.env.CHROMIUM || (existsSync('/usr/bin/chromium') ? '/usr/bin/chromium' : undefined),
      args: [...software, '--disable-dev-shm-usage'],
    },
  },
  webServer: process.env.DEMO_URL
    ? undefined
    : {
        command: 'npm run preview -- --host 127.0.0.1 --port ' + port + ' --strictPort',
        url: local,
        reuseExistingServer: false,
      },
})
