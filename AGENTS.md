# Repository Guidelines

## Project Overview

Satélite da MDMV Dark Factory: integração desktop multiplataforma para rclone no espírito OneDrive/Google Drive — painel de estado por arquivo, overlays no gerenciador de arquivos, gestão de remotes, RC autenticado em loopback e Android via SAF. Objetivo (`specs/001-rclone-desktop-integration/spec.md:9`, stories P1–P4): converter o estado do VFS do rclone em um modelo canônico e exibi-lo de forma consistente em painel, overlays e provedor de documentos Android, sem duplicar estado operacional e sem depender da CLI para o usuário final.

Estado real (2026-11-29, base `dev @ 63bc270`; ciclo 017 em `feature/017-http-status-source` @ `d4dffed`): worktree git próprio (`origin = https://github.com/lfgranja/rclone-desktop-integration.git`); o HQ `/home/luis/development/MDMV` gitignora `/projetos/`, então `git status` aqui é **deste satélite**, não do HQ. Existem workspace Rust (`libs/domain`, `libs/infra`), `HttpRcClient` loopback (`libs/infra/src/rc/http_client.rs`; POST JSON, Basic auth, contrato `/vfs/file-status` fork-specific, sem TLS/CRUD remoto) e `StatusSource::query` sobre esse cliente delegando a `RcClient::query_status` (ciclo 017; consumidor `StatusService`), scaffold Svelte 5/Vitest/Playwright em `apps/desktop/`, `verify.sh`, CI e gates SDD. Ainda não há ponte Tauri, painel com fonte real, produto instalável, overlays concretos, SAF, `proptest`/`tempfile` no workspace nem evidência real de SC-001–008. `tasks.md` mantém T001–T039 desmarcados apesar dos incrementos mesclados nos ciclos 008–016 — trate isso como divergência de ledger, não como ausência de código.

Árvore Python/GTK legada (`gui/`, `rclone_rc_client/`, `rclone-vfs-native-library/`, `pyproject.toml`, `uv.lock`) permanece no checkout e em `legacy/python-2026-11-28`, fora do escopo do produto (ADR 0001/0004). Autoridade, da maior para a menor: `.specify/memory/constitution.md` (v1.3.0 ratificada em 29/11; base v1.2.0 de 23/11, `CHANGELOG.md`) → `~/development/MDMV/STACK_TECNOLOGICA_MDMV.md` (19/11/2026) → `spec.md`/`plan.md` → `docs/adr/0001..0004` → este arquivo. Conflito: constituição prevalece; violação de MUST corrige artefatos, nunca dilui a regra.

## Architecture & Data Flow

"Aroeira adaptada": domínio Rust puro em `libs/domain/`, adaptadores determinísticos em `libs/infra/`, aplicações em `apps/`. O domínio (`libs/domain/src/lib.rs:1-19`) é `#![forbid(unsafe_code)]`, IO-free e expõe cinco portas em `ports.rs`: `StatusSource` (`:12`), `RcClient` (`:33`), `OverlayAdapter` (`:62`), `StateStore` (`:79`) e `AuthProvider` (`:96`), todas `Send + Sync`, com futures RPITIT (`fn query(...) -> impl Future<...> + Send`). Erros de domínio: `StatusError`, `AuthError`, `OverlayError`, `StoreError` (`error.rs:7,30,47,67`), com detalhes secret-free.

Modelos canônicos (`model.rs`): `ManagedPath` (`:11`), `PathCandidate` com alvo textual de symlink (`:50`), `CanonicalState` com 10 estados (`:98`), `PathStatus` com `mount_id`/`observed_at`/`stale`/`generation` e `current_state_as_of(now)` (`:145,157`), `Preference` apenas com campos de GUI (`:311`), `BindMode`/`RcConfig` com `is_loopback`/`validate` IO-free (`:322,335,374,409`), `CredentialRef` com `Debug` redigido (`:429`), `AuthSession` sem `Display` (`:456`), `verify_credentials` com `subtle::ConstantTimeEq` (`:553`), `BadgeKind`/`OverlayCapabilities` (`:562,588`) e `OverlayDecision` com `has_change_from` por geração (`:~604,690`).

Fluxo implementado: payload RC → `parse_contract` (`libs/infra/src/rc/contract/mod.rs:21,220`; `fork.rs`/`upstream.rs`, escolha por `RCLONE_RC_CONTRACT`) → `PathStatus` → `StatusService` (classificar → agrupar → `StatusSource::query` → filtrar obsoletos → degradar; `service/status_service.rs:17,99`) → `OverlayDecisionService::plan` (`service/overlay_decision.rs:18,28`) → decisão de overlay. `PathClassifier` resolve symlinks lexicalmente (`:43,64`), `BatchCoalescer` limita a 50 por lote e 4 consultas/ciclo (`:26,61`), `RetryPolicy` faz 4 tentativas com backoff 50→800 ms (`:11,67`). `FR-014` (`Unmanaged` fora do mount) e `FR-015` (symlink escapando) estão implementados em `status_service.rs`.

Adaptadores existentes: `FakeStatusSource` (`fake.rs:24`), `InMemoryRcClient` sem IO (`rc/client.rs:14,32`), `HttpRcClient` loopback (`rc/http_client.rs`; 401/403 → `Unauthorized`, IO/JSON → `Unavailable`, credencial redatada no `Debug`, nenhuma dependência nova), `FileAuthProvider` com root jail e checagem `0o600` (`rc/auth.rs:17,44`), `FileStateStore` preference-only com escrita atômica (`storage/file_state_store.rs:33,51,73`), `PathValidator` anti-traversal (`:22,63`) e `SecureFileCreator` (`0o700`/`0o600`, `:23,35`). **Planejado/`[NV]`:** implementação concreta de `OverlayAdapter`, Tauri commands, egui, SAF Android, integração do painel com fonte real (hoje usa `MockStatusClient` em `apps/desktop/src/lib/stores/status.svelte.ts:87,109`) e contrato upstream #8779. ADAPT vigente: `paths→statuses` é um dos dois adaptadores, nunca contrato estável; trocas ficam na camada de acesso.

Estado operacional (remotes, cache VFS, uploads) pertence somente ao rclone (ADR 0002); `StateStore` persiste apenas `Preference`, sem banco local/SQLite/Postgres. RC equivale a shell: loopback por padrão, autenticação obrigatória, nunca `--rc-no-auth` fora de loopback, TLS se alcançável por terceiros.

## Key Directories

| Caminho | Estado | Finalidade |
|---|---|---|
| `libs/domain/` | existe | Rust puro: `model.rs`, `ports.rs` (5 portas), `error.rs`, `service/` (`status_service`, `path_classifier`, `batch_coalescer`, `degradation`, `overlay_decision`). |
| `libs/infra/` | existe | Adaptadores: `fake.rs`, `rc/contract/`, `rc/auth.rs`, `rc/client.rs`, `storage/` (`file_state_store`, `path_validator`, `secure_file`). |
| `apps/desktop/` | existe (scaffold) | Svelte 5 + Vite + Vitest + Playwright: `src/App.svelte`, `src/routes/+page.svelte`, `src/lib/components/`, `src/lib/stores/status.svelte.ts`, `tests/e2e/status_panel.spec.ts`. `src-tauri/` ainda não existe. |
| `apps/status-bar/`, `apps/android/provider/` | planejado | Exceção egui confinada (ADR 0003) e `DocumentsProvider` SAF, sem mount nativo/root. |
| `tests/`, `libs/domain/tests/`, `libs/infra/tests/` | existe | Contratos ADAPT, fake status, autenticação, storage, `RcConfig`, `RcClient`; security/integration/performance completos ainda `[NV]`. |
| `scripts/ci/` | existe | Gates determinísticos SDD e varredura de segredos. |
| `.specify/` | existe | Constituição, `feature.json`, `scripts/bash/`, templates, extensões, `.omp/commands/`, `validations/`, `releases/`, `queue/` (worktrees/ledger, runtime). |
| `specs/001-rclone-desktop-integration/` | existe | `spec.md` (22 FRs/8 SCs), `plan.md`, `tasks.md` (T001–T039), `analyze.md`, `clarify.md`, `converge.md`, `checklists/`. |
| `docs/adr/`, `docs/governance/` | existe | ADRs 0001–0004; baselines JSON dos gates documentais. |
| `.github/workflows/ci.yml` | existe | Push/PR em `dev`/`main`; Python 3.12, Rust pinned, nextest/deny/audit, Node 22, `bash verify.sh`. |
| `gui/`, `rclone_rc_client/`, `rclone-vfs-native-library/`, `devDOCS/` | legado | Árvore Python/GTK preservada, fora do escopo do produto. |

## Development Commands

Gate autoritativo, da raiz (`bash verify.sh`): `cargo fmt --all -- --check` → `cargo clippy --all-targets --locked -- -D warnings` → `cargo nextest run --workspace --locked` → `cargo deny check` + `cargo audit` → quatro gates SDD → `npm --prefix apps/desktop ci` + `run check` + `run test:unit` → `bash scripts/ci/check_secrets.sh`. Banner real: `verify: PASS (partial: Playwright pending until T004)` — Playwright **não** está no gate; mudar isso é policy Tier 4.

```sh
bash verify.sh                                      # gate completo
cargo nextest run -E 'test(both_contracts_converge)' --nocapture   # ADAPT 20/20
cargo nextest run -E 'binary(auth_session)' --nocapture            # use binary() para testes de integração
cargo nextest run -E 'binary(auth_provider)' --nocapture
cargo nextest run -E 'binary(rc_config)' --nocapture
cargo nextest run -E 'binary(rc_client)' --nocapture
npm --prefix apps/desktop run check                  # svelte-check
npm --prefix apps/desktop run test:unit              # vitest run
npm --prefix apps/desktop run test:e2e               # playwright test (fora do verify.sh)
bash scripts/ci/check_secrets.sh
.specify/scripts/bash/check-prerequisites.sh --json
.specify/scripts/bash/check-prerequisites.sh --json --require-tasks --include-tasks
.specify/scripts/bash/check-prerequisites.sh --paths-only
.specify/scripts/bash/create-new-feature.sh --dry-run '<descricao>' --short-name '<slug>'
```

Gates documentais: `python3 scripts/ci/check_sdd_completeness.py --root .`, `check_work_order_dag.py --root . specs/001-rclone-desktop-integration/tasks.md`, `check_task_id_uniqueness.py --root .`, `check_converge_append_only.py --root .`. Legado `bash scripts/run_checks.sh [--skip-mypy]` exige `uv`, `pyscan`, `ruff`, `mypy`, `pytest`; não é gate do satélite. Worktrees de ciclo ficam em `.specify/queue/worktrees/<slug>/` (runtime gitignored), com ledger `.specify/queue/concurrency.jsonl`.

## Code Conventions & Common Patterns

- **Formatação/lint:** Rust `max_width = 100` (`rustfmt.toml`), `clippy::pedantic = "deny"`, MSRV `1.100.0` (`clippy.toml`), `-D warnings`, `unsafe_code = "forbid"`; lint antes de teste. Front-end: `svelte-check`/`vitest`; não presumir ESLint/Prettier.
- **Naming:** Rust `snake_case`/`PascalCase`; testes `*_contract.rs`, `*_proptest.rs`, `*.spec.ts`; features `specs/NNN-slug/`; tarefas `T###`; ADRs `NNNN-slug.md`. Dependência de tarefa fica na mesma linha como `Bloqueado por:` / `blocked_by:` — `check_work_order_dag.py` lê essa linha.
- **Erros/async:** `Result<T,E>` + `?`; `thiserror` em libs; sem `.unwrap()`/`.expect()` em produção (só em `#[cfg(test)]`); nenhum segredo em `Debug`/`Display`/erro. Portas usam `impl Future + Send`; nenhuma chamada síncrona à origem de estado no caminho da UI (FR-004).
- **DI/estado:** portas no domínio, adaptadores em `libs/infra/` (constituição VI); nunca importar provedor concreto no domínio. Estado canônico em `PathStatus`/`OverlayDecision`; overlays atualizam só entradas cuja `generation` mudou. `CredentialRef`→`.tokens/` (`0o600`), comparação `subtle::ConstantTimeEq`, escrita atômica via `SecureFileCreator` + `PathValidator`. `RcConfig` seleciona loopback/autenticação fora da apresentação; `RCLONE_RC_CONTRACT` seleciona o formato de status.
- **Front-end:** Svelte 5 Runes (`$state`, `$derived`, `$effect`, `$props`); nunca `export let` ou stores legados; `cn()` de `$lib/utils`, `lucide-svelte`, Tailwind v4 e shadcn-svelte são norma, mas o scaffold ainda não os configurou.
- **Processo SDD:** `constitution → intake → research → define → shape → decide → specify → clarify → plan → checklist → tasks → analyze → taskstoissues → implement → converge → validate → release`. Portarias R1 `Veredito: go`, R3 ≤3 esclarecimentos (um por vez), R4 `validate` aprovado antes de R7, R5 só bug reportado, R6 `T###`→issue após `analyze`, R7 SemVer+changelog+rollback+comunicação. `converge` é append-only; `analyze` é read-only.
- **Evidência:** `[EV]` = comando+saída+data; `[NV]` não verificado; `[INF]` inferência; `[TRANS]`/`[RELATO]` captura/relato do operador. `[NV]` nunca vira `[EV]` por inferência; gate não é relaxado para verde; revisão de LLM não substitui gate determinístico.

## Important Files

| Caminho | Por que importa |
|---|---|
| `.specify/memory/constitution.md`, `CHANGELOG.md` | Autoridade máxima (v1.3.0 ratificada); princípios I–VIII, R1–R7, portarias, gate. |
| `~/development/MDMV/STACK_TECNOLOGICA_MDMV.md` | Stack normativa da MDMV; prevalece sobre manuais legados. |
| `specs/001-rclone-desktop-integration/{spec,plan,tasks}.md` | 22 FRs/8 SCs, arquitetura/portas, T001–T039 e DAG; `tasks.md` está desatualizado vs. código mesclado. |
| `.specify/validations/rclone-desktop-integration/evidence.md` | Ledger A1–A51; distingue RED `[EV]` real de `[NV]`; impede green sem execução. |
| `.specify/validations/rclone-desktop-integration/{validate,test-roadmap,r6-mapping}.md` | Estado de R4 (pendente), roteiro de testes, mapeamento R6 (`#97`–`#135`). |
| `.specify/memory/STATE.md` | Notas de decisão/execução por ciclo; somente o topo é corrente. |
| `docs/adr/0001..0004` | Stack, persistência/segurança RC, exceção egui, adoção como satélite. |
| `libs/domain/src/{lib,model,ports,error}.rs` | API pública do domínio, modelos canônicos, portas e erros. |
| `libs/infra/src/{fake.rs,rc/,storage/}` | Adaptadores determinísticos e `HttpRcClient` loopback; sem Tauri/overlays reais. |
| `apps/desktop/{package.json,playwright.config.ts,src/}` | Scaffold Svelte 5, painel mock, Vitest/Playwright. |
| `Cargo.toml`, `rust-toolchain.toml`, `rustfmt.toml`, `clippy.toml`, `deny.toml`, `verify.sh` | Workspace, toolchain, lints, política de supply-chain e gate autoritativo. |
| `.specify/feature.json`, `.specify/init-options.json`, `.specify/extensions/.registry` | Feature corrente, versão do Spec Kit (1.4.5) e extensões; estado local gitignored. |

## Runtime/Tooling Preferences

- **Rust:** edition 2021, toolchain `1.100.0` com `rustfmt`/`clippy` (`rust-toolchain.toml`); CI lê o arquivo. Workspace `libs/domain` + `libs/infra`, ambos `publish = false`. `cargo fmt`/`clippy`/`nextest`/`deny`/`audit` via `verify.sh`. Somente target `x86_64-unknown-linux-gnu` instalado; build Windows `[NV]`.
- **Node/npm:** CI fixa Node 22 com cache npm sobre `apps/desktop/package-lock.json` (lockfile v3); **npm** é o gerenciador — não há Bun, `packageManager` ou regra "nunca `npm install`". `@playwright/test` está fixado em `1.65.1`; Playwright usa Chromium bundled e, quando ligado ao CI, exigirá `npx playwright install chromium`.
- **Python:** CI usa 3.12; scripts Spec Kit exigem `python3` com `import yaml` (`SPECKIT_PYTHON_EXECUTABLE` canônico; `SPECKIT_PYTHON` deprecado). Overrides: `SPECIFY_INIT_DIR`, `SPECIFY_FEATURE`, `SPECIFY_FEATURE_DIRECTORY`, `SPECIFY_FEATURE_NO_PERSIST`; parsers `jq → python3 → grep/sed`. Sem pin para os scripts Spec Kit.
- **Spec Kit:** inicializado em 1.4.5 (`.specify/init-options.json`), integração `omp`, script `sh`; `.specify/workflows/speckit/workflow.yml` declara `>=0.15.1` — divergência registrada. Extensões: github 1.0.6, bug 1.0.2, assess 1.0.2.
- **Validação externa (planejado/`[NV]`):** rclone com RC autenticado em loopback (`localhost:5572`), mounts FUSE, sessão gráfica de gerenciador de arquivos, emulador/dispositivo Android, `jq`, `sh`. RC equivale a shell: manter loopback, `--rc-user`/`--rc-pass` ou `--rc-htpasswd`, TLS se alcançável por terceiros, nunca `--rc-no-auth` fora de loopback.

## Testing & QA

Framework local: `cargo nextest` (Rust), Vitest (SSR unit), Playwright (E2E), com `verify.sh` como gate. Use `binary(<nome>)` para filtrar binários de integração: `test(auth_session)` casou zero testes; `binary(auth_session)` roda 5. Focused tests com `--nocapture`; cada ciclo TDD captura RED datado antes da implementação e GREEN depois, com ACR independente; guards adicionados depois do RED são registrados como tal, sem RED próprio. O RED original de T005/T006/T008/T010/T028 segue `[NV]` e não é reconstruído.

Já verificado `[EV]`: ADAPT 20/20 nos dois contratos em fixture (`tests/contract/run_conformance.rs`, `cases.json`, `status_fork.json`, `status_upstream.json`) — **não** é o SC-004 de produto, que segue `[NV]`; storage/`0o600`/traversal (`libs/infra/src/storage/`); FR-014/FR-015 em `status_service.rs`; `auth_session`, `auth_provider` (teste com `#![cfg(unix)]`; build Windows `[NV]`), `rc_config`, `rc_client`, `overlay_decision`, `state_store_contract`; 5 testes E2E do painel (`window.__statusPanel`, upload 40%, pendente, retry, ≤5 s, ping durante refresh); gate `verify.sh` com quatro gates SDD e `secrets-hygiene: PASS`. Não há cobertura de código configurada: `proptest` e `tempfile` não estão no workspace; security/integration/performance completos, FUSE real, overlays, SAF, p95, instalação limpa e regressão tripla permanecem `[NV]`.

Limiares normativos (`spec.md:128-135`, `[NV]` como produto): p95 ≤5 s entre VFS e painel/overlay (100 arquivos, ≥3 repetições); 4/4 plataformas e 3/3 gerenciadores Linux; ≥95/100 emblemas corretos e zero falso positivo fora do mount; 20/20 casos nos dois contratos sem diferença observável; mediana ≤10 min e ≥90% de instalações limpas; 100% dos binds em loopback/autenticados e zero segredos; 10.000 entradas/200 visíveis, p95 ≤5 s e ≤4 consultas agrupadas por ciclo; três execuções consecutivas sem regressão. Nenhum `green` de gate autoriza esses critérios; R4 ainda não foi emitido.
