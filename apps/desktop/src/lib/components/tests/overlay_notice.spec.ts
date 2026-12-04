import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';

import OverlayNotice from '../OverlayNotice.svelte';
import {
  MockOverlaySupportClient,
  createOverlaySupportStore,
} from '../../stores/overlay.svelte';

async function storeWith(support: { available: boolean; badge: boolean; percentage: boolean }) {
  const client = new MockOverlaySupportClient();
  client.setSupport(support);
  const store = createOverlaySupportStore(client);
  await store.refresh();
  return store;
}

describe('OverlayNotice', () => {
  it('explains the missing overlay support when no adapter is available', async () => {
    const { body } = render(OverlayNotice, {
      props: { store: await storeWith({ available: false, badge: false, percentage: false }) },
    });

    expect(body).toContain('data-testid="overlay-unavailable"');
    expect(body).toContain('role="status"');
    expect(body).toContain('Emblemas do sistema');
    expect(body).toContain(
      'Nenhum adaptador de gerenciador de arquivos está disponível nesta instalação.',
    );
    expect(body).toContain(
      'O painel, os paths monitorados e os remotes continuam funcionando; os emblemas por arquivo não são exibidos.',
    );
  });

  it('stays absent when overlay support is available', async () => {
    const { body } = render(OverlayNotice, {
      props: { store: await storeWith({ available: true, badge: true, percentage: false }) },
    });

    expect(body).not.toContain('data-testid="overlay-unavailable"');
    expect(body).not.toContain('Emblemas do sistema');
  });

  it('stays absent while the support is unknown or the read failed', async () => {
    const fresh = createOverlaySupportStore(new MockOverlaySupportClient());
    expect(render(OverlayNotice, { props: { store: fresh } }).body).not.toContain(
      'data-testid="overlay-unavailable"',
    );

    const failing = createOverlaySupportStore({
      support: async () => {
        throw new Error('bridge offline');
      },
    });
    await failing.refresh();

    expect(failing.support).toBeNull();
    expect(render(OverlayNotice, { props: { store: failing } }).body).not.toContain(
      'data-testid="overlay-unavailable"',
    );
  });
});
