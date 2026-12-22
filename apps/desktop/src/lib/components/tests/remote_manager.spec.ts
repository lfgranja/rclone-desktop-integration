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

  it('renders remote names with their lifecycle label and tone', async () => {
    const client = new MockRemotesClient();
    client.setRemotes([
      { name: 'alpha', lifecycle: 'Connected' },
      { name: 's3', lifecycle: 'Disconnected' },
      { name: 'broken', lifecycle: 'Invalid' },
    ]);
    const store = createRemotesStore(client);
    await store.refresh();

    const { body } = render(RemoteManager, { props: { store } });

    expect(body).toContain('alpha');
    expect(body).toContain('s3');
    expect(body).toContain('broken');
    expect(body).toContain('conectado');
    expect(body).toContain('desconectado');
    expect(body).toContain('inválido');
    expect(body).toContain('data-lifecycle="Connected"');
    expect(body).toContain('data-lifecycle="Disconnected"');
    expect(body).toContain('data-lifecycle="Invalid"');
    expect(body).toContain('data-tone="success"');
    expect(body).toContain('data-tone="warning"');
    expect(body).toContain('data-tone="danger"');
    expect(body).toContain('title="remote montado no momento"');
    expect(body).toContain('title="configurado, sem montagem ativa"');
    expect(body).toContain('title="configuração inválida"');
  });

  it('renders the create form with labelled fields and submit control', () => {
    const store = createRemotesStore(new MockRemotesClient());
    const { body } = render(RemoteManager, { props: { store } });

    expect(body).toContain('data-testid="remote-create-form"');
    expect(body).toContain('id="remote-name"');
    expect(body).toContain('data-testid="remote-name"');
    expect(body).toContain('for="remote-name"');
    expect(body).toContain('id="remote-provider"');
    expect(body).toContain('data-testid="remote-provider"');
    expect(body).toContain('for="remote-provider"');
    expect(body).toContain('id="remote-params"');
    expect(body).toContain('data-testid="remote-params"');
    expect(body).toContain('for="remote-params"');
    expect(body).toContain('data-testid="remote-create-submit"');
    expect(body).toContain('Adicionar remote');
    expect(body).toContain('Nome');
    expect(body).toContain('Provider');
    expect(body).toContain('Parâmetros');
  });

  it('renders the creation error in its own alert', async () => {
    const client = new MockRemotesClient();
    client.setCreateFailure('unable to create rclone remote');
    const store = createRemotesStore(client);

    await store.create({ name: 'gamma', provider: 'local', parameters: {} });

    const { body } = render(RemoteManager, { props: { store } });

    expect(body).toContain('data-testid="remotes-create-error"');
    expect(body).toContain('role="alert"');
    expect(body).toContain('unable to create rclone remote');
    expect(body).not.toContain('data-testid="remotes-error"');
  });

  it('renders a labelled remove control per remote', async () => {
    const client = new MockRemotesClient();
    client.setRemotes([
      { name: 'alpha', lifecycle: 'Connected' },
      { name: 's3', lifecycle: 'Disconnected' },
    ]);
    const store = createRemotesStore(client);
    await store.refresh();

    const { body } = render(RemoteManager, { props: { store } });
    const buttons = body.match(/data-testid="remote-remove"/g) ?? [];

    expect(buttons).toHaveLength(2);
    expect(body).toContain('aria-label="Remover remote alpha"');
    expect(body).toContain('aria-label="Remover remote s3"');
  });

  it('renders a labelled edit control per remote', async () => {
    const client = new MockRemotesClient();
    client.setRemotes([
      { name: 'alpha', lifecycle: 'Connected' },
      { name: 's3', lifecycle: 'Disconnected' },
    ]);
    const store = createRemotesStore(client);
    await store.refresh();

    const { body } = render(RemoteManager, { props: { store } });
    const buttons = body.match(/data-testid="remote-edit"/g) ?? [];

    expect(buttons).toHaveLength(2);
    expect(body).toContain('aria-label="Editar parâmetros de alpha"');
    expect(body).toContain('aria-label="Editar parâmetros de s3"');
  });

  it('renders sanitized error without leaking secrets', async () => {
    const store = createRemotesStore({
      lifecycles: async () => {
        throw new Error('unauthorized');
      },
      remove: async () => {},
      create: async () => {},
      update: async () => {},
      connect: async () => {},
      connectWithOptions: async () => {},
      mountOptions: async () => ({ vfs: [], mount: [] }),
      disconnect: async () => "/mnt/rclone/mock",
      wizardStart: async () => ({ status: 'idle', authUrl: null, code: 'ok' }),
      wizardStatus: async () => ({ status: 'idle', authUrl: null, code: 'ok' }),
      wizardCancel: async () => ({ ok: true, code: 'cancelled' }),
      openAuthUrl: async () => ({ ok: true, code: 'opened' }),
    });
    await store.refresh();

    const { body } = render(RemoteManager, { props: { store } });

    expect(body).toContain('unauthorized');
    expect(body).not.toContain('password');
    expect(body).not.toContain('token');
  });

  it('renders the removal error in its own alert while keeping the list', async () => {
    const client = new MockRemotesClient();
    client.setRemotes([{ name: 'alpha', lifecycle: 'Connected' }]);
    client.setRemoveFailure('falha ao remover');
    const store = createRemotesStore(client);
    await store.refresh();

    await store.remove('alpha');

    const { body } = render(RemoteManager, { props: { store } });

    expect(body).toContain('data-testid="remotes-remove-error"');
    expect(body).toContain('falha ao remover');
    expect(body).toContain('data-testid="remotes-list"');
    expect(body).toContain('alpha');
    expect(body).not.toContain('data-testid="remotes-error"');
  });

  it('renders the tools report with its named lists, hashes and measure', async () => {
    const client = new MockRemotesClient();
    client.setRemotes([{ name: 'demo', lifecycle: 'Connected' }]);
    client.setCheckReport({
      hashType: 'md5',
      success: false,
      status: '1 differences found',
      differ: ['a.txt'],
      missingOnSrc: [],
      missingOnDst: ['c.txt'],
      errors: [],
    });
    client.setHashLines([{ hash: 'abc123', path: 'a.txt' }]);
    client.setMeasure({ count: 2, bytes: 12, sizeless: 0 });
    const store = createRemotesStore(client);
    await store.refresh();
    store.toggleTools('demo');
    store.setToolsPath('src');
    await store.verifyPaths();
    await store.hashPath();
    await store.measurePath();

    const { body } = render(RemoteManager, { props: { store } });

    expect(body).toContain('1 differences found');
    expect(body).toContain('divergentes 1');
    expect(body).toContain('no destino 1');
    expect(body).toContain('divergentes: a.txt');
    expect(body).toContain('faltantes no destino: c.txt');
    expect(body).toContain('abc123');
    expect(body).toContain('2 objetos · 12 bytes');
    expect(body).toContain('<option value="md5"');
  });

  it('arms the link revoke and reports a tools failure honestly', async () => {
    const client = new MockRemotesClient();
    client.setRemotes([{ name: 'demo', lifecycle: 'Connected' }]);
    client.setToolsFailure('unable to measure the path');
    const store = createRemotesStore(client);
    await store.refresh();
    store.toggleTools('demo');
    store.setToolsPath('a.txt');
    await store.revokeLink();

    const armed = render(RemoteManager, { props: { store } });
    expect(armed.body).toContain('Confirmar revogar?');
    // Arming never calls the daemon.
    expect(client.operationCalls()).not.toContain('revoke-link');

    await store.measurePath();
    const failed = render(RemoteManager, { props: { store } });
    expect(failed.body).toContain('unable to measure the path');
    expect(failed.body).toContain('role="alert"');
    // A failure clears the previously presented measure.
    expect(failed.body).not.toContain('2 objetos');
  });
});
