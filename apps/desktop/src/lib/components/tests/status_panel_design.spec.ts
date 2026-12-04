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

  it('renders the observed timestamp with an exact ISO datetime and local clock', async () => {
    const observedAt = Date.UTC(2024, 2, 4, 12, 34, 56);
    const client = new MockStatusClient();
    client.setStatuses([
      {
        path: '/mnt/rclone/a/synced.jpg',
        state: 'LocalAvailable',
        generation: 5,
        observedAt,
      },
    ]);
    const store = createStatusStore(client);
    await store.refresh();

    const { body } = render(StatusBar, { props: { store } });

    const expectedIso = new Date(observedAt).toISOString();
    const local = new Date(observedAt);
    const expectedClock = [local.getHours(), local.getMinutes(), local.getSeconds()]
      .map((part) => String(part).padStart(2, '0'))
      .join(':');

    expect(body).toContain('data-testid="status-observed"');
    expect(body).toContain(`datetime="${expectedIso}"`);
    expect(body).toContain(`Observado em ${expectedIso}`);
    expect(body).toContain(`>${expectedClock}</time>`);
  });

  it('never renders a zero or out-of-range timestamp as a date', async () => {
    const client = new MockStatusClient();
    client.setStatuses([
      { path: '/mnt/rclone/a/zero.jpg', state: 'LocalAvailable', generation: 5, observedAt: 0 },
      {
        path: '/mnt/rclone/a/huge.jpg',
        state: 'LocalAvailable',
        generation: 6,
        observedAt: 9_000_000_000_000_000,
      },
    ]);
    const store = createStatusStore(client);
    await store.refresh();

    const { body } = render(StatusBar, { props: { store } });

    expect(body).toContain('data-testid="status-tile"');
    expect(body).not.toContain('data-testid="status-observed"');
    expect(body).not.toContain('1970-01-01');
  });

  it('omits the observed timestamp when the fixture has none', async () => {
    const client = new MockStatusClient();
    client.setStatuses([
      { path: '/mnt/rclone/a/synced.jpg', state: 'LocalAvailable', generation: 5 },
    ]);
    const store = createStatusStore(client);
    await store.refresh();

    const { body } = render(StatusBar, { props: { store } });
    expect(body).toContain('data-testid="status-tile"');
    expect(body).not.toContain('data-testid="status-observed"');
  });

  it('renders a meaningful empty state that still exposes the canonical Unavailable label', () => {
    const store = createStatusStore(new MockStatusClient());
    const { body } = render(StatusBar, { props: { store } });

    expect(body).toContain('Nenhum arquivo monitorado');
    expect(body).toContain('data-testid="status-empty"');
    expect(body).toContain('Unavailable');
    expect(body).toContain('data-testid="status-retry"');
  });

  it('degrades to an explicit error without presenting stale tiles', async () => {
    const client = new MockStatusClient();
    client.setStatuses([
      { path: '/mnt/rclone/a/upload.jpg', state: 'Uploading', percentage: 40, generation: 4 },
    ]);
    const store = createStatusStore(client);
    await store.refresh();

    client.setFailure('RC indisponível');
    try {
      await store.refresh();
    } catch {
      // The rejection is part of the contract; the store exposes it via `error`.
    }

    expect(store.error).toBe('RC indisponível');
    const { body } = render(StatusBar, { props: { store } });

    expect(body).toContain('role="alert"');
    expect(body).toContain('data-testid="status-error"');
    expect(body).toContain('RC indisponível');
    expect(body).toContain('data-testid="status-retry"');
    expect(body).not.toContain('data-testid="status-tile"');
  });

  it('keeps a programmatic focus target for the panel heading', async () => {
    const store = createStatusStore(new MockStatusClient());
    const { body } = render(StatusBar, { props: { store } });

    const start = body.indexOf('<h2');
    const end = body.indexOf('>', start);
    const headingTag = body.slice(start, end + 1);
    expect(headingTag).toContain('data-testid="status-heading"');
    expect(headingTag).toContain('tabindex="-1"');
  });
});
