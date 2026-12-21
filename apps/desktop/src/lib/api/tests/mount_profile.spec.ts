import { describe, expect, it } from 'vitest';

import { validateMountProfile, validateReconcileOutcomes } from '../mount_profile';

describe('validateMountProfile', () => {
  it('accepts a well-formed payload', () => {
    const payload = [{ remote: 'demo', desired: true, updatedAt: 3 }];
    expect(validateMountProfile(payload)).toEqual(payload);
  });

  it('rejects non-arrays and malformed entries', () => {
    expect(() => validateMountProfile({})).toThrow();
    expect(() => validateMountProfile([{ remote: 3, desired: true, updatedAt: 1 }])).toThrow();
    expect(() => validateMountProfile([{ remote: 'a', desired: 'yes', updatedAt: 1 }])).toThrow();
    expect(() => validateMountProfile([{ remote: 'a', desired: true, updatedAt: -1 }])).toThrow();
  });
});

describe('validateReconcileOutcomes', () => {
  it('accepts known and unknown outcome labels as strings', () => {
    const payload = [
      { remote: 'a', outcome: 'mounted' },
      { remote: 'b', outcome: 'orphan' },
    ];
    expect(validateReconcileOutcomes(payload)).toEqual(payload);
  });

  it('rejects malformed entries', () => {
    expect(() => validateReconcileOutcomes([{ remote: 'a' }])).toThrow();
    expect(() => validateReconcileOutcomes('mounted')).toThrow();
  });
});
