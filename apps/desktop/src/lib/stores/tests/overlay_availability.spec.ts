import { describe, expect, it } from 'vitest';
import {
  MockOverlayAvailabilityClient,
  createOverlayAvailabilityStore,
} from '../overlay_availability.svelte';

describe('overlay availability store', () => {
  it('reads the host list and clears the error', async () => {
    const client = new MockOverlayAvailabilityClient();
    client.setHosts([
      { host: 'dolphin', name: 'Dolphin (KDE)', availability: 'available' },
      {
        host: 'nautilus',
        name: 'Nautilus (GNOME Files)',
        availability: 'needs-host-package',
        reason: 'install python3-nautilus (nautilus-python)',
      },
    ]);
    const store = createOverlayAvailabilityStore(client);

    await store.refresh();

    expect(store.hosts).toHaveLength(2);
    expect(store.error).toBeNull();
  });

  it('drops the previous list and exposes the failure', async () => {
    const client = new MockOverlayAvailabilityClient();
    client.setHosts([{ host: 'dolphin', name: 'Dolphin (KDE)', availability: 'available' }]);
    const store = createOverlayAvailabilityStore(client);
    await store.refresh();
    expect(store.hosts).toHaveLength(1);

    client.setFailure('bridge offline');
    await store.refresh();

    expect(store.hosts).toBeNull();
    expect(store.error).toBe('bridge offline');
  });

  it('shares one in-flight read', async () => {
    let resolveList: ((hosts: never[]) => void) | undefined;
    const store = createOverlayAvailabilityStore({
      list: () =>
        new Promise<never[]>((resolve) => {
          resolveList = resolve;
        }),
    });

    const first = store.refresh();
    const second = store.refresh();
    expect(second).toBe(first);

    // The client call is deferred by one microtask (single-flight safety).
    await Promise.resolve();
    resolveList?.([]);
    await first;
    expect(store.hosts).toEqual([]);
  });
});
