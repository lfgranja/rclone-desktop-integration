import { invoke } from '@tauri-apps/api/core';

/** Cache counters for one mount (spec 013); absent fields stay absent. */
export interface VfsCacheStats {
  cacheMode: string;
  diskCachePath?: string;
  /** Cleaner estimate, never an exact accounting. */
  bytesUsed?: number;
  maxSize?: number;
  files?: number;
  erroredFiles?: number;
  uploadsQueued?: number;
  uploadsInProgress?: number;
  metadataDirs?: number;
  metadataFiles?: number;
  outOfSpace?: boolean;
}

/**
 * Honest cache verdict: numbers exist only for `active`. `off` means the
 * cache is disabled, `ambiguous` means several VFS instances share the fs,
 * `unavailable` means nothing could be read.
 */
export type VfsCacheState =
  | { kind: 'off' }
  | ({ kind: 'active' } & VfsCacheStats)
  | { kind: 'ambiguous' }
  | { kind: 'unavailable' };

/** What may be said about the cache directory's disk (spec 013). */
export type DiskState =
  | { kind: 'notCached' }
  | { kind: 'measured'; free: number; available: number; total: number }
  | { kind: 'unavailable' };

/** Probe verdict for one mount (spec 024); absent when it was not probed. */
export type VfsLiveness =
  | 'responsive'
  | 'slow'
  | 'unresponsive'
  | 'disconnected'
  | 'staleAfterResume';

/** One mount's read-only health snapshot. */
export interface VfsHealth {
  fs: string;
  mountPoint: string;
  cache: VfsCacheState;
  disk: DiskState;
  liveness?: VfsLiveness;
}

const CACHE_KINDS = new Set(['off', 'active', 'ambiguous', 'unavailable']);
const DISK_KINDS = new Set(['notCached', 'measured', 'unavailable']);
const LIVENESS_KINDS = new Set([
  'responsive',
  'slow',
  'unresponsive',
  'disconnected',
  'staleAfterResume',
]);
const STAT_NUMBERS = [
  'bytesUsed',
  'maxSize',
  'files',
  'erroredFiles',
  'uploadsQueued',
  'uploadsInProgress',
  'metadataDirs',
  'metadataFiles',
] as const;

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

function nonNegativeInteger(value: unknown, label: string): number {
  if (typeof value !== 'number' || !Number.isFinite(value) || value < 0 || !Number.isInteger(value)) {
    throw new Error(label);
  }
  return value;
}

function optionalNonNegativeInteger(
  record: Record<string, unknown>,
  key: string,
): number | undefined {
  const value = record[key];
  if (value === undefined) return undefined;
  return nonNegativeInteger(value, 'invalid vfs health payload');
}

function validateCache(value: unknown): VfsCacheState {
  if (!isRecord(value)) throw new Error('invalid vfs health payload');
  const kind = value.kind;
  if (typeof kind !== 'string' || !CACHE_KINDS.has(kind)) {
    throw new Error('invalid vfs health payload');
  }
  if (kind !== 'active') {
    // Honesty rule: a non-active verdict must not smuggle numbers through.
    if (STAT_NUMBERS.some((key) => value[key] !== undefined)) {
      throw new Error('invalid vfs health payload');
    }
    return { kind } as VfsCacheState;
  }
  if (typeof value.cacheMode !== 'string') throw new Error('invalid vfs health payload');
  const stats: VfsCacheStats = { cacheMode: value.cacheMode };
  if (value.diskCachePath !== undefined) {
    if (typeof value.diskCachePath !== 'string') throw new Error('invalid vfs health payload');
    stats.diskCachePath = value.diskCachePath;
  }
  for (const key of STAT_NUMBERS) {
    const measure = optionalNonNegativeInteger(value, key);
    if (measure !== undefined) stats[key] = measure;
  }
  if (value.outOfSpace !== undefined) {
    if (typeof value.outOfSpace !== 'boolean') throw new Error('invalid vfs health payload');
    stats.outOfSpace = value.outOfSpace;
  }
  return { kind: 'active', ...stats };
}

function validateDisk(value: unknown): DiskState {
  if (!isRecord(value)) throw new Error('invalid vfs health payload');
  const kind = value.kind;
  if (typeof kind !== 'string' || !DISK_KINDS.has(kind)) {
    throw new Error('invalid vfs health payload');
  }
  if (kind !== 'measured') return { kind } as DiskState;
  return {
    kind: 'measured',
    free: nonNegativeInteger(value.free, 'invalid vfs health payload'),
    available: nonNegativeInteger(value.available, 'invalid vfs health payload'),
    total: nonNegativeInteger(value.total, 'invalid vfs health payload'),
  };
}

/** Validates one untrusted IPC entry before it reaches the panel. */
export function validateVfsHealth(value: unknown): VfsHealth {
  if (!isRecord(value)) throw new Error('invalid vfs health payload');
  if (typeof value.fs !== 'string' || typeof value.mountPoint !== 'string') {
    throw new Error('invalid vfs health payload');
  }
  const cache = validateCache(value.cache);
  const disk = validateDisk(value.disk);
  // Cross-field honesty: the backend never produces these combinations, so
  // an untrusted payload carrying them is rejected rather than presented.
  if (cache.kind === 'active' && cache.cacheMode === 'off') {
    throw new Error('invalid vfs health payload');
  }
  if (disk.kind === 'measured') {
    if (cache.kind !== 'active' || cache.diskCachePath === undefined) {
      throw new Error('invalid vfs health payload');
    }
  }
  let liveness: VfsLiveness | undefined;
  if (value.liveness !== undefined && value.liveness !== null) {
    if (typeof value.liveness !== 'string' || !LIVENESS_KINDS.has(value.liveness)) {
      throw new Error('invalid vfs health payload');
    }
    liveness = value.liveness as VfsLiveness;
  }
  return {
    fs: value.fs,
    mountPoint: value.mountPoint,
    cache,
    disk,
    ...(liveness === undefined ? {} : { liveness }),
  };
}

/** Queries the read-only VFS health of every mount. */
export async function queryVfsHealth(): Promise<VfsHealth[]> {
  const result: unknown = await invoke('query_vfs_health');
  if (!Array.isArray(result)) throw new Error('invalid vfs health payload');
  return result.map(validateVfsHealth);
}
