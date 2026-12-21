import { describe, expect, it } from 'vitest';

import { MockCapabilitiesClient, createCapabilitiesStore } from '../capabilities.svelte';

describe('capabilities store (spec 019)', () => {
  it('is fail-open until the daemon answers', () => {
    const client = new MockCapabilitiesClient();
    const store = createCapabilitiesStore(client);
    expect(store.known).toBe(false);
    expect(store.supports('mount/unmountall')).toBe(true);
  });

  it('hides only what the daemon did not announce', async () => {
    const client = new MockCapabilitiesClient();
    client.setMethods(['core/transferred']);
    const store = createCapabilitiesStore(client);
    await store.load();
    expect(store.known).toBe(true);
    expect(store.supports('core/transferred')).toBe(true);
    expect(store.supports('mount/unmountall')).toBe(false);
  });

  it('keeps the map unknown when discovery fails', async () => {
    const failing = {
      capabilities: async () => {
        throw new Error('bridge offline');
      },
    };
    const store = createCapabilitiesStore(failing);
    await store.load();
    expect(store.known).toBe(false);
    expect(store.supports('anything')).toBe(true);
  });
});
