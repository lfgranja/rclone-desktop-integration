<script lang="ts">
  import { onMount } from 'svelte';
  import Icon from '../design/Icon.svelte';
  import { formatEta } from './transfersFormat';
  import type { RemoteQuota, TransferView } from '../api/parity';
  import type { TransfersStore } from '../stores/transfers.svelte';

  interface Props {
    store: TransfersStore;
    /** Capability lookup (spec 019); unknown answers true. */
    supports?: (method: string) => boolean;
  }

  let { store, supports = () => true }: Props = $props();
  let bandwidthDraft = $state('');

  // The limit is read once when the panel opens, never polled (spec 022).
  onMount(() => {
    void store.loadBandwidth();
  });

  let stopError = $state<string | null>(null);
  let stoppingJobId = $state<string | null>(null);

  function formatBytes(value: number): string {
    if (value < 1024) return `${value} B`;
    const units = ['KiB', 'MiB', 'GiB', 'TiB'];
    let amount = value;
    let unit = 'B';
    for (const next of units) {
      if (amount < 1024) break;
      amount /= 1024;
      unit = next;
    }
    return `${amount.toFixed(1)} ${unit}`;
  }

  function describeTransfer(entry: TransferView): string {
    const parts: string[] = [];
    if (entry.percentage !== undefined) parts.push(`${entry.percentage}%`);
    if (entry.bytes_done !== undefined && entry.size !== undefined) {
      parts.push(`${formatBytes(entry.bytes_done)} de ${formatBytes(entry.size)}`);
    } else if (entry.size !== undefined) {
      parts.push(formatBytes(entry.size));
    }
    // Endpoint-reported rate measures: shown only when positive — a zero or
    // absent value renders nothing rather than a fabricated number.
    if (entry.speed_bps !== undefined && entry.speed_bps > 0) {
      parts.push(`${formatBytes(entry.speed_bps)}/s`);
    }
    const eta = formatEta(entry.eta_seconds);
    if (eta !== null) {
      parts.push(eta);
    }
    return parts.length > 0 ? ` — ${parts.join(' · ')}` : '';
  }

  function describeQuota(quota: RemoteQuota | null): string {
    if (quota === null) return 'indisponível';
    const parts: string[] = [];
    if (quota.used !== undefined && quota.total !== undefined) {
      parts.push(`${formatBytes(quota.used)} de ${formatBytes(quota.total)}`);
    } else if (quota.free !== undefined) {
      parts.push(`${formatBytes(quota.free)} livres`);
    }
    if (quota.trashed !== undefined) parts.push(`${formatBytes(quota.trashed)} na lixeira`);
    if (quota.objects !== undefined) parts.push(`${quota.objects} objetos`);
    return parts.length > 0 ? parts.join(' · ') : 'indisponível';
  }

  async function stop(jobId: string): Promise<void> {
    stopError = null;
    stoppingJobId = jobId;
    try {
      await store.stop(jobId);
    } catch (error) {
      stopError =
        error instanceof Error && error.message ? error.message : 'Não foi possível parar a transferência.';
    } finally {
      stoppingJobId = null;
    }
  }

  let confirmAction = $state<'reset' | 'unmount-all' | null>(null);

  async function runAction(action: 'reset' | 'unmount-all'): Promise<void> {
    if (confirmAction !== action) {
      confirmAction = action;
      return;
    }
    confirmAction = null;
    if (action === 'reset') {
      await store.resetStats();
    } else {
      await store.unmountAll();
    }
  }

  const quotaEntries = $derived(Object.entries(store.quotas));
</script>

<section class="ds-panel transfers" aria-labelledby="transfers-title" data-testid="transfers-panel">
  <div class="ds-panel__header">
    <h2 class="ds-panel__title" id="transfers-title">
      <Icon name="upload" size={16} />
      Transferências
    </h2>
  </div>
  <div class="ds-panel__body flex flex-col gap-3">
    {#if store.error}
      <p role="alert">{store.error}</p>
    {:else if store.snapshot.transferring.length === 0 && store.snapshot.running_jobs.length === 0}
      <p>Nenhuma transferência em curso.</p>
    {/if}

    {#if store.snapshot.transferring.length > 0}
      <ul class="flex flex-col gap-2 m-0 p-0 list-none">
        {#each store.snapshot.transferring as entry (entry.name)}
          <li>
            {entry.name}{describeTransfer(entry)}{#if entry.job_id}
              <button
                type="button"
                class="min-h-11 px-3 py-2 border border-border rounded-md bg-elevated text-text cursor-pointer disabled:opacity-60 disabled:cursor-default"
                disabled={store.refreshing || stoppingJobId !== null}
                aria-label={`Parar transferência ${entry.name}`}
                onclick={() => void stop(entry.job_id as string)}
              >
                Parar
              </button>
            {/if}
          </li>
        {/each}
      </ul>
    {/if}

    {#if store.snapshot.running_jobs.length > 0}
      <ul class="flex flex-col gap-2 m-0 p-0 list-none">
        {#each store.snapshot.running_jobs as jobId (jobId)}
          <li class="flex items-center justify-between gap-2">
            <code>{jobId}</code>
            <button
              type="button"
              class="min-h-11 px-3 py-2 border border-border rounded-md bg-elevated text-text cursor-pointer disabled:opacity-60 disabled:cursor-default"
              disabled={store.refreshing || stoppingJobId !== null}
              aria-label={`Parar job ${jobId}`}
              onclick={() => void stop(jobId)}
            >
              Parar
            </button>
          </li>
        {/each}
      </ul>
    {/if}
    {#if stopError}
      <p role="alert">{stopError}</p>
    {/if}

    {#if store.snapshot.finished_jobs.length > 0}
      <h3 class="m-0 text-[length:var(--ds-text-small)] font-semibold">Concluídos</h3>
      <ul class="flex flex-col gap-2 m-0 p-0 list-none">
        {#each store.snapshot.finished_jobs as jobId (jobId)}
          <li><code>{jobId}</code> concluído</li>
        {/each}
      </ul>
    {/if}

    {#if store.snapshot.failed_jobs.length > 0}
      <h3 class="m-0 text-[length:var(--ds-text-small)] font-semibold">Falharam</h3>
      <ul class="flex flex-col gap-2 m-0 p-0 list-none">
        {#each store.snapshot.failed_jobs as jobId (jobId)}
          <li><code>{jobId}</code> falhou</li>
        {/each}
      </ul>
    {/if}

    {#if supports('core/bwlimit')}
      <h3 class="m-0 text-[length:var(--ds-text-small)] font-semibold">
        Limite de banda (global do daemon)
      </h3>
      <p class="m-0 text-text-muted text-[length:var(--ds-text-small)]">
        Afeta todos os mounts e transferências deste daemon · separado da cota.
      </p>
      <p class="m-0 text-[length:var(--ds-text-small)]" data-testid="bandwidth-current">
        Atual: {store.bandwidth === null
          ? 'desconhecido'
          : store.bandwidth.rate === 'off'
            ? 'sem limite'
            : store.bandwidth.rate}
        {#if store.bandwidth !== null && store.bandwidth.rate !== 'off'}
          · envio {store.bandwidth.tx} B/s · recebimento {store.bandwidth.rx} B/s
        {/if}
      </p>
      <div class="flex flex-wrap gap-2">
        <input
          class="min-w-0 px-2 py-1 border border-border rounded-[var(--ds-radius-sm)] bg-panel text-[length:var(--ds-text-code)]"
          data-testid="bandwidth-input"
          aria-label="Novo limite de banda"
          placeholder="1M, 1M:2M ou off"
          bind:value={bandwidthDraft}
        />
        <button
          type="button"
          class="ds-button ds-button--ghost"
          data-testid="bandwidth-apply"
          onclick={() => void store.applyBandwidth(bandwidthDraft)}
        >
          Aplicar
        </button>
      </div>
      <p class="m-0 text-text-muted text-[length:var(--ds-text-small)]">
        Vale até o daemon reiniciar.
      </p>
      {#if store.bandwidthError !== null}
        <p role="alert" class="m-0 [color:var(--ds-color-danger)] text-[length:var(--ds-text-small)]" data-testid="bandwidth-error">
          {store.bandwidthError}
        </p>
      {/if}
    {/if}

    {#if supports('core/transferred')}
      <h3 class="m-0 text-[length:var(--ds-text-small)] font-semibold">Histórico do daemon</h3>
      {#if store.history.length === 0}
        <p data-testid="transfer-history-empty">Nenhuma transferência concluída no daemon.</p>
      {:else}
        <ul class="flex flex-col gap-2 m-0 p-0 list-none" data-testid="transfer-history">
          {#each store.history as item, index (item.group + item.name + String(index))}
            <li data-testid="transfer-history-item">
              <code>{item.name}</code> · {item.bytes} B
              {item.error ? `· falhou: ${item.error}` : '· ok'}
            </li>
          {/each}
        </ul>
      {/if}
    {/if}
    {#if store.actionError}
      <p role="alert" data-testid="transfer-action-error">{store.actionError}</p>
    {/if}
    <div class="flex flex-wrap gap-2">
      {#if supports('core/stats-reset')}
        <button
          type="button"
          class="ds-button ds-button--ghost"
          data-testid="reset-stats"
          disabled={store.actionRunning !== null}
          onclick={() => void runAction('reset')}
        >
          {confirmAction === 'reset' ? 'Confirmar reset?' : 'Zerar contadores'}
        </button>
      {/if}
      {#if supports('mount/unmountall')}
        <button
          type="button"
          class="ds-button ds-button--ghost"
          data-testid="unmount-all"
          disabled={store.actionRunning !== null}
          onclick={() => void runAction('unmount-all')}
        >
          {confirmAction === 'unmount-all' ? 'Confirmar desmontar tudo?' : 'Desmontar tudo'}
        </button>
      {/if}
    </div>

    <h3 class="m-0 text-[length:var(--ds-text-small)] font-semibold">Cota por remote</h3>
    {#if quotaEntries.length === 0}
      <p>Nenhuma cota carregada.</p>
    {:else}
      <ul class="flex flex-col gap-2 m-0 p-0 list-none">
        {#each quotaEntries as [fs, quota] (fs)}
          <li><code>{fs}</code> — {describeQuota(quota)}</li>
        {/each}
      </ul>
    {/if}
  </div>
</section>

