/**
 * IPC client for the unmount queue (spec 015).
 *
 * Payloads crossing the Tauri boundary are untrusted: every field is checked
 * before it reaches the store, and nothing is invented when a field is absent.
 */

import { invoke } from '@tauri-apps/api/core';

/** One pending upload of a mount. */
export interface UnmountQueueItem {
  id: number;
  name: string;
  size: number;
  tries: number;
  uploading: boolean;
}

/** Pending uploads of one mount. */
export interface UnmountQueueEntry {
  fs: string;
  mountPoint: string;
  /** False when the daemon queue could not be read for this mount. */
  observable: boolean;
  itemCount: number;
  totalBytes: number;
  items: UnmountQueueItem[];
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

function nonNegativeInteger(value: unknown, message: string): number {
  if (typeof value !== 'number' || !Number.isSafeInteger(value) || value < 0) {
    throw new Error(message);
  }
  return value;
}

function validateItem(value: unknown): UnmountQueueItem {
  if (!isRecord(value)) throw new Error('invalid unmount queue payload');
  if (typeof value.name !== 'string') throw new Error('invalid unmount queue payload');
  if (typeof value.uploading !== 'boolean') throw new Error('invalid unmount queue payload');
  return {
    id: nonNegativeInteger(value.id, 'invalid unmount queue payload'),
    name: value.name,
    size: nonNegativeInteger(value.size, 'invalid unmount queue payload'),
    tries: nonNegativeInteger(value.tries, 'invalid unmount queue payload'),
    uploading: value.uploading,
  };
}

/** Validates the per-mount queue payload returned by the bridge. */
export function validateUnmountQueue(payload: unknown): UnmountQueueEntry[] {
  if (!Array.isArray(payload)) throw new Error('invalid unmount queue payload');
  return payload.map((entry: unknown) => {
    if (!isRecord(entry)) throw new Error('invalid unmount queue payload');
    if (typeof entry.fs !== 'string' || typeof entry.mountPoint !== 'string') {
      throw new Error('invalid unmount queue payload');
    }
    if (typeof entry.observable !== 'boolean') throw new Error('invalid unmount queue payload');
    if (!Array.isArray(entry.items)) throw new Error('invalid unmount queue payload');
    const items = entry.items.map(validateItem);
    const itemCount = nonNegativeInteger(entry.itemCount, 'invalid unmount queue payload');
    const totalBytes = nonNegativeInteger(entry.totalBytes, 'invalid unmount queue payload');
    // The aggregates gate the warning: never trust them over the items.
    if (itemCount !== items.length) throw new Error('invalid unmount queue payload');
    if (totalBytes !== items.reduce((total, item) => total + item.size, 0)) {
      throw new Error('invalid unmount queue payload');
    }
    return {
      fs: entry.fs,
      mountPoint: entry.mountPoint,
      observable: entry.observable,
      itemCount,
      totalBytes,
      items,
    };
  });
}

/** Reads the pending uploads, optionally for one remote only. */
export async function queryUnmountQueue(name?: string): Promise<UnmountQueueEntry[]> {
  const result: unknown = await invoke('query_unmount_queue', { name: name ?? null });
  return validateUnmountQueue(result);
}

/** Asks the daemon to expire one queued upload now (best effort). */
export async function bringUploadExpiryForward(id: number): Promise<void> {
  await invoke('bring_upload_expiry_forward', { id });
}
