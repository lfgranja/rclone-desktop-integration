import { describe, expect, it, vi } from 'vitest';

const invoke = vi.hoisted(() => vi.fn());
vi.mock('@tauri-apps/api/core', () => ({ invoke }));

import {
  connectRemoteWithOptions,
  disconnectRemote,
  listRemotes,
  oauthWizardCancel,
  oauthWizardStart,
  oauthWizardStatus,
  openOAuthUrl,
  queryMountOptions,
  queryProviderOptions,
  remoteLifecycle,
  remoteLifecycles,
  removeRemote,
  validateOAuthWizard,
} from '../remotes';

describe('remotes api', () => {
  it('invokes remove_remote with the remote name and resolves', async () => {
    invoke.mockResolvedValueOnce(null);
    await expect(removeRemote('x')).resolves.toBeUndefined();
    expect(invoke).toHaveBeenCalledWith('remove_remote', { name: 'x' });
  });

  it('invokes unmount_remote and returns the validated mount point', async () => {
    invoke.mockResolvedValueOnce('/mnt/rclone/demo');
    await expect(disconnectRemote('demo')).resolves.toBe('/mnt/rclone/demo');
    expect(invoke).toHaveBeenCalledWith('unmount_remote', { name: 'demo' });
  });

  it('rejects a malformed mount point payload', async () => {
    for (const payload of [42, '', '   ', null]) {
      invoke.mockResolvedValueOnce(payload);
      await expect(disconnectRemote('demo')).rejects.toThrow('invalid mount point payload');
    }
  });

  it('invokes remote_lifecycle and validates the outcome', async () => {
    invoke.mockResolvedValueOnce('Connected');
    await expect(remoteLifecycle('remote-1', ['/mnt/rclone'])).resolves.toBe('Connected');
    expect(invoke).toHaveBeenCalledWith('remote_lifecycle', {
      name: 'remote-1',
      paths: ['/mnt/rclone'],
    });
  });

  it('invokes list_remotes and returns remote names', async () => {
    invoke.mockResolvedValueOnce(['alpha', 'beta']);
    await expect(listRemotes()).resolves.toEqual(['alpha', 'beta']);
    expect(invoke).toHaveBeenCalledWith('list_remotes');
  });

  it('invokes remote_lifecycles and returns lifecycle entries', async () => {
    invoke.mockResolvedValueOnce([
      { name: 'alpha', lifecycle: 'Connected' },
      { name: 's3', lifecycle: 'Disconnected' },
    ]);
    await expect(remoteLifecycles()).resolves.toEqual([
      { name: 'alpha', lifecycle: 'Connected' },
      { name: 's3', lifecycle: 'Disconnected' },
    ]);
    expect(invoke).toHaveBeenCalledWith('remote_lifecycles');
  });

  it('rejects a non-array remote lifecycles payload', async () => {
    invoke.mockResolvedValueOnce({ alpha: 'Connected' });
    await expect(remoteLifecycles()).rejects.toThrow(/invalid remote lifecycles payload/i);
  });

  it('rejects an unknown remote lifecycle value', async () => {
    invoke.mockResolvedValueOnce([{ name: 'alpha', lifecycle: 'Unknown' }]);
    await expect(remoteLifecycles()).rejects.toThrow(/invalid remote lifecycles payload/i);
  });

  it('rejects malformed remote list payloads', async () => {
    invoke.mockResolvedValueOnce([1, 'beta']);
    await expect(listRemotes()).rejects.toThrow(/invalid remote list payload/i);
  });
});

describe('oauth wizard api (spec 010 tranche 2)', () => {
  it('validates closed statuses/codes and the loopback auth origin', () => {
    expect(
      validateOAuthWizard({
        status: 'running',
        authUrl: 'http://127.0.0.1:53682/auth?state=x',
        code: 'started',
      }),
    ).toEqual({
      status: 'running',
      authUrl: 'http://127.0.0.1:53682/auth?state=x',
      code: 'started',
    });
    const malformed: unknown[] = [
      null,
      [],
      { status: 'running', authUrl: 'http://8.8.8.8:53682/auth', code: 'ok' },
      { status: 'running', authUrl: 'https://127.0.0.1:53682/auth', code: 'ok' },
      { status: 'done', authUrl: 'http://127.0.0.1:53682/auth', code: 'ok' },
      { status: 'bogus', authUrl: null, code: 'ok' },
      { status: 'idle', authUrl: null, code: 'whatever_secret' },
      { status: 'idle', code: 'ok' },
    ];
    // Note: `{ status: 'idle', code: 'ok' }` without authUrl is accepted
    // by the bridge contract (serde emits null); keep it out of malformed.
    for (const payload of malformed.slice(0, -1)) {
      expect(() => validateOAuthWizard(payload)).toThrow('invalid oauth wizard payload');
    }
    expect(validateOAuthWizard({ status: 'idle', code: 'ok' })).toEqual({
      status: 'idle',
      authUrl: null,
      code: 'ok',
    });
  });

  it('invokes the wizard commands with the draft shape', async () => {
    invoke.mockResolvedValueOnce({
      status: 'running',
      authUrl: 'http://127.0.0.1:53682/auth?state=y',
      code: 'started',
    });
    await oauthWizardStart({ name: 'd1', provider: 'drive', parameters: { client_id: 'x' } });
    expect(invoke).toHaveBeenLastCalledWith('oauth_wizard_start', {
      name: 'd1',
      remoteType: 'drive',
      parameters: { client_id: 'x' },
    });

    invoke.mockResolvedValueOnce({ status: 'idle', authUrl: null, code: 'ok' });
    await oauthWizardStatus();
    expect(invoke).toHaveBeenLastCalledWith('oauth_wizard_status');
  });
});

describe('oauth wizard cancel/open api (A1)', () => {
  it('routes cancel and open through the shared action validator', async () => {
    invoke.mockResolvedValueOnce({ ok: true, code: 'cancelled' });
    await expect(oauthWizardCancel()).resolves.toEqual({ ok: true, code: 'cancelled' });
    expect(invoke).toHaveBeenLastCalledWith('oauth_wizard_cancel');

    invoke.mockResolvedValueOnce({ ok: false, code: 'not_running' });
    await expect(oauthWizardCancel()).resolves.toEqual({ ok: false, code: 'not_running' });

    invoke.mockResolvedValueOnce({ ok: true, code: 'opened' });
    await expect(openOAuthUrl('http://127.0.0.1:53682/auth?state=z')).resolves.toEqual({
      ok: true,
      code: 'opened',
    });
    expect(invoke).toHaveBeenLastCalledWith('open_oauth_url', {
      url: 'http://127.0.0.1:53682/auth?state=z',
    });

    invoke.mockResolvedValueOnce({ ok: false, code: 'invalid_url' });
    await expect(openOAuthUrl('http://8.8.8.8/x')).resolves.toEqual({
      ok: false,
      code: 'invalid_url',
    });
  });
});

describe('mount options api (spec 014)', () => {
  const SCHEMA = {
    vfs: [
      {
        name: 'vfs-cache-mode',
        fieldName: 'CacheMode',
        kind: 'int',
        default: '0',
        help: 'Cache mode',
        advanced: false,
        examples: ['off', 'writes'],
      },
    ],
    mount: [
      {
        name: 'read-only',
        fieldName: 'ReadOnly',
        kind: 'bool',
        default: 'false',
        help: 'Mount read only',
        advanced: false,
        examples: [],
      },
    ],
  };

  it('validates the schema payload', async () => {
    invoke.mockResolvedValueOnce(SCHEMA);
    await expect(queryMountOptions()).resolves.toEqual(SCHEMA);
    expect(invoke).toHaveBeenCalledWith('query_mount_options');
  });

  it('rejects malformed entries', async () => {
    invoke.mockResolvedValueOnce({ vfs: [{ name: 'x' }], mount: [] });
    await expect(queryMountOptions()).rejects.toThrow('invalid mount options payload');
    invoke.mockResolvedValueOnce({
      vfs: [],
      mount: [{ ...SCHEMA.mount[0], kind: 'weird' }],
    });
    await expect(queryMountOptions()).rejects.toThrow('invalid mount options payload');
    invoke.mockResolvedValueOnce({ vfs: 'no' });
    await expect(queryMountOptions()).rejects.toThrow('invalid mount options payload');
  });

  it('invokes mount_remote_with_options with the selections', async () => {
    invoke.mockResolvedValueOnce(null);
    const selections = [{ block: 'vfs' as const, field: 'CacheMode', value: '2' }];
    await expect(connectRemoteWithOptions('gdrive', selections)).resolves.toBeUndefined();
    expect(invoke).toHaveBeenCalledWith('mount_remote_with_options', {
      name: 'gdrive',
      selections,
    });
  });
});

describe('queryProviderOptions (spec 018)', () => {
  it('invokes the bridge and returns the validated schema', async () => {
    invoke.mockResolvedValueOnce({
      name: 's3',
      prefix: 's3',
      options: [
        {
          name: 'provider',
          kind: 'enum',
          required: false,
          advanced: false,
          sensitive: false,
          default: '',
          help: '',
          examples: ['AWS'],
        },
      ],
    });

    const schema = await queryProviderOptions('s3');

    expect(invoke).toHaveBeenCalledWith('query_provider_options', { provider: 's3' });
    expect(schema.options[0].kind).toBe('enum');
  });

  it('rejects a malformed payload instead of trusting the bridge', async () => {
    invoke.mockResolvedValueOnce({ name: 's3', prefix: 's3', options: [{ name: 'x', kind: 'weird' }] });
    await expect(queryProviderOptions('s3')).rejects.toThrow();
  });
});
