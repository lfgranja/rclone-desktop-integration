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

<article class="status-row" data-tone={meta.tone} data-testid="status-tile">
  <span class="status-row__glyph" aria-hidden="true">
    <Icon name={meta.icon} size={20} />
  </span>

  <div class="status-row__identity">
    <span class="status-row__path ds-mono" title={status.path}>{status.path}</span>
    <span class="status-row__description">{meta.description}</span>
  </div>

  <div class="status-row__signals">
    <span class="ds-badge" data-tone={meta.tone} data-testid="status-state">{status.state}</span>
    {#if percentage !== null}
      <span class="status-row__percentage ds-mono" data-testid="status-percentage">{percentage}%</span>
    {/if}
    {#if status.stale === true}
      <span class="status-row__stale" data-testid="status-stale">Stale</span>
    {/if}
    {#if observed !== null && observedIso !== null && observedClock !== null}
      <time
        data-testid="status-observed"
        class="status-row__observed ds-mono"
        datetime={observedIso}
        title={`Observado em ${observedIso}`}
      >{observedClock}</time>
    {/if}
  </div>

  <div class="status-row__trace">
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
      <span class="status-row__generation">geração {status.generation}</span>
    {/if}
  </div>
</article>

<style>
  .status-row {
    display: grid;
    grid-template-columns: 2.5rem minmax(0, 1fr) auto;
    align-items: center;
    column-gap: var(--ds-space-3);
    row-gap: var(--ds-space-2);
    padding: var(--ds-space-3) var(--ds-space-2);
    border-bottom: 1px solid var(--ds-color-border);
    transition: background-color var(--ds-duration-quick) var(--ds-ease-quick);
  }

  .status-row:last-child {
    border-bottom: 0;
  }

  .status-row:hover {
    background: color-mix(in srgb, var(--ds-color-text) 3.5%, transparent);
  }

  .status-row__glyph {
    display: grid;
    width: 2.5rem;
    height: 2.5rem;
    place-items: center;
    border: 1px solid color-mix(in srgb, var(--tone, var(--ds-color-neutral)) 30%, transparent);
    border-radius: var(--ds-radius-md);
    background: color-mix(in srgb, var(--tone, var(--ds-color-neutral)) 12%, transparent);
    color: var(--tone, var(--ds-color-neutral));
  }

  .status-row__identity {
    display: flex;
    min-width: 0;
    flex-direction: column;
    gap: 0.1rem;
  }

  .status-row__path {
    overflow: hidden;
    color: var(--ds-color-text);
    font-size: var(--ds-text-code);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .status-row__description {
    overflow: hidden;
    color: var(--ds-color-text-muted);
    font-size: var(--ds-text-small);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .status-row__signals {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: var(--ds-space-2);
  }

  .status-row__percentage {
    color: var(--ds-color-text);
    font-size: var(--ds-text-small);
    font-weight: 600;
  }

  .status-row__stale {
    color: var(--ds-color-warning);
    font-family: var(--ds-font-mono);
    font-size: var(--ds-text-micro);
    font-weight: 700;
    letter-spacing: 0.04em;
    text-transform: uppercase;
  }

  .status-row__observed {
    color: var(--ds-color-text-muted);
    font-size: var(--ds-text-micro);
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }

  .status-row__trace {
    grid-column: 2 / -1;
    min-width: 0;
  }

  .status-row__generation {
    color: var(--ds-color-text-muted);
    font-family: var(--ds-font-mono);
    font-size: var(--ds-text-micro);
  }

  @media (max-width: 620px) {
    .status-row {
      grid-template-columns: 2.5rem minmax(0, 1fr);
    }

    .status-row__signals {
      grid-column: 2;
      justify-content: flex-start;
    }

    .status-row__trace {
      grid-column: 2;
    }
  }
</style>
