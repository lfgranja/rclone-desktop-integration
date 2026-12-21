import { describe, expect, it } from 'vitest';

import { validateTransferHistory } from '../transfer_history';

const item = {
  name: 'a.bin',
  size: 6,
  bytes: 6,
  error: '',
  what: 'transferring',
  group: 'job/1',
  srcFs: null,
  dstFs: null,
};

describe('validateTransferHistory', () => {
  it('accepts a well-formed payload', () => {
    expect(validateTransferHistory({ items: [item] })).toEqual([item]);
  });

  it('rejects a payload without the items array', () => {
    expect(() => validateTransferHistory({})).toThrow();
    expect(() => validateTransferHistory([])).toThrow();
  });

  it('rejects negative or unsafe numbers and malformed fields', () => {
    expect(() => validateTransferHistory({ items: [{ ...item, bytes: -1 }] })).toThrow();
    expect(() =>
      validateTransferHistory({ items: [{ ...item, size: Number.MAX_SAFE_INTEGER + 1 }] }),
    ).toThrow();
    expect(() => validateTransferHistory({ items: [{ ...item, name: 3 }] })).toThrow();
    expect(() => validateTransferHistory({ items: [{ ...item, srcFs: 3 }] })).toThrow();
  });
});
