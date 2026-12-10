import { invoke } from '@tauri-apps/api/core';

/**
 * Installs the per-user Python overlay extension (Nautilus/Nemo/Caja).
 * Resolves with the installed file paths (plain local paths, never secrets).
 * Caja runtime support is not claimed by this call.
 */
export async function installPythonOverlay(): Promise<string[]> {
  const result = await invoke<unknown>('install_python_overlay');
  if (
    !Array.isArray(result) ||
    !result.every((path) => typeof path === 'string' && path.length > 0)
  ) {
    throw new Error('invalid overlay install payload');
  }
  return result;
}

/** Reports whether the three per-user Python extension files are installed. */
export async function pythonOverlayInstalled(): Promise<boolean> {
  const result = await invoke<unknown>('python_overlay_installed');
  if (typeof result !== 'boolean') {
    throw new Error('invalid overlay installed payload');
  }
  return result;
}

/** Removes the per-user Python overlay extension; resolves with the removed file count. */
export async function removePythonOverlay(): Promise<number> {
  const result = await invoke<unknown>('remove_python_overlay');
  if (typeof result !== 'number' || !Number.isSafeInteger(result) || result < 0) {
    throw new Error('invalid overlay removal payload');
  }
  return result;
}
