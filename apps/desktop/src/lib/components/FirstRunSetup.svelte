<script lang="ts">
  import Icon from '../design/Icon.svelte';
  import type { SetupDiagnostics } from '../api/setup';
  import type { SetupStore } from '../stores/setup.svelte';
  import { ACTION_ERROR_TEXT } from '../setup/guidance';

  interface Props {
    setup: SetupStore;
  }

  let { setup }: Props = $props();

  const CHECK_LABELS: Record<string, string> = {
    rclone_binary: 'rclone instalado',
    credential_env: 'Raiz da credencial resolvida',
    credential_file: 'Arquivo de credencial (rclone-rc)',
    endpoint: 'Endpoint do RC',
    daemon_port: 'Daemon escutando na porta',
    systemd: 'Systemd de usuário',
  };

  const STATUS_TEXT: Record<string, string> = {
    ok: 'OK',
    missing: 'Ausente',
    env_missing: 'Não definida',
    file_missing: 'Arquivo não encontrado',
    unsafe_path: 'Caminho fora da raiz permitida',
    permission_too_open: 'Permissão aberta demais (precisa 0600)',
    not_utf8: 'Conteúdo não é texto UTF-8',
    bad_format: 'Formato inválido (esperado usuario:senha)',
    trailing_newline: 'Termina com newline — o app não apara',
    invalid: 'Endpoint inválido',
    accepting: 'Porta aceitando conexão',
    refused: 'Nada escutando na porta',
    unavailable: 'Indisponível',
    unknown: 'Não verificado',
  };

  const RCD_COMMAND =
    'rclone rcd --rc-addr 127.0.0.1:5572 --rc-user "<usuario>" --rc-pass "<senha>"';

  const CREDENTIAL_BLOCK: readonly string[] = [
    'export RCLONE_CREDENTIAL_ROOT="$HOME/.config/rclone-desktop-integration"',
    'mkdir -p "$RCLONE_CREDENTIAL_ROOT"',
    'printf \'%s\' "<usuario>:<senha>" > "$RCLONE_CREDENTIAL_ROOT/rclone-rc"',
    'chmod 600 "$RCLONE_CREDENTIAL_ROOT/rclone-rc"',
    RCD_COMMAND,
  ];

  interface CommandBlock {
    title: string;
    lines: readonly string[];
  }

  function statusOf(diagnostics: SetupDiagnostics, id: string): string | undefined {
    return diagnostics.checks.find((check) => check.id === id)?.status;
  }

  function installLines(family: SetupDiagnostics['family']): readonly string[] {
    if (family === 'fedora') return ['sudo dnf install rclone'];
    if (family === 'debian') return ['sudo apt install rclone'];
    return ['# Fedora/RHEL:', 'sudo dnf install rclone', '# Debian/Ubuntu:', 'sudo apt install rclone'];
  }

  function commandBlocks(diagnostics: SetupDiagnostics): CommandBlock[] {
    const blocks: CommandBlock[] = [];
    if (statusOf(diagnostics, 'rclone_binary') === 'missing') {
      blocks.push({ title: 'Instalar o rclone', lines: installLines(diagnostics.family) });
    }
    const credential = statusOf(diagnostics, 'credential_file');
    if (credential === 'permission_too_open') {
      blocks.push({
        title: 'Corrigir as permissões da credencial',
        lines: ['chmod 600 "$RCLONE_CREDENTIAL_ROOT/rclone-rc"'],
      });
    } else if (credential !== undefined && credential !== 'ok') {
      blocks.push({ title: 'Credencial do RC (uma vez, no terminal)', lines: CREDENTIAL_BLOCK });
    }
    if (statusOf(diagnostics, 'endpoint') === 'invalid') {
      blocks.push({
        title: 'Endpoint do RC',
        lines: ['export RCLONE_RC_ENDPOINT="http://127.0.0.1:5572"'],
      });
    }
    if (
      credential === 'ok' &&
      statusOf(diagnostics, 'endpoint') === 'ok' &&
      statusOf(diagnostics, 'daemon_port') === 'refused'
    ) {
      blocks.push({ title: 'Subir o daemon autenticado', lines: [RCD_COMMAND] });
    }
    return blocks;
  }

  let diagnostics = $derived(setup.diagnostics);
  let blocks = $derived(diagnostics ? commandBlocks(diagnostics) : []);
  // Env/endpoint fixes live in the launching terminal's process
  // environment: rechecking from here cannot observe another terminal's
  // export, so those cases must say "reopen from that terminal" instead
  // of promising a recheck fix (ACR PR #596 ADVISORY-4).
  let envFixNeedsReopen = $derived(
    diagnostics !== null &&
      (statusOf(diagnostics, 'credential_env') === 'missing' ||
        statusOf(diagnostics, 'endpoint') === 'invalid'),
  );

  let copiedTitle = $state<string | null>(null);

  async function copyBlock(block: CommandBlock) {
    try {
      await navigator.clipboard.writeText(block.lines.join('\n'));
      copiedTitle = block.title;
    } catch {
      // Clipboard may be unavailable (permissions/headless): the command
      // stays selectable text, so no extra error surface is added.
      copiedTitle = null;
    }
  }

  // The bridge enforces the same preconditions; the start button only
  // appears when they already hold so the panel never offers a doomed
  // action (spec 010 FR-001/FR-008).
  let canStartDaemon = $derived(
    diagnostics !== null &&
      statusOf(diagnostics, 'rclone_binary') === 'ok' &&
      statusOf(diagnostics, 'credential_file') === 'ok' &&
      statusOf(diagnostics, 'endpoint') === 'ok' &&
      // Absent check = older bridge; never block on it. Present and
      // unavailable = do not offer a doomed action (spec 011 US1).
      statusOf(diagnostics, 'systemd') !== 'unavailable',
  );
</script>

<section class="ds-panel" data-testid="first-run-setup" aria-labelledby="first-run-setup-title">
  <div class="ds-panel__header">
    <h1 class="ds-panel__title" id="first-run-setup-title">
      <Icon name="alert" size={16} />
      Diagnóstico de primeira execução
    </h1>
  </div>
  <div class="ds-panel__body flex flex-col gap-3 text-[length:var(--ds-text-small)]">
    <p class="m-0 text-text-muted">
      O app ainda não pode abrir o painel principal porque falta alguma pré-condição do RC
      autenticado em loopback. Quando a própria janela pode resolver — obter o rclone, gerar a
      credencial ou subir/parar o daemon supervisionado — use o botão ao lado do item. Os
      comandos abaixo seguem como saída manual equivalente, sem terminal obrigatório.
    </p>

    {#if setup.error}
      <p class="m-0 text-danger" role="alert" data-testid="first-run-setup-error">
        Não foi possível ler o diagnóstico: {setup.error}
      </p>
    {:else if diagnostics === null}
      <p class="m-0 text-text-muted" data-testid="first-run-setup-loading">Verificando…</p>
    {:else if diagnostics.ready}
      <div data-testid="first-run-setup-ready">
        <p class="m-0 flex items-center gap-2 text-success">
          <Icon name="check" size={16} />
          Tudo pronto: credencial e endpoint válidos.
        </p>
        <p class="m-0 mt-2 text-text-muted">
          Feche e reabra o app para entrar no painel principal — nesta janela o cliente RC ainda
          não foi criado.
        </p>
        {#if statusOf(diagnostics, 'daemon_port') === 'refused' && canStartDaemon}
          <p class="m-0 mt-2 text-text-muted">
            O daemon ainda não está escutando: suba o supervisionado aqui ou por fora.
          </p>
          <button
            type="button"
            class="ds-button ds-button--ghost min-h-11 mt-2"
            data-testid="first-run-setup-action-daemon-start"
            disabled={setup.action !== null}
            onclick={() => void setup.startDaemon()}
          >
            {setup.action === 'start' ? 'Subindo o daemon…' : 'Subir daemon'}
          </button>
        {/if}
      </div>
    {:else}
      <ul class="flex flex-col gap-2 m-0 p-0 list-none" data-testid="first-run-setup-checks">
        {#each diagnostics.checks as check (check.id)}
          <li class="flex items-center gap-2 min-h-11 flex-wrap">
            <Icon
              name={check.status === 'ok' || check.status === 'accepting' ? 'check' : 'alert'}
              size={16}
            />
            <span class="flex-1 min-w-0 [overflow-wrap:anywhere] text-text">
              {CHECK_LABELS[check.id] ?? check.id}
            </span>
            <span class="ds-badge" data-tone={check.status === 'ok' || check.status === 'accepting' ? 'success' : 'danger'}>
              {STATUS_TEXT[check.status] ?? check.status}
            </span>
            {#if check.id === 'rclone_binary' && check.status === 'missing'}
              <button
                type="button"
                class="ds-button ds-button--ghost min-h-11"
                data-testid="first-run-setup-action-binary"
                disabled={setup.action !== null}
                onclick={() => void setup.provisionBinary()}
              >
                {setup.action === 'provision' ? 'Obtendo o rclone…' : 'Obter o rclone'}
              </button>
            {:else if check.id === 'credential_file' && (check.status === 'env_missing' || check.status === 'file_missing')}
              <button
                type="button"
                class="ds-button ds-button--ghost min-h-11"
                data-testid="first-run-setup-action-credential"
                disabled={setup.action !== null}
                onclick={() => void setup.generateCredential()}
              >
                {setup.action === 'generate' ? 'Gerando a credencial…' : 'Gerar credencial'}
              </button>
            {:else if check.id === 'daemon_port' && check.status === 'refused' && canStartDaemon}
              <button
                type="button"
                class="ds-button ds-button--ghost min-h-11"
                data-testid="first-run-setup-action-daemon-start"
                disabled={setup.action !== null}
                onclick={() => void setup.startDaemon()}
              >
                {setup.action === 'start' ? 'Subindo o daemon…' : 'Subir daemon'}
              </button>
            {:else if check.id === 'daemon_port' && check.status === 'accepting'}
              <button
                type="button"
                class="ds-button ds-button--ghost min-h-11"
                data-testid="first-run-setup-action-daemon-stop"
                disabled={setup.action !== null}
                onclick={() => void setup.stopDaemon()}
              >
                {setup.action === 'stop' ? 'Parando o daemon…' : 'Parar daemon'}
              </button>
            {/if}
          </li>
        {/each}
      </ul>

      {#if envFixNeedsReopen}
        <p class="m-0 text-text-muted" data-testid="first-run-setup-env-hint">
          A raiz da credencial é resolvida pelo app (env quando presente, senão o padrão por
          usuário) e as ações acima dispensam export manual. Já um endpoint inválido vem da env
          do terminal que lança o app: corrija lá, feche e reabra o app a partir desse terminal.
        </p>
      {/if}

      {#each blocks as block (block.title)}
        <div data-testid="first-run-setup-block">
          <h2 class="m-0 mb-1 text-[length:var(--ds-text-small)] text-text">{block.title}</h2>
          <pre class="m-0 whitespace-pre-wrap [overflow-wrap:anywhere] rounded-[var(--ds-radius-md)] border border-border bg-elevated p-3 text-[length:var(--ds-text-code)] text-text"><code>{block.lines.join('\n')}</code></pre>
          <button
            type="button"
            class="ds-button ds-button--ghost min-h-11 mt-2"
            data-testid="first-run-setup-copy"
            aria-label={`${copiedTitle === block.title ? 'Copiado' : 'Copiar comando'}: ${block.title}`}
            onclick={() => void copyBlock(block)}
          >
            <Icon name={copiedTitle === block.title ? 'check' : 'copy'} size={16} />
            {copiedTitle === block.title ? 'Copiado' : 'Copiar comando'}
          </button>
        </div>
      {/each}
    {/if}

    {#if setup.actionError}
      <p class="m-0 text-danger" role="alert" data-testid="first-run-setup-action-error">
        A última ação falhou: {ACTION_ERROR_TEXT[setup.actionError] ?? setup.actionError}.
      </p>
    {/if}

    <div>
      <button
        type="button"
        class="ds-button ds-button--ghost min-h-11"
        data-testid="first-run-setup-recheck"
        disabled={setup.refreshing}
        onclick={() => void setup.refresh()}
      >
        <Icon name="refresh" size={16} />
        Verificar de novo
      </button>
    </div>
  </div>
</section>
