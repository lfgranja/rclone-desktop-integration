<script lang="ts">
  import { onMount } from 'svelte';
  import StatusBar from './lib/components/StatusBar.svelte';
  import {
    MockStatusClient,
    createStatusStore,
    type StatusClient,
    type StatusPanelMock,
  } from './lib/stores/status.svelte';

  const mockClient = new MockStatusClient();
  const client: StatusClient = mockClient;
  const store = createStatusStore(client);

  // `window` exists only in the browser; onMount runs after hydration, when
  // the client-side store is the one the E2E test can actually control.
  onMount(() => {
    if (new URLSearchParams(window.location.search).get('mock') !== '1') return;

    const panel: StatusPanelMock = {
      setStatuses: (statuses) => mockClient.setStatuses(statuses),
      setDelay: (ms) => mockClient.setDelay(ms),
      refresh: () => store.refresh(),
    };
    window.__statusPanel = panel;
  });
</script>

<StatusBar {store} />
