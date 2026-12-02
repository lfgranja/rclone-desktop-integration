/**
 * Status-panel contracts and a deterministic in-memory client.
 *
 * This module performs no IO: the mock client returns data supplied by the
 * caller and uses a timer only to simulate latency. No RC, network,
 * filesystem or Tauri access belongs here.
 */

export type PanelState =
  | 'LocalAvailable'
  | 'RemoteOnly'
  | 'Partial'
  | 'PendingUpload'
  | 'Uploading'
  | 'Error'
  | 'Unavailable'
  | 'Disconnected'
  | 'CacheRestarting'
  | 'Unmanaged';

export interface PanelStatus {
  path: string;
  state: PanelState;
  percentage?: number;
  stale?: boolean;
  generation: number;
}

export interface StatusClient {
  query(paths?: readonly string[]): Promise<PanelStatus[]>;
}

/** Handle installed on `window` when the app runs in mock mode. */
export interface StatusPanelMock {
  setStatuses(statuses: PanelStatus[]): void;
  setDelay(ms: number): void;
  refresh(): Promise<void>;
}

export interface StatusStore {
  /** Paths currently queried, in user order. */
  readonly paths: string[];
  /** Verbatim data, including diagnostics-only entries; never filtered. */
  readonly statuses: PanelStatus[];
  /** Sanitized subset that is safe to present as the current state. */
  readonly visibleStatuses: PanelStatus[];
  /** True while a manual `refresh()` that started the request is in flight; a manual call that joins an existing poll does not toggle it. */
  readonly refreshing: boolean;
  refresh(): Promise<void>;
  /** Replace the monitored paths and refresh immediately. */
  setPaths(paths: readonly string[]): Promise<void>;
  /**
   * Silently polls the status endpoint every `intervalMs` (default 2000).
   * Background polls never toggle `refreshing`. Returns an idempotent stop
   * function. Safe to call more than once; the active timer is reused.
   */
  startAutoRefresh(intervalMs?: number): () => void;
}

declare global {
  interface Window {
    __statusPanel?: StatusPanelMock;
  }
}

function cloneStatuses(statuses: readonly PanelStatus[]): PanelStatus[] {
  return statuses.map((status) => ({ ...status }));
}

function isValidPercentage(value: number): boolean {
  return Number.isFinite(value) && value >= 0 && value <= 100;
}

/**
 * Stale entries and obviously invalid generations/percentages must never be
 * shown as current. They stay available verbatim through `statuses`.
 */
function isPresentable(status: PanelStatus): boolean {
  if (status.stale === true) return false;
  if (!Number.isSafeInteger(status.generation) || status.generation < 0) return false;
  if (status.percentage !== undefined && !isValidPercentage(status.percentage)) return false;
  return true;
}

function presentationCopy(status: PanelStatus): PanelStatus {
  const copy: PanelStatus = { ...status };
  if (
    copy.state !== 'Uploading' ||
    copy.percentage === undefined ||
    !isValidPercentage(copy.percentage)
  ) {
    delete copy.percentage;
  }
  return copy;
}

export class MockStatusClient implements StatusClient {
  #statuses: PanelStatus[] = [];
  #delayMs = 0;

  setStatuses(statuses: PanelStatus[]): void {
    this.#statuses = cloneStatuses(statuses);
  }

  setDelay(ms: number): void {
    this.#delayMs = Number.isFinite(ms) && ms > 0 ? ms : 0;
  }

  async query(_paths: readonly string[] = []): Promise<PanelStatus[]> {
    if (this.#delayMs > 0) {
      await new Promise<void>((resolve) => {
        setTimeout(resolve, this.#delayMs);
      });
    }
    return cloneStatuses(this.#statuses);
  }
}

export function createStatusStore(
  client: StatusClient,
  initialPaths: readonly string[] = [],
): StatusStore {
  let paths = $state<string[]>([...initialPaths]);
  let statuses = $state<PanelStatus[]>([]);
  let visibleStatuses = $state<PanelStatus[]>([]);
  let refreshing = $state(false);
  let timer: ReturnType<typeof setInterval> | null = null;
  let inFlight: Promise<void> | null = null;

  function stopAutoRefresh(): void {
    if (timer !== null) {
      clearInterval(timer);
      timer = null;
    }
  }

  // Timers are only created on demand, so importing the module during SSR or
  // in tests never leaves a polling loop behind.
  function startAutoRefresh(intervalMs = 2000): () => void {
    if (timer !== null) return stopAutoRefresh;

    const tick = (): void => {
      void runRefresh(false).catch(() => {});
    };

    timer = setInterval(tick, intervalMs);
    // Populate the panel right away instead of waiting for the first interval.
    tick();
    return stopAutoRefresh;
  }

  // All callers share one query: a poll landing while a manual refresh is
  // pending (or vice versa) joins the same request. Only manual refreshes
  // toggle `refreshing`, so background polls stay invisible to the UI.
  function runRefresh(markBusy: boolean): Promise<void> {
    if (inFlight !== null) return inFlight;

    if (markBusy) refreshing = true;

    const attempt = (async (): Promise<void> => {
      try {
        const next = await client.query(paths);
        statuses = cloneStatuses(next);
        visibleStatuses = statuses.filter(isPresentable).map(presentationCopy);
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

  async function setPaths(nextPaths: readonly string[]): Promise<void> {
    paths = [...nextPaths];
    if (inFlight !== null) {
      await inFlight.catch(() => {});
    }
    return runRefresh(true);
  }

  // Getters keep reads reactive across the module boundary: returning a
  // primitive `$state` value directly would freeze it at its initial value.
  return {
    get paths() {
      return paths;
    },
    get statuses() {
      return statuses;
    },
    get visibleStatuses() {
      return visibleStatuses;
    },
    get refreshing() {
      return refreshing;
    },
    refresh,
    setPaths,
    startAutoRefresh,
  };
}
