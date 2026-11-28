import { sveltekit } from '@sveltejs/kit/vite';
import { defineConfig } from 'vite';

// Minimal SvelteKit wiring. Tailwind, Vitest and Playwright configs arrive in
// later tasks; `vitest run` discovers *.spec.ts through this config's plugins.
export default defineConfig({
  plugins: [sveltekit()]
});
