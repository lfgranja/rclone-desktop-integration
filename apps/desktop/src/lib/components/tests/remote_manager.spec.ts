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

  it('renders remote names after refresh', async () => {
    const client = new MockRemotesClient();
    client.setRemotes(['alpha', 'beta']);
    const store = createRemotesStore(client);
    await store.refresh();

    const { body } = render(RemoteManager, { props: { store } });

    expect(body).toContain('alpha');
    expect(body).toContain('beta');
  });

  it('renders sanitized error without leaking secrets', async () => {
    const store = createRemotesStore({
      listRemotes: async () => {
        throw new Error('unauthorized');
      },
    });
    await store.refresh();

    const { body } = render(RemoteManager, { props: { store } });

    expect(body).toContain('unauthorized');
    expect(body).not.toContain('password');
    expect(body).not.toContain('token');
  });
});
