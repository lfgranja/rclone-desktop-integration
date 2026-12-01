<script lang="ts">
  import type { RemotesStore } from '../stores/remotes.svelte';

  interface Props {
    store: RemotesStore;
  }

  let { store }: Props = $props();
</script>

<section data-testid="remotes-panel" aria-label="Remotes configurados">
  <div class="actions">
    <button type="button" data-testid="remotes-refresh" onclick={() => store.refresh()}>
      Atualizar remotes
    </button>
  </div>

  {#if store.refreshing}
    <p data-testid="remotes-busy">Carregando remotes…</p>
  {/if}

  {#if store.error !== null}
    <p data-testid="remotes-error" role="alert">{store.error}</p>
  {:else if store.remotes.length === 0}
    <p data-testid="remotes-empty">Nenhum remote configurado</p>
  {:else}
    <ul data-testid="remotes-list">
      {#each store.remotes as remote (remote)}
        <li data-testid="remote-item">
          <span data-testid="remote-name">{remote}</span>
          <span data-testid="remote-lifecycle" data-state={store.lifecycles[remote] ?? 'Invalid'}>
            {store.lifecycles[remote] ?? 'Invalid'}
          </span>
        </li>
      {/each}
    </ul>
  {/if}
</section>
