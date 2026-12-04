<script lang="ts">
  import type { OverlaySupportStore } from '../stores/overlay.svelte';
  import Icon from '../design/Icon.svelte';

  interface Props {
    store: OverlaySupportStore;
  }

  let { store }: Props = $props();
</script>

{#if store.support !== null && !store.support.available}
  <section class="ds-panel overlay-notice" role="status" data-testid="overlay-unavailable">
    <div class="ds-panel__header">
      <h2 class="ds-panel__title">
        <Icon name="info" size={16} />
        Emblemas do sistema
      </h2>
    </div>
    <div class="ds-panel__body overlay-notice__body">
      <p>Nenhum adaptador de gerenciador de arquivos está disponível nesta instalação.</p>
      <p>O painel, os paths monitorados e os remotes continuam funcionando; os emblemas por arquivo não são exibidos.</p>
    </div>
  </section>
{/if}

<style>
  .overlay-notice {
    border-color: color-mix(in srgb, var(--ds-color-text) 12%, var(--ds-color-border));
    background: color-mix(in srgb, var(--ds-color-panel) 60%, transparent);
  }

  .overlay-notice .ds-panel__title {
    color: var(--ds-color-text-secondary);
  }

  .overlay-notice__body {
    display: flex;
    flex-direction: column;
    gap: var(--ds-space-2);
    color: var(--ds-color-text-muted);
    font-size: var(--ds-text-small);
    line-height: var(--ds-leading-body);
  }
</style>
