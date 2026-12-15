import { invoke } from '@tauri-apps/api/core';

/** One precondition check of the first-run diagnostics (spec 009). */
export interface SetupCheck {
  id: string;
  status: string;
}

/** Injected diagnostics reader; the Tauri implementation is below. */
export interface SetupClient {
  diagnostics(): Promise<SetupDiagnostics>;
}

/** Sanitized diagnostics payload crossing the IPC boundary (spec 009). */
export interface SetupDiagnostics {
  ready: boolean;
  family: 'fedora' | 'debian' | 'unknown';
  checks: SetupCheck[];
}

const FAMILIES = new Set(['fedora', 'debian', 'unknown']);

const STATUSES_BY_ID: Readonly<Record<string, ReadonlySet<string>>> = {
  rclone_binary: new Set(['ok', 'missing']),
  credential_env: new Set(['ok', 'missing']),
  credential_file: new Set([
    'ok',
    'env_missing',
    'file_missing',
    'unsafe_path',
    'permission_too_open',
    'not_utf8',
    'bad_format',
    'trailing_newline',
  ]),
  endpoint: new Set(['ok', 'invalid']),
  daemon_port: new Set(['accepting', 'refused', 'unknown']),
};

const EXPECTED_IDS = Object.keys(STATUSES_BY_ID);

/**
 * Validates an untrusted diagnostics payload received over IPC. Every
 * check id and status must belong to the closed vocabularies the bridge
 * can emit (spec 009 FR-008); anything else is rejected rather than
 * rendered, so a malformed payload can never masquerade as "ready".
 */
export function validateSetupDiagnostics(value: unknown): SetupDiagnostics {
  if (typeof value !== 'object' || value === null || Array.isArray(value)) {
    throw new Error('invalid setup diagnostics payload');
  }
  const { ready, family, checks } = value as Record<string, unknown>;
  if (typeof ready !== 'boolean') {
    throw new Error('invalid setup diagnostics payload');
  }
  if (typeof family !== 'string' || !FAMILIES.has(family)) {
    throw new Error('invalid setup diagnostics payload');
  }
  if (!Array.isArray(checks) || checks.length !== EXPECTED_IDS.length) {
    throw new Error('invalid setup diagnostics payload');
  }
  const seen = new Set<string>();
  const validated: SetupCheck[] = checks.map((item) => {
    if (typeof item !== 'object' || item === null) {
      throw new Error('invalid setup diagnostics payload');
    }
    const { id, status } = item as Record<string, unknown>;
    // `Object.hasOwn` (not `in`): ids like "__proto__" or "constructor"
    // must reject as invalid payload, never resolve via the prototype
    // chain and crash on a missing Set (ACR PR #596 ADVISORY-2).
    const allowed =
      typeof id === 'string' && Object.hasOwn(STATUSES_BY_ID, id)
        ? STATUSES_BY_ID[id]
        : undefined;
    if (
      typeof id !== 'string' ||
      typeof status !== 'string' ||
      seen.has(id) ||
      allowed === undefined ||
      !allowed.has(status)
    ) {
      throw new Error('invalid setup diagnostics payload');
    }
    seen.add(id);
    return { id, status };
  });
  // Cross-check: `ready` must mirror the two gating checks exactly, so
  // a payload cannot claim ready while the credential/endpoint failed
  // (or vice-versa) — the panel and the backend gate must agree.
  const byId = new Map(validated.map((check) => [check.id, check.status]));
  const expectedReady = byId.get('endpoint') === 'ok' && byId.get('credential_file') === 'ok';
  if (ready !== expectedReady) {
    throw new Error('invalid setup diagnostics payload');
  }
  return { ready, family: family as SetupDiagnostics['family'], checks: validated };
}

/**
 * Reads the first-run diagnostics through the read-only Tauri bridge.
 * The payload is codes-only by construction on the Rust side and is
 * re-validated here before anything renders it.
 */
export async function fetchSetupDiagnostics(): Promise<SetupDiagnostics> {
  return validateSetupDiagnostics(await invoke<unknown>('setup_diagnostics'));
}
