/**
 * IPC client for the mount intent profile (spec 017).
 *
 * The profile is app-local intent; rclone remains the operational truth. Every
 * payload crossing the Tauri boundary is validated before it reaches the store.
 */

import { invoke } from '@tauri-apps/api/core';

/** One stored mount intent. */
export interface MountIntent {
  remote: string;
  desired: boolean;
  updatedAt: number;
}

/** Outcome of one reconciliation attempt. */
export interface ReconcileOutcome {
  remote: string;
  outcome: 'mounted' | 'failed' | 'orphan' | string;
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

function nonNegativeInteger(value: unknown): number {
  if (typeof value !== 'number' || !Number.isSafeInteger(value) || value < 0) {
    throw new Error('invalid mount profile payload');
  }
  return value;
}

/** Validates the intent payload returned by the bridge. */
export function validateMountProfile(payload: unknown): MountIntent[] {
  if (!Array.isArray(payload)) throw new Error('invalid mount profile payload');
  return payload.map((entry: unknown) => {
    if (!isRecord(entry)) throw new Error('invalid mount profile payload');
    if (typeof entry.remote !== 'string' || typeof entry.desired !== 'boolean') {
      throw new Error('invalid mount profile payload');
    }
    return {
      remote: entry.remote,
      desired: entry.desired,
      updatedAt: nonNegativeInteger(entry.updatedAt),
    };
  });
}

/** Validates the reconciliation payload returned by the bridge. */
export function validateReconcileOutcomes(payload: unknown): ReconcileOutcome[] {
  if (!Array.isArray(payload)) throw new Error('invalid mount profile payload');
  return payload.map((entry: unknown) => {
    if (!isRecord(entry)) throw new Error('invalid mount profile payload');
    if (typeof entry.remote !== 'string' || typeof entry.outcome !== 'string') {
      throw new Error('invalid mount profile payload');
    }
    return { remote: entry.remote, outcome: entry.outcome };
  });
}

/** Reads the stored intents. */
export async function mountProfileGet(): Promise<MountIntent[]> {
  const result: unknown = await invoke('mount_profile_get');
  return validateMountProfile(result);
}

/** Records one intent (on mount or unmount through the app). */
export async function mountIntentSet(remote: string, desired: boolean): Promise<void> {
  await invoke('mount_intent_set', { remote, desired });
}

/** Restores the desired mounts once per session. */
export async function mountReconcile(): Promise<ReconcileOutcome[]> {
  const result: unknown = await invoke('mount_reconcile');
  return validateReconcileOutcomes(result);
}
