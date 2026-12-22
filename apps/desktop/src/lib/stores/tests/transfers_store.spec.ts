import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { RemoteQuota, TransferSnapshot } from '../../api/parity';
import {
  MockTransfersClient,
  createTransfersStore,
  type TransfersClient,
} from '../transfers.svelte';
import type { TransferredItem } from '../../api/transfer_history';

const EMPTY: TransferSnapshot = { transferring: [], running_jobs: [], finished_jobs: [], failed_jobs: [] };
const ONE_JOB: TransferSnapshot = {
  transferring: [{ name: 'a.jpg', percentage: 42, bytes_done: 420, size: 1000 }],
  running_jobs: ['7'],
  finished_jobs: [],
  failed_jobs: [],
};

function fakeClient(overrides: Partial<TransfersClient> = {}): TransfersClient {
  return {
    listTransfers: async () => ONE_JOB,
    stopTransfer: async () => {},
    remoteQuota: async () => null,
    ...overrides,
  };
}

describe('transfers store auto refresh', () => {
  beforeEach(() => {
    vi.useFakeTimers();
  });

  afterEach(() => {
    vi.useRealTimers();
  });

  it('queries immediately and then once per interval', async () => {
    const listTransfers = vi.fn(async (): Promise<TransferSnapshot> => EMPTY);
    const store = createTransfersStore(fakeClient({ listTransfers }));
    const stop = store.startAutoRefresh(1000);
    await vi.advanceTimersByTimeAsync(0);
    expect(listTransfers).toHaveBeenCalledTimes(1);
    await vi.advanceTimersByTimeAsync(3000);
    expect(listTransfers).toHaveBeenCalledTimes(4);
    stop();
    await vi.advanceTimersByTimeAsync(3000);
    expect(listTransfers).toHaveBeenCalledTimes(4);
  });

  it('background polls never toggle refreshing while manual refresh does', async () => {
    const resolvers: Array<(value: TransferSnapshot) => void> = [];
    const listTransfers = vi.fn(
      () =>
        new Promise<TransferSnapshot>((resolve) => {
          resolvers.push(resolve);
        }),
    );
    const store = createTransfersStore(fakeClient({ listTransfers }));
    const stop = store.startAutoRefresh(1000);
    await vi.advanceTimersByTimeAsync(0);
    expect(listTransfers).toHaveBeenCalledTimes(1);
    expect(store.refreshing).toBe(false); // poll flight must stay silent

    resolvers[0]?.(EMPTY);
    await vi.advanceTimersByTimeAsync(0);
    expect(store.snapshot).toEqual(EMPTY);

    const manual = store.refresh();
    expect(store.refreshing).toBe(true); // manual refresh marks busy synchronously
    resolvers[1]?.(EMPTY);
    await manual;
    expect(store.refreshing).toBe(false);
    stop();
  });

  it('single-flights overlapping refreshes', async () => {
    let resolveList: ((value: TransferSnapshot) => void) | undefined;
    const listTransfers = vi.fn(
      () =>
        new Promise<TransferSnapshot>((resolve) => {
          resolveList = resolve;
        }),
    );
    const store = createTransfersStore(fakeClient({ listTransfers }));
    const first = store.refresh();
    const second = store.refresh();
    expect(listTransfers).toHaveBeenCalledTimes(1);
    resolveList?.(EMPTY);
    await first;
    await second;
    expect(store.snapshot).toEqual(EMPTY);
  });
});

describe('transfers store refresh semantics', () => {
  it('clears presented transfers and quotas on failure', async () => {
    let failures = 0;
    const client = fakeClient({
      listTransfers: async () => {
        failures += 1;
        if (failures > 1) throw new Error('backend down');
        return ONE_JOB;
      },
      remoteQuota: async (): Promise<RemoteQuota | null> => ({ total: 1000, used: 400 }),
    });
    const store = createTransfersStore(client);
    await store.setRemoteNames(['gdrive:']);
    expect(store.snapshot.running_jobs).toEqual(['7']);
    expect(store.quotas['gdrive:']?.total).toBe(1000);

    await expect(store.refresh()).rejects.toThrow('backend down');
    expect(store.snapshot).toEqual(EMPTY);
    expect(store.quotas).toEqual({});
    expect(store.error).toBe('backend down');
  });

  it('loads one quota per remote name and skips unchanged sets', async () => {
    const remoteQuota = vi.fn(async (fs: string): Promise<RemoteQuota | null> => {
      return fs === 'gdrive:' ? { total: 1000 } : null;
    });
    const store = createTransfersStore(fakeClient({ remoteQuota }));
    await store.setRemoteNames(['gdrive:', 'local:', 'gdrive:']);
    expect(remoteQuota).toHaveBeenCalledTimes(2);
    expect(store.quotas).toEqual({ 'gdrive:': { total: 1000 }, 'local:': null });

    await store.setRemoteNames(['gdrive:', 'local:']);
    expect(remoteQuota).toHaveBeenCalledTimes(2);
  });

  it('quota-only failure also clears presented state', async () => {
    const store = createTransfersStore(
      fakeClient({
        remoteQuota: async () => {
          throw new Error('quota down');
        },
      }),
    );
    await store.setRemoteNames(['gdrive:']);
    expect(store.error).toBe('quota down');
    expect(store.snapshot).toEqual(EMPTY);
    expect(store.quotas).toEqual({});
  });

  it('stop delegates to the client and refreshes the snapshot', async () => {
    let snapshot = ONE_JOB;
    const stopTransfer = vi.fn(async (jobId: string) => {
      snapshot = {
        transferring: [],
        running_jobs: [],
        finished_jobs: [jobId],
        failed_jobs: [],
      };
    });
    const store = createTransfersStore(
      fakeClient({ listTransfers: async () => snapshot, stopTransfer }),
    );
    await store.refresh();
    await store.stop('7');
    expect(stopTransfer).toHaveBeenCalledWith('7');
    expect(store.snapshot.finished_jobs).toEqual(['7']);
    expect(store.snapshot.running_jobs).toEqual([]);
  });
});

describe('mock transfers client', () => {
  it('records stops and reports quotas', async () => {
    const client = new MockTransfersClient();
    client.setSnapshot(ONE_JOB);
    client.setQuotas({ 'gdrive:': { total: 10 } });
    await client.stopTransfer('7');
    const snapshot = await client.listTransfers();
    assertSnapshotAfterMockStop(snapshot);
    await expect(client.stopTransfer('zzz')).rejects.toThrow('unknown transfer job');
    expect(await client.remoteQuota('gdrive:')).toEqual({ total: 10 });
    expect(await client.remoteQuota('missing:')).toBeNull();
    client.setFailure('mock down');
    await expect(client.listTransfers()).rejects.toThrow('mock down');
  });
});

function assertSnapshotAfterMockStop(snapshot: TransferSnapshot): void {
  expect(snapshot.running_jobs).toEqual([]);
  // Stopped is terminated, not completed: the mock mirrors the real client.
  expect(snapshot.finished_jobs).toEqual([]);
  expect(snapshot.transferring).toEqual([]);
}

describe('transfers store history and daemon actions (spec 016)', () => {
  function item(name: string, bytes: number, error = ''): TransferredItem {
    return {
      name,
      size: bytes,
      bytes,
      error,
      what: 'transferring',
      group: 'job/1',
      srcFs: null,
      dstFs: null,
    };
  }

  it('exposes the daemon history and degrades to empty when unobservable', async () => {
    const client = new MockTransfersClient();
    client.setHistory([item('a.bin', 6)]);
    const store = createTransfersStore(client);

    await store.loadHistory();
    expect(store.history).toHaveLength(1);

    client.setFailure('bridge offline');
    await store.loadHistory();
    expect(store.history).toEqual([]);
  });

  it('resets the counters once and reloads the history', async () => {
    const client = new MockTransfersClient();
    client.setHistory([item('a.bin', 6)]);
    const store = createTransfersStore(client);
    await store.loadHistory();

    expect(await store.resetStats()).toBe(true);
    expect(store.history).toEqual([]);
    expect(store.actionError).toBeNull();
  });

  it('reports an action failure without pretending success', async () => {
    const client = new MockTransfersClient();
    client.setActionFailure('unable to unmount all remotes');
    const store = createTransfersStore(client);

    expect(await store.unmountAll()).toBe(false);
    expect(store.actionError).toBe('unable to unmount all remotes');
    expect(store.actionRunning).toBeNull();
  });

  it('never calls a hidden action', async () => {
    const client = new MockTransfersClient();
    const history = vi.spyOn(client, 'transferHistory');
    const reset = vi.spyOn(client, 'resetStats');
    const store = createTransfersStore(client, () => false);

    await store.loadHistory();
    expect(history).not.toHaveBeenCalled();
    expect(await store.resetStats()).toBe(false);
    expect(reset).not.toHaveBeenCalled();
    expect(store.actionError).toBe('reset unavailable');
  });
});

describe('transfers store bandwidth (spec 022)', () => {
  it('reads the limit once and presents the canonical answer', async () => {
    const client = new MockTransfersClient();
    client.setBandwidthState({ rate: '1Mi', bytesPerSecond: 1048576, tx: 1048576, rx: 1048576 });
    const store = createTransfersStore(client);

    await store.loadBandwidth();
    expect(store.bandwidth?.rate).toBe('1Mi');

    await store.applyBandwidth('2M');
    expect(store.bandwidth?.rate).toBe('2M');
    expect(store.bandwidthError).toBeNull();
  });

  it('keeps no stale state when the limit cannot be read', async () => {
    const client = new MockTransfersClient();
    client.setBandwidthFailure('bandwidth unavailable');
    const store = createTransfersStore(client);

    await store.loadBandwidth();

    expect(store.bandwidth).toBeNull();
    expect(store.bandwidthError).toBe('bandwidth unavailable');
  });
});
