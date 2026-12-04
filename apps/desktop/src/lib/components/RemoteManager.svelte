<script lang="ts">
  import type { RemotesStore } from '../stores/remotes.svelte';
  import type { RemoteLifecycle } from '../api/remotes';
  import Icon from '../design/Icon.svelte';

  interface Props {
    store: RemotesStore;
  }

  let { store }: Props = $props();

  const lifecycleMeta: Record<
    RemoteLifecycle,
    { label: string; tone: 'success' | 'warning' | 'danger'; title: string }
  > = {
    Connected: { label: 'conectado', tone: 'success', title: 'remote montado no momento' },
    Disconnected: {
      label: 'desconectado',
      tone: 'warning',
      title: 'configurado, sem montagem ativa',
    },
    Invalid: { label: 'inválido', tone: 'danger', title: 'configuração inválida' },
  };
</script>

<section
  class="ds-panel remotes"
  data-testid="remotes-panel"
  data-removing={store.removing ?? ''}
  aria-labelledby="remotes-title"
>
  <div class="ds-panel__header">
    <h2 class="ds-panel__title" id="remotes-title">
      <Icon name="remote" size={16} />
      Remotes
      {#if store.remotes.length > 0}
        <span class="remotes__count ds-mono">{store.remotes.length}</span>
      {/if}
    </h2>
    <button
      class="ds-icon-button"
      type="button"
      data-testid="remotes-refresh"
      aria-label="Atualizar remotes"
      title="Atualizar remotes"
      onclick={() => store.refresh()}
    >
      <Icon name="refresh" size={16} />
    </button>
  </div>

  <div class="ds-panel__body remotes__body">
    {#if store.refreshing}
      <p class="remotes__note" data-testid="remotes-busy" role="status">
        <span class="remotes__spinner" aria-hidden="true"></span>
        Carregando remotes…
      </p>
    {/if}

    {#if store.error !== null}
      <p class="remotes__error" data-testid="remotes-error" role="alert">
        {store.error}
      </p>
    {/if}

    {#if store.removalError !== null}
      <p class="remotes__error" data-testid="remotes-remove-error" role="alert">
        {store.removalError}
      </p>
    {/if}

    {#if store.remotes.length > 0}
      <ul class="remotes__list" data-testid="remotes-list">
        {#each store.remotes as remote (remote.name)}
          <li class="remotes__item" data-testid="remote-item">
            <span class="remotes__glyph" aria-hidden="true"><Icon name="cloud" size={16} /></span>
            <span class="remotes__name ds-mono">{remote.name}</span>
            <span
              class="ds-badge"
              data-testid="remote-lifecycle"
              data-lifecycle={remote.lifecycle}
              data-tone={lifecycleMeta[remote.lifecycle].tone}
              title={lifecycleMeta[remote.lifecycle].title}
            >
              {lifecycleMeta[remote.lifecycle].label}
            </span>
            <button
              class="ds-icon-button"
              type="button"
              data-testid="remote-remove"
              aria-label="Remover remote {remote.name}"
              title="Remover remote"
              disabled={store.removing !== null}
              onclick={() => {
                if (typeof window === 'undefined' || typeof window.confirm !== 'function') return;
                if (window.confirm(`Remover o remote "${remote.name}"?`)) {
                  void store.remove(remote.name);
                }
              }}
            >
              <Icon name="close" size={16} />
            </button>
          </li>
        {/each}
      </ul>
    {:else if store.error === null}
      <div class="remotes__empty">
        <span class="remotes__empty-mark" aria-hidden="true"><Icon name="remote" size={20} /></span>
        <p data-testid="remotes-empty">Nenhum remote configurado</p>
        <span>Adicione um remote no rclone para vê-lo aqui.</span>
      </div>
    {/if}
  </div>
</section>

<style>
  .remotes {
    min-width: 0;
  }

  .remotes__count {
    margin-left: 0.2rem;
    color: var(--ds-color-text-muted);
    font-size: var(--ds-text-micro);
    font-weight: 700;
  }

  .remotes__body {
    display: flex;
    flex-direction: column;
    gap: var(--ds-space-3);
  }

  .remotes__note {
    display: inline-flex;
    align-items: center;
    gap: var(--ds-space-2);
    color: var(--ds-color-text-secondary);
    font-size: var(--ds-text-small);
  }

  .remotes__spinner {
    width: 0.65rem;
    height: 0.65rem;
    border: 2px solid color-mix(in srgb, var(--ds-color-text) 18%, transparent);
    border-top-color: var(--ds-color-brand);
    border-radius: var(--ds-radius-pill);
    animation: remotes-spin 0.8s linear infinite;
  }

  .remotes__error {
    padding: var(--ds-space-3);
    border: 1px solid color-mix(in srgb, var(--ds-color-danger) 35%, transparent);
    border-radius: var(--ds-radius-md);
    background: color-mix(in srgb, var(--ds-color-danger) 10%, transparent);
    color: color-mix(in srgb, var(--ds-color-danger) 70%, var(--ds-color-text));
    font-family: var(--ds-font-mono);
    font-size: var(--ds-text-code);
  }

  .remotes__empty {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--ds-space-2);
    color: var(--ds-color-text-muted);
    font-size: var(--ds-text-small);
  }

  .remotes__empty p {
    color: var(--ds-color-text-secondary);
    font-weight: 600;
  }

  .remotes__empty-mark {
    display: grid;
    width: 2.25rem;
    height: 2.25rem;
    place-items: center;
    border: 1px solid var(--ds-color-border);
    border-radius: var(--ds-radius-md);
    background: color-mix(in srgb, var(--ds-color-text) 4%, transparent);
  }

  .remotes__list {
    display: flex;
    flex-direction: column;
    gap: var(--ds-space-2);
  }

  .remotes__item {
    display: flex;
    min-height: 2.75rem;
    align-items: center;
    gap: var(--ds-space-2);
    padding: var(--ds-space-2) var(--ds-space-3);
    border: 1px solid var(--ds-color-border);
    border-radius: var(--ds-radius-md);
    background: color-mix(in srgb, var(--ds-color-text) 2.5%, transparent);
  }

  .remotes__glyph {
    display: grid;
    width: 1.75rem;
    height: 1.75rem;
    flex: none;
    place-items: center;
    border-radius: var(--ds-radius-sm);
    background: color-mix(in srgb, var(--ds-color-info) 12%, transparent);
    color: var(--ds-color-info);
  }

  .remotes__name {
    overflow: hidden;
    flex: 1;
    color: var(--ds-color-text);
    font-size: var(--ds-text-code);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  @keyframes remotes-spin {
    to {
      transform: rotate(360deg);
    }
  }
</style>
