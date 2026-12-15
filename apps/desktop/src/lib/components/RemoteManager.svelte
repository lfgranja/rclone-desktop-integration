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
  class="ds-panel min-w-0"
  data-testid="remotes-panel"
  data-removing={store.removing ?? ''}
  aria-labelledby="remotes-title"
>
  <div class="ds-panel__header">
    <h2 class="ds-panel__title" id="remotes-title">
      <Icon name="remote" size={16} />
      Remotes
      {#if store.remotes.length > 0}
        <span class="ds-mono ml-[0.2rem] text-text-muted text-[length:var(--ds-text-micro)] font-bold">{store.remotes.length}</span>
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

  <div class="ds-panel__body flex flex-col gap-3">
    <form
      class="grid grid-cols-2 gap-2 p-3 border border-border rounded-[var(--ds-radius-md)] [background:color-mix(in_srgb,var(--ds-color-text)_2%,transparent)]"
      data-testid="remote-create-form"
      aria-label="Adicionar remote"
      onsubmit={(event) => {
        event.preventDefault();
        void submit();
      }}
    >
      <div class="flex min-w-0 flex-col gap-1">
        <label class="text-text-secondary text-[length:var(--ds-text-micro)] font-semibold tracking-[0.02em]" for="remote-name">Nome</label>
        <input
          class="min-w-0 px-2 py-1 border border-border rounded-[var(--ds-radius-sm)] bg-panel [font-family:var(--ds-font-mono)]! text-[length:var(--ds-text-code)]! focus-visible:rounded-[var(--ds-radius-sm)]!"
          id="remote-name"
          data-testid="remote-name"
          type="text"
          bind:value={name}
          autocomplete="off"
          spellcheck="false"
          disabled={store.creating}
        />
      </div>

      <div class="flex min-w-0 flex-col gap-1">
        <label class="text-text-secondary text-[length:var(--ds-text-micro)] font-semibold tracking-[0.02em]" for="remote-provider">Provider</label>
        <input
          class="min-w-0 px-2 py-1 border border-border rounded-[var(--ds-radius-sm)] bg-panel [font-family:var(--ds-font-mono)]! text-[length:var(--ds-text-code)]! focus-visible:rounded-[var(--ds-radius-sm)]!"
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

      <div class="flex min-w-0 flex-col gap-1 col-span-full">
        <label class="text-text-secondary text-[length:var(--ds-text-micro)] font-semibold tracking-[0.02em]" for="remote-params">Parâmetros</label>
        <textarea
          class="min-w-0 px-2 py-1 border border-border rounded-[var(--ds-radius-sm)] bg-panel [font-family:var(--ds-font-mono)]! text-[length:var(--ds-text-code)]! focus-visible:rounded-[var(--ds-radius-sm)]! min-h-[4.5rem] resize-y"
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
        <p class="p-3 border rounded-[var(--ds-radius-md)] [border-color:color-mix(in_srgb,var(--ds-color-danger)_35%,transparent)] [background:color-mix(in_srgb,var(--ds-color-danger)_10%,transparent)] [color:color-mix(in_srgb,var(--ds-color-danger)_70%,var(--ds-color-text))] [font-family:var(--ds-font-mono)] text-[length:var(--ds-text-code)]" data-testid="remote-params-error" role="alert">
          {parametersError}
        </p>
      {/if}

      <button
        class="ds-button ds-button--primary col-span-full justify-self-start"
        type="submit"
        data-testid="remote-create-submit"
        disabled={store.creating}
      >
        Adicionar remote
      </button>
    </form>

    {#if store.createError !== null}
      <p class="p-3 border rounded-[var(--ds-radius-md)] [border-color:color-mix(in_srgb,var(--ds-color-danger)_35%,transparent)] [background:color-mix(in_srgb,var(--ds-color-danger)_10%,transparent)] [color:color-mix(in_srgb,var(--ds-color-danger)_70%,var(--ds-color-text))] [font-family:var(--ds-font-mono)] text-[length:var(--ds-text-code)]" data-testid="remotes-create-error" role="alert">
        {store.createError}
      </p>
    {/if}

    {#if store.refreshing}
      <p class="inline-flex items-center gap-2 text-text-secondary text-[length:var(--ds-text-small)]" data-testid="remotes-busy" role="status">
        <span class="size-[0.65rem] rounded-pill border-2 [border-color:color-mix(in_srgb,var(--ds-color-text)_18%,transparent)] [border-top-color:var(--ds-color-brand)] animate-[remotes-spin_0.8s_linear_infinite]" aria-hidden="true"></span>
        Carregando remotes…
      </p>
    {/if}

    {#if store.error !== null}
      <p class="p-3 border rounded-[var(--ds-radius-md)] [border-color:color-mix(in_srgb,var(--ds-color-danger)_35%,transparent)] [background:color-mix(in_srgb,var(--ds-color-danger)_10%,transparent)] [color:color-mix(in_srgb,var(--ds-color-danger)_70%,var(--ds-color-text))] [font-family:var(--ds-font-mono)] text-[length:var(--ds-text-code)]" data-testid="remotes-error" role="alert">
        {store.error}
      </p>
    {/if}

    {#if store.removalError !== null}
      <p class="p-3 border rounded-[var(--ds-radius-md)] [border-color:color-mix(in_srgb,var(--ds-color-danger)_35%,transparent)] [background:color-mix(in_srgb,var(--ds-color-danger)_10%,transparent)] [color:color-mix(in_srgb,var(--ds-color-danger)_70%,var(--ds-color-text))] [font-family:var(--ds-font-mono)] text-[length:var(--ds-text-code)]" data-testid="remotes-remove-error" role="alert">
        {store.removalError}
      </p>
    {/if}

    {#if store.updateError !== null}
      <p class="p-3 border rounded-[var(--ds-radius-md)] [border-color:color-mix(in_srgb,var(--ds-color-danger)_35%,transparent)] [background:color-mix(in_srgb,var(--ds-color-danger)_10%,transparent)] [color:color-mix(in_srgb,var(--ds-color-danger)_70%,var(--ds-color-text))] [font-family:var(--ds-font-mono)] text-[length:var(--ds-text-code)]" data-testid="remotes-update-error" role="alert">
        {store.updateError}
      </p>
    {/if}

    {#if store.mountError !== null}
      <p class="p-3 border rounded-[var(--ds-radius-md)] [border-color:color-mix(in_srgb,var(--ds-color-danger)_35%,transparent)] [background:color-mix(in_srgb,var(--ds-color-danger)_10%,transparent)] [color:color-mix(in_srgb,var(--ds-color-danger)_70%,var(--ds-color-text))] [font-family:var(--ds-font-mono)] text-[length:var(--ds-text-code)]" data-testid="remotes-mount-error" role="alert">
        {store.mountError}
      </p>
    {/if}

    {#if store.remotes.length > 0}
      <ul class="flex flex-col gap-2" data-testid="remotes-list">
        {#each store.remotes as remote (remote.name)}
          <li class="flex min-h-[2.75rem] flex-wrap items-center gap-2 px-3 py-2 border border-border rounded-[var(--ds-radius-md)] [background:color-mix(in_srgb,var(--ds-color-text)_2.5%,transparent)]" data-testid="remote-item">
            <span class="grid size-7 flex-none place-items-center rounded-[var(--ds-radius-sm)] [background:color-mix(in_srgb,var(--ds-color-info)_12%,transparent)] text-info" aria-hidden="true"><Icon name="cloud" size={16} /></span>
            <span class="ds-mono min-w-[6ch] flex-[1_1_4ch] text-text text-[length:var(--ds-text-code)] truncate" data-testid="remote-name-text">{remote.name}</span>
            <span
              class="ds-badge flex-none"
              data-testid="remote-lifecycle"
              data-lifecycle={remote.lifecycle}
              data-tone={lifecycleMeta[remote.lifecycle].tone}
              title={lifecycleMeta[remote.lifecycle].title}
            >
              {lifecycleMeta[remote.lifecycle].label}
            </span>
            <div class="flex flex-none items-center gap-1 ml-auto">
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
                class="flex flex-[1_0_100%] flex-col gap-2"
                data-testid="remote-edit-form"
                aria-label="Editar parâmetros de {remote.name}"
                onsubmit={(event) => {
                  event.preventDefault();
                  void submitEdit();
                }}
              >
                <div class="flex min-w-0 flex-col gap-1">
                  <label class="text-text-secondary text-[length:var(--ds-text-micro)] font-semibold tracking-[0.02em]" for="remote-edit-params">Parâmetros</label>
                  <textarea
                    class="min-w-0 px-2 py-1 border border-border rounded-[var(--ds-radius-sm)] bg-panel [font-family:var(--ds-font-mono)]! text-[length:var(--ds-text-code)]! focus-visible:rounded-[var(--ds-radius-sm)]! min-h-[4.5rem] resize-y"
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
                  <p class="p-3 border rounded-[var(--ds-radius-md)] [border-color:color-mix(in_srgb,var(--ds-color-danger)_35%,transparent)] [background:color-mix(in_srgb,var(--ds-color-danger)_10%,transparent)] [color:color-mix(in_srgb,var(--ds-color-danger)_70%,var(--ds-color-text))] [font-family:var(--ds-font-mono)] text-[length:var(--ds-text-code)]" data-testid="remote-edit-params-error" role="alert">
                    {editError}
                  </p>
                {/if}
                <div class="flex gap-2">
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
      <div class="flex flex-col items-start gap-2 text-text-muted text-[length:var(--ds-text-small)]">
        <span class="grid size-9 place-items-center border border-border rounded-[var(--ds-radius-md)] [background:color-mix(in_srgb,var(--ds-color-text)_4%,transparent)]" aria-hidden="true"><Icon name="remote" size={20} /></span>
        <p class="text-text-secondary font-semibold" data-testid="remotes-empty">Nenhum remote configurado</p>
        <span>Adicione um remote no rclone para vê-lo aqui.</span>
      </div>
    {/if}
  </div>
</section>

