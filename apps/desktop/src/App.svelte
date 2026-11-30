<script lang="ts">
  import { onMount } from 'svelte';
  import StatusBar from './lib/components/StatusBar.svelte';
  import { createTauriStatusClient } from './lib/api/tauri';
  import {
    MockStatusClient,
    createStatusStore,
    type StatusClient,
    type StatusPanelMock,
  } from './lib/stores/status.svelte';

  const params =
    typeof window === 'undefined' ? new URLSearchParams() : new URLSearchParams(window.location.search);
  const isMock = params.get('mock') === '1';
  const paths = (params.get('paths') ?? '')
    .split(',')
    .map((path) => path.trim())
    .filter((path) => path.length > 0);

  const mockClient = new MockStatusClient();
  const client: StatusClient = isMock ? mockClient : createTauriStatusClient(undefined, paths);
  const store = createStatusStore(client);

  // The deterministic mock handle exists only for `?mock=1`; production never
  // silently falls back to it.
  onMount(() => {
    if (!isMock) return;

    const panel: StatusPanelMock = {
      setStatuses: (statuses) => mockClient.setStatuses(statuses),
      setDelay: (ms) => mockClient.setDelay(ms),
      refresh: () => store.refresh(),
    };
    window.__statusPanel = panel;
  });
</script>

<StatusBar {store} />
