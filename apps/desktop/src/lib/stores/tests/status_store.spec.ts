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
      return new Promise<PanelStatus[]>((resolve) => {
        resolveQuery = () => {
          inFlight -= 1;
          resolve([]);
        };
      });
    });
    const store = createStatusStore({ query });

    const stop = store.startAutoRefresh(1000);
    expect(query).toHaveBeenCalledTimes(1);
    expect(store.refreshing).toBe(true);

    // Several interval ticks fire while the first query is still pending.
    await vi.advanceTimersByTimeAsync(5000);
    expect(query).toHaveBeenCalledTimes(1);
    expect(maxInFlight).toBe(1);

    resolveQuery?.();
    await vi.advanceTimersByTimeAsync(0);
    expect(store.refreshing).toBe(false);

    // Once the in-flight query settles, the next tick queries again.
    await vi.advanceTimersByTimeAsync(1000);
    expect(query).toHaveBeenCalledTimes(2);
    expect(maxInFlight).toBe(1);
    stop();
    resolveQuery?.();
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
