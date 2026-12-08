import { describe, expect, it, vi } from 'vitest';

const invoke = vi.hoisted(() => vi.fn());
vi.mock('@tauri-apps/api/core', () => ({ invoke }));

import { overlayAvailability } from '../overlay_availability';

describe('overlay availability api', () => {
  it('invokes overlay_availability and validates the list', async () => {
    const payload = [
      { host: 'dolphin', name: 'Dolphin (KDE)', availability: 'available' },
      {
        host: 'nautilus',
        name: 'Nautilus (GNOME Files)',
        availability: 'needs-host-package',
        reason: 'install python3-nautilus (nautilus-python)',
      },
    ];
    invoke.mockResolvedValueOnce(payload);

    await expect(overlayAvailability()).resolves.toEqual(payload);
    expect(invoke).toHaveBeenCalledWith('overlay_availability');
  });

  it('rejects every malformed payload shape', async () => {
    const malformed: unknown[] = [
      null,
      'x',
      [null],
      [{}],
      [{ host: '', name: 'Dolphin', availability: 'available' }],
      [{ host: 'dolphin', name: '', availability: 'available' }],
      [{ host: 'dolphin', name: 'Dolphin', availability: 'unknown' }],
      [{ host: 'dolphin', name: 'Dolphin', availability: 'available', reason: 42 }],
      [
        { host: 'dolphin', name: 'Dolphin', availability: 'available' },
        { host: 'dolphin', name: 'Dolphin again', availability: 'available' },
      ],
    ];
    for (const payload of malformed) {
      invoke.mockResolvedValueOnce(payload);
      await expect(overlayAvailability()).rejects.toThrow('invalid overlay availability payload');
    }
  });
});
