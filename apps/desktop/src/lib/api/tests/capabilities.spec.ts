import { describe, expect, it } from 'vitest';

import { validateCapabilities, validateRemoteFeatures } from '../capabilities';

describe('validateCapabilities', () => {
  it('accepts a well-formed payload', () => {
    expect(validateCapabilities({ methods: ['core/transferred'] })).toEqual({
      methods: ['core/transferred'],
    });
  });

  it('rejects non-objects and non-string entries', () => {
    expect(() => validateCapabilities(null)).toThrow();
    expect(() => validateCapabilities({})).toThrow();
    expect(() => validateCapabilities({ methods: [1] })).toThrow();
  });
});

describe('validateRemoteFeatures', () => {
  it('accepts a well-formed payload', () => {
    expect(
      validateRemoteFeatures({ name: 'local', features: ['Move'], hashes: ['md5'] }),
    ).toEqual({ name: 'local', features: ['Move'], hashes: ['md5'] });
  });

  it('rejects malformed entries', () => {
    expect(() => validateRemoteFeatures({ name: 3, features: [], hashes: [] })).toThrow();
    expect(() => validateRemoteFeatures({ name: 'x', features: 'y', hashes: [] })).toThrow();
  });
});
