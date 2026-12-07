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
  /** Epoch milliseconds when the backend observed this entry. */
  observedAt?: number;
}

export interface StatusClient {
  query(paths?: readonly string[]): Promise<PanelStatus[]>;
}

/** Handle installed on `window` when the app runs in mock mode. */
export interface StatusPanelMock {
  setStatuses(statuses: PanelStatus[]): void;
  setDelay(ms: number): void;
  setFailure(message: string | null): void;
  refresh(): Promise<void>;
}

export interface StatusStore {
  /** Paths currently queried, in user order. */
  readonly paths: string[];
  /** Verbatim data, including diagnostics-only entries; never filtered. */
  readonly statuses: PanelStatus[];
  /** Sanitized subset that is safe to present as the current state. */
  readonly visibleStatuses: PanelStatus[];
  /**
   * Raw message from the last failed query, or null while the last query
   * succeeded. The client layer must never put endpoints or credentials in
   * that message. A non-null value means no status is known to be current.
   */
  readonly error: string | null;
  /** True while a manual `refresh()` that started the request is in flight; a manual call that joins an existing poll does not toggle it. */
  readonly refreshing: boolean;
  refresh(): Promise<void>;
  /** Refreshes after any in-flight poll settles (post-reconnect). */
  forceRefresh(): Promise<void>;
  /** Replace the monitored paths and refresh immediately. */
  setPaths(paths: readonly string[]): Promise<void>;
  /**
   * Marks every presented status under `prefix` as `Disconnected` (FR-018),
   * drops any in-flight query that predates the invalidation, and holds that
   * presentation on later polls until cleared.
   */
  invalidateUnder(prefix: string): void;
  /** Releases held invalidations after the remote is mounted again. */
  clearInvalidation(): void;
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

/** Largest timestamp a JavaScript `Date` can represent. */
export const MAX_OBSERVED_AT = 8_640_000_000_000_000;

/**
 * A usable observation time is a positive, safe integer inside the `Date`
 * range. Zero means "the clock was unavailable" and must not render as 1970.
 */
export function isUsableObservedAt(value: unknown): value is number {
  return (
    typeof value === 'number' &&
    Number.isSafeInteger(value) &&
    value > 0 &&
    value <= MAX_OBSERVED_AT
  );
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
  if (copy.observedAt !== undefined && !isUsableObservedAt(copy.observedAt)) {
    delete copy.observedAt;
  }
  return copy;
}

export class MockStatusClient implements StatusClient {
  #statuses: PanelStatus[] = [];
  #delayMs = 0;
  #failure: string | null = null;

  setStatuses(statuses: PanelStatus[]): void {
    this.#statuses = cloneStatuses(statuses);
  }

  setDelay(ms: number): void {
    this.#delayMs = Number.isFinite(ms) && ms > 0 ? ms : 0;
  }

  /** Makes every following query reject until the failure is cleared. */
  setFailure(message: string | null): void {
    this.#failure = message;
  }

  async query(_paths: readonly string[] = []): Promise<PanelStatus[]> {
    if (this.#delayMs > 0) {
      const { promise, resolve } = Promise.withResolvers<void>();
      setTimeout(resolve, this.#delayMs);
      await promise;
    }
    if (this.#failure !== null) throw new Error(this.#failure);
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
  let error = $state<string | null>(null);
  let refreshing = $state(false);
  let timer: ReturnType<typeof setInterval> | null = null;
  let inFlight: Promise<void> | null = null;
  // Bumped whenever presented state is locally invalidated, so a query that
  // started before the invalidation cannot overwrite it with older truth.
  let revision = 0;
  // Mount roots whose statuses are held as Disconnected until the remote is
  // connected again or the monitored paths change (FR-018): a source that
  // keeps reporting pre-unmount values must not re-present them.
  let invalidatedRoots: string[] = [];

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

  // A failed query must not leave the previous answer on screen as if it were
  // current: drop the presentation and surface the failure explicitly.
  function clearPresentedState(reason: unknown): void {
    error = reason instanceof Error ? reason.message : String(reason);
    statuses = [];
    visibleStatuses = [];
  }

  // All callers share one query: a poll landing while a manual refresh is
  // pending (or vice versa) joins the same request. Only manual refreshes
  // toggle `refreshing`, so background polls stay invisible to the UI.
  function runRefresh(markBusy: boolean): Promise<void> {
    if (inFlight !== null) return inFlight;

    if (markBusy) refreshing = true;

    const startedAt = revision;
    const attempt = (async (): Promise<void> => {
      try {
        const next = await client.query(paths);
        // Invalidated while the query was in flight: its snapshot predates
        // the local invalidation, so drop it instead of resurrecting states.
        if (startedAt !== revision) return;
        statuses = applyInvalidation(cloneStatuses(next));
        visibleStatuses = statuses.filter(isPresentable).map(presentationCopy);
        error = null;
      } catch (cause) {
        if (startedAt !== revision) return;
        clearPresentedState(cause);
        throw cause;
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

  /**
   * Refreshes even when a poll is already in flight: waits for it and then
   * queries again. Used after a reconnect so the panel never settles for a
   * snapshot taken before the mount existed (FR-018).
   */
  async function forceRefresh(): Promise<void> {
    if (inFlight !== null) {
      await inFlight.catch(() => {});
    }
    return runRefresh(true).catch(() => {});
  }

  // Separators are normalized because the mount point comes from a Rust
  // PathBuf (`C:\...` on Windows) while the panel may receive either form.
  function normalizePath(value: string): string {
    return value.trim().replace(/\\/g, '/').replace(/\/+$/, '');
  }

  function underAnyInvalidatedRoot(path: string): boolean {
    const normalized = normalizePath(path);
    return invalidatedRoots.some(
      (root) => normalized === root || normalized.startsWith(`${root}/`),
    );
  }

  function applyInvalidation(list: PanelStatus[]): PanelStatus[] {
    if (invalidatedRoots.length === 0) return list;
    return list.map((status) =>
      underAnyInvalidatedRoot(status.path)
        ? {
            ...status,
            state: 'Disconnected',
            stale: false,
            percentage: undefined,
            // The old observation time belongs to the old state.
            observedAt: undefined,
          }
        : status,
    );
  }

  /**
   * Marks every presented status under `prefix` as `Disconnected` (FR-018)
   * and keeps doing so on later polls until `clearInvalidation()` or a path
   * change: after a remote is unmounted its previous states are no longer
   * current, even if the source keeps reporting them. Paths outside the
   * prefix are kept.
   */
  function invalidateUnder(prefix: string): void {
    const root = normalizePath(prefix);
    if (root === '') return;
    if (!invalidatedRoots.includes(root)) invalidatedRoots = [...invalidatedRoots, root];
    revision += 1;
    statuses = applyInvalidation(statuses);
    visibleStatuses = statuses.filter(isPresentable).map(presentationCopy);
  }

  /** Releases held invalidations (the remote was mounted again). */
  function clearInvalidation(): void {
    if (invalidatedRoots.length === 0) return;
    invalidatedRoots = [];
    revision += 1;
  }

  async function setPaths(nextPaths: readonly string[]): Promise<void> {
    clearInvalidation();
    paths = [...nextPaths];
    if (inFlight !== null) {
      await inFlight.catch(() => {});
    }
    // Path changes are triggered from UI affordances that cannot handle a
    // rejected promise; the failure is already recorded in `error`.
    return runRefresh(true).catch(() => {});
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
    get error() {
      return error;
    },
    get refreshing() {
      return refreshing;
    },
    refresh,
    forceRefresh,
    setPaths,
    invalidateUnder,
    clearInvalidation,
    startAutoRefresh,
  };
}
