<script lang="ts">
  import type { PanelState, PanelStatus } from '../stores/status.svelte';

  interface Props {
    status: PanelStatus;
  }

  let { status }: Props = $props();

  // Canonical labels from the FR-002 state union; no ad-hoc strings elsewhere.
  const STATE_LABELS: Record<PanelState, string> = {
    LocalAvailable: 'LocalAvailable',
    RemoteOnly: 'RemoteOnly',
    Partial: 'Partial',
    PendingUpload: 'PendingUpload',
    Uploading: 'Uploading',
    Error: 'Error',
    Unavailable: 'Unavailable',
    Disconnected: 'Disconnected',
    CacheRestarting: 'CacheRestarting',
    Unmanaged: 'Unmanaged',
  };

  let percentage = $derived(
    status.state === 'Uploading' &&
      typeof status.percentage === 'number' &&
      Number.isFinite(status.percentage) &&
      status.percentage >= 0 &&
      status.percentage <= 100
      ? status.percentage
      : null,
  );
</script>

<article data-testid="status-tile">
  <span data-testid="status-state">{STATE_LABELS[status.state]}</span>
  {#if percentage !== null}
    <span data-testid="status-percentage">{percentage}%</span>
  {/if}
  {#if status.stale === true}
    <span data-testid="status-stale">Stale</span>
  {/if}
</article>
