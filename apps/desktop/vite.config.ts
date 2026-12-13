import tailwindcss from '@tailwindcss/vite';
import { sveltekit } from '@sveltejs/kit/vite';
import { defineConfig } from 'vitest/config';

// SvelteKit wiring with the Tailwind v4 Vite plugin (foundation slice,
// cycle 152: theme/utilities layers only — no preflight, no visual change;
// utility adoption per component lands in later cycles). Vitest discovers
// *.spec.ts through this config and its plugins.
export default defineConfig({
  plugins: [tailwindcss(), sveltekit()],
  test: {
    include: ['src/**/*.spec.ts'],
    exclude: ['tests/e2e/**'],
  },
});
