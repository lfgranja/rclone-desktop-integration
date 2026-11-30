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
});
