import { invoke } from '@tauri-apps/api/core';

export interface OverlaySupport {
  available: boolean;
  badge: boolean;
  percentage: boolean;
}

/** Reads which overlay mechanisms the compiled adapters can render. */
export async function overlaySupport(): Promise<OverlaySupport> {
  const result = await invoke<unknown>('overlay_support');
  if (typeof result !== 'object' || result === null || Array.isArray(result)) {
    throw new Error('invalid overlay support payload');
  }
  const { available, badge, percentage } = result as Record<string, unknown>;
  if (
    typeof available !== 'boolean' ||
    typeof badge !== 'boolean' ||
    typeof percentage !== 'boolean'
  ) {
    throw new Error('invalid overlay support payload');
  }
  return { available, badge, percentage };
}
