# Repository Guidelines

## Project Overview

Satélite da MDMV Dark Factory: GUI multiplataforma para rclone no espírito OneDrive/Google Drive. Objetivo (`specs/001-rclone-desktop-integration/spec.md:9`, stories P1–P4): converter estado do VFS em um **modelo canônico único** e exibi-lo em painel, overlays de gerenciador de arquivos e provedor SAF Android, sem duplicar estado operacional e sem exigir CLI do usuário. Spec: 22 FRs (`FR-001`–`FR-022`) + 8 SCs (`SC-001`–`SC-008`); `tasks.md` com `T001`–`T039`.

Estado verificado (2026-12-01, `dev @ 45dcd0a`): ciclo 026 mesclado em `dev` via PR #173 (`da67fd0`, 2026-11-30T22:22:38Z); PR #174 (`dev → main`) mesclado por humano (`lfgranja`, 2026-12-01T04:18:14Z, merge `7fe5b00`), **não mesclado por agente**. Gate `bash verify.sh` com banner `verify: PASS` no ciclo 026 [EV]: `cargo nextest --workspace --locked` 142 passed/0 failed (incl. `remote_lifecycle` 14/14), crate Tauri 7 passed (5 `remote_lifecycle_command` + 2 `status_command`), Vitest 4/4, Playwright 5/5, 4 gates SDD PASS, `secrets-hygiene: PASS (395, 0)`. CI remoto `verify.sh (MDMV satellite gate)` GREEN no head exato `da67fd0` (run `46526459583`, 2026-11-30T22:26:53Z) [EV]. Promoção/deploy em `main` permanecem decisão humana; efeito de produção `[NV]`.

Autoridade (maior → menor): `.specify/memory/constitution.md` v1.3.0 → `~/development/MDMV/STACK_TECNOLOGICA_MDMV.md` → `spec.md`/`plan.md` → ADRs `0001`–`0004` → este arquivo. Em conflito, a constituição prevalece.

## Architecture & Data Flow

Arquitetura Aroeira adaptada: `libs/domain/` é Rust puro e IO-free; `libs/infra/` contém adaptadores concretos; `apps/desktop/` tem Svelte 5 (Vite/Vitest/Playwright) e `src-tauri/` autônomo (Tauri 2, fora do workspace raiz).

O domínio expõe cinco portas em `libs/domain/src/ports.rs`, todas `Send + Sync` com futures RPITIT:
- `StatusSource`: `query(&[ManagedPath]) -> Result<Vec<PathStatus>>` — 1 `PathStatus` por path; resposta pode estar stale, nunca apresentada como atual.
- `RcClient`: `config()`, `validate()`, `query_status()`, `list_remotes()`, `add_remote()`, `update_remote()`, `remove_remote()`.
- `OverlayAdapter`: `capabilities()`, `apply(&[OverlayDecision])`.
- `StateStore`: `load_preferences()`, `save_preferences(&Preference)`.
- `AuthProvider`: `resolve(&CredentialRef)`, `verify(&AuthSession, &[u8])`, `end(&AuthSession)`.

Fluxo implementado: payload RC → `HttpRcClient` (`libs/infra/src/rc/http_client.rs`; POST loopback, Basic auth, timeouts de 5 s, `/vfs/file-status` e `/config/*`) → `parse_contract` com `RcContractConfig` externo (`RCLONE_RC_CONTRACT`: `Fork` default / `Upstream`) → `Vec<PathStatus>` canônico → `StatusService`/`OverlayDecisionService` → `OverlayDecision`. Atualizações de overlay são chaveadas por `source_generation`/`has_change_from`, não por comparação de valor (`libs/domain/src/model.rs`). `RemoteService` (`libs/domain/src/service/remote_service.rs`) é fachada validante sobre `RcClient`: lista/adiciona/atualiza/remove remotes; não conecta, não persiste estado operacional e não trata credenciais.

Lifecycle local (ciclo 026, [EV]): `project_lifecycle` em `libs/domain/src/service/remote_lifecycle.rs` projeta `RemoteLifecycle` (`Invalid → Connected → Disconnected`) de forma pura a partir de `RemoteConfig` + `PathStatus` de mount/VFS + `now`, sem endpoint RC inventado, sem shell-out com credenciais e sem persistência de estado operacional. O command Tauri `remote_lifecycle` (`apps/desktop/src-tauri/src/commands/remotes.rs`) deriva config/mount/VFS via `RcClient` + `StatusService` sobre a mesma `AppState`; o frontend consome via `apps/desktop/src/lib/api/remotes.ts`.

FR-014/FR-015 no domínio: paths fora do mount viram `Unmanaged`; symlinks resolvidos lexicalmente pelo texto do adaptador. Estado operacional (remotes, cache VFS, uploads) pertence somente ao rclone; `StateStore` persiste apenas `Preference` com escrita atômica `0o600`. Nenhuma apresentação lê RC/config do rclone diretamente; commands Tauri recebem só paths/nome e devolvem DTOs sanitizados (sem credencial/endpoint/detalhe interno). `AppState` mantém `Arc<AtomicU64>` de geração compartilhada para não reiniciar a geração degradada a cada chamada.

## Key Directories

| Caminho | Finalidade |
|---|---|
| `libs/domain/` | Rust puro, IO-free: `ports.rs`, `model.rs`, `error.rs`, `service/` (`status_service`, `path_classifier`, `batch_coalescer`, `degradation`, `overlay_decision`, `remote_service`, `remote_lifecycle`). |
| `libs/infra/` | Adaptadores: `rc/` (`HttpRcClient`, `InMemoryRcClient`, `FileAuthProvider`, contrato `parse_contract` fork/upstream), `storage/` (`FileStateStore`, `PathValidator`, `SecureFileCreator` 0o600), `fake.rs` (`FakeStatusSource`). |
| `apps/desktop/` | Frontend Svelte 5/Vite: `src/` (API clients, stores, componentes), `tests/` (Vitest `*.spec.ts`, Playwright E2E), `src-tauri/` crate autônomo (Tauri 2.13.0, `query_status` + `remote_lifecycle` commands). |
| `tests/` | Suíte cross-crate raiz: `status_source_contract.rs`, `contract/run_conformance.rs` + fixtures JSON (ADAPT 20/20). Precisa de `[[test]]` wiring em `libs/infra/Cargo.toml`. |
| `libs/domain/tests/`, `libs/infra/tests/` | Integração por pacote (auto-descoberta): proptest (`path_status_proptest`, `remote_lifecycle`), `remote_service`, `rc_config`, `auth_session`, `auth_provider`, `state_store_contract`, `rc_client`, `http_rc_client`, `http_status_source`, `remote_management_flow`, `secure_file_permissions`, `rc_bind_auth_matrix`. |
| `scripts/ci/` | Gates determinísticos SDD + varredura de segredos (`check_secrets_hygiene.py`, `check_sdd_completeness.py`, `check_work_order_dag.py`, `check_task_id_uniqueness.py`, `check_converge_append_only.py`, `rc_lab_probe.sh`, `rc_lab_probe_systemd.sh`). |
| `.specify/` | Constituição, `STATE.md` (topo corrente), workflows, validations/`evidence.md` (ledger A1–A88), scripts Spec Kit, extensions (`github`/`bug`/`assess`). |
| `specs/001-rclone-desktop-integration/` | `spec.md`, `plan.md`, `tasks.md` (blueprint das 5 portas, T001–T039, `Bloqueado por:`/`blocked_by:`), `converge.md` (append-only), `analyze.md`. |
| `docs/adr/`, `docs/governance/` | ADRs `0001`–`0004`, baselines de gate SDD. |
| `gui/`, `rclone_rc_client/`, `rclone-vfs-native-library/`, `devDOCS/` | Árvore legada Python/GTK, fora do escopo do produto Tauri+Svelte. |

## Development Commands

Gate autoritativo, da raiz: `bash verify.sh`. Ordem: `cargo fmt --all -- --check` → `cargo clippy --all-targets --locked -- -D warnings` → `cargo nextest run --workspace --locked` → `cargo deny check` → `cargo audit` → 4 gates SDD Python → `npm --prefix apps/desktop ci` → `run check` → `run test:unit` → `run test:e2e` → `bash scripts/ci/check_secrets.sh` → `echo "verify: PASS"`.

Crate Tauri autônomo (checagens explícitas no CI antes do gate):
```sh
cargo fmt --manifest-path apps/desktop/src-tauri/Cargo.toml -- --check
cargo clippy --manifest-path apps/desktop/src-tauri/Cargo.toml --all-targets --locked -- -D warnings
cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked
```

Workspace Rust:
```sh
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo nextest run --workspace --locked
# filtros úteis
cargo nextest run -E 'binary(remote_lifecycle)' --nocapture
cargo nextest run -E 'binary(http_status_source)' --nocapture
cargo nextest run -E 'binary(remote_management_flow)' --nocapture
cargo nextest run -E 'binary(remote_service)' --nocapture
```

Frontend:
```sh
npm --prefix apps/desktop ci
npm --prefix apps/desktop run check          # svelte-check
npm --prefix apps/desktop run test:unit       # vitest run
npm --prefix apps/desktop run test:e2e        # playwright (Chromium bundled; CI: npx playwright@1.65.1 install --with-deps chromium)
```

Gates documentais:
```sh
python3 scripts/ci/check_sdd_completeness.py --root .
python3 scripts/ci/check_work_order_dag.py --root . specs/001-rclone-desktop-integration/tasks.md
python3 scripts/ci/check_task_id_uniqueness.py --root .
python3 scripts/ci/check_converge_append_only.py --root .
```
Spec Kit (`.omp/commands/`): `speckit.specify|plan|tasks|implement|analyze|clarify|constitution|checklist|converge|github.taskstoissues|assess.*|bug.*`.

## Code Conventions & Common Patterns

- **Formatação/lint:** Rust `max_width = 100` (`rustfmt.toml`), `clippy::pedantic = "deny"` (`[workspace.lints.clippy]` + crate Tauri), `-D warnings` no CLI, MSRV `1.100.0` (`rust-toolchain.toml`, `clippy.toml`), `#![forbid(unsafe_code)]` em todos os crates Rust. Sem `.unwrap()`/`.expect()` em produção; nenhum segredo em `Debug`/`Display`/erro/log.
- **Naming:** Rust `snake_case` (funções/módulos/campos) / `PascalCase` (tipos/traits/enums) / `SCREAMING_SNAKE_CASE` (constantes); testes Rust `*_contract.rs`, `*_proptest.rs`; binários de integração com `binary(<nome>)` no nextest; Svelte `*.spec.ts`; features `specs/NNN-slug/`; tarefas `T###`; ADRs `NNNN-slug.md`. Dependência de tarefa na linha `Bloqueado por:` / `blocked_by:` — o gate do DAG lê essa linha.
- **Erros/async:** `Result<T,E>` + `?`; `thiserror` em libs (`StatusError`, `AuthError`, `OverlayError`, `StoreError`); portas usam `impl Future + Send`; domínio/infra sem tokio (testes usam `block_on` local com `Waker::noop()` e `TcpListener` loopback; `HttpRcClient` é `std` síncrono exposto por `async fn`; Tokio só como dev-dep do app Tauri).
- **DI/segurança:** portas no domínio, adaptadores em `libs/infra/`; `RcConfig::validate` roda antes de IO; endpoints `http://` loopback com Basic auth; `CredentialRef`/`RemoteConfig` redigem valores (`Debug`); `verify_credentials` usa `subtle::ConstantTimeEq`; `RCLONE_RC_CONTRACT` seleciona fork/upstream fora da apresentação.
- **Estado:** `PathStatus` carrega `observed_at`/`stale`/`generation`; `current_state_as_of(now)` aceita somente `!stale && observed_at <= now`; `OverlayDecision` ignora stale/futuro/`Unmanaged` e deduplica por geração; `StatusService` aloca gerações monotônicas (`Arc<AtomicU64>`, CAS com `saturating_add`); `Preference` é só preferência de GUI, sem estado operacional de remoto/cache/upload.
- **Processo/evidência:** ciclo SDD `constitution → intake → research → define → shape → decide → specify → clarify → plan → checklist → tasks → analyze → taskstoissues → implement → converge → validate → release`; `converge` é append-only. `[EV]` = comando + saída + data; `[NV]` permanece `[NV]`; `[INF]` é inferência; revisão de LLM é advisory, nunca gate. R4 exige capturas reais; nenhum gate é relaxado para verde. TDD obrigatório: todo incremento captura RED de asserção antes da implementação e GREEN com saída observada. Testes em `libs/*/tests/*.rs` são auto-descobertos; arquivos em `tests/` raiz exigem `[[test]]` wiring para não serem ignorados sob `--locked`.

## Important Files

| Caminho | Por que importa |
|---|---|
| `.specify/memory/constitution.md`, `CHANGELOG.md` | Autoridade v1.3.0, princípios MUST, portarias R1–R7. |
| `specs/001-rclone-desktop-integration/{spec,plan,tasks,converge,analyze}.md` | 22 FRs/8 SCs, blueprint de portas, T001–T039, converge append-only. |
| `.specify/validations/rclone-desktop-integration/evidence.md` | Ledger A1–A88+ (RED/GREEN por ciclo, URLs de run do GitHub Actions). |
| `.specify/memory/STATE.md` | Notas de decisão/execução; somente o topo é corrente. |
| `libs/domain/src/ports.rs`, `model.rs`, `error.rs` | Contratos IO-free, modelos canônicos (`PathStatus`, `Preference`, `OverlayDecision`), erros com redaction. |
| `libs/domain/src/service/remote_lifecycle.rs` | Projeção pura de lifecycle (`Invalid → Connected → Disconnected`) sem IO/RC/shell-out. |
| `libs/infra/src/rc/http_client.rs` | Transporte RC: status, `config/*`, loopback/auth, timeout 5 s, redaction de credencial. |
| `libs/infra/src/storage/` | `FileStateStore` (só `Preference`), `PathValidator`, `SecureFileCreator` (0o600 atômico). |
| `apps/desktop/src-tauri/src/{main,lib,state,commands, dto}.rs` | Ponte Tauri read-only: `query_status` + `remote_lifecycle`, `AppState`, DTOs sanitizados; credencial só em Rust via `FileAuthProvider`. |
| `apps/desktop/src/lib/api/{tauri,remotes}.ts`, `src/lib/stores/status.svelte.ts` | `invoke('query_status')`/`invoke('remote_lifecycle')`; mock só com `?mock=1` (`MockStatusClient`), nunca em produção silenciosamente. |
| `Cargo.toml`, `rust-toolchain.toml`, `rustfmt.toml`, `clippy.toml`, `deny.toml`, `verify.sh` | Workspace (`libs/domain`, `libs/infra`), edição 2021, toolchain 1.100.0, lint pedantic, política de supply-chain, gate. |
| `apps/desktop/package.json`, `package-lock.json` | npm (lockfile v3), Node 22 no CI, Vitest `^3`, `@playwright/test` `1.65.1`. |
| `.github/workflows/ci.yml` | Único job `verify` (Python 3.12, Rust via toolchain, nextest/deny/audit, Node 22 + cache npm, Playwright Chromium, checagens do crate Tauri, então `bash verify.sh`); sem deploy/release versionado. |

## Runtime/Tooling Preferences

- **Rust:** edition 2021, toolchain fixada `1.100.0` com `rustfmt`+`clippy`; workspace raiz com `libs/domain` e `libs/infra` (`publish = false`); dependências raiz dos membros: `thiserror`, `subtle`, `serde_json`; crate Tauri autônomo em `apps/desktop/src-tauri/` (`tauri = "=2.13.0"`, `tauri-build = "=2.8.0"`, `Cargo.lock` próprio, `tokio` só dev-dep). Sem runtime async no domínio; o bridge usa Tauri/IPC.
- **Node/npm:** CI fixa Node **22** com cache em `apps/desktop/package-lock.json`; use **npm**, não Bun/pnpm/yarn. Vitest `^3` (`test:unit`), Playwright `1.65.1` (`test:e2e`, Chromium bundled; CI instala com `--with-deps`), `svelte-check` (`check`), Vite `^6`, Svelte 5 runes (`$state`/`$derived`/`$effect`, nunca `export let`), TS estrito.
- **Python:** CI usa 3.12 para os gates Spec Kit; scripts exigem `python3` com `import yaml`. Override canônico: `SPECKIT_PYTHON_EXECUTABLE`; `SPECKIT_PYTHON` é deprecado. `requirements*.txt`/`uv.lock`/`pyproject.toml` na raiz referenciam pacotes Python legados (fora do produto atual).
- **Spec Kit:** inicializado em 1.4.5; `.specify/feature.json` aponta para `specs/001-rclone-desktop-integration`. Extensões: `github`, `bug`, `assess`.
- **Promoção/deploy:** merge em `main` é decisão humana; `ci.yml` não tem job de deploy. Não crie webhook, workflow, proteção de branch ou auto-merge sem autorização explícita.

## Testing & QA

Frameworks locais: `cargo nextest` (Rust, workspace `--locked`, filtros `binary(<nome>)`/`test(...)`), Vitest (`npm --prefix apps/desktop run test:unit`, `src/**/*.spec.ts`) e Playwright (`npm --prefix apps/desktop run test:e2e`, incluído no gate desde o ciclo 019, E2E do painel com `?mock=1`, 5 testes). Gate: `bash verify.sh`, banner corrente `verify: PASS`.

Cobertura de testes verificada [EV, ciclo 026]: ADAPT 20/20 nos dois contratos (fork/upstream) em fixture (`tests/contract/run_conformance.rs` + fixtures); invariantes de domínio (PBT com `proptest`: `path_status_proptest`, `remote_lifecycle`); degradação simulada (`remote_lifecycle`, `rc_bind_auth_matrix`); storage `0o600`/travessia (`secure_file_permissions`, `state_store_contract`); auth/session/AuthProvider (`auth_session`, `auth_provider`); `RcConfig`; `RcClient`/`InMemoryRcClient`; `HttpRcClient`; `StatusSource`; `RemoteService`/CRUD; ponte Tauri read-only (2 testes `status_command`, 5 `remote_lifecycle_command`); frontend Vitest 4/4 e Playwright 5/5. Não há cobertura de código configurada (nenhuma `tarpaulin`/`llvm-cov`/`grcov` no gate/CI).

Ainda `[NV]` (não promover por inferência): RC autenticado real em produto, matriz bind/auth real, FUSE/mount ausente, overlays nos cinco gerenciadores, lifecycle real `connect`/`disconnect` do `rclone rcd` (apenas projeção local pura implementada), UI real de remotes, SAF Android, p95/10.000 entradas em produto, instalação limpa, 4/4 plataformas e 3/3 gerenciadores, regressão tripla, R4/SC-001–SC-008 completos, release/deploy/R7. O RED original de T005/T006/T008/T010/T028 é permanentemente `[NV]` e não pode ser reconstruído.
