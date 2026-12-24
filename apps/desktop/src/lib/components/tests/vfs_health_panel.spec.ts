import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';

import VfsHealthPanel from '../VfsHealthPanel.svelte';
import type { VfsHealth } from '../../api/vfs_health';
import {
  MockVfsHealthClient,
  createVfsHealthStore,
  type VfsHealthStore,
} from '../../stores/vfs_health.svelte';

const HEALTHY: VfsHealth = {
  fs: 'gdrive:',
  mountPoint: '/mnt/g',
  cache: { kind: 'off' },
  disk: { kind: 'notCached' },
  liveness: 'responsive',
};

async function panelWith(entries: VfsHealth[]): Promise<string> {
  const client = new MockVfsHealthClient();
  client.setEntries(entries);
  const store: VfsHealthStore = createVfsHealthStore(client);
  await store.refresh();
  return render(VfsHealthPanel, { props: { store } }).body;
}

describe('VfsHealthPanel', () => {
  it('distinguishes a mount that stopped answering', async () => {
    const body = await panelWith([HEALTHY, { ...HEALTHY, fs: 'onedrive:', liveness: 'unresponsive' }]);
    expect(body).toContain('Resposta: Responde');
    expect(body).toContain('Resposta: Montado, sem resposta');
    expect(body).toContain('data-testid="vfs-liveness-alert"');
    expect(body).toContain('Mount sem resposta: onedrive:');
  });

  it('shows no alert when every probed mount answers', async () => {
    const body = await panelWith([HEALTHY]);
    expect(body).not.toContain('data-testid="vfs-liveness-alert"');
  });

  it('omits the liveness line when the mount was not probed', async () => {
    const { liveness: _liveness, ...unprobed } = HEALTHY;
    const body = await panelWith([unprobed]);
    expect(body).not.toContain('data-testid="vfs-health-liveness"');
  });
});
