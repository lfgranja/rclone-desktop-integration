import { defineConfig } from '@playwright/test';

export default defineConfig({
  testDir: 'tests/e2e',
  use: {
    baseURL: 'http://127.0.0.1:4173',
  },
  webServer: {
    command: 'npm run dev -- --port 4173 --host 127.0.0.1',
    cwd: import.meta.dirname,
    url: 'http://127.0.0.1:4173',
    reuseExistingServer: true,
    // Cold Vite can exceed the 60 s default on a loaded host; CI stays authoritative.
    timeout: 120_000,
  },
});
