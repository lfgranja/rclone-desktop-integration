import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';

import App from '../../../App.svelte';

// E2E lives in apps/desktop/tests/e2e/ (`npm run test:e2e`) with Playwright
// 1.65.1; this unit test stays deterministic, isolated and SSR-only.
describe('status panel', () => {
  it('renders the canonical Unavailable state label', () => {
    const { body } = render(App);

    expect(body).toContain('Unavailable');
  });
});
