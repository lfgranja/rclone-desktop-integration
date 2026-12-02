<script lang="ts">
  import type { PanelStatus } from '../stores/status.svelte';
  import { STATE_META, STATE_ORDER } from '../design/states';

  interface Props {
    statuses: readonly PanelStatus[];
  }

  let { statuses }: Props = $props();

  let counts = $derived(
    STATE_ORDER.map((state) => ({
      state,
      meta: STATE_META[state],
      count: statuses.filter((status) => status.state === state).length,
    })).filter((entry) => entry.count > 0),
  );

  let total = $derived(counts.reduce((sum, entry) => sum + entry.count, 0));

  let summary = $derived(
    total === 0
      ? "Nenhuma observação de estado disponível."
      : `Distribuição de ${total} arquivo${total === 1 ? "" : "s"}: ` +
          counts.map((entry) => `${entry.meta.title} ${entry.count}`).join(", ") +
          ".",
  );
</script>

<figure class="spectrum" data-testid="state-spectrum">
  <div class="spectrum__bar" role="img" aria-label={summary}>
    {#if total === 0}
      <span class="spectrum__empty"></span>
    {:else}
      {#each counts as entry (entry.state)}
        <span
          class="spectrum__segment"
          data-tone={entry.meta.tone}
          style={`flex: ${entry.count} 1 0%`}
          title={`${entry.meta.title}: ${entry.count}`}
        ></span>
      {/each}
    {/if}
  </div>

  <figcaption class="spectrum__legend" aria-label="Legenda da distribuição">
    {#if total === 0}
      <span class="spectrum__none">Aguardando a primeira observação</span>
    {:else}
      {#each counts as entry (entry.state)}
        <span class="spectrum__legend-item" data-tone={entry.meta.tone}>
          <span class="ds-state-dot"></span>
          <span>{entry.meta.title}</span>
          <span class="spectrum__count ds-mono">{entry.count}</span>
        </span>
      {/each}
    {/if}
  </figcaption>
</figure>

<style>
  .spectrum {
    display: flex;
    flex-direction: column;
    gap: var(--ds-space-3);
    margin: 0;
  }

  .spectrum__bar {
    display: flex;
    overflow: hidden;
    height: 0.625rem;
    gap: 2px;
    border-radius: var(--ds-radius-pill);
    background: color-mix(in srgb, var(--ds-color-text) 7%, transparent);
  }

  .spectrum__segment {
    min-width: 0.4rem;
    border-radius: var(--ds-radius-pill);
    background: var(--tone, var(--ds-color-neutral));
  }

  .spectrum__segment:first-child {
    border-start-start-radius: var(--ds-radius-pill);
    border-end-start-radius: var(--ds-radius-pill);
  }

  .spectrum__empty {
    width: 100%;
    background: repeating-linear-gradient(
      90deg,
      color-mix(in srgb, var(--ds-color-text-muted) 22%, transparent) 0 6px,
      transparent 6px 12px
    );
  }

  .spectrum__legend {
    display: flex;
    flex-wrap: wrap;
    gap: var(--ds-space-2) var(--ds-space-4);
  }

  .spectrum__legend-item {
    display: inline-flex;
    align-items: center;
    gap: 0.4rem;
    color: var(--ds-color-text-secondary);
    font-size: var(--ds-text-micro);
    font-weight: 600;
  }

  .spectrum__count {
    color: var(--ds-color-text);
    font-size: var(--ds-text-micro);
    font-weight: 700;
  }

  .spectrum__none {
    color: var(--ds-color-text-muted);
    font-family: var(--ds-font-mono);
    font-size: var(--ds-text-code);
  }
</style>
