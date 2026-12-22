<script lang="ts">
  import { onMount, untrack } from 'svelte';
  import { listen } from '@tauri-apps/api/event';
  import BrandMark from './lib/design/BrandMark.svelte';
  import Icon from './lib/design/Icon.svelte';
  import ThemeToggle from './lib/design/ThemeToggle.svelte';
  import StatusBar from './lib/components/StatusBar.svelte';
  import RemoteManager from './lib/components/RemoteManager.svelte';
  import OverlayNotice from './lib/components/OverlayNotice.svelte';
  import OverlaySetup from './lib/components/OverlaySetup.svelte';
  import OverlayHosts from './lib/components/OverlayHosts.svelte';
  import PathManager from './lib/components/PathManager.svelte';
  import FirstRunSetup from './lib/components/FirstRunSetup.svelte';
  import DaemonClosePrompt from './lib/components/DaemonClosePrompt.svelte';
  import { createTauriStatusClient, discoverPaths } from './lib/api/tauri';
  import { normalizePaths, replacePathsInLocation } from './lib/paths';
  import {
    connectRemote,
    connectRemoteWithOptions,
    createRemote,
    disconnectRemote,
    oauthWizardCancel,
    oauthWizardStart,
    oauthWizardStatus,
    openOAuthUrl,
    queryMountOptions,
    queryProviderOptions,
    remoteLifecycles,
    removeRemote,
    updateRemote,
  } from './lib/api/remotes';
  import { bringUploadExpiryForward, queryUnmountQueue } from './lib/api/unmount_queue';
  import { queryCapabilities, queryRemoteFeatures } from './lib/api/capabilities';
  import { queryBandwidth, setBandwidth } from './lib/api/bwlimit';
  import { createCapabilitiesStore, MockCapabilitiesClient } from './lib/stores/capabilities.svelte';
  import {
    mountIntentSet,
    mountProfileGet,
    mountReconcile,
  } from './lib/api/mount_profile';
  import {
    hashRemotePath,
    measureRemotePath,
    revokePublicLink,
    verifyRemotePaths,
  } from './lib/api/file_tools';
  import {
    listRemoteEntries,
    remoteCopy,
    remoteDelete,
    remoteMkdir,
    remoteMove,
  } from './lib/api/operations';
  import {
    cancelCopy,
    confirmCopy,
    listTransfers,
    pendingCopyRequest,
    remoteQuota,
    stopTransfer as stopTransferRpc,
  } from './lib/api/parity';
  import TransfersPanel from './lib/components/TransfersPanel.svelte';
  import VfsHealthPanel from './lib/components/VfsHealthPanel.svelte';
  import {
    MockVfsHealthClient,
    createVfsHealthStore,
    type VfsHealthClient,
    type VfsHealthPanelMock,
  } from './lib/stores/vfs_health.svelte';
  import { queryVfsHealth } from './lib/api/vfs_health';
  import {
    MockTransfersClient,
    createTransfersStore,
    type TransfersClient,
    type TransfersPanelMock,
  } from './lib/stores/transfers.svelte';
  import {
    queryTransferHistory,
    resetTransferStats,
    unmountAllRemotes,
  } from './lib/api/transfer_history';
  import { overlaySupport } from './lib/api/overlay';
  import { installDolphinOverlay, removeDolphinOverlay } from './lib/api/overlay_setup';
  import {
    installPythonOverlay,
    pythonOverlayInstalled,
    removePythonOverlay,
  } from './lib/api/overlay_python_setup';
  import { overlayAvailability } from './lib/api/overlay_availability';
  import {
    MockStatusClient,
    createStatusStore,
    type StatusClient,
    type StatusPanelMock,
  } from './lib/stores/status.svelte';
  import {
    MockRemotesClient,
    createRemotesStore,
    type RemotesClient,
    type RemotesPanelMock,
  } from './lib/stores/remotes.svelte';
  import {
    MockOverlaySupportClient,
    createOverlaySupportStore,
    type OverlaySupportClient,
    type OverlayPanelMock,
  } from './lib/stores/overlay.svelte';
  import {
    MockOverlaySetupClient,
    createOverlaySetupStore,
    type OverlaySetupClient,
    type OverlaySetupPanelMock,
  } from './lib/stores/overlay_setup.svelte';
  import {
    MockOverlayAvailabilityClient,
    createOverlayAvailabilityStore,
    type OverlayAvailabilityClient,
    type OverlayAvailabilityPanelMock,
  } from './lib/stores/overlay_availability.svelte';
  import {
    fetchSetupDiagnostics,
    resolveCloseDecision,
    runSetupGenerateCredential,
    runSetupProvisionBinary,
    runSetupStartDaemon,
    runSetupStopDaemon,
    type SetupClient,
  } from './lib/api/setup';
  import {
    MockSetupClient,
    createSetupStore,
    type SetupPanelMock,
  } from './lib/stores/setup.svelte';

  interface Props {
    initialPaths?: string[];
  }

  let { initialPaths = [] }: Props = $props();

  const params =
    typeof window === 'undefined' ? new URLSearchParams() : new URLSearchParams(window.location.search);
  const isMock = params.get('mock') === '1';

  let closeQuestionOpen = $state(false);
  let closeQuestionBusy = $state(false);
  let closeDecisionRecorded = $state<boolean | null>(null);

  async function resolveCloseQuestion(keepDaemon: boolean) {
    if (isMock) {
      closeDecisionRecorded = keepDaemon;
      closeQuestionOpen = false;
      return;
    }
    closeQuestionBusy = true;
    try {
      await resolveCloseDecision(keepDaemon);
      closeQuestionOpen = false;
    } catch {
      // Fixed secret-free failure from the bridge: keep the question open.
    } finally {
      closeQuestionBusy = false;
    }
  }

  const mockStatusClient = new MockStatusClient();
  const statusClient: StatusClient = isMock ? mockStatusClient : createTauriStatusClient();
  const statusStore = createStatusStore(statusClient, untrack(() => initialPaths));

  let paths = $derived(statusStore.paths);

  // Spec 006 picker: a download-copy parked by the file-manager broker is
  // confirmed here, in the app, so the destination never travels through
  // the shell plugin. Mock mode never polls IPC.
  let pendingCopy = $state<string | null>(null);
  let copyDestination = $state('');
  let copyAllowOverwrite = $state(false);
  let copyError = $state<string | null>(null);
  let copyBusy = $state(false);
  let copyInput = $state<HTMLInputElement | null>(null);

  // The picker is a non-modal dialog: it takes focus when it appears and
  // Esc dismisses it, but the panel behind it stays interactive by design.
  $effect(() => {
    if (pendingCopy && copyInput) copyInput.focus();
  });

  let pendingPollSeq = 0;

  async function pollPendingCopy(): Promise<void> {
    const seq = ++pendingPollSeq;
    try {
      const next = await pendingCopyRequest();
      if (seq !== pendingPollSeq) return;
      if (next === null) {
        // Expired or cancelled elsewhere: clear the form with the request.
        pendingCopy = null;
        copyDestination = '';
        copyAllowOverwrite = false;
        copyError = null;
      } else {
        if (next !== pendingCopy) {
          // A replacement request without an intervening null must not
          // inherit the previous file's typed destination or checkbox.
          copyDestination = '';
          copyAllowOverwrite = false;
          copyError = null;
        }
        pendingCopy = next;
      }
    } catch {
      if (seq !== pendingPollSeq) return;
      // Transient IPC failure keeps the visible picker (and its error)
      // instead of silently discarding the user's entered destination.
    }
  }

  async function confirmPendingCopy(): Promise<void> {
    copyBusy = true;
    copyError = null;
    try {
      await confirmCopy(copyDestination, copyAllowOverwrite);
      pendingCopy = null;
      copyDestination = '';
      copyAllowOverwrite = false;
      void statusStore.forceRefresh();
    } catch (error) {
      copyError =
        error instanceof Error && error.message ? error.message : 'Não foi possível copiar o arquivo.';
    } finally {
      copyBusy = false;
    }
  }

  async function cancelPendingCopy(): Promise<void> {
    copyError = null;
    try {
      await cancelCopy();
    } catch {
      // Cancelling is local dismissal first: the parked request also
      // expires broker-side, so a failed cancel still closes the picker.
    }
    pendingCopy = null;
    copyDestination = '';
    copyAllowOverwrite = false;
  }

  function changePaths(next: readonly string[]): void {
    const normalized = normalizePaths(next);
    void statusStore.setPaths(normalized);
    replacePathsInLocation(normalized);
  }

  const mockCapabilitiesClient = new MockCapabilitiesClient();
  const capabilitiesClient = isMock
    ? mockCapabilitiesClient
    : { capabilities: queryCapabilities };
  const capabilitiesStore = createCapabilitiesStore(capabilitiesClient);

  const mockRemotesClient = new MockRemotesClient();
  const remotesClient: RemotesClient = isMock
    ? mockRemotesClient
    : {
        lifecycles: remoteLifecycles,
        remove: removeRemote,
        create: createRemote,
        update: updateRemote,
        connect: connectRemote,
        connectWithOptions: connectRemoteWithOptions,
        mountOptions: queryMountOptions,
        providerOptions: queryProviderOptions,
        unmountQueue: queryUnmountQueue,
        bringUploadExpiryForward,
        mountProfile: mountProfileGet,
        mountIntentSet,
        mountReconcile,
        operationsList: listRemoteEntries,
        operationsMkdir: remoteMkdir,
        operationsMove: remoteMove,
        operationsDelete: remoteDelete,
        operationsCopy: remoteCopy,
        remoteFeatures: queryRemoteFeatures,
        verifyPaths: (remote, src, dstRemote, dst) =>
          verifyRemotePaths(remote, src, dstRemote, dst),
        hashPath: (remote, path, hashType) => hashRemotePath(remote, path, hashType),
        measurePath: (remote, path) => measureRemotePath(remote, path),
        revokeLink: (remote, path) => revokePublicLink(remote, path),
        disconnect: disconnectRemote,
        wizardStart: oauthWizardStart,
        wizardStatus: oauthWizardStatus,
        wizardCancel: oauthWizardCancel,
        openAuthUrl: openOAuthUrl,
      };
  // FR-018: after an unmount the statuses under the mount point are no longer
  // current (invalidate, never keep old values); after a mount, refresh now
  // instead of waiting for the next poll so the panel converges within 5 s.
  const remotesStore = createRemotesStore(remotesClient, {
    onDisconnected: (mountPoint) => statusStore.invalidateUnder(mountPoint),
    onConnected: () => {
      statusStore.clearInvalidation();
      void statusStore.forceRefresh();
    },
  });

  const mockOverlayClient = new MockOverlaySupportClient();
  const overlayClient: OverlaySupportClient = isMock
    ? mockOverlayClient
    : { support: overlaySupport };
  const overlayStore = createOverlaySupportStore(overlayClient);

  const mockOverlaySetupClient = new MockOverlaySetupClient({
    // Mock parity: the support mock follows the setup mock, so the e2e never
    // flips capability by hand.
    onInstalled: () =>
      mockOverlayClient.setSupport({
        ...(overlayStore.support ?? { percentage: false }),
        available: true,
        badge: true,
      }),
    onRemoved: () =>
      mockOverlayClient.setSupport({
        ...(overlayStore.support ?? { percentage: false }),
        available: false,
        badge: false,
      }),
  });
  const overlaySetupClient: OverlaySetupClient = isMock
    ? mockOverlaySetupClient
    : { install: installDolphinOverlay, remove: removeDolphinOverlay };
  const overlayPythonSetupClient: OverlaySetupClient = isMock
    ? new MockOverlaySetupClient({}, 9)
    : {
        install: installPythonOverlay,
        remove: removePythonOverlay,
        installed: pythonOverlayInstalled,
      };
  // After an install/removal the capability state changed on disk: re-read it.
  const mockOverlayAvailabilityClient = new MockOverlayAvailabilityClient();
  const overlayAvailabilityClient: OverlayAvailabilityClient = isMock
    ? mockOverlayAvailabilityClient
    : { list: overlayAvailability };
  const overlayAvailabilityStore = createOverlayAvailabilityStore(overlayAvailabilityClient);

  const mockTransfersClient = new MockTransfersClient();
  const transfersClient: TransfersClient = isMock
    ? mockTransfersClient
    : {
        listTransfers,
        stopTransfer: stopTransferRpc,
        remoteQuota,
        transferHistory: queryTransferHistory,
        bandwidth: queryBandwidth,
        setBandwidth,
        resetStats: resetTransferStats,
        unmountAll: unmountAllRemotes,
      };
  const transfersStore = createTransfersStore(transfersClient, capabilitiesStore.supports);

  const mockVfsHealthClient = new MockVfsHealthClient();
  const vfsHealthClient: VfsHealthClient = isMock
    ? mockVfsHealthClient
    : { query: queryVfsHealth };
  const vfsHealthStore = createVfsHealthStore(vfsHealthClient);

  // Spec 009: first-run diagnostics gate. `?mock=1&setup=1` seeds the
  // deterministic not-ready payload; production reads the bridge. The
  // mode latches on the first load: a later recheck that turns ready
  // shows the success orientation inside the setup surface instead of
  // swapping surfaces mid-session (no RC client exists in this window).
  const mockSetupClient = new MockSetupClient(params.get('setup') !== '1');
  const setupClient: SetupClient = isMock
    ? mockSetupClient
    : {
        diagnostics: fetchSetupDiagnostics,
        generateCredential: runSetupGenerateCredential,
        provisionBinary: runSetupProvisionBinary,
        startDaemon: runSetupStartDaemon,
        stopDaemon: runSetupStopDaemon,
      };
  const setupStore = createSetupStore(setupClient);
  let setupMode = $state(false);
  // The gate exists only in a browser runtime: SSR renders (and the
  // SSR unit tests built on them) keep the pre-009 first paint, while
  // the client starts unresolved and shows the loading surface until
  // the first diagnostics load settles (ACR PR #596 ADVISORY-3).
  let setupResolved = $state(typeof window === 'undefined');

  // Quota loading follows the remote list: whenever the remotes store
  // changes names, the transfers store reloads quotas for exactly those.
  $effect(() => {
    const names = remotesStore.remotes.map((remote) => remote.name);
    void transfersStore.setRemoteNames(names);
  });

  const overlayPythonSetupStore = createOverlaySetupStore(overlayPythonSetupClient, {
    onChanged: () => {
      void overlayAvailabilityStore.refresh();
    },
  });

  const overlaySetupStore = createOverlaySetupStore(overlaySetupClient, {
    onChanged: () => {
      void overlayStore.refresh();
      void overlayAvailabilityStore.refresh();
    },
  });

  let visible = $derived(statusStore.visibleStatuses);
  let uploading = $derived(
    visible.filter(
      (status) =>
        status.state === 'Uploading' ||
        status.state === 'PendingUpload' ||
        status.state === 'Partial',
    ).length,
  );
  let failures = $derived(
    visible.filter((status) => status.state === 'Error' || status.state === 'Disconnected').length,
  );
  let stale = $derived(statusStore.statuses.filter((status) => status.stale === true).length);

  // The deterministic mock handles exist only for `?mock=1`; production never
  // silently falls back to them.
  onMount(() => {
    if (isMock) {
      window.__closePrompt = {
        open: () => {
          closeQuestionOpen = true;
        },
        decision: () => closeDecisionRecorded,
      };
      const panel: StatusPanelMock = {
        setStatuses: (statuses) => mockStatusClient.setStatuses(statuses),
        setDelay: (ms) => mockStatusClient.setDelay(ms),
        setFailure: (message) => mockStatusClient.setFailure(message),
        refresh: () => statusStore.refresh(),
      };
      window.__statusPanel = panel;

      const remotesPanel: RemotesPanelMock = {
        setRemotes: (remotes) => mockRemotesClient.setRemotes(remotes),
        setDelay: (ms) => mockRemotesClient.setDelay(ms),
        setRemoveFailure: (message) => mockRemotesClient.setRemoveFailure(message),
        setCreateFailure: (message) => mockRemotesClient.setCreateFailure(message),
        setUpdateFailure: (message) => mockRemotesClient.setUpdateFailure(message),
        refresh: () => remotesStore.refresh(),
        remove: (name) => mockRemotesClient.remove(name),
        setConnectFailure: (message) => mockRemotesClient.setConnectFailure(message),
        setDisconnectFailure: (message) => mockRemotesClient.setDisconnectFailure(message),
        setWizardFailure: (code) => mockRemotesClient.setWizardFailure(code),
        setOpenFailure: (code) => mockRemotesClient.setOpenFailure(code),
        connect: (name) => mockRemotesClient.connect(name),
        connectWithOptions: (name, selections) =>
          mockRemotesClient.connectWithOptions(name, selections),
        setMountOptions: (schema) => mockRemotesClient.setMountOptions(schema),
        setProviderSchema: (schema) => mockRemotesClient.setProviderSchema(schema),
        lastCreated: () => mockRemotesClient.lastCreated(),
        lastSelections: () => mockRemotesClient.lastSelections(),
        setUnmountQueue: (entries) => mockRemotesClient.setUnmountQueue(entries),
        expiryCalls: () => mockRemotesClient.expiryCalls(),
        setMountProfile: (profile) => mockRemotesClient.setMountProfile(profile),
        setReconcileOutcomes: (outcomes) => mockRemotesClient.setReconcileOutcomes(outcomes),
        reconcile: () => remotesStore.reconcileMounts(),
        setEntries: (entries) => mockRemotesClient.setEntries(entries),
        setCheckReport: (report) => mockRemotesClient.setCheckReport(report),
        setHashLines: (lines) => mockRemotesClient.setHashLines(lines),
        setMeasure: (measure) => mockRemotesClient.setMeasure(measure),
        setToolsFailure: (message) => mockRemotesClient.setToolsFailure(message),
        operationCalls: () => mockRemotesClient.operationCalls(),
        disconnect: (name) => mockRemotesClient.disconnect(name),
      };
      window.__remotesPanel = remotesPanel;

      const overlayPanel: OverlayPanelMock = {
        setSupport: (support) => mockOverlayClient.setSupport(support),
        refresh: () => overlayStore.refresh(),
      };
      window.__overlayPanel = overlayPanel;

      const overlaySetupPanel: OverlaySetupPanelMock = {
        setFailure: (message) => mockOverlaySetupClient.setFailure(message),
      };
      window.__overlaySetupPanel = overlaySetupPanel;

      const overlayAvailabilityPanel: OverlayAvailabilityPanelMock = {
        setHosts: (hosts) => mockOverlayAvailabilityClient.setHosts(hosts),
        setFailure: (message) => mockOverlayAvailabilityClient.setFailure(message),
        refresh: () => overlayAvailabilityStore.refresh(),
      };
      window.__overlayAvailabilityPanel = overlayAvailabilityPanel;

      const transfersPanel: TransfersPanelMock = {
        setSnapshot: (snapshot) => mockTransfersClient.setSnapshot(snapshot),
        setQuotas: (quotas) => mockTransfersClient.setQuotas(quotas),
        setFailure: (message) => mockTransfersClient.setFailure(message),
        setHistory: (history) => mockTransfersClient.setHistory(history),
        setActionFailure: (message) => mockTransfersClient.setActionFailure(message),
        setBandwidthState: (state) => mockTransfersClient.setBandwidthState(state),
        setBandwidthFailure: (message) => mockTransfersClient.setBandwidthFailure(message),
        actionCalls: () => mockTransfersClient.actionCalls(),
        refresh: () => transfersStore.refresh(),
        stop: (jobId) => transfersStore.stop(jobId),
      };
      window.__transfersPanel = transfersPanel;

      const vfsHealthPanel: VfsHealthPanelMock = {
        setEntries: (entries) => mockVfsHealthClient.setEntries(entries),
        setFailure: (message) => mockVfsHealthClient.setFailure(message),
        setDelay: (ms) => mockVfsHealthClient.setDelay(ms),
        refresh: () => vfsHealthStore.refresh(),
      };
      window.__vfsHealth = vfsHealthPanel;

      const setupPanel: SetupPanelMock = {
        setDiagnostics: (diagnostics) => mockSetupClient.setDiagnostics(diagnostics),
        setFailure: (message) => mockSetupClient.setFailure(message),
        refresh: () => setupStore.refresh(),
      };
      window.__setupPanel = setupPanel;
    }

    // Spec 009 gate: nothing (overlay reads, discovery, 2 s polls,
    // broker picker) fires before the first diagnostics load resolves.
    // A failed or not-ready load latches the setup surface; the ready
    // branch below then starts every main loop exactly as before
    // (ACR PR #596 ADVISORY-3: no main frame/IPC before the gate).
    let mainCleanup: (() => void) | undefined;
    void setupStore.refresh().then(() => {
      setupResolved = true;
      if (!setupStore.diagnostics?.ready) {
        setupMode = true;
        return;
      }
      void overlayStore.refresh();
      void overlayAvailabilityStore.refresh();
      void overlayPythonSetupStore.refreshInstalled();

      // Without an explicit `paths` parameter (and outside mock mode), discover
      // the mount's visible entries (top level plus one level deep) once so a
      // fresh launch monitors real files instead of an empty panel. Explicit
      // paths always win, mock
      // mode never calls IPC, and a discovery failure leaves the manual path
      // editor as the working fallback.
      if (!isMock && untrack(() => initialPaths).length === 0) {
        void discoverPaths()
          .then((found) => {
            // An explicit path typed while discovery was in flight always wins:
            // only apply the result when the store is still empty.
            if (found.length > 0 && statusStore.paths.length === 0) changePaths(found);
          })
          .catch(() => {});
      }

      const stopAutoRefresh = statusStore.startAutoRefresh(2000);
      // Removal is explicit, but a mount change must surface within the 5 s
      // contract (FR-018). Polling every 2 s leaves margin for the RC latency;
      // the store single-flights and stays silent.
      const stopRemotesRefresh = remotesStore.startAutoRefresh(2000);
      const stopTransfersRefresh = transfersStore.startAutoRefresh(2000);
      const stopVfsHealthRefresh = vfsHealthStore.startAutoRefresh(2000);
      let pendingCopyTimer: ReturnType<typeof setInterval> | undefined;
      if (!isMock) {
        void pollPendingCopy();
        pendingCopyTimer = setInterval(() => {
          void pollPendingCopy();
        }, 2000);
      }
      mainCleanup = () => {
        if (pendingCopyTimer) clearInterval(pendingCopyTimer);
        stopVfsHealthRefresh();
        stopTransfersRefresh();
        stopRemotesRefresh();
        stopAutoRefresh();
      };
    });
    return () => {
      mainCleanup?.();
    };
  });

  // Startup reconciliation of the mount profile (spec 017): the backend
  // claims it once per session, so a second call cannot remount what the
  // user unmounted during the session.
  onMount(() => {
    void (async () => {
      await capabilitiesStore.load();
      if (isMock) return;
      // A daemon that cannot list mounts is not reconciled: no hidden call.
      if (
        capabilitiesStore.supports('mount/listmounts') &&
        capabilitiesStore.supports('mount/mount')
      ) {
        void remotesStore.reconcileMounts();
      }
    })();
  });

  // The daemon close question is a window-level event (spec 011 FR-006):
  // mock mode never talks to Tauri, so Playwright stays unaffected.
  onMount(() => {
    if (isMock) return;
    let unlisten: (() => void) | undefined;
    void listen('daemon-close-question', () => {
      closeQuestionOpen = true;
    }).then((fn) => {
      unlisten = fn;
    });
    return () => unlisten?.();
  });
</script>

<svelte:head>
  <title>VFS Observatory — rclone</title>
  <meta
    name="description"
    content="Observatório local do estado de cache e upload do rclone: arquivos, remotes e sinais em um só painel."
  />
</svelte:head>

{#if !setupResolved}
  <div class="frame frame--setup">
    <main class="workspace workspace--setup" id="status">
      <p class="text-text-muted" data-testid="setup-loading">Verificando…</p>
    </main>
  </div>
{:else if setupMode}
  <div class="frame frame--setup">
    <main class="workspace workspace--setup" id="status">
      <FirstRunSetup setup={setupStore} />
    </main>
  </div>
{:else}
<div class="frame">
  <a class="ds-skip-link" href="#status">Pular para os arquivos</a>

  <aside class="rail" aria-label="Navegação principal">
    <a class="brand" href="/" aria-label="VFS Observatory rclone · controle local, início">
      <BrandMark />
      <span class="brand__copy">
        <span class="brand__name">VFS Observatory</span>
        <span class="brand__sub">rclone · controle local</span>
      </span>
    </a>

    <nav class="rail__nav" aria-label="Seções">
      <a class="rail__link" href="#status" aria-current="page">
        <Icon name="pulse" size={17} />
        <span>Visão geral</span>
      </a>
    </nav>

    <div class="rail__spacer"></div>

    <section class="rail__block" aria-label="Ambiente">
      <span class="rail__label">Ambiente</span>
      <span class="ds-badge" data-tone="success">
        <span class="ds-state-dot"></span>
        RC loopback
      </span>
      <span class="rail__hint">Somente leitura · estado no rclone</span>
    </section>

    <div class="rail__footer">
      <ThemeToggle />
      <span class="rail__signature">MDMV · local-first</span>
    </div>
  </aside>

  <main class="workspace" id="status">
    <header class="topbar">
      <div class="topbar__intro">
        <h1>Arquivos monitorados</h1>
        <p>O estado canônico do VFS, sem interpretar respostas cruas do RC.</p>
      </div>
      <div class="topbar__telemetry" aria-label="Resumo do ciclo atual">
        <div class="ds-metric">
          <span class="ds-metric__value">{visible.length}</span>
          <span class="ds-metric__label">monitorados</span>
        </div>
        <div class="ds-metric">
          <span class="ds-metric__value">{uploading}</span>
          <span class="ds-metric__label">em voo</span>
        </div>
        <div class="ds-metric">
          <span class="ds-metric__value">{failures}</span>
          <span class="ds-metric__label">falhas</span>
        </div>
        <div class="ds-metric">
          <span class="ds-metric__value" data-testid="status-metric-stale">{stale}</span>
          <span class="ds-metric__label">obsoletos</span>
        </div>
      </div>
    </header>

    <div class="cycle" aria-hidden="true">
      <span class="cycle__dot"></span>
      <span>polling de 2 s</span>
      <span class="cycle__line"></span>
      <span>p95 alvo ≤ 5 s</span>
    </div>

    <StatusBar store={statusStore} />
  </main>

  <aside class="aside" aria-label="Configuração e contexto">
    <RemoteManager store={remotesStore} supports={capabilitiesStore.supports} />
    <TransfersPanel store={transfersStore} supports={capabilitiesStore.supports} />
    <VfsHealthPanel store={vfsHealthStore} />
    <OverlayNotice store={overlayStore} />
    <OverlaySetup support={overlayStore} setup={overlaySetupStore} pythonSetup={overlayPythonSetupStore} />
    <OverlayHosts store={overlayAvailabilityStore} />
    <PathManager paths={paths} onchange={changePaths} />

    <section class="ds-panel method" aria-labelledby="method-title">
      <div class="ds-panel__header">
        <h2 class="ds-panel__title" id="method-title">
          <Icon name="link" size={16} />
          Como funciona
        </h2>
      </div>
      <div class="ds-panel__body method__body">
        <p>
          O painel consulta o endpoint RC em loopback e converte o payload para um modelo canônico.
          Remotes, cache e uploads continuam pertencendo ao rclone.
        </p>
        <dl class="method__list">
          <div>
            <dt>Fonte</dt>
            <dd><code>127.0.0.1</code> · Basic auth</dd>
          </div>
          <div>
            <dt>Contrato</dt>
            <dd>fork ou upstream</dd>
          </div>
          <div>
            <dt>Escrita</dt>
            <dd>nenhuma</dd>
          </div>
        </dl>
      </div>
    </section>
  </aside>

  {#if pendingCopy}
    <div class="copy-picker ds-panel" role="dialog" tabindex="-1" aria-labelledby="copy-picker-title" onkeydown={(event) => { if (event.key === 'Escape') void cancelPendingCopy(); }}>
      <div class="ds-panel__header">
        <h2 class="ds-panel__title" id="copy-picker-title">Baixar cópia</h2>
      </div>
      <div class="ds-panel__body copy-picker__body">
        <p>
          Arquivo selecionado no gerenciador:
          <code>{pendingCopy}</code>
        </p>
        <label for="copy-destination">Destino local</label>
        <input
          id="copy-destination"
          bind:this={copyInput}
          class="copy-picker__input"
          type="text"
          bind:value={copyDestination}
          placeholder="/caminho/para/destino"
          autocomplete="off"
        />
        <label class="copy-picker__overwrite">
          <input type="checkbox" bind:checked={copyAllowOverwrite} />
          Substituir o destino se já existir
        </label>
        {#if copyError}
          <p class="copy-picker__error" role="alert">{copyError}</p>
        {/if}
        <div class="copy-picker__actions">
          <button type="button" disabled={copyBusy} onclick={() => void confirmPendingCopy()}>
            Copiar
          </button>
          <button type="button" disabled={copyBusy} onclick={() => void cancelPendingCopy()}>
            Cancelar
          </button>
        </div>
      </div>
    </div>
  {/if}
</div>
{/if}

<DaemonClosePrompt
  open={closeQuestionOpen}
  busy={closeQuestionBusy}
  onresolve={(keep) => void resolveCloseQuestion(keep)}
/>

<style>
  .workspace > :global(*),
  .aside > :global(*) {
    flex-shrink: 0;
  }

  .frame {
    display: grid;
    grid-template-columns: var(--ds-rail-width) minmax(0, 1fr) var(--ds-aside-width);
    grid-template-rows: minmax(0, 1fr);
    height: 100dvh;
    max-width: var(--ds-content-max);
    margin: 0 auto;
    overflow: hidden;
  }

  /* Spec 009 pre-flight: a single centered column for the diagnostics
     panel — the three-column frame would squeeze it into the rail track.
     Two classes on purpose: the responsive `.frame` rules below (≤1180px,
     ≤820px) override the bare `.frame--setup` by source order. */
  .frame.frame--setup {
    grid-template-columns: minmax(0, 1fr);
    grid-template-rows: minmax(0, 1fr);
    justify-items: center;
  }

  .workspace--setup {
    width: min(100%, 46rem);
    /* Centers in the flex-column frame at ≤820px too (justify-items is grid-only). */
    margin-inline: auto;
  }

  .rail {
    position: sticky;
    top: 0;
    display: flex;
    height: 100dvh;
    flex-direction: column;
    gap: var(--ds-space-6);
    padding: var(--ds-space-6) var(--ds-space-4) var(--ds-space-4);
    border-right: 1px solid var(--ds-color-border);
    background: color-mix(in srgb, var(--ds-color-panel) 32%, transparent);
  }

  .brand {
    display: flex;
    align-items: center;
    gap: var(--ds-space-3);
    padding: var(--ds-space-2);
    color: var(--ds-color-text);
    text-decoration: none;
  }

  .brand__copy {
    display: flex;
    min-width: 0;
    flex-direction: column;
    line-height: 1.15;
  }

  .brand__name {
    font-size: 0.925rem;
    font-weight: 700;
    letter-spacing: -0.01em;
  }

  .brand__sub {
    color: var(--ds-color-text-muted);
    font-size: var(--ds-text-micro);
    letter-spacing: 0.02em;
  }

  .rail__nav {
    display: flex;
    flex-direction: column;
    gap: var(--ds-space-1);
  }

  .rail__link {
    display: flex;
    min-height: var(--ds-touch-target);
    align-items: center;
    gap: var(--ds-space-3);
    padding: 0 var(--ds-space-3);
    border-radius: var(--ds-radius-md);
    color: var(--ds-color-text-secondary);
    font-size: var(--ds-text-small);
    font-weight: 600;
    text-decoration: none;
    transition:
      background-color var(--ds-duration-quick) var(--ds-ease-quick),
      color var(--ds-duration-quick) var(--ds-ease-quick);
  }

  .rail__link:hover,
  .rail__link[aria-current="page"] {
    background: color-mix(in srgb, var(--ds-color-brand) 10%, transparent);
    color: var(--ds-color-text);
  }

  .rail__link[aria-current="page"] {
    box-shadow: inset 2px 0 0 var(--ds-color-brand);
  }

  .rail__spacer {
    flex: 1;
  }

  .rail__block {
    display: flex;
    flex-direction: column;
    gap: var(--ds-space-2);
    padding: var(--ds-space-3);
    border: 1px solid var(--ds-color-border);
    border-radius: var(--ds-radius-md);
    background: color-mix(in srgb, var(--ds-color-inner) 55%, transparent);
  }

  .rail__label,
  .rail__hint {
    color: var(--ds-color-text-muted);
    font-size: var(--ds-text-micro);
    font-weight: 700;
    letter-spacing: var(--ds-tracking-micro);
    text-transform: uppercase;
  }

  .rail__hint {
    font-weight: 500;
    letter-spacing: 0.01em;
    text-transform: none;
  }

  .rail__footer {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--ds-space-2);
    padding-top: var(--ds-space-2);
    border-top: 1px solid var(--ds-color-border);
  }

  .rail__signature {
    color: var(--ds-color-text-muted);
    font-family: var(--ds-font-mono);
    font-size: 0.625rem;
    letter-spacing: 0.03em;
  }

  .workspace {
    display: flex;
    min-width: 0;
    min-height: 0;
    overflow-y: auto;
    flex-direction: column;
    gap: var(--ds-space-5);
    padding: clamp(1.25rem, 3.2vw, 2.75rem);
  }

  .topbar {
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    gap: var(--ds-space-6);
    padding-bottom: var(--ds-space-5);
    border-bottom: 1px solid var(--ds-color-border);
  }

  .topbar__intro {
    display: flex;
    max-width: 46rem;
    flex-direction: column;
    gap: var(--ds-space-2);
  }

  .topbar__intro h1 {
    font-size: clamp(1.8rem, 3vw, var(--ds-text-h1));
    font-weight: 700;
    letter-spacing: var(--ds-tracking-heading);
    line-height: var(--ds-leading-heading);
  }

  .topbar__intro p {
    max-width: 62ch;
    color: var(--ds-color-text-secondary);
    font-size: var(--ds-text-small);
  }

  .topbar__telemetry {
    display: flex;
    flex: none;
    gap: var(--ds-space-5);
  }

  .cycle {
    display: flex;
    align-items: center;
    gap: var(--ds-space-2);
    color: var(--ds-color-text-muted);
    font-family: var(--ds-font-mono);
    font-size: 0.6875rem;
    letter-spacing: 0.02em;
  }

  .cycle__dot {
    width: 0.45rem;
    height: 0.45rem;
    border-radius: var(--ds-radius-pill);
    background: var(--ds-color-success);
    box-shadow: 0 0 0 3px color-mix(in srgb, var(--ds-color-success) 16%, transparent);
    animation: ds-pulse 2.4s var(--ds-ease-spring) infinite;
  }

  .cycle__line {
    width: 1.5rem;
    height: 1px;
    background: var(--ds-color-border-strong);
  }

  .aside {
    display: flex;
    min-height: 0;
    overflow-y: auto;
    flex-direction: column;
    gap: var(--ds-space-4);
    padding: var(--ds-space-6) var(--ds-space-4) var(--ds-space-6) var(--ds-space-2);
    border-left: 1px solid var(--ds-color-border);
  }

  .method__body {
    display: flex;
    flex-direction: column;
    gap: var(--ds-space-4);
    color: var(--ds-color-text-secondary);
    font-size: var(--ds-text-small);
  }

  .method__list {
    display: flex;
    flex-direction: column;
    gap: var(--ds-space-2);
  }

  .method__list div {
    display: flex;
    justify-content: space-between;
    gap: var(--ds-space-3);
    padding-top: var(--ds-space-2);
    border-top: 1px solid var(--ds-color-border);
  }

  .method__list dt {
    color: var(--ds-color-text-muted);
    font-size: var(--ds-text-micro);
    font-weight: 700;
    letter-spacing: var(--ds-tracking-micro);
    text-transform: uppercase;
  }

  .method__list dd {
    margin: 0;
    color: var(--ds-color-text);
    font-family: var(--ds-font-mono);
    font-size: var(--ds-text-code);
    text-align: right;
  }

  @media (max-width: 1180px) {
    .frame {
      grid-template-columns: var(--ds-rail-width) minmax(0, 1fr);
      grid-template-rows: minmax(0, 2fr) minmax(0, 1fr);
    }

    .aside {
      grid-column: 2;
      display: grid;
      grid-template-columns: repeat(2, minmax(0, 1fr));
      align-items: start;
      padding: 0 clamp(1.25rem, 3.2vw, 2.75rem) var(--ds-space-8);
      border-left: 0;
    }
  }

  @media (max-width: 820px) {
    .frame {
      display: flex;
      flex-direction: column;
    }

    .rail {
      position: static;
      height: auto;
      border-right: 0;
      border-bottom: 1px solid var(--ds-color-border);
      padding: var(--ds-space-4);
    }

    .rail__nav {
      flex-direction: row;
      flex-wrap: wrap;
    }

    .rail__spacer,
    .rail__block {
      display: none;
    }

    .rail__footer {
      margin-top: var(--ds-space-2);
    }

    .workspace {
      padding: var(--ds-space-5) var(--ds-space-4) var(--ds-space-8);
    }

    .topbar {
      align-items: flex-start;
      flex-direction: column;
    }

    .topbar__telemetry {
      width: 100%;
      justify-content: space-between;
      gap: var(--ds-space-2);
      padding-top: var(--ds-space-3);
      border-top: 1px solid var(--ds-color-border);
    }

    .aside {
      display: flex;
      padding: 0 var(--ds-space-4) var(--ds-space-8);
    }
  }
  .copy-picker {
    position: fixed;
    right: var(--ds-space-4);
    bottom: var(--ds-space-4);
    z-index: 40;
    width: min(28rem, calc(100vw - var(--ds-space-4) - var(--ds-space-4)));
  }

  .copy-picker__body {
    display: flex;
    flex-direction: column;
    gap: var(--ds-space-3);
  }

  .copy-picker__input {
    min-height: var(--ds-touch-target);
    padding: var(--ds-space-2) var(--ds-space-3);
    border: 1px solid var(--ds-color-border);
    border-radius: var(--ds-radius-md);
    background: var(--ds-color-inner);
    color: var(--ds-color-text);
    font-family: var(--ds-font-mono);
  }

  .copy-picker__overwrite {
    display: flex;
    align-items: center;
    gap: var(--ds-space-2);
    min-height: var(--ds-touch-target);
  }

  .copy-picker__error {
    color: var(--ds-color-danger, var(--ds-color-text));
  }

  .copy-picker__actions {
    display: flex;
    gap: var(--ds-space-2);
  }

  .copy-picker__actions button {
    min-height: var(--ds-touch-target);
    padding: var(--ds-space-2) var(--ds-space-4);
    border: 1px solid var(--ds-color-border);
    border-radius: var(--ds-radius-md);
    background: var(--ds-color-elevated);
    color: var(--ds-color-text);
    cursor: pointer;
  }

  .copy-picker__actions button:disabled {
    opacity: 0.6;
    cursor: default;
  }
</style>
