/**
 * IPC client for the daemon bandwidth limit (spec 022).
 *
 * The limit is global to the daemon and runtime-only: it resets when the
 * daemon restarts, and nothing is persisted by the app.
 */

import { invoke } from '@tauri-apps/api/core';

/** Bandwidth limit state reported by the daemon. */
export interface BandwidthState {
  /** Canonical textual rate (`off`, `1Mi`, `1Mi:2Mi`). */
  rate: string;
  /** Overall bytes/s, `-1` when unlimited. */
  bytesPerSecond: number;
  /** Upload bytes/s, `-1` when unlimited. */
  tx: number;
  /** Download bytes/s, `-1` when unlimited. */
  rx: number;
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

function integer(value: unknown): number {
  // The daemon uses -1 for "unlimited"; anything below that is a bad payload.
  if (typeof value !== 'number' || !Number.isSafeInteger(value) || value < -1) {
    throw new Error('invalid bandwidth payload');
  }
  return value;
}

/** Validates the bandwidth payload returned by the bridge. */
export function validateBandwidthState(payload: unknown): BandwidthState {
  if (!isRecord(payload) || typeof payload.rate !== 'string') {
    throw new Error('invalid bandwidth payload');
  }
  return {
    rate: payload.rate,
    bytesPerSecond: integer(payload.bytesPerSecond),
    tx: integer(payload.tx),
    rx: integer(payload.rx),
  };
}

/** Reads the daemon bandwidth limit. */
export async function queryBandwidth(): Promise<BandwidthState> {
  const result: unknown = await invoke('query_bandwidth');
  return validateBandwidthState(result);
}

/** Applies a bandwidth limit; the daemon returns the canonical state. */
export async function setBandwidth(rate: string): Promise<BandwidthState> {
  const result: unknown = await invoke('set_bandwidth', { rate });
  return validateBandwidthState(result);
}
