# Repository Guidelines

## Project Overview

Satélite da MDMV Dark Factory: GUI multiplataforma (Linux, macOS, Windows, Android) para rclone no espírito OneDrive/Google Drive — overlays de cache/upload no gerenciador de arquivos, painel de estado por arquivo, gestão de remotes, acesso seguro à API RC e funcionamento offline.

**Estado real (2026-11-29):** worktree git próprio (`origin` = `https://github.com/lfgranja/rclone-desktop-integration.git`); `dev` rastreia `origin/dev` em `7f561df` após o Ciclo 008 (`OverlayDecision`/`OverlayAdapter`). Promoções de `dev → main` são humanas e registradas `[EV]` (A9 `bf0c3f9`, A14 `39a9da0`). A árvore Python/GTK legada (`gui/`, `rclone_rc_client/`, `rclone-vfs-native-library/`, `pyproject.toml`, `uv.lock`) está preservada em `legacy/python-2026-11-28`. Convivem o workspace SDD (`.specify/`, `specs/001-rclone-desktop-integration/`, `docs/adr/`) e o produto parcial: workspace Cargo, `verify.sh`, `libs/domain/`, `libs/infra/`, `tests/`, `scripts/ci/`, scaffold Svelte 5/Vitest em `apps/desktop/` e CI. `git status` aqui é deste satélite, **não** do HQ `/home/luis/development/MDMV`.

Autoridade, da maior para a menor: `.specify/memory/constitution.md` (**v1.3.0 ratificada em 29/11**, com a v1.2.0 ratificada em 23/11 como base; changelog em `CHANGELOG.md`) → `~/development/MDMV/STACK_TECNOLOGICA_MDMV.md` (19/11/2026) → `specs/001-rclone-desktop-integration/{spec,plan}.md` → `docs/adr/0001..0004` → este arquivo. Em conflito, a constituição prevalece. Constituição e ADRs não são negociáveis: violação de princípio MUST corrige os artefatos, nunca dilui a regra.

## Architecture & Data Flow

"Aroeira adaptada": domínio Rust puro em `libs/domain/`, adaptadores em `libs/infra/`, aplicações em `apps/`. **Existe hoje:** `libs/domain/src/{model,ports,error}.rs` e `service/{status_service,path_classifier,batch_coalescer,degradation,overlay_decision}.rs`; em `libs/infra/`, `fake.rs`, `rc/contract/{mod,fork,upstream,config}.rs` e `storage/{file_state_store,path_validator,secure_file}.rs`. Portas implementadas: `StatusSource` e `OverlayAdapter`; `RcClient`, `StateStore` e `AuthProvider`, além de `HttpRcClient`, overlays concretos, commands Tauri e SAF, permanecem **planejados**. Domínio não importa rclone, RC, SO, persistência, log, auth ou SDK (princípio VI).

Fluxo: payload RC → adaptador de contrato (`fork.rs`: `paths`/`statuses`, `local`, `upload`, `bytes`; `upstream.rs`: `status`, `percentage`, `vfs/dir-status`; escolha por `RCLONE_RC_CONTRACT`) → `StatusSource::query(&[ManagedPath]) -> Result<Vec<PathStatus>, StatusError>` (RPITIT em `ports.rs`) → `PathStatus` canônico → `StatusService` (classificar → agrupar → consultar → filtrar obsoletos → degradar) → planejado: commands Tauri → Svelte. `BatchCoalescer` agrupa em lotes de 50, no máximo 4 consultas por ciclo; `degradation.rs` faz 4 tentativas com backoff 50→800 ms e mapeia `Timeout → Disconnected`, demais erros → `Unavailable`. FR-014 (`Unmanaged` fora do mount) e FR-015 (symlink que escapa) já Implementados em `status_service.rs`, com deduplicação de paths. O mesmo `PathStatus` alimenta `OverlayDecision` (chave `source_generation`; igualdade = sem mudança) para Explorer/Finder/Nemo/Nautilus/Dolphin, ainda planejados.

Estado operacional (remotes, cache VFS, uploads) pertence **somente ao rclone** (ADR 0002): `StateStore` persiste apenas `Preference` e config de conexão, com gravação atômica e `0o600` via `SecureFileCreator` + `PathValidator`; sem SQLite, Postgres ou ORM neste cliente. eframe/egui é exceção documentada e confinada a `apps/status-bar/` (ADR 0003), nunca substitui a GUI Tauri v2 + Svelte 5. Android usa SAF `DocumentsProvider`, sem mount nativo nem root.

ADAPT: o contrato upstream de status por arquivo (issue rclone #8779) segue pendente `[NV]`. `paths→statuses` é **um dos dois adaptadores**, nunca contrato estável; trocas ficam na camada de acesso, sem tocar domínio, painel, overlays ou SAF.

## Key Directories

| Caminho | Estado | Finalidade |
|---|---|---|
| `.specify/` | existe | Constituição, `feature.json`, `scripts/bash/`, templates, extensões, `validations/`, `releases/`. |
| `specs/001-rclone-desktop-integration/` | existe | `spec.md` (22 FRs, 8 SCs), `plan.md`, `tasks.md` (T001–T039), `analyze.md`, `clarify.md`, `converge.md`, `checklists/`. |
| `docs/adr/` | existe | ADRs 0001 (stack), 0002 (persistência/identidade), 0003 (egui), 0004 (adoção MDMV). |
| `docs/governance/` | existe | Apenas três baselines JSON dos gates documentais; não há manifesto de context budget — só o template em `.specify/templates/`. |
| `.omp/commands/`, `.omp/plans/` | existe | Slash commands Spec Kit; o plano antigo em `.omp/plans/` está **desatualizado**. |
| `.github/workflows/ci.yml` | existe | CI em push/PR para `dev`/`main`: Python 3.12, Rust de `rust-toolchain.toml`, nextest `0.9.149`, Node 22, `bash verify.sh`. |
| `libs/domain/` | existe | Rust puro: `model.rs` (`PathStatus`, `OverlayDecision`, `BadgeKind`), `ports.rs` (`StatusSource`, `OverlayAdapter`), `error.rs`, `service/` (inclui `overlay_decision.rs`); `RcClient`, `StateStore` e `AuthProvider` planejados. |
| `libs/infra/` | existe | `fake.rs`, `rc/contract/`, `storage/`; `rc/client.rs`, `auth.rs`, `overlays/`, `logging/`, `android/` planejados. |
| `apps/desktop/` | existe (scaffold) | Svelte 5 + Vite + Vitest: `src/App.svelte`, `src/lib/components/tests/status_panel.spec.ts`, `package.json`, `package-lock.json`. `src-tauri/` e E2E planejados. |
| `apps/status-bar/`, `apps/android/provider/` | planejado | Exceção egui (diagnóstico) e provedor SAF em Kotlin. |
| `tests/`, `scripts/ci/` | existe | `status_source_contract.rs`, `contract/{run_conformance.rs,cases.json,status_*.json}`; gates `check_*.py` e `check_secrets.sh`. Suítes security/integration/performance planejadas. |
| `gui/`, `rclone_rc_client/`, `rclone-vfs-native-library/`, `devDOCS/` | legado | Árvore Python/GTK preservada, fora do escopo do produto (ADR 0001/0004). |

## Development Commands

Gate autoritativo do satélite — executar da raiz:

```sh
bash verify.sh                                  # fmt → clippy → nextest → deny/audit → 4 gates SDD → npm ci/check/unit → segredos
npm --prefix apps/desktop run check              # svelte-check
npm --prefix apps/desktop run test:unit          # vitest run
bash scripts/ci/check_secrets.sh
.specify/scripts/bash/check-prerequisites.sh --json
.specify/scripts/bash/check-prerequisites.sh --json --require-tasks --include-tasks
.specify/scripts/bash/check-prerequisites.sh --paths-only
.specify/scripts/bash/create-new-feature.sh --dry-run '<descricao>' --short-name '<slug>'
```

Gates documentais (em `scripts/ci/`): `python3 scripts/ci/check_sdd_completeness.py --root .`, `check_work_order_dag.py --root . specs/001-rclone-desktop-integration/tasks.md`, `check_task_id_uniqueness.py --root .`, `check_converge_append_only.py --root .`. R6 usa `python3 scripts/runner/sync_tasks_to_forgejo_issues.py --tasks <tasks.md> --repo <OWNER/REPO> --json --mapping-out <mapping.json>` (dry-run, depois `--apply`) ou `/speckit.github.taskstoissues`. Legado (não é gate do satélite): `bash scripts/run_checks.sh [--skip-mypy]` exige `uv`, `pyscan`, `ruff`, `mypy`, `pytest`.

`verify.sh` também roda no GitHub Actions, que instala `nextest`, `cargo-deny` e `cargo-audit` com versões fixadas. Supply-chain está **dentro** do gate: `deny.toml` permite `MIT`, `Apache-2.0` e `Unicode-3.0` e usa `licenses.private.ignore = true` para os crates privados (`publish = false`), sem decidir a licença do projeto. Ainda pendente até T004: Playwright. O banner real é `verify: PASS (partial: Playwright pending until T004)`.

## Code Conventions & Common Patterns

- **Formatação/lint:** Rust `max_width = 100` (`rustfmt.toml`), `clippy::pedantic = "deny"` + `-D warnings` (`Cargo.toml`, `verify.sh`), `unsafe_code = "forbid"`; lint antes de teste. Front-end: `svelte-check` e `vitest`; nenhum formatador configurado — não presumir ESLint/Prettier.
- **Naming:** Rust `snake_case`/`PascalCase`; testes `_proptest.rs`, `_contract.rs`, `_flow.rs`, `_permissions.rs`, `_traversal.rs`; front-end `*.spec.ts`; features `specs/NNN-slug/`; tarefas `T###`; ADRs `NNNN-slug.md`. Dependências de tarefa ficam na mesma linha como `Bloqueado por:` / `blocked_by:` — `check_work_order_dag.py` lê essa linha.
- **Erros/async:** `Result<T, E>` + `?`; `thiserror` em libs, `anyhow` em apps; sem `.unwrap()`/`.expect()` em produção; segredos nunca em log/erro. Portas assíncronas via `Future`; nenhuma chamada síncrona à origem de estado no caminho da UI (FR-004).
- **DI/estado:** portas no domínio, adaptadores em `libs/infra/` (constituição VI). Entidades canônicas `PathStatus`, `RemoteConfig`, `OverlayDecision`, `Preference`, `AuthSession`; overlays atualizam só entradas cujo `generation` mudou. `AuthSession` usa `CredentialRef` para `.tokens/` (`0o600`), `subtle::ConstantTimeEq`, sem `Debug`/`Display` do segredo. Seleção de contrato é config externa, nunca componente de UI.
- **Front-end:** Svelte 5 Runes (`$state`, `$derived`, `$effect`, `$props`); nunca `export let`/stores legados; `cn()` de `$lib/utils`, `lucide-svelte`, Tailwind v4 e shadcn-svelte são norma planejada (scaffold ainda sem Tailwind).
- **Processo SDD:** `constitution → intake → research → define → shape → decide → specify → clarify → plan → checklist → tasks → analyze → taskstoissues → implement → converge → validate → release`. Portarias: R1 `Veredito: go` em `decision.md`; R3 ≤3 esclarecimentos, um por vez; R4 `validate` aprovado antes do release; R5 só com bug reportado; R6 cada `T###` vira issue após `analyze` e antes de `implement`; R7 SemVer + changelog FR/T/bug + rollback + comunicação. `converge` é append-only. Em `assess`/`analyze`/`clarify`/`converge`, não modificar código-fonte.
- **Evidência:** `[EV]` = comando + saída + data; `[NV]` = não verificado ao vivo; `[INF]` = inferência; `[TRANS]`/`[RELATO]` = captura/relato do operador. `[NV]` nunca vira `[EV]` por inferência; nenhum gate é relaxado para verde e revisão de LLM não substitui gate determinístico.

## Important Files

| Caminho | Por que importa |
|---|---|
| `.specify/memory/constitution.md`, `CHANGELOG.md` | Autoridade máxima (v1.3.0 ratificada): princípios I–VIII, R1–R7, fronteiras, gate `./verify.sh`; changelog da emenda. |
| `~/development/MDMV/STACK_TECNOLOGICA_MDMV.md` | Stack normativa da MDMV; prevalece sobre manuais legados. |
| `specs/001-rclone-desktop-integration/spec.md` | 22 FRs, 8 SCs, 4 histórias, edge cases; #8779 e matriz rclone `[NV]`. |
| `specs/001-rclone-desktop-integration/plan.md` | Árvore de fontes, portas, modelos, estratégia de testes e ordem do gate. |
| `specs/001-rclone-desktop-integration/tasks.md` | T001–T039, caminhos exatos, matriz FR/SC, fonte do DAG. |
| `.specify/validations/rclone-desktop-integration/evidence.md` | Ledger A1–A33 (sem A7): distingue `[EV]` real de `[NV]`; impede green sem execução. |
| `.specify/validations/rclone-desktop-integration/{r6-mapping.md,test-roadmap.md,validate.md}` | Rastreabilidade R6, plano de testes, estado de R4 (pendente). |
| `docs/adr/0001..0004` | Stack, persistência/segurança RC, exceção egui, adoção como satélite. |
| `Cargo.toml`, `rust-toolchain.toml`, `verify.sh`, `.github/workflows/ci.yml` | Definem workspace, toolchain, gate local e gate remoto. |
| `.specify/feature.json`, `.specify/init-options.json` | Feature corrente e versão do Spec Kit; estado local gitignored. |

## Runtime/Tooling Preferences

- **Rust:** edition 2021, toolchain fixada em `1.100.0` com `rustfmt`/`clippy` (`rust-toolchain.toml`, lido pela CI); workspace em `libs/domain` + `libs/infra`. `cargo fmt`/`clippy`/`nextest`/`deny`/`audit` executáveis via `verify.sh`, com `deny.toml` como política de supply-chain.
- **Node:** CI fixa Node 22 com cache npm sobre `apps/desktop/package-lock.json` (lockfile v3); npm é o gerenciador usado. Sem versão local fixada por ADR, sem `engines` e sem regra "nunca `npm install`".
- **Python:** CI usa 3.12; scripts Spec Kit exigem `python3` com `import yaml` (`SPECKIT_PYTHON_EXECUTABLE` é o override canônico; `SPECKIT_PYTHON` é deprecado). Outros overrides: `SPECIFY_INIT_DIR`, `SPECIFY_FEATURE`, `SPECIFY_FEATURE_DIRECTORY`, `SPECIFY_FEATURE_NO_PERSIST`. Parsers: `jq → python3 → grep/sed`. Sem pin para os scripts Spec Kit.
- **Spec Kit:** inicializado em 1.4.5 (`.specify/init-options.json`), mas `.specify/workflows/speckit/workflow.yml` declara `speckit_version: ">=0.15.1"` — divergência registrada, não resolvida. Extensões: `github` 1.0.6, `bug` 1.0.2, `assess` 1.0.2.
- **Validação externa (planejado):** rclone com RC autenticado em loopback (`localhost:5572`), mounts FUSE, sessão gráfica de gerenciador de arquivos, emulador Android, `jq`, `sh`. RC equivale a shell: manter loopback, `--rc-user`/`--rc-pass` ou `--rc-htpasswd`, TLS se alcançável por terceiros, nunca `--rc-no-auth` fora de loopback.

## Testing & QA

Registrado `[EV]` no ledger: gate local `bash verify.sh` com 10 testes (A3), 29 (A10/A11), 40 (A15), 54 (A19) e 55 (A22); ciclos 005/006 capturaram REDs reais e datados — A21 (FR-014 `Unmanaged`), A24 (FR-015 symlink) e A25 (dedup) — com GREEN focal e gate completo em A22/A26 (`verify_rc=0`, quatro gates documentais PASS, `svelte-check` 196 arquivos/0 erros, Vitest 1/1, `secrets-hygiene: PASS`, 58 testes no run de A29); A29 fechou o P3 de variantes textuais como **não reproduzível**, sem mudança de produção. Conformidade ADAPT 20/20 nos dois contratos (A10), R6 com 39 issues (A8), promoções e merges humanos em `dev`/`main` (A9/A14/A18/A20/A27). Os REDs A21/A24/A25 são trabalho novo: **não** substituem o RED original de T005/T006/T008/T010/T028, que segue `[NV]` (`tasks.md:7`, `test-roadmap.md:26`, constituição:87 — não reconstruir saída). R4 ainda não foi emitido.

Existem hoje 65 testes Rust visíveis (`tests/status_source_contract.rs`, `tests/contract/run_conformance.rs`, testes inline), mais `apps/desktop/src/lib/components/tests/status_panel.spec.ts` (Vitest) e pytest da árvore legada. `proptest` e `tempfile` ainda não estão no workspace; TDD obrigatório, cada story começa com tarefa `EXPECT RED`. Continuam `[NV]`: passos de produção 1, 2, 5, 7 e 9–16, #8779, Playwright, overlays, SAF, FUSE, p95, instalação limpa e regressão tripla. `cargo deny check` e `cargo audit` passaram a fazer parte do gate (A34/A35).

Limiares normativos (SC-001–SC-008, `[NV]` até execução real do produto): p95 ≤ 5 s entre VFS e painel/overlay (100 arquivos, ≥3 repetições); 4/4 plataformas e 3/3 gerenciadores Linux; ≥95/100 emblemas corretos e zero falso positivo fora do mount; 20/20 casos nos dois contratos sem diferença observável; mediana ≤10 min e ≥90% de instalações limpas; 100% dos binds em loopback/autenticados e zero segredos; 10.000 entradas/200 visíveis, p95 ≤ 5 s e ≤4 consultas agrupadas por ciclo; três execuções consecutivas sem regressão. Não há ferramenta ou percentual de cobertura de código configurado — não inventar.

Gate autoritativo: `bash verify.sh` (local e CI), com os gates da factory executados via `--root .`. Nenhum desses resultados autoriza critérios de sucesso do produto.
