<script lang="ts">
  import type { RemotesStore } from '../stores/remotes.svelte';
  import type {
    MountOption,
    MountOptionsSchema,
    MountSelection,
    RemoteLifecycle,
  } from '../api/remotes';
  import Icon from '../design/Icon.svelte';
  import UnmountQueueDialog from './UnmountQueueDialog.svelte';
  import { oauthErrorText } from '../remotes/oauth_guidance';

  interface Props {
    store: RemotesStore;
    /** Capability lookup (spec 019); unknown answers true. */
    supports?: (method: string) => boolean;
  }

  let { store, supports = () => true }: Props = $props();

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
  let showAdvancedOptions = $state(false);
  let optionSearch = $state('');
  let folderName = $state('');
  let destination = $state('');
  let parametersError = $state<string | null>(null);
  let editing = $state<string | null>(null);
  let editText = $state('');
  let editError = $state<string | null>(null);
  let optionsFor = $state<string | null>(null);
  let optionsSchema = $state<MountOptionsSchema | null>(null);
  let optionsError = $state<string | null>(null);
  let optionsValues = $state<Record<string, string>>({});
  let showAdvanced = $state(false);

  function optionKey(block: 'vfs' | 'mount', field: string): string {
    return `${block}.${field}`;
  }

  function changedSelections(): MountSelection[] {
    if (optionsSchema === null) return [];
    const selections: MountSelection[] = [];
    for (const block of ['vfs', 'mount'] as const) {
      for (const option of optionsSchema[block]) {
        const value = (optionsValues[optionKey(block, option.fieldName)] ?? '').trim();
        if (value !== '' && value !== option.default) {
          selections.push({ block, field: option.fieldName, value });
        }
      }
    }
    return selections;
  }

  async function toggleOptions(remoteName: string): Promise<void> {
    if (optionsFor === remoteName) {
      optionsFor = null;
      optionsSchema = null;
      optionsError = null;
      optionsValues = {};
      return;
    }
    optionsFor = remoteName;
    optionsSchema = null;
    optionsError = null;
    optionsValues = {};
    showAdvanced = false;
    const schema = await store.mountOptions();
    if (schema === null) {
      optionsError = store.mountError ?? 'opções indisponíveis';
      return;
    }
    optionsSchema = schema;
  }

  async function mountWithOptions(remoteName: string): Promise<void> {
    const mounted = await store.connectWithOptions(remoteName, changedSelections());
    if (mounted) {
      optionsFor = null;
      optionsSchema = null;
      optionsValues = {};
    }
  }

  function optionFields(
    schema: MountOptionsSchema,
  ): { block: 'vfs' | 'mount'; option: MountOption }[] {
    const fields: { block: 'vfs' | 'mount'; option: MountOption }[] = [];
    for (const block of ['vfs', 'mount'] as const) {
      for (const option of schema[block]) {
        if (option.advanced && !showAdvanced) continue;
        fields.push({ block, option });
      }
    }
    return fields;
  }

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
    const parameters =
      store.providerSchema !== null
        ? store.providerParameters()
        : parseParameters(parametersText);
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
      void store.loadProviderSchema('');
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

  // OAuth-class providers get the guided wizard (spec 010 tranche 2);
  // every other provider keeps the plain parameter form below. The
  // flow is entirely GUI-side: the daemon's loopback webserver hands
  // the code back to rclone, and no token is ever pasted as the
  // primary path — manual authorize remains only as a named fallback.
  const OAUTH_PRECONDITIONS: Record<string, string> = {
    drive:
      'Google Drive: se o client_id compartilhado parar de funcionar (aposentadoria anunciada para 2026), crie o seu no Google Cloud e preencha client_id/client_secret nos parâmetros.',
    onedrive: 'Microsoft OneDrive: autorize com sua conta Microsoft na página que abrir.',
    dropbox:
      'Dropbox: a porta local 53682 precisa estar livre; se um firewall bloquear, use o fallback manual abaixo.',
    pcloud: 'pCloud: autorize com sua conta pCloud na página que abrir.',
    box: 'Box: provedores Box podem exigir um app próprio (client_id/client_secret nos parâmetros).',
  };

  let oauthPrecondition = $derived(OAUTH_PRECONDITIONS[provider.trim().toLowerCase()] ?? null);
  let wizardActive = $derived(store.wizardPhase === 'starting' || store.wizardPhase === 'running');

  $effect(() => {
    if (!wizardActive) return;
    const timer = setInterval(() => void store.refreshOAuthWizard(), 2000);
    return () => clearInterval(timer);
  });

  async function startWizard(): Promise<void> {
    const parameters =
      store.providerSchema !== null
        ? store.providerParameters()
        : parseParameters(parametersText);
    if (parameters === null) {
      parametersError = 'Cada linha precisa estar no formato chave=valor.';
      return;
    }
    parametersError = null;
    await store.startOAuthWizard({ name, provider, parameters });
  }

  let copiedAuthUrl = $state(false);

  async function copyAuthUrl(): Promise<void> {
    if (store.wizardAuthUrl === null) return;
    try {
      await navigator.clipboard.writeText(store.wizardAuthUrl);
      copiedAuthUrl = true;
    } catch {
      copiedAuthUrl = false;
    }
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

  /** Short human size for the delete preview. */
  function formatBytes(value: number): string {
    const units = ['B', 'KiB', 'MiB', 'GiB', 'TiB'];
    let amount = value;
    let unit = 0;
    while (amount >= 1024 && unit < units.length - 1) {
      amount /= 1024;
      unit += 1;
    }
    return `${amount < 10 && unit > 0 ? amount.toFixed(1) : Math.round(amount)} ${units[unit]}`;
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
          onchange={() => {
            optionSearch = '';
            if (!supports('config/providers')) return;
            // Deferred so a click already in flight is not lost when the
            // options block re-renders under the pointer.
            setTimeout(() => void store.loadProviderSchema(provider), 0);
          }}
          placeholder="local, s3, drive…"
          autocomplete="off"
          spellcheck="false"
          disabled={store.creating}
        />
      </div>

      {#if store.providerSchema === null}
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
      {:else}
        <p class="col-span-full m-0 text-text-muted text-[length:var(--ds-text-small)]" data-testid="provider-options-note">
          O formulário tipado abaixo substitui o texto livre.
        </p>
      {/if}

      {#if supports('config/providers') && store.providerSchema !== null}
        <div class="col-span-full flex flex-col gap-2" data-testid="provider-options">
          <input
            class="min-w-0 px-2 py-1 border border-border rounded-[var(--ds-radius-sm)] bg-panel text-[length:var(--ds-text-code)]"
            data-testid="provider-options-search"
            aria-label="Buscar opção do provedor"
            placeholder="buscar opção"
            bind:value={optionSearch}
          />
          {#if store.providerNotice !== null}
            <p class="m-0 [color:var(--ds-color-warning)] text-[length:var(--ds-text-small)]" data-testid="provider-options-notice">
              {store.providerNotice}
            </p>
          {/if}
          {#each store.providerSchema.options.filter((option) => option.name.toLowerCase().includes(optionSearch.trim().toLowerCase())) as option (option.name)}
            {#if !option.advanced || showAdvancedOptions}
              <label class="flex min-w-0 items-center gap-2 text-[length:var(--ds-text-small)]">
                <span class="ds-mono min-w-[16ch] truncate" title={option.help}>
                  {option.name}{option.required ? ' *' : ''}
                </span>
                {#if option.sensitive}
                  <input
                    class="min-w-0 px-2 py-1 border border-border rounded-[var(--ds-radius-sm)] bg-panel [font-family:var(--ds-font-mono)] text-[length:var(--ds-text-code)]"
                    type="password"
                    data-testid="provider-option-{option.name}"
                    autocomplete="off"
                    value={store.providerValues[option.name] ?? ''}
                    oninput={(event) => store.setProviderValue(option.name, event.currentTarget.value)}
                  />
                {:else if option.kind === 'bool'}
                  <select
                    class="min-w-0 px-2 py-1 border border-border rounded-[var(--ds-radius-sm)] bg-panel text-[length:var(--ds-text-code)]"
                    data-testid="provider-option-{option.name}"
                    value={store.providerValues[option.name] ?? ''}
                    onchange={(event) => store.setProviderValue(option.name, event.currentTarget.value)}
                  >
                    <option value="">padrão ({option.default})</option>
                    <option value="true">sim</option>
                    <option value="false">não</option>
                  </select>
                {:else if option.kind === 'enum'}
                  <select
                    class="min-w-0 px-2 py-1 border border-border rounded-[var(--ds-radius-sm)] bg-panel text-[length:var(--ds-text-code)]"
                    data-testid="provider-option-{option.name}"
                    value={store.providerValues[option.name] ?? ''}
                    onchange={(event) => store.setProviderValue(option.name, event.currentTarget.value)}
                  >
                    <option value="">padrão ({option.default})</option>
                    {#each option.examples as example (example)}
                      <option value={example}>{example}</option>
                    {/each}
                  </select>
                {:else if option.kind === 'unknown'}
                  <input
                    class="min-w-0 px-2 py-1 border border-border rounded-[var(--ds-radius-sm)] bg-panel [font-family:var(--ds-font-mono)] text-[length:var(--ds-text-code)]"
                    data-testid="provider-option-{option.name}"
                    placeholder={option.default}
                    value={store.providerValues[option.name] ?? ''}
                    oninput={(event) => store.setProviderValue(option.name, event.currentTarget.value)}
                  />
                  <span class="text-text-muted text-[length:var(--ds-text-micro)]">
                    tipo não suportado (texto)
                  </span>
                {:else}
                  <input
                    class="min-w-0 px-2 py-1 border border-border rounded-[var(--ds-radius-sm)] bg-panel [font-family:var(--ds-font-mono)] text-[length:var(--ds-text-code)]"
                    type={option.sensitive ? 'password' : option.kind === 'int' ? 'number' : 'text'}
                    data-testid="provider-option-{option.name}"
                    placeholder={option.default}
                    autocomplete="off"
                    value={store.providerValues[option.name] ?? ''}
                    oninput={(event) => store.setProviderValue(option.name, event.currentTarget.value)}
                  />
                {/if}
              </label>
            {/if}
          {/each}
          <label class="flex items-center gap-2 text-[length:var(--ds-text-small)]">
            <input type="checkbox" bind:checked={showAdvancedOptions} data-testid="provider-options-advanced" />
            mostrar opções avançadas
          </label>
        </div>
      {:else if store.providerError !== null}
        <p class="col-span-full m-0 [color:var(--ds-color-warning)] text-[length:var(--ds-text-small)]" data-testid="provider-options-error" role="alert">
          {store.providerError}
        </p>
      {/if}

      {#if oauthPrecondition !== null}
        <div
          class="col-span-full flex flex-col gap-2 p-3 border border-border rounded-[var(--ds-radius-md)] bg-elevated"
          data-testid="remote-oauth-wizard"
        >
          <p class="m-0 text-text">
            Autorização OAuth guiada — sem terminal e sem colar token.
          </p>
          <p class="m-0 text-text-muted">{oauthPrecondition}</p>

          {#if store.wizardPhase === 'idle' || store.wizardPhase === 'failed'}
            <button
              type="button"
              class="ds-button ds-button--primary justify-self-start min-h-11"
              data-testid="remote-oauth-start"
              disabled={name.trim() === '' ||
                wizardActive ||
                store.remotes.some((remote) => remote.name === name.trim())}
              onclick={() => void startWizard()}
            >
              Autorizar com o provedor
            </button>
          {:else if wizardActive}
            <p class="m-0 text-text" role="status" data-testid="remote-oauth-waiting">
              Aguardando a autorização no navegador…
            </p>
            {#if store.wizardAuthUrl !== null}
              <button
                type="button"
                class="ds-button ds-button--ghost justify-self-start min-h-11"
                data-testid="remote-oauth-open"
                onclick={() => void store.openOAuthAuthUrl()}
              >
                Abrir página de autorização
              </button>
            {/if}
            <button
              type="button"
              class="ds-button ds-button--ghost justify-self-start min-h-11"
              data-testid="remote-oauth-cancel"
              onclick={() => void store.cancelOAuthWizard()}
            >
              Cancelar autorização
            </button>
          {:else if store.wizardPhase === 'done'}
            <p class="m-0 text-success" role="status" data-testid="remote-oauth-done">
              Remote autorizado e criado.
            </p>
          {/if}

          {#if store.wizardError !== null}
            <p class="m-0 text-danger" role="alert" data-testid="remote-oauth-error">
              A autorização falhou: {oauthErrorText(store.wizardError)}.
            </p>
          {/if}

          {#if store.wizardAuthUrl !== null}
            <pre class="m-0 whitespace-pre-wrap [overflow-wrap:anywhere] rounded-[var(--ds-radius-md)] border border-border bg-elevated p-3 text-[length:var(--ds-text-code)] text-text" data-testid="remote-oauth-auth-url"><code>{store.wizardAuthUrl}</code></pre>
            <button
              type="button"
              class="ds-button ds-button--ghost justify-self-start min-h-11"
              data-testid="remote-oauth-copy"
              onclick={() => void copyAuthUrl()}
            >
              {copiedAuthUrl ? 'URL copiada' : 'Copiar URL de autorização'}
            </button>
          {/if}

          <p class="m-0 text-text-muted">
            Fallback manual (só se a porta 53682 estiver bloqueada): rode
            <code>rclone authorize "{provider.trim().toLowerCase()}"</code> num terminal e cole o
            resultado no parâmetro <code>token</code> abaixo.
          </p>
        </div>
      {/if}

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
                data-testid="remote-browse"
                title="Navegar no conteúdo do remote"
                onclick={() => void store.toggleBrowser(remote.name)}
              >
                Navegar
              </button>
              <button
                class="ds-button ds-button--ghost"
                type="button"
                data-testid="remote-tools"
                title="Ferramentas de manutenção do remote"
                onclick={() => store.toggleTools(remote.name)}
              >
                Ferramentas
              </button>
              {#if remote.lifecycle !== 'Connected'}
                <button
                  class="ds-button ds-button--ghost"
                  type="button"
                  data-testid="remote-options"
                  aria-expanded={optionsFor === remote.name}
                  title="Opções de montagem"
                  disabled={store.mounting !== null}
                  onclick={() => void toggleOptions(remote.name)}
                >
                  Opções
                </button>
              {/if}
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
            {#if optionsFor === remote.name}
              <div
                class="flex flex-[1_0_100%] flex-col gap-2 border-t border-border pt-2"
                data-testid="mount-options"
              >
                {#if optionsError !== null}
                  <p class="m-0 text-[length:var(--ds-text-small)] [color:var(--ds-color-danger)]" data-testid="mount-options-error" role="alert">
                    {optionsError}
                  </p>
                {:else if optionsSchema === null}
                  <p class="m-0 text-[length:var(--ds-text-small)] opacity-70">Carregando opções…</p>
                {:else if optionFields(optionsSchema).length === 0}
                  <p class="m-0 text-[length:var(--ds-text-small)] opacity-70">
                    O daemon não anunciou opções montáveis.
                  </p>
                {:else}
                  {#each optionFields(optionsSchema) as field (field.block + field.option.fieldName)}
                    <label class="flex min-w-0 items-center gap-2 text-[length:var(--ds-text-small)]">
                      <span class="ds-mono min-w-[14ch] truncate" title={field.option.help}>{field.option.name}</span>
                      {#if field.option.kind === 'bool'}
                        <select
                          class="min-w-0 px-2 py-1 border border-border rounded-[var(--ds-radius-sm)] bg-panel text-[length:var(--ds-text-code)]"
                          data-testid="mount-option-{field.option.fieldName}"
                          bind:value={optionsValues[optionKey(field.block, field.option.fieldName)]}
                        >
                          <option value="">padrão ({field.option.default})</option>
                          <option value="true">sim</option>
                          <option value="false">não</option>
                        </select>
                      {:else if field.option.kind === 'enum'}
                        <select
                          class="min-w-0 px-2 py-1 border border-border rounded-[var(--ds-radius-sm)] bg-panel text-[length:var(--ds-text-code)]"
                          data-testid="mount-option-{field.option.fieldName}"
                          bind:value={optionsValues[optionKey(field.block, field.option.fieldName)]}
                        >
                          <option value="">padrão ({field.option.default})</option>
                          {#each field.option.examples as example (example)}
                            <option value={example}>{example}</option>
                          {/each}
                        </select>
                      {:else if field.option.kind === 'unknown'}
                        <span
                          class="text-text-muted text-[length:var(--ds-text-micro)]"
                          data-testid="mount-option-unsupported-{field.option.fieldName}"
                        >
                          tipo não suportado ({field.option.name}) — omitida
                        </span>
                      {:else}
                        <input
                          class="min-w-0 px-2 py-1 border border-border rounded-[var(--ds-radius-sm)] bg-panel [font-family:var(--ds-font-mono)] text-[length:var(--ds-text-code)]"
                          data-testid="mount-option-{field.option.fieldName}"
                          placeholder={field.option.default}
                          bind:value={optionsValues[optionKey(field.block, field.option.fieldName)]}
                        />
                      {/if}
                    </label>
                  {/each}
                  <label class="flex items-center gap-2 text-[length:var(--ds-text-small)]">
                    <input type="checkbox" bind:checked={showAdvanced} data-testid="mount-options-advanced" />
                    mostrar opções avançadas
                  </label>
                  <div class="flex gap-2">
                    <button
                      class="ds-button ds-button--primary"
                      type="button"
                      data-testid="mount-with-options"
                      disabled={store.mounting !== null}
                      onclick={() => void mountWithOptions(remote.name)}
                    >
                      Montar com opções
                    </button>
                  </div>
                {/if}
              </div>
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

    {#if supports('operations/check')}
      <div class="flex flex-col gap-2 border-t border-border pt-2" data-testid="remote-tools-panel">
        {#if store.toolsRemote !== null}
          <h3 class="m-0 text-[length:var(--ds-text-small)] font-semibold">
            Ferramentas · {store.toolsRemote}
          </h3>
          <div class="flex flex-wrap gap-2">
            <input
              class="min-w-0 px-2 py-1 border border-border rounded-[var(--ds-radius-sm)] bg-panel text-[length:var(--ds-text-code)]"
              data-testid="tools-path"
              placeholder="caminho"
              value={store.toolsPath}
              oninput={(event) => store.setToolsPath(event.currentTarget.value)}
            />
            <input
              class="min-w-0 px-2 py-1 border border-border rounded-[var(--ds-radius-sm)] bg-panel text-[length:var(--ds-text-code)]"
              data-testid="tools-dst"
              placeholder="destino (verificar)"
              value={store.toolsDst}
              oninput={(event) => store.setToolsDst(event.currentTarget.value)}
            />
            {#if store.toolsFeatures !== null && store.toolsFeatures.hashes.length > 0}
              <select
                class="min-w-0 px-2 py-1 border border-border rounded-[var(--ds-radius-sm)] bg-panel text-[length:var(--ds-text-code)]"
                data-testid="tools-hash-type"
                value={store.hashType}
                onchange={(event) => store.setHashType(event.currentTarget.value)}
              >
                {#each store.toolsFeatures.hashes as hash (hash)}
                  <option value={hash}>{hash}</option>
                {/each}
              </select>
            {:else}
              <input
                class="min-w-0 px-2 py-1 border border-border rounded-[var(--ds-radius-sm)] bg-panel text-[length:var(--ds-text-code)]"
                data-testid="tools-hash-type"
                placeholder="md5"
                value={store.hashType}
                oninput={(event) => store.setHashType(event.currentTarget.value)}
              />
            {/if}
          </div>
          <div class="flex flex-wrap gap-2">
            <button type="button" class="ds-button ds-button--ghost" data-testid="tools-verify" disabled={store.toolsBusy} onclick={() => void store.verifyPaths()}>
              Verificar
            </button>
            <button
              type="button"
              class="ds-button ds-button--ghost"
              data-testid="tools-hash"
              title={store.toolsSupports(`hash:${store.hashType}`)
                ? 'Hashear o caminho'
                : 'O backend não anuncia esse hash'}
              disabled={store.toolsBusy || !store.toolsSupports(`hash:${store.hashType}`)}
              onclick={() => void store.hashPath()}
            >
              Hashear
            </button>
            <button type="button" class="ds-button ds-button--ghost" data-testid="tools-measure" disabled={store.toolsBusy} onclick={() => void store.measurePath()}>
              Medir
            </button>
            <button
              type="button"
              class="ds-button ds-button--ghost"
              data-testid="tools-revoke"
              title={store.toolsSupports('PublicLink')
                ? 'Revogar o link público'
                : 'O backend não suporta links públicos'}
              disabled={store.toolsBusy || !store.toolsSupports('PublicLink')}
              onclick={() => void store.revokeLink()}
            >
              {store.armedTools === `revoke:${store.toolsPath}` ? 'Confirmar revogar?' : 'Revogar link'}
            </button>
          </div>
          {#if store.toolsError !== null}
            <p role="alert" class="m-0 [color:var(--ds-color-danger)] text-[length:var(--ds-text-small)]" data-testid="tools-error">
              {store.toolsError}
            </p>
          {/if}
          {#if store.checkReport !== null}
            <p class="m-0 text-[length:var(--ds-text-small)]" data-testid="tools-check">
              {store.checkReport.status} · hash {store.checkReport.hashType} · divergentes {store.checkReport.differ.length} ·
              faltantes na origem {store.checkReport.missingOnSrc.length} · no destino {store.checkReport.missingOnDst.length}
            </p>
            {#each [{ label: 'divergentes', names: store.checkReport.differ }, { label: 'faltantes na origem', names: store.checkReport.missingOnSrc }, { label: 'faltantes no destino', names: store.checkReport.missingOnDst }, { label: 'erros', names: store.checkReport.errors }] as report (report.label)}
              {#if report.names.length > 0}
                <p class="m-0 text-[length:var(--ds-text-small)]" data-testid="tools-check-{report.label}">
                  {report.label}: {report.names.join(', ')}
                </p>
              {/if}
            {/each}
          {/if}
          {#if store.toolsNotice !== null}
            <p class="m-0 text-[length:var(--ds-text-small)]" data-testid="tools-notice">{store.toolsNotice}</p>
          {/if}
          {#if store.hashLines.length > 0}
            <ul class="m-0 flex flex-col gap-0.5 p-0 list-none text-[length:var(--ds-text-small)]" data-testid="tools-hashes">
              {#each store.hashLines as line (line.hash + line.path)}
                <li><code>{line.hash}</code> {line.path}</li>
              {/each}
            </ul>
          {/if}
          {#if store.measure !== null}
            <p class="m-0 text-[length:var(--ds-text-small)]" data-testid="tools-measure-result">
              {store.measure.count} objetos · {store.measure.bytes} bytes · sem tamanho {store.measure.sizeless}
            </p>
          {/if}
        {/if}
      </div>
    {/if}

    {#if supports('operations/list')}
      <div class="flex flex-col gap-2 border-t border-border pt-2" data-testid="remote-browser">
        {#if store.browserRemote !== null}
          <div class="flex flex-wrap items-center gap-2">
            <h3 class="m-0 text-[length:var(--ds-text-small)] font-semibold">
              Navegador · {store.browserRemote}
            </h3>
            <code class="ds-mono text-[length:var(--ds-text-code)]">/{store.browserPath}</code>
            {#if store.browserPath !== ''}
              <button
                type="button"
                class="ds-button ds-button--ghost"
                data-testid="browser-up"
                onclick={() => {
                  const parts = store.browserPath.split('/');
                  parts.pop();
                  void store.browseTo(parts.join('/'));
                }}
              >
                Subir
              </button>
            {/if}
          </div>
          <div class="flex flex-wrap gap-2">
            <input
              class="min-w-0 px-2 py-1 border border-border rounded-[var(--ds-radius-sm)] bg-panel text-[length:var(--ds-text-code)]"
              data-testid="browser-folder"
              placeholder="nova pasta"
              bind:value={folderName}
            />
            <button
              type="button"
              class="ds-button ds-button--ghost"
              data-testid="browser-mkdir"
              title={store.browserSupports('CanHaveEmptyDirectories')
                ? 'Criar pasta'
                : 'O backend não suporta diretórios vazios'}
              disabled={store.browserBusy || !store.browserSupports('CanHaveEmptyDirectories')}
              onclick={() => void store.createFolder(folderName)}
            >
              Criar pasta
            </button>
            <input
              class="min-w-0 px-2 py-1 border border-border rounded-[var(--ds-radius-sm)] bg-panel text-[length:var(--ds-text-code)]"
              data-testid="browser-destination"
              placeholder="destino (ex.: backup/2026)"
              bind:value={destination}
            />
          </div>
          {#if store.browserError !== null}
            <p role="alert" class="m-0 [color:var(--ds-color-danger)] text-[length:var(--ds-text-small)]" data-testid="browser-error">
              {store.browserError}
            </p>
          {/if}
          <ul class="m-0 flex flex-col gap-1 p-0 list-none" data-testid="browser-entries">
            {#each store.browserEntries as entry (entry.path)}
              <li class="flex flex-wrap items-center gap-2 text-[length:var(--ds-text-small)]" data-testid="browser-entry">
                <span class="ds-mono">{entry.isDir ? 'dir' : 'file'} {entry.name}</span>
                {#if entry.isDir}
                  <button
                    type="button"
                    class="ds-button ds-button--ghost"
                    data-testid="browser-open"
                    onclick={() => void store.browseTo(entry.path)}
                  >
                    Abrir
                  </button>
                {/if}
                {#if entry.isDir && store.browserSupports('Copy')}
                  <button
                    type="button"
                    class="ds-button ds-button--ghost"
                    data-testid="browser-copy"
                    onclick={() => void store.copyEntry(entry, destination)}
                  >
                    Copiar para…
                  </button>
                {/if}
                {#if !entry.isDir && store.browserSupports('Move')}
                  <button
                    type="button"
                    class="ds-button ds-button--ghost"
                    data-testid="browser-move"
                    onclick={() => void store.moveEntry(entry, destination)}
                  >
                    {store.isArmed(`move:${entry.path}:${destination.trim()}`)
                      ? 'Confirmar mover?'
                      : 'Mover para…'}
                  </button>
                {/if}
                <button
                  type="button"
                  class="ds-button ds-button--ghost"
                  data-testid="browser-delete"
                  onclick={() => void store.deleteEntry(entry)}
                >
                  {store.isArmed(`delete:${entry.path}`) ? 'Confirmar apagar?' : 'Apagar'}
                </button>
                {#if store.isArmed(`delete:${entry.path}`) && store.armedMeasure}
                  <p
                    class="m-0 w-full text-text-muted text-[length:var(--ds-text-small)]"
                    data-testid="browser-delete-preview"
                  >
                    {store.armedMeasure.count} itens · {formatBytes(store.armedMeasure.bytes)}
                    {store.armedMeasure.sizeless > 0
                      ? ` (+${store.armedMeasure.sizeless} sem tamanho)`
                      : ''}
                    serão apagados
                  </p>
                {/if}
              </li>
            {/each}
          </ul>
        {/if}
      </div>
    {/if}

    {#if supports('mount/listmounts')}
    <div class="flex flex-col gap-2 border-t border-border pt-2" data-testid="mount-profile">
      <h3 class="m-0 text-[length:var(--ds-text-small)] font-semibold">Perfil de mounts</h3>
      {#if store.profile.length === 0}
        <p class="m-0 text-text-muted text-[length:var(--ds-text-small)]" data-testid="mount-profile-empty">
          Nenhuma intenção salva.
        </p>
      {:else}
        <ul class="flex flex-col gap-1 m-0 p-0 list-none" data-testid="mount-profile-items">
          {#each store.profile as intent (intent.remote)}
            <li class="text-[length:var(--ds-text-small)]" data-testid="mount-profile-item">
              <code>{intent.remote}</code> ·
              {intent.desired ? 'manter montado' : 'não montar'}
            </li>
          {/each}
        </ul>
      {/if}
      {#each store.reconcileOutcomes as outcome (outcome.remote)}
        <p class="m-0 text-text-secondary text-[length:var(--ds-text-small)]" data-testid="mount-reconcile-outcome">
          {outcome.remote}: {outcome.outcome}
        </p>
      {/each}
      {#if store.profileError}
        <p role="alert" class="m-0 [color:var(--ds-color-danger)]" data-testid="mount-profile-error">
          {store.profileError}
        </p>
      {/if}
    </div>
    {/if}
  </div>
  <UnmountQueueDialog {store} />
</section>

