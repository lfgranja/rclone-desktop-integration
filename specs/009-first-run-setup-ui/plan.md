# Implementation Plan: Diagnóstico de primeira execução (pré-flight read-only)

**Feature**: `specs/009-first-run-setup-ui` · **Branch**: `feature/188-first-run-setup-ui` (base `origin/dev` e8f6083)
**Input**: `spec.md` (FR-001…FR-010, SC-001…SC-005), `clarify.md` (Q1–Q3), assess `first-run-setup-ui` (`Verdict: go` estreito/condicional, Option A)

## Summary

Quando a credencial/endpoint exigidos pelo startup estão ausentes ou inválidos, o binário deixa de sair sem UI e abre em modo pré-flight: janela com um único painel de diagnóstico read-only (o que falta + comando externo exato por item/família + reverificar). Nenhum cliente RC, broker ou comando mutante existe nesse modo. Com tudo pronto, o comportamento atual não muda — só ganha o comando `setup_diagnostics` respondendo `ready`.

## Technical Context (re-lido no head da worktree)

- **Startup atual**: `apps/desktop/src-tauri/src/main.rs:32-53` resolve endpoint (`RCLONE_RC_ENDPOINT`, default loopback `:5572`), valida `RcConfig`, exige `RCLONE_CREDENTIAL_ROOT`, resolve `rclone-rc` via `FileAuthProvider` (`libs/infra/src/rc/auth.rs`: `PathValidator` + rejeição `0o077` antes de ler) e monta `HttpRcClient`; broker/projeção nascem depois (`main.rs:61-105`), `Builder` em `:107-134` com 24 comandos.
- **Estado**: `AppState::new(source, mounts)` exige um `ErasedStatusSource`; `rc: Option<...>` já admite ausência (`state.rs:238-270`) e comandos de remotes falham com strings fixas quando a ponte falta.
- **Segredo**: material nunca em `Debug`/DTO/erro; compare constante no domínio; comandos devolvem strings fixas secret-free (`commands/remotes.rs`).
- **Registro triplo de comando** (armadilha do AGENTS): `generate_handler!` (`main.rs`) + `build.rs` (`AppManifest`) + `allow-*` em `capabilities/default.json` — os três ou o comando não existe.
- **Frontend**: runes Svelte 5, clientes em `lib/api/*.ts` validam payload IPC, mock só com `?mock=1` (`App.svelte:83-88`), tokens `--ds-*` sem preflight, `OverlaySetup.svelte` é o padrão de painel inline (props por store, `data-testid`, "Pular" ADR 0006 só no modo pronto).
- **Gates**: `verify.sh` (raiz, não cobre o crate Tauri) + checks do crate Tauri (`check/fmt/clippy/test --locked`) — ambos obrigatórios tocando `src-tauri`.

## Constitution Check

- VII (operacional só no rclone; presentation não lê config) ✓ — diagnóstico não lê `rclone.conf`, só nomes/códigos.
- Segredo: classificação Rust-local, payload só códigos ✓ · RC segue autenticado+loopback; pré-flight não constrói cliente ✓.
- Fail-closed preservado por separação de handler (não por flag esquecível) ✓ · sem elevação/spawn (F1/F3 fora por desenho) ✓.

## Design

### 1. Classificador de credencial (infra, puro de segredo)

Novo módulo `libs/infra/src/rc/preflight.rs` (adapter, mesmo lugar do `FileAuthProvider`):

- `CredentialCheck` (enum fechado, sem payload): `Ok | EnvMissing | FileMissing | UnsafePath | PermissionTooOpen | NotUtf8 | BadFormat | TrailingNewline`.
- `diagnose_credential(root: Option<&Path>) -> CredentialCheck`: `None`→`EnvMissing`; senão reutiliza `FileAuthProvider::new(root).resolve("rclone-rc")` e mapeia `AuthError` (`InvalidReference→UnsafePath`, `Permission→PermissionTooOpen`, `Unavailable→FileMissing`); com bytes em mãos classifica: não-UTF8→`NotUtf8`; termina com `\n` ou `\r\n`→`TrailingNewline`; sem `:` ou lado vazio→`BadFormat`; senão `Ok`. Os bytes morrem na função; nada de conteúdo sai.
- Testes de unidade com tempdirs reais: arquivo `0600` bom, `0644`, com newline, sem `:`, senha vazia, não-UTF8, ausente, raiz ausente — assertando só o código.

### 2. Sondas read-only (bridge Tauri, `commands/setup.rs`)

- `rclone_binary`: existência de executável chamado `rclone` em algum diretório do `PATH` (`std::env::split_paths`, `is_file` + bit executável em unix). **Sem spawn.**
- `daemon_port`: parse do endpoint **já validado** pela construção `RcConfig` existente no caminho pronto; no pré-flight com endpoint inválido, item `endpoint=invalid_port` e nenhuma conexão. Com endpoint válido, `TcpStream::connect_timeout` ao socket de loopback com timeout curto (≤500 ms) ⇒ `accepting|refused` — texto da UI nunca afirma "é o rclone".
- `family`: parse de `/etc/os-release` (`ID=`), função pura testável: `fedora*→Fedora`, `debian|ubuntu→Debian`, resto→Unknown.
- DTO em `dto.rs`: `SetupDiagnosticsDto { ready, family, checks: Vec<SetupCheckDto{id,status}> }`, `Serialize` apenas; `ready = endpoint válido && credential_file == Ok`.

### 3. Startup em dois modos (`main.rs`)

- Resolver endpoint + `config.validate()` continua primeiro; endpoint inválido ⇒ pré-flight (diagnóstico inclui `endpoint` inválido; hoje isso também matava o processo — a janela passa a explicar).
- Tentar material como hoje (`FileAuthProvider` + split). **Ok** ⇒ caminho atual intacto (cliente, projeção, broker, geração compartilhada), com `setup_diagnostics` somado ao handler completo.
- **Err** ⇒ pré-flight: `AppState::new(UnavailableSource, mounts)` com uma fonte-stub em `state.rs` que responde `Err(StatusError::Unavailable)` (sem rede, sem credencial), `rc: None`, sem broker/projeção; `Builder` separado cujo `generate_handler!` contém **somente** `setup_diagnostics`. Nenhum comando mutante existe nesse processo-modo — garantia estrutural, não `if` espalhado.
- `setup_diagnostics` é stateless (recalcula de env/fs/rede-loopback a cada chamada): serve aos dois modos e sustenta o "Verificar de novo" sem restart.

### 4. Frontend (`lib/api/setup.ts`, `lib/stores/setup.svelte.ts` se preciso, `lib/components/FirstRunSetup.svelte`)

- Cliente `setupDiagnostics()` espelhando `overlay_availability.ts`: valida objeto, `ready: boolean`, `family` no enum, `checks` com ids/status conhecidos e sem duplicidade; qualquer desvio ⇒ `throw` → painel de erro legível (nunca o principal).
- `FirstRunSetup.svelte`: props = diagnóstico + `onRecheck`; lista de itens com ícone/estado por código (usar `Icon` existente ou texto — sem glyph novo fora do mapa), bloco de comandos exatos por item faltante (credencial: export/mkdir/`printf '%s'`/`chmod 600`/rcd autenticado loopback; binário: dnf/apt por família), botão "Verificar de novo" (alvo 44px), estado pronto ⇒ sucesso + orientação de reabrir. Tokens `--ds-*`, utilities Tailwind como nos painéis migrados; `data-testid` estáveis.
- `App.svelte`: no mount (e só ali), se não-mock busca diagnóstico; `ready === false` ⇒ renderiza `FirstRunSetup` no lugar das seções principais (mantém header de marca/tema); erro de IPC ⇒ mostra o painel de erro, não o principal. Em mock, `?mock=1&setup=1` injeta diagnóstico não-pronto determinístico e instala `window.__setupPanel` (padrão dos demais mocks) para e2e/a11y; sem `setup=1`, mock segue `ready`.
- Testes: unidade do cliente (payload bom/ruim) em `lib/api/tests/`; componente (`lib/components/tests/first_run_setup.spec.ts`); e2e `tests/e2e/first_run_setup.spec.ts` (mock-setup: itens, comandos por família, recheck → pronto via handle do mock, axe via spec de acessibilidade existente se aplicável).

### 5. Docs

- `README.md` §Before first launch: abrir com o fato de que sem credencial o app agora abre o diagnóstico em vez de sair; procedimento manual continua sendo o conserto exibido.
- `AGENTS.md` (raiz do repo): corrigir a linha "falha startup sem env" para o comportamento de dois modos.
- Sem bump de versão (política do repo: bump só na promoção/release — CHANGELOG registra na leva de release; precedente ciclos sem bump).

## Risks

- **Pré-flight vazando superfície** (F6): mitigado pelo handler separado com 1 comando — provar por grep/teste de que o binário pré-flight não registra os demais (SC-005) e por leitura do `main.rs` na ACR.
- **Endpoint inválido também era exit silencioso**: incluir no mesmo pré-flight evita segundo modo de morte opaca.
- **TCP probe em loopback**: destino sempre o endpoint validado (loopback-only do `RcConfig::validate`); sem DNS externo (host é IP/localhost do default/env do usuário; `connect_timeout` sobre `SocketAddr` resolvido só para loopback — se o host não for loopback literal, classificar `endpoint` inválido e não conectar, coerente com o adapter `HttpRcClient`).
- **Playwright com server alheio na :4173** (armadilha conhecida): matar/conferir o ocupante antes de rodar e2e, ou porta estrita do próprio processo na captura do roteiro.
- **Cargo-queue no host**: builds podem enfileirar atrás de outra sessão; diagnosticar com `cargo-queue-status`, nunca matar o holder; `CARGO_QUEUE_OFF=1` só com carga baixa confirmada.
