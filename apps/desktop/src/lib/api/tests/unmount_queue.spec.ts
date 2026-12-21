import { describe, expect, it } from 'vitest';

import { validateUnmountQueue } from '../unmount_queue';

const item = { id: 1, name: 'a.txt', size: 6, tries: 0, uploading: false };
const entry = {
  fs: 'demo:',
  mountPoint: '/mnt/rclone/demo',
  observable: true,
  itemCount: 1,
  totalBytes: 6,
  items: [item],
};

describe('validateUnmountQueue', () => {
  it('accepts a well-formed payload', () => {
    expect(validateUnmountQueue([entry])).toEqual([entry]);
  });

  it('rejects non-arrays', () => {
    expect(() => validateUnmountQueue({})).toThrow();
    expect(() => validateUnmountQueue(null)).toThrow();
  });

  it('rejects aggregates that disagree with the items', () => {
    expect(() => validateUnmountQueue([{ ...entry, itemCount: 0 }])).toThrow();
    expect(() => validateUnmountQueue([{ ...entry, totalBytes: 5 }])).toThrow();
  });

  it('rejects negative or unsafe numbers', () => {
    expect(() => validateUnmountQueue([{ ...entry, totalBytes: -1 }])).toThrow();
    const unsafe = Number.MAX_SAFE_INTEGER + 1;
    expect(() =>
      validateUnmountQueue([
        { ...entry, items: [{ ...item, size: unsafe }], totalBytes: unsafe },
      ]),
    ).toThrow();
  });

  it('rejects malformed items and missing strings', () => {
    expect(() => validateUnmountQueue([{ ...entry, items: [{ ...item, id: -1 }] }])).toThrow();
    expect(() => validateUnmountQueue([{ ...entry, fs: 3 }])).toThrow();
  });
});
