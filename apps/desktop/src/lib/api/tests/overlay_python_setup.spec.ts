import { describe, expect, it, vi } from 'vitest';

const invoke = vi.hoisted(() => vi.fn());
vi.mock('@tauri-apps/api/core', () => ({ invoke }));

import { installPythonOverlay, removePythonOverlay } from '../overlay_python_setup';

describe('python overlay setup api', () => {
  it('invokes install_python_overlay and returns the validated paths', async () => {
    invoke.mockResolvedValueOnce([
      '/home/u/.local/share/nautilus-python/extensions/rclone_overlay.py',
    ]);

    await expect(installPythonOverlay()).resolves.toEqual([
      '/home/u/.local/share/nautilus-python/extensions/rclone_overlay.py',
    ]);
    expect(invoke).toHaveBeenCalledWith('install_python_overlay');
  });

  it('rejects a malformed install payload', async () => {
    for (const payload of [null, 'x', [1], ['']]) {
      invoke.mockResolvedValueOnce(payload);
      await expect(installPythonOverlay()).rejects.toThrow('invalid overlay install payload');
    }
  });

  it('invokes remove_python_overlay and returns the validated count', async () => {
    invoke.mockResolvedValueOnce(9);
    await expect(removePythonOverlay()).resolves.toBe(9);
    expect(invoke).toHaveBeenCalledWith('remove_python_overlay');
  });

  it('rejects a malformed removal payload', async () => {
    for (const payload of [null, '9', -1, 1.5]) {
      invoke.mockResolvedValueOnce(payload);
      await expect(removePythonOverlay()).rejects.toThrow('invalid overlay removal payload');
    }
  });
});
