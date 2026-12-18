import { describe, expect, it } from 'vitest';

import { WIZARD_ERROR_CODES } from '../../api/remotes';
import { OAUTH_ERROR_TEXT, oauthErrorText } from '../oauth_guidance';

describe('OAuth wizard error guidance', () => {
  it('has non-empty text for every closed failure code and no extra entry', () => {
    expect(Object.keys(OAUTH_ERROR_TEXT).sort()).toEqual([...WIZARD_ERROR_CODES].sort());
    for (const text of Object.values(OAUTH_ERROR_TEXT)) {
      expect(text.trim()).not.toBe('');
    }
  });

  it('names the port dead end and the manual fallback', () => {
    expect(OAUTH_ERROR_TEXT.oauth_port_unavailable).toContain('53682');
    expect(OAUTH_ERROR_TEXT.oauth_port_unavailable).toContain('fallback manual');
    expect(OAUTH_ERROR_TEXT.unsupported_step).toContain('fallback manual');
  });

  it('guides the open-URL action codes too', () => {
    expect(oauthErrorText('open_failed')).toContain('copie a URL');
    expect(oauthErrorText('invalid_url')).toContain('inválida');
    expect(oauthErrorText('unmapped_code')).toBe('unmapped_code');
  });
});
