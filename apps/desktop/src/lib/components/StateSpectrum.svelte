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

<figure class="flex flex-col gap-3 m-0" data-testid="state-spectrum">
  <div class="flex overflow-hidden h-2.5 gap-[2px] rounded-pill [background:color-mix(in_srgb,var(--ds-color-text)_7%,transparent)]" role="img" aria-label={summary}>
    {#if total === 0}
      <span class="w-full [background:repeating-linear-gradient(90deg,color-mix(in_srgb,var(--ds-color-text-muted)_22%,transparent)_0_6px,transparent_6px_12px)]"></span>
    {:else}
      {#each counts as entry (entry.state)}
        <span
          class="min-w-[0.4rem] rounded-pill [background:var(--tone,var(--ds-color-neutral))] [&:first-child]:[border-start-start-radius:var(--ds-radius-pill)] [&:first-child]:[border-end-start-radius:var(--ds-radius-pill)]"
          data-tone={entry.meta.tone}
          style={`flex: ${entry.count} 1 0%`}
          title={`${entry.meta.title}: ${entry.count}`}
        ></span>
      {/each}
    {/if}
  </div>

  <figcaption class="flex flex-wrap gap-y-2 gap-x-4" aria-label="Legenda da distribuição">
    {#if total === 0}
      <span class="text-text-muted font-mono text-[length:var(--ds-text-code)]">Aguardando a primeira observação</span>
    {:else}
      {#each counts as entry (entry.state)}
        <span class="inline-flex items-center gap-[0.4rem] text-text-secondary text-[length:var(--ds-text-micro)] font-semibold" data-tone={entry.meta.tone}>
          <span class="ds-state-dot"></span>
          <span>{entry.meta.title}</span>
          <span class="text-text text-[length:var(--ds-text-micro)] font-bold ds-mono">{entry.count}</span>
        </span>
      {/each}
    {/if}
  </figcaption>
</figure>

