<script lang="ts">
  import Icon from '../design/Icon.svelte';
  import type { RemoteQuota, TransferView } from '../api/parity';
  import type { TransfersStore } from '../stores/transfers.svelte';

  interface Props {
    store: TransfersStore;
  }

  let { store }: Props = $props();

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
    if (entry.eta_seconds !== undefined && entry.eta_seconds > 0) {
      parts.push(`~${entry.eta_seconds}s`);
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

  const quotaEntries = $derived(Object.entries(store.quotas));
</script>

<section class="ds-panel transfers" aria-labelledby="transfers-title">
  <div class="ds-panel__header">
    <h2 class="ds-panel__title" id="transfers-title">
      <Icon name="upload" size={16} />
      Transferências
    </h2>
  </div>
  <div class="ds-panel__body transfers__body">
    {#if store.error}
      <p role="alert">{store.error}</p>
    {:else if store.snapshot.transferring.length === 0 && store.snapshot.running_jobs.length === 0}
      <p>Nenhuma transferência em curso.</p>
    {/if}

    {#if store.snapshot.transferring.length > 0}
      <ul class="transfers__list">
        {#each store.snapshot.transferring as entry (entry.name)}
          <li>
            {entry.name}{describeTransfer(entry)}{#if entry.job_id}
              <button
                type="button"
                class="transfers__stop"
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
      <ul class="transfers__list">
        {#each store.snapshot.running_jobs as jobId (jobId)}
          <li class="transfers__job">
            <code>{jobId}</code>
            <button
              type="button"
              class="transfers__stop"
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
      <h3 class="transfers__subtitle">Concluídos</h3>
      <ul class="transfers__list">
        {#each store.snapshot.finished_jobs as jobId (jobId)}
          <li><code>{jobId}</code> concluído</li>
        {/each}
      </ul>
    {/if}

    {#if store.snapshot.failed_jobs.length > 0}
      <h3 class="transfers__subtitle">Falharam</h3>
      <ul class="transfers__list">
        {#each store.snapshot.failed_jobs as jobId (jobId)}
          <li><code>{jobId}</code> falhou</li>
        {/each}
      </ul>
    {/if}

    <h3 class="transfers__subtitle">Cota por remote</h3>
    {#if quotaEntries.length === 0}
      <p>Nenhuma cota carregada.</p>
    {:else}
      <ul class="transfers__list">
        {#each quotaEntries as [fs, quota] (fs)}
          <li><code>{fs}</code> — {describeQuota(quota)}</li>
        {/each}
      </ul>
    {/if}
  </div>
</section>

<style>
  .transfers__body {
    display: flex;
    flex-direction: column;
    gap: var(--ds-space-3);
  }

  .transfers__subtitle {
    margin: 0;
    font-size: var(--ds-text-small);
    font-weight: 600;
  }

  .transfers__list {
    display: flex;
    flex-direction: column;
    gap: var(--ds-space-2);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .transfers__job {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--ds-space-2);
  }

  .transfers__stop {
    min-height: var(--ds-touch-target);
    padding: var(--ds-space-2) var(--ds-space-3);
    border: 1px solid var(--ds-color-border);
    border-radius: var(--ds-radius-md);
    background: var(--ds-color-elevated);
    color: var(--ds-color-text);
    cursor: pointer;
  }

  .transfers__stop:disabled {
    opacity: 0.6;
    cursor: default;
  }
</style>
