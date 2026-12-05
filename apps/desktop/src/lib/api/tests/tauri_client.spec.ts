import { describe, expect, it, vi } from 'vitest';

import { createTauriStatusClient, discoverPaths } from '../tauri';

describe('TauriStatusClient', () => {
  it('invokes query_status and maps DTOs without falling back to the mock', async () => {
    const invoke = vi.fn().mockResolvedValue([
      {
        path: '/mnt/photos/IMG_0001.jpg',
        state: 'Uploading',
        percentage: 40,
        stale: false,
        generation: 7,
      },
    ]);

    const client = createTauriStatusClient(invoke);
    const statuses = await client.query(['/mnt/photos/IMG_0001.jpg']);

    expect(invoke).toHaveBeenCalledWith('query_status', {
      paths: ['/mnt/photos/IMG_0001.jpg'],
    });
    expect(statuses).toEqual([
      {
        path: '/mnt/photos/IMG_0001.jpg',
        state: 'Uploading',
        percentage: 40,
        stale: false,
        generation: 7,
      },
    ]);
  });

  it('accepts a percentage-less DTO without inventing progress', async () => {
    const invoke = vi.fn().mockResolvedValue([
      { path: '/mnt/photos/a.jpg', state: 'Unmanaged', stale: false, generation: 9 },
    ]);
    const client = createTauriStatusClient(invoke);

    await expect(client.query(['/mnt/photos/a.jpg'])).resolves.toEqual([
      { path: '/mnt/photos/a.jpg', state: 'Unmanaged', stale: false, generation: 9 },
    ]);
  });

  it('rejects unknown states instead of presenting them', async () => {
    const invoke = vi.fn().mockResolvedValue([
      { path: '/mnt/photos/a.jpg', state: 'Bogus', generation: 1 },
    ]);
    const client = createTauriStatusClient(invoke);

    await expect(client.query(['/mnt/photos/a.jpg'])).rejects.toThrow(/unknown state/i);
  });

  it('maps observed_at to observedAt', async () => {
    const invoke = vi.fn().mockResolvedValue([
      {
        path: '/mnt/photos/a.jpg',
        state: 'LocalAvailable',
        generation: 3,
        observed_at: 1_700_000_000_123,
      },
    ]);
    const client = createTauriStatusClient(invoke);

    await expect(client.query(['/mnt/photos/a.jpg'])).resolves.toEqual([
      {
        path: '/mnt/photos/a.jpg',
        state: 'LocalAvailable',
        generation: 3,
        observedAt: 1_700_000_000_123,
      },
    ]);
  });

  it('ignores unusable observed_at values without dropping the row', async () => {
    const values = [0, -1, 1.5, 9_000_000_000_000_000];
    for (const value of values) {
      const invoke = vi.fn().mockResolvedValue([
        { path: '/mnt/photos/a.jpg', state: 'LocalAvailable', generation: 1, observed_at: value },
      ]);
      const statuses = await createTauriStatusClient(invoke).query(['/mnt/photos/a.jpg']);
      expect(statuses[0]?.path).toBe('/mnt/photos/a.jpg');
      expect(statuses[0]).not.toHaveProperty('observedAt');
    }
  });

  it('discoverPaths invokes discover_paths and returns string entries', async () => {
    const invoke = vi.fn().mockResolvedValue(['/mnt/rclone/a.txt', '/mnt/rclone/dir']);
    await expect(discoverPaths(invoke)).resolves.toEqual([
      '/mnt/rclone/a.txt',
      '/mnt/rclone/dir',
    ]);
    expect(invoke).toHaveBeenCalledWith('discover_paths', {});
  });

  it('discoverPaths rejects non-array and non-string payloads', async () => {
    await expect(discoverPaths(vi.fn().mockResolvedValue({ paths: [] }))).rejects.toThrow(
      /invalid discovery payload/i,
    );
    await expect(discoverPaths(vi.fn().mockResolvedValue(['/ok', 42]))).rejects.toThrow(
      /invalid discovery payload/i,
    );
    await expect(discoverPaths(vi.fn().mockResolvedValue(['']))).rejects.toThrow(
      /invalid discovery payload/i,
    );
  });

  it('leaves observedAt absent when the payload omits observed_at', async () => {
    const invoke = vi.fn().mockResolvedValue([
      { path: '/mnt/photos/a.jpg', state: 'LocalAvailable', generation: 4 },
    ]);
    const client = createTauriStatusClient(invoke);

    const statuses = await client.query(['/mnt/photos/a.jpg']);
    expect(statuses).toEqual([
      { path: '/mnt/photos/a.jpg', state: 'LocalAvailable', generation: 4 },
    ]);
    expect(statuses[0]).not.toHaveProperty('observedAt');
  });
});
