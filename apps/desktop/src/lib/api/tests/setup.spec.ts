import { describe, expect, it, vi } from 'vitest';

const invoke = vi.hoisted(() => vi.fn());
vi.mock('@tauri-apps/api/core', () => ({ invoke }));

import {
  fetchSetupDiagnostics,
  runSetupGenerateCredential,
  runSetupProvisionBinary,
  runSetupStartDaemon,
  runSetupStopDaemon,
  validateSetupAction,
  validateSetupDiagnostics,
} from '../setup';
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

describe('setup action api (spec 010)', () => {
  it('accepts closed ok/error codes and rejects mismatches', () => {
    expect(validateSetupAction({ ok: true, code: 'generated' })).toEqual({
      ok: true,
      code: 'generated',
    });
    expect(validateSetupAction({ ok: false, code: 'checksum_mismatch' })).toEqual({
      ok: false,
      code: 'checksum_mismatch',
    });
    const malformed: unknown[] = [
      null,
      [],
      'generated',
      { ok: true, code: 'download_failed' },
      { ok: false, code: 'generated' },
      { ok: true, code: 'whatever_secret' },
      { ok: 'yes', code: 'generated' },
      { ok: true },
      { code: 'generated' },
    ];
    for (const payload of malformed) {
      expect(() => validateSetupAction(payload)).toThrow('invalid setup action payload');
    }
  });

  it('invokes the four setup action commands and validates each reply', async () => {
    invoke.mockResolvedValue({ ok: true, code: 'generated' });
    await expect(runSetupGenerateCredential()).resolves.toEqual({ ok: true, code: 'generated' });
    expect(invoke).toHaveBeenLastCalledWith('setup_generate_credential');

    invoke.mockResolvedValue({ ok: true, code: 'provisioned' });
    await runSetupProvisionBinary();
    expect(invoke).toHaveBeenLastCalledWith('setup_provision_binary');

    invoke.mockResolvedValue({ ok: true, code: 'started' });
    await runSetupStartDaemon();
    expect(invoke).toHaveBeenLastCalledWith('setup_start_daemon');

    invoke.mockResolvedValue({ ok: true, code: 'stopped' });
    await runSetupStopDaemon();
    expect(invoke).toHaveBeenLastCalledWith('setup_stop_daemon');
  });
});
