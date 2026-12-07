import { describe, expect, it, vi } from 'vitest';
import { MockOverlaySetupClient, createOverlaySetupStore } from '../overlay_setup.svelte';

describe('overlay setup store', () => {
  it('installs, reports the file count and asks to re-read support', async () => {
    const client = new MockOverlaySetupClient();
    const onChanged = vi.fn();
    const store = createOverlaySetupStore(client, { onChanged });

    await store.install();

    expect(store.message).toBe('7 arquivo(s) instalado(s)');
    expect(store.error).toBeNull();
    expect(store.busy).toBe(false);
    expect(onChanged).toHaveBeenCalledTimes(1);
  });

  it('removes and reports the removed count', async () => {
    const client = new MockOverlaySetupClient();
    const store = createOverlaySetupStore(client);
    await store.install();

    await store.remove();

    expect(store.message).toBe('7 arquivo(s) removido(s)');
  });

  it('exposes a failure without notifying a change', async () => {
    const client = new MockOverlaySetupClient();
    client.setFailure('unable to install overlay integration');
    const onChanged = vi.fn();
    const store = createOverlaySetupStore(client, { onChanged });

    await store.install();

    expect(store.error).toBe('unable to install overlay integration');
    expect(store.message).toBeNull();
    expect(onChanged).not.toHaveBeenCalled();
  });

  it('ignores a second action while one is in flight', async () => {
    const { promise, resolve } = Promise.withResolvers<string[]>();
    const remove = vi.fn(async () => 0);
    const store = createOverlaySetupStore({ install: () => promise, remove });

    const first = store.install();
    expect(store.busy).toBe(true);
    await store.remove();
    expect(remove).not.toHaveBeenCalled();

    resolve(['/mnt/mock/a']);
    await first;
    expect(store.message).toBe('1 arquivo(s) instalado(s)');
  });
});
