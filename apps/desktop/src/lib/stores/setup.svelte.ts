/**
 * First-run setup diagnostics store (spec 009).
 *
 * This module performs no IO: the client is injected. It keeps the last
 * good diagnostics until a failure clears them; a failed read is surfaced
 * explicitly instead of leaving stale state looking current.
 */

import type { SetupClient, SetupDiagnostics } from '../api/setup';

export type { SetupClient };

export interface SetupPanelMock {
  setDiagnostics(diagnostics: SetupDiagnostics): void;
  setFailure(message: string | null): void;
  refresh(): Promise<void>;
}

export interface SetupStore {
  /** Last good diagnostics, or null before the first success and after a failure. */
  readonly diagnostics: SetupDiagnostics | null;
  /** Message from the last failed read; cleared on the next success. */
  readonly error: string | null;
  readonly refreshing: boolean;
  refresh(): Promise<void>;
}

declare global {
  interface Window {
    __setupPanel?: SetupPanelMock;
  }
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

  constructor(ready = true) {
    this.#diagnostics = mockSetupDiagnostics(ready);
  }

  setDiagnostics(diagnostics: SetupDiagnostics): void {
    this.#diagnostics = cloneDiagnostics(diagnostics);
  }

  setFailure(message: string | null): void {
    this.#failure = message;
  }

  async diagnostics(): Promise<SetupDiagnostics> {
    if (this.#failure !== null) throw new Error(this.#failure);
    return cloneDiagnostics(this.#diagnostics);
  }
}

export function createSetupStore(client: SetupClient): SetupStore {
  let diagnostics = $state<SetupDiagnostics | null>(null);
  let error = $state<string | null>(null);
  let refreshing = $state(false);
  let inFlight: Promise<void> | null = null;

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
    refresh: runRefresh,
  };
}
