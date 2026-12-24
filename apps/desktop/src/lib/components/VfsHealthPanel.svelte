<script lang="ts">
  import type { DiskState, VfsCacheState, VfsHealth, VfsLiveness } from '../api/vfs_health';
  import type { VfsHealthStore } from '../stores/vfs_health.svelte';

  interface Props {
    store: VfsHealthStore;
  }

  let { store }: Props = $props();

  let dismissed = $state<Set<string>>(new Set());
  const alarming = $derived(
    store.entries.filter(
      (entry) =>
        entry.liveness !== undefined && livenessAlarm(entry.liveness) && !dismissed.has(entry.fs),
    ),
  );

  function dismissAlarms(): void {
    dismissed = new Set([...dismissed, ...alarming.map((entry) => entry.fs)]);
  }

  const LIVENESS_TEXT: Record<VfsLiveness, string> = {
    responsive: 'Responde',
    slow: 'Responde com lentidão',
    unresponsive: 'Montado, sem resposta',
    disconnected: 'Daemon desconectado',
    staleAfterResume: 'Estado obsoleto após suspensão',
  };

  function livenessAlarm(liveness: VfsLiveness): boolean {
    return liveness !== 'responsive';
  }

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

  function cacheVerdict(cache: VfsCacheState): string {
    switch (cache.kind) {
      case 'off':
        return 'sem cache em disco';
      case 'ambiguous':
        return 'ambíguo — mais de um VFS no mesmo fs';
      case 'unavailable':
        return 'indisponível';
      case 'active':
        return 'ativo';
    }
  }

  function cacheUsage(entry: VfsHealth): string {
    if (entry.cache.kind !== 'active') return '';
    const used = entry.cache.bytesUsed;
    if (used === undefined) return 'uso indisponível';
    const limit = entry.cache.maxSize;
    const amount = formatBytes(used);
    const withLimit = limit === undefined ? amount : `${amount} de ${formatBytes(limit)}`;
    return `${withLimit} (estimativa do cleaner)`;
  }

  function cacheDetails(entry: VfsHealth): string[] {
    if (entry.cache.kind !== 'active') return [];
    const details: string[] = [];
    const { files, erroredFiles, uploadsQueued, uploadsInProgress, metadataDirs, metadataFiles } =
      entry.cache;
    if (files !== undefined) details.push(`${files} arquivos`);
    if (erroredFiles !== undefined) details.push(`${erroredFiles} com erro`);
    // Absent counters stay absent: never render a zero the daemon did not send.
    const uploads: string[] = [];
    if (uploadsQueued !== undefined) uploads.push(`${uploadsQueued} na fila`);
    if (uploadsInProgress !== undefined) uploads.push(`${uploadsInProgress} enviando`);
    if (uploads.length > 0) details.push(uploads.join(' · '));
    const metadata: string[] = [];
    if (metadataDirs !== undefined) metadata.push(`${metadataDirs} dirs`);
    if (metadataFiles !== undefined) metadata.push(`${metadataFiles} arquivos`);
    if (metadata.length > 0) details.push(`metadados: ${metadata.join(' · ')}`);
    return details;
  }

  function diskLine(disk: DiskState): string {
    switch (disk.kind) {
      case 'notCached':
        return 'sem cache em disco';
      case 'unavailable':
        return 'disco indisponível';
      case 'measured':
        return `${formatBytes(disk.free)} livres · ${formatBytes(disk.available)} disponíveis · ${formatBytes(disk.total)} no total`;
    }
  }
</script>

<section class="ds-panel vfs-health" aria-labelledby="vfs-health-title" data-testid="vfs-health-panel">
  <div class="ds-panel__header">
    <h2 class="ds-panel__title" id="vfs-health-title">Saúde do VFS</h2>
  </div>
  <div class="ds-panel__body flex flex-col gap-3">
    {#if alarming.length > 0}
      <div
        class="flex items-center justify-between gap-2 rounded-md border border-border px-3 py-2"
        role="alert"
        data-testid="vfs-liveness-alert"
      >
        <span class="text-[length:var(--ds-text-small)]">
          Mount sem resposta: {alarming.map((entry) => entry.fs).join(', ')}
        </span>
        <button
          type="button"
          class="ds-button ds-button--ghost min-h-11"
          onclick={dismissAlarms}
        >
          Dispensar
        </button>
      </div>
    {/if}
    {#if store.error !== null}
      <p class="m-0 text-[color:var(--ds-color-danger)]" role="alert">{store.error}</p>
    {:else if store.entries.length === 0}
      <p class="m-0 opacity-70">Nenhum mount ativo.</p>
    {:else}
      <ul class="flex flex-col gap-2 m-0 p-0 list-none">
        {#each store.entries as entry (entry.fs)}
          <li class="border border-border rounded-md px-3 py-2 flex flex-col gap-1" data-testid="vfs-health-entry">
            <div class="flex items-center justify-between gap-2">
              <span class="font-semibold break-all">{entry.fs}</span>
              <span class="text-[length:var(--ds-text-small)] opacity-70 break-all">
                {entry.mountPoint}
              </span>
            </div>
            {#if entry.liveness !== undefined}
              <span
                class="text-[length:var(--ds-text-small)] {livenessAlarm(entry.liveness)
                  ? 'text-[color:var(--ds-color-danger)]'
                  : 'opacity-70'}"
                data-testid="vfs-health-liveness"
              >
                Resposta: {LIVENESS_TEXT[entry.liveness]}
              </span>
            {/if}
            <span class="text-[length:var(--ds-text-small)]">
              Cache: {cacheVerdict(entry.cache)}
              {#if entry.cache.kind === 'active'}
                · {cacheUsage(entry)}
              {/if}
            </span>
            {#if entry.cache.kind === 'active'}
              {#if cacheDetails(entry).length > 0}
                <span class="text-[length:var(--ds-text-small)] opacity-70">
                  {cacheDetails(entry).join(' · ')}
                </span>
              {/if}
              {#if entry.cache.outOfSpace === true}
                <span class="text-[length:var(--ds-text-small)] text-[color:var(--ds-color-danger)]">
                  cache sem espaço
                </span>
              {/if}
            {/if}
            <span class="text-[length:var(--ds-text-small)] opacity-70">
              Disco: {diskLine(entry.disk)}
            </span>
          </li>
        {/each}
      </ul>
    {/if}
  </div>
</section>
