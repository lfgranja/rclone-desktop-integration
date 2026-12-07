import { invoke } from '@tauri-apps/api/core';

/**
 * Installs the per-user Dolphin overlay integration through the Tauri bridge.
 * Resolves with the installed file paths (plain local paths, never secrets).
 */
export async function installDolphinOverlay(): Promise<string[]> {
  const result = await invoke<unknown>('install_dolphin_overlay');
  if (
    !Array.isArray(result) ||
    !result.every((path) => typeof path === 'string' && path.length > 0)
  ) {
    throw new Error('invalid overlay install payload');
  }
  return result;
}

/** Removes the per-user Dolphin overlay integration; resolves with the removed file count. */
export async function removeDolphinOverlay(): Promise<number> {
  const result = await invoke<unknown>('remove_dolphin_overlay');
  if (typeof result !== 'number' || !Number.isSafeInteger(result) || result < 0) {
    throw new Error('invalid overlay removal payload');
  }
  return result;
}
