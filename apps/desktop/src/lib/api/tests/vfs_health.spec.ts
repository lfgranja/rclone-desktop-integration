import { describe, expect, it } from 'vitest';
import { validateVfsHealth } from '../vfs_health';

const ACTIVE = {
  fs: 'gdrive:',
  mountPoint: '/mnt/g',
  cache: {
    kind: 'active',
    cacheMode: 'writes',
    diskCachePath: '/home/u/.cache/rclone/vfs/gdrive',
    bytesUsed: 2048,
    maxSize: 4096,
    files: 3,
    erroredFiles: 1,
    uploadsQueued: 2,
    uploadsInProgress: 1,
    metadataDirs: 4,
    metadataFiles: 5,
    outOfSpace: false,
  },
  disk: { kind: 'measured', free: 100, available: 90, total: 200 },
};

describe('validateVfsHealth', () => {
  it('accepts a complete active entry', () => {
    expect(validateVfsHealth(ACTIVE)).toEqual(ACTIVE);
  });

  it('accepts an off entry without numbers', () => {
    const off = {
      fs: 'gdrive:',
      mountPoint: '/mnt/g',
      cache: { kind: 'off' },
      disk: { kind: 'notCached' },
    };
    expect(validateVfsHealth(off)).toEqual(off);
  });

  it('accepts a known liveness verdict and drops a null one', () => {
    const withLiveness = { ...ACTIVE, liveness: 'slow' };
    expect(validateVfsHealth(withLiveness)).toEqual(withLiveness);
    expect(validateVfsHealth({ ...ACTIVE, liveness: null })).toEqual(ACTIVE);
  });

  it('rejects an unknown liveness verdict', () => {
    expect(() => validateVfsHealth({ ...ACTIVE, liveness: 'zombie' })).toThrow();
  });

  it('rejects a non-active verdict smuggling numbers', () => {
    expect(() =>
      validateVfsHealth({ ...ACTIVE, cache: { kind: 'ambiguous', bytesUsed: 1 } }),
    ).toThrow('invalid vfs health payload');
  });

  it('rejects contradictory cross-field combinations', () => {
    // An active cache can never be in off mode...
    expect(() =>
      validateVfsHealth({ ...ACTIVE, cache: { ...ACTIVE.cache, cacheMode: 'off' } }),
    ).toThrow('invalid vfs health payload');
    // ...and a measured disk only exists for an active cache with a path.
    expect(() =>
      validateVfsHealth({
        ...ACTIVE,
        cache: { kind: 'off' },
        disk: { kind: 'measured', free: 1, available: 2, total: 3 },
      }),
    ).toThrow('invalid vfs health payload');
    expect(() =>
      validateVfsHealth({
        ...ACTIVE,
        cache: { kind: 'active', cacheMode: 'writes' },
      }),
    ).toThrow('invalid vfs health payload');
  });

  it('rejects unknown kinds', () => {
    expect(() => validateVfsHealth({ ...ACTIVE, cache: { kind: 'guessed' } })).toThrow(
      'invalid vfs health payload',
    );
    expect(() => validateVfsHealth({ ...ACTIVE, disk: { kind: 'guessed' } })).toThrow(
      'invalid vfs health payload',
    );
  });

  it('rejects negative and non-integer numbers', () => {
    expect(() =>
      validateVfsHealth({ ...ACTIVE, cache: { ...ACTIVE.cache, bytesUsed: -1 } }),
    ).toThrow('invalid vfs health payload');
    expect(() =>
      validateVfsHealth({ ...ACTIVE, cache: { ...ACTIVE.cache, files: 1.5 } }),
    ).toThrow('invalid vfs health payload');
    expect(() =>
      validateVfsHealth({ ...ACTIVE, disk: { kind: 'measured', free: 1, available: 2 } }),
    ).toThrow('invalid vfs health payload');
  });

  it('rejects a missing identity or a wrong out-of-space type', () => {
    expect(() => validateVfsHealth({ ...ACTIVE, fs: 7 })).toThrow('invalid vfs health payload');
    expect(() =>
      validateVfsHealth({ ...ACTIVE, cache: { ...ACTIVE.cache, outOfSpace: 'yes' } }),
    ).toThrow('invalid vfs health payload');
    expect(() => validateVfsHealth(null)).toThrow('invalid vfs health payload');
  });
});
