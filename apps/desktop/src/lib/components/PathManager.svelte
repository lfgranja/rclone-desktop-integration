<script lang="ts">
  import Icon from '../design/Icon.svelte';

  interface Props {
    paths: readonly string[];
    onchange: (paths: string[]) => void;
  }

  let { paths, onchange }: Props = $props();
  let value = $state('');
  let error = $state<string | null>(null);

  function add(): void {
    const path = value.trim();
    if (path.length === 0) return;
    if (path.includes(',')) {
      error = 'Use um path por vez, sem vírgula.';
      return;
    }
    if (paths.includes(path)) {
      error = 'Este path já está monitorado.';
      return;
    }
    onchange([...paths, path]);
    value = '';
    error = null;
  }
</script>

<section class="ds-panel min-w-0 max-w-full overflow-hidden" data-testid="paths-panel" aria-labelledby="paths-title">
  <div class="ds-panel__header">
    <h2 class="ds-panel__title" id="paths-title">
      <Icon name="file" size={16} />
      Paths
      {#if paths.length > 0}
        <span class="ml-[0.2rem] text-text-muted text-[length:var(--ds-text-micro)] font-bold ds-mono">{paths.length}</span>
      {/if}
    </h2>
  </div>

  <div class="ds-panel__body flex min-w-0 flex-col gap-3">
    <form
      class="flex flex-wrap gap-2"
      onsubmit={(event) => {
        event.preventDefault();
        add();
      }}
    >
      <input
        class="ds-input min-w-0 h-8 flex-[1_1_12rem] px-2 py-0 border border-border rounded-sm! bg-panel font-mono! text-[length:var(--ds-text-small)]!"
        type="text"
        bind:value
        placeholder="/caminho/no/mount"
        aria-label="Adicionar path monitorado"
        data-testid="path-input"
        spellcheck="false"
        autocomplete="off"
        oninput={() => {
          error = null;
        }}
      />
      <button class="ds-button ds-button--primary" type="submit" data-testid="path-add">
        Adicionar
      </button>
    </form>

    {#if error !== null}
      <p class="m-0 text-danger text-[length:var(--ds-text-small)]" role="alert">{error}</p>
    {/if}

    {#if paths.length === 0}
      <p class="m-0 text-text-muted text-[length:var(--ds-text-small)] [line-height:1.45]">Nenhum path monitorado. Adicione uma entrada visível no mount.</p>
    {:else}
      <ul class="flex max-h-[13rem] flex-col gap-1 m-0 p-0 overflow-y-auto list-none" data-testid="paths-list">
        {#each paths as path (path)}
          <li class="flex min-w-0 items-center justify-between gap-2 [padding:0.35rem_0.45rem_0.35rem_0.6rem] border border-border rounded-sm [background:color-mix(in_srgb,var(--ds-color-panel)_55%,transparent)]" data-testid="path-chip">
            <code class="min-w-0 overflow-hidden text-text text-[length:var(--ds-text-small)]! truncate" title={path}>{path}</code>
            <button
              class="ds-icon-button flex-none size-[1.65rem]! border-transparent!"
              type="button"
              aria-label={`Remover ${path}`}
              title="Remover"
              onclick={() => onchange(paths.filter((candidate) => candidate !== path))}
            >
              <Icon name="close" size={14} />
            </button>
          </li>
        {/each}
      </ul>
    {/if}

    <p class="m-0 text-text-muted text-[length:var(--ds-text-small)] [line-height:1.45]">O painel consulta apenas os paths listados; nada é gravado no rclone.</p>
  </div>
</section>

