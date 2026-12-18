import { invoke } from '@tauri-apps/api/core';

/** One precondition check of the first-run diagnostics (spec 009). */
export interface SetupCheck {
  id: string;
  status: string;
}

/** Outcome of a setup action (spec 010): a closed code vocabulary. */
export interface SetupAction {
  ok: boolean;
  code: string;
}

/** Injected setup client; the Tauri implementation is below. */
export interface SetupClient {
  diagnostics(): Promise<SetupDiagnostics>;
  generateCredential(): Promise<SetupAction>;
  provisionBinary(): Promise<SetupAction>;
  startDaemon(): Promise<SetupAction>;
  stopDaemon(): Promise<SetupAction>;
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
  systemd: new Set(['ok', 'unavailable']),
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

/** Codes the bridge may return with `ok: true` (spec 010). */
const OK_ACTION_CODES = new Set([
  'generated',
  'provisioned',
  'already_present',
  'started',
  'adopted',
  'stopped',
  'not_running',
  'cancelled',
  'opened',
  'kept',
]);

/** Codes the bridge may return with `ok: false` (spec 010). */
export const ERROR_ACTION_CODES = [
  'no_root',
  'already_exists',
  'io_failed',
  'download_failed',
  'checksum_mismatch',
  'extract_failed',
  'unsupported_arch',
  'binary_missing',
  'not_running',
  'credential_unavailable',
  'endpoint_invalid',
  'systemd_unavailable',
  'unit_write_failed',
  'start_failed',
  'stop_failed',
  'invalid_url',
  'open_failed',
] as const;

const ERROR_ACTION_CODE_SET = new Set<string>(ERROR_ACTION_CODES);

/**
 * Validates an untrusted setup-action payload over IPC. The code must
 * belong to the closed vocabulary matching `ok`, so a malformed
 * payload can never masquerade as a successful fix.
 */
export function validateSetupAction(value: unknown): SetupAction {
  if (typeof value !== 'object' || value === null || Array.isArray(value)) {
    throw new Error('invalid setup action payload');
  }
  const { ok, code } = value as Record<string, unknown>;
  if (typeof ok !== 'boolean' || typeof code !== 'string') {
    throw new Error('invalid setup action payload');
  }
  const allowed = ok ? OK_ACTION_CODES : ERROR_ACTION_CODE_SET;
  if (!allowed.has(code)) {
    throw new Error('invalid setup action payload');
  }
  return { ok, code };
}

async function runSetupAction(command: string): Promise<SetupAction> {
  return validateSetupAction(await invoke<unknown>(command));
}

/**
 * Answers the window-close question (spec 011 FR-006): keep the session
 * daemon running until logout or stop it now. The bridge destroys the
 * window afterwards, so the prevented close completes.
 */
export async function resolveCloseDecision(keepDaemon: boolean): Promise<SetupAction> {
  return validateSetupAction(await invoke<unknown>('resolve_close_decision', { keepDaemon }));
}

/** Generates the RC credential through the bridge (spec 010 FR-002). */
export async function runSetupGenerateCredential(): Promise<SetupAction> {
  return runSetupAction('setup_generate_credential');
}

/** Provisions the pinned rclone binary through the bridge (spec 010 FR-003). */
export async function runSetupProvisionBinary(): Promise<SetupAction> {
  return runSetupAction('setup_provision_binary');
}

/** Starts (or adopts) the supervised daemon through the bridge (spec 010 FR-004). */
export async function runSetupStartDaemon(): Promise<SetupAction> {
  return runSetupAction('setup_start_daemon');
}

/** Stops the supervised daemon through the bridge (spec 010 FR-004). */
export async function runSetupStopDaemon(): Promise<SetupAction> {
  return runSetupAction('setup_stop_daemon');
}
