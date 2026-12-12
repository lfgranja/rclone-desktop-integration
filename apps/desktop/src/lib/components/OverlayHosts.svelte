<script lang="ts">
  import type { OverlayAvailabilityStore } from '../stores/overlay_availability.svelte';
  import Icon from '../design/Icon.svelte';

  interface Props {
    store: OverlayAvailabilityStore;
  }

  let { store }: Props = $props();

  const LABELS: Record<string, string> = {
    available: 'Disponível',
    'needs-host-package': 'Falta pacote do gerenciador',
    'needs-configuration': 'Precisa de configuração',
    sandboxed: 'Sandbox (Flatpak)',
    'no-mechanism': 'Sem mecanismo de emblema',
  };
</script>

<section class="ds-panel overlay-hosts" aria-labelledby="overlay-hosts-title" data-testid="overlay-hosts">
  <div class="ds-panel__header">
    <h2 class="ds-panel__title" id="overlay-hosts-title">
      <Icon name="cloud" size={16} />
      Gerenciadores detectados
    </h2>
  </div>
  <div class="ds-panel__body overlay-hosts__body">
    {#if store.hosts === null && store.error !== null}
      <p class="overlay-hosts__error" role="alert" data-testid="overlay-hosts-error">
        Não foi possível detectar os gerenciadores: {store.error}
      </p>
      <button
        class="ds-button ds-button--ghost"
        type="button"
        data-testid="overlay-hosts-retry"
        onclick={() => void store.refresh()}
      >
        Tentar de novo
      </button>
    {:else if store.hosts === null}
      <p data-testid="overlay-hosts-loading" role="status" aria-live="polite">
        Verificando gerenciadores…
      </p>
    {:else}
      {@const present = store.hosts.filter((host) => host.availability !== 'not-installed')}
      {#if present.length === 0}
        <p data-testid="overlay-hosts-empty">Nenhum gerenciador de arquivos compatível detectado.</p>
      {:else}
        <ul class="overlay-hosts__list">
          {#each present as host (host.host)}
            <li
              class="overlay-hosts__item"
              data-testid="overlay-host"
              data-host={host.host}
              data-availability={host.availability}
            >
              <span class="overlay-hosts__name">{host.name}</span>
              <span class="ds-badge" data-tone={host.availability === 'available' ? 'success' : 'neutral'}>
                {LABELS[host.availability] ?? host.availability}
              </span>
              {#if host.reason}
                <span class="overlay-hosts__reason">{host.reason}</span>
              {/if}
            </li>
          {/each}
        </ul>
        {#if present.some((host) => host.host === 'dolphin' || host.host === 'nautilus')}
          <p data-testid="overlay-hosts-actions-note">
          Com o app aberto, Nautilus e Dolphin também oferecem "Atualizar listagem" e
          "Copiar link público" no menu de contexto dos arquivos.
          </p>
        {/if}
      {/if}
    {/if}
  </div>
</section>

<style>
  .overlay-hosts__body {
    display: flex;
    flex-direction: column;
    gap: var(--ds-space-2);
    color: var(--ds-color-text-muted);
    font-size: var(--ds-text-small);
  }

  .overlay-hosts__list {
    display: flex;
    flex-direction: column;
    gap: var(--ds-space-2);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .overlay-hosts__item {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--ds-space-2);
    min-height: var(--ds-touch-target);
  }

  .overlay-hosts__name {
    flex: 1;
    color: var(--ds-color-text);
  }

  .overlay-hosts__reason {
    flex-basis: 100%;
    color: var(--ds-color-text-muted);
  }

  .overlay-hosts__error {
    color: var(--ds-color-danger);
  }
</style>
