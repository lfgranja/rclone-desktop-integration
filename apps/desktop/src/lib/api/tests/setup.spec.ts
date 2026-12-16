import { describe, expect, it, vi } from 'vitest';

const invoke = vi.hoisted(() => vi.fn());
vi.mock('@tauri-apps/api/core', () => ({ invoke }));

import { fetchSetupDiagnostics, validateSetupDiagnostics } from '../setup';
import { mockSetupDiagnostics } from '../../stores/setup.svelte';

describe('setup diagnostics api', () => {
  it('invokes setup_diagnostics and validates the payload', async () => {
    const payload = mockSetupDiagnostics(false);
    invoke.mockResolvedValueOnce(payload);

    await expect(fetchSetupDiagnostics()).resolves.toEqual(payload);
    expect(invoke).toHaveBeenCalledWith('setup_diagnostics');
  });

  it('rejects malformed payloads instead of rendering them', () => {
    const good = mockSetupDiagnostics(true);
    const malformed: unknown[] = [
      null,
      'x',
      [],
      { ...good, ready: 'yes' },
      { ...good, family: 'arch' },
      { ...good, checks: good.checks.slice(0, 4) },
      {
        ...good,
        checks: good.checks.map((check, index) =>
          index === 0 ? { id: 'unknown_check', status: 'ok' } : check,
        ),
      },
      {
        ...good,
        checks: good.checks.map((check, index) =>
          index === 2 ? { id: 'credential_file', status: 'whatever_secret' } : check,
        ),
      },
      {
        ...good,
        checks: good.checks.map((check, index) =>
          index === 1 ? { id: 'rclone_binary', status: 'ok' } : check,
        ),
      },
    ];
    for (const payload of malformed) {
      expect(() => validateSetupDiagnostics(payload)).toThrow('invalid setup diagnostics payload');
    }
  });

  it('rejects prototype-chain ids and ready mismatches as invalid payloads', () => {
    const good = mockSetupDiagnostics(true);
    const protoId = {
      ...good,
      checks: good.checks.map((check, index) =>
        index === 0 ? { id: '__proto__', status: 'ok' } : check,
      ),
    };
    expect(() => validateSetupDiagnostics(protoId)).toThrow('invalid setup diagnostics payload');

    const readyMismatch = { ...mockSetupDiagnostics(false), ready: true };
    expect(() => validateSetupDiagnostics(readyMismatch)).toThrow(
      'invalid setup diagnostics payload',
    );
  });

  it('accepts the ready payload shape produced by the bridge contract', () => {
    expect(validateSetupDiagnostics(mockSetupDiagnostics(true)).ready).toBe(true);
    expect(validateSetupDiagnostics(mockSetupDiagnostics(false)).ready).toBe(false);
  });
});
