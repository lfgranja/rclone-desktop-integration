<script lang="ts">
  import Icon from '../design/Icon.svelte';

  interface Props {
    open: boolean;
    busy?: boolean;
    onresolve: (keepDaemon: boolean) => void;
  }

  let { open, busy = false, onresolve }: Props = $props();

  function dismiss(): void {
    if (open && !busy) onresolve(false);
  }

  // Focus the safe default when the dialog mounts (avoids the a11y
  // warning of the raw autofocus attribute).
  function focusOnMount(node: HTMLElement) {
    node.focus();
  }
</script>

<svelte:window
  onkeydown={(event) => {
    if (event.key === 'Escape') dismiss();
  }}
/>

{#if open}
  <div class="fixed inset-0 z-50 grid place-items-center bg-black/40 p-4">
    <button
      type="button"
      aria-label="Fechar a pergunta"
      class="absolute inset-0 cursor-default"
      onclick={dismiss}
    ></button>
    <div
      class="ds-panel relative w-full max-w-md"
      role="alertdialog"
      aria-modal="true"
      aria-labelledby="daemon-close-title"
      aria-describedby="daemon-close-detail"
      data-testid="daemon-close-question"
    >
      <div class="ds-panel__header">
        <h2 class="ds-panel__title" id="daemon-close-title">
          <Icon name="alert" size={16} />
          Manter o daemon do rclone rodando?
        </h2>
      </div>
      <div class="ds-panel__body flex flex-col gap-3 text-[length:var(--ds-text-small)]">
        <p class="m-0 text-text-muted" id="daemon-close-detail">
          O daemon foi iniciado por este app nesta sessão. Se você mantiver, ele continua ativo até o
          logout (o login automático <strong>não</strong> é habilitado) e a próxima abertura o adota.
          Se parar, ele encerra agora. Esc ou clique fora equivale a parar.
        </p>
        <div class="flex flex-wrap gap-2">
          <button
            type="button"
            class="ds-button ds-button--primary min-h-11"
            data-testid="daemon-close-stop"
            disabled={busy}
            use:focusOnMount
            onclick={() => onresolve(false)}
          >
            Parar agora
          </button>
          <button
            type="button"
            class="ds-button ds-button--ghost min-h-11"
            data-testid="daemon-close-keep"
            disabled={busy}
            onclick={() => onresolve(true)}
          >
            Manter até o logout
          </button>
        </div>
      </div>
    </div>
  </div>
{/if}
