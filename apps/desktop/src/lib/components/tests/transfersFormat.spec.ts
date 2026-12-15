import { describe, expect, it } from 'vitest';

import { formatEta } from '../transfersFormat';

describe('formatEta', () => {
  it.each([
    [1, '~1s'],
    [42, '~42s'],
    [59, '~59s'],
    [60, '~1m00'],
    [65, '~1m05'],
    [600, '~10m00'],
    [3599, '~59m59'],
    [3600, '~1h00'],
    [3725, '~1h02'],
    [86399, '~23h59'],
    [86400, '~1d00h'],
    [90061, '~1d01h'],
  ])('formats %ss as %s', (seconds, expected) => {
    expect(formatEta(seconds)).toBe(expected);
  });

  it.each([0, 0.5, 61.9, -5, undefined, Number.NaN, Number.POSITIVE_INFINITY, Number.NEGATIVE_INFINITY])(
    'omits invalid eta %s instead of fabricating a number',
    (seconds) => {
      expect(formatEta(seconds)).toBeNull();
    },
  );
});
