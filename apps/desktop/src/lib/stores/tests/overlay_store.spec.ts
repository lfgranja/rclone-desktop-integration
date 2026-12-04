import { describe, expect, it } from 'vitest';
import { MockOverlaySupportClient, createOverlaySupportStore } from '../overlay.svelte';

describe('overlay support store', () => {
  it('populates the support after a refresh', async () => {
    const client = new MockOverlaySupportClient();
    client.setSupport({ available: true, badge: true, percentage: false });
    const store = createOverlaySupportStore(client);

    await store.refresh();

    expect(store.support).toEqual({ available: true, badge: true, percentage: false });
    expect(store.error).toBeNull();
  });

  it('exposes the error and clears the support when a refresh fails', async () => {
    const store = createOverlaySupportStore({
      support: async () => {
        throw new Error('bridge offline');
      },
    });

    await store.refresh();

    expect(store.support).toBeNull();
    expect(store.error).toBe('bridge offline');
  });

  it('reflects setSupport from the mock client on the next refresh', async () => {
    const client = new MockOverlaySupportClient();
    const store = createOverlaySupportStore(client);
    await store.refresh();
    expect(store.support).toEqual({ available: false, badge: false, percentage: false });

    client.setSupport({ available: true, badge: true, percentage: true });
    await store.refresh();

    expect(store.support).toEqual({ available: true, badge: true, percentage: true });
  });
});
