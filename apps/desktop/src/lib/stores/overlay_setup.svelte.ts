/**
 * Overlay integration setup store.
 *
 * This module performs no IO: the client is injected. It never decides by
 * itself whether an integration is available; it only reports the outcome of
 * an explicit install/removal and asks the panel to re-read support.
 */

export interface OverlaySetupClient {
  install(): Promise<string[]>;
  remove(): Promise<number>;
  /** Optional read-only state; Dolphin reports it through overlay_support. */
  installed?(): Promise<boolean>;
}

export interface OverlaySetupHooks {
  /** Called after a successful install/removal so support can be re-read. */
  onChanged?: () => void;
}

export interface OverlaySetupPanelMock {
  setFailure(message: string | null): void;
}

export interface OverlaySetupStore {
  /** True while an install/removal is in flight. */
  readonly busy: boolean;
  /** Outcome of the last failed action; cleared when a new one starts. */
  readonly error: string | null;
  /** Outcome of the last successful action; cleared when a new one starts. */
  readonly message: string | null;
  /**
   * Whether the integration is installed, when the client can report it.
   * `null` before the first read, when the read failed, or when the client
   * has no read-only state (Dolphin).
   */
  readonly installed: boolean | null;
  refreshInstalled(): Promise<void>;
  install(): Promise<void>;
  remove(): Promise<void>;
}

declare global {
  interface Window {
    __overlaySetupPanel?: OverlaySetupPanelMock;
  }
}

export interface MockOverlaySetupHooks {
  /** Called when the mock "installs" so the support mock can follow. */
  onInstalled?: () => void;
  /** Called when the mock "removes" so the support mock can follow. */
  onRemoved?: () => void;
}

export class MockOverlaySetupClient implements OverlaySetupClient {
  #failure: string | null = null;
  #installed = 0;
  #hooks: MockOverlaySetupHooks;
  #fileCount: number;

  /**
   * `fileCount` mirrors the real command's payload size so e2e assertions
   * cannot encode a wrong count: 7 for Dolphin, 9 for the Python family
   * (3 extension files + 6 icons).
   */
  constructor(hooks: MockOverlaySetupHooks = {}, fileCount = 7) {
    this.#hooks = hooks;
    this.#fileCount = fileCount;
  }

  setFailure(message: string | null): void {
    this.#failure = message;
  }

  async install(): Promise<string[]> {
    if (this.#failure !== null) throw new Error(this.#failure);
    this.#installed = this.#fileCount;
    this.#hooks.onInstalled?.();
    return Array.from({ length: this.#fileCount }, (_, index) => `/mnt/mock/overlay/file-${index}`);
  }

  async remove(): Promise<number> {
    if (this.#failure !== null) throw new Error(this.#failure);
    const removed = this.#installed;
    this.#installed = 0;
    this.#hooks.onRemoved?.();
    return removed;
  }

  async installed(): Promise<boolean> {
    return this.#installed > 0;
  }
}

export function createOverlaySetupStore(
  client: OverlaySetupClient,
  hooks: OverlaySetupHooks = {},
): OverlaySetupStore {
  let busy = $state(false);
  let error = $state<string | null>(null);
  let message = $state<string | null>(null);
  let installed = $state<boolean | null>(null);

  async function refreshInstalled(): Promise<void> {
    if (client.installed === undefined) {
      installed = null;
      return;
    }
    try {
      installed = await client.installed();
    } catch {
      // A failed read is surfaced as unknown state, never as "not installed".
      installed = null;
    }
  }

  async function run(action: () => Promise<string>): Promise<void> {
    if (busy) return;
    busy = true;
    error = null;
    message = null;
    try {
      message = await action();
      await refreshInstalled();
      hooks.onChanged?.();
    } catch (cause) {
      // A failed action can leave a partial install/removal on disk; re-read
      // the truth instead of keeping the pre-action badge.
      await refreshInstalled();
      error = cause instanceof Error ? cause.message : String(cause);
    } finally {
      busy = false;
    }
  }

  return {
    get busy() {
      return busy;
    },
    get error() {
      return error;
    },
    get message() {
      return message;
    },
    get installed() {
      return installed;
    },
    refreshInstalled,
    install: () =>
      run(async () => {
        const files = await client.install();
        return `${files.length} arquivo(s) instalado(s)`;
      }),
    remove: () =>
      run(async () => {
        const removed = await client.remove();
        return `${removed} arquivo(s) removido(s)`;
      }),
  };
}
