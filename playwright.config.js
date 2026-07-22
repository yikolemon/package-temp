import { defineConfig } from '@playwright/test';

export default defineConfig({
  webServer: {
    command: 'npx vite --port 1420',
    port: 1420,
    timeout: 30000,
    reuseExistingServer: true,
  },
  use: {
    baseURL: 'http://localhost:1420',
    viewport: { width: 1280, height: 800 },
  },
});
