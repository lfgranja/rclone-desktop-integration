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

<section class="ds-panel paths" data-testid="paths-panel" aria-labelledby="paths-title">
  <div class="ds-panel__header">
    <h2 class="ds-panel__title" id="paths-title">
      <Icon name="file" size={16} />
      Paths
      {#if paths.length > 0}
        <span class="paths__count ds-mono">{paths.length}</span>
      {/if}
    </h2>
  </div>

  <div class="ds-panel__body paths__body">
    <form
      class="paths__form"
      onsubmit={(event) => {
        event.preventDefault();
        add();
      }}
    >
      <input
        class="ds-input paths__input"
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
      <p class="paths__error" role="alert">{error}</p>
    {/if}

    {#if paths.length === 0}
      <p class="paths__empty">Nenhum path monitorado. Adicione uma entrada visível no mount.</p>
    {:else}
      <ul class="paths__list" data-testid="paths-list">
        {#each paths as path (path)}
          <li class="paths__item" data-testid="path-chip">
            <code class="paths__path" title={path}>{path}</code>
            <button
              class="ds-icon-button paths__remove"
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

    <p class="paths__hint">O painel consulta apenas os paths listados; nada é gravado no rclone.</p>
  </div>
</section>

<style>
  .paths {
    min-width: 0;
    max-width: 100%;
    overflow: hidden;
  }

  .paths__count {
    margin-left: 0.2rem;
    color: var(--ds-color-text-muted);
    font-size: var(--ds-text-micro);
    font-weight: 700;
  }

  .paths__body {
    display: flex;
    min-width: 0;
    flex-direction: column;
    gap: var(--ds-space-3);
  }

  .paths__form {
    display: flex;
    flex-wrap: wrap;
    gap: var(--ds-space-2);
  }

  .paths__input {
    min-width: 0;
    height: 2rem;
    flex: 1 1 12rem;
    padding: 0 var(--ds-space-2);
    border: 1px solid var(--ds-color-border);
    border-radius: var(--ds-radius-sm);
    background: var(--ds-color-panel);
    font-family: var(--ds-font-mono);
    font-size: var(--ds-text-small);
  }

  .paths__error {
    margin: 0;
    color: var(--ds-color-danger);
    font-size: var(--ds-text-small);
  }

  .paths__empty,
  .paths__hint {
    margin: 0;
    color: var(--ds-color-text-muted);
    font-size: var(--ds-text-small);
    line-height: 1.45;
  }

  .paths__list {
    display: flex;
    max-height: 13rem;
    flex-direction: column;
    gap: var(--ds-space-1);
    margin: 0;
    padding: 0;
    overflow-y: auto;
    list-style: none;
  }

  .paths__item {
    display: flex;
    min-width: 0;
    align-items: center;
    justify-content: space-between;
    gap: var(--ds-space-2);
    padding: 0.35rem 0.45rem 0.35rem 0.6rem;
    border: 1px solid var(--ds-color-border);
    border-radius: var(--ds-radius-sm);
    background: color-mix(in srgb, var(--ds-color-panel) 55%, transparent);
  }

  .paths__path {
    min-width: 0;
    overflow: hidden;
    color: var(--ds-color-text);
    font-size: var(--ds-text-small);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .paths__remove {
    flex: none;
    width: 1.65rem;
    height: 1.65rem;
    border-color: transparent;
  }
</style>
