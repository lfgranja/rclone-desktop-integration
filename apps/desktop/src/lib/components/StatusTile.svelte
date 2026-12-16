<script lang="ts">
  import { isUsableObservedAt, type PanelStatus } from '../stores/status.svelte';
  import { stateMeta } from '../design/states';
  import Icon from '../design/Icon.svelte';

  interface Props {
    status: PanelStatus;
  }

  let { status }: Props = $props();

  let meta = $derived(stateMeta(status.state));

  let percentage = $derived(
    status.state === 'Uploading' &&
      typeof status.percentage === 'number' &&
      Number.isFinite(status.percentage) &&
      status.percentage >= 0 &&
      status.percentage <= 100
      ? status.percentage
      : null,
  );

  let observed = $derived(isUsableObservedAt(status.observedAt) ? status.observedAt : null);

  let observedIso = $derived.by(() => {
    if (observed === null) return null;
    const date = new Date(observed);
    return Number.isNaN(date.getTime()) ? null : date.toISOString();
  });

  let observedClock = $derived.by(() => {
    if (observed === null) return null;
    const date = new Date(observed);
    const hh = String(date.getHours()).padStart(2, '0');
    const mm = String(date.getMinutes()).padStart(2, '0');
    const ss = String(date.getSeconds()).padStart(2, '0');
    return `${hh}:${mm}:${ss}`;
  });
</script>

<article class="grid [grid-template-columns:2.5rem_minmax(0,1fr)_auto] items-center gap-x-3 gap-y-2 py-3 px-2 border-b border-border [&:last-child]:[border-bottom:0] [&:hover]:[background:color-mix(in_srgb,var(--ds-color-text)_3.5%,transparent)] [transition:background-color_var(--ds-duration-quick)_var(--ds-ease-quick)] [@media(max-width:620px)]:[grid-template-columns:2.5rem_minmax(0,1fr)]" data-tone={meta.tone} data-testid="status-tile">
  <span class="grid size-10 place-items-center rounded-md [border:1px_solid_color-mix(in_srgb,var(--tone,var(--ds-color-neutral))_30%,transparent)] [background:color-mix(in_srgb,var(--tone,var(--ds-color-neutral))_12%,transparent)] [color:var(--tone,var(--ds-color-neutral))]" aria-hidden="true">
    <Icon name={meta.icon} size={20} />
  </span>

  <div class="flex min-w-0 flex-col gap-[0.1rem]">
    <span class="overflow-hidden text-text text-[length:var(--ds-text-code)] truncate ds-mono" title={status.path}>{status.path}</span>
    <span class="overflow-hidden text-text-muted text-[length:var(--ds-text-small)] truncate">{meta.description}</span>
  </div>

  <div class="flex items-center justify-end gap-2 [@media(max-width:620px)]:[grid-column:2] [@media(max-width:620px)]:justify-start">
    <span class="ds-badge" data-tone={meta.tone} data-testid="status-state">{status.state}</span>
    {#if percentage !== null}
      <span class="text-text text-[length:var(--ds-text-small)] font-semibold ds-mono" data-testid="status-percentage">{percentage}%</span>
    {/if}
    {#if status.stale === true}
      <span class="text-warning font-mono text-[length:var(--ds-text-micro)] font-bold tracking-[0.04em] uppercase" data-testid="status-stale">Stale</span>
    {/if}
    {#if observed !== null && observedIso !== null && observedClock !== null}
      <time
        data-testid="status-observed"
        class="text-text-muted text-[length:var(--ds-text-micro)] tabular-nums whitespace-nowrap ds-mono"
        datetime={observedIso}
        title={`Observado em ${observedIso}`}
      >{observedClock}</time>
    {/if}
  </div>

  <div class="min-w-0 col-start-2 col-end-[-1] [@media(max-width:620px)]:[grid-column:2]">
    {#if percentage !== null}
      <div
        class="ds-progress"
        role="progressbar"
        aria-label={`Upload de ${status.path}`}
        aria-valuemin="0"
        aria-valuemax="100"
        aria-valuenow={percentage}
      >
        <div class="ds-progress__fill" style={`--progress: ${percentage / 100}`}></div>
      </div>
    {:else}
      <span class="text-text-muted font-mono text-[length:var(--ds-text-micro)]">geração {status.generation}</span>
    {/if}
  </div>
</article>

