import { describe, expect, it } from 'vitest';

import { ERROR_ACTION_CODES } from '../../api/setup';
import { ACTION_ERROR_TEXT } from '../guidance';

describe('setup error guidance', () => {
  it('has non-empty text for every closed error code and no extra entry', () => {
    expect(Object.keys(ACTION_ERROR_TEXT).sort()).toEqual([...ERROR_ACTION_CODES].sort());
    for (const text of Object.values(ACTION_ERROR_TEXT)) {
      expect(text.trim()).not.toBe('');
    }
  });

  it('names the manual command for the systemd dead end (no silent failure)', () => {
    expect(ACTION_ERROR_TEXT.systemd_unavailable).toContain('comando manual');
  });
});
