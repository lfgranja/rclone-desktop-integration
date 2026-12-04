/**
 * Overlay-support store for the desktop panel.
 *
 * This module performs no IO: the client is injected. The mock client returns
 * the support it was given, defaulting to "no overlay adapters installed".
 */

import type { OverlaySupport } from '../api/overlay';

export interface OverlaySupportClient {
  support(): Promise<OverlaySupport>;
}

export interface OverlayPanelMock {
  setSupport(support: OverlaySupport): void;
  refresh(): Promise<void>;
}

export interface OverlaySupportStore {
  /** Last successfully read support, or null before the first success. */
  readonly support: OverlaySupport | null;
  /** Message from the last failed read; cleared on the next success. */
  readonly error: string | null;
  refresh(): Promise<void>;
}

declare global {
  interface Window {
    __overlayPanel?: OverlayPanelMock;
  }
}

const NO_SUPPORT: OverlaySupport = { available: false, badge: false, percentage: false };

function cloneSupport(support: OverlaySupport): OverlaySupport {
  return { available: support.available, badge: support.badge, percentage: support.percentage };
}

export class MockOverlaySupportClient implements OverlaySupportClient {
  #support: OverlaySupport = cloneSupport(NO_SUPPORT);

  setSupport(support: OverlaySupport): void {
    this.#support = cloneSupport(support);
  }

  async support(): Promise<OverlaySupport> {
    return cloneSupport(this.#support);
  }
}

export function createOverlaySupportStore(client: OverlaySupportClient): OverlaySupportStore {
  let support = $state<OverlaySupport | null>(null);
  let error = $state<string | null>(null);
  let inFlight: Promise<void> | null = null;

  function runRefresh(): Promise<void> {
    if (inFlight !== null) return inFlight;

    const attempt = (async (): Promise<void> => {
      try {
        support = cloneSupport(await client.support());
        error = null;
      } catch (cause) {
        support = null;
        error = cause instanceof Error ? cause.message : String(cause);
      } finally {
        inFlight = null;
      }
    })();

    inFlight = attempt;
    return attempt;
  }

  return {
    get support() {
      return support;
    },
    get error() {
      return error;
    },
    refresh: runRefresh,
  };
}
