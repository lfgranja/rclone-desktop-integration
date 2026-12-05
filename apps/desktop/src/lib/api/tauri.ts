import { invoke as tauriInvoke } from '@tauri-apps/api/core';

import { isUsableObservedAt, type PanelState, type PanelStatus, type StatusClient } from '../stores/status.svelte';

type Invoke = (command: string, args: Record<string, unknown>) => Promise<unknown>;

const VALID_STATES: readonly PanelState[] = [
  'LocalAvailable',
  'RemoteOnly',
  'Partial',
  'PendingUpload',
  'Uploading',
  'Error',
  'Unavailable',
  'Disconnected',
  'CacheRestarting',
  'Unmanaged',
];
interface RawStatus {
  path: string;
  state: string;
  percentage?: number;
  stale?: boolean;
  generation: number;
  observed_at?: number;
}

function toStatus(value: unknown): PanelStatus {
  if (typeof value !== 'object' || value === null || Array.isArray(value)) {
    throw new Error('invalid status payload');
  }
  const status = value as RawStatus;
  if (typeof status.path !== 'string') throw new Error('invalid status payload');
  if (!VALID_STATES.includes(status.state as PanelState)) throw new Error('unknown state');
  if (!Number.isInteger(status.generation)) throw new Error('invalid status payload');
  if (status.percentage !== undefined && typeof status.percentage !== 'number') {
    throw new Error('invalid status payload');
  }
  if (status.stale !== undefined && typeof status.stale !== 'boolean') {
    throw new Error('invalid status payload');
  }
  return {
    path: status.path,
    state: status.state as PanelState,
    ...(typeof status.percentage === 'number' ? { percentage: status.percentage } : {}),
    ...(typeof status.stale === 'boolean' ? { stale: status.stale } : {}),
    ...(isUsableObservedAt(status.observed_at) ? { observedAt: status.observed_at } : {}),
    generation: status.generation,
  };
}

/**
 * Discovers the visible top-level entries under the configured mount root.
 * Used only when the user supplied no explicit `paths`; the manual path
 * editor remains the fallback when discovery yields nothing.
 */
export async function discoverPaths(
  invokeFn: Invoke = tauriInvoke as Invoke,
): Promise<string[]> {
  const result = await invokeFn('discover_paths', {});
  if (!Array.isArray(result) || result.some((entry) => typeof entry !== 'string' || entry.length === 0)) {
    throw new Error('invalid discovery payload');
  }
  return [...result];
}

/** Real IPC client; the mock client remains test-only behind `?mock=1`. */
export function createTauriStatusClient(
  invokeFn: Invoke = tauriInvoke as Invoke,
  paths: readonly string[] = [],
): StatusClient {
  return {
    async query(overridePaths: readonly string[] = paths): Promise<PanelStatus[]> {
      const result = await invokeFn('query_status', { paths: [...overridePaths] });
      if (!Array.isArray(result)) throw new Error('invalid status payload');
      return result.map(toStatus);
    },
  };
}
