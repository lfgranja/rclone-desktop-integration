<script lang="ts">
  import type { OverlaySupportStore } from '../stores/overlay.svelte';
  import Icon from '../design/Icon.svelte';

  interface Props {
    store: OverlaySupportStore;
  }

  let { store }: Props = $props();
</script>

{#if store.support !== null && !store.support.available}
  <section class="ds-panel [border-color:color-mix(in_srgb,var(--ds-color-text)_12%,var(--ds-color-border))]! [background:color-mix(in_srgb,var(--ds-color-panel)_60%,transparent)]!" role="status" data-testid="overlay-unavailable">
    <div class="ds-panel__header">
      <h2 class="ds-panel__title text-text-secondary!">
        <Icon name="info" size={16} />
        Emblemas do sistema
      </h2>
    </div>
    <div class="ds-panel__body flex flex-col gap-2 text-text-muted text-[length:var(--ds-text-small)] leading-[var(--ds-leading-body)]">
      <p>Nenhum adaptador de gerenciador de arquivos está disponível nesta instalação.</p>
      <p>O painel, os paths monitorados e os remotes continuam funcionando; os emblemas por arquivo não são exibidos.</p>
    </div>
  </section>
{/if}

