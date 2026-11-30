# Repository Guidelines

## Project Overview

Satélite da MDMV Dark Factory: GUI multiplataforma para rclone no espírito OneDrive/Google Drive. Objetivo (`specs/001-rclone-desktop-integration/spec.md:9`, stories P1–P4): converter estado do VFS em um **modelo canônico único** e exibi-lo em painel, overlays de gerenciador de arquivos e provedor SAF Android, sem duplicar estado operacional e sem exigir CLI do usuário.

Estado verificado (2026-11-30): PR #166 (probe de capacidade Tauri) mesclado em `dev` após CI GREEN; PR #167 (ponte Tauri read-only de status) **MERGED** em `dev` em `5af656d`; PR #168 foi **MERGED** em `main` por lfgranja às `2026-11-30T01:33:34Z`, merge commit `53f71fe`. A73 observou o check `verify.sh (MDMV satellite gate)` GREEN no head promovido `5af656d` (`5af656d8b3e48d09e21e20239df907df64b5db9f`) às `2026-11-30T01:20:11Z`, run https://github.com/lfgranja/rclone-desktop-integration/actions/runs/46333888998/job/141569666112; o head `16488b0` do PR #167 é tree-equivalente, com green reafirmado em https://github.com/lfgranja/rclone-desktop-integration/actions/runs/46332538816/job/141565424653 . Gate `bash verify.sh` com `verify: PASS` (A72: Vitest 4/4, Playwright 5/5, quatro gates SDD PASS, segredos 386/0). Ciclo 022 capturou RED A70/A70b e GREEN A71/A72/A73, com ACR `correct` após correções. Cycles 008–021 mesclaram portas, serviços, adaptadores RC/storage/auth, testes, Playwright e o scaffold Tauri. `connect`/`disconnect`, overlays concretos, SAF, SC-001–008, R4, R7 e release/deploy permanecem `[NV]`. `tasks.md` mantém T001–T039 desmarcados apesar do código mesclado — trate como divergência de ledger, não ausência de implementação.

Autoridade: `.specify/memory/constitution.md` v1.3.0 → `~/development/MDMV/STACK_TECNOLOGICA_MDMV.md` → `spec.md`/`plan.md` → ADRs 0001–0004 → este arquivo. Em conflito, a constituição prevalece.

## Architecture & Data Flow

Arquitetura Aroeira adaptada: `libs/domain/` é Rust puro e IO-free; `libs/infra/` contém adaptadores concretos; `apps/desktop/` tem Svelte 5 e `src-tauri/` autônomo. No PR #167, `query_status` expõe `StatusService` por command Tauri com DTO sanitizado; a credencial permanece em Rust via `FileAuthProvider` e o frontend usa `invoke` (mock só em `?mock=1`). O domínio expõe cinco portas em `libs/domain/src/ports.rs`: `StatusSource` (`:12`), `RcClient` (`:33`, com `query_status` e CRUD de remotes em `:66-96`), `OverlayAdapter` (`:100`), `StateStore` (`:117`) e `AuthProvider` (`:134`), todas `Send + Sync` com futures RPITIT.

Fluxo implementado: payload RC → `HttpRcClient` (`libs/infra/src/rc/http_client.rs:31`; POST loopback, Basic auth, timeouts de 5 s, `/vfs/file-status` e `/config/*`) → `parse_contract` com `RcContractConfig` externo → `Vec<PathStatus>` canônico → `StatusService`/`OverlayDecisionService` → `OverlayDecision`; atualizações de overlay são chaveadas por `source_generation`/`has_change_from`, não por comparação de valor (`libs/domain/src/model.rs:676,748`). `RemoteService` (`libs/domain/src/service/remote_service.rs:11`) é uma fachada validante sobre `RcClient`: lista/adiciona/atualiza/remove remotes; não conecta, não persiste estado operacional e não trata credenciais.

FR-014/FR-015 são implementados no domínio: paths fora do mount viram `Unmanaged`, symlinks são resolvidos lexicalmente pelo texto fornecido pelo adaptador. Estado operacional (remotes, cache VFS, uploads) pertence somente ao rclone; `StateStore` persiste apenas `Preference` com escrita atômica `0o600`. Nenhuma apresentação lê RC/config do rclone diretamente; não implementar painel TS que fale com RC — isso exigiria command Tauri com credencial mantida em Rust.

O bridge não expõe RC ao frontend: o command recebe só paths e devolve dto sanitizado; `AppState` mantém um `Arc<AtomicU64>` compartilhado para não reiniciar a geração degradada a cada chamada.

## Key Directories

| Caminho | Finalidade |
|---|---|
| `libs/domain/` | Rust puro: `ports.rs`, `model.rs`, `error.rs`, `service/` (`status_service`, `path_classifier`, `batch_coalescer`, `degradation`, `overlay_decision`, `remote_service`). |
| `libs/infra/` | Adaptadores: `rc/` (contrato, `HttpRcClient`, `InMemoryRcClient`, `FileAuthProvider`), `storage/` (`FileStateStore`, `PathValidator`, `SecureFileCreator`), `fake.rs`. |
| `apps/desktop/` | Svelte 5/Vite/Vitest/Playwright com `MockStatusClient` e `src-tauri/` autônomo (probe #166 mesclado; ponte read-only em PR #167). |
| `tests/`, `libs/domain/tests/`, `libs/infra/tests/` | Contrato ADAPT, `http_status_source`, `remote_management_flow`, `remote_service`, auth/storage; suítes reais de RC/FUSE/overlays ainda `[NV]`. |
| `scripts/ci/` | Gates determinísticos SDD e varredura de segredos. |
| `.specify/`, `specs/001-rclone-desktop-integration/` | Constituição, workflows/templates, ledger, validações, spec/plan/tasks/analyze/converge. |
| `docs/adr/`, `docs/governance/`, `.github/workflows/ci.yml` | ADRs, baselines, CI GitHub Actions com único job `verify`. |
| `gui/`, `rclone_rc_client/`, `devDOCS/` | Árvore legada Python/GTK, fora do escopo do produto. |

## Development Commands

Gate autoritativo, da raiz: `bash verify.sh`. Ordem: fmt → clippy pedantic → nextest → `cargo deny`/`audit` → quatro gates SDD → `npm ci`/`check`/`test:unit` → Playwright E2E → segredos. Banner corrente: `verify: PASS`; a inclusão de Playwright foi autorizada explicitamente no ciclo 019.

O crate Tauri é autônomo (fora do workspace raiz) e tem checagem explícita no CI: `cargo fmt --manifest-path apps/desktop/src-tauri/Cargo.toml -- --check`, `cargo clippy --manifest-path apps/desktop/src-tauri/Cargo.toml --all-targets --locked -- -D warnings`, `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked`.

```sh
bash verify.sh
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo nextest run --workspace --locked
cargo nextest run -E 'test(both_contracts_converge)' --nocapture
cargo nextest run -E 'binary(http_status_source)' --nocapture
cargo nextest run -E 'binary(remote_management_flow)' --nocapture
cargo nextest run -E 'binary(remote_service)' --nocapture
npm --prefix apps/desktop ci
npm --prefix apps/desktop run check
npm --prefix apps/desktop run test:unit
npm --prefix apps/desktop run test:e2e          # incluído no verify.sh desde o ciclo 019
bash scripts/ci/check_secrets.sh
.specify/scripts/bash/check-prerequisites.sh --json
.specify/scripts/bash/check-prerequisites.sh --json --require-tasks --include-tasks
.specify/scripts/bash/check-prerequisites.sh --paths-only
```

Gates documentais: `python3 scripts/ci/check_sdd_completeness.py --root .`, `check_work_order_dag.py --root . specs/001-rclone-desktop-integration/tasks.md`, `check_task_id_uniqueness.py --root .`, `check_converge_append_only.py --root .`. Comandos Spec Kit disponíveis em `.omp/commands/`: `speckit.specify|plan|tasks|implement|analyze|clarify|constitution|checklist|converge|github.taskstoissues|assess.*|bug.*`.

## Code Conventions & Common Patterns

- **Formatação/lint:** Rust `max_width = 100`, `clippy::pedantic = "deny"`, `-D warnings`, MSRV `1.100.0`, `unsafe_code = "forbid"`. Front-end não presume ESLint/Prettier.
- **Naming:** Rust `snake_case`/`PascalCase`; testes Rust `*_contract.rs`, `*_proptest.rs`, binaries de integração com `binary(<nome>)` no nextest; Svelte `*.spec.ts`; features `specs/NNN-slug/`; tarefas `T###`; ADRs `NNNN-slug.md`. Dependências de tarefa ficam na linha `Bloqueado por:`/`blocked_by:` — o gate do DAG lê essa linha.
- **Erros/async:** `Result<T,E>` + `?`; `thiserror` em libs; sem `.unwrap()`/`.expect()` em produção; nenhum segredo em `Debug`/`Display`/erro/log. Portas usam `impl Future + Send`; testes usam `block_on` local com `Waker::noop()` e `TcpListener` loopback — sem tokio.
- **DI/segurança:** portas no domínio, adaptadores em `libs/infra/`; `RcConfig::validate` roda antes de IO; endpoints `http://` loopback com Basic auth; `CredentialRef`/`RemoteConfig` redigem valores; `verify_credentials` usa `subtle::ConstantTimeEq`. `RCLONE_RC_CONTRACT` seleciona fork/upstream fora da apresentação.
- **Estado:** `PathStatus` com `stale`/`generation`; `current_state_as_of(now)` impede apresentar observação antiga ou futura como vigente; `Preference` não contém estado operacional.
- **Processo/evidência:** `constitution → intake → research → define → shape → decide → specify → clarify → plan → checklist → tasks → analyze → taskstoissues → implement → converge → validate → release`; `converge` é append-only. `[EV]` = comando + saída + data; `[NV]` permanece `[NV]`; `[INF]` é inferência; revisão de LLM é advisory. R4 depende de capturas reais; nenhum gate é relaxado para verde.

## Important Files

| Caminho | Por que importa |
|---|---|
| `.specify/memory/constitution.md`, `CHANGELOG.md` | Autoridade v1.3.0, princípios MUST e portarias R1–R7. |
| `specs/001-rclone-desktop-integration/{spec,plan,tasks}.md` | 22 FRs/8 SCs, blueprint de portas e T001–T039. |
| `.specify/validations/rclone-desktop-integration/evidence.md` | Ledger A1–A73 (A70/A70b RED `[EV]`; A71/A72/A73 GREEN `[EV]`; A73 check remoto GREEN no head promovido `5af656d` às `2026-11-30T01:20:11Z`, run https://github.com/lfgranja/rclone-desktop-integration/actions/runs/46333888998/job/141569666112; head `16488b0` do PR #167 tree-equivalente); distingue RED real de `[NV]`; A7 ausente; A62 registra o gate anterior. |
| `.specify/memory/STATE.md` | Notas de decisão/execução; somente o topo é corrente. |
| `libs/domain/src/ports.rs`, `model.rs` | Contratos de IO-free, modelos canônicos e redaction. |
| `libs/infra/src/rc/http_client.rs` | Transporte RC: status, `config/*`, loopback/auth e redaction. |
| `Cargo.toml`, `rust-toolchain.toml`, `deny.toml`, `verify.sh` | Workspace, toolchain, política de supply-chain e gate. |
| `apps/desktop/package.json`, `package-lock.json` | npm/Vitest/Playwright; lockfile v3. |
| `.github/workflows/ci.yml` | Único job `verify`; etapa limitada para fmt/clippy/test do crate Tauri antes do gate; sem deploy/release versionado. |

## Runtime/Tooling Preferences

- **Rust:** edition 2021, toolchain fixada `1.100.0` com `rustfmt`/`clippy`; workspace raiz com `libs/domain` e `libs/infra` (`publish = false`), mais crate Tauri autônomo em `apps/desktop/src-tauri/` (`tauri` `=2.13.0`, `tauri-build` `=2.8.0`, lock próprio). Dependências raiz: `thiserror`, `subtle`, `serde_json`. Sem runtime async no domínio; o bridge usa Tauri/IPC.
- **Node/npm:** CI fixa Node **22** com cache em `apps/desktop/package-lock.json`; use **npm**, não Bun/pnpm/yarn. `@playwright/test` `1.65.1`; E2E usa Chromium bundled e exigiria `npx playwright install chromium` no CI.
- **Python:** CI usa 3.12 para os gates; scripts Spec Kit exigem `python3` com `import yaml`. Override canônico: `SPECKIT_PYTHON_EXECUTABLE`; `SPECKIT_PYTHON` é deprecado.
- **Spec Kit:** inicializado em 1.4.5; `.specify/feature.json` aponta para `specs/001-rclone-desktop-integration`. Extensões: github, bug, assess.
- **Promoção/deploy:** merge em `main` é decisão humana; `ci.yml` não tem job de deploy. Não crie webhook, workflow, proteção ou auto-merge sem autorização explícita.

## Testing & QA

Framework local: `cargo nextest` (Rust, filtros `binary(<nome>)`), Vitest (`npm --prefix apps/desktop run test:unit`) e Playwright (`npm --prefix apps/desktop run test:e2e`, incluído no gate desde o ciclo 019). Gate: `bash verify.sh`, banner corrente `verify: PASS`.

Ciclo 022 adicionou A70/A70b RED, A71 GREEN limitado (2 testes Rust no crate Tauri, clippy sem issues), A72 gate local e A73 check remoto GREEN no head promovido `5af656d` (`2026-11-30T01:20:11Z`, run https://github.com/lfgranja/rclone-desktop-integration/actions/runs/46333888998/job/141569666112).

Verificado `[EV]` em `evidence.md`: ADAPT 20/20 nos dois contratos em fixture (A10, não SC-004 de produto); invariantes de domínio e degradação simulada; storage/`0o600`/traversal; auth/session/AuthProvider; `RcConfig`; `RcClient`; `HttpRcClient`; `StatusSource`; `RemoteService`/CRUD; E2E do painel com mock (A36–A38); ponte Tauri read-only (A70–A73); supply-chain e varredura de segredos. A72 registra `verify: PASS`, Vitest 4/4, Playwright 5/5, quatro gates SDD PASS e `secrets-hygiene: PASS (386, 0)`.

Ainda `[NV]`: RC autenticado real, matriz bind/auth, FUSE/mount ausente, overlays nos cinco gerenciadores, lifecycle `connect`/`disconnect`, UI real de remotes, SAF Android, p95/10.000 entradas em produto, instalação limpa, 4/4 plataformas e 3/3 gerenciadores, regressão tripla e R4. PR #168 foi **MERGED** em `main` por lfgranja às `2026-11-30T01:33:34Z`, merge commit `53f71fe`. `proptest`/`tempfile` são dev-deps com PBT e testes `tempfile` executados no gate; não há cobertura configurada. O RED original de T005/T006/T008/T010/T028 é permanentemente `[NV]` e não pode ser reconstruído. TDD obrigatório: todo incremento captura RED de asserção antes da implementação e GREEN com saída observada; testes em `libs/*/tests/*.rs` são auto-descobertos, enquanto arquivos em `tests/` na raiz exigem `[[test]]` wiring para não serem silenciosamente ignorados por `--locked`.
