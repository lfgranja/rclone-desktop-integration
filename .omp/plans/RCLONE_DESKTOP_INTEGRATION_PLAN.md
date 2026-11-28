# Plan: Add repository AGENTS.md for rclone-desktop-integration

## Context

The user asks for one `AGENTS.md` at the root of `/home/luis/development/MDMV/projetos/rclone-desktop-integration`, with exactly the eight requested headings, titled `Repository Guidelines`, concise and AI-assistant-oriented. Research by four parallel scouts established the load-bearing fact: **this repository currently contains only an SDD/spec workspace** (`.specify/`, `.omp/commands/`, `docs/adr/`, `docs/governance/`, `specs/001-rclone-desktop-integration/`). There is no `src/`, `apps/`, `libs/`, `tests/`, `Cargo.toml`, `package.json`, `README.md`, or `verify.sh`. All 39 tasks T001–T039 are pending and all 16 verification rows in `.specify/validations/rclone-desktop-integration/evidence.md` are `[NV]`. The document must therefore separate **present files/commands** from **normative planned architecture**; otherwise an assistant would try to run gates that do not exist. No AGENTS.md exists in this repo today, so this is a single-file creation.

## Approach

1. Create exactly one file, `/home/luis/development/MDMV/projetos/rclone-desktop-integration/AGENTS.md`, with the verbatim content in the fenced block below. No other file is created, modified, or deleted. Do not add a README, changelog, or script.
2. Preserve the heading text and order verbatim. Preserve `[NV]`, `[EV]`, `[INF]`, `Veredito: go`, `Bloqueado por:`, `T###`, and filename literals exactly — they are load-bearing gate vocabulary, not prose.
3. Do not invent toolchain versions, package-manager rules, coverage percentages beyond SC-001–SC-008, or commands not grounded in the cited files. Where a version is unknown, say so explicitly in the document.

### AGENTS.md content (verbatim)

````markdown
# Repository Guidelines

## Project Overview

Satélite da MDMV Dark Factory: GUI multiplataforma (Linux, macOS, Windows, Android) para rclone no espírito OneDrive/Google Drive — overlays de cache/upload no gerenciador de arquivos, painel de estado por arquivo, gestão de remotes, acesso seguro à API RC e funcionamento offline.

**Estado real (2026-11-28):** este repositório é um **workspace de especificação (SDD)**, não uma base de código de produto. A raiz contém apenas `.specify/`, `.omp/commands/`, `docs/adr/`, `docs/governance/` e `specs/001-rclone-desktop-integration/`. Não existem `src/`, `apps/`, `libs/`, `tests/`, `Cargo.toml`, `package.json`, `README.md` nem `verify.sh`. As 39 tarefas T001–T039 estão pendentes e os 16 passos de verificação em `.specify/validations/rclone-desktop-integration/evidence.md` estão `[NV]`. Toda arquitetura, stack e comando descrito como "planejado" abaixo é **norma a implementar**, não algo executável hoje.

Nota de git: este diretório não contém `.git`. `git -C <aqui>` resolve para o HQ em `/home/luis/development/MDMV`, onde `/projetos/` está no `.gitignore`; `git status` mostrado a partir daqui refere-se ao HQ, não a este projeto. Não usar `git status/add/commit` daqui como evidência de mudança local.

Autoridade, da maior para a menor: `.specify/memory/constitution.md` (v1.2.0) → `~/development/MDMV/STACK_TECNOLOGICA_MDMV.md` (stack normativa da MDMV, 19/11/2026) → `specs/001-rclone-desktop-integration/spec.md` e `plan.md` → `docs/adr/0001..0003` → este arquivo. Em conflito, a constituição prevalece. A constituição e as ADRs não são negociáveis; violação de princípio MUST exige corrigir os artefatos, nunca diluir a regra.

## Architecture & Data Flow

Arquitetura planejada — "Aroeira adaptada", com domínio Rust puro em `libs/domain/`, adaptadores concretos em `libs/infra/` e aplicações em `apps/`. O domínio expõe cinco portas: `StatusSource`, `OverlayAdapter`, `RcClient`, `StateStore`, `AuthProvider` (`libs/domain/src/ports/`). Nenhum código de domínio importa ou instancia rclone, RC, sistema operacional, persistência, log, auth ou qualquer SDK/provedor (princípio VI da constituição).

Fluxo planejado de estado: rclone RC → `HttpRcClient` → adaptador de contrato (`libs/infra/src/rc/contract/fork.rs` com `paths`/`statuses`, `local`, `upload`, `bytes`, ou `upstream.rs` com `status`, `percentage`, `vfs/dir-status`, escolhido por configuração externa à apresentação) → `StatusSource::query(&[ManagedPath]) -> Result<Vec<PathStatus>, StatusError>` → `PathStatus` canônico → `StatusService` / `PathClassifier` / `BatchCoalescer` / `degradation.rs` → commands Tauri → componentes Svelte. O mesmo `PathStatus` alimenta `OverlayDecision` (chaveada por `source_generation`; igualdade significa "sem mudança") e os adaptadores de overlay de Explorer, Finder, Nemo, Nautilus e Dolphin. Remotes passam por `RcClient`/`AuthProvider`; Android consome a mesma porta via `StatusBridge`.

Estado operacional (remotes, cache VFS, uploads) pertence **somente ao rclone** — ADR 0002; `StateStore` persiste apenas `Preference` com escrita atômica e permissão `0o600` via `SecureFileCreator` + `PathValidator`, sem banco local, sem SQLite e sem Postgres neste cliente. eframe/egui é exceção documentada, confinada a `apps/status-bar/` como painel de diagnóstico — nunca substitui a GUI principal Tauri v2 + Svelte 5 (ADR 0003). Android usa SAF `DocumentsProvider`, sem mount nativo e sem root.

ADAPT: o contrato upstream de status por arquivo (issue rclone #8779) segue pendente `[NV]`. Trate `paths→statuses` como **um dos dois adaptadores**, nunca como contrato estável; toda troca é absorvida na camada de acesso, sem alterar domínio, painel, overlays ou SAF.

## Key Directories

| Caminho | Estado | Finalidade |
|---|---|---|
| `.specify/` | existe | Workspace SDD: constituição, `feature.json`, `scripts/bash/`, templates, extensões, `validations/`, `releases/`. |
| `specs/001-rclone-desktop-integration/` | existe | `spec.md` (22 FRs, 8 SCs), `plan.md`, `tasks.md` (T001–T039), `analyze.md`, `clarify.md`, `checklists/`. |
| `docs/adr/` | existe | ADRs ratificadas 0001 (stack), 0002 (persistência/identidade), 0003 (status bar egui). |
| `docs/governance/` | existe | Documentação de governança (inclui context budget). |
| `.omp/commands/` | existe | Slash commands Spec Kit registrados (`speckit.plan`, `speckit.implement`, etc.). |
| `libs/domain/` | planejado | Rust puro: `model/`, `ports/`, `service/`; testes PBT em `tests/`. |
| `libs/infra/` | planejado | Adaptadores: `rc/` (cliente, auth, contratos), `storage/`, `overlays/`, `logging/redaction.rs`, `android/status_bridge.rs`. |
| `apps/desktop/` | planejado | GUI principal: Svelte 5 em `src/` e commands Rust em `src-tauri/`; E2E em `tests/e2e/`. |
| `apps/status-bar/` | planejado | Exceção egui: diagnóstico do desenvolvedor, atrás das mesmas portas. |
| `apps/android/provider/` | planejado | Provedor de documentos SAF em Kotlin, sem mount nativo/root. |
| `tests/`, `scripts/ci/` | planejado | Suítes transversais (contract/integration/security/performance) e gates de CI. |

## Development Commands

Comandos **realmente disponíveis hoje** (executar da raiz do repositório; são ferramentas Spec Kit, não build de produto):

```sh
.specify/scripts/bash/check-prerequisites.sh --json
.specify/scripts/bash/check-prerequisites.sh --json --require-tasks --include-tasks
.specify/scripts/bash/check-prerequisites.sh --paths-only
.specify/scripts/bash/create-new-feature.sh --dry-run '<descricao>' --short-name '<slug>'
```

Gates determinísticos da factory são externos a este repositório e são chamados com `--root` apontando para ele; já foram observados com saída `[EV]`: `check_task_id_uniqueness.py --root <alvo> --baseline <baseline>`, `check_work_order_dag.py --root <alvo> <tasks.md abs>` (saída: `PASS (files=1 tasks=39 edges=61 cycles=0)`, rc=0). R6 usa `python3 scripts/runner/sync_tasks_to_forgejo_issues.py --tasks <tasks.md> --repo <OWNER/REPO> --json --mapping-out <mapping.json>` (dry-run) seguido de `--apply`, ou `/speckit.github.taskstoissues` no GitHub.

Comandos **planejados — NÃO executar como se estivessem configurados** (não existem manifests, lockfiles nem `verify.sh`): `cargo fmt`, `cargo clippy -D warnings`, `cargo nextest run`, `cargo test`, `cargo deny check`, `cargo audit`, `./verify.sh`. A ordem planejada de `./verify.sh` é fmt → clippy pedantic → `cargo nextest run` → Vitest → Playwright → varredura de segredos (`scripts/ci/check_secrets.sh`). Não há comando documentado de build de release, dev server ou cobertura. Antes de implementar a feature, T001/T004/T037–T039 criam esses arquivos e gates.

## Code Conventions & Common Patterns

- **Formatação/lint (planejado):** Rust `cargo fmt` com `max_width = 100`; `clippy::pedantic = "deny"` e `-D warnings`; lint antes de teste no `verify.sh`. Nenhum formatador de front-end está configurado hoje — não presumir ESLint/Prettier.
- **Naming:** Rust `snake_case` para arquivos/funções, `PascalCase` para tipos; testes Rust com sufixos `_proptest.rs`, `_contract.rs`, `_flow.rs`, `_permissions.rs`, `_traversal.rs`; front-end `*.spec.ts`; features em `specs/NNN-slug/`; tarefas `T###`; ADRs `NNNN-slug.md`. Dependências de tarefa devem ficar na mesma linha como `Bloqueado por:` / `blocked_by:` — o gate `check_work_order_dag.py` lê essa linha.
- **Erros:** `Result<T, E>` + `?`; `thiserror` em libs, `anyhow` em apps; `unsafe_code = "forbid"`; proibido `.unwrap()`/`.expect()` em produção; segredos nunca em log, erro ou relatório. Erro comum de status: `StatusError::{Unauthorized, Unavailable, Timeout, InvalidConfig}` mapeado para `Unavailable`/`Disconnected` com nova tentativa e backoff exponencial limitado em `degradation.rs`.
- **Async:** `tokio`, métodos assíncronos nas portas; nenhuma chamada síncrona à origem de estado no caminho de interação da UI (FR-004).
- **Injeção de dependência:** portas no domínio, adaptadores em `libs/infra/`. Nunca importar ou instanciar diretamente serviço/provedor concreto no domínio (constituição VI). A seleção do contrato de status é configuração externa, nunca componente de UI.
- **Estado:** entidades canônicas `PathStatus`, `RemoteConfig`, `OverlayDecision`, `Preference`, `AuthSession`. Overlays atualizam só entradas cujo `generation` mudou. `AuthSession` usa `CredentialRef` para `.tokens/` (`0o600`), comparação com `subtle::ConstantTimeEq` e nunca implementa `Debug`/`Display` com o segredo.
- **Front-end (planejado):** Svelte 5 Runes obrigatórias (`$state`, `$derived`, `$effect`, `$props`); nunca `export let` ou stores legados; `cn()` de `$lib/utils`, `lucide-svelte`, Tailwind v4, componentes shadcn-svelte copiados para `src/lib/components/ui/`, `{#snippet}` para slots.
- **Processo SDD:** ordem obrigatória `constitution → intake → research → define → shape → decide → specify → clarify → plan → checklist → tasks → analyze → taskstoissues → implement → converge → validate → release`. Portarias: R1 `decision.md` com `Veredito: go`; R3 no máximo 3 esclarecimentos, um por vez; R4 `validate` aprovado antes de `release`; R5 só com bug reportado; R6 cada `T###` vira issue rastreável após `analyze` e antes de `implement`; R7 SemVer + changelog vinculando FR/T/bug + rollback + comunicação. `converge` é append-only. Durante `assess`, `analyze`, `clarify` e `converge`, **não modificar código-fonte** — escrever apenas em `.specify/`.
- **Evidência:** `[EV]` = comando + saída + data; `[NV]` = não verificado ao vivo; `[INF]` = inferência; `[TRANS]`/`[RELATO]` = captura/relato do operador. `[NV]` nunca vira `[EV]` por inferência. Nenhum gate é relaxado para obter verde e revisão de LLM não substitui gate determinístico.

## Important Files

| Caminho | Por que importa |
|---|---|
| `.specify/memory/constitution.md` | Autoridade máxima: princípios MUST, portarias R1–R7, fronteiras de workspace, gate `./verify.sh`. |
| `~/development/MDMV/STACK_TECNOLOGICA_MDMV.md` | Stack normativa da MDMV (19/11/2026); prevalece sobre manuais legados. |
| `specs/001-rclone-desktop-integration/spec.md` | Comportamento normativo: 22 FRs (FR-001–FR-022), 8 SCs, 4 user stories, edge cases. |
| `specs/001-rclone-desktop-integration/plan.md` | Blueprint de implementação: árvore de fontes, portas, modelos, estratégia de testes e ordem dos gates. |
| `specs/001-rclone-desktop-integration/tasks.md` | T001–T039 com caminhos exatos e uma matriz FR/SC por tarefa; fonte do work order DAG. |
| `.specify/validations/rclone-desktop-integration/evidence.md` | Controle `[EV]`/`[NV]`: impede reivindicar green sem execução observada. |
| `docs/adr/0001-stack-tecnologica.md`, `0002-persistencia-e-identidade.md`, `0003-status-bar-egui.md` | Decisões ratificadas de stack, persistência/segurança RC e exceção egui. |
| `.specify/feature.json` | Estado local da máquina (gitignored): hoje aponta para `specs/001-rclone-desktop-integration`. |

## Runtime/Tooling Preferences

- **Rust (planejado):** edition 2021, versão fixada em `rust-toolchain.toml` — o valor exato ainda não foi escolhido; não inventar. Workspace Cargo com `libs/domain`, `libs/infra`, `apps/desktop/src-tauri`, `apps/status-bar`.
- **Spec Kit (observado):** inicializado em 1.4.5 com integração `omp` e script `sh`. Atenção: `.specify/workflows/speckit/workflow.yml` declara `speckit_version: ">=0.15.1"`, divergência registrada em relação ao 1.4.5 de `.specify/init-options.json`. Extensões ativas: `github` 1.0.6 (exige `git` e `github-mcp-server`), `bug` 1.0.2, `assess` 1.0.2.
- **Python (observado para scripts):** `python3` necessário; `SPECKIT_PYTHON_EXECUTABLE` é o override canônico (deve suportar `import yaml`), `SPECKIT_PYTHON` é deprecado; sem pin de versão e sem venv documentado. Outros overrides: `SPECIFY_INIT_DIR`, `SPECIFY_FEATURE`, `SPECIFY_FEATURE_DIRECTORY`, `SPECIFY_FEATURE_NO_PERSIST`. Parsers usam `jq → python3 → grep/sed`.
- **Node/front-end:** não há versão fixada, lockfile ou gerenciador escolhido (npm, pnpm, yarn ou Bun). Não existe regra "nunca `npm install`" neste repositório — não afirmar uma.
- **Ferramentas externas necessárias para validação (planejado):** rclone com API RC autenticada em loopback (`localhost:5572` por padrão), mounts FUSE simulados/reais, sessão gráfica de gerenciador de arquivos, emulador/dispositivo Android, `jq`, shell `sh`. RC equivale a acesso de shell: manter loopback, usar `--rc-user`/`--rc-pass` ou `--rc-htpasswd`, TLS se a porta for alcançável por terceiros, nunca `--rc-no-auth` fora de loopback.

## Testing & QA

Hoje **nenhum framework de teste está instalado ou executado**: 16/16 passos em `evidence.md` são `[NV]`. Não há arquivos de teste, manifests, configs de Vitest/Playwright nem CI.

Planejado: `cargo nextest run` (também `cargo test`) com `proptest` para invariantes e `tempfile` para I/O; suíte de conformidade de 20 casos executada contra os dois formatos de contrato; contratos por gerenciador de arquivos e por `DocumentsProvider` Android; testes de segurança separados (path traversal, symlink para fora do mount, permissões `0o600`, bind/autenticação RC, varredura de segredos); Vitest para componentes Svelte, Playwright para E2E desktop; testes Kotlin unitários e instrumentados no Android. TDD obrigatório: cada story começa com tarefa `EXPECT RED`; o verde só é reivindicado com execução real e saída observada. Não existe ferramenta de cobertura ou percentual de cobertura configurado — não inventar.

Limiares normativos (SC-001–SC-008, todos `[NV]` até execução real): p95 ≤ 5 s entre mudança no VFS e painel/overlay (≥3 repetições, 100 arquivos); cobertura 4/4 plataformas e 3/3 gerenciadores Linux; ≥95/100 emblemas corretos e zero falso positivo fora do mount; 20/20 casos nos dois contratos sem diferença observável; mediana ≤10 min e ≥90% de instalações limpas sem intervenção; 100% dos binds em loopback/autenticados e zero segredos; 10.000 entradas com 200 visíveis, p95 ≤ 5 s e no máximo 4 consultas agrupadas por ciclo, nenhuma consulta por arquivo; três execuções consecutivas sem regressão.

Gate autoritativo do satélite: `./verify.sh` (quando existir), com os gates determinísticos da factory executados com `--root` apontando para este repositório. `check_work_order_dag.py` e `check_task_id_uniqueness.py` já produziram `[EV]` no pré-voo documental; isso não autoriza nenhum resultado de implementação.
````

## Critical files & anchors

- `specs/001-rclone-desktop-integration/plan.md:73-150` — árvore de fontes planejada, portas e ordem do `verify.sh`; âncora para todas as afirmações marcadas "planejado".
- `.specify/memory/constitution.md:15-64` — princípios I–VI, portarias R1–R7 e fronteira de workspace; âncora das convenções e do processo SDD.
- `docs/adr/0001-stack-tecnologica.md:13-19`, `docs/adr/0002-persistencia-e-identidade.md:11-21`, `docs/adr/0003-status-bar-egui.md:13-19` — decisões de stack, persistência/RC e egui.
- `.specify/validations/rclone-desktop-integration/evidence.md:4-28` — natureza "projeto de especificação" e contagem 1 `[EV]` / 16 `[NV]`.
- `.specify/init-options.json`, `.specify/feature.json`, `.specify/extensions/.registry` — versões observadas de Spec Kit/OMP e extensões.

## Verification

Executar após a criação do arquivo, na raiz `/home/luis/development/MDMV/projetos/rclone-desktop-integration`:

```sh
grep -n '^# Repository Guidelines$|^## ' AGENTS.md
for p in .specify/memory/constitution.md specs/001-rclone-desktop-integration/plan.md \
         docs/adr/0001-stack-tecnologica.md .specify/validations/rclone-desktop-integration/evidence.md; do
  test -f "$p" || echo "MISSING $p"
done
for p in Cargo.toml package.json verify.sh src apps libs tests; do
  test -e "$p" && echo "UNEXPECTED $p"
done
find . -maxdepth 1 -type f
```

Expected: the heading grep shows exactly `# Repository Guidelines` plus the eight `## ` headings in this order — Project Overview; Architecture & Data Flow; Key Directories; Development Commands; Code Conventions & Common Patterns; Important Files; Runtime/Tooling Preferences; Testing & QA — and no extra `## `. Neither `MISSING` nor `UNEXPECTED` lines appear. `find . -maxdepth 1 -type f` shows only `./AGENTS.md`; `git status` is not a valid check here because this directory has no `.git` and is gitignored by the HQ repository. No build, test, or formatter run is needed or possible: this is a documentation-only change in a repo with no manifest.

## Assumptions & contingencies

- Body language: English, preserving Portuguese literals that are gate/tool vocabulary (`Veredito: go`, `Bloqueado por:`, `[NV]`, `T###`). If the user prefers all-PT-BR prose, translate only the prose; keep every literal and heading unchanged.
- If product code, manifests, or `verify.sh` appear before this file is created, keep the same eight headings but flip the affected rows from "planejado" to "existe" and replace the unknown Rust version with the value in `rust-toolchain.toml`. Do not guess values not present in the tree.
- The `speckit_version` discrepancy (1.4.5 initialized vs `>=0.15.1` declared) is recorded as an observed discrepancy, not resolved; do not "fix" it in AGENTS.md.
