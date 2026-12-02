import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';

import StatusBar from '../StatusBar.svelte';
import { MockStatusClient, createStatusStore } from '../../stores/status.svelte';

async function populatedStore() {
  const client = new MockStatusClient();
  client.setStatuses([
    { path: '/mnt/rclone/a/upload.jpg', state: 'Uploading', percentage: 40, generation: 4 },
    { path: '/mnt/rclone/a/pending.jpg', state: 'PendingUpload', generation: 3 },
    { path: '/mnt/rclone/a/error.log', state: 'Error', generation: 2 },
    { path: '/mnt/rclone/a/local.pdf', state: 'LocalAvailable', generation: 1 },
  ]);
  const store = createStatusStore(client);
  await store.refresh();
  return store;
}

describe('StatusBar design language', () => {
  it('renders the canonical rows, spectrum and filter counts', async () => {
    const { body } = render(StatusBar, { props: { store: await populatedStore() } });

    expect(body).toContain('Atividade do VFS');
    expect(body).toContain('Distribuição de 4 arquivos');
    expect(body).toContain('data-testid="status-state"');
    expect(body).toContain('Uploading');
    expect(body).toContain('40%');
    expect(body).toContain('aria-valuenow="40"');
    expect(body).toContain('data-testid="filter-active"');
    expect(body).toContain('data-testid="filter-errors"');
    expect(body).toMatch(/Em voo[\s\S]{0,160}>2<\/span>/);
    expect(body).toMatch(/Erros[\s\S]{0,160}>1<\/span>/);
  });

  it('renders a meaningful empty state that still exposes the canonical Unavailable label', () => {
    const store = createStatusStore(new MockStatusClient());
    const { body } = render(StatusBar, { props: { store } });

    expect(body).toContain('Nenhum arquivo monitorado');
    expect(body).toContain('data-testid="status-empty"');
    expect(body).toContain('Unavailable');
    expect(body).toContain('data-testid="status-retry"');
  });
});
