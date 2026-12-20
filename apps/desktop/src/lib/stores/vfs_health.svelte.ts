/**
 * VFS health store for the desktop panel (spec 013).
 *
 * This module performs no IO: the client is injected. The store follows the
 * status-store discipline: single-flight refreshes, background polls never
 * toggle `refreshing`, and a failed refresh clears the presented entries so
 * stale numbers are never shown as current.
 */

import type { VfsHealth } from '../api/vfs_health';

export interface VfsHealthClient {
  query(): Promise<VfsHealth[]>;
}

/** Handle installed on `window` when the app runs in mock mode. */
export interface VfsHealthPanelMock {
  setEntries(entries: VfsHealth[]): void;
  setFailure(message: string | null): void;
  setDelay(ms: number): void;
  refresh(): Promise<void>;
}

export interface VfsHealthStore {
  readonly entries: VfsHealth[];
  readonly error: string | null;
  /** True while a manual `refresh()` that started the request is in flight. */
  readonly refreshing: boolean;
  refresh(): Promise<void>;
  /**
   * Silently polls every `intervalMs` (default 2000). Returns an idempotent
   * stop function.
   */
  startAutoRefresh(intervalMs?: number): () => void;
}

declare global {
  interface Window {
    __vfsHealth?: VfsHealthPanelMock;
  }
}

function cloneEntries(entries: VfsHealth[]): VfsHealth[] {
  return entries.map((entry) => ({
    ...entry,
    cache: { ...entry.cache },
    disk: { ...entry.disk },
  }));
}

function sleep(ms: number): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, ms));
}

/** Deterministic in-memory client for mock mode and tests. */
export class MockVfsHealthClient implements VfsHealthClient {
  #entries: VfsHealth[] = [];
  #failure: string | null = null;
  #delayMs = 0;

  setEntries(entries: VfsHealth[]): void {
    this.#entries = cloneEntries(entries);
  }

  setFailure(message: string | null): void {
    this.#failure = message;
  }

  setDelay(ms: number): void {
    this.#delayMs = ms;
  }

  async query(): Promise<VfsHealth[]> {
    if (this.#delayMs > 0) await sleep(this.#delayMs);
    if (this.#failure !== null) throw new Error(this.#failure);
    return cloneEntries(this.#entries);
  }
}

/** Creates the reactive store bound to one client. */
export function createVfsHealthStore(client: VfsHealthClient): VfsHealthStore {
  let entries = $state<VfsHealth[]>([]);
  let error = $state<string | null>(null);
  let refreshing = $state(false);
  let inFlight: Promise<void> | null = null;

  // All callers share one query. Only manual refreshes toggle `refreshing`,
  // so background polls stay invisible to the UI.
  function runRefresh(markBusy: boolean): Promise<void> {
    if (inFlight !== null) return inFlight;

    if (markBusy) refreshing = true;

    const attempt = (async (): Promise<void> => {
      try {
        const next = await client.query();
        entries = next;
        error = null;
      } catch (cause) {
        entries = [];
        error = cause instanceof Error ? cause.message : 'vfs health unavailable';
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

  function startAutoRefresh(intervalMs = 2000): () => void {
    let stopped = false;
    void runRefresh(false).catch(() => {});
    const timer = setInterval(() => {
      if (stopped) return;
      void runRefresh(false).catch(() => {});
    }, intervalMs);
    return () => {
      if (stopped) return;
      stopped = true;
      clearInterval(timer);
    };
  }

  return {
    get entries() {
      return entries;
    },
    get error() {
      return error;
    },
    get refreshing() {
      return refreshing;
    },
    refresh,
    startAutoRefresh,
  };
}
