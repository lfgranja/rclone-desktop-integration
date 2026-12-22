/**
 * IPC client for remote operations (spec 020).
 *
 * The app drives rclone through the RC API and shows the result: it never
 * implements its own sync engine. Payloads are untrusted and validated.
 */

import { invoke } from '@tauri-apps/api/core';

/** One entry of a remote directory. */
export interface RemoteEntry {
  path: string;
  name: string;
  size: number;
  isDir: boolean;
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

function nonNegativeInteger(value: unknown): number {
  if (typeof value !== 'number' || !Number.isSafeInteger(value) || value < 0) {
    throw new Error('invalid remote entry payload');
  }
  return value;
}

/** Validates the directory listing returned by the bridge. */
export function validateRemoteEntries(payload: unknown): RemoteEntry[] {
  if (!Array.isArray(payload)) throw new Error('invalid remote entry payload');
  return payload.map((entry: unknown) => {
    if (!isRecord(entry)) throw new Error('invalid remote entry payload');
    if (
      typeof entry.path !== 'string' ||
      typeof entry.name !== 'string' ||
      typeof entry.isDir !== 'boolean'
    ) {
      throw new Error('invalid remote entry payload');
    }
    return {
      path: entry.path,
      name: entry.name,
      size: nonNegativeInteger(entry.size),
      isDir: entry.isDir,
    };
  });
}

/** Lists one directory of a remote. */
export async function listRemoteEntries(remote: string, path: string): Promise<RemoteEntry[]> {
  const result: unknown = await invoke('list_remote_entries', { remote, path });
  return validateRemoteEntries(result);
}

/** Creates a directory on a remote. */
export async function remoteMkdir(remote: string, path: string): Promise<void> {
  await invoke('remote_mkdir', { remote, path });
}

/** Moves one item inside a remote (confirm in the UI first). */
export async function remoteMove(remote: string, src: string, dst: string): Promise<void> {
  await invoke('remote_move', { remote, src, dst });
}

/** Deletes one item of a remote (confirm in the UI first). */
export async function remoteDelete(remote: string, path: string): Promise<void> {
  await invoke('remote_delete', { remote, path });
}

/** Starts an asynchronous copy between two remote paths. */
export async function remoteCopy(
  remote: string,
  src: string,
  dstRemote: string,
  dst: string,
): Promise<void> {
  await invoke('remote_copy', { remote, src, dstRemote, dst });
}
