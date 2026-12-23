/**
 * Remotes store for the desktop panel.
 *
 * This module performs no IO: the client is injected. The mock client returns
 * data supplied by the caller and uses a timer only to simulate latency.
 * No RC, credential, filesystem or Tauri access belongs here.
 */

import type {
  MountOptionsSchema,
  MountSelection,
  OAuthWizardState,
  RemoteDraft,
  RemoteLifecycleEntry,
} from '../api/remotes';
import type { UnmountQueueEntry } from '../api/unmount_queue';
import type { MountIntent, ReconcileOutcome } from '../api/mount_profile';
import type { ProviderSchema } from '../api/remotes';
import type { RemoteEntry } from '../api/operations';
import type { CheckReport, HashLine, PathMeasure } from '../api/file_tools';
import type { RemoteFeatures } from '../api/capabilities';

export interface RemotesClient {
  lifecycles(): Promise<RemoteLifecycleEntry[]>;
  remove(name: string): Promise<void>;
  create(draft: RemoteDraft): Promise<void>;
  update(name: string, parameters: Record<string, string>): Promise<void>;
  connect(name: string): Promise<void>;
  mountOptions(): Promise<MountOptionsSchema>;
  connectWithOptions(name: string, selections: MountSelection[]): Promise<void>;
  /** Pending uploads for one remote, or every mount when `name` is absent (spec 015). */
  unmountQueue?(name?: string): Promise<UnmountQueueEntry[]>;
  /** Brings one queued upload's expiry forward (spec 015). */
  bringUploadExpiryForward?(id: number): Promise<void>;
  /** Resolves with the unmounted mount point (FR-018). */
  disconnect(name: string): Promise<string>;
  /** The stored mount intents (spec 017); absent = no profile. */
  mountProfile?(): Promise<MountIntent[]>;
  /** The options one provider announces (spec 018); absent = free text. */
  providerOptions?(provider: string): Promise<ProviderSchema>;
  /** Records one intent (spec 017). */
  mountIntentSet?(remote: string, desired: boolean): Promise<void>;
  /** Restores the desired mounts once per session (spec 017). */
  mountReconcile?(): Promise<ReconcileOutcome[]>;
  /** Lists one remote directory (spec 020). */
  operationsList?(remote: string, path: string): Promise<RemoteEntry[]>;
  operationsMkdir?(remote: string, path: string): Promise<void>;
  operationsMove?(remote: string, src: string, dst: string): Promise<void>;
  operationsDelete?(remote: string, path: string): Promise<void>;
  operationsCopy?(remote: string, src: string, dstRemote: string, dst: string): Promise<void>;
  /** Backend features of one remote (spec 019/020). */
  remoteFeatures?(remote: string): Promise<RemoteFeatures>;
  /** Verifies two trees (spec 021). */
  verifyPaths?(remote: string, src: string, dstRemote: string, dst: string): Promise<CheckReport>;
  /** Hashes one path (spec 021). */
  hashPath?(remote: string, path: string, hashType: string): Promise<HashLine[]>;
  /** Measures one path (spec 021). */
  measurePath?(remote: string, path: string): Promise<PathMeasure>;
  /** Revokes one public link (spec 021). */
  revokeLink?(remote: string, path: string): Promise<void>;
  wizardStart(draft: RemoteDraft): Promise<OAuthWizardState>;
  wizardStatus(): Promise<OAuthWizardState>;
  wizardCancel(): Promise<{ ok: boolean; code: string }>;
  openAuthUrl(url: string): Promise<{ ok: boolean; code: string }>;
}

/** Observable wizard phase for the panel (spec 010 tranche 2). */
export type WizardPhase = 'idle' | 'starting' | 'running' | 'done' | 'failed';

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
  setWizardFailure(code: string | null): void;
  setOpenFailure(code: string | null): void;
  connect(name: string): Promise<void>;
  connectWithOptions(name: string, selections: MountSelection[]): Promise<void>;
  setMountOptions(schema: MountOptionsSchema): void;
  setProviderSchema(schema: ProviderSchema | null): void;
  lastCreated(): RemoteDraft | null;
  lastSelections(): MountSelection[];
  setUnmountQueue(entries: UnmountQueueEntry[]): void;
  expiryCalls(): number[];
  setMountProfile(profile: MountIntent[]): void;
  setReconcileOutcomes(outcomes: ReconcileOutcome[]): void;
  setEntries(entries: RemoteEntry[]): void;
  operationCalls(): string[];
  setCheckReport(report: CheckReport | null): void;
  setHashLines(lines: HashLine[]): void;
  setMeasure(measure: PathMeasure | null): void;
  setToolsFailure(message: string | null): void;
  reconcile(): Promise<void>;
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
  /** Reads the mount option schema; null on error (kept in `mountError`). */
  mountOptions(): Promise<MountOptionsSchema | null>;
  /** Mounts with changed options; same semantics as `connect`. */
  connectWithOptions(name: string, selections: MountSelection[]): Promise<boolean>;
  /**
   * Unmounts one remote; resolves with the mount point on success (so its
   * statuses can be invalidated) or null on a rejected/empty name or error.
   */
  disconnect(name: string): Promise<string | null>;
  /** The stored mount intents (spec 017). */
  readonly profile: MountIntent[];
  /** Outcomes of the startup reconciliation (spec 017). */
  readonly reconcileOutcomes: ReconcileOutcome[];
  /** Outcome of the last profile read or write (spec 017). */
  readonly profileError: string | null;
  /** Restores the desired mounts once, then refreshes (spec 017). */
  reconcileMounts(): Promise<void>;
  /** Remote whose browser is open, if any (spec 020). */
  readonly browserRemote: string | null;
  /** Current path inside the browser (spec 020). */
  readonly browserPath: string;
  /** Entries of the current path (spec 020). */
  readonly browserEntries: RemoteEntry[];
  /** Outcome of the last browser action (spec 020). */
  readonly browserError: string | null;
  /** True while a browser call is in flight (spec 020). */
  readonly browserBusy: boolean;
  /** Key of the armed destructive action, if any (spec 020). */
  readonly armedOperation: string | null;
  /** Measured scope of the armed delete, when it was measured (spec 020). */
  readonly armedMeasure: PathMeasure | null;
  /** Whether the backend announces the feature (fail-open) (spec 020). */
  browserSupports(feature: string): boolean;
  /** Whether `key` is the armed action of the current browser context (spec 020). */
  isArmed(key: string): boolean;
  /** Opens or closes the browser for one remote (spec 020). */
  toggleBrowser(remote: string): Promise<void>;
  /** Lists a path inside the open browser (spec 020). */
  browseTo(path: string): Promise<void>;
  /** Creates a folder (confirmed by the second call) (spec 020). */
  createFolder(name: string): Promise<void>;
  /** Deletes an entry (the second call executes) (spec 020). */
  deleteEntry(entry: RemoteEntry): Promise<void>;
  /** Copies an entry to a destination path (spec 020). */
  copyEntry(entry: RemoteEntry, destination: string): Promise<void>;
  /** Moves an entry to a destination path (the second call executes) (spec 020). */
  moveEntry(entry: RemoteEntry, destination: string): Promise<void>;
  /** Remote whose tools panel is open (spec 021). */
  readonly toolsRemote: string | null;
  readonly toolsPath: string;
  readonly toolsDst: string;
  readonly hashType: string;
  readonly checkReport: CheckReport | null;
  readonly hashLines: HashLine[];
  readonly measure: PathMeasure | null;
  readonly toolsError: string | null;
  readonly toolsBusy: boolean;
  readonly armedTools: string | null;
  /** Last successful tools action, fixed text (spec 021). */
  readonly toolsNotice: string | null;
  /** Backend features of the tools remote (spec 021). */
  readonly toolsFeatures: RemoteFeatures | null;
  /** Whether the backend announces a feature or hash (fail-open) (spec 021). */
  toolsSupports(feature: string): boolean;
  toggleTools(remote: string): void;
  setToolsPath(path: string): void;
  setToolsDst(path: string): void;
  setHashType(value: string): void;
  verifyPaths(): Promise<void>;
  hashPath(): Promise<void>;
  measurePath(): Promise<void>;
  revokeLink(): Promise<void>;
  /** The announced options of the last provider, or null (spec 018). */
  readonly providerSchema: ProviderSchema | null;
  /** Values typed in the dynamic form (spec 018). */
  readonly providerValues: Record<string, string>;
  /** Last provider-schema failure, fixed text (spec 018). */
  readonly providerError: string | null;
  /** Notice about discarded values when the provider changed (spec 018). */
  readonly providerNotice: string | null;
  /** Reads the provider options, caching per provider (spec 018). */
  loadProviderSchema(provider: string): Promise<void>;
  /** Records one typed value (spec 018). */
  setProviderValue(name: string, value: string): void;
  /** The typed parameters for the create call (spec 018). */
  providerParameters(): Record<string, string>;
  /** Pending uploads of an open unmount warning, or null (spec 015). */
  readonly unmountWarning: UnmountQueueEntry[] | null;
  /** Whether the observed drain is polling (spec 015). */
  readonly drainRunning: boolean;
  /** Whether the last drain exhausted its timeout (spec 015). */
  readonly drainTimedOut: boolean;
  /** Milliseconds since the drain started or was renewed (spec 015). */
  readonly drainElapsedMs: number;
  /** Waits for the queue to empty, polling with a renewable timeout. */
  startDrain(): Promise<void>;
  /** Restarts the timeout after it expired (keep waiting). */
  renewDrain(): void;
  /** Closes the warning without unmounting. */
  cancelUnmount(): void;
  /** Unmounts despite pending uploads (native behaviour). */
  confirmUnmount(): Promise<string | null>;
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
  /** Current OAuth wizard phase (spec 010 tranche 2). */
  readonly wizardPhase: WizardPhase;
  /** Loopback authorization URL while running, when exposed. */
  readonly wizardAuthUrl: string | null;
  /** Closed code/message of the last wizard failure, if any. */
  readonly wizardError: string | null;
  /** Starts an OAuth wizard flow; a second call while active joins it. */
  startOAuthWizard(draft: RemoteDraft): Promise<void>;
  /** Polls the active flow once; a no-op for background polls when idle. */
  refreshOAuthWizard(): Promise<void>;
  /** Cancels the active flow, if any. */
  cancelOAuthWizard(): Promise<void>;
  /** Opens the current authorization URL in the browser. */
  openOAuthAuthUrl(): Promise<void>;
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
  #mountOptions: MountOptionsSchema = { vfs: [], mount: [] };
  #lastSelections: MountSelection[] = [];
  #unmountQueue: UnmountQueueEntry[] = [];
  #expiryCalls: number[] = [];
  #mountProfile: MountIntent[] = [];
  #entries: RemoteEntry[] = [];
  #operationFailure: string | null = null;
  #operationCalls: string[] = [];
  #checkReport: CheckReport | null = null;
  #hashLines: HashLine[] = [];
  #measure: PathMeasure | null = null;
  #toolsFailure: string | null = null;
  #providerSchema: ProviderSchema | null = null;
  #lastCreated: RemoteDraft | null = null;
  #reconcileOutcomes: ReconcileOutcome[] = [];
  #stickyQueue = false;
  #unmountQueueFailure: string | null = null;
  #removeFailure: string | null = null;
  #createFailure: string | null = null;
  #updateFailure: string | null = null;
  #connectFailure: string | null = null;
  #disconnectFailure: string | null = null;
  #wizardName: string | null = null;
  #wizardPolls = 0;
  #wizardFailure: string | null = null;
  #openFailure: string | null = null;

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

  /** Makes wizardStart report the given closed code as failed (test seam). */
  setWizardFailure(code: string | null): void {
    this.#wizardFailure = code;
  }

  /** Makes openAuthUrl report the given closed code as failed (test seam). */
  setOpenFailure(code: string | null): void {
    this.#openFailure = code;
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
    this.#lastCreated = {
      name: draft.name.trim(),
      provider: draft.provider,
      parameters: { ...draft.parameters },
    };
    const name = draft.name.trim();
    this.#remotes = [
      ...this.#remotes.filter((remote) => remote.name !== name),
      { name, lifecycle: 'Disconnected' },
    ];
  }

  /** Draft received by the last `create` (spec 018). */
  lastCreated(): RemoteDraft | null {
    return this.#lastCreated === null
      ? null
      : {
          ...this.#lastCreated,
          parameters: { ...this.#lastCreated.parameters },
        };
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

  async mountOptions(): Promise<MountOptionsSchema> {
    return { vfs: [...this.#mountOptions.vfs], mount: [...this.#mountOptions.mount] };
  }

  async connectWithOptions(name: string, selections: MountSelection[]): Promise<void> {
    if (this.#connectFailure !== null) {
      throw new Error(this.#connectFailure);
    }
    this.#lastSelections = selections.map((selection) => ({ ...selection }));
    await this.connect(name);
  }

  /** Replaces the schema the mock serves. */
  setMountOptions(schema: MountOptionsSchema): void {
    this.#mountOptions = { vfs: [...schema.vfs], mount: [...schema.mount] };
  }

  /** Selections received by the last `connectWithOptions`. */
  lastSelections(): MountSelection[] {
    return this.#lastSelections.map((selection) => ({ ...selection }));
  }

  /** Replaces the queue the mock reports (spec 015). */
  setUnmountQueue(entries: UnmountQueueEntry[]): void {
    this.#unmountQueue = entries.map((entry) => ({
      ...entry,
      items: entry.items.map((item) => ({ ...item })),
    }));
  }

  /** Ids whose expiry the dialog brought forward (spec 015). */
  expiryCalls(): number[] {
    return [...this.#expiryCalls];
  }

  /** Keeps queued items after an expiry request (to exercise the timeout). */
  setStickyQueue(sticky: boolean): void {
    this.#stickyQueue = sticky;
  }

  /** Makes the queue unobservable (to exercise the drain error path). */
  setUnmountQueueFailure(message: string | null): void {
    this.#unmountQueueFailure = message;
  }

  /** Replaces the profile the mock serves (spec 017). */
  setMountProfile(profile: MountIntent[]): void {
    this.#mountProfile = profile.map((intent) => ({ ...intent }));
  }

  /** Replaces the reconciliation outcomes the mock serves (spec 017). */
  setReconcileOutcomes(outcomes: ReconcileOutcome[]): void {
    this.#reconcileOutcomes = outcomes.map((outcome) => ({ ...outcome }));
  }

  /** Replaces the provider schema the mock serves (spec 018). */
  setProviderSchema(schema: ProviderSchema | null): void {
    this.#providerSchema = schema;
  }

  async providerOptions(): Promise<ProviderSchema> {
    if (this.#providerSchema === null) throw new Error('provider options unavailable');
    return this.#providerSchema;
  }

  setEntries(entries: RemoteEntry[]): void {
    this.#entries = entries.map((entry) => ({ ...entry }));
  }

  setOperationFailure(message: string | null): void {
    this.#operationFailure = message;
  }

  operationCalls(): string[] {
    return [...this.#operationCalls];
  }

  async operationsList(_remote: string, path: string): Promise<RemoteEntry[]> {
    this.#operationCalls.push(`list:${path}`);
    if (this.#operationFailure !== null) throw new Error(this.#operationFailure);
    return this.#entries.map((entry) => ({ ...entry }));
  }

  async operationsMkdir(_remote: string, path: string): Promise<void> {
    this.#operationCalls.push(`mkdir:${path}`);
    if (this.#operationFailure !== null) throw new Error(this.#operationFailure);
  }

  async operationsMove(_remote: string, src: string, dst: string): Promise<void> {
    this.#operationCalls.push(`move:${src}->${dst}`);
    if (this.#operationFailure !== null) throw new Error(this.#operationFailure);
  }

  async operationsDelete(_remote: string, path: string): Promise<void> {
    this.#operationCalls.push(`delete:${path}`);
    if (this.#operationFailure !== null) throw new Error(this.#operationFailure);
  }

  async operationsCopy(_remote: string, src: string, dstRemote: string, dst: string): Promise<void> {
    this.#operationCalls.push(`copy:${src}->${dstRemote}:${dst}`);
    if (this.#operationFailure !== null) throw new Error(this.#operationFailure);
  }

  setCheckReport(report: CheckReport | null): void {
    this.#checkReport = report;
  }

  setHashLines(lines: HashLine[]): void {
    this.#hashLines = lines.map((line) => ({ ...line }));
  }

  setMeasure(measure: PathMeasure | null): void {
    this.#measure = measure;
  }

  setToolsFailure(message: string | null): void {
    this.#toolsFailure = message;
  }

  async verifyPaths(): Promise<CheckReport> {
    if (this.#toolsFailure !== null) throw new Error(this.#toolsFailure);
    return this.#checkReport ?? { hashType: '', success: true, status: 'no differences found', differ: [], missingOnSrc: [], missingOnDst: [], errors: [] };
  }

  async hashPath(): Promise<HashLine[]> {
    if (this.#toolsFailure !== null) throw new Error(this.#toolsFailure);
    return this.#hashLines.map((line) => ({ ...line }));
  }

  async measurePath(): Promise<PathMeasure> {
    if (this.#toolsFailure !== null) throw new Error(this.#toolsFailure);
    return this.#measure ?? { count: 0, bytes: 0, sizeless: 0 };
  }

  async revokeLink(): Promise<void> {
    if (this.#toolsFailure !== null) throw new Error(this.#toolsFailure);
    this.#operationCalls.push('revoke-link');
  }

  async remoteFeatures(remote: string): Promise<RemoteFeatures> {
    return { name: remote, features: ['Move', 'Copy', 'CanHaveEmptyDirectories', 'PublicLink'], hashes: ['md5', 'sha1'] };
  }

  async mountProfile(): Promise<MountIntent[]> {
    return this.#mountProfile.map((intent) => ({ ...intent }));
  }

  async mountIntentSet(remote: string, desired: boolean): Promise<void> {
    const existing = this.#mountProfile.find((intent) => intent.remote === remote);
    if (existing) {
      existing.desired = desired;
      existing.updatedAt += 1;
    } else {
      this.#mountProfile.push({ remote, desired, updatedAt: 1 });
    }
  }

  async mountReconcile(): Promise<ReconcileOutcome[]> {
    return this.#reconcileOutcomes.map((outcome) => ({ ...outcome }));
  }

  async unmountQueue(): Promise<UnmountQueueEntry[]> {
    if (this.#unmountQueueFailure !== null) {
      throw new Error(this.#unmountQueueFailure);
    }
    return this.#unmountQueue.map((entry) => ({
      ...entry,
      items: entry.items.map((item) => ({ ...item })),
    }));
  }

  async bringUploadExpiryForward(id: number): Promise<void> {
    this.#expiryCalls.push(id);
    if (this.#stickyQueue) return;
    this.#unmountQueue = this.#unmountQueue.map((entry) => {
      const items = entry.items.filter((item) => item.id !== id);
      return {
        ...entry,
        items,
        itemCount: items.length,
        totalBytes: items.reduce((total, item) => total + item.size, 0),
      };
    });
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

  async wizardStart(draft: RemoteDraft): Promise<OAuthWizardState> {
    if (this.#wizardFailure !== null) {
      return { status: 'failed', authUrl: null, code: this.#wizardFailure };
    }
    if (this.#wizardName !== null) {
      return { status: 'failed', authUrl: null, code: 'already_running' };
    }
    this.#wizardName = draft.name.trim();
    this.#wizardPolls = 0;
    return {
      status: 'running',
      authUrl: 'http://127.0.0.1:53682/auth?state=mock-wizard',
      code: 'started',
    };
  }

  async wizardStatus(): Promise<OAuthWizardState> {
    if (this.#wizardName === null) {
      return { status: 'idle', authUrl: null, code: 'ok' };
    }
    this.#wizardPolls += 1;
    if (this.#wizardPolls >= 2) {
      const name = this.#wizardName;
      this.#wizardName = null;
      if (!this.#remotes.some((remote) => remote.name === name)) {
        this.#remotes = [...this.#remotes, { name, lifecycle: 'Disconnected' }];
      }
      return { status: 'done', authUrl: null, code: 'ok' };
    }
    return {
      status: 'running',
      authUrl: 'http://127.0.0.1:53682/auth?state=mock-wizard',
      code: 'ok',
    };
  }

  async wizardCancel(): Promise<{ ok: boolean; code: string }> {
    if (this.#wizardName === null) {
      return { ok: false, code: 'not_running' };
    }
    this.#wizardName = null;
    return { ok: true, code: 'cancelled' };
  }

  async openAuthUrl(url: string): Promise<{ ok: boolean; code: string }> {
    if (this.#openFailure !== null) {
      return { ok: false, code: this.#openFailure };
    }
    if (!url.startsWith('http://127.0.0.1:53682/') || /\s/.test(url)) {
      return { ok: false, code: 'invalid_url' };
    }
    return { ok: true, code: 'opened' };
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
  let wizardPhase = $state<WizardPhase>('idle');
  let wizardAuthUrl = $state<string | null>(null);
  let wizardError = $state<string | null>(null);
  let wizardInFlight: Promise<void> | null = null;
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

  async function loadProviderSchema(provider: string): Promise<void> {
    const target = provider.trim();
    // Every entry invalidates older requests, including the cache hit and the
    // clear: two in-flight reads can resolve out of order and the last one wins.
    const revision = ++providerRevision;
    if (target === '') {
      providerSchema = null;
      providerValues = {};
      providerError = null;
      providerNotice = null;
      return;
    }
    if (providerSchema?.name === target) return;
    try {
      const schema = (await client.providerOptions?.(target)) ?? null;
      if (revision !== providerRevision) return;
      const discarded = providerSchema !== null && Object.keys(providerValues).length > 0;
      providerSchema = schema;
      providerValues = {};
      providerError = null;
      providerNotice = discarded ? 'os valores do provedor anterior foram descartados' : null;
    } catch {
      if (revision !== providerRevision) return;
      providerSchema = null;
      providerValues = {};
      providerError = 'opções do provedor indisponíveis';
    }
  }

  function setProviderValue(name: string, value: string): void {
    providerValues = { ...providerValues, [name]: value };
  }

  /** The typed parameters for the create call (spec 018). */
  function providerParameters(): Record<string, string> {
    const parameters: Record<string, string> = {};
    for (const option of providerSchema?.options ?? []) {
      const value = (providerValues[option.name] ?? '').trim();
      if (value !== '') parameters[option.name] = value;
    }
    return parameters;
  }

  async function loadProfile(): Promise<void> {
    if (!client.mountProfile) {
      profile = [];
      return;
    }
    try {
      profile = await client.mountProfile();
    } catch {
      // An unreadable profile is an honest empty list, never invented intent.
      profile = [];
    }
  }

  async function recordIntent(remote: string, desired: boolean): Promise<void> {
    if (!client.mountIntentSet) return;
    try {
      await client.mountIntentSet(remote, desired);
      profileError = null;
      await loadProfile();
    } catch (cause) {
      // The mount action already succeeded: report the profile failure
      // without pretending the intent was stored.
      profileError = cause instanceof Error ? cause.message : String(cause);
    }
  }

  async function reconcileMounts(): Promise<void> {
    if (!client.mountReconcile) return;
    try {
      reconcileOutcomes = await client.mountReconcile();
      profileError = null;
    } catch (cause) {
      reconcileOutcomes = [];
      profileError = cause instanceof Error ? cause.message : String(cause);
    }
    await loadProfile();
    await runRefresh(true).catch(() => {});
  }

  /** Whether `key` is the armed action of the current browser context. */
  function isArmed(key: string): boolean {
    return browserRemote !== null && armedOperation === `${browserRemote}:${key}`;
  }

  function joinRemotePath(base: string, name: string): string {
    const clean = name.trim();
    if (clean === '') return base;
    return base === '' ? clean : `${base}/${clean}`;
  }

  function browserSupports(feature: string): boolean {
    if (browserFeatures === null) return true;
    return browserFeatures.features.includes(feature);
  }

  async function toggleBrowser(remote: string): Promise<void> {
    if (browserRemote === remote) {
      browserRemote = null;
      browserEntries = [];
      browserFeatures = null;
      browserError = null;
      return;
    }
    armedOperation = null;
    browserRemote = remote;
    browserPath = '';
    browserEntries = [];
    browserFeatures = null;
    browserError = null;
    if (client.remoteFeatures) {
      try {
        browserFeatures = await client.remoteFeatures(remote);
      } catch {
        // Unknown features stay fail-open: nothing is hidden.
        browserFeatures = null;
      }
    }
    await browseTo('');
  }

  async function browseTo(path: string): Promise<void> {
    const remote = browserRemote;
    if (remote === null) return;
    armedOperation = null;
    browserBusy = true;
    browserError = null;
    try {
      browserEntries = (await client.operationsList?.(remote, path)) ?? [];
      browserPath = path;
    } catch (cause) {
      browserEntries = [];
      browserError = cause instanceof Error ? cause.message : String(cause);
    } finally {
      browserBusy = false;
    }
  }

  async function runBrowser(
    key: string,
    action: (remote: string) => Promise<void>,
    options: { reload?: boolean; confirm?: boolean } = {},
  ): Promise<void> {
    const remote = browserRemote;
    if (remote === null || browserBusy) return;
    // The remote is part of the key: an armed action never crosses contexts.
    const fullKey = `${remote}:${key}`;
    if ((options.confirm ?? true) && armedOperation !== fullKey) {
      armedOperation = fullKey;
      armedMeasure = null;
      return;
    }
    armedOperation = null;
    browserBusy = true;
    browserError = null;
    try {
      await action(remote);
      if (options.reload ?? true) await browseTo(browserPath);
    } catch (cause) {
      browserError = cause instanceof Error ? cause.message : String(cause);
    } finally {
      browserBusy = false;
    }
  }

  async function createFolder(name: string): Promise<void> {
    const target = joinRemotePath(browserPath, name);
    await runBrowser(
      `mkdir:${target}`,
      async (remote) => {
        await client.operationsMkdir?.(remote, target);
      },
      { confirm: false },
    );
  }

  async function deleteEntry(entry: RemoteEntry): Promise<void> {
    const remote = browserRemote;
    if (remote === null || browserBusy) return;
    const key = `${remote}:delete:${entry.path}`;
    if (armedOperation !== key) {
      // `operations/delete` on a directory removes its whole tree, so the
      // first click measures the target and only the second one deletes.
      // A failed measure disarms instead of deleting blind.
      browserBusy = true;
      browserError = null;
      try {
        const measure = await client.measurePath?.(remote, entry.path);
        armedOperation = key;
        armedMeasure = measure ?? null;
      } catch (cause) {
        armedOperation = null;
        armedMeasure = null;
        browserError = cause instanceof Error ? cause.message : String(cause);
      } finally {
        browserBusy = false;
      }
      return;
    }
    await runBrowser(`delete:${entry.path}`, async (remote) => {
      await client.operationsDelete?.(remote, entry.path);
    });
  }

  async function copyEntry(entry: RemoteEntry, destination: string): Promise<void> {
    const dst = destination.trim();
    if (dst === '') return;
    await runBrowser(
      `copy:${entry.path}:${dst}`,
      async (remote) => {
        await client.operationsCopy?.(remote, entry.path, remote, dst);
      },
      { reload: false, confirm: false },
    );
  }

  async function moveEntry(entry: RemoteEntry, destination: string): Promise<void> {
    const dst = destination.trim();
    if (dst === '') return;
    await runBrowser(`move:${entry.path}:${dst}`, async (remote) => {
      await client.operationsMove?.(remote, entry.path, dst);
    });
  }

  function toggleTools(remote: string): void {
    toolsRemote = toolsRemote === remote ? null : remote;
    checkReport = null;
    hashLines = [];
    measure = null;
    toolsError = null;
    toolsNotice = null;
    armedTools = null;
    toolsFeatures = null;
    if (toolsRemote !== null && client.remoteFeatures) {
      void client
        .remoteFeatures(remote)
        .then((features) => {
          // A slow answer for a remote already left must not stick.
          if (toolsRemote !== remote) return;
          toolsFeatures = features;
          if (features.hashes.length > 0 && !features.hashes.includes(hashType)) {
            hashType = features.hashes[0];
          }
        })
        .catch(() => {
          // Unknown features stay fail-open: nothing is hidden.
          toolsFeatures = null;
        });
    }
  }

  /** Whether the backend announces a feature or a hash (fail-open). */
  function toolsSupports(feature: string): boolean {
    const announced = toolsFeatures;
    if (announced === null) return true;
    if (feature.startsWith('hash:')) return announced.hashes.includes(feature.slice(5));
    return announced.features.includes(feature);
  }

  function setToolsPath(path: string): void {
    toolsPath = path;
  }

  function setToolsDst(path: string): void {
    toolsDst = path;
  }

  function setHashType(value: string): void {
    hashType = value;
  }

  async function verifyPaths(): Promise<void> {
    const remote = toolsRemote;
    if (remote === null || toolsBusy) return;
    toolsBusy = true;
    toolsError = null;
    toolsNotice = null;
    try {
      checkReport = (await client.verifyPaths?.(remote, toolsPath, remote, toolsDst)) ?? null;
    } catch (cause) {
      // A failure clears the presented report: stale numbers never sit next
      // to an error.
      checkReport = null;
      toolsError = cause instanceof Error ? cause.message : String(cause);
    } finally {
      toolsBusy = false;
    }
  }

  async function hashPath(): Promise<void> {
    const remote = toolsRemote;
    if (remote === null || toolsBusy) return;
    toolsBusy = true;
    toolsError = null;
    toolsNotice = null;
    try {
      hashLines = (await client.hashPath?.(remote, toolsPath, hashType)) ?? [];
    } catch (cause) {
      hashLines = [];
      toolsError = cause instanceof Error ? cause.message : String(cause);
    } finally {
      toolsBusy = false;
    }
  }

  async function measurePath(): Promise<void> {
    const remote = toolsRemote;
    if (remote === null || toolsBusy) return;
    toolsBusy = true;
    toolsError = null;
    toolsNotice = null;
    try {
      measure = (await client.measurePath?.(remote, toolsPath)) ?? null;
    } catch (cause) {
      measure = null;
      toolsError = cause instanceof Error ? cause.message : String(cause);
    } finally {
      toolsBusy = false;
    }
  }

  async function revokeLink(): Promise<void> {
    const remote = toolsRemote;
    if (remote === null || toolsBusy) return;
    const key = `revoke:${toolsPath}`;
    if (armedTools !== key) {
      armedTools = key;
      return;
    }
    armedTools = null;
    toolsBusy = true;
    toolsError = null;
    try {
      await client.revokeLink?.(remote, toolsPath);
      toolsNotice = 'link revogado';
    } catch (cause) {
      toolsNotice = null;
      toolsError = cause instanceof Error ? cause.message : String(cause);
    } finally {
      toolsBusy = false;
    }
  }

  async function mountWith(
    name: string,
    action: (target: string) => Promise<void>,
  ): Promise<boolean> {
    if (mounting !== null) return false;

    const target = name.trim();
    if (target === '') {
      mountError = 'remote name is required';
      return false;
    }

    mounting = target;
    mountError = null;
    try {
      await action(target);
      revision += 1;
      if (inFlight !== null) await inFlight;
      await runRefresh(true);
      hooks.onConnected?.(target);
      await recordIntent(target, true);
      return true;
    } catch (cause) {
      mountError = cause instanceof Error ? cause.message : String(cause);
      return false;
    } finally {
      mounting = null;
    }
  }

  async function connect(name: string): Promise<boolean> {
    return mountWith(name, (target) => client.connect(target));
  }

  async function connectWithOptions(
    name: string,
    selections: MountSelection[],
  ): Promise<boolean> {
    return mountWith(name, (target) => client.connectWithOptions(target, selections));
  }

  let mountOptionsInFlight: Promise<MountOptionsSchema> | null = null;

  async function mountOptions(): Promise<MountOptionsSchema | null> {
    mountError = null;
    try {
      mountOptionsInFlight ??= client.mountOptions().finally(() => {
        mountOptionsInFlight = null;
      });
      return await mountOptionsInFlight;
    } catch (cause) {
      mountError = cause instanceof Error ? cause.message : String(cause);
      return null;
    }
  }

  const DRAIN_TIMEOUT_MS = 30_000;

  let unmountWarning = $state<UnmountQueueEntry[] | null>(null);
  let drainRunning = $state(false);
  let drainTimedOut = $state(false);
  let drainElapsedMs = $state(0);
  let pendingUnmount: string | null = null;
  let drainDeadline = 0;
  let drainTimer: ReturnType<typeof setInterval> | null = null;
  let drainStarted = 0;
  let drainPolling = false;
  let drainSeq = 0;
  let profile = $state<MountIntent[]>([]);
  let reconcileOutcomes = $state<ReconcileOutcome[]>([]);
  let profileError = $state<string | null>(null);
  let browserRemote = $state<string | null>(null);
  let browserPath = $state('');
  let browserEntries = $state<RemoteEntry[]>([]);
  let browserError = $state<string | null>(null);
  let browserBusy = $state(false);
  let browserFeatures = $state<RemoteFeatures | null>(null);
  let armedOperation = $state<string | null>(null);
  let armedMeasure = $state<PathMeasure | null>(null);
  let toolsRemote = $state<string | null>(null);
  let toolsPath = $state('');
  let toolsDst = $state('');
  let hashType = $state('md5');
  let checkReport = $state<CheckReport | null>(null);
  let hashLines = $state<HashLine[]>([]);
  let measure = $state<PathMeasure | null>(null);
  let toolsError = $state<string | null>(null);
  let toolsBusy = $state(false);
  let armedTools = $state<string | null>(null);
  let toolsFeatures = $state<RemoteFeatures | null>(null);
  let toolsNotice = $state<string | null>(null);
  let providerSchema = $state<ProviderSchema | null>(null);
  let providerValues = $state<Record<string, string>>({});
  let providerError = $state<string | null>(null);
  let providerNotice = $state<string | null>(null);
  let providerRevision = 0;

  function stopDrain(): void {
    if (drainTimer !== null) {
      clearInterval(drainTimer);
      drainTimer = null;
    }
    drainRunning = false;
    drainPolling = false;
  }

  /** Reads the queue; `null` means it is not observable (never "empty"). */
  async function snapshotQueue(name: string): Promise<UnmountQueueEntry[] | null> {
    try {
      // A client without the queue capability is an unobservable queue:
      // keep the native behaviour, never claim it was saved.
      return (await client.unmountQueue?.(name)) ?? null;
    } catch {
      return null;
    }
  }

  async function disconnect(name: string): Promise<string | null> {
    if (mounting !== null) return null;

    const target = name.trim();
    if (target === '') {
      mountError = 'remote name is required';
      return null;
    }

    // spec 015: warn before an unmount can drop pending uploads.
    const queue = await snapshotQueue(target);
    if (queue !== null && queue.some((entry) => entry.itemCount > 0)) {
      stopDrain();
      pendingUnmount = target;
      unmountWarning = queue;
      drainTimedOut = false;
      drainElapsedMs = 0;
      return null;
    }
    return performDisconnect(target);
  }

  async function performDisconnect(target: string): Promise<string | null> {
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
      await recordIntent(target, false);
      return mountPoint;
    } catch (cause) {
      mountError = cause instanceof Error ? cause.message : String(cause);
      return null;
    } finally {
      mounting = null;
    }
  }

  async function drainTick(): Promise<void> {
    const target = pendingUnmount;
    if (target === null || !drainRunning || drainPolling) return;
    drainPolling = true;
    try {
      const queue = await snapshotQueue(target);
      drainElapsedMs = Date.now() - drainStarted;
      if (queue !== null) {
        const complete = queue.every((entry) => entry.observable);
        const pending = queue.reduce((total, entry) => total + entry.itemCount, 0);
        if (pending > 0) unmountWarning = queue.filter((entry) => entry.itemCount > 0);
        // Only an observably empty queue counts as drained; an unreadable
        // mount keeps waiting until the deadline.
        if (complete && pending === 0) {
          await confirmUnmount();
          return;
        }
      }
      // An unobservable poll keeps waiting until the deadline: it must never
      // count as drained (the user did not choose to unmount).
      if (Date.now() >= drainDeadline) {
        stopDrain();
        drainTimedOut = true;
      }
    } finally {
      drainPolling = false;
    }
  }

  async function startDrain(): Promise<void> {
    if (drainRunning || pendingUnmount === null) return;
    const target = pendingUnmount;
    const seq = ++drainSeq;
    drainRunning = true;
    drainTimedOut = false;
    drainStarted = Date.now();
    drainDeadline = drainStarted + DRAIN_TIMEOUT_MS;
    drainElapsedMs = 0;
    // Accelerate the expiry of everything queued now; best effort only.
    for (const entry of unmountWarning ?? []) {
      for (const item of entry.items) {
        try {
          await client.bringUploadExpiryForward?.(item.id);
        } catch {
          // The drain still observes the queue; a refused expiry only delays it.
        }
      }
    }
    // Cancel or confirm may have run while the expiry calls were awaited:
    // never install a timer for a session that is already closed (the
    // sequence number keeps a reopened session from adopting the old one).
    if (!drainRunning || pendingUnmount !== target || seq !== drainSeq) return;
    drainTimer = setInterval(() => void drainTick(), 1000);
  }

  function renewDrain(): void {
    if (pendingUnmount === null) return;
    drainTimedOut = false;
    drainElapsedMs = 0;
    drainStarted = Date.now();
    drainDeadline = drainStarted + DRAIN_TIMEOUT_MS;
    if (!drainRunning) void startDrain();
  }

  function cancelUnmount(): void {
    stopDrain();
    pendingUnmount = null;
    unmountWarning = null;
    drainTimedOut = false;
    drainElapsedMs = 0;
  }

  async function confirmUnmount(): Promise<string | null> {
    const target = pendingUnmount;
    stopDrain();
    pendingUnmount = null;
    unmountWarning = null;
    drainTimedOut = false;
    drainElapsedMs = 0;
    return target === null ? null : performDisconnect(target);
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

  function wizardFailureText(cause: unknown): string {
    return cause instanceof Error ? cause.message : String(cause);
  }

  async function startOAuthWizard(draft: RemoteDraft): Promise<void> {
    if (wizardPhase === 'starting' || wizardPhase === 'running') return;
    wizardPhase = 'starting';
    wizardError = null;
    wizardAuthUrl = null;
    // Normalize at the store boundary (A3): provider types are
    // case-sensitive in the daemon, so casing/spacing typed by the
    // user must not reach it raw.
    const normalized: RemoteDraft = {
      name: draft.name.trim(),
      provider: draft.provider.trim().toLowerCase(),
      parameters: draft.parameters,
    };
    try {
      const result = await client.wizardStart(normalized);
      if (result.status === 'running') {
        wizardPhase = 'running';
        wizardAuthUrl = result.authUrl;
      } else if (result.status === 'done') {
        wizardPhase = 'done';
        await runRefresh(false);
      } else {
        wizardPhase = 'failed';
        wizardError = result.code;
      }
    } catch (cause) {
      wizardPhase = 'failed';
      wizardError = wizardFailureText(cause);
    }
  }

  function refreshOAuthWizard(): Promise<void> {
    if (wizardPhase !== 'starting' && wizardPhase !== 'running') {
      return Promise.resolve();
    }
    if (wizardInFlight !== null) return wizardInFlight;
    const attempt = (async (): Promise<void> => {
      try {
        const result = await client.wizardStatus();
        if (result.status === 'running') {
          wizardPhase = 'running';
          wizardAuthUrl = result.authUrl ?? wizardAuthUrl;
        } else if (result.status === 'done') {
          wizardPhase = 'done';
          wizardAuthUrl = null;
          await runRefresh(false);
        } else if (result.status === 'failed') {
          wizardPhase = 'failed';
          wizardError = result.code;
          // Keep the last auth URL: after `open_failed` the user can still
          // copy it and open the page manually (spec 011 US2).
        } else {
          wizardPhase = 'idle';
          wizardAuthUrl = null;
        }
      } catch (cause) {
        wizardPhase = 'failed';
        wizardError = wizardFailureText(cause);
        // Same as above: the URL is loopback state, not a secret, and it
        // is the only way out when the browser cannot be opened.
      } finally {
        wizardInFlight = null;
      }
    })();
    wizardInFlight = attempt;
    return attempt;
  }

  async function cancelOAuthWizard(): Promise<void> {
    try {
      await client.wizardCancel();
    } catch {
      // Cancellation is best-effort: local phase resets regardless.
    }
    wizardPhase = 'idle';
    wizardAuthUrl = null;
  }

  async function openOAuthAuthUrl(): Promise<void> {
    if (wizardAuthUrl === null) return;
    try {
      const result = await client.openAuthUrl(wizardAuthUrl);
      if (!result.ok) wizardError = result.code;
    } catch (cause) {
      wizardError = wizardFailureText(cause);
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
    connectWithOptions,
    mountOptions,
    disconnect,
    get unmountWarning() {
      return unmountWarning;
    },
    get drainRunning() {
      return drainRunning;
    },
    get drainTimedOut() {
      return drainTimedOut;
    },
    get drainElapsedMs() {
      return drainElapsedMs;
    },
    startDrain,
    renewDrain,
    cancelUnmount,
    confirmUnmount,
    get profile() {
      return profile;
    },
    get reconcileOutcomes() {
      return reconcileOutcomes;
    },
    get profileError() {
      return profileError;
    },
    reconcileMounts,
    get browserRemote() {
      return browserRemote;
    },
    get browserPath() {
      return browserPath;
    },
    get browserEntries() {
      return browserEntries;
    },
    get browserError() {
      return browserError;
    },
    get browserBusy() {
      return browserBusy;
    },
    get armedOperation() {
      return armedOperation;
    },
    get armedMeasure() {
      // The measure only describes the armed action; never leak a stale one.
      return armedOperation === null ? null : armedMeasure;
    },
    browserSupports,
    isArmed,
    toggleBrowser,
    browseTo,
    createFolder,
    deleteEntry,
    copyEntry,
    moveEntry,
    get toolsRemote() {
      return toolsRemote;
    },
    get toolsPath() {
      return toolsPath;
    },
    get toolsDst() {
      return toolsDst;
    },
    get hashType() {
      return hashType;
    },
    get checkReport() {
      return checkReport;
    },
    get hashLines() {
      return hashLines;
    },
    get measure() {
      return measure;
    },
    get toolsError() {
      return toolsError;
    },
    get toolsBusy() {
      return toolsBusy;
    },
    get armedTools() {
      return armedTools;
    },
    get toolsNotice() {
      return toolsNotice;
    },
    get toolsFeatures() {
      return toolsFeatures;
    },
    toolsSupports,
    toggleTools,
    setToolsPath,
    setToolsDst,
    setHashType,
    verifyPaths,
    hashPath,
    measurePath,
    revokeLink,
    get providerSchema() {
      return providerSchema;
    },
    get providerValues() {
      return providerValues;
    },
    get providerError() {
      return providerError;
    },
    get providerNotice() {
      return providerNotice;
    },
    loadProviderSchema,
    setProviderValue,
    providerParameters,
    get wizardPhase() {
      return wizardPhase;
    },
    get wizardAuthUrl() {
      return wizardAuthUrl;
    },
    get wizardError() {
      return wizardError;
    },
    startOAuthWizard,
    refreshOAuthWizard,
    cancelOAuthWizard,
    openOAuthAuthUrl,
    startAutoRefresh,
  };
}
