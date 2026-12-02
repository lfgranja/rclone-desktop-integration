import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { createStatusStore, type PanelStatus } from '../status.svelte';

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
