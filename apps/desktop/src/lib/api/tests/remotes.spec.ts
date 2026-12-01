import { describe, expect, it, vi } from 'vitest';

const invoke = vi.hoisted(() => vi.fn());
vi.mock('@tauri-apps/api/core', () => ({ invoke }));

import { listRemotes, remoteLifecycle } from '../remotes';

describe('remotes api', () => {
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

  it('rejects malformed remote list payloads', async () => {
    invoke.mockResolvedValueOnce([1, 'beta']);
    await expect(listRemotes()).rejects.toThrow(/invalid remote list payload/i);
  });
});
