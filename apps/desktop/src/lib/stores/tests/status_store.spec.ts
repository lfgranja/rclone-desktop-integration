import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { MockStatusClient, createStatusStore, type PanelStatus } from '../status.svelte';

describe('status store auto refresh', () => {
  beforeEach(() => {
    vi.useFakeTimers();
  });

  afterEach(() => {
    vi.useRealTimers();
  });

  it('queries immediately and then once per interval', async () => {
    const query = vi.fn(async (): Promise<PanelStatus[]> => []);
    const store = createStatusStore({ query });

    const stop = store.startAutoRefresh(1000);
    // Let the immediate refresh settle before the first interval tick.
    await vi.advanceTimersByTimeAsync(0);
    expect(query).toHaveBeenCalledTimes(1);

    await vi.advanceTimersByTimeAsync(3000);
    expect(query).toHaveBeenCalledTimes(4);
    stop();
  });

  it('never overlaps queries when one takes longer than the interval', async () => {
    let resolveQuery: (() => void) | undefined;
    let inFlight = 0;
    let maxInFlight = 0;

    const query = vi.fn((): Promise<PanelStatus[]> => {
      inFlight += 1;
      maxInFlight = Math.max(maxInFlight, inFlight);
      const { promise, resolve } = Promise.withResolvers<PanelStatus[]>();
      resolveQuery = () => {
        inFlight -= 1;
        resolve([]);
      };
      return promise;
    });
    const store = createStatusStore({ query });

    const stop = store.startAutoRefresh(1000);
    expect(query).toHaveBeenCalledTimes(1);
    // Background polling stays silent: no busy banner while it runs.
    expect(store.refreshing).toBe(false);

    // Several interval ticks fire while the first query is still pending.
    await vi.advanceTimersByTimeAsync(5000);
    expect(query).toHaveBeenCalledTimes(1);
    expect(maxInFlight).toBe(1);
    expect(store.refreshing).toBe(false);

    resolveQuery?.();
    await vi.advanceTimersByTimeAsync(0);
    expect(store.refreshing).toBe(false);

    // Once the in-flight query settles, the next tick queries again.
    await vi.advanceTimersByTimeAsync(1000);
    expect(query).toHaveBeenCalledTimes(2);
    expect(maxInFlight).toBe(1);
    expect(store.refreshing).toBe(false);
    stop();
    resolveQuery?.();
  });

  it('shares one in-flight query between a poll and a manual refresh', async () => {
    let resolveQuery: (() => void) | undefined;
    let inFlight = 0;
    let maxInFlight = 0;

    const query = vi.fn((): Promise<PanelStatus[]> => {
      inFlight += 1;
      maxInFlight = Math.max(maxInFlight, inFlight);
      const { promise, resolve } = Promise.withResolvers<PanelStatus[]>();
      resolveQuery = () => {
        inFlight -= 1;
        resolve([]);
      };
      return promise;
    });
    const store = createStatusStore({ query });

    const stop = store.startAutoRefresh(1000);
    expect(query).toHaveBeenCalledTimes(1);

    // The manual click joins the poll that is already in flight.
    const manual = store.refresh();
    await vi.advanceTimersByTimeAsync(5000);
    expect(query).toHaveBeenCalledTimes(1);
    expect(maxInFlight).toBe(1);

    resolveQuery?.();
    await manual;
    expect(maxInFlight).toBe(1);
    expect(store.refreshing).toBe(false);
    stop();
  });

  it('marks manual refreshes busy while pending', async () => {
    let resolveQuery: (() => void) | undefined;
    const query = vi.fn((): Promise<PanelStatus[]> => {
      const { promise, resolve } = Promise.withResolvers<PanelStatus[]>();
      resolveQuery = () => resolve([]);
      return promise;
    });
    const store = createStatusStore({ query });

    const pending = store.refresh();
    expect(query).toHaveBeenCalledTimes(1);
    expect(store.refreshing).toBe(true);

    resolveQuery?.();
    await pending;
    expect(store.refreshing).toBe(false);
  });

  it('queries the current paths and refreshes when they change', async () => {
    const query = vi.fn(async (_paths: readonly string[] = []): Promise<PanelStatus[]> => []);
    const store = createStatusStore({ query }, ['/a']);

    await store.refresh();
    expect(query).toHaveBeenLastCalledWith(['/a']);

    await store.setPaths(['/b', '/c']);
    expect(store.paths).toEqual(['/b', '/c']);
    expect(query).toHaveBeenLastCalledWith(['/b', '/c']);
  });

  it('stops scheduling refreshes after the stop function runs', async () => {
    const query = vi.fn(async (): Promise<PanelStatus[]> => []);
    const store = createStatusStore({ query });

    const stop = store.startAutoRefresh(1000);
    await vi.advanceTimersByTimeAsync(0);
    expect(query).toHaveBeenCalledTimes(1);

    stop();
    await vi.advanceTimersByTimeAsync(5000);
    expect(query).toHaveBeenCalledTimes(1);

    // Calling stop again is harmless.
    stop();
    await vi.advanceTimersByTimeAsync(1000);
    expect(query).toHaveBeenCalledTimes(1);
  });
});

describe('status store disconnect invalidation (FR-018)', () => {
  it('marks only the statuses under the unmounted root as Disconnected', async () => {
    const client = new MockStatusClient();
    client.setStatuses([
      { path: '/mnt/rclone/demo/a.txt', state: 'Uploading', percentage: 40, generation: 1 },
      { path: '/mnt/rclone/demo/sub/b.txt', state: 'LocalAvailable', generation: 2 },
      { path: '/mnt/rclone/other/c.txt', state: 'LocalAvailable', generation: 3 },
    ]);
    const store = createStatusStore(client);
    await store.refresh();

    store.invalidateUnder('/mnt/rclone/demo/');

    const byPath = new Map(store.visibleStatuses.map((status) => [status.path, status]));
    expect(byPath.get('/mnt/rclone/demo/a.txt')?.state).toBe('Disconnected');
    expect(byPath.get('/mnt/rclone/demo/a.txt')?.percentage).toBeUndefined();
    expect(byPath.get('/mnt/rclone/demo/sub/b.txt')?.state).toBe('Disconnected');
    expect(byPath.get('/mnt/rclone/other/c.txt')?.state).toBe('LocalAvailable');
  });

  it('never matches a sibling sharing the prefix text', async () => {
    const client = new MockStatusClient();
    client.setStatuses([
      { path: '/mnt/rclone/demo2/a.txt', state: 'LocalAvailable', generation: 1 },
      { path: '/mnt/rclone/demo/a.txt', state: 'LocalAvailable', generation: 2 },
    ]);
    const store = createStatusStore(client);
    await store.refresh();

    store.invalidateUnder('/mnt/rclone/demo');

    const byPath = new Map(store.visibleStatuses.map((status) => [status.path, status]));
    expect(byPath.get('/mnt/rclone/demo2/a.txt')?.state).toBe('LocalAvailable');
    expect(byPath.get('/mnt/rclone/demo/a.txt')?.state).toBe('Disconnected');
  });

  it('holds the Disconnected presentation on later polls until cleared', async () => {
    const client = new MockStatusClient();
    client.setStatuses([
      { path: '/mnt/rclone/demo/a.txt', state: 'LocalAvailable', observedAt: 123, generation: 1 },
    ]);
    const store = createStatusStore(client);
    await store.refresh();

    store.invalidateUnder('/mnt/rclone/demo');
    expect(store.visibleStatuses[0]?.observedAt).toBeUndefined();

    // The source keeps reporting the pre-unmount value: it must not resurface.
    await store.refresh();
    expect(store.visibleStatuses[0]?.state).toBe('Disconnected');

    store.clearInvalidation();
    await store.refresh();
    expect(store.visibleStatuses[0]?.state).toBe('LocalAvailable');
  });

  it('normalizes Windows separators before matching', async () => {
    const client = new MockStatusClient();
    client.setStatuses([
      { path: 'C:\\mnt\\rclone\\demo\\a.txt', state: 'LocalAvailable', generation: 1 },
      { path: 'C:\\mnt\\rclone\\demo2\\b.txt', state: 'LocalAvailable', generation: 2 },
    ]);
    const store = createStatusStore(client);
    await store.refresh();

    store.invalidateUnder('C:\\mnt\\rclone\\demo\\');

    const byPath = new Map(store.visibleStatuses.map((status) => [status.path, status]));
    expect(byPath.get('C:\\mnt\\rclone\\demo\\a.txt')?.state).toBe('Disconnected');
    expect(byPath.get('C:\\mnt\\rclone\\demo2\\b.txt')?.state).toBe('LocalAvailable');
  });

  it('ignores an empty prefix and drops a query that predates the invalidation', async () => {
    let resolveQuery: ((statuses: PanelStatus[]) => void) | undefined;
    const query = vi
      .fn<(paths: readonly string[]) => Promise<PanelStatus[]>>()
      .mockResolvedValueOnce([
        { path: '/mnt/rclone/demo/a.txt', state: 'LocalAvailable', generation: 1 },
      ])
      .mockImplementationOnce(
        () =>
          new Promise<PanelStatus[]>((resolve) => {
            resolveQuery = resolve;
          }),
      );
    const store = createStatusStore({ query });
    await store.refresh();
    store.invalidateUnder('   ');
    expect(store.visibleStatuses[0]?.state).toBe('LocalAvailable');

    const pending = store.refresh();
    store.invalidateUnder('/mnt/rclone/demo');
    resolveQuery?.([
      { path: '/mnt/rclone/demo/a.txt', state: 'Uploading', percentage: 10, generation: 2 },
    ]);
    await pending;

    expect(store.visibleStatuses[0]?.state).toBe('Disconnected');
  });
});

describe('status store failure handling', () => {
  beforeEach(() => {
    vi.useFakeTimers();
  });

  afterEach(() => {
    vi.useRealTimers();
  });

  it('drops the previous statuses and exposes the error when a query fails', async () => {
    const client = new MockStatusClient();
    client.setStatuses([
      { path: '/mnt/rclone/a/upload.jpg', state: 'Uploading', percentage: 40, generation: 1 },
      { path: '/mnt/rclone/a/ready.jpg', state: 'LocalAvailable', generation: 2 },
    ]);
    const store = createStatusStore(client);
    await store.refresh();
    expect(store.visibleStatuses).toHaveLength(2);

    client.setFailure('RC indisponível');
    await expect(store.refresh()).rejects.toThrow('RC indisponível');

    expect(store.error).toBe('RC indisponível');
    expect(store.statuses).toEqual([]);
    expect(store.visibleStatuses).toEqual([]);
    expect(store.refreshing).toBe(false);

    await store.setPaths(['/mnt/rclone/b']);
    expect(store.error).toBe('RC indisponível');
    expect(store.visibleStatuses).toEqual([]);
  });

  it('clears the error and repopulates once the query works again', async () => {
    const client = new MockStatusClient();
    const store = createStatusStore(client);

    client.setFailure('RC indisponível');
    await expect(store.refresh()).rejects.toThrow('RC indisponível');
    expect(store.error).toBe('RC indisponível');

    client.setStatuses([
      { path: '/mnt/rclone/a/ready.jpg', state: 'LocalAvailable', generation: 3 },
    ]);
    client.setFailure(null);
    await store.refresh();

    expect(store.error).toBeNull();
    expect(store.visibleStatuses).toHaveLength(1);
    expect(store.visibleStatuses[0]?.path).toBe('/mnt/rclone/a/ready.jpg');
    expect(store.refreshing).toBe(false);
  });

  it('never leaks an unhandled rejection from a failing background poll', async () => {
    vi.useRealTimers();
    const rejections: unknown[] = [];
    // The UI project has no Node type definitions; only the two hooks used here
    // are declared locally.
    const node = globalThis as unknown as {
      process: {
        on(event: 'unhandledRejection', listener: (reason: unknown) => void): void;
        off(event: 'unhandledRejection', listener: (reason: unknown) => void): void;
      };
    };
    const onRejection = (reason: unknown): void => {
      rejections.push(reason);
    };
    node.process.on('unhandledRejection', onRejection);
    const store = createStatusStore({
      query: async (): Promise<PanelStatus[]> => {
        throw new Error('RC caiu');
      },
    });
    let stop: (() => void) | null = null;

    try {
      stop = store.startAutoRefresh(10);

      const { promise, resolve } = Promise.withResolvers<void>();
      setTimeout(resolve, 60);
      await promise;

      expect(rejections).toEqual([]);
      expect(store.error).toBe('RC caiu');
      expect(store.refreshing).toBe(false);
    } finally {
      stop?.();
      node.process.off('unhandledRejection', onRejection);
    }
  });
});
