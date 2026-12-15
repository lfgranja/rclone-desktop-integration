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
  class="ds-shell min-w-0"
  data-testid="status-panel"
  aria-label="Painel de estado"
  bind:this={panel}
>
  <div class="ds-core flex flex-col">
    <header class="flex items-center justify-between gap-4 px-5 py-4 border-b border-border [@media(max-width:640px)]:flex-col [@media(max-width:640px)]:items-start">
      <div class="flex items-center gap-3">
        <span class="grid size-9 flex-none place-items-center rounded-[var(--ds-radius-md)] text-brand [border:1px_solid_color-mix(in_srgb,var(--ds-color-brand)_28%,transparent)] [background:color-mix(in_srgb,var(--ds-color-brand)_10%,transparent)]" aria-hidden="true"><Icon name="pulse" size={18} /></span>
        <div>
          <h2 bind:this={heading} tabindex="-1" data-testid="status-heading" class="text-[length:var(--ds-text-h3)] font-bold tracking-[var(--ds-tracking-heading)] focus:rounded-[var(--ds-radius-sm)] focus-visible:rounded-[var(--ds-radius-sm)] focus:outline-2 focus-visible:outline-2 focus:outline-solid focus-visible:outline-solid focus:outline-offset-4 focus-visible:outline-offset-4 focus:[outline-color:var(--ds-color-brand)] focus-visible:[outline-color:var(--ds-color-brand)]">Atividade do VFS</h2>
          <p class="text-text-muted text-[length:var(--ds-text-small)]">
            {#if store.error !== null}
              Consulta ao RC indisponível
            {:else}
              {current.length} arquivo{current.length === 1 ? '' : 's'} com observação atual
            {/if}
          </p>
        </div>
      </div>

      <div class="flex items-center gap-3 [@media(max-width:640px)]:w-full [@media(max-width:640px)]:justify-between">
        {#if store.refreshing}
          <span class="inline-flex items-center gap-2 text-text-secondary text-[length:var(--ds-text-small)]" role="status" data-testid="status-busy">
            <span class="size-[0.7rem] rounded-full border-2 [border-color:color-mix(in_srgb,var(--ds-color-text)_18%,transparent)] [border-top-color:var(--ds-color-brand)] animate-[status-spin_0.8s_linear_infinite]" aria-hidden="true"></span>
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

    <div class="flex flex-col gap-4 px-5 pt-4 pb-5 [@media(max-width:640px)]:p-4">
      {#if store.error !== null}
        <div
          class="ds-empty border border-solid rounded-[var(--ds-radius-lg)] [border-color:color-mix(in_srgb,var(--ds-color-danger)_45%,var(--ds-color-border))] [background:color-mix(in_srgb,var(--ds-color-danger)_6%,transparent)]"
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

        <div class="flex flex-wrap items-center justify-between gap-3 pb-1 [@media(max-width:640px)]:flex-col [@media(max-width:640px)]:items-start">
          <div class="ds-toolbar" role="group" aria-label="Filtrar arquivos por estado">
            <button
              class="ds-chip"
              type="button"
              aria-pressed={filter === 'all'}
              data-testid="filter-all"
              onclick={() => (filter = 'all')}
            >
              Todos <span class="text-text-muted [font-family:var(--ds-font-mono)] text-[length:var(--ds-text-micro)] font-bold">{current.length}</span>
            </button>
            <button
              class="ds-chip"
              type="button"
              aria-pressed={filter === 'active'}
              data-testid="filter-active"
              onclick={() => (filter = 'active')}
            >
              Em voo <span class="text-text-muted [font-family:var(--ds-font-mono)] text-[length:var(--ds-text-micro)] font-bold">{activeCount}</span>
            </button>
            <button
              class="ds-chip"
              type="button"
              aria-pressed={filter === 'errors'}
              data-testid="filter-errors"
              onclick={() => (filter = 'errors')}
            >
              Erros <span class="text-text-muted [font-family:var(--ds-font-mono)] text-[length:var(--ds-text-micro)] font-bold">{errorCount}</span>
            </button>
            <button
              class="ds-chip"
              type="button"
              aria-pressed={filter === 'stale'}
              data-testid="filter-stale"
              onclick={() => (filter = 'stale')}
            >
              Obsoletos <span class="text-text-muted [font-family:var(--ds-font-mono)] text-[length:var(--ds-text-micro)] font-bold">{staleCount}</span>
            </button>
          </div>

          <div class="ml-auto [@media(max-width:640px)]:ml-0">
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
          <div class="ds-empty border border-dashed border-border-strong rounded-[var(--ds-radius-lg)] [background:color-mix(in_srgb,var(--ds-color-text)_2.5%,transparent)]">
            <span class="ds-empty__mark" aria-hidden="true"><Icon name="cloud-off" size={24} /></span>
            <span class="ds-badge" data-tone="neutral" data-testid="status-empty">Unavailable</span>
            <h3 class="ds-empty__title">Nenhum arquivo monitorado</h3>
            <p class="ds-empty__body">
              Abra o painel com uma lista de paths (<code>?paths=/mnt/rclone/…</code>) ou aguarde a
              primeira consulta ao RC.
            </p>
          </div>
        {:else if filtered.length === 0}
          <div class="ds-empty border border-dashed border-border-strong rounded-[var(--ds-radius-lg)] [background:color-mix(in_srgb,var(--ds-color-text)_2.5%,transparent)]" data-testid="status-filter-empty">
            <span class="ds-empty__mark" aria-hidden="true"><Icon name="filter" size={24} /></span>
            <h3 class="ds-empty__title">Nada neste filtro</h3>
            <p class="ds-empty__body">Troque o filtro para ver os demais arquivos deste ciclo.</p>
          </div>
        {:else}
          <ul class="border-t border-border" data-testid="status-list">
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
  @keyframes status-spin {
    to {
      transform: rotate(360deg);
    }
  }
</style>
