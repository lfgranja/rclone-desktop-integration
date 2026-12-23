import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { MockRemotesClient, createRemotesStore } from '../remotes.svelte';
import type { RemoteLifecycleEntry } from '../../api/remotes';
import type { UnmountQueueEntry } from '../../api/unmount_queue';

describe('remotes store mount hooks (FR-018)', () => {
  it('reports the unmounted mount point and notifies after a reconnect', async () => {
    const client = new MockRemotesClient();
    client.setRemotes([{ name: 'demo', lifecycle: 'Connected' }]);
    const disconnected: string[] = [];
    const connected: string[] = [];
    const store = createRemotesStore(client, {
      onDisconnected: (mountPoint) => disconnected.push(mountPoint),
      onConnected: (name) => connected.push(name),
    });
    await store.refresh();

    const mountPoint = await store.disconnect('demo');
    expect(mountPoint).toBe('/mnt/rclone/demo');
    expect(disconnected).toEqual(['/mnt/rclone/demo']);

    await store.connect('demo');
    expect(connected).toEqual(['demo']);
  });

  it('does not notify when the disconnect fails', async () => {
    const client = new MockRemotesClient();
    client.setRemotes([{ name: 'demo', lifecycle: 'Connected' }]);
    client.setDisconnectFailure('unable to unmount rclone remote');
    const disconnected: string[] = [];
    const store = createRemotesStore(client, {
      onDisconnected: (mountPoint) => disconnected.push(mountPoint),
    });
    await store.refresh();

    expect(await store.disconnect('demo')).toBeNull();
    expect(disconnected).toEqual([]);
  });
});

describe('remotes store safe unmount (spec 015)', () => {
  function queueEntry(items: { id: number; size: number }[]): UnmountQueueEntry[] {
    return [
      {
        fs: 'demo:/mnt/rclone/demo',
        mountPoint: '/mnt/rclone/demo',
        observable: true,
        itemCount: items.length,
        totalBytes: items.reduce((total, item) => total + item.size, 0),
        items: items.map((item) => ({
          id: item.id,
          name: `f-${item.id}.bin`,
          size: item.size,
          tries: 0,
          uploading: false,
        })),
      },
    ];
  }

  it('warns instead of unmounting while uploads are pending', async () => {
    const client = new MockRemotesClient();
    client.setRemotes([{ name: 'demo', lifecycle: 'Connected' }]);
    client.setUnmountQueue(queueEntry([{ id: 1, size: 6 }]));
    const disconnected: string[] = [];
    const store = createRemotesStore(client, {
      onDisconnected: (mountPoint) => disconnected.push(mountPoint),
    });
    await store.refresh();

    expect(await store.disconnect('demo')).toBeNull();
    expect(store.unmountWarning?.[0]?.itemCount).toBe(1);
    expect(disconnected).toEqual([]);
  });

  it('keeps the native unmount when the queue is unobservable', async () => {
    const client = new MockRemotesClient();
    client.setRemotes([{ name: 'demo', lifecycle: 'Connected' }]);
    client.setUnmountQueueFailure('bridge offline');
    const store = createRemotesStore(client, {});
    await store.refresh();

    expect(await store.disconnect('demo')).toBe('/mnt/rclone/demo');
    expect(store.unmountWarning).toBeNull();
  });

  it('keeps the native unmount when the queue is empty', async () => {
    const client = new MockRemotesClient();
    client.setRemotes([{ name: 'demo', lifecycle: 'Connected' }]);
    const store = createRemotesStore(client, {});
    await store.refresh();

    expect(await store.disconnect('demo')).toBe('/mnt/rclone/demo');
    expect(store.unmountWarning).toBeNull();
  });

  it('unmounts anyway on confirm', async () => {
    const client = new MockRemotesClient();
    client.setRemotes([{ name: 'demo', lifecycle: 'Connected' }]);
    client.setUnmountQueue(queueEntry([{ id: 1, size: 6 }]));
    const store = createRemotesStore(client, {});
    await store.refresh();
    await store.disconnect('demo');

    expect(await store.confirmUnmount()).toBe('/mnt/rclone/demo');
    expect(store.unmountWarning).toBeNull();
  });

  it('drains the queue and unmounts when it empties', async () => {
    vi.useFakeTimers();
    try {
      const client = new MockRemotesClient();
      client.setRemotes([{ name: 'demo', lifecycle: 'Connected' }]);
      client.setUnmountQueue(queueEntry([{ id: 7, size: 6 }]));
      const store = createRemotesStore(client, {});
      await store.refresh();
      await store.disconnect('demo');

      await store.startDrain();
      expect(client.expiryCalls()).toEqual([7]);
      await vi.advanceTimersByTimeAsync(1100);
      expect(store.unmountWarning).toBeNull();
      expect(store.drainRunning).toBe(false);
    } finally {
      vi.useRealTimers();
    }
  });

  it('times out instead of waiting forever, and renews on request', async () => {
    vi.useFakeTimers();
    try {
      const client = new MockRemotesClient();
      client.setRemotes([{ name: 'demo', lifecycle: 'Connected' }]);
      client.setUnmountQueue(queueEntry([{ id: 9, size: 6 }]));
      client.setStickyQueue(true);
      const store = createRemotesStore(client, {});
      await store.refresh();
      await store.disconnect('demo');

      await store.startDrain();
      await vi.advanceTimersByTimeAsync(31_000);
      expect(store.drainTimedOut).toBe(true);
      expect(store.drainRunning).toBe(false);

      store.renewDrain();
      expect(store.drainTimedOut).toBe(false);
      store.cancelUnmount();
      expect(store.unmountWarning).toBeNull();
    } finally {
      vi.useRealTimers();
    }
  });

  it('keeps waiting when the queue turns unobservable during the drain', async () => {
    vi.useFakeTimers();
    try {
      const client = new MockRemotesClient();
      client.setRemotes([{ name: 'demo', lifecycle: 'Connected' }]);
      client.setUnmountQueue(queueEntry([{ id: 5, size: 6 }]));
      client.setStickyQueue(true);
      const store = createRemotesStore(client, {});
      await store.refresh();
      await store.disconnect('demo');
      await store.startDrain();

      client.setUnmountQueueFailure('bridge offline');
      await vi.advanceTimersByTimeAsync(31_000);

      // An unobservable poll is never "drained": the timeout is the only exit.
      expect(store.drainTimedOut).toBe(true);
      expect(store.unmountWarning?.[0]?.itemCount).toBe(1);
    } finally {
      vi.useRealTimers();
    }
  });
});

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
      remove: async () => {},
      create: async () => {},
      update: async () => {},
      connect: async () => {},
      connectWithOptions: async () => {},
      mountOptions: async () => ({ vfs: [], mount: [] }),
      disconnect: async () => "/mnt/rclone/mock",
      wizardStart: async () => ({ status: 'idle' as const, authUrl: null, code: 'ok' }),
      wizardStatus: async () => ({ status: 'idle' as const, authUrl: null, code: 'ok' }),
      wizardCancel: async () => ({ ok: true, code: 'cancelled' }),
      openAuthUrl: async () => ({ ok: true, code: 'opened' }),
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

  it('removes an entry after the client accepts it', async () => {
    const client = new MockRemotesClient();
    client.setRemotes([
      { name: 'alpha', lifecycle: 'Connected' },
      { name: 's3', lifecycle: 'Disconnected' },
    ]);
    const store = createRemotesStore(client);
    await store.refresh();
    const remove = vi.spyOn(client, 'remove');

    await store.remove('alpha');

    expect(remove).toHaveBeenCalledTimes(1);
    expect(remove).toHaveBeenCalledWith('alpha');
    expect(store.remotes).toEqual([{ name: 's3', lifecycle: 'Disconnected' }]);
    expect(store.error).toBeNull();
    expect(store.removing).toBeNull();
  });

  it('keeps the entry and exposes the removal error when removal fails', async () => {
    const client = new MockRemotesClient();
    client.setRemotes([{ name: 'alpha', lifecycle: 'Connected' }]);
    client.setRemoveFailure('falha ao remover');
    const store = createRemotesStore(client);
    await store.refresh();

    await store.remove('alpha');

    expect(store.remotes).toEqual([{ name: 'alpha', lifecycle: 'Connected' }]);
    expect(store.removalError).toBe('falha ao remover');
    expect(store.error).toBeNull();
    expect(store.removing).toBeNull();
  });

  it('keeps the removal error after a later successful poll', async () => {
    const client = new MockRemotesClient();
    client.setRemotes([{ name: 'alpha', lifecycle: 'Connected' }]);
    client.setRemoveFailure('falha ao remover');
    const store = createRemotesStore(client);
    await store.refresh();

    await store.remove('alpha');
    expect(store.removalError).toBe('falha ao remover');

    await store.refresh();

    expect(store.removalError).toBe('falha ao remover');
    expect(store.error).toBeNull();
    expect(store.remotes).toEqual([{ name: 'alpha', lifecycle: 'Connected' }]);
  });

  it('drops a refresh that resolves after a removal', async () => {
    const { promise, resolve } = Promise.withResolvers<RemoteLifecycleEntry[]>();
    const client = {
      lifecycles: () => promise,
      remove: async () => {},
      create: async () => {},
      update: async () => {},
      connect: async () => {},
      connectWithOptions: async () => {},
      mountOptions: async () => ({ vfs: [], mount: [] }),
      disconnect: async () => "/mnt/rclone/mock",
      wizardStart: async () => ({ status: 'idle' as const, authUrl: null, code: 'ok' }),
      wizardStatus: async () => ({ status: 'idle' as const, authUrl: null, code: 'ok' }),
      wizardCancel: async () => ({ ok: true, code: 'cancelled' }),
      openAuthUrl: async () => ({ ok: true, code: 'opened' }),
    };
    const store = createRemotesStore(client);

    const pending = store.refresh();
    await store.remove('alpha');

    resolve([{ name: 'alpha', lifecycle: 'Connected' }]);
    await pending;

    expect(store.remotes).toEqual([]);
    expect(store.removalError).toBeNull();
  });

  it('does not re-enter while a removal is in flight', async () => {
    const { promise, resolve } = Promise.withResolvers<void>();
    const remove = vi.fn(() => promise);
    const store = createRemotesStore({
      lifecycles: async () => [{ name: 'alpha', lifecycle: 'Connected' }],
      remove,
      create: async () => {},
      update: async () => {},
      connect: async () => {},
      connectWithOptions: async () => {},
      mountOptions: async () => ({ vfs: [], mount: [] }),
      disconnect: async () => "/mnt/rclone/mock",
      wizardStart: async () => ({ status: 'idle' as const, authUrl: null, code: 'ok' }),
      wizardStatus: async () => ({ status: 'idle' as const, authUrl: null, code: 'ok' }),
      wizardCancel: async () => ({ ok: true, code: 'cancelled' }),
      openAuthUrl: async () => ({ ok: true, code: 'opened' }),
    });

    const first = store.remove('alpha');
    expect(store.removing).toBe('alpha');

    await store.remove('alpha');
    expect(remove).toHaveBeenCalledTimes(1);

    resolve();
    await first;
    expect(store.removing).toBeNull();
  });

  it('creates a remote, trims the draft and refreshes the list', async () => {
    const client = new MockRemotesClient();
    const store = createRemotesStore(client);
    await store.refresh();
    const create = vi.spyOn(client, 'create');

    const created = await store.create({
      name: '  gamma  ',
      provider: '  local  ',
      parameters: { user: 'me' },
    });

    expect(created).toBe(true);
    expect(create).toHaveBeenCalledWith({
      name: 'gamma',
      provider: 'local',
      parameters: { user: 'me' },
    });
    expect(store.remotes).toEqual([{ name: 'gamma', lifecycle: 'Disconnected' }]);
    expect(store.createError).toBeNull();
    expect(store.creating).toBe(false);
  });

  it('exposes the creation error and returns false when creation fails', async () => {
    const client = new MockRemotesClient();
    client.setRemotes([{ name: 'alpha', lifecycle: 'Connected' }]);
    client.setCreateFailure('unable to create rclone remote');
    const store = createRemotesStore(client);
    await store.refresh();

    const created = await store.create({ name: 'gamma', provider: 'local', parameters: {} });

    expect(created).toBe(false);
    expect(store.createError).toBe('unable to create rclone remote');
    expect(store.remotes).toEqual([{ name: 'alpha', lifecycle: 'Connected' }]);
    expect(store.creating).toBe(false);
    expect(store.error).toBeNull();
  });

  it('never echoes a parameter name or value in the creation error', async () => {
    const client = new MockRemotesClient();
    client.setCreateFailure('failed with region=eu-west-1 and endpoint=example.invalid');
    const store = createRemotesStore(client);

    const created = await store.create({
      name: 'gamma',
      provider: 'local',
      parameters: { region: 'eu-west-1', endpoint: 'example.invalid' },
    });

    expect(created).toBe(false);
    expect(store.createError).not.toContain('region');
    expect(store.createError).not.toContain('eu-west-1');
    expect(store.createError).not.toContain('endpoint');
    expect(store.createError).not.toContain('example.invalid');
  });

  it('redacts overlapping parameter values longest-first', async () => {
    const client = new MockRemotesClient();
    client.setCreateFailure('failed with abcd');
    const store = createRemotesStore(client);

    const created = await store.create({
      name: 'gamma',
      provider: 'local',
      parameters: { prefix: 'ab', longer: 'abcd' },
    });

    expect(created).toBe(false);
    expect(store.createError).toBe('failed with [redacted]');
  });

  it('rejects an empty name or provider without calling the client', async () => {
    const create = vi.fn(async () => {});
    const store = createRemotesStore({
      lifecycles: async () => [],
      remove: async () => {},
      create,
      update: async () => {},
      connect: async () => {},
      connectWithOptions: async () => {},
      mountOptions: async () => ({ vfs: [], mount: [] }),
      disconnect: async () => "/mnt/rclone/mock",
      wizardStart: async () => ({ status: 'idle' as const, authUrl: null, code: 'ok' }),
      wizardStatus: async () => ({ status: 'idle' as const, authUrl: null, code: 'ok' }),
      wizardCancel: async () => ({ ok: true, code: 'cancelled' }),
      openAuthUrl: async () => ({ ok: true, code: 'opened' }),
    });

    expect(await store.create({ name: '   ', provider: 'local', parameters: {} })).toBe(false);
    expect(store.createError).toBe('remote name is required');
    expect(await store.create({ name: 'gamma', provider: '  ', parameters: {} })).toBe(false);
    expect(store.createError).toBe('remote provider is required');
    expect(create).not.toHaveBeenCalled();
    expect(store.creating).toBe(false);
  });

  it('updates a remote, trims the name and refreshes the list', async () => {
    const client = new MockRemotesClient();
    client.setRemotes([{ name: 'alpha', lifecycle: 'Connected' }]);
    const store = createRemotesStore(client);
    await store.refresh();
    const update = vi.spyOn(client, 'update');

    const updated = await store.update('  alpha  ', { nounc: 'true' });

    expect(updated).toBe(true);
    expect(update).toHaveBeenCalledWith('alpha', { nounc: 'true' });
    expect(store.updateError).toBeNull();
    expect(store.updating).toBeNull();
    expect(store.remotes).toEqual([{ name: 'alpha', lifecycle: 'Connected' }]);
  });

  it('exposes the sanitized update error and returns false when update fails', async () => {
    const client = new MockRemotesClient();
    client.setRemotes([{ name: 'alpha', lifecycle: 'Connected' }]);
    client.setUpdateFailure('failed with region=eu-west-1 and endpoint=example.invalid');
    const store = createRemotesStore(client);
    await store.refresh();

    const updated = await store.update('alpha', {
      region: 'eu-west-1',
      endpoint: 'example.invalid',
    });

    expect(updated).toBe(false);
    expect(store.updateError).not.toContain('region');
    expect(store.updateError).not.toContain('eu-west-1');
    expect(store.updateError).not.toContain('endpoint');
    expect(store.updateError).not.toContain('example.invalid');
    expect(store.remotes).toEqual([{ name: 'alpha', lifecycle: 'Connected' }]);
    expect(store.updating).toBeNull();
  });

  it('rejects an empty name or empty parameters without calling the client', async () => {
    const update = vi.fn(async () => {});
    const store = createRemotesStore({
      lifecycles: async () => [],
      remove: async () => {},
      create: async () => {},
      update,
      connect: async () => {},
      connectWithOptions: async () => {},
      mountOptions: async () => ({ vfs: [], mount: [] }),
      disconnect: async () => "/mnt/rclone/mock",
      wizardStart: async () => ({ status: 'idle' as const, authUrl: null, code: 'ok' }),
      wizardStatus: async () => ({ status: 'idle' as const, authUrl: null, code: 'ok' }),
      wizardCancel: async () => ({ ok: true, code: 'cancelled' }),
      openAuthUrl: async () => ({ ok: true, code: 'opened' }),
    });

    expect(await store.update('   ', { nounc: 'true' })).toBe(false);
    expect(store.updateError).toBe('remote name is required');
    expect(await store.update('alpha', {})).toBe(false);
    expect(store.updateError).toBe('at least one parameter is required');
    expect(await store.update('alpha', { '   ': 'value' })).toBe(false);
    expect(store.updateError).toBe('at least one parameter is required');
    expect(update).not.toHaveBeenCalled();
    expect(store.updating).toBeNull();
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
    const store = createRemotesStore({
      lifecycles: query,
      remove: async () => {},
      create: async () => {},
      update: async () => {},
      connect: async () => {},
      connectWithOptions: async () => {},
      mountOptions: async () => ({ vfs: [], mount: [] }),
      disconnect: async () => "/mnt/rclone/mock",
      wizardStart: async () => ({ status: 'idle' as const, authUrl: null, code: 'ok' }),
      wizardStatus: async () => ({ status: 'idle' as const, authUrl: null, code: 'ok' }),
      wizardCancel: async () => ({ ok: true, code: 'cancelled' }),
      openAuthUrl: async () => ({ ok: true, code: 'opened' }),
    });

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
    const store = createRemotesStore({
      lifecycles: query,
      remove: async () => {},
      create: async () => {},
      update: async () => {},
      connect: async () => {},
      connectWithOptions: async () => {},
      mountOptions: async () => ({ vfs: [], mount: [] }),
      disconnect: async () => "/mnt/rclone/mock",
      wizardStart: async () => ({ status: 'idle' as const, authUrl: null, code: 'ok' }),
      wizardStatus: async () => ({ status: 'idle' as const, authUrl: null, code: 'ok' }),
      wizardCancel: async () => ({ ok: true, code: 'cancelled' }),
      openAuthUrl: async () => ({ ok: true, code: 'opened' }),
    });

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

  it('connects a remote, trims the name and refreshes the list', async () => {
    const client = new MockRemotesClient();
    client.setRemotes([{ name: 's3', lifecycle: 'Disconnected' }]);
    const store = createRemotesStore(client);
    await store.refresh();
    const connect = vi.spyOn(client, 'connect');

    const ok = await store.connect('  s3  ');

    expect(ok).toBe(true);
    expect(connect).toHaveBeenCalledTimes(1);
    expect(connect).toHaveBeenCalledWith('s3');
    expect(store.remotes).toEqual([{ name: 's3', lifecycle: 'Connected' }]);
    expect(store.mountError).toBeNull();
    expect(store.mounting).toBeNull();
  });

  it('keeps the entry and exposes mount error when connect fails', async () => {
    const client = new MockRemotesClient();
    client.setRemotes([{ name: 's3', lifecycle: 'Disconnected' }]);
    client.setConnectFailure('falha ao conectar');
    const store = createRemotesStore(client);
    await store.refresh();

    const ok = await store.connect('s3');

    expect(ok).toBe(false);
    expect(store.remotes).toEqual([{ name: 's3', lifecycle: 'Disconnected' }]);
    expect(store.mountError).toBe('falha ao conectar');
    expect(store.mounting).toBeNull();
  });

  it('disconnects a remote, trims the name and refreshes the list', async () => {
    const client = new MockRemotesClient();
    client.setRemotes([{ name: 's3', lifecycle: 'Connected' }]);
    const store = createRemotesStore(client);
    await store.refresh();
    const disconnect = vi.spyOn(client, 'disconnect');

    const mountPoint = await store.disconnect('  s3  ');

    expect(mountPoint).toBe('/mnt/rclone/s3');
    expect(disconnect).toHaveBeenCalledTimes(1);
    expect(disconnect).toHaveBeenCalledWith('s3');
    expect(store.remotes).toEqual([{ name: 's3', lifecycle: 'Disconnected' }]);
    expect(store.mountError).toBeNull();
    expect(store.mounting).toBeNull();
  });

  it('keeps the entry and exposes mount error when disconnect fails', async () => {
    const client = new MockRemotesClient();
    client.setRemotes([{ name: 's3', lifecycle: 'Connected' }]);
    client.setDisconnectFailure('falha ao desconectar');
    const store = createRemotesStore(client);
    await store.refresh();

    const mountPoint = await store.disconnect('s3');

    expect(mountPoint).toBeNull();
    expect(store.remotes).toEqual([{ name: 's3', lifecycle: 'Connected' }]);
    expect(store.mountError).toBe('falha ao desconectar');
    expect(store.mounting).toBeNull();
  });

  it('rejects blank connect/disconnect names before calling the client', async () => {
    const connect = vi.fn(async () => {});
    const disconnect = vi.fn(async () => "/mnt/rclone/mock");
    const store = createRemotesStore({
      lifecycles: async () => [],
      remove: async () => {},
      create: async () => {},
      update: async () => {},
      connect,
      connectWithOptions: async () => {},
      mountOptions: async () => ({ vfs: [], mount: [] }),
      disconnect,
      wizardStart: async () => ({ status: 'idle' as const, authUrl: null, code: 'ok' }),
      wizardStatus: async () => ({ status: 'idle' as const, authUrl: null, code: 'ok' }),
      wizardCancel: async () => ({ ok: true, code: 'cancelled' }),
      openAuthUrl: async () => ({ ok: true, code: 'opened' }),
    });

    expect(await store.connect('   ')).toBe(false);
    expect(await store.disconnect('')).toBeNull();
    expect(store.mountError).toBe('remote name is required');
    expect(connect).not.toHaveBeenCalled();
    expect(disconnect).not.toHaveBeenCalled();
  });

  it('ignores a connect while another mount operation is in flight', async () => {
    const { promise, resolve } = Promise.withResolvers<void>();
    const connect = vi.fn(() => promise);
    const store = createRemotesStore({
      lifecycles: async () => [{ name: 's3', lifecycle: 'Disconnected' }],
      remove: async () => {},
      create: async () => {},
      update: async () => {},
      connect,
      connectWithOptions: async () => {},
      mountOptions: async () => ({ vfs: [], mount: [] }),
      disconnect: async () => "/mnt/rclone/mock",
      wizardStart: async () => ({ status: 'idle' as const, authUrl: null, code: 'ok' }),
      wizardStatus: async () => ({ status: 'idle' as const, authUrl: null, code: 'ok' }),
      wizardCancel: async () => ({ ok: true, code: 'cancelled' }),
      openAuthUrl: async () => ({ ok: true, code: 'opened' }),
    });

    const first = store.connect('s3');
    expect(store.mounting).toBe('s3');

    expect(await store.connect('s3')).toBe(false);
    expect(connect).toHaveBeenCalledTimes(1);

    resolve();
    await first;
    expect(store.mounting).toBeNull();
  });
});

describe('remotes store OAuth wizard (spec 010 tranche 2)', () => {
  it('runs start → running → done and lists the created remote', async () => {
    const client = new MockRemotesClient();
    const store = createRemotesStore(client);

    await store.startOAuthWizard({ name: 'drive1', provider: 'drive', parameters: {} });
    expect(store.wizardPhase).toBe('running');
    expect(store.wizardAuthUrl).toBe('http://127.0.0.1:53682/auth?state=mock-wizard');
    expect(store.wizardError).toBeNull();

    // Mock completes on the second poll; the store refreshes the list.
    await store.refreshOAuthWizard();
    expect(store.wizardPhase).toBe('running');
    await store.refreshOAuthWizard();
    expect(store.wizardPhase).toBe('done');
    expect(store.wizardAuthUrl).toBeNull();
    expect(store.remotes.map((remote) => remote.name)).toContain('drive1');
  });

  it('cancel returns to idle and later polls stay no-ops', async () => {
    const client = new MockRemotesClient();
    const store = createRemotesStore(client);

    await store.startOAuthWizard({ name: 'drive2', provider: 'drive', parameters: {} });
    expect(store.wizardPhase).toBe('running');
    await store.cancelOAuthWizard();
    expect(store.wizardPhase).toBe('idle');
    await store.refreshOAuthWizard();
    expect(store.wizardPhase).toBe('idle');
    expect(store.remotes.map((remote) => remote.name)).not.toContain('drive2');
  });

  it('surfaces a failed start with its closed code', async () => {
    const client = new MockRemotesClient();
    client.setWizardFailure('unsupported_step');
    const store = createRemotesStore(client);

    await store.startOAuthWizard({ name: 'drive3', provider: 'drive', parameters: {} });
    expect(store.wizardPhase).toBe('failed');
    expect(store.wizardError).toBe('unsupported_step');
  });

  it('joins a second start while one is already running', async () => {
    const client = new MockRemotesClient();
    const store = createRemotesStore(client);

    await store.startOAuthWizard({ name: 'drive4', provider: 'drive', parameters: {} });
    await store.startOAuthWizard({ name: 'other', provider: 'drive', parameters: {} });
    expect(store.wizardPhase).toBe('running');
    await store.refreshOAuthWizard();
    await store.refreshOAuthWizard();
    expect(store.remotes.map((remote) => remote.name)).toEqual(['drive4']);
  });

  it('keeps the authorization URL after a failed wizard so it can still be copied', async () => {
    const statuses = [
      { status: 'failed' as const, authUrl: null, code: 'open_failed' },
    ];
    const store = createRemotesStore({
      lifecycles: async () => [],
      remove: async () => {},
      create: async () => {},
      update: async () => {},
      connect: async () => {},
      connectWithOptions: async () => {},
      mountOptions: async () => ({ vfs: [], mount: [] }),
      disconnect: async () => '/mnt/rclone/mock',
      wizardStart: async () => ({
        status: 'running' as const,
        authUrl: 'http://127.0.0.1:53682/auth?state=keep',
        code: 'started',
      }),
      wizardStatus: async () =>
        statuses.shift() ?? { status: 'failed' as const, authUrl: null, code: 'open_failed' },
      wizardCancel: async () => ({ ok: true, code: 'cancelled' }),
      openAuthUrl: async () => ({ ok: false, code: 'open_failed' }),
    });
    await store.startOAuthWizard({ name: 'gdrive', provider: 'drive', parameters: {} });
    expect(store.wizardAuthUrl).toBe('http://127.0.0.1:53682/auth?state=keep');

    await store.refreshOAuthWizard();
    expect(store.wizardPhase).toBe('failed');
    expect(store.wizardError).toBe('open_failed');
    expect(store.wizardAuthUrl).toBe('http://127.0.0.1:53682/auth?state=keep');
  });

  it('serves the mount option schema and forwards selections on connect', async () => {
    const client = new MockRemotesClient();
    client.setRemotes([{ name: 'alpha', lifecycle: 'Disconnected' }]);
    const schema = {
      vfs: [
        {
          name: 'vfs-cache-mode',
          fieldName: 'CacheMode',
          kind: 'int' as const,
          default: '0',
          help: 'Cache mode',
          advanced: false,
          examples: [],
        },
      ],
      mount: [],
    };
    client.setMountOptions(schema);
    const store = createRemotesStore(client);

    await expect(store.mountOptions()).resolves.toEqual(schema);
    const selections = [{ block: 'vfs' as const, field: 'CacheMode', value: '2' }];
    await expect(store.connectWithOptions('alpha', selections)).resolves.toBe(true);
    expect(client.lastSelections()).toEqual(selections);
    expect(store.remotes[0]?.lifecycle).toBe('Connected');
  });
});

describe('remotes store mount profile (spec 017)', () => {
  it('records the intent on mount and unmount through the app', async () => {
    const client = new MockRemotesClient();
    client.setRemotes([{ name: 'demo', lifecycle: 'Disconnected' }]);
    const store = createRemotesStore(client, {});
    await store.refresh();

    await store.connect('demo');
    expect((await client.mountProfile())[0]).toMatchObject({ remote: 'demo', desired: true });

    await store.disconnect('demo');
    expect((await client.mountProfile())[0]).toMatchObject({ remote: 'demo', desired: false });
  });

  it('exposes the profile and the reconciliation outcomes', async () => {
    const client = new MockRemotesClient();
    client.setMountProfile([{ remote: 'demo', desired: true, updatedAt: 1 }]);
    client.setReconcileOutcomes([{ remote: 'demo', outcome: 'mounted' }]);
    const store = createRemotesStore(client, {});

    await store.reconcileMounts();

    expect(store.profile).toEqual([{ remote: 'demo', desired: true, updatedAt: 1 }]);
    expect(store.reconcileOutcomes).toEqual([{ remote: 'demo', outcome: 'mounted' }]);
    expect(store.profileError).toBeNull();
  });
});

describe('remotes store provider form (spec 018)', () => {
  const schema = {
    name: 's3',
    prefix: 's3',
    options: [
      {
        name: 'provider',
        kind: 'enum' as const,
        required: false,
        advanced: false,
        sensitive: false,
        default: '',
        help: '',
        examples: ['AWS'],
      },
      {
        name: 'access_key_id',
        kind: 'string' as const,
        required: true,
        advanced: false,
        sensitive: false,
        default: '',
        help: '',
        examples: [],
      },
    ],
  };

  it('loads a provider schema and assembles only announced values', async () => {
    const client = new MockRemotesClient();
    client.setProviderSchema(schema);
    const store = createRemotesStore(client, {});

    await store.loadProviderSchema('s3');
    expect(store.providerSchema?.name).toBe('s3');

    store.setProviderValue('provider', ' AWS ');
    store.setProviderValue('access_key_id', '   ');
    store.setProviderValue('unknown', 'x');
    expect(store.providerParameters()).toEqual({ provider: 'AWS' });
  });

  it('discards the previous provider values with a notice', async () => {
    const client = new MockRemotesClient();
    client.setProviderSchema(schema);
    const store = createRemotesStore(client, {});
    await store.loadProviderSchema('s3');
    store.setProviderValue('provider', 'AWS');

    await store.loadProviderSchema('drive');

    expect(store.providerValues).toEqual({});
    expect(store.providerNotice).toBe('os valores do provedor anterior foram descartados');
  });

  it('reports an unavailable schema and keeps the free-text path', async () => {
    const client = new MockRemotesClient();
    const store = createRemotesStore(client, {});

    await store.loadProviderSchema('nope');

    expect(store.providerSchema).toBeNull();
    expect(store.providerError).toBe('opções do provedor indisponíveis');
  });
});

describe('remotes store browser (spec 020)', () => {
  it('lists a directory and navigates into it', async () => {
    const client = new MockRemotesClient();
    client.setEntries([{ path: 'sub', name: 'sub', size: 0, isDir: true }]);
    const store = createRemotesStore(client, {});

    await store.toggleBrowser('demo');
    expect(store.browserRemote).toBe('demo');
    expect(store.browserEntries).toHaveLength(1);

    await store.browseTo('sub');
    expect(client.operationCalls()).toContain('list:sub');
  });

  it('requires a second call for a destructive action', async () => {
    const client = new MockRemotesClient();
    client.setEntries([{ path: 'a.txt', name: 'a.txt', size: 6, isDir: false }]);
    client.setMeasure({ count: 4, bytes: 2048, sizeless: 1 });
    const store = createRemotesStore(client, {});
    await store.toggleBrowser('demo');
    const entry = store.browserEntries[0];

    await store.deleteEntry(entry);
    expect(client.operationCalls().some((call) => call.startsWith('delete:'))).toBe(false);
    expect(store.armedOperation).toBe('demo:delete:a.txt');
    expect(store.armedMeasure).toEqual({ count: 4, bytes: 2048, sizeless: 1 });

    await store.deleteEntry(entry);
    expect(client.operationCalls()).toContain('delete:a.txt');
    expect(store.armedMeasure).toBeNull();
  });

  it('does not arm a delete when the target cannot be measured', async () => {
    const client = new MockRemotesClient();
    client.setEntries([{ path: 'a.txt', name: 'a.txt', size: 6, isDir: false }]);
    client.setToolsFailure('size failed');
    const store = createRemotesStore(client, {});
    await store.toggleBrowser('demo');

    await store.deleteEntry(store.browserEntries[0]);

    expect(store.armedOperation).toBeNull();
    expect(store.armedMeasure).toBeNull();
    expect(store.browserError).toBe('size failed');
    expect(client.operationCalls().some((call) => call.startsWith('delete:'))).toBe(false);
  });

  it('reports a failed operation without dropping the list', async () => {
    const client = new MockRemotesClient();
    client.setEntries([{ path: 'a.txt', name: 'a.txt', size: 6, isDir: false }]);
    client.setOperationFailure('unable to run the remote operation');
    const store = createRemotesStore(client, {});
    await store.toggleBrowser('demo');
    await store.browseTo('');
    expect(store.browserError).toBe('unable to run the remote operation');
  });
});

describe('remotes store browser confirmations (spec 020)', () => {
  it('executes non-destructive actions on the first call', async () => {
    const client = new MockRemotesClient();
    const store = createRemotesStore(client, {});
    await store.toggleBrowser('demo');
    await store.createFolder('nova');
    expect(client.operationCalls()).toContain('mkdir:nova');
  });

  it('exposes the armed key of the current browser context', async () => {
    const client = new MockRemotesClient();
    client.setEntries([{ path: 'a.txt', name: 'a.txt', size: 6, isDir: false }]);
    const store = createRemotesStore(client, {});
    await store.toggleBrowser('demo');
    await store.deleteEntry(store.browserEntries[0]);
    expect(store.isArmed('delete:a.txt')).toBe(true);
    expect(store.isArmed('delete:b.txt')).toBe(false);
  });
});

describe('remotes store file tools (spec 021)', () => {
  it('verifies two paths and presents the real report', async () => {
    const client = new MockRemotesClient();
    client.setCheckReport({
      hashType: 'md5',
      success: false,
      status: '1 differences found',
      differ: ['a.txt'],
      missingOnSrc: [],
      missingOnDst: ['c.txt'],
      errors: [],
    });
    const store = createRemotesStore(client, {});
    store.toggleTools('demo');
    store.setToolsPath('src');
    store.setToolsDst('dst');

    await store.verifyPaths();

    expect(store.checkReport?.differ).toEqual(['a.txt']);
    expect(store.checkReport?.missingOnDst).toEqual(['c.txt']);
    expect(store.toolsError).toBeNull();
  });

  it('requires a second call to revoke a link', async () => {
    const client = new MockRemotesClient();
    const store = createRemotesStore(client, {});
    store.toggleTools('demo');
    store.setToolsPath('a.txt');

    await store.revokeLink();
    expect(client.operationCalls()).not.toContain('revoke-link');
    expect(store.armedTools).toBe('revoke:a.txt');

    await store.revokeLink();
    expect(client.operationCalls()).toContain('revoke-link');
  });

  it('reports a failed tool without inventing numbers', async () => {
    const client = new MockRemotesClient();
    client.setToolsFailure('unable to measure the path');
    const store = createRemotesStore(client, {});
    store.toggleTools('demo');

    await store.measurePath();

    expect(store.toolsError).toBe('unable to measure the path');
    expect(store.measure).toBeNull();
  });
});
