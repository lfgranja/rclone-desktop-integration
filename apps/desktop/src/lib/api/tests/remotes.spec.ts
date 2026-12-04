import { describe, expect, it, vi } from 'vitest';

const invoke = vi.hoisted(() => vi.fn());
vi.mock('@tauri-apps/api/core', () => ({ invoke }));

import { listRemotes, remoteLifecycle, remoteLifecycles, removeRemote } from '../remotes';

describe('remotes api', () => {
  it('invokes remove_remote with the remote name and resolves', async () => {
    invoke.mockResolvedValueOnce(null);
    await expect(removeRemote('x')).resolves.toBeUndefined();
    expect(invoke).toHaveBeenCalledWith('remove_remote', { name: 'x' });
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
