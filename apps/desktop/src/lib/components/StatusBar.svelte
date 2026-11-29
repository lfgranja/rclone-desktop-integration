<script lang="ts">
  import StatusTile from './StatusTile.svelte';
  import type { StatusStore } from '../stores/status.svelte';

  interface Props {
    store: StatusStore;
  }

  let { store }: Props = $props();
  let pingCount = $state(0);
</script>

<section data-testid="status-panel" aria-label="Painel de estado">
  {#if store.refreshing}
    <p data-testid="status-busy">Atualizando…</p>
  {/if}

  <div class="actions">
    <button type="button" data-testid="status-retry" onclick={() => store.refresh()}>
      Atualizar
    </button>
    <button type="button" data-testid="ping" onclick={() => (pingCount += 1)}>
      Ping
    </button>
    <span data-testid="ping-count">{pingCount}</span>
  </div>

  {#if store.visibleStatuses.length === 0}
    <p data-testid="status-empty">Unavailable</p>
  {:else}
    <ul>
      {#each store.visibleStatuses as status (status.path)}
        <li><StatusTile {status} /></li>
      {/each}
    </ul>
  {/if}
</section>
