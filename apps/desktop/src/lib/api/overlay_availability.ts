import { invoke } from '@tauri-apps/api/core';

/** One file manager with its overlay availability, as reported by the bridge. */
export interface OverlayHostAvailability {
  host: string;
  name: string;
  availability: string;
  reason?: string;
}

const AVAILABILITIES = new Set([
  'available',
  'needs-host-package',
  'needs-configuration',
  'sandboxed',
  'no-mechanism',
  'not-installed',
]);

/**
 * Reads the per-manager overlay availability through the read-only Tauri
 * bridge. Every field is validated because the payload crosses an IPC
 * boundary; unknown availability values are rejected rather than rendered.
 */
export async function overlayAvailability(): Promise<OverlayHostAvailability[]> {
  const result = await invoke<unknown>('overlay_availability');
  if (!Array.isArray(result)) {
    throw new Error('invalid overlay availability payload');
  }
  const seen = new Set<string>();
  return result.map((item) => {
    if (typeof item !== 'object' || item === null) {
      throw new Error('invalid overlay availability payload');
    }
    const { host, name, availability, reason } = item as Record<string, unknown>;
    if (typeof host !== 'string' || host.length === 0 || seen.has(host)) {
      throw new Error('invalid overlay availability payload');
    }
    seen.add(host);
    if (typeof name !== 'string' || name.length === 0) {
      throw new Error('invalid overlay availability payload');
    }
    if (typeof availability !== 'string' || !AVAILABILITIES.has(availability)) {
      throw new Error('invalid overlay availability payload');
    }
    if (reason !== undefined && typeof reason !== 'string') {
      throw new Error('invalid overlay availability payload');
    }
    return { host, name, availability, reason };
  });
}
