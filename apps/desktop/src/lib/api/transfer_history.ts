/**
 * IPC client for the transfer history and daemon-wide actions (spec 016).
 *
 * Payloads crossing the Tauri boundary are untrusted: every field is checked
 * before it reaches the store, and nothing is invented when a field is absent.
 */

import { invoke } from '@tauri-apps/api/core';

/** One completed transfer reported by the daemon. */
export interface TransferredItem {
  name: string;
  size: number;
  bytes: number;
  error: string;
  what: string;
  group: string;
  srcFs: string | null;
  dstFs: string | null;
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

function nonNegativeInteger(value: unknown): number {
  if (typeof value !== 'number' || !Number.isSafeInteger(value) || value < 0) {
    throw new Error('invalid transfer history payload');
  }
  return value;
}

function optionalString(value: unknown): string | null {
  if (value === null || value === undefined) return null;
  if (typeof value !== 'string') throw new Error('invalid transfer history payload');
  return value;
}

/** Validates the history payload returned by the bridge. */
export function validateTransferHistory(payload: unknown): TransferredItem[] {
  if (!isRecord(payload) || !Array.isArray(payload.items)) {
    throw new Error('invalid transfer history payload');
  }
  return payload.items.map((item: unknown) => {
    if (!isRecord(item)) throw new Error('invalid transfer history payload');
    if (
      typeof item.name !== 'string' ||
      typeof item.error !== 'string' ||
      typeof item.what !== 'string' ||
      typeof item.group !== 'string'
    ) {
      throw new Error('invalid transfer history payload');
    }
    return {
      name: item.name,
      size: nonNegativeInteger(item.size),
      bytes: nonNegativeInteger(item.bytes),
      error: item.error,
      what: item.what,
      group: item.group,
      srcFs: optionalString(item.srcFs),
      dstFs: optionalString(item.dstFs),
    };
  });
}

/** Reads the completed transfers from the daemon. */
export async function queryTransferHistory(): Promise<TransferredItem[]> {
  const result: unknown = await invoke('query_transfer_history');
  return validateTransferHistory(result);
}

/** Zeroes the daemon's transfer counters (confirm before calling). */
export async function resetTransferStats(): Promise<void> {
  await invoke('reset_transfer_stats');
}

/** Unmounts every mount of the daemon (confirm before calling). */
export async function unmountAllRemotes(): Promise<void> {
  await invoke('unmount_all_remotes');
}
