import { describe, expect, it, vi } from 'vitest';

const invoke = vi.hoisted(() => vi.fn());
vi.mock('@tauri-apps/api/core', () => ({ invoke }));

import { installDolphinOverlay, removeDolphinOverlay } from '../overlay_setup';

describe('overlay setup api', () => {
  it('invokes install_dolphin_overlay and returns the validated paths', async () => {
    invoke.mockResolvedValueOnce(['/home/u/.local/share/qt6/plugins/kf6/overlayicon/rcloneoverlay.so']);

    await expect(installDolphinOverlay()).resolves.toEqual([
      '/home/u/.local/share/qt6/plugins/kf6/overlayicon/rcloneoverlay.so',
    ]);
    expect(invoke).toHaveBeenCalledWith('install_dolphin_overlay');
  });

  it('rejects a malformed install payload', async () => {
    for (const payload of [null, 'x', [1], ['']]) {
      invoke.mockResolvedValueOnce(payload);
      await expect(installDolphinOverlay()).rejects.toThrow('invalid overlay install payload');
    }
  });

  it('invokes remove_dolphin_overlay and returns the validated count', async () => {
    invoke.mockResolvedValueOnce(7);
    await expect(removeDolphinOverlay()).resolves.toBe(7);
    expect(invoke).toHaveBeenCalledWith('remove_dolphin_overlay');
  });

  it('rejects a malformed removal payload', async () => {
    for (const payload of [null, '7', -1, 1.5]) {
      invoke.mockResolvedValueOnce(payload);
      await expect(removeDolphinOverlay()).rejects.toThrow('invalid overlay removal payload');
    }
  });
});
