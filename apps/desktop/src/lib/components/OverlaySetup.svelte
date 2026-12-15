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
  <div class="ds-panel__body flex flex-col gap-2 text-text-muted text-[length:var(--ds-text-small)]">
    {#if support.support === null && support.error !== null}
      <p class="text-danger" role="alert" data-testid="overlay-setup-support-error">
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
      <ul class="flex flex-col gap-2 m-0 p-0 list-none">
        <li class="flex items-center gap-2 min-h-11 flex-wrap" data-testid="integration-dolphin">
          <span class="flex-1 min-w-0 [overflow-wrap:anywhere] text-text">Dolphin (KDE)</span>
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
              aria-label="Desativar integração com o Dolphin"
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
              aria-label="Ativar integração com o Dolphin"
              disabled={setup.busy}
              onclick={() => void setup.install()}
            >
              Ativar
            </button>
          {/if}
        </li>
      </ul>
      <p class="m-0 text-text-muted text-[length:var(--ds-text-small)] [overflow-wrap:anywhere]">
        “Instalada” significa que o plugin está no disco; o gerenciador só o carrega quando o
        diretório de plugins está no caminho do Qt.
      </p>

      <div class="flex flex-col gap-2 pt-2 border-t border-border" data-testid="integration-python-group">
        <p class="flex-1 min-w-0 [overflow-wrap:anywhere] text-text">Nautilus / Nemo / Caja (extensão Python)</p>
        <p class="m-0 text-text-muted text-[length:var(--ds-text-small)] [overflow-wrap:anywhere]" data-testid="integration-python-note">
          Instala o mesmo script nos diretórios por usuário. Emblema visível confirmado
          visualmente no Nautilus, no Nemo e no Caja (sandbox Ubuntu 24.04/Xvfb); temas além
          do padrão [NV]. O Caja exige o pacote do host `python3-caja`.
        </p>
        <div class="flex items-center gap-2 min-h-11 flex-wrap">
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
              aria-label="Desativar extensão Python para Nautilus, Nemo e Caja"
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
              aria-label="Ativar extensão Python para Nautilus, Nemo e Caja"
              disabled={pythonSetup.busy}
              onclick={() => void pythonSetup.install()}
            >
              Ativar
            </button>
          {/if}
        </div>
        <p class="min-h-[1em] text-success" role="status" data-testid="overlay-python-setup-live" aria-live="polite">
          {pythonSetup.message ?? ''}
        </p>
        {#if pythonSetup.error !== null}
          <p class="text-danger" role="alert" data-testid="overlay-python-setup-error">{pythonSetup.error}</p>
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
      class="min-h-[1em] text-success"
      role="status"
      data-testid="overlay-setup-live"
      aria-live="polite"
    >
      {setup.message ?? ''}
    </p>
    {#if setup.error !== null}
      <p class="text-danger" role="alert" data-testid="overlay-setup-error">{setup.error}</p>
    {/if}
  </div>
</section>
{/if}

