/**
 * IPC client for the file-maintenance tools (spec 021).
 *
 * Read-only reports plus the revocation of a public link; payloads are
 * untrusted and validated before they reach the store.
 */

import { invoke } from '@tauri-apps/api/core';

/** Report of a source/destination verification. */
export interface CheckReport {
  hashType: string;
  success: boolean;
  status: string;
  differ: string[];
  missingOnSrc: string[];
  missingOnDst: string[];
  errors: string[];
}

/** One hash line. */
export interface HashLine {
  hash: string;
  path: string;
}

/** Totals of one path. */
export interface PathMeasure {
  count: number;
  bytes: number;
  sizeless: number;
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

function stringList(value: unknown): string[] {
  if (!Array.isArray(value) || value.some((entry) => typeof entry !== 'string')) {
    throw new Error('invalid file tools payload');
  }
  return value;
}

function nonNegativeInteger(value: unknown): number {
  if (typeof value !== 'number' || !Number.isSafeInteger(value) || value < 0) {
    throw new Error('invalid file tools payload');
  }
  return value;
}

/** Validates the check report returned by the bridge. */
export function validateCheckReport(payload: unknown): CheckReport {
  if (!isRecord(payload)) throw new Error('invalid file tools payload');
  if (
    typeof payload.hashType !== 'string' ||
    typeof payload.success !== 'boolean' ||
    typeof payload.status !== 'string'
  ) {
    throw new Error('invalid file tools payload');
  }
  return {
    hashType: payload.hashType,
    success: payload.success,
    status: payload.status,
    differ: stringList(payload.differ),
    missingOnSrc: stringList(payload.missingOnSrc),
    missingOnDst: stringList(payload.missingOnDst),
    errors: stringList(payload.errors),
  };
}

/** Validates the hash lines returned by the bridge. */
export function validateHashLines(payload: unknown): HashLine[] {
  if (!Array.isArray(payload)) throw new Error('invalid file tools payload');
  return payload.map((line: unknown) => {
    if (!isRecord(line) || typeof line.hash !== 'string' || typeof line.path !== 'string') {
      throw new Error('invalid file tools payload');
    }
    return { hash: line.hash, path: line.path };
  });
}

/** Validates the measure returned by the bridge. */
export function validatePathMeasure(payload: unknown): PathMeasure {
  if (!isRecord(payload)) throw new Error('invalid file tools payload');
  return {
    count: nonNegativeInteger(payload.count),
    bytes: nonNegativeInteger(payload.bytes),
    sizeless: nonNegativeInteger(payload.sizeless),
  };
}

/** Verifies a source path against a destination path. */
export async function verifyRemotePaths(
  remote: string,
  src: string,
  dstRemote: string,
  dst: string,
): Promise<CheckReport> {
  const result: unknown = await invoke('verify_remote_paths', { remote, src, dstRemote, dst });
  return validateCheckReport(result);
}

/** Hashes one path with an announced hash type. */
export async function hashRemotePath(
  remote: string,
  path: string,
  hashType: string,
): Promise<HashLine[]> {
  const result: unknown = await invoke('hash_remote_path', { remote, path, hashType });
  return validateHashLines(result);
}

/** Measures one path. */
export async function measureRemotePath(remote: string, path: string): Promise<PathMeasure> {
  const result: unknown = await invoke('measure_remote_path', { remote, path });
  return validatePathMeasure(result);
}

/** Revokes the public link of one item. */
export async function revokePublicLink(remote: string, path: string): Promise<void> {
  await invoke('revoke_public_link', { remote, path });
}
