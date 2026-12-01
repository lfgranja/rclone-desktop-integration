import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';

import RemoteManager from '../RemoteManager.svelte';
import { MockRemotesClient, createRemotesStore } from '../../stores/remotes.svelte';

describe('RemoteManager', () => {
  it('renders empty state when no remotes are configured', () => {
    const store = createRemotesStore(new MockRemotesClient());
    const { body } = render(RemoteManager, { props: { store } });

    expect(body).toContain('Nenhum remote configurado');
  });

  it('renders remote names and lifecycle states after refresh', async () => {
    const client = new MockRemotesClient();
    client.setRemotes(['alpha', 'beta']);
    client.setLifecycles({ alpha: 'Connected', beta: 'Disconnected' });
    const store = createRemotesStore(client, ['/mnt/rclone']);
    await store.refresh();

    const { body } = render(RemoteManager, { props: { store } });

    expect(body).toContain('alpha');
    expect(body).toContain('beta');
    expect(body).toContain('Connected');
    expect(body).toContain('Disconnected');
  });

  it('defaults unknown lifecycle to Invalid', async () => {
    const client = new MockRemotesClient();
    client.setRemotes(['gamma']);
    const store = createRemotesStore(client);
    await store.refresh();

    const { body } = render(RemoteManager, { props: { store } });

    expect(body).toContain('gamma');
    expect(body).toContain('Invalid');
  });

  it('renders sanitized error without leaking secrets', async () => {
    const store = createRemotesStore({
      listRemotes: async () => {
        throw new Error('unauthorized');
      },
      remoteLifecycle: async () => 'Invalid',
    });
    await store.refresh();

    const { body } = render(RemoteManager, { props: { store } });

    expect(body).toContain('unauthorized');
    expect(body).not.toContain('password');
    expect(body).not.toContain('token');
  });
});
