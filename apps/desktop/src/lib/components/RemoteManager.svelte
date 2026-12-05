<script lang="ts">
  import type { RemotesStore } from '../stores/remotes.svelte';
  import type { RemoteLifecycle } from '../api/remotes';
  import Icon from '../design/Icon.svelte';

  interface Props {
    store: RemotesStore;
  }

  let { store }: Props = $props();

  const lifecycleMeta: Record<
    RemoteLifecycle,
    { label: string; tone: 'success' | 'warning' | 'danger'; title: string }
  > = {
    Connected: { label: 'conectado', tone: 'success', title: 'remote montado no momento' },
    Disconnected: {
      label: 'desconectado',
      tone: 'warning',
      title: 'configurado, sem montagem ativa',
    },
    Invalid: { label: 'inválido', tone: 'danger', title: 'configuração inválida' },
  };

  let name = $state('');
  let provider = $state('');
  let parametersText = $state('');
  let parametersError = $state<string | null>(null);
  let editing = $state<string | null>(null);
  let editText = $state('');
  let editError = $state<string | null>(null);

  function parseParameters(raw: string): Record<string, string> | null {
    const parameters: Record<string, string> = {};
    for (const line of raw.split('\n')) {
      if (line.trim() === '') continue;
      const separator = line.indexOf('=');
      if (separator === -1) return null;
      const key = line.slice(0, separator).trim();
      if (key === '') continue;
      parameters[key] = line.slice(separator + 1).trim();
    }
    return parameters;
  }

  async function submit(): Promise<void> {
    const parameters = parseParameters(parametersText);
    if (parameters === null) {
      parametersError = 'Cada linha precisa estar no formato chave=valor.';
      return;
    }
    parametersError = null;
    const created = await store.create({ name, provider, parameters });
    if (created) {
      name = '';
      provider = '';
      parametersText = '';
    }
  }

  function toggleEdit(remoteName: string): void {
    if (editing === remoteName) {
      editing = null;
      editText = '';
      editError = null;
      return;
    }
    editing = remoteName;
    editText = '';
    editError = null;
  }

  async function submitEdit(): Promise<void> {
    if (editing === null) return;
    const parameters = parseParameters(editText);
    if (parameters === null) {
      editError = 'Cada linha precisa estar no formato chave=valor.';
      return;
    }
    editError = null;
    const updated = await store.update(editing, parameters);
    if (updated) {
      editing = null;
      editText = '';
    }
  }
</script>

<section
  class="ds-panel remotes"
  data-testid="remotes-panel"
  data-removing={store.removing ?? ''}
  aria-labelledby="remotes-title"
>
  <div class="ds-panel__header">
    <h2 class="ds-panel__title" id="remotes-title">
      <Icon name="remote" size={16} />
      Remotes
      {#if store.remotes.length > 0}
        <span class="remotes__count ds-mono">{store.remotes.length}</span>
      {/if}
    </h2>
    <button
      class="ds-icon-button"
      type="button"
      data-testid="remotes-refresh"
      aria-label="Atualizar remotes"
      title="Atualizar remotes"
      onclick={() => store.refresh()}
    >
      <Icon name="refresh" size={16} />
    </button>
  </div>

  <div class="ds-panel__body remotes__body">
    <form
      class="remotes__form"
      data-testid="remote-create-form"
      aria-label="Adicionar remote"
      onsubmit={(event) => {
        event.preventDefault();
        void submit();
      }}
    >
      <div class="remotes__field">
        <label class="remotes__label" for="remote-name">Nome</label>
        <input
          class="remotes__control"
          id="remote-name"
          data-testid="remote-name"
          type="text"
          bind:value={name}
          autocomplete="off"
          spellcheck="false"
          disabled={store.creating}
        />
      </div>

      <div class="remotes__field">
        <label class="remotes__label" for="remote-provider">Provider</label>
        <input
          class="remotes__control"
          id="remote-provider"
          data-testid="remote-provider"
          type="text"
          bind:value={provider}
          placeholder="local, s3, drive…"
          autocomplete="off"
          spellcheck="false"
          disabled={store.creating}
        />
      </div>

      <div class="remotes__field remotes__field--wide">
        <label class="remotes__label" for="remote-params">Parâmetros</label>
        <textarea
          class="remotes__control remotes__params"
          id="remote-params"
          data-testid="remote-params"
          bind:value={parametersText}
          placeholder="chave=valor, uma por linha"
          rows="3"
          spellcheck="false"
          disabled={store.creating}
          oninput={() => {
            parametersError = null;
          }}
        ></textarea>
      </div>

      {#if parametersError !== null}
        <p class="remotes__error" data-testid="remote-params-error" role="alert">
          {parametersError}
        </p>
      {/if}

      <button
        class="ds-button ds-button--primary remotes__submit"
        type="submit"
        data-testid="remote-create-submit"
        disabled={store.creating}
      >
        Adicionar remote
      </button>
    </form>

    {#if store.createError !== null}
      <p class="remotes__error" data-testid="remotes-create-error" role="alert">
        {store.createError}
      </p>
    {/if}

    {#if store.refreshing}
      <p class="remotes__note" data-testid="remotes-busy" role="status">
        <span class="remotes__spinner" aria-hidden="true"></span>
        Carregando remotes…
      </p>
    {/if}

    {#if store.error !== null}
      <p class="remotes__error" data-testid="remotes-error" role="alert">
        {store.error}
      </p>
    {/if}

    {#if store.removalError !== null}
      <p class="remotes__error" data-testid="remotes-remove-error" role="alert">
        {store.removalError}
      </p>
    {/if}

    {#if store.updateError !== null}
      <p class="remotes__error" data-testid="remotes-update-error" role="alert">
        {store.updateError}
      </p>
    {/if}

    {#if store.mountError !== null}
      <p class="remotes__error" data-testid="remotes-mount-error" role="alert">
        {store.mountError}
      </p>
    {/if}

    {#if store.remotes.length > 0}
      <ul class="remotes__list" data-testid="remotes-list">
        {#each store.remotes as remote (remote.name)}
          <li class="remotes__item" data-testid="remote-item">
            <span class="remotes__glyph" aria-hidden="true"><Icon name="cloud" size={16} /></span>
            <span class="remotes__name ds-mono">{remote.name}</span>
            <span
              class="ds-badge"
              data-testid="remote-lifecycle"
              data-lifecycle={remote.lifecycle}
              data-tone={lifecycleMeta[remote.lifecycle].tone}
              title={lifecycleMeta[remote.lifecycle].title}
            >
              {lifecycleMeta[remote.lifecycle].label}
            </span>
            <div class="remotes__actions">
              <button
                class="ds-button ds-button--ghost"
                type="button"
                data-testid={remote.lifecycle === 'Connected'
                  ? 'remote-disconnect'
                  : 'remote-connect'}
                aria-label={remote.lifecycle === 'Connected'
                  ? `Desconectar ${remote.name}`
                  : `Conectar ${remote.name}`}
                title={remote.lifecycle === 'Connected' ? 'Desconectar' : 'Conectar'}
                disabled={store.mounting !== null}
                onclick={() =>
                  remote.lifecycle === 'Connected'
                    ? void store.disconnect(remote.name)
                    : void store.connect(remote.name)}
              >
                <Icon name={remote.lifecycle === 'Connected' ? 'cloud-off' : 'cloud'} size={16} />
              </button>
              <button
                class="ds-button ds-button--ghost"
                type="button"
                data-testid="remote-edit"
                aria-label="Editar parâmetros de {remote.name}"
                aria-expanded={editing === remote.name}
                title="Editar parâmetros"
                disabled={store.updating !== null}
                onclick={() => toggleEdit(remote.name)}
              >
                Editar
              </button>
              <button
                class="ds-icon-button"
                type="button"
                data-testid="remote-remove"
                aria-label="Remover remote {remote.name}"
                title="Remover remote"
                disabled={store.removing !== null}
                onclick={() => {
                  if (typeof window === 'undefined' || typeof window.confirm !== 'function') return;
                  if (window.confirm(`Remover o remote "${remote.name}"?`)) {
                    void store.remove(remote.name);
                  }
                }}
              >
                <Icon name="close" size={16} />
              </button>
            </div>
            {#if editing === remote.name}
              <form
                class="remotes__edit"
                data-testid="remote-edit-form"
                aria-label="Editar parâmetros de {remote.name}"
                onsubmit={(event) => {
                  event.preventDefault();
                  void submitEdit();
                }}
              >
                <div class="remotes__field remotes__field--wide">
                  <label class="remotes__label" for="remote-edit-params">Parâmetros</label>
                  <textarea
                    class="remotes__control remotes__params"
                    id="remote-edit-params"
                    data-testid="remote-edit-params"
                    bind:value={editText}
                    placeholder="chave=valor, uma por linha"
                    rows="3"
                    spellcheck="false"
                    disabled={store.updating !== null}
                    oninput={() => {
                      editError = null;
                    }}
                  ></textarea>
                </div>
                {#if editError !== null}
                  <p class="remotes__error" data-testid="remote-edit-params-error" role="alert">
                    {editError}
                  </p>
                {/if}
                <div class="remotes__edit-actions">
                  <button
                    class="ds-button ds-button--primary"
                    type="submit"
                    data-testid="remote-edit-submit"
                    disabled={store.updating !== null}
                  >
                    Salvar parâmetros
                  </button>
                  <button
                    class="ds-button ds-button--ghost"
                    type="button"
                    data-testid="remote-edit-cancel"
                    disabled={store.updating !== null}
                    onclick={() => toggleEdit(remote.name)}
                  >
                    Cancelar
                  </button>
                </div>
              </form>
            {/if}
          </li>
        {/each}
      </ul>
    {:else if store.error === null}
      <div class="remotes__empty">
        <span class="remotes__empty-mark" aria-hidden="true"><Icon name="remote" size={20} /></span>
        <p data-testid="remotes-empty">Nenhum remote configurado</p>
        <span>Adicione um remote no rclone para vê-lo aqui.</span>
      </div>
    {/if}
  </div>
</section>

<style>
  .remotes {
    min-width: 0;
  }

  .remotes__count {
    margin-left: 0.2rem;
    color: var(--ds-color-text-muted);
    font-size: var(--ds-text-micro);
    font-weight: 700;
  }

  .remotes__body {
    display: flex;
    flex-direction: column;
    gap: var(--ds-space-3);
  }

  .remotes__form {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--ds-space-2);
    padding: var(--ds-space-3);
    border: 1px solid var(--ds-color-border);
    border-radius: var(--ds-radius-md);
    background: color-mix(in srgb, var(--ds-color-text) 2%, transparent);
  }

  .remotes__field {
    display: flex;
    min-width: 0;
    flex-direction: column;
    gap: var(--ds-space-1);
  }

  .remotes__field--wide {
    grid-column: 1 / -1;
  }

  .remotes__label {
    color: var(--ds-color-text-secondary);
    font-size: var(--ds-text-micro);
    font-weight: 600;
    letter-spacing: 0.02em;
  }

  .remotes__control {
    min-width: 0;
    padding: var(--ds-space-1) var(--ds-space-2);
    border: 1px solid var(--ds-color-border);
    border-radius: var(--ds-radius-sm);
    background: var(--ds-color-panel);
    font-family: var(--ds-font-mono);
    font-size: var(--ds-text-code);
  }

  .remotes__params {
    min-height: 4.5rem;
    resize: vertical;
  }

  .remotes__submit {
    grid-column: 1 / -1;
    justify-self: start;
  }

  .remotes__note {
    display: inline-flex;
    align-items: center;
    gap: var(--ds-space-2);
    color: var(--ds-color-text-secondary);
    font-size: var(--ds-text-small);
  }

  .remotes__spinner {
    width: 0.65rem;
    height: 0.65rem;
    border: 2px solid color-mix(in srgb, var(--ds-color-text) 18%, transparent);
    border-top-color: var(--ds-color-brand);
    border-radius: var(--ds-radius-pill);
    animation: remotes-spin 0.8s linear infinite;
  }

  .remotes__error {
    padding: var(--ds-space-3);
    border: 1px solid color-mix(in srgb, var(--ds-color-danger) 35%, transparent);
    border-radius: var(--ds-radius-md);
    background: color-mix(in srgb, var(--ds-color-danger) 10%, transparent);
    color: color-mix(in srgb, var(--ds-color-danger) 70%, var(--ds-color-text));
    font-family: var(--ds-font-mono);
    font-size: var(--ds-text-code);
  }

  .remotes__empty {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--ds-space-2);
    color: var(--ds-color-text-muted);
    font-size: var(--ds-text-small);
  }

  .remotes__empty p {
    color: var(--ds-color-text-secondary);
    font-weight: 600;
  }

  .remotes__empty-mark {
    display: grid;
    width: 2.25rem;
    height: 2.25rem;
    place-items: center;
    border: 1px solid var(--ds-color-border);
    border-radius: var(--ds-radius-md);
    background: color-mix(in srgb, var(--ds-color-text) 4%, transparent);
  }

  .remotes__list {
    display: flex;
    flex-direction: column;
    gap: var(--ds-space-2);
  }

  .remotes__item {
    display: flex;
    min-height: 2.75rem;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--ds-space-2);
    padding: var(--ds-space-2) var(--ds-space-3);
    border: 1px solid var(--ds-color-border);
    border-radius: var(--ds-radius-md);
    background: color-mix(in srgb, var(--ds-color-text) 2.5%, transparent);
  }

  .remotes__edit {
    display: flex;
    flex: 1 0 100%;
    flex-direction: column;
    gap: var(--ds-space-2);
  }

  .remotes__edit-actions {
    display: flex;
    gap: var(--ds-space-2);
  }

  .remotes__actions {
    display: flex;
    flex: none;
    align-items: center;
    gap: var(--ds-space-1);
    margin-left: auto;
  }

  .remotes__item > .ds-badge {
    flex: none;
  }


  .remotes__glyph {
    display: grid;
    width: 1.75rem;
    height: 1.75rem;
    flex: none;
    place-items: center;
    border-radius: var(--ds-radius-sm);
    background: color-mix(in srgb, var(--ds-color-info) 12%, transparent);
    color: var(--ds-color-info);
  }

  .remotes__name {
    overflow: hidden;
    min-width: 6ch;
    flex: 1 1 4ch;
    color: var(--ds-color-text);
    font-size: var(--ds-text-code);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  @keyframes remotes-spin {
    to {
      transform: rotate(360deg);
    }
  }
</style>
