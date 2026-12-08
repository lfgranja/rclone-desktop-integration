/**
 * Per-manager overlay availability store.
 *
 * This module performs no IO: the client is injected. It only reads the
 * bridge payload and keeps the last good list until a failure clears it;
 * a failed read is surfaced explicitly instead of leaving an old list
 * looking current.
 */

import type { OverlayHostAvailability } from '../api/overlay_availability';

export interface OverlayAvailabilityClient {
  list(): Promise<OverlayHostAvailability[]>;
}

export interface OverlayAvailabilityPanelMock {
  setHosts(hosts: OverlayHostAvailability[]): void;
  setFailure(message: string | null): void;
  refresh(): Promise<void>;
}

export interface OverlayAvailabilityStore {
  /** Last good list, or null before the first success and after a failure. */
  readonly hosts: OverlayHostAvailability[] | null;
  /** Message from the last failed read; cleared on the next success. */
  readonly error: string | null;
  refresh(): Promise<void>;
}

declare global {
  interface Window {
    __overlayAvailabilityPanel?: OverlayAvailabilityPanelMock;
  }
}

function cloneHosts(hosts: readonly OverlayHostAvailability[]): OverlayHostAvailability[] {
  return hosts.map((host) => ({ ...host }));
}

export class MockOverlayAvailabilityClient implements OverlayAvailabilityClient {
  #hosts: OverlayHostAvailability[] = [];
  #failure: string | null = null;

  setHosts(hosts: OverlayHostAvailability[]): void {
    this.#hosts = cloneHosts(hosts);
  }

  setFailure(message: string | null): void {
    this.#failure = message;
  }

  async list(): Promise<OverlayHostAvailability[]> {
    if (this.#failure !== null) throw new Error(this.#failure);
    return cloneHosts(this.#hosts);
  }
}

export function createOverlayAvailabilityStore(
  client: OverlayAvailabilityClient,
): OverlayAvailabilityStore {
  let hosts = $state<OverlayHostAvailability[] | null>(null);
  let error = $state<string | null>(null);
  let inFlight: Promise<void> | null = null;

  function runRefresh(): Promise<void> {
    if (inFlight !== null) return inFlight;

    // Deferred so a client that throws synchronously cannot settle the
    // promise before it is cached (which would wedge the single-flight).
    const attempt = Promise.resolve()
      .then(() => client.list())
      .then((list) => {
        hosts = cloneHosts(list);
        error = null;
      })
      .catch((cause: unknown) => {
        hosts = null;
        error = cause instanceof Error ? cause.message : String(cause);
      })
      .finally(() => {
        inFlight = null;
      });

    inFlight = attempt;
    return attempt;
  }

  return {
    get hosts() {
      return hosts;
    },
    get error() {
      return error;
    },
    refresh: runRefresh,
  };
}
