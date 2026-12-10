<script lang="ts">
  import { onMount } from 'svelte';

  import type { OverlaySupportStore } from '../stores/overlay.svelte';
  import type { OverlaySetupStore } from '../stores/overlay_setup.svelte';
  import Icon from '../design/Icon.svelte';

  interface Props {
    support: OverlaySupportStore;
    setup: OverlaySetupStore;
    pythonSetup: OverlaySetupStore;
  }

  let { support, setup, pythonSetup }: Props = $props();
  // "Pular" hides the inline list and remembers it across launches as a
  // presentation-only preference (ADR 0006); "Mostrar integrações" reopens it.
  const DISMISS_KEY = 'vfs-observatory-overlay-setup-dismissed';

  function readDismissed(): boolean {
    try {
      return window.localStorage.getItem(DISMISS_KEY) === '1';
    } catch {
      return false;
    }
  }

  function writeDismissed(value: boolean): void {
    try {
      if (value) {
        window.localStorage.setItem(DISMISS_KEY, '1');
      } else {
        window.localStorage.removeItem(DISMISS_KEY);
      }
    } catch {
      // Storage unavailable: the list simply reappears next launch (ADR 0006).
    }
  }

  // Read after mount: during SSR `window` does not exist and the stored
  // value would only cause a hydration mismatch (same reason as the theme).
  let dismissed = $state(false);

  onMount(() => {
    dismissed = readDismissed();
  });

  function dismiss(): void {
    dismissed = true;
    writeDismissed(true);
  }

  function show(): void {
    dismissed = false;
    writeDismissed(false);
  }
</script>

{#if dismissed}
  <button
    class="ds-button ds-button--ghost"
    type="button"
    data-testid="overlay-setup-show"
    aria-expanded={!dismissed}
    onclick={show}
  >
    Mostrar integrações
  </button>
{:else}
<section
  id="overlay-setup"
  class="ds-panel overlay-setup"
  aria-labelledby="overlay-setup-title"
  aria-busy={setup.busy || pythonSetup.busy}
  data-testid="overlay-setup"
>
  <div class="ds-panel__header">
    <h2 class="ds-panel__title" id="overlay-setup-title">
      <Icon name="cloud" size={16} />
      Integrações
    </h2>
  </div>
  <div class="ds-panel__body overlay-setup__body">
    {#if support.support === null && support.error !== null}
      <p class="overlay-setup__error" role="alert" data-testid="overlay-setup-support-error">
        Não foi possível verificar as integrações: {support.error}
      </p>
      <button
        class="ds-button ds-button--ghost"
        type="button"
        data-testid="overlay-setup-support-retry"
        onclick={() => void support.refresh()}
      >
        Tentar de novo
      </button>
    {:else if support.support === null}
      <p data-testid="overlay-setup-loading">Verificando integrações…</p>
    {:else}
      {#if !support.support.available}
        <p data-testid="overlay-setup-empty">
          Nenhuma integração de gerenciador instalada. Ative abaixo se o gerenciador estiver
          instalado.
        </p>
      {/if}
      <ul class="overlay-setup__list">
        <li class="overlay-setup__item" data-testid="integration-dolphin">
          <span class="overlay-setup__name">Dolphin (KDE)</span>
          {#if support.support.badge}
            <span
              class="ds-badge"
              data-tone="success"
              data-testid="integration-dolphin-state"
              data-state="installed"
            >
              Instalada
            </span>
            <button
              class="ds-button ds-button--ghost"
              type="button"
              data-testid="integration-dolphin-remove"
              aria-label="Remover integração com o Dolphin"
              disabled={setup.busy}
              onclick={() => void setup.remove()}
            >
              Desativar
            </button>
          {:else}
            <span class="ds-badge" data-testid="integration-dolphin-state" data-state="available">
              Não ativada
            </span>
            <button
              class="ds-button"
              type="button"
              data-testid="integration-dolphin-install"
              aria-label="Instalar integração com o Dolphin"
              disabled={setup.busy}
              onclick={() => void setup.install()}
            >
              Ativar
            </button>
          {/if}
        </li>
      </ul>
      <p class="overlay-setup__hint">
        “Instalada” significa que o plugin está no disco; o gerenciador só o carrega quando o
        diretório de plugins está no caminho do Qt.
      </p>

      <div class="overlay-setup__group" data-testid="integration-python-group">
        <p class="overlay-setup__name">Nautilus / Nemo / Caja (extensão Python)</p>
        <p class="overlay-setup__hint" data-testid="integration-python-note">
          Instala o mesmo script nos diretórios por usuário. Emblema visível confirmado
          visualmente no Nemo e no Caja (sandbox Ubuntu 24.04/Xvfb). No Nautilus o provedor é
          carregado e chamado, mas o emblema não é desenhado na grade atual [NV visual]; o Caja
          exige o pacote do host `python3-caja`.
        </p>
        <div class="overlay-setup__item">
          {#if pythonSetup.installed === true}
            <span
              class="ds-badge"
              data-tone="success"
              data-testid="integration-python-state"
              data-state="installed"
            >
              Instalada
            </span>
            <button
              class="ds-button ds-button--ghost"
              type="button"
              data-testid="integration-python-remove"
              aria-label="Remover extensão Python para Nautilus, Nemo e Caja"
              disabled={pythonSetup.busy}
              onclick={() => void pythonSetup.remove()}
            >
              Desativar
            </button>
          {:else}
            <span
              class="ds-badge"
              data-testid="integration-python-state"
              data-state={pythonSetup.installed === false ? 'available' : 'unknown'}
            >
              {pythonSetup.installed === false ? 'Não ativada' : 'Estado desconhecido'}
            </span>
            <button
              class="ds-button"
              type="button"
              data-testid="integration-python-install"
              aria-label="Instalar extensão Python para Nautilus, Nemo e Caja"
              disabled={pythonSetup.busy}
              onclick={() => void pythonSetup.install()}
            >
              Ativar
            </button>
          {/if}
        </div>
        <p class="overlay-setup__message" role="status" data-testid="overlay-python-setup-live" aria-live="polite">
          {pythonSetup.message ?? ''}
        </p>
        {#if pythonSetup.error !== null}
          <p class="overlay-setup__error" role="alert" data-testid="overlay-python-setup-error">{pythonSetup.error}</p>
        {/if}
      </div>
      {#if !support.support.available}
        <button
          class="ds-button ds-button--ghost"
          type="button"
          data-testid="overlay-setup-skip"
          disabled={setup.busy}
          onclick={dismiss}
        >
          Pular
        </button>
      {/if}
    {/if}
    <p
      class="overlay-setup__message"
      role="status"
      data-testid="overlay-setup-live"
      aria-live="polite"
    >
      {setup.message ?? ''}
    </p>
    {#if setup.error !== null}
      <p class="overlay-setup__error" role="alert" data-testid="overlay-setup-error">{setup.error}</p>
    {/if}
  </div>
</section>
{/if}

<style>
  .overlay-setup__body {
    display: flex;
    flex-direction: column;
    gap: var(--ds-space-2);
    color: var(--ds-color-text-muted);
    font-size: var(--ds-text-small);
  }

  .overlay-setup__list {
    display: flex;
    flex-direction: column;
    gap: var(--ds-space-2);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .overlay-setup__item {
    display: flex;
    align-items: center;
    gap: var(--ds-space-2);
    min-height: var(--ds-touch-target);
    flex-wrap: wrap;
  }

  .overlay-setup__name {
    flex: 1;
    min-width: 0;
    overflow-wrap: anywhere;
    color: var(--ds-color-text);
  }

  .overlay-setup__group {
    display: flex;
    flex-direction: column;
    gap: var(--ds-space-2);
    padding-top: var(--ds-space-2);
    border-top: 1px solid var(--ds-color-border);
  }

  .overlay-setup__hint {
    margin: 0;
    color: var(--ds-color-text-muted);
    font-size: var(--ds-text-small);
    overflow-wrap: anywhere;
  }

  .overlay-setup__error {
    color: var(--ds-color-danger);
  }

  .overlay-setup__message {
    min-height: 1em;
    color: var(--ds-color-success);
  }
</style>
