/**
 * First-run setup diagnostics store (spec 009).
 *
 * This module performs no IO: the client is injected. It keeps the last
 * good diagnostics until a failure clears them; a failed read is surfaced
 * explicitly instead of leaving stale state looking current.
 */

import type { SetupAction, SetupClient, SetupDiagnostics } from '../api/setup';

export type { SetupClient };

export interface SetupPanelMock {
  setDiagnostics(diagnostics: SetupDiagnostics): void;
  setFailure(message: string | null): void;
  refresh(): Promise<void>;
}

/** Which setup action is currently running, if any (spec 010). */
export type SetupActionKind = 'generate' | 'provision' | 'start' | 'stop';

export interface SetupStore {
  /** Last good diagnostics, or null before the first success and after a failure. */
  readonly diagnostics: SetupDiagnostics | null;
  /** Message from the last failed read; cleared on the next success. */
  readonly error: string | null;
  readonly refreshing: boolean;
  /** Running setup action kind, or null when idle (single-flight). */
  readonly action: SetupActionKind | null;
  /** Closed error code (or transport message) of the last failed action. */
  readonly actionError: string | null;
  refresh(): Promise<void>;
  generateCredential(): Promise<SetupAction | null>;
  provisionBinary(): Promise<SetupAction | null>;
  startDaemon(): Promise<SetupAction | null>;
  stopDaemon(): Promise<SetupAction | null>;
}

declare global {
  interface Window {
    __setupPanel?: SetupPanelMock;
    __closePrompt?: ClosePromptMock;
  }
}

/** Mock seam for the daemon close question (spec 011 T020); mock mode only. */
export interface ClosePromptMock {
  /** Opens the modal as the window event would. */
  open(): void;
  /** Last decision answered in mock mode: true = keep, false = stop. */
  decision(): boolean | null;
}

/** Deterministic diagnostics for mock mode: ready unless seeded otherwise. */
export function mockSetupDiagnostics(ready: boolean): SetupDiagnostics {
  if (ready) {
    return {
      ready: true,
      family: 'fedora',
      checks: [
        { id: 'rclone_binary', status: 'ok' },
        { id: 'credential_env', status: 'ok' },
        { id: 'credential_file', status: 'ok' },
        { id: 'endpoint', status: 'ok' },
        { id: 'daemon_port', status: 'accepting' },
        { id: 'systemd', status: 'ok' },
      ],
    };
  }
  return {
    ready: false,
    family: 'fedora',
    checks: [
      { id: 'rclone_binary', status: 'missing' },
      { id: 'credential_env', status: 'missing' },
      { id: 'credential_file', status: 'env_missing' },
      { id: 'endpoint', status: 'ok' },
      { id: 'daemon_port', status: 'refused' },
      { id: 'systemd', status: 'ok' },
    ],
  };
}

function cloneDiagnostics(diagnostics: SetupDiagnostics): SetupDiagnostics {
  return {
    ready: diagnostics.ready,
    family: diagnostics.family,
    checks: diagnostics.checks.map((check) => ({ ...check })),
  };
}

export class MockSetupClient implements SetupClient {
  #diagnostics: SetupDiagnostics;
  #failure: string | null = null;
  #actionFailure: string | null = null;

  constructor(ready = true) {
    this.#diagnostics = mockSetupDiagnostics(ready);
  }

  setDiagnostics(diagnostics: SetupDiagnostics): void {
    this.#diagnostics = cloneDiagnostics(diagnostics);
  }

  setFailure(message: string | null): void {
    this.#failure = message;
  }

  /** Makes every subsequent action throw until cleared (test seam). */
  setActionFailure(message: string | null): void {
    this.#actionFailure = message;
  }

  async diagnostics(): Promise<SetupDiagnostics> {
    if (this.#failure !== null) throw new Error(this.#failure);
    return cloneDiagnostics(this.#diagnostics);
  }

  #statusOf(id: string): string | undefined {
    return this.#diagnostics.checks.find((check) => check.id === id)?.status;
  }

  #setStatus(id: string, status: string): void {
    this.#diagnostics = {
      ...this.#diagnostics,
      checks: this.#diagnostics.checks.map((check) =>
        check.id === id ? { ...check, status } : check,
      ),
    };
    // Keep the ready invariant the bridge maintains: endpoint ok and
    // credential file ok, everything else advisory (spec 009/010).
    const byId = new Map(this.#diagnostics.checks.map((check) => [check.id, check.status]));
    this.#diagnostics = {
      ...this.#diagnostics,
      ready: byId.get('endpoint') === 'ok' && byId.get('credential_file') === 'ok',
    };
  }

  #guardAction(): void {
    if (this.#actionFailure !== null) throw new Error(this.#actionFailure);
  }

  async generateCredential(): Promise<SetupAction> {
    this.#guardAction();
    if (this.#statusOf('credential_file') === 'ok') {
      return { ok: false, code: 'already_exists' };
    }
    this.#setStatus('credential_env', 'ok');
    this.#setStatus('credential_file', 'ok');
    return { ok: true, code: 'generated' };
  }

  async provisionBinary(): Promise<SetupAction> {
    this.#guardAction();
    if (this.#statusOf('rclone_binary') === 'ok') {
      return { ok: true, code: 'already_present' };
    }
    this.#setStatus('rclone_binary', 'ok');
    return { ok: true, code: 'provisioned' };
  }

  async startDaemon(): Promise<SetupAction> {
    this.#guardAction();
    if (this.#statusOf('rclone_binary') !== 'ok') {
      return { ok: false, code: 'binary_missing' };
    }
    if (this.#statusOf('credential_file') !== 'ok') {
      return { ok: false, code: 'credential_unavailable' };
    }
    if (this.#statusOf('endpoint') !== 'ok') {
      return { ok: false, code: 'endpoint_invalid' };
    }
    if (this.#statusOf('daemon_port') === 'accepting') {
      return { ok: true, code: 'adopted' };
    }
    this.#setStatus('daemon_port', 'accepting');
    return { ok: true, code: 'started' };
  }

  async stopDaemon(): Promise<SetupAction> {
    this.#guardAction();
    if (this.#statusOf('daemon_port') !== 'accepting') {
      return { ok: true, code: 'not_running' };
    }
    this.#setStatus('daemon_port', 'refused');
    return { ok: true, code: 'stopped' };
  }
}

export function createSetupStore(client: SetupClient): SetupStore {
  let diagnostics = $state<SetupDiagnostics | null>(null);
  let error = $state<string | null>(null);
  let refreshing = $state(false);
  let inFlight: Promise<void> | null = null;
  let action = $state<SetupActionKind | null>(null);
  let actionError = $state<string | null>(null);
  let actionInFlight: Promise<SetupAction | null> | null = null;

  function runRefresh(): Promise<void> {
    if (inFlight !== null) return inFlight;

    // Deferred so a client that throws synchronously cannot settle the
    // promise before it is cached (which would wedge the single-flight).
    const attempt = Promise.resolve()
      .then(() => {
        refreshing = true;
        return client.diagnostics();
      })
      .then((next) => {
        diagnostics = cloneDiagnostics(next);
        error = null;
      })
      .catch((cause: unknown) => {
        diagnostics = null;
        error = cause instanceof Error ? cause.message : String(cause);
      })
      .finally(() => {
        refreshing = false;
        inFlight = null;
      });

    inFlight = attempt;
    return attempt;
  }

  // Single-flight like refresh: a second action while one runs
  // returns the in-flight promise instead of issuing a parallel IPC
  // call. Success re-reads the diagnostics so the panel reconciles
  // immediately; a refused action surfaces its closed code.
  function runAction(
    kind: SetupActionKind,
    call: () => Promise<SetupAction>,
  ): Promise<SetupAction | null> {
    if (actionInFlight !== null) return actionInFlight;

    const attempt = Promise.resolve()
      .then(() => {
        action = kind;
        actionError = null;
        return call();
      })
      .then(async (result) => {
        if (result.ok) {
          await runRefresh();
        } else {
          actionError = result.code;
        }
        return result;
      })
      .catch((cause: unknown) => {
        actionError = cause instanceof Error ? cause.message : String(cause);
        return null;
      })
      .finally(() => {
        action = null;
        actionInFlight = null;
      });

    actionInFlight = attempt;
    return attempt;
  }

  return {
    get diagnostics() {
      return diagnostics;
    },
    get error() {
      return error;
    },
    get refreshing() {
      return refreshing;
    },
    get action() {
      return action;
    },
    get actionError() {
      return actionError;
    },
    refresh: runRefresh,
    generateCredential: () => runAction('generate', () => client.generateCredential()),
    provisionBinary: () => runAction('provision', () => client.provisionBinary()),
    startDaemon: () => runAction('start', () => client.startDaemon()),
    stopDaemon: () => runAction('stop', () => client.stopDaemon()),
  };
}
