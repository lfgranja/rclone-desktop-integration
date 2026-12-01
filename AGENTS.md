# Repository Guidelines

## Project Overview

Satélite da MDMV Dark Factory: GUI multiplataforma para rclone no espírito OneDrive/Google Drive. Objetivo (`specs/001-rclone-desktop-integration/spec.md:9`, stories P1–P4): converter estado do VFS em um **modelo canônico único** e exibi-lo em painel, overlays de gerenciador de arquivos e provedor SAF Android, sem duplicar estado operacional e sem exigir CLI do usuário. Spec: 22 FRs (`FR-001`–`FR-022`) + 8 SCs (`SC-001`–`SC-008`); `tasks.md` com `T001`–`T039` (0/39 marcados `[x]`; marcação exige [EV] por tarefa/autorização B9).

Estado verificado (2026-12-01, `dev @ 18df0ee`): PR #174 (`dev → main`, `7fe5b00`) foi mesclado por humano (`lfgranja`), **não por agente**. Depois dele, `dev` recebeu PRs #175 (`feca8c1`, docs), #176 (`2e7f366`, reconciliação main→dev), #177 (`d75a5a9`, `list_remotes` read-only), #178 (`416ae95`, síntese AGENTS.md), #179 (`17af035`, ACL/capability Tauri), #180 (`da2154d`, painel read-only de remotes) e #182 (`18df0ee`, proptest de `Preference`); PR #181 foi **fechado sem merge** (badge per-remote enganoso com mount único). A promoção `dev → main` segue via PR #183, escalada ao SWE. Gate autoritativo `bash verify.sh`; CI `MDMV satellite CI` / `verify.sh (MDMV satellite gate)`. Promoção/deploy em `main` permanecem decisão humana; efeito de produção `[NV]`.

Autoridade (maior → menor): `.specify/memory/constitution.md` v1.3.0 → `~/development/MDMV/STACK_TECNOLOGICA_MDMV.md` → `spec.md`/`plan.md` → ADRs `0001`–`0004` → este arquivo. Em conflito, a constituição prevalece.

## Architecture & Data Flow

Arquitetura Aroeira adaptada: `libs/domain/` é Rust puro e IO-free (`#![forbid(unsafe_code)]`); `libs/infra/` contém adaptadores concretos; `apps/desktop/` tem Svelte 5 (Vite/Vitest/Playwright) e `src-tauri/` autônomo (Tauri 2.13.0, fora do workspace raiz). Workspace raiz: `libs/domain`, `libs/infra` (`Cargo.toml`).

O domínio expõe cinco portas em `libs/domain/src/ports.rs`, todas `Send + Sync` com futures RPITIT:
- `StatusSource`: `query(&[ManagedPath]) -> Result<Vec<PathStatus>>` — 1 `PathStatus` por path; resposta stale nunca apresentada como atual.
- `RcClient`: `config()`, `validate()`, `query_status()`, `list_remotes()`, `add_remote()`, `update_remote()`, `remove_remote()`.
- `OverlayAdapter`: `capabilities()`, `apply(&[OverlayDecision])`.
- `StateStore`: `load_preferences()`, `save_preferences(&Preference)`.
- `AuthProvider`: `resolve(&CredentialRef)`, `verify(&AuthSession, &[u8])`, `end(&AuthSession)`.

Fluxo implementado: payload RC → `HttpRcClient` (`libs/infra/src/rc/http_client.rs`; POST loopback, Basic auth, timeout 5 s, `/vfs/file-status` e `/config/*`) → `parse_contract` com `RcContractConfig` externo (`RCLONE_RC_CONTRACT`: `Fork` default / `Upstream`) → `Vec<PathStatus>` canônico → `StatusService`/`OverlayDecisionService` → `OverlayDecision`. Atualizações de overlay são chaveadas por `source_generation`/`has_change_from`, não por comparação de valor (`libs/domain/src/model.rs`). `RemoteService` (`libs/domain/src/service/remote_service.rs`) valida e delega CRUD de remotes ao `RcClient`; não conecta, não persiste estado operacional e não trata credenciais.

Lifecycle local (ciclo 026, [EV]): `project_lifecycle` em `libs/domain/src/service/remote_lifecycle.rs` projeta `RemoteLifecycle` (`Invalid → Connected → Disconnected`) de forma pura a partir de `RemoteConfig` + `PathStatus` mount/VFS + `now`, sem endpoint RC inventado, shell-out com credenciais ou persistência operacional. Command Tauri `remote_lifecycle` deriva config/mount/VFS via `RcClient` + `StatusService` na mesma `AppState`; `list_remotes` expõe nomes read-only via `ErasedRcClient` (PR #177). Frontend consome via `apps/desktop/src/lib/api/remotes.ts`.

FR-014/FR-015 no domínio: paths fora do mount viram `Unmanaged`; symlinks resolvidos lexicalmente pelo texto do adaptador. Estado operacional (remotes, cache VFS, uploads) pertence somente ao rclone; `StateStore` persiste apenas `Preference` com escrita atômica `0o600`. Nenhuma apresentação lê RC/config do rclone diretamente; commands Tauri recebem só paths/nome e devolvem DTOs/strings sanitizados (sem credencial/endpoint/detalhe interno). `AppState` mantém `Arc<AtomicU64>` de geração compartilhada.

ACL Tauri (PR #179, [EV]): `apps/desktop/src-tauri/build.rs` registra `query_status`, `remote_lifecycle` e `list_remotes` em `AppManifest::commands`, e `capabilities/default.json` concede `allow-query-status`, `allow-remote-lifecycle`, `allow-list-remotes`. A projeção de lifecycle é **do painel, não de cada remote**: `main.rs` usa um único mount (`RCLONE_DESKTOP_MOUNT_ROOT`, `mount_id` `"rclone"`), então `remote_lifecycle` não correlaciona nome→mount; badge per-remote exigiria um registro local remoto↔mount (backlog; ver PR #181).

## Key Directories

| Caminho | Finalidade |
|---|---|
| `libs/domain/` | Rust puro, IO-free: `ports.rs`, `model.rs`, `error.rs`, `service/` (`status_service`, `path_classifier`, `batch_coalescer`, `degradation`, `overlay_decision`, `remote_service`, `remote_lifecycle`). |
| `libs/infra/` | Adaptadores: `rc/` (`HttpRcClient`, `InMemoryRcClient`, `FileAuthProvider`, contrato `parse_contract` fork/upstream), `storage/` (`FileStateStore`, `PathValidator`, `SecureFileCreator` 0o600), `fake.rs` (`FakeStatusSource`). |
| `apps/desktop/` | Frontend Svelte 5/Vite: `src/lib/api` (tauri/remotes), `src/lib/stores`, `src/lib/components`, `src/routes`, `tests/e2e`; `src-tauri/` crate autônomo (Tauri 2.13.0, commands `query_status`, `remote_lifecycle`, `list_remotes`). |
| `tests/` | Suíte cross-crate raiz: `status_source_contract.rs`, `contract/run_conformance.rs` + fixtures JSON (ADAPT 20/20). Requer `[[test]]` wiring em `libs/infra/Cargo.toml`. |
| `libs/domain/tests/`, `libs/infra/tests/` | Integração por pacote (auto-descoberta): proptest, contratos RC/storage/auth/status, `remote_service`, `remote_lifecycle`, `rc_bind_auth_matrix`. |
| `scripts/ci/` | Gates SDD e higiene: `check_sdd_completeness.py`, `check_work_order_dag.py`, `check_task_id_uniqueness.py`, `check_converge_append_only.py`, `check_secrets_hygiene.py`, `check_secrets.sh`, probes RC lab. |
| `.specify/` | Constituição, `STATE.md` (topo corrente), workflows/templates/scripts, `validations/` (evidência/roadmaps), assessments, releases. |
| `specs/001-rclone-desktop-integration/` | `spec.md`, `plan.md`, `tasks.md` (T001–T039), `clarify.md`, `analyze.md`, `converge.md` (append-only), `checklists/requirements.md`. |
| `docs/adr/`, `docs/governance/` | ADRs `0001`–`0004` e baselines de gates SDD. |
| `gui/`, `rclone_rc_client/`, `rclone-vfs-native-library/`, `devDOCS/` | Legado Python/GTK, fora do escopo do produto Tauri+Svelte. |

## Development Commands

Gate autoritativo (raiz): `bash verify.sh`. Ordem: `cargo fmt --all -- --check` → `cargo clippy --all-targets --locked -- -D warnings` → `cargo nextest run --workspace --locked` → `cargo deny check` → `cargo audit` → 4 gates SDD Python → `npm --prefix apps/desktop ci` → `npm --prefix apps/desktop run check` → `npm --prefix apps/desktop run test:unit` → `npm --prefix apps/desktop run test:e2e` → `bash scripts/ci/check_secrets.sh` → `echo "verify: PASS"`.

```sh
# Rust workspace
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo nextest run --workspace --locked
cargo nextest run -E 'binary(remote_lifecycle)' --nocapture

# Tauri crate autônomo (também checado no CI antes do verify)
cargo fmt --manifest-path apps/desktop/src-tauri/Cargo.toml -- --check
cargo clippy --manifest-path apps/desktop/src-tauri/Cargo.toml --all-targets --locked -- -D warnings
cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked

# Frontend (apps/desktop)
npm --prefix apps/desktop ci
npm --prefix apps/desktop run check
npm --prefix apps/desktop run test:unit
npm --prefix apps/desktop run test:e2e

# Gates SDD
python3 scripts/ci/check_sdd_completeness.py --root .
python3 scripts/ci/check_work_order_dag.py --root . specs/001-rclone-desktop-integration/tasks.md
python3 scripts/ci/check_task_id_uniqueness.py --root .
python3 scripts/ci/check_converge_append_only.py --root .
```

## Code Conventions & Common Patterns

- **Formatação/lint:** Rust `max_width = 100` (`rustfmt.toml`), `clippy::pedantic = "deny"` (`Cargo.toml` workspace + crate Tauri), `-D warnings`, MSRV `1.100.0` (`rust-toolchain.toml`, `clippy.toml`), `#![forbid(unsafe_code)]` em crates Rust. Sem `.unwrap()`/`.expect()` em produção; sem segredo em `Debug`/`Display`/erro/log.
- **Naming:** Rust `snake_case` / `PascalCase` / `SCREAMING_SNAKE_CASE`; testes `*_contract.rs`, `*_proptest.rs`; integração root com `[[test]]` wiring; Svelte `*.spec.ts`; features `specs/NNN-slug/`; tarefas `T###`; ADRs `NNNN-slug.md`.
- **Erros/async:** `Result<T,E>` + `?`; `thiserror` em libs (`StatusError`, `AuthError`, `OverlayError`, `StoreError`). Portas usam `impl Future + Send`; domínio/infra sem tokio. `HttpRcClient` é síncrono no std, exposto por `async fn`; Tokio só dev-dep Tauri.
- **DI/segurança:** portas no domínio, adaptadores em infra; `RcConfig::validate` antes de IO; RC HTTP loopback com Basic auth; `CredentialRef`/`RemoteConfig` redigem valores; `verify_credentials` usa `subtle::ConstantTimeEq`; `RCLONE_RC_CONTRACT` seleciona fork/upstream fora da apresentação.
- **Estado/DTO:** `PathStatus` carrega `observed_at`/`stale`/`generation`; `is_current_as_of` rejeita stale/futuro. `OverlayDecision` ignora stale/futuro/`Unmanaged` e deduplica por geração. `AppState` usa `Arc<AtomicU64>` monotônico compartilhado. DTO Tauri sanitizado (`StatusDto`) não expõe credencial/endpoint/detalhe interno.
- **Frontend:** Svelte 5 runes (`$state/$derived/$effect/$props`), nunca `export let`; TS estrito; `?mock=1` habilita `MockStatusClient` só para mock; produção não faz fallback silencioso.
- **Processo:** SDD `constitution → ... → specify → clarify → plan → checklist → tasks → analyze → taskstoissues → implement → converge → validate → release`; `converge` append-only; R4 antes de R7; TDD obrigatório; revisão LLM advisory, nunca gate. `[EV]` requer comando+saída+data; `[NV]` permanece `[NV]`.

## Important Files

| Caminho | Por que importa |
|---|---|
| `.specify/memory/constitution.md`, `CHANGELOG.md` | Autoridade v1.3.0, princípios MUST, portarias R1–R7. |
| `specs/001-rclone-desktop-integration/{spec,plan,tasks,converge,analyze,clarify}.md` | Contrato de produto/arquitetura/tarefas, DAG, riscos, convergência append-only. |
| `.specify/validations/rclone-desktop-integration/{evidence,validate,test-roadmap,r6-mapping}.md` | Ledger de evidência, estado R4, roadmap e mapeamento R6. |
| `.specify/memory/STATE.md` | Estado de decisão/execução; topo corrente. |
| `libs/domain/src/{ports,model,error}.rs` | Contratos, modelos canônicos, erros com redaction. |
| `libs/domain/src/service/{status_service,overlay_decision,remote_service,remote_lifecycle}.rs` | Lógica central: consulta/degradação, decisão overlay, CRUD remoto, projeção lifecycle pura. |
| `libs/infra/src/rc/{http_client,contract,mod}.rs` | Transporte RC, parsing fork/upstream, auth/loopback/timeout. |
| `libs/infra/src/storage/{file_state_store,path_validator,secure_file}.rs` | Persistência de `Preference` e I/O seguro 0o600. |
| `apps/desktop/src-tauri/src/{main,lib,state,commands,dto}.rs` | Ponte Tauri read-only e registro de commands. |
| `apps/desktop/src/lib/api/{tauri,remotes}.ts`, `apps/desktop/src/lib/stores/{status,remotes}.svelte.ts`, `apps/desktop/src/lib/components/RemoteManager.svelte` | Contratos frontend/Tauri, mocks determinísticos, stores de status/remotes, painel read-only de remotes. |
| `verify.sh`, `.github/workflows/ci.yml` | Gate autoritativo e CI (sem deploy/release). |
| `Cargo.toml`, `rust-toolchain.toml`, `rustfmt.toml`, `clippy.toml`, `deny.toml` | Workspace, toolchain, lint, supply-chain. |
| `apps/desktop/package.json`, `vite.config.ts`, `playwright.config.ts` | Scripts/tooling frontend e configuração de testes. |

## Runtime/Tooling Preferences

- **Rust:** edição 2021, toolchain `1.100.0` com `rustfmt`+`clippy`; workspace raiz `libs/domain`, `libs/infra` (`publish = false`); deps comuns `thiserror`, `subtle`, `serde_json`; crate Tauri autônomo em `apps/desktop/src-tauri/` (`tauri = "=2.13.0"`, `tauri-build = "=2.8.0"`, `Cargo.lock` próprio, Tokio dev-dep). Sem runtime async no domínio.
- **Node/npm:** Node 22 no CI; use **npm** (lockfile v3), não Bun/pnpm/yarn. Scripts: `check`, `test:unit`, `test:e2e`, `dev`, `build`. Vitest `^3`, Playwright `1.65.1`, Vite `^6`, Svelte 5, TS `^5`.
- **Python:** 3.12 no CI para gates SDD; scripts exigem `python3` com `yaml` (gate falha se PyYAML ausente). Overrides: `SPECKIT_PYTHON_EXECUTABLE` (canônico), `SPECKIT_PYTHON` (deprecated).
- **Spec Kit:** `.specify/feature.json` aponta para `specs/001-rclone-desktop-integration`; extensions `github`, `bug`, `assess`.
- **Operação:** merge em `main`/deploy/release humano; sem criar webhook, auto-merge, proteção de branch ou workflow de deploy sem autorização explícita.

## Testing & QA

- **Frameworks:** `cargo nextest` workspace (`--locked`); `cargo test` no crate Tauri autônomo; Vitest (`src/**/*.spec.ts`); Playwright E2E (`tests/e2e`, base `127.0.0.1:4173`, mock `?mock=1`).
- **Layout:** `libs/*/tests` auto-descobertos; `tests/` raiz requer `[[test]]` em `libs/infra/Cargo.toml`; Tauri integration tests em `apps/desktop/src-tauri/tests`.
- **Padrões:** TDD (RED antes de GREEN), `proptest` para invariantes, `tempfile`/I/O controlado, fakes/loopback determinísticos (`FakeStatusSource`, servidores RC locais, `Waker::noop()`), asserts de redaction/segurança, fixtures fork/upstream 20/20.
- **Cobertura verificada [EV recente]**: ADAPT 20/20 fork/upstream; proptests/invariantes; storage 0o600; auth/session; RcClient/HttpRcClient/StatusSource; RemoteService/CRUD; remote_lifecycle; Tauri commands 10 testes integração (2 status + 5 lifecycle + 3 list_remotes); frontend Vitest 4 arquivos/10 testes (inclui `remote_manager.spec.ts`) e Playwright 5/5 (PR #180); `libs/infra/tests/preference_proptest.rs` 2 proptests (PR #182). Sem cobertura de código configurada (`tarpaulin/llvm-cov/grcov` ausentes).
- **Ainda [NV]**: RC autenticado real em produto, matriz bind/auth real, FUSE/mount real, overlays 5 gerenciadores, lifecycle real connect/disconnect `rclone rcd`, UI remota completa, SAF Android, p95/10k em produto, instalação limpa 4/4+3/3, regressão tripla, R4/SC-001–SC-008 completos, R7 release/deploy. RED original de T005/T006/T008/T010/T028 permanece permanentemente [NV].
