/**
 * Read-only remotes store for the desktop panel.
 *
 * This module performs no IO: the client is injected. The mock client returns
 * data supplied by the caller and uses a timer only to simulate latency.
 * No RC, credential, filesystem or Tauri access belongs here.
 */

import type { RemoteLifecycleEntry } from '../api/remotes';

export interface RemotesClient {
  lifecycles(): Promise<RemoteLifecycleEntry[]>;
}

export interface RemotesPanelMock {
  setRemotes(remotes: RemoteLifecycleEntry[]): void;
  setDelay(ms: number): void;
  refresh(): Promise<void>;
}

export interface RemotesStore {
  readonly remotes: RemoteLifecycleEntry[];
  readonly refreshing: boolean;
  readonly error: string | null;
  /** Manual refresh; toggles `refreshing` unless it joins an in-flight poll. */
  refresh(): Promise<void>;
  /**
   * Silently polls every `intervalMs` (default 5000) and returns an idempotent
   * stop function. The first poll starts immediately.
   */
  startAutoRefresh(intervalMs?: number): () => void;
}

declare global {
  interface Window {
    __remotesPanel?: RemotesPanelMock;
  }
}

function cloneRemotes(remotes: readonly RemoteLifecycleEntry[]): RemoteLifecycleEntry[] {
  return remotes.map(({ name, lifecycle }) => ({ name, lifecycle }));
}

export class MockRemotesClient implements RemotesClient {
  #remotes: RemoteLifecycleEntry[] = [];
  #delayMs = 0;

  setRemotes(remotes: RemoteLifecycleEntry[]): void {
    this.#remotes = cloneRemotes(remotes);
  }

  setDelay(ms: number): void {
    this.#delayMs = Number.isFinite(ms) && ms > 0 ? ms : 0;
  }

  async lifecycles(): Promise<RemoteLifecycleEntry[]> {
    if (this.#delayMs > 0) {
      await new Promise<void>((resolve) => {
        setTimeout(resolve, this.#delayMs);
      });
    }
    return cloneRemotes(this.#remotes);
  }
}

export function createRemotesStore(client: RemotesClient): RemotesStore {
  let remotes = $state<RemoteLifecycleEntry[]>([]);
  let refreshing = $state(false);
  let error = $state<string | null>(null);
  let inFlight: Promise<void> | null = null;
  let timer: ReturnType<typeof setInterval> | null = null;

  function stopAutoRefresh(): void {
    if (timer !== null) {
      clearInterval(timer);
      timer = null;
    }
  }

  // One query at a time: a tick landing while a manual refresh (or the first
  // poll) is pending joins it instead of racing for the same fields.
  function runRefresh(markBusy: boolean): Promise<void> {
    if (inFlight !== null) return inFlight;
    if (markBusy) refreshing = true;

    const attempt = (async (): Promise<void> => {
      try {
        remotes = cloneRemotes(await client.lifecycles());
        error = null;
      } catch (cause) {
        remotes = [];
        error = cause instanceof Error ? cause.message : String(cause);
      } finally {
        if (markBusy) refreshing = false;
        inFlight = null;
      }
    })();

    inFlight = attempt;
    return attempt;
  }

  function refresh(): Promise<void> {
    return runRefresh(true);
  }

  // Timers are only created on demand, so importing the module during SSR or
  // in tests never leaves a polling loop behind.
  function startAutoRefresh(intervalMs = 5000): () => void {
    if (timer !== null) return stopAutoRefresh;

    const tick = (): void => {
      void runRefresh(false);
    };

    timer = setInterval(tick, intervalMs);
    tick();
    return stopAutoRefresh;
  }

  return {
    get remotes() {
      return remotes;
    },
    get refreshing() {
      return refreshing;
    },
    get error() {
      return error;
    },
    refresh,
    startAutoRefresh,
  };
}
