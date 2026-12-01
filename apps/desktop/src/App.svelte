<script lang="ts">
  import { onMount } from 'svelte';
  import StatusBar from './lib/components/StatusBar.svelte';
  import RemoteManager from './lib/components/RemoteManager.svelte';
  import { createTauriStatusClient } from './lib/api/tauri';
  import { listRemotes, remoteLifecycle } from './lib/api/remotes';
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

  const params =
    typeof window === 'undefined' ? new URLSearchParams() : new URLSearchParams(window.location.search);
  const isMock = params.get('mock') === '1';
  const paths = (params.get('paths') ?? '')
    .split(',')
    .map((path) => path.trim())
    .filter((path) => path.length > 0);

  const mockStatusClient = new MockStatusClient();
  const statusClient: StatusClient = isMock
    ? mockStatusClient
    : createTauriStatusClient(undefined, paths);
  const statusStore = createStatusStore(statusClient);

  const mockRemotesClient = new MockRemotesClient();
  const remotesClient: RemotesClient = isMock
    ? mockRemotesClient
    : { listRemotes, remoteLifecycle };
  const remotesStore = createRemotesStore(remotesClient, paths);

  // The deterministic mock handles exist only for `?mock=1`; production never
  // silently falls back to them.
  onMount(() => {
    if (!isMock) return;

    const panel: StatusPanelMock = {
      setStatuses: (statuses) => mockStatusClient.setStatuses(statuses),
      setDelay: (ms) => mockStatusClient.setDelay(ms),
      refresh: () => statusStore.refresh(),
    };
    window.__statusPanel = panel;

    const remotesPanel: RemotesPanelMock = {
      setRemotes: (remotes) => mockRemotesClient.setRemotes(remotes),
      setLifecycles: (lifecycles) => mockRemotesClient.setLifecycles(lifecycles),
      setDelay: (ms) => mockRemotesClient.setDelay(ms),
      refresh: () => remotesStore.refresh(),
    };
    window.__remotesPanel = remotesPanel;
  });
</script>

<StatusBar store={statusStore} />
<RemoteManager store={remotesStore} />
