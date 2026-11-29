# Repository Guidelines

## Project Overview

Satélite da MDMV Dark Factory: GUI multiplataforma (Linux, macOS, Windows, Android) para rclone no espírito OneDrive/Google Drive — overlays de cache/upload no gerenciador de arquivos, painel de estado por arquivo, gestão de remotes, acesso seguro à API RC e funcionamento offline.

**Estado real (2026-11-29):** este diretório é o **worktree git** de `https://github.com/lfgranja/rclone-desktop-integration`. Branch atual `dev` @ `10216a0`; `main` @ `bf0c3f9` foi promovida por mesclagem humana em `2026-11-29T00:22:52Z`, com gate remoto verde `[EV]` (A9 de `.specify/validations/rclone-desktop-integration/evidence.md`); nenhuma PR aberta. A árvore Python/GTK legada (`gui/`, `rclone_rc_client/`, `rclone-vfs-native-library/`, `pyproject.toml`, `uv.lock`, CI antigo) segue preservada na branch `legacy/python-2026-11-28`. O workspace SDD (`.specify/`, `.omp/commands/`, `docs/adr/`, `docs/governance/`, `specs/001-rclone-desktop-integration/`) convive com o checkout: `Cargo.toml` (workspace), `verify.sh`, `libs/domain/`, `libs/infra/`, `tests/`, `scripts/ci/` e o scaffold Svelte/Vitest em `apps/desktop/` existem; o gate local `bash verify.sh` foi executado com `PASS [EV]` (A3). R6 foi concluído: 39 issues `#97`–`#135` com mapeamento `T001..T039` em `.specify/validations/rclone-desktop-integration/r6-mapping.md` (A8). Os 16 passos do roteiro e os critérios de produto (overlays, SAF, FUSE, p95, instalação limpa, regressão tripla) permanecem `[NV]`; R4 não foi emitido.

Nota de git: este diretório **tem `.git` próprio** e aponta para `origin` = `https://github.com/lfgranja/rclone-desktop-integration.git` (GitHub); o checkout corrente é `dev` @ `10216a0` e `main` @ `bf0c3f9` reflete a promoção humana registrada em A9, sem PR aberta. A branch `legacy/python-2026-11-28` preserva a árvore Python/GTK anterior; não confundir com o HQ `/home/luis/development/MDMV`, cujo `.gitignore` cobre `/projetos/`. `git status` executado aqui refere-se a este satélite, não ao HQ.

Autoridade, da maior para a menor: `.specify/memory/constitution.md` (**v1.3.0 — rascunho de 28/11/2026, ratificação humana via PR pendente**; base v1.2.0 ratificada em 23/11/2026) → `~/development/MDMV/STACK_TECNOLOGICA_MDMV.md` (stack normativa da MDMV, 19/11/2026) → `specs/001-rclone-desktop-integration/spec.md` e `plan.md` → `docs/adr/0001..0004` → este arquivo. Em conflito, a constituição prevalece. A constituição e as ADRs não são negociáveis; violação de princípio MUST exige corrigir os artefatos, nunca diluir a regra.

## Architecture & Data Flow

O esqueleto da arquitetura "Aroeira adaptada" já existe neste checkout: domínio Rust puro em `libs/domain/` (`model.rs` com `ManagedPath`/`PathStatus`/`CanonicalState`, `ports.rs`, `error.rs`) e adaptadores concretos em `libs/infra/` (`fake.rs`). A porta `StatusSource` está definida em `libs/domain/src/ports.rs`; `OverlayAdapter`, `RcClient`, `StateStore` e `AuthProvider`, bem como os serviços e adaptadores de produto, permanecem planejados. Nenhum código de domínio importa ou instancia rclone, RC, sistema operacional, persistência, log, auth ou qualquer SDK/provedor (princípio VI da constituição).

Fluxo planejado de estado: rclone RC → `HttpRcClient` → adaptador de contrato (`libs/infra/src/rc/contract/fork.rs` com `paths`/`statuses`, `local`, `upload`, `bytes`, ou `upstream.rs` com `status`, `percentage`, `vfs/dir-status`, escolhido por configuração externa à apresentação) → `StatusSource::query(&[ManagedPath]) -> Result<Vec<PathStatus>, StatusError>` → `PathStatus` canônico → `StatusService` / `PathClassifier` / `BatchCoalescer` / `degradation.rs` → commands Tauri → componentes Svelte. O mesmo `PathStatus` alimenta `OverlayDecision` (chaveada por `source_generation`; igualdade significa "sem mudança") e os adaptadores de overlay de Explorer, Finder, Nemo, Nautilus e Dolphin. Remotes passam por `RcClient`/`AuthProvider`; Android consome a mesma porta via `StatusBridge`.

Estado operacional (remotes, cache VFS, uploads) pertence **somente ao rclone** — ADR 0002; `StateStore` persiste apenas `Preference` com escrita atômica e permissão `0o600` via `SecureFileCreator` + `PathValidator`, sem banco local, sem SQLite e sem Postgres neste cliente. eframe/egui é exceção documentada, confinada a `apps/status-bar/` como painel de diagnóstico — nunca substitui a GUI principal Tauri v2 + Svelte 5 (ADR 0003). Android usa SAF `DocumentsProvider`, sem mount nativo e sem root.

ADAPT: o contrato upstream de status por arquivo (issue rclone #8779) segue pendente `[NV]`. Trate `paths→statuses` como **um dos dois adaptadores**, nunca como contrato estável; toda troca é absorvida na camada de acesso, sem alterar domínio, painel, overlays ou SAF.

## Key Directories

| Caminho | Estado | Finalidade |
|---|---|---|
| `.specify/` | existe | Workspace SDD: constituição, `feature.json`, `scripts/bash/`, templates, extensões, `validations/`, `releases/`. |
| `specs/001-rclone-desktop-integration/` | existe | `spec.md` (22 FRs, 8 SCs), `plan.md`, `tasks.md` (T001–T039), `analyze.md`, `clarify.md`, `checklists/`. |
| `docs/adr/` | existe | ADRs ratificadas 0001 (stack), 0002 (persistência/identidade), 0003 (status bar egui) e 0004 (adoção MDMV deste repositório). |
| `docs/governance/` | existe | Documentação de governança (inclui context budget). |
| `.omp/commands/` | existe | Slash commands Spec Kit registrados (`speckit.plan`, `speckit.implement`, etc.). |
| `.github/workflows/` | existe | CI GitHub Actions: `ci.yml` configura `bash verify.sh` em push/PR para `dev`/`main`; gate remoto verde `[EV]` observado na promoção humana de `main` @ `bf0c3f9` (A9 em `evidence.md`). |
| `libs/domain/` | existe | Rust puro: `model.rs` (`ManagedPath`, `PathStatus`, `CanonicalState`), `ports.rs` (`StatusSource`), `error.rs`; demais portas/serviços planejados; teste de contrato em `tests/`. |
| `libs/infra/` | existe | Adaptador determinístico `fake.rs` implementando `StatusSource`; `rc/`, `storage/`, `overlays/`, `logging/redaction.rs` e `android/status_bridge.rs` planejados. |
| `apps/desktop/` | existe (scaffold) | Svelte 5/Vitest em `src/` (`App.svelte`, `package.json`, `package-lock.json`); commands Rust em `src-tauri/` e E2E em `tests/e2e/` ainda planejados. |
| `apps/status-bar/` | planejado | Exceção egui: diagnóstico do desenvolvedor, atrás das mesmas portas. |
| `apps/android/provider/` | planejado | Provedor de documentos SAF em Kotlin, sem mount nativo/root. |
| `tests/`, `scripts/ci/` | existe | `tests/status_source_contract.rs` e gates executáveis (`check_sdd_completeness.py`, `check_work_order_dag.py`, `check_task_id_uniqueness.py`, `check_converge_append_only.py`, `check_secrets.sh`, `check_secrets_hygiene.py`); suítes contract/integration/security/performance planejadas. |

## Development Commands

Comandos **realmente disponíveis hoje** (executar da raiz do repositório): ferramentas Spec Kit e gates/configuração locais já presentes neste checkout:

```sh
.specify/scripts/bash/check-prerequisites.sh --json
.specify/scripts/bash/check-prerequisites.sh --json --require-tasks --include-tasks
.specify/scripts/bash/check-prerequisites.sh --paths-only
.specify/scripts/bash/create-new-feature.sh --dry-run '<descricao>' --short-name '<slug>'
bash verify.sh
npm --prefix apps/desktop run check
npm --prefix apps/desktop run test:unit
bash scripts/ci/check_secrets.sh
```

Gates determinísticos da factory, agora presentes em `scripts/ci/` e chamados com `--root .` (antes externos, na wave de especificação), já foram observados com saída `[EV]`: `check_task_id_uniqueness.py --root <alvo> --baseline <baseline>`, `check_work_order_dag.py --root <alvo> <tasks.md abs>` (saída: `PASS (files=1 tasks=39 edges=61 cycles=0)`, rc=0). R6 foi executado em 2026-11-29 por loop POSIX em shell na raiz do ALVO: `sed -n -E 's/^- \[ \] (T[0-9]{3}) (\[P\] )?(\[US[0-9]\] )?(.*)$/\1\t\4/p' specs/001-rclone-desktop-integration/tasks.md > /tmp/rclone-r6-clean.tsv` e, por linha, `gh issue create --repo lfgranja/rclone-desktop-integration --title "$short" --body "$body"`; 39 issues `#97`–`#135`, mapa em `.specify/validations/rclone-desktop-integration/r6-mapping.md`, evidência A8. Não foram usados `/speckit.github.taskstoissues` (ferramentas MCP `issue_write` indisponíveis na sessão) nem o script Forgejo `sync_tasks_to_forgejo_issues.py`.

`bash verify.sh` é o gate local do satélite — executado nesta wave com `PASS [EV]` na secção A3 de `.specify/validations/rclone-desktop-integration/evidence.md` — e o comando executado pelo CI GitHub Actions em `.github/workflows/ci.yml` (push/PR para `dev`/`main`; `permissions: contents: read`, checkout@v4 sem credenciais persistentes, setup-python@v5 3.12, toolchain lida de `rust-toolchain.toml`, cargo-nextest fixado em `0.9.149`, setup-node@v4 com Node 22 e cache npm). São **executáveis hoje** `cargo fmt`, `cargo clippy -D warnings`, `cargo nextest run`, `svelte-check` e `vitest`, todos chamados por `verify.sh`, que também roda os gates documentais e as varreduras de segredos (`scripts/ci/check_secrets.sh`, `scripts/ci/check_secrets_hygiene.py`). **Pendentes até T004** (fora do gate atual): Playwright, `cargo deny check`, `cargo audit`, build de release, dev server e cobertura; o banner final do gate é `verify: PASS (partial: Playwright, cargo deny and cargo audit pending until T004)` e não reivindica cobertura total da MDMV.

## Code Conventions & Common Patterns

- **Formatação/lint (executável):** Rust `cargo fmt` com `max_width = 100`; `clippy::pedantic = "deny"` e `-D warnings`; lint antes de teste no `verify.sh`. Front-end: `svelte-check` e `vitest` executáveis via scripts npm; nenhum formatador de front-end configurado — não presumir ESLint/Prettier.
- **Naming:** Rust `snake_case` para arquivos/funções, `PascalCase` para tipos; testes Rust com sufixos `_proptest.rs`, `_contract.rs`, `_flow.rs`, `_permissions.rs`, `_traversal.rs`; front-end `*.spec.ts`; features em `specs/NNN-slug/`; tarefas `T###`; ADRs `NNNN-slug.md`. Dependências de tarefa devem ficar na mesma linha como `Bloqueado por:` / `blocked_by:` — o gate `check_work_order_dag.py` lê essa linha.
- **Erros:** `Result<T, E>` + `?`; `thiserror` em libs, `anyhow` em apps; `unsafe_code = "forbid"`; proibido `.unwrap()`/`.expect()` em produção; segredos nunca em log, erro ou relatório. Erro comum de status: `StatusError::{Unauthorized, Unavailable, Timeout, InvalidConfig}` mapeado para `Unavailable`/`Disconnected` com nova tentativa e backoff exponencial limitado em `degradation.rs`.
- **Async:** `tokio`, métodos assíncronos nas portas; nenhuma chamada síncrona à origem de estado no caminho de interação da UI (FR-004).
- **Injeção de dependência:** portas no domínio, adaptadores em `libs/infra/`. Nunca importar ou instanciar diretamente serviço/provedor concreto no domínio (constituição VI). A seleção do contrato de status é configuração externa, nunca componente de UI.
- **Estado:** entidades canônicas `PathStatus`, `RemoteConfig`, `OverlayDecision`, `Preference`, `AuthSession`. Overlays atualizam só entradas cujo `generation` mudou. `AuthSession` usa `CredentialRef` para `.tokens/` (`0o600`), comparação com `subtle::ConstantTimeEq` e nunca implementa `Debug`/`Display` com o segredo.
- **Front-end (scaffold presente, convenções normativas):** Svelte 5 Runes obrigatórias (`$state`, `$derived`, `$effect`, `$props`); nunca `export let` ou stores legados; `cn()` de `$lib/utils`, `lucide-svelte`, Tailwind v4, componentes shadcn-svelte copiados para `src/lib/components/ui/`, `{#snippet}` para slots.
- **Processo SDD:** ordem obrigatória `constitution → intake → research → define → shape → decide → specify → clarify → plan → checklist → tasks → analyze → taskstoissues → implement → converge → validate → release`. Portarias: R1 `decision.md` com `Veredito: go`; R3 no máximo 3 esclarecimentos, um por vez; R4 `validate` aprovado antes de `release`; R5 só com bug reportado; R6 cada `T###` vira issue rastreável após `analyze` e antes de `implement`; R7 SemVer + changelog vinculando FR/T/bug + rollback + comunicação. `converge` é append-only. Durante `assess`, `analyze`, `clarify` e `converge`, **não modificar código-fonte** — escrever apenas em `.specify/`.
- **Evidência:** `[EV]` = comando + saída + data; `[NV]` = não verificado ao vivo; `[INF]` = inferência; `[TRANS]`/`[RELATO]` = captura/relato do operador. `[NV]` nunca vira `[EV]` por inferência. Nenhum gate é relaxado para obter verde e revisão de LLM não substitui gate determinístico.

## Important Files

| Caminho | Por que importa |
|---|---|
| `.specify/memory/constitution.md` | Autoridade máxima (v1.3.0 em rascunho, ratificação pendente): princípios MUST, portarias R1–R7, fronteiras de workspace, gate `./verify.sh`. |
| `~/development/MDMV/STACK_TECNOLOGICA_MDMV.md` | Stack normativa da MDMV (19/11/2026); prevalece sobre manuais legados. |
| `specs/001-rclone-desktop-integration/spec.md` | Comportamento normativo: 22 FRs (FR-001–FR-022), 8 SCs, 4 user stories, edge cases. |
| `specs/001-rclone-desktop-integration/plan.md` | Blueprint de implementação: árvore de fontes, portas, modelos, estratégia de testes e ordem dos gates. |
| `specs/001-rclone-desktop-integration/tasks.md` | T001–T039 com caminhos exatos e uma matriz FR/SC por tarefa; fonte do work order DAG. |
| `.specify/validations/rclone-desktop-integration/evidence.md` | Controle `[EV]`/`[NV]`: impedir reivindicar green sem execução observada; A3 registra o `bash verify.sh` da wave de adoção como PASS `[EV]`, A8 registra R6 (39 issues, `r6-mapping.md`) como PASS `[EV]`, A9 a promoção humana de `main` @ `bf0c3f9` com gate verde `[EV]`; A6 e os 16 passos de produto seguem `[NV]`. |
| `docs/adr/0001-stack-tecnologica.md`, `0002-persistencia-e-identidade.md`, `0003-status-bar-egui.md`, `0004-adocao-mmdv.md` | Decisões ratificadas de stack, persistência/segurança RC, exceção egui e adoção do repositório como satélite com base `dev` e CI GitHub Actions. |
| `.specify/feature.json` | Estado local da máquina (gitignored): hoje aponta para `specs/001-rclone-desktop-integration`. |

## Runtime/Tooling Preferences

- **Rust (workspace presente, produto parcial):** edition 2021, versão fixada em `rust-toolchain.toml` (`1.100.0`; o CI lê esse arquivo). O `Cargo.toml` da raiz define o workspace com `libs/domain` e `libs/infra`; crates de aplicação em `apps/desktop/src-tauri` e `apps/status-bar` seguem planejados. `cargo fmt`, `cargo clippy` (pedantic = `deny`) e `cargo nextest` são executáveis hoje via `verify.sh`.
- **Spec Kit (observado):** inicializado em 1.4.5 com integração `omp` e script `sh`. Atenção: `.specify/workflows/speckit/workflow.yml` declara `speckit_version: ">=0.15.1"`, divergência registrada em relação ao 1.4.5 de `.specify/init-options.json`. Extensões ativas: `github` 1.0.6 (exige `git` e `github-mcp-server`), `bug` 1.0.2, `assess` 1.0.2.
- **Python (observado para scripts):** `python3` necessário; `SPECKIT_PYTHON_EXECUTABLE` é o override canônico (deve suportar `import yaml`), `SPECKIT_PYTHON` é deprecado; sem pin de versão e sem venv documentado. Outros overrides: `SPECIFY_INIT_DIR`, `SPECIFY_FEATURE`, `SPECIFY_FEATURE_DIRECTORY`, `SPECIFY_FEATURE_NO_PERSIST`. Parsers usam `jq → python3 → grep/sed`.
- **Node/front-end:** o CI GitHub Actions fixa Node.js 22 com cache npm (`.github/workflows/ci.yml`, `apps/desktop/package-lock.json`); localmente não há versão fixada por ADR nem gerenciador escolhido por ADR, mas `apps/desktop/package-lock.json` existe e npm é usado no gate `verify.sh`. Não existe regra "nunca `npm install`" neste repositório — não afirmar uma.
- **Ferramentas externas necessárias para validação (planejado):** rclone com API RC autenticada em loopback (`localhost:5572` por padrão), mounts FUSE simulados/reais, sessão gráfica de gerenciador de arquivos, emulador/dispositivo Android, `jq`, shell `sh`. RC equivale a acesso de shell: manter loopback, usar `--rc-user`/`--rc-pass` ou `--rc-htpasswd`, TLS se a porta for alcançável por terceiros, nunca `--rc-no-auth` fora de loopback.

## Testing & QA

Os passos de produto em `evidence.md` permanecem `[NV]`, com a exceção registrada da conformidade ADAPT. O gate local `bash verify.sh` foi executado e registrado como PASS `[EV]` parcial (A3; 10 testes na wave de adoção e 29 após o ciclo 002): fmt, clippy pedantic com `-D warnings`, `cargo nextest`, quatro gates documentais, `svelte-check`, `vitest` e varredura de segredos. O gate remoto na promoção de `main` @ `bf0c3f9` foi verde `[EV]` (A9); R6 está PASS `[EV]` (A8) e a conformidade 20/20 nos dois contratos está PASS `[EV]` (A10). Playwright, `cargo deny`, `cargo audit`, overlays, SAF, FUSE e p95 seguem `[NV]`.

Planejado/parcial: `cargo nextest run` já executável (29 testes no gate do ciclo 002), com `proptest` para invariantes e `tempfile` para I/O ainda por acrescentar; suíte de conformidade de 20 casos executada nos dois formatos de contrato com 20/20 PASS `[EV]` (A10), sem diferença observável; contratos por gerenciador de arquivos e por `DocumentsProvider` Android; testes de segurança separados (path traversal, symlink para fora do mount, permissões `0o600`, bind/autenticação RC, varredura de segredos); Vitest já executável para componentes Svelte, Playwright para E2E desktop pendente até T004; testes Kotlin unitários e instrumentados no Android. TDD obrigatório: cada story começa com tarefa `EXPECT RED`; nenhuma saída RED foi capturada até agora. Não existe ferramenta de cobertura configurada — não inventar.

Limiares normativos (SC-001–SC-008, `[NV]` na wave de especificação e até execução real): p95 ≤ 5 s entre mudança no VFS e painel/overlay (≥3 repetições, 100 arquivos); cobertura 4/4 plataformas e 3/3 gerenciadores Linux; ≥95/100 emblemas corretos e zero falso positivo fora do mount; 20/20 casos nos dois contratos sem diferença observável; mediana ≤10 min e ≥90% de instalações limpas sem intervenção; 100% dos binds em loopback/autenticados e zero segredos; 10.000 entradas com 200 visíveis, p95 ≤ 5 s e no máximo 4 consultas agrupadas por ciclo, nenhuma consulta por arquivo; três execuções consecutivas sem regressão.

Gate autoritativo do satélite: `bash verify.sh` (presente neste checkout e executado pelo CI GitHub Actions), com os gates determinísticos da factory executados com `--root` apontando para este repositório. A ordem normativa do gate é fmt → clippy pedantic → `cargo nextest run` → Vitest → Playwright → varredura de segredos; a implementação atual inclui também gates documentais e o scaffold de front-end, mas não inclui Playwright, `cargo deny check` nem `cargo audit` — pendentes até T004 — e termina com `verify: PASS (partial: Playwright, cargo deny and cargo audit pending until T004)`. `check_work_order_dag.py` e `check_task_id_uniqueness.py` já produziram `[EV]` no pré-voo documental; isso não autoriza nenhum resultado de implementação.
