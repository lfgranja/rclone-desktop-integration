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
  refresh(): Promise<void>;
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

  async function refresh(): Promise<void> {
    refreshing = true;
    error = null;
    try {
      remotes = cloneRemotes(await client.lifecycles());
    } catch (cause) {
      remotes = [];
      error = cause instanceof Error ? cause.message : String(cause);
    } finally {
      refreshing = false;
    }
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
  };
}
