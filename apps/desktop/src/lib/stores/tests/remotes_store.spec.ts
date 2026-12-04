import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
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

describe('remotes store auto refresh', () => {
  beforeEach(() => {
    vi.useFakeTimers();
  });

  afterEach(() => {
    vi.useRealTimers();
  });

  it('polls immediately and then per interval without toggling busy', async () => {
    const query = vi.fn(async () => [
      { name: 'alpha', lifecycle: 'Connected' as const },
    ]);
    const store = createRemotesStore({ lifecycles: query });

    const stop = store.startAutoRefresh(1000);
    expect(query).toHaveBeenCalledTimes(1);
    expect(store.refreshing).toBe(false);

    await vi.advanceTimersByTimeAsync(3000);
    expect(query).toHaveBeenCalledTimes(4);
    expect(store.refreshing).toBe(false);
    expect(store.remotes).toHaveLength(1);

    stop();
    await vi.advanceTimersByTimeAsync(1000);
    expect(query).toHaveBeenCalledTimes(4);
  });

  it('never overlaps a slow poll with the next tick or a manual refresh', async () => {
    let resolveQuery: (() => void) | undefined;
    let inFlight = 0;
    let maxInFlight = 0;
    const query = vi.fn((): Promise<{ name: string; lifecycle: 'Connected' }[]> => {
      inFlight += 1;
      maxInFlight = Math.max(maxInFlight, inFlight);
      const { promise, resolve } = Promise.withResolvers<
        { name: string; lifecycle: 'Connected' }[]
      >();
      resolveQuery = () => {
        inFlight -= 1;
        resolve([{ name: 'alpha', lifecycle: 'Connected' }]);
      };
      return promise;
    });
    const store = createRemotesStore({ lifecycles: query });

    const stop = store.startAutoRefresh(1000);
    expect(query).toHaveBeenCalledTimes(1);
    expect(store.refreshing).toBe(false);

    await vi.advanceTimersByTimeAsync(5000);
    expect(query).toHaveBeenCalledTimes(1);
    expect(maxInFlight).toBe(1);

    // A manual refresh joins the pending poll and stays silent.
    const manual = store.refresh();
    expect(store.refreshing).toBe(false);
    resolveQuery?.();
    await manual;
    expect(store.refreshing).toBe(false);
    expect(store.remotes).toEqual([{ name: 'alpha', lifecycle: 'Connected' }]);

    await vi.advanceTimersByTimeAsync(1000);
    expect(query).toHaveBeenCalledTimes(2);
    expect(maxInFlight).toBe(1);
    stop();
    resolveQuery?.();
  });

  it('marks busy only for a manual refresh that starts its own query', async () => {
    const client = new MockRemotesClient();
    client.setRemotes([{ name: 's3', lifecycle: 'Disconnected' }]);
    const store = createRemotesStore(client);

    const manual = store.refresh();
    expect(store.refreshing).toBe(true);
    await manual;
    expect(store.refreshing).toBe(false);
    expect(store.remotes).toEqual([{ name: 's3', lifecycle: 'Disconnected' }]);
  });
});
