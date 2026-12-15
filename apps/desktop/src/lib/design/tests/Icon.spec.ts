import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';

import Icon from '../Icon.svelte';

function iconBody(props: { name: string; size?: number; label?: string; stroke?: number }): string {
  return render(Icon, { props }).body;
}

describe('Icon (lucide-backed)', () => {
  it.each([
    ['check', 'lucide-check'],
    ['upload', 'lucide-upload'],
    ['clock', 'lucide-clock'],
    ['layers', 'lucide-layers'],
    ['cloud', 'lucide-cloud'],
    ['cloud-off', 'lucide-cloud-off'],
    ['alert', 'lucide-triangle-alert'],
    ['info', 'lucide-info'],
    ['restart', 'lucide-rotate-ccw'],
    ['remote', 'lucide-server'],
    ['file', 'lucide-file'],
    ['sun', 'lucide-sun'],
    ['moon', 'lucide-moon'],
    ['refresh', 'lucide-refresh-cw'],
    ['arrow-right', 'lucide-arrow-right'],
    ['filter', 'lucide-funnel'],
    ['pulse', 'lucide-activity'],
    ['link', 'lucide-link'],
    ['external', 'lucide-external-link'],
    ['spark', 'lucide-sparkles'],
    ['grid', 'lucide-layout-grid'],
    ['close', 'lucide-x'],
  ])('renders %s from lucide-svelte', (name, lucideClass) => {
    const body = iconBody({ name });
    expect(body).toContain('<svg');
    expect(body).toContain('viewBox="0 0 24 24"');
    expect(body).toContain(lucideClass);
    expect(body).toContain('ds-icon');
    expect(body).toContain('aria-hidden="true"');
  });

  it('falls back to the info icon for unknown names', () => {
    expect(iconBody({ name: 'nao-existe' })).toBe(iconBody({ name: 'info' }));
  });

  it('exposes role/label semantics when a label is given', () => {
    const body = iconBody({ name: 'check', label: 'Disponível local' });
    expect(body).toContain('role="img"');
    expect(body).toContain('aria-label="Disponível local"');
    expect(body).not.toContain('aria-hidden="true"');
  });

  it('honours the size prop', () => {
    expect(iconBody({ name: 'check', size: 20 })).toContain('width="20"');
  });

  it('forwards the stroke prop as stroke-width', () => {
    expect(iconBody({ name: 'check', stroke: 2.5 })).toContain('stroke-width="2.5"');
  });

  it('keeps the custom unmanaged glyph (no faithful lucide equivalent)', () => {
    const body = iconBody({ name: 'unmanaged' });
    expect(body).toContain('M4 4h16v16H4zM4 9h16M9 4v16');
  });

  it('exposes the same label semantics on the custom unmanaged branch', () => {
    const body = iconBody({ name: 'unmanaged', label: 'Não gerenciado' });
    expect(body).toContain('M4 4h16v16H4zM4 9h16M9 4v16');
    expect(body).toContain('role="img"');
    expect(body).toContain('aria-label="Não gerenciado"');
    expect(body).not.toContain('aria-hidden="true"');
  });
});
