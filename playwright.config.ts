import { defineConfig } from '@playwright/test'

const baseURL = 'http://127.0.0.1:4191'
export default defineConfig({
  testDir: 'tests',
  testMatch: '*.spec.ts',
  workers: 3,
  fullyParallel: true,
  forbidOnly: !!process.env.CI,
  reporter: 'list',
  use: {
    baseURL,
    locale: 'vi-VN',
    colorScheme: 'light',
    trace: 'retain-on-failure',
  },
  projects: [
    { name: 'chromium', use: { browserName: 'chromium' } },
    ...(process.env.ALL_BROWSERS
      ? [
          { name: 'firefox', use: { browserName: 'firefox' as const } },
          {
            name: 'webkit',
            use: {
              browserName: 'webkit' as const,
              launchOptions: { executablePath: process.env.WEBKIT_PATH || undefined },
            },
          },
        ]
      : []),
  ],
  webServer: {
    command: 'pnpm preview --host 127.0.0.1 --port 4191 --strictPort --bypass-lock',
    url: baseURL,
    reuseExistingServer: false,
  },
})
