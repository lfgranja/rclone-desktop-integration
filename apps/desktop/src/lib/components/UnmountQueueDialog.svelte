<script lang="ts">
  import type { RemotesStore } from '../stores/remotes.svelte';

  interface Props {
    store: RemotesStore;
  }

  let { store }: Props = $props();

  let entries = $derived(store.unmountWarning ?? []);
  let itemCount = $derived(entries.reduce((total, entry) => total + entry.itemCount, 0));
  let totalBytes = $derived(entries.reduce((total, entry) => total + entry.totalBytes, 0));
  let elapsedSeconds = $derived(Math.floor(store.drainElapsedMs / 1000));

  // Focus the dialog when it mounts so the keyboard is inside the modal.
  function focusOnMount(node: HTMLElement) {
    node.focus();
  }
</script>

<svelte:window
  onkeydown={(event) => {
    if (store.unmountWarning !== null && event.key === 'Escape') store.cancelUnmount();
  }}
/>

{#if store.unmountWarning !== null}
  <div class="fixed inset-0 z-50 grid place-items-center bg-black/40 p-4">
    <button
      type="button"
      aria-label="Fechar o aviso"
      class="absolute inset-0 cursor-default"
      onclick={() => store.cancelUnmount()}
    ></button>
    <div
      class="ds-panel relative w-full max-w-lg"
      role="alertdialog"
      aria-modal="true"
      aria-labelledby="unmount-queue-title"
      data-testid="unmount-queue"
      tabindex="-1"
      use:focusOnMount
    >
      <h3 id="unmount-queue-title" class="m-0 text-[length:var(--ds-text-title)]">
        Uploads pendentes
      </h3>
      <p class="m-0 text-text-secondary" data-testid="unmount-queue-summary">
        {itemCount} item(ns) · {totalBytes} bytes ainda não chegaram ao remote.
      </p>
      <ul class="m-0 flex flex-col gap-2 pl-0 list-none">
        {#each entries as entry (entry.fs)}
          <li class="flex flex-col gap-1">
            <span class="ds-mono text-[length:var(--ds-text-code)] text-text">
              {entry.mountPoint}
            </span>
            <span class="text-text-muted text-[length:var(--ds-text-small)]">
              {entry.itemCount} item(ns) · {entry.totalBytes} bytes
            </span>
            <ul class="m-0 flex flex-col gap-0.5 pl-4 text-[length:var(--ds-text-small)] text-text-secondary">
              {#each entry.items as item (item.id)}
                <li>
                  <span class="ds-mono">{item.name}</span>
                  · {item.size} B{item.uploading ? ' · subindo' : ''}
                </li>
              {/each}
            </ul>
          </li>
        {/each}
      </ul>
      {#if store.drainRunning}
        <p class="m-0 text-text-secondary" role="status" data-testid="unmount-queue-draining">
          Aguardando o envio terminar… {elapsedSeconds}s
        </p>
      {/if}
      {#if store.drainTimedOut}
        <p class="m-0 [color:var(--ds-color-warning)]" data-testid="unmount-queue-timeout">
          O tempo de espera esgotou.
        </p>
      {/if}
      <div class="flex flex-wrap gap-2">
        {#if store.drainTimedOut}
          <button
            class="ds-button ds-button--primary"
            type="button"
            data-testid="unmount-queue-renew"
            onclick={() => store.renewDrain()}
          >
            Continuar aguardando
          </button>
        {:else if !store.drainRunning}
          <button
            class="ds-button ds-button--primary"
            type="button"
            data-testid="unmount-queue-wait"
            onclick={() => void store.startDrain()}
          >
            Aguardar
          </button>
        {/if}
        <button
          class="ds-button ds-button--ghost"
          type="button"
          data-testid="unmount-queue-confirm"
          onclick={() => void store.confirmUnmount()}
        >
          Desmontar mesmo assim
        </button>
        <button
          class="ds-button ds-button--ghost"
          type="button"
          data-testid="unmount-queue-cancel"
          onclick={() => store.cancelUnmount()}
        >
          Cancelar
        </button>
      </div>
    </div>
  </div>
{/if}
