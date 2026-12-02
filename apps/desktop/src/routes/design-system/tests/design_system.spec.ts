import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';

import DesignSystem from '../+page.svelte';

describe('living design system', () => {
  it('documents the canonical states and the component language', () => {
    const { body } = render(DesignSystem);

    expect(body).toContain('Design System');
    expect(body).toContain('Dez estados canônicos');
    expect(body).toContain('CacheRestarting');
    expect(body).toContain('Uploading');
    expect(body).toContain('Componentes de operação');
    expect(body).toContain('Local-first');
    expect(body).toContain('--ds-color-brand');
  });
});
