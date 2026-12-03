import { describe, expect, it } from 'vitest';
import { MockRemotesClient, createRemotesStore } from '../remotes.svelte';

describe('remotes store', () => {
  it('populates lifecycle entries after a refresh', async () => {
    const client = new MockRemotesClient();
    client.setRemotes([
      { name: 'alpha', lifecycle: 'Connected' },
      { name: 's3', lifecycle: 'Disconnected' },
    ]);
    const store = createRemotesStore(client);

    await store.refresh();

    expect(store.remotes).toEqual([
      { name: 'alpha', lifecycle: 'Connected' },
      { name: 's3', lifecycle: 'Disconnected' },
    ]);
    expect(store.error).toBeNull();
    expect(store.refreshing).toBe(false);
  });

  it('clears the entries and exposes the error when a refresh fails', async () => {
    const client = new MockRemotesClient();
    client.setRemotes([{ name: 'alpha', lifecycle: 'Connected' }]);
    const store = createRemotesStore(client);
    await store.refresh();
    expect(store.remotes).toHaveLength(1);

    const failing = createRemotesStore({
      lifecycles: async () => {
        throw new Error('bridge offline');
      },
    });
    await failing.refresh();

    expect(failing.remotes).toEqual([]);
    expect(failing.error).toBe('bridge offline');
    expect(failing.refreshing).toBe(false);
  });

  it('reflects setRemotes from the mock client on the next refresh', async () => {
    const client = new MockRemotesClient();
    const store = createRemotesStore(client);
    await store.refresh();
    expect(store.remotes).toEqual([]);

    client.setRemotes([{ name: 's3', lifecycle: 'Invalid' }]);
    await store.refresh();

    expect(store.remotes).toEqual([{ name: 's3', lifecycle: 'Invalid' }]);
  });
});
