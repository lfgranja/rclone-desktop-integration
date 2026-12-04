<script lang="ts">
  import type { StatusStore } from '../stores/status.svelte';
  import StatusTile from './StatusTile.svelte';
  import StateSpectrum from './StateSpectrum.svelte';
  import Icon from '../design/Icon.svelte';

  type Filter = 'all' | 'active' | 'errors' | 'stale';

  interface Props {
    store: StatusStore;
  }

  let { store }: Props = $props();

  let filter = $state<Filter>('all');
  let pingCount = $state(0);

  let panel: HTMLElement | null = $state(null);
  let retry: HTMLButtonElement | null = $state(null);
  let heading: HTMLHeadingElement | null = $state(null);
  let hadError = false;

  // When the error state replaces the list, keyboard focus would otherwise be
  // lost with the removed body. Move it to the retry action, but never steal
  // focus from an input outside the panel; on recovery, return it to the
  // panel heading so the user lands back in the list context.
  $effect(() => {
    const hasError = store.error !== null;
    if (hasError === hadError) return;

    const active = document.activeElement;
    const typing =
      active instanceof HTMLElement &&
      (active.tagName === 'INPUT' || active.tagName === 'TEXTAREA' || active.isContentEditable);

    if (hasError) {
      if (!typing) retry?.focus();
    } else if (hadError) {
      const stillInside =
        panel !== null &&
        (panel.contains(document.activeElement) || document.activeElement === retry);
      if (stillInside) heading?.focus();
    }
    hadError = hasError;
  });

  let current = $derived(store.visibleStatuses);
  let activeCount = $derived(
    current.filter(
      (status) =>
        status.state === 'Uploading' || status.state === 'PendingUpload' || status.state === 'Partial',
    ).length,
  );
  let errorCount = $derived(
    current.filter((status) => status.state === 'Error' || status.state === 'Disconnected').length,
  );
  let staleCount = $derived(store.statuses.filter((status) => status.stale === true).length);

  let filtered = $derived.by(() => {
    switch (filter) {
      case 'active':
        return current.filter(
          (status) =>
            status.state === 'Uploading' ||
            status.state === 'PendingUpload' ||
            status.state === 'Partial',
        );
      case 'errors':
        return current.filter(
          (status) => status.state === 'Error' || status.state === 'Disconnected',
        );
      case 'stale':
        return store.statuses.filter((status) => status.stale === true);
      default:
        return current;
    }
  });
</script>

<section
  class="status-panel ds-shell"
  data-testid="status-panel"
  aria-label="Painel de estado"
  bind:this={panel}
>
  <div class="ds-core status-panel__core">
    <header class="status-panel__header">
      <div class="status-panel__heading">
        <span class="status-panel__mark" aria-hidden="true"><Icon name="pulse" size={18} /></span>
        <div>
          <h2 bind:this={heading} tabindex="-1" data-testid="status-heading">Atividade do VFS</h2>
          <p>
            {#if store.error !== null}
              Consulta ao RC indisponível
            {:else}
              {current.length} arquivo{current.length === 1 ? '' : 's'} com observação atual
            {/if}
          </p>
        </div>
      </div>

      <div class="status-panel__actions">
        {#if store.refreshing}
          <span class="status-panel__busy" role="status" data-testid="status-busy">
            <span class="status-panel__spinner" aria-hidden="true"></span>
            Atualizando…
          </span>
        {/if}
        <button
          class="ds-button ds-button--primary"
          type="button"
          data-testid="status-retry"
          bind:this={retry}
          onclick={() => {
            void store.refresh().catch(() => {});
          }}
        >
          <Icon name="refresh" size={16} />
          Atualizar
        </button>
      </div>
    </header>

    <div class="status-panel__body">
      {#if store.error !== null}
        <div
          class="ds-empty status-panel__empty status-panel__error"
          role="alert"
          data-testid="status-error"
        >
          <span class="ds-empty__mark" aria-hidden="true"><Icon name="cloud-off" size={24} /></span>
          <span class="ds-badge" data-tone="danger">Indisponível</span>
          <h3 class="ds-empty__title">Não foi possível consultar o estado</h3>
          <p class="ds-empty__body">{store.error}</p>
          <p class="ds-empty__body">Use <strong>Atualizar</strong> para tentar novamente.</p>
        </div>
      {:else}
        <StateSpectrum statuses={current} />

        <div class="status-panel__toolbar">
          <div class="ds-toolbar" role="group" aria-label="Filtrar arquivos por estado">
            <button
              class="ds-chip"
              type="button"
              aria-pressed={filter === 'all'}
              data-testid="filter-all"
              onclick={() => (filter = 'all')}
            >
              Todos <span class="status-panel__count">{current.length}</span>
            </button>
            <button
              class="ds-chip"
              type="button"
              aria-pressed={filter === 'active'}
              data-testid="filter-active"
              onclick={() => (filter = 'active')}
            >
              Em voo <span class="status-panel__count">{activeCount}</span>
            </button>
            <button
              class="ds-chip"
              type="button"
              aria-pressed={filter === 'errors'}
              data-testid="filter-errors"
              onclick={() => (filter = 'errors')}
            >
              Erros <span class="status-panel__count">{errorCount}</span>
            </button>
            <button
              class="ds-chip"
              type="button"
              aria-pressed={filter === 'stale'}
              data-testid="filter-stale"
              onclick={() => (filter = 'stale')}
            >
              Obsoletos <span class="status-panel__count">{staleCount}</span>
            </button>
          </div>

          <div class="status-panel__diagnostic">
            <button
              class="ds-button ds-button--ghost"
              type="button"
              data-testid="ping"
              onclick={() => (pingCount += 1)}
            >
              Ping <span class="ds-mono" data-testid="ping-count">{pingCount}</span>
            </button>
          </div>
        </div>

        {#if current.length === 0 && filter !== 'stale'}
          <div class="ds-empty status-panel__empty">
            <span class="ds-empty__mark" aria-hidden="true"><Icon name="cloud-off" size={24} /></span>
            <span class="ds-badge" data-tone="neutral" data-testid="status-empty">Unavailable</span>
            <h3 class="ds-empty__title">Nenhum arquivo monitorado</h3>
            <p class="ds-empty__body">
              Abra o painel com uma lista de paths (<code>?paths=/mnt/rclone/…</code>) ou aguarde a
              primeira consulta ao RC.
            </p>
          </div>
        {:else if filtered.length === 0}
          <div class="ds-empty status-panel__empty" data-testid="status-filter-empty">
            <span class="ds-empty__mark" aria-hidden="true"><Icon name="filter" size={24} /></span>
            <h3 class="ds-empty__title">Nada neste filtro</h3>
            <p class="ds-empty__body">Troque o filtro para ver os demais arquivos deste ciclo.</p>
          </div>
        {:else}
          <ul class="status-panel__list" data-testid="status-list">
            {#each filtered as status (status.path)}
              <li><StatusTile {status} /></li>
            {/each}
          </ul>
        {/if}
      {/if}
    </div>
  </div>
</section>

<style>
  .status-panel {
    min-width: 0;
  }

  .status-panel__core {
    display: flex;
    flex-direction: column;
  }

  .status-panel__header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--ds-space-4);
    padding: var(--ds-space-4) var(--ds-space-5);
    border-bottom: 1px solid var(--ds-color-border);
  }

  .status-panel__heading {
    display: flex;
    align-items: center;
    gap: var(--ds-space-3);
  }

  .status-panel__heading h2 {
    font-size: var(--ds-text-h3);
    font-weight: 700;
    letter-spacing: var(--ds-tracking-heading);
  }

  .status-panel__heading h2:focus,
  .status-panel__heading h2:focus-visible {
    outline: 2px solid var(--ds-color-brand);
    outline-offset: 4px;
    border-radius: var(--ds-radius-sm);
  }

  .status-panel__heading p {
    color: var(--ds-color-text-muted);
    font-size: var(--ds-text-small);
  }

  .status-panel__mark {
    display: grid;
    width: 2.25rem;
    height: 2.25rem;
    flex: none;
    place-items: center;
    border: 1px solid color-mix(in srgb, var(--ds-color-brand) 28%, transparent);
    border-radius: var(--ds-radius-md);
    background: color-mix(in srgb, var(--ds-color-brand) 10%, transparent);
    color: var(--ds-color-brand);
  }

  .status-panel__actions {
    display: flex;
    align-items: center;
    gap: var(--ds-space-3);
  }

  .status-panel__busy {
    display: inline-flex;
    align-items: center;
    gap: var(--ds-space-2);
    color: var(--ds-color-text-secondary);
    font-size: var(--ds-text-small);
  }

  .status-panel__spinner {
    width: 0.7rem;
    height: 0.7rem;
    border: 2px solid color-mix(in srgb, var(--ds-color-text) 18%, transparent);
    border-top-color: var(--ds-color-brand);
    border-radius: var(--ds-radius-pill);
    animation: status-spin 0.8s linear infinite;
  }

  .status-panel__body {
    display: flex;
    flex-direction: column;
    gap: var(--ds-space-4);
    padding: var(--ds-space-4) var(--ds-space-5) var(--ds-space-5);
  }

  .status-panel__toolbar {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--ds-space-3);
    padding-bottom: var(--ds-space-1);
  }

  .status-panel__count {
    color: var(--ds-color-text-muted);
    font-family: var(--ds-font-mono);
    font-size: var(--ds-text-micro);
    font-weight: 700;
  }

  .status-panel__diagnostic {
    margin-left: auto;
  }

  .status-panel__list {
    border-top: 1px solid var(--ds-color-border);
  }

  .status-panel__empty {
    border: 1px dashed var(--ds-color-border-strong);
    border-radius: var(--ds-radius-lg);
    background: color-mix(in srgb, var(--ds-color-text) 2.5%, transparent);
  }

  .status-panel__error {
    border-style: solid;
    border-color: color-mix(in srgb, var(--ds-color-danger) 45%, var(--ds-color-border));
    background: color-mix(in srgb, var(--ds-color-danger) 6%, transparent);
  }

  @keyframes status-spin {
    to {
      transform: rotate(360deg);
    }
  }

  @media (max-width: 640px) {
    .status-panel__header {
      align-items: flex-start;
      flex-direction: column;
    }

    .status-panel__actions {
      width: 100%;
      justify-content: space-between;
    }

    .status-panel__body {
      padding: var(--ds-space-4);
    }

    .status-panel__toolbar {
      align-items: flex-start;
      flex-direction: column;
    }

    .status-panel__diagnostic {
      margin-left: 0;
    }
  }
</style>
