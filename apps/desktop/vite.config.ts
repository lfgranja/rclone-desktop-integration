import { sveltekit } from '@sveltejs/kit/vite';
import tauri from 'vite-plugin-tauri';
import { defineConfig } from 'vitest/config';

// Minimal SvelteKit wiring. Tailwind and Playwright configs arrive in later
// tasks; Vitest discovers *.spec.ts through this config and its plugins.
export default defineConfig({
  plugins: [sveltekit(), tauri()],
  test: {
    include: ['src/**/*.spec.ts'],
    exclude: ['tests/e2e/**'],
  },
});
