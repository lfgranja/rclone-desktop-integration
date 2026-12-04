import { describe, expect, it, vi } from 'vitest';

const invoke = vi.hoisted(() => vi.fn());
vi.mock('@tauri-apps/api/core', () => ({ invoke }));

import { overlaySupport } from '../overlay';

describe('overlay api', () => {
  it('invokes overlay_support and returns the three flags', async () => {
    invoke.mockResolvedValueOnce({ available: true, badge: true, percentage: false });
    await expect(overlaySupport()).resolves.toEqual({
      available: true,
      badge: true,
      percentage: false,
    });
    expect(invoke).toHaveBeenCalledWith('overlay_support');
  });

  it('rejects a payload missing a boolean flag', async () => {
    invoke.mockResolvedValueOnce({ available: true, badge: true });
    await expect(overlaySupport()).rejects.toThrow(/invalid overlay support payload/i);
  });

  it('rejects a non-boolean flag', async () => {
    invoke.mockResolvedValueOnce({ available: 'yes', badge: true, percentage: false });
    await expect(overlaySupport()).rejects.toThrow(/invalid overlay support payload/i);
  });

  it('rejects a non-object payload', async () => {
    invoke.mockResolvedValueOnce(true);
    await expect(overlaySupport()).rejects.toThrow(/invalid overlay support payload/i);

    invoke.mockResolvedValueOnce(null);
    await expect(overlaySupport()).rejects.toThrow(/invalid overlay support payload/i);
  });
});
