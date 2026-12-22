import { defineConfig } from '@playwright/test'
import { existsSync } from 'node:fs'

const port = process.env.PORT || '4173'
// Rules and pages are on trial here. Paint them simply on machines without a
// graphics card. One test in realm.spec.ts looks at the finer pictures.
const simple = JSON.stringify({ quality: 'low', auto: false })
// A busy machine needs more of it.
const patience = Number(process.env.PATIENCE || 1)
// BROWSER=webkit tries the engine of Safari, iPad and the Mac window.
const browserName = (process.env.BROWSER || 'chromium') as 'chromium' | 'webkit' | 'firefox'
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
          localStorage: [{ name: 'auenwacht.settings.1', value: simple }],
        },
      ],
    },
    browserName,
    launchOptions:
      browserName === 'chromium'
        ? {
            executablePath:
              process.env.CHROMIUM || (existsSync('/usr/bin/chromium') ? '/usr/bin/chromium' : undefined),
            args: ['--enable-unsafe-swiftshader', '--use-angle=swiftshader', '--disable-dev-shm-usage'],
          }
        : {},
  },
  webServer: process.env.DEMO_URL
    ? undefined
    : {
        command: 'npm run preview -- --host 127.0.0.1 --port ' + port + ' --strictPort',
        url: local,
        reuseExistingServer: false,
      },
})
