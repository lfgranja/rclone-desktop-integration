import { describe, expect, it } from 'vitest';

import {
  validateCheckReport,
  validateHashLines,
  validatePathMeasure,
} from '../file_tools';

describe('validateCheckReport (spec 021)', () => {
  const valid = {
    hashType: 'md5',
    success: true,
    status: 'no differences found',
    differ: [],
    missingOnSrc: [],
    missingOnDst: [],
    errors: [],
  };

  it('accepts a well-formed report', () => {
    expect(validateCheckReport(valid)).toEqual(valid);
  });

  it('rejects malformed shapes', () => {
    expect(() => validateCheckReport(null)).toThrow();
    expect(() => validateCheckReport({ ...valid, success: 'yes' })).toThrow();
    expect(() => validateCheckReport({ ...valid, differ: [1] })).toThrow();
    expect(() => validateCheckReport({ ...valid, hashType: 3 })).toThrow();
  });
});

describe('validateHashLines (spec 021)', () => {
  it('accepts well-formed lines', () => {
    const lines = [{ hash: 'abc', path: 'a.txt' }];
    expect(validateHashLines(lines)).toEqual(lines);
  });

  it('rejects malformed entries', () => {
    expect(() => validateHashLines({})).toThrow();
    expect(() => validateHashLines([{ hash: 'abc' }])).toThrow();
    expect(() => validateHashLines([{ hash: 1, path: 'a' }])).toThrow();
  });
});

describe('validatePathMeasure (spec 021)', () => {
  it('accepts zero and positive totals', () => {
    expect(validatePathMeasure({ count: 0, bytes: 0, sizeless: 0 })).toEqual({
      count: 0,
      bytes: 0,
      sizeless: 0,
    });
  });

  it('rejects negative, float or unsafe totals', () => {
    expect(() => validatePathMeasure({ count: -1, bytes: 0, sizeless: 0 })).toThrow();
    expect(() => validatePathMeasure({ count: 1.5, bytes: 0, sizeless: 0 })).toThrow();
    expect(() =>
      validatePathMeasure({ count: 0, bytes: Number.MAX_SAFE_INTEGER + 1, sizeless: 0 }),
    ).toThrow();
  });
});
