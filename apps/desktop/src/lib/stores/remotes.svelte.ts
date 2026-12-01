/**
 * Read-only remotes store for the desktop panel.
 *
 * This module performs no IO: the client is injected. The mock client returns
 * data supplied by the caller and uses a timer only to simulate latency.
 * No RC, credential, filesystem or Tauri access belongs here.
 */

export type RemoteLifecycle = 'Invalid' | 'Connected' | 'Disconnected';

export interface RemotesClient {
  listRemotes(): Promise<string[]>;
  remoteLifecycle(name: string, paths: readonly string[]): Promise<RemoteLifecycle>;
}

export interface RemotesPanelMock {
  setRemotes(remotes: string[]): void;
  setLifecycles(lifecycles: Record<string, RemoteLifecycle>): void;
  setDelay(ms: number): void;
  refresh(): Promise<void>;
}

export interface RemotesStore {
  readonly remotes: string[];
  readonly lifecycles: Record<string, RemoteLifecycle>;
  readonly refreshing: boolean;
  readonly error: string | null;
  refresh(): Promise<void>;
}

declare global {
  interface Window {
    __remotesPanel?: RemotesPanelMock;
  }
}

function cloneRemotes(remotes: readonly string[]): string[] {
  return remotes.map((remote) => remote);
}

function cloneLifecycles(
  lifecycles: Readonly<Record<string, RemoteLifecycle>>,
): Record<string, RemoteLifecycle> {
  return { ...lifecycles };
}

export class MockRemotesClient implements RemotesClient {
  #remotes: string[] = [];
  #lifecycles: Record<string, RemoteLifecycle> = {};
  #delayMs = 0;

  setRemotes(remotes: string[]): void {
    this.#remotes = cloneRemotes(remotes);
  }

  setLifecycles(lifecycles: Record<string, RemoteLifecycle>): void {
    this.#lifecycles = cloneLifecycles(lifecycles);
  }

  setDelay(ms: number): void {
    this.#delayMs = Number.isFinite(ms) && ms > 0 ? ms : 0;
  }

  async listRemotes(): Promise<string[]> {
    if (this.#delayMs > 0) {
      await new Promise<void>((resolve) => {
        setTimeout(resolve, this.#delayMs);
      });
    }
    return cloneRemotes(this.#remotes);
  }

  async remoteLifecycle(name: string, _paths: readonly string[]): Promise<RemoteLifecycle> {
    return this.#lifecycles[name] ?? 'Invalid';
  }
}

export function createRemotesStore(
  client: RemotesClient,
  paths: readonly string[] = [],
): RemotesStore {
  let remotes = $state<string[]>([]);
  let lifecycles = $state<Record<string, RemoteLifecycle>>({});
  let refreshing = $state(false);
  let error = $state<string | null>(null);

  async function refresh(): Promise<void> {
    refreshing = true;
    error = null;
    try {
      const names = cloneRemotes(await client.listRemotes());
      const entries = await Promise.all(
        names.map(async (name) => {
          const state = await client.remoteLifecycle(name, paths);
          return [name, state] as const;
        }),
      );
      remotes = names;
      lifecycles = Object.fromEntries(entries);
    } catch (cause) {
      remotes = [];
      lifecycles = {};
      error = cause instanceof Error ? cause.message : String(cause);
    } finally {
      refreshing = false;
    }
  }

  return {
    get remotes() {
      return remotes;
    },
    get lifecycles() {
      return lifecycles;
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
