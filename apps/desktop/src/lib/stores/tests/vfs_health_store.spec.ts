import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { VfsHealth } from '../../api/vfs_health';
import { MockVfsHealthClient, createVfsHealthStore, type VfsHealthClient } from '../vfs_health.svelte';

const ONE: VfsHealth[] = [
  {
    fs: 'gdrive:',
    mountPoint: '/mnt/g',
    cache: { kind: 'active', cacheMode: 'writes', bytesUsed: 10 },
    disk: { kind: 'measured', free: 1, available: 2, total: 3 },
  },
];

function fakeClient(overrides: Partial<VfsHealthClient> = {}): VfsHealthClient {
  return { query: async () => ONE, ...overrides };
}

describe('vfs health store', () => {
  beforeEach(() => {
    vi.useFakeTimers();
  });

  afterEach(() => {
    vi.useRealTimers();
  });

  it('queries immediately and then once per interval', async () => {
    const query = vi.fn(async (): Promise<VfsHealth[]> => ONE);
    const store = createVfsHealthStore(fakeClient({ query }));
    const stop = store.startAutoRefresh(1000);
    await vi.advanceTimersByTimeAsync(0);
    expect(query).toHaveBeenCalledTimes(1);
    await vi.advanceTimersByTimeAsync(1000);
    expect(query).toHaveBeenCalledTimes(2);
    stop();
    await vi.advanceTimersByTimeAsync(2000);
    expect(query).toHaveBeenCalledTimes(2);
  });

  it('single-flights concurrent refreshes', async () => {
    let release: (() => void) | undefined;
    const query = vi.fn(
      () =>
        new Promise<VfsHealth[]>((resolve) => {
          release = () => resolve(ONE);
        }),
    );
    const store = createVfsHealthStore(fakeClient({ query }));
    const first = store.refresh();
    const second = store.refresh();
    expect(query).toHaveBeenCalledTimes(1);
    release?.();
    await Promise.all([first, second]);
    expect(store.entries).toEqual(ONE);
  });

  it('clears presented entries when a refresh fails', async () => {
    const query = vi
      .fn<() => Promise<VfsHealth[]>>()
      .mockResolvedValueOnce(ONE)
      .mockRejectedValueOnce(new Error('daemon fora'));
    const store = createVfsHealthStore(fakeClient({ query }));
    await store.refresh();
    expect(store.entries).toEqual(ONE);
    await expect(store.refresh()).rejects.toThrow('daemon fora');
    expect(store.entries).toEqual([]);
    expect(store.error).toBe('daemon fora');
  });

  it('background polls never toggle refreshing', async () => {
    const store = createVfsHealthStore(fakeClient());
    const stop = store.startAutoRefresh(1000);
    await vi.advanceTimersByTimeAsync(0);
    expect(store.refreshing).toBe(false);
    stop();
  });

  it('the mock client serves what was set and can fail', async () => {
    const client = new MockVfsHealthClient();
    client.setEntries(ONE);
    await expect(client.query()).resolves.toEqual(ONE);
    client.setFailure('falha');
    await expect(client.query()).rejects.toThrow('falha');
  });
});
