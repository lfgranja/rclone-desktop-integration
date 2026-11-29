import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';

import App from '../../../App.svelte';

// E2E (apps/desktop/tests/e2e/, `npm run test:e2e`) is [NV] until T004 adds
// and configures Playwright; no Playwright dependency is declared this cycle.
// This unit test is deterministic and isolated: SSR render, no network or FS.
describe('status panel', () => {
  it('renders the canonical Unavailable state label', () => {
    const { body } = render(App);

    expect(body).toContain('Unavailable');
  });
});
