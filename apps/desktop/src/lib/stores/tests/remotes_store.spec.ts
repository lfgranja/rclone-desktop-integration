import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { MockRemotesClient, createRemotesStore } from '../remotes.svelte';
import type { RemoteLifecycleEntry } from '../../api/remotes';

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
});
