/**
 * Remotes store for the desktop panel.
 *
 * This module performs no IO: the client is injected. The mock client returns
 * data supplied by the caller and uses a timer only to simulate latency.
 * No RC, credential, filesystem or Tauri access belongs here.
 */

import type { RemoteDraft, RemoteLifecycleEntry } from '../api/remotes';

export interface RemotesClient {
  lifecycles(): Promise<RemoteLifecycleEntry[]>;
  remove(name: string): Promise<void>;
  create(draft: RemoteDraft): Promise<void>;
  update(name: string, parameters: Record<string, string>): Promise<void>;
  connect(name: string): Promise<void>;
  /** Resolves with the unmounted mount point (FR-018). */
  disconnect(name: string): Promise<string>;
}

/**
 * Side effects the panel wires around a successful mount/unmount, so the
 * remotes store stays independent from the status store (FR-018).
 */
export interface RemotesHooks {
  /** Called with the mount point whose statuses are no longer current. */
  onDisconnected?: (mountPoint: string) => void;
  /** Called after a remote was mounted again. */
  onConnected?: (name: string) => void;
}

export interface RemotesPanelMock {
  setRemotes(remotes: RemoteLifecycleEntry[]): void;
  setDelay(ms: number): void;
  setRemoveFailure(message: string | null): void;
  setCreateFailure(message: string | null): void;
  setUpdateFailure(message: string | null): void;
  refresh(): Promise<void>;
  remove(name: string): Promise<void>;
  setConnectFailure(message: string | null): void;
  setDisconnectFailure(message: string | null): void;
  connect(name: string): Promise<void>;
  disconnect(name: string): Promise<string>;
}

export interface RemotesStore {
  readonly remotes: RemoteLifecycleEntry[];
  readonly refreshing: boolean;
  readonly error: string | null;
  /** Outcome of the last removal; survives later successful polls. */
  readonly removalError: string | null;
  readonly removing: string | null;
  /** Outcome of the last creation; cleared when a new creation starts. */
  readonly createError: string | null;
  readonly creating: boolean;
  /** Outcome of the last update; cleared when a new update starts. */
  readonly updateError: string | null;
  /** Name of the remote whose parameters are being updated, if any. */
  readonly updating: string | null;
  /** Outcome of the last connect or disconnect; cleared when a new one starts. */
  readonly mountError: string | null;
  /** Name of the remote being connected or disconnected, if any. */
  readonly mounting: string | null;
  /** Mounts one remote; returns false on a rejected or empty name. */
  connect(name: string): Promise<boolean>;
  /**
   * Unmounts one remote; resolves with the mount point on success (so its
   * statuses can be invalidated) or null on a rejected/empty name or error.
   */
  disconnect(name: string): Promise<string | null>;
  /** Manual refresh; toggles `refreshing` unless it joins an in-flight poll. */
  refresh(): Promise<void>;
  /** Removes one remote; ignores calls while another removal is in flight. */
  remove(name: string): Promise<void>;
  /**
   * Creates a remote from a draft. Returns false without calling the client
   * when the trimmed name or provider is empty.
   */
  create(draft: RemoteDraft): Promise<boolean>;
  /**
   * Updates a remote's parameters. Returns false without calling the client
   * when the trimmed name is empty or no parameter key is non-empty.
   */
  update(name: string, parameters: Record<string, string>): Promise<boolean>;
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
  #removeFailure: string | null = null;
  #createFailure: string | null = null;
  #updateFailure: string | null = null;
  #connectFailure: string | null = null;
  #disconnectFailure: string | null = null;

  setRemotes(remotes: RemoteLifecycleEntry[]): void {
    this.#remotes = cloneRemotes(remotes);
  }

  setDelay(ms: number): void {
    this.#delayMs = Number.isFinite(ms) && ms > 0 ? ms : 0;
  }

  setRemoveFailure(message: string | null): void {
    this.#removeFailure = message;
  }

  setCreateFailure(message: string | null): void {
    this.#createFailure = message;
  }

  setUpdateFailure(message: string | null): void {
    this.#updateFailure = message;
  }

  setConnectFailure(message: string | null): void {
    this.#connectFailure = message;
  }

  setDisconnectFailure(message: string | null): void {
    this.#disconnectFailure = message;
  }

  async lifecycles(): Promise<RemoteLifecycleEntry[]> {
    if (this.#delayMs > 0) {
      await new Promise<void>((resolve) => {
        setTimeout(resolve, this.#delayMs);
      });
    }
    return cloneRemotes(this.#remotes);
  }

  async remove(name: string): Promise<void> {
    if (this.#removeFailure !== null) {
      throw new Error(this.#removeFailure);
    }
    this.#remotes = this.#remotes.filter((remote) => remote.name !== name);
  }

  async create(draft: RemoteDraft): Promise<void> {
    if (this.#createFailure !== null) {
      throw new Error(this.#createFailure);
    }
    const name = draft.name.trim();
    this.#remotes = [
      ...this.#remotes.filter((remote) => remote.name !== name),
      { name, lifecycle: 'Disconnected' },
    ];
  }

  async update(name: string, parameters: Record<string, string>): Promise<void> {
    if (this.#updateFailure !== null) {
      throw new Error(this.#updateFailure);
    }
    // Parameters are opaque; the lifecycle projection only tracks names.
    void name;
    void parameters;
  }

  async connect(name: string): Promise<void> {
    if (this.#connectFailure !== null) {
      throw new Error(this.#connectFailure);
    }
    this.#remotes = this.#remotes.map((remote) =>
      remote.name === name ? { ...remote, lifecycle: 'Connected' } : remote,
    );
  }

  async disconnect(name: string): Promise<string> {
    if (this.#disconnectFailure !== null) {
      throw new Error(this.#disconnectFailure);
    }
    this.#remotes = this.#remotes.map((remote) =>
      remote.name === name ? { ...remote, lifecycle: 'Disconnected' } : remote,
    );
    // The panel does not know the real mount root in mock mode; the e2e
    // scenario uses this deterministic prefix.
    return `/mnt/rclone/${name}`;
  }
}

export function createRemotesStore(client: RemotesClient, hooks: RemotesHooks = {}): RemotesStore {
  let remotes = $state<RemoteLifecycleEntry[]>([]);
  let refreshing = $state(false);
  let error = $state<string | null>(null);
  let removalError = $state<string | null>(null);
  let removing = $state<string | null>(null);
  let createError = $state<string | null>(null);
  let creating = $state(false);
  let updateError = $state<string | null>(null);
  let updating = $state<string | null>(null);
  let mountError = $state<string | null>(null);
  let mounting = $state<string | null>(null);
  let inFlight: Promise<void> | null = null;
  let timer: ReturnType<typeof setInterval> | null = null;
  // Bumped whenever the local list changes under a poll's feet, so a query
  // that started before the change cannot overwrite the newer result.
  let revision = 0;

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
      const startedAt = revision;
      try {
        const entries = await client.lifecycles();
        // A removal (or another list-mutating action) happened while the query
        // was pending: its snapshot predates that change, so drop it.
        if (startedAt !== revision) return;
        remotes = cloneRemotes(entries);
        error = null;
      } catch (cause) {
        if (startedAt !== revision) return;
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

  async function remove(name: string): Promise<void> {
    const target = name.trim();
    if (removing !== null || target === '') return;

    removing = target;
    error = null;
    removalError = null;
    try {
      await client.remove(target);
      revision += 1;
      remotes = remotes.filter((remote) => remote.name !== target);
      // The list is already correct; refresh silently so later lifecycle
      // changes still land without flashing the busy state.
      void runRefresh(false);
    } catch (cause) {
      removalError = cause instanceof Error ? cause.message : String(cause);
    } finally {
      removing = null;
    }
  }

  // Bridge errors may carry a parameter name or value; neither may reach the
  // UI or logs, so scrub both (longest secret first) from the message.
  function sanitizeParameterError(
    cause: unknown,
    parameters: Record<string, string>,
    fallback: string,
  ): string {
    let message = cause instanceof Error ? cause.message : String(cause);
    const secrets = new Set<string>();
    for (const [key, value] of Object.entries(parameters)) {
      if (key.length > 0) secrets.add(key);
      if (value.length > 0) secrets.add(value);
    }
    for (const secret of [...secrets].sort((a, b) => b.length - a.length)) {
      message = message.split(secret).join('[redacted]');
    }
    message = message.trim();
    return message.length > 0 ? message : fallback;
  }

  async function create(draft: RemoteDraft): Promise<boolean> {
    const name = draft.name.trim();
    const provider = draft.provider.trim();
    creating = true;
    createError = null;
    try {
      if (name === '') {
        createError = 'remote name is required';
        return false;
      }
      if (provider === '') {
        createError = 'remote provider is required';
        return false;
      }
      await client.create({ name, provider, parameters: draft.parameters });
      revision += 1;
      // A poll that started before the creation carries a snapshot without the
      // new remote; let it settle before querying again.
      if (inFlight !== null) await inFlight;
      await runRefresh(true);
      return true;
    } catch (cause) {
      createError = sanitizeParameterError(
        cause,
        draft.parameters,
        'unable to create rclone remote',
      );
      return false;
    } finally {
      creating = false;
    }
  }

  async function update(name: string, parameters: Record<string, string>): Promise<boolean> {
    if (updating !== null) return false;

    const target = name.trim();
    if (target === '') {
      updateError = 'remote name is required';
      return false;
    }
    const hasParameter = Object.keys(parameters).some((key) => key.trim() !== '');
    if (!hasParameter) {
      updateError = 'at least one parameter is required';
      return false;
    }

    updating = target;
    updateError = null;
    try {
      await client.update(target, parameters);
      await runRefresh(true);
      return true;
    } catch (cause) {
      updateError = sanitizeParameterError(cause, parameters, 'unable to update rclone remote');
      return false;
    } finally {
      updating = null;
    }
  }

  async function connect(name: string): Promise<boolean> {
    if (mounting !== null) return false;

    const target = name.trim();
    if (target === '') {
      mountError = 'remote name is required';
      return false;
    }

    mounting = target;
    mountError = null;
    try {
      await client.connect(target);
      revision += 1;
      if (inFlight !== null) await inFlight;
      await runRefresh(true);
      hooks.onConnected?.(target);
      return true;
    } catch (cause) {
      mountError = cause instanceof Error ? cause.message : String(cause);
      return false;
    } finally {
      mounting = null;
    }
  }

  async function disconnect(name: string): Promise<string | null> {
    if (mounting !== null) return null;

    const target = name.trim();
    if (target === '') {
      mountError = 'remote name is required';
      return null;
    }

    mounting = target;
    mountError = null;
    try {
      const mountPoint = await client.disconnect(target);
      // FR-018: the statuses under the unmounted root are not current
      // anymore; notify before the list refresh so a slow RC cannot keep
      // them on screen.
      hooks.onDisconnected?.(mountPoint);
      revision += 1;
      if (inFlight !== null) await inFlight;
      await runRefresh(true);
      return mountPoint;
    } catch (cause) {
      mountError = cause instanceof Error ? cause.message : String(cause);
      return null;
    } finally {
      mounting = null;
    }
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
    get removalError() {
      return removalError;
    },
    get removing() {
      return removing;
    },
    get createError() {
      return createError;
    },
    get creating() {
      return creating;
    },
    get updateError() {
      return updateError;
    },
    get updating() {
      return updating;
    },
    get mountError() {
      return mountError;
    },
    get mounting() {
      return mounting;
    },
    refresh,
    remove,
    create,
    update,
    connect,
    disconnect,
    startAutoRefresh,
  };
}
