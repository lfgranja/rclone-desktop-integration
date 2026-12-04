import { describe, expect, it, vi } from 'vitest';

import { createTauriStatusClient } from '../tauri';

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

  it('rejects negative or non-integer observed_at values', async () => {
    const negative = vi.fn().mockResolvedValue([
      { path: '/mnt/photos/a.jpg', state: 'LocalAvailable', generation: 1, observed_at: -1 },
    ]);
    const fractional = vi.fn().mockResolvedValue([
      { path: '/mnt/photos/a.jpg', state: 'LocalAvailable', generation: 1, observed_at: 1.5 },
    ]);

    await expect(createTauriStatusClient(negative).query(['/mnt/photos/a.jpg'])).rejects.toThrow(
      /invalid status payload/i,
    );
    await expect(createTauriStatusClient(fractional).query(['/mnt/photos/a.jpg'])).rejects.toThrow(
      /invalid status payload/i,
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
