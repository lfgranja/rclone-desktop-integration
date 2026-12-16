import { describe, expect, it } from 'vitest';

import { MockSetupClient, createSetupStore } from '../setup.svelte';

function statusOf(store: ReturnType<typeof createSetupStore>, id: string): string | undefined {
  return store.diagnostics?.checks.find((check) => check.id === id)?.status;
}

describe('setup store actions (spec 010)', () => {
  it('reconciles diagnostics after each successful action (GUI-only flow)', async () => {
    const store = createSetupStore(new MockSetupClient(false));
    await store.refresh();
    expect(store.diagnostics?.ready).toBe(false);

    expect(await store.provisionBinary()).toEqual({ ok: true, code: 'provisioned' });
    expect(statusOf(store, 'rclone_binary')).toBe('ok');

    expect(await store.generateCredential()).toEqual({ ok: true, code: 'generated' });
    expect(store.diagnostics?.ready).toBe(true);

    expect(await store.startDaemon()).toEqual({ ok: true, code: 'started' });
    expect(statusOf(store, 'daemon_port')).toBe('accepting');
    expect(store.action).toBeNull();
    expect(store.actionError).toBeNull();
  });

  it('refuses duplicate generation and surfaces the closed code', async () => {
    const store = createSetupStore(new MockSetupClient(false));
    await store.refresh();
    await store.generateCredential();

    expect(await store.generateCredential()).toEqual({ ok: false, code: 'already_exists' });
    expect(store.actionError).toBe('already_exists');
    expect(store.action).toBeNull();
  });

  it('reports not_running instead of a false stopped when idle', async () => {
    const store = createSetupStore(new MockSetupClient(false));
    await store.refresh();

    expect(await store.stopDaemon()).toEqual({ ok: true, code: 'not_running' });
    expect(store.actionError).toBeNull();
  });

  it('surfaces the start precondition order of the bridge', async () => {
    const store = createSetupStore(new MockSetupClient(false));
    await store.refresh();

    expect(await store.startDaemon()).toEqual({ ok: false, code: 'binary_missing' });
    expect(store.actionError).toBe('binary_missing');
  });

  it('single-flights concurrent actions into one client call', async () => {
    const client = new MockSetupClient(false);
    let calls = 0;
    const original = client.provisionBinary.bind(client);
    client.provisionBinary = async () => {
      calls += 1;
      return original();
    };
    const store = createSetupStore(client);
    await store.refresh();

    const first = store.provisionBinary();
    const second = store.provisionBinary();
    const crossKind = store.startDaemon();
    expect(second).toBe(first);
    expect(crossKind).toBe(first);
    await first;
    expect(calls).toBe(1);
    expect(store.action).toBeNull();
  });

  it('surfaces transport failures as actionError and clears busy state', async () => {
    const client = new MockSetupClient(false);
    const store = createSetupStore(client);
    await store.refresh();

    client.setActionFailure('boom');
    expect(await store.provisionBinary()).toBeNull();
    expect(store.actionError).toBe('boom');
    expect(store.action).toBeNull();

    client.setActionFailure(null);
    expect(await store.provisionBinary()).toEqual({ ok: true, code: 'provisioned' });
    expect(store.actionError).toBeNull();
  });
});
