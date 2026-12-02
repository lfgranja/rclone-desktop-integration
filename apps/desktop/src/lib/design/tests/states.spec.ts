import { describe, expect, it } from 'vitest';

import { STATE_META, STATE_ORDER, stateMeta } from '../states';

const CANONICAL = [
  'LocalAvailable',
  'RemoteOnly',
  'Partial',
  'PendingUpload',
  'Uploading',
  'Error',
  'Unavailable',
  'Disconnected',
  'CacheRestarting',
  'Unmanaged',
] as const;

describe('canonical state metadata', () => {
  it('covers every canonical state exactly once', () => {
    expect([...STATE_ORDER].sort()).toEqual([...CANONICAL].sort());
    expect(Object.keys(STATE_META).sort()).toEqual([...CANONICAL].sort());
  });

  it('keeps stable labels and a non-empty tone/icon/title for each state', () => {
    for (const state of CANONICAL) {
      const meta = stateMeta(state);
      expect(meta.label).toBe(state);
      expect(meta.title.length).toBeGreaterThan(0);
      expect(meta.description.length).toBeGreaterThan(0);
      expect(meta.icon.length).toBeGreaterThan(0);
      expect(meta.tone.length).toBeGreaterThan(0);
    }
  });

  it('maps upload progress states to their semantic tones', () => {
    expect(STATE_META.Uploading.tone).toBe('brand');
    expect(STATE_META.PendingUpload.tone).toBe('accent');
    expect(STATE_META.Error.tone).toBe('danger');
    expect(STATE_META.LocalAvailable.tone).toBe('success');
  });
});
