/**
 * Transfers-panel contracts and a deterministic in-memory client (spec 006).
 *
 * This module performs no IO: the client is injected. The store follows the
 * status-store discipline — single-flight refreshes, background polls never
 * toggle `refreshing`, and a failed refresh clears the presented state so
 * stale transfers/quotas are never shown as current.
 */

import type { RemoteQuota, TransferSnapshot } from '../api/parity';
import type { TransferredItem } from '../api/transfer_history';
import type { BandwidthState } from '../api/bwlimit';

export interface TransfersClient {
  listTransfers(): Promise<TransferSnapshot>;
  stopTransfer(jobId: string): Promise<void>;
  remoteQuota(fs: string): Promise<RemoteQuota | null>;
  /** Completed transfers of the daemon (spec 016); absent = unobservable. */
  transferHistory?(): Promise<TransferredItem[]>;
  /** Zeroes the daemon counters (spec 016). */
  resetStats?(): Promise<void>;
  /** Unmounts every mount of the daemon (spec 016). */
  unmountAll?(): Promise<void>;
  /** Daemon bandwidth limit (spec 022); absent = unobservable. */
  bandwidth?(): Promise<BandwidthState>;
  /** Applies a bandwidth limit (spec 022). */
  setBandwidth?(rate: string): Promise<BandwidthState>;
}

/** Handle installed on `window` when the app runs in mock mode. */
export interface TransfersPanelMock {
  setSnapshot(snapshot: TransferSnapshot): void;
  setQuotas(quotas: Record<string, RemoteQuota | null>): void;
  setFailure(message: string | null): void;
  setHistory(history: TransferredItem[]): void;
  setActionFailure(message: string | null): void;
  setBandwidthState(state: BandwidthState | null): void;
  setBandwidthFailure(message: string | null): void;
  actionCalls(): { reset: number; unmountAll: number };
  refresh(): Promise<void>;
  stop(jobId: string): Promise<void>;
}

export interface TransfersStore {
  readonly snapshot: TransferSnapshot;
  readonly quotas: Record<string, RemoteQuota | null>;
  readonly error: string | null;
  /** True while a manual `refresh()` that started the request is in flight. */
  readonly refreshing: boolean;
  /** Completed transfers reported by the daemon (spec 016). */
  readonly history: TransferredItem[];
  /** Outcome of the last reset/unmount-all (spec 016). */
  readonly actionError: string | null;
  /** Which daemon-wide action is running, if any (spec 016). */
  readonly actionRunning: string | null;
  /** Daemon bandwidth limit, or null when unknown (spec 022). */
  readonly bandwidth: BandwidthState | null;
  /** Outcome of the last bandwidth action (spec 022). */
  readonly bandwidthError: string | null;
  /** Reads the limit once (panel open); never polled (spec 022). */
  loadBandwidth(): Promise<void>;
  /** Applies a rate and presents the canonical answer (spec 022). */
  applyBandwidth(rate: string): Promise<void>;
  refresh(): Promise<void>;
  /** Reads the completed transfers; an unobservable history stays empty. */
  loadHistory(): Promise<void>;
  /** Zeroes the counters, then refreshes (confirm in the UI first). */
  resetStats(): Promise<boolean>;
  /** Unmounts everything, then refreshes (confirm in the UI first). */
  unmountAll(): Promise<boolean>;
  /** Replaces the remotes whose quotas are loaded and refreshes. */
  setRemoteNames(names: readonly string[]): Promise<void>;
  /** Stops one job, then refreshes. Errors propagate to the caller. */
  stop(jobId: string): Promise<void>;
  /**
   * Silently polls transfers/quotas every `intervalMs` (default 2000).
   * Returns an idempotent stop function.
   */
  startAutoRefresh(intervalMs?: number): () => void;
}

declare global {
  interface Window {
    __transfersPanel?: TransfersPanelMock;
  }
}

const EMPTY_SNAPSHOT: TransferSnapshot = {
  transferring: [],
  running_jobs: [],
  finished_jobs: [],
  failed_jobs: [],
};

function cloneSnapshot(snapshot: TransferSnapshot): TransferSnapshot {
  return {
    transferring: snapshot.transferring.map((entry) => ({ ...entry })),
    running_jobs: [...snapshot.running_jobs],
    finished_jobs: [...snapshot.finished_jobs],
    failed_jobs: [...snapshot.failed_jobs],
  };
}

function cloneQuotas(
  quotas: Record<string, RemoteQuota | null>,
): Record<string, RemoteQuota | null> {
  return Object.fromEntries(
    Object.entries(quotas).map(([fs, quota]) => [fs, quota ? { ...quota } : null]),
  );
}

function sleep(ms: number): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, ms));
}

/** Deterministic in-memory client for mock mode and tests. */
export class MockTransfersClient implements TransfersClient {
  #snapshot: TransferSnapshot = cloneSnapshot(EMPTY_SNAPSHOT);
  #quotas: Record<string, RemoteQuota | null> = {};
  #failure: string | null = null;
  #delayMs = 0;
  #history: TransferredItem[] = [];
  #actionFailure: string | null = null;
  #resetCalls = 0;
  #unmountAllCalls = 0;
  #bandwidth: BandwidthState | null = null;
  #bandwidthFailure: string | null = null;

  setSnapshot(snapshot: TransferSnapshot): void {
    this.#snapshot = cloneSnapshot(snapshot);
  }

  setQuotas(quotas: Record<string, RemoteQuota | null>): void {
    this.#quotas = cloneQuotas(quotas);
  }

  setFailure(message: string | null): void {
    this.#failure = message;
  }

  setDelay(ms: number): void {
    this.#delayMs = ms;
  }

  setHistory(history: TransferredItem[]): void {
    this.#history = history.map((item) => ({ ...item }));
  }

  setActionFailure(message: string | null): void {
    this.#actionFailure = message;
  }

  async #gate(): Promise<void> {
    if (this.#delayMs > 0) await sleep(this.#delayMs);
    if (this.#failure !== null) throw new Error(this.#failure);
  }

  async listTransfers(): Promise<TransferSnapshot> {
    await this.#gate();
    return cloneSnapshot(this.#snapshot);
  }

  async transferHistory(): Promise<TransferredItem[]> {
    await this.#gate();
    return this.#history.map((item) => ({ ...item }));
  }

  async resetStats(): Promise<void> {
    await this.#gate();
    if (this.#actionFailure !== null) throw new Error(this.#actionFailure);
    this.#resetCalls += 1;
    this.#history = [];
  }

  async unmountAll(): Promise<void> {
    await this.#gate();
    if (this.#actionFailure !== null) throw new Error(this.#actionFailure);
    this.#unmountAllCalls += 1;
  }

  setBandwidthState(state: BandwidthState | null): void {
    this.#bandwidth = state === null ? null : { ...state };
  }

  setBandwidthFailure(message: string | null): void {
    this.#bandwidthFailure = message;
  }

  async bandwidth(): Promise<BandwidthState> {
    if (this.#bandwidthFailure !== null) throw new Error(this.#bandwidthFailure);
    return this.#bandwidth ?? { rate: 'off', bytesPerSecond: -1, tx: -1, rx: -1 };
  }

  async setBandwidth(rate: string): Promise<BandwidthState> {
    if (this.#bandwidthFailure !== null) throw new Error(this.#bandwidthFailure);
    this.#bandwidth = { rate, bytesPerSecond: 1, tx: 1, rx: 1 };
    return this.#bandwidth;
  }

  /** How many daemon-wide actions the mock really executed. */
  actionCalls(): { reset: number; unmountAll: number } {
    return { reset: this.#resetCalls, unmountAll: this.#unmountAllCalls };
  }

  async stopTransfer(jobId: string): Promise<void> {
    await this.#gate();
    if (!this.#snapshot.running_jobs.includes(jobId)) {
      throw new Error('unknown transfer job');
    }
    // Mock approximation: rows linked to the stopped job end with it (the
    // real daemon stops listing them); with a single running job the whole
    // transferring list ends, covering legacy fixtures without a job link.
    // In multi-job fixtures, unlinked rows stay — the mock cannot attribute
    // them to a job honestly. A stopped job is terminated, never reported
    // as finished or failed — mirroring the real client, which only
    // surfaces success completions and genuine (unstopped) failures.
    const wasSingleRunning = this.#snapshot.running_jobs.length === 1;
    this.#snapshot = {
      transferring: wasSingleRunning
        ? []
        : this.#snapshot.transferring.filter((entry) => entry.job_id !== jobId),
      running_jobs: this.#snapshot.running_jobs.filter((id) => id !== jobId),
      finished_jobs: this.#snapshot.finished_jobs,
      failed_jobs: this.#snapshot.failed_jobs,
    };
  }

  async remoteQuota(fs: string): Promise<RemoteQuota | null> {
    await this.#gate();
    const quota = this.#quotas[fs];
    return quota ? { ...quota } : null;
  }
}

export function createTransfersStore(
  client: TransfersClient,
  supports: (method: string) => boolean = () => true,
): TransfersStore {
  let snapshot = $state<TransferSnapshot>(cloneSnapshot(EMPTY_SNAPSHOT));
  let quotas = $state<Record<string, RemoteQuota | null>>({});
  let error = $state<string | null>(null);
  let refreshing = $state(false);
  let remoteNames: string[] = [];
  let timer: ReturnType<typeof setInterval> | null = null;
  let inFlight: Promise<void> | null = null;
  // Bumped whenever the remote-name set changes, so a refresh that started
  // before the change cannot present quotas for the previous set (same
  // revision discipline as the status store).
  let revision = 0;
  let history = $state<TransferredItem[]>([]);
  let actionError = $state<string | null>(null);
  let actionRunning = $state<string | null>(null);
  let bandwidth = $state<BandwidthState | null>(null);
  let bandwidthError = $state<string | null>(null);

  const stopAutoRefresh = (): void => {
    if (timer !== null) {
      clearInterval(timer);
      timer = null;
    }
  };

  function startAutoRefresh(intervalMs = 2000): () => void {
    if (timer !== null) return stopAutoRefresh;
    const tick = (): void => {
      void runRefresh(false).catch(() => {});
    };
    timer = setInterval(tick, intervalMs);
    tick();
    return stopAutoRefresh;
  }

  function clearPresentedState(reason: unknown): void {
    error = reason instanceof Error ? reason.message : String(reason);
    snapshot = cloneSnapshot(EMPTY_SNAPSHOT);
    quotas = {};
    // The history is kept on purpose: it is past data, not a claim about now.
  }

  async function loadAll(): Promise<{
    snapshot: TransferSnapshot;
    quotas: Record<string, RemoteQuota | null>;
  }> {
    const namesAtStart = [...remoteNames];
    const nextSnapshot = await client.listTransfers();
    const entries = await Promise.all(
      namesAtStart.map(
        async (fs) => [fs, await client.remoteQuota(fs)] as const,
      ),
    );
    return { snapshot: nextSnapshot, quotas: Object.fromEntries(entries) };
  }

  function runRefresh(markBusy: boolean): Promise<void> {
    if (inFlight !== null) return inFlight;
    if (markBusy) refreshing = true;
    const startedAt = revision;
    const attempt = (async (): Promise<void> => {
      try {
        const next = await loadAll();
        if (startedAt !== revision) return;
        snapshot = cloneSnapshot(next.snapshot);
        quotas = cloneQuotas(next.quotas);
        error = null;
        // The history rides the same poll but never fails the refresh.
        await loadHistory();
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

  async function setRemoteNames(names: readonly string[]): Promise<void> {
    const deduped = [...new Set(names)];
    if (deduped.join('\n') === remoteNames.join('\n')) return;
    remoteNames = deduped;
    revision += 1;
    if (inFlight !== null) await inFlight.catch(() => {});
    return runRefresh(true).catch(() => {});
  }

  async function stop(jobId: string): Promise<void> {
    await client.stopTransfer(jobId);
    if (inFlight !== null) await inFlight.catch(() => {});
    await runRefresh(true).catch(() => {});
  }

  async function loadHistory(): Promise<void> {
    // A hidden action is never called: the capability map gates the poll too.
    if (!supports('core/transferred') || !client.transferHistory) {
      history = [];
      return;
    }
    try {
      history = await client.transferHistory();
    } catch {
      // Unobservable history degrades to empty, never to invented rows.
      history = [];
    }
  }

  async function runAction(kind: 'reset' | 'unmount-all'): Promise<boolean> {
    if (actionRunning !== null) return false;
    actionRunning = kind;
    actionError = null;
    try {
      if (kind === 'reset' && !supports('core/stats-reset')) {
        actionError = 'reset unavailable';
        return false;
      }
      if (kind === 'unmount-all' && !supports('mount/unmountall')) {
        actionError = 'unmount-all unavailable';
        return false;
      }
      if (kind === 'reset') {
        if (!client.resetStats) {
          actionError = 'reset unavailable';
          return false;
        }
        await client.resetStats();
      } else {
        if (!client.unmountAll) {
          actionError = 'unmount-all unavailable';
          return false;
        }
        await client.unmountAll();
      }
      await runRefresh(true).catch(() => {});
      return true;
    } catch (cause) {
      actionError = cause instanceof Error ? cause.message : String(cause);
      return false;
    } finally {
      actionRunning = null;
    }
  }

  async function loadBandwidth(): Promise<void> {
    if (!client.bandwidth || !supports('core/bwlimit')) return;
    try {
      bandwidth = await client.bandwidth();
      bandwidthError = null;
    } catch (cause) {
      bandwidth = null;
      bandwidthError = cause instanceof Error ? cause.message : String(cause);
    }
  }

  let bandwidthBusy = false;

  async function applyBandwidth(rate: string): Promise<void> {
    const trimmed = rate.trim();
    if (trimmed === '' || !client.setBandwidth || bandwidthBusy) return;
    bandwidthBusy = true;
    bandwidthError = null;
    try {
      bandwidth = await client.setBandwidth(trimmed);
    } catch (cause) {
      bandwidthError = cause instanceof Error ? cause.message : String(cause);
    } finally {
      bandwidthBusy = false;
    }
  }

  function resetStats(): Promise<boolean> {
    return runAction('reset');
  }

  function unmountAll(): Promise<boolean> {
    return runAction('unmount-all');
  }

  return {
    get snapshot() {
      return snapshot;
    },
    get quotas() {
      return quotas;
    },
    get error() {
      return error;
    },
    get refreshing() {
      return refreshing;
    },
    get history() {
      return history;
    },
    get actionError() {
      return actionError;
    },
    get actionRunning() {
      return actionRunning;
    },
    get bandwidth() {
      return bandwidth;
    },
    get bandwidthError() {
      return bandwidthError;
    },
    loadBandwidth,
    applyBandwidth,
    refresh,
    loadHistory,
    resetStats,
    unmountAll,
    setRemoteNames,
    stop,
    startAutoRefresh,
  };
}
