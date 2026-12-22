import { describe, expect, it } from 'vitest';

import { validateBandwidthState } from '../bwlimit';

describe('validateBandwidthState', () => {
  it('accepts the daemon shape including -1 as unlimited', () => {
    const payload = { rate: 'off', bytesPerSecond: -1, tx: -1, rx: -1 };
    expect(validateBandwidthState(payload)).toEqual(payload);
  });

  it('rejects missing, mistyped or out-of-range fields', () => {
    expect(() => validateBandwidthState({ rate: 'off' })).toThrow();
    expect(() =>
      validateBandwidthState({ rate: 1, bytesPerSecond: 1, tx: 1, rx: 1 }),
    ).toThrow();
    expect(() =>
      validateBandwidthState({ rate: 'off', bytesPerSecond: -2, tx: -1, rx: -1 }),
    ).toThrow();
  });
});
