# ROADMAP — rclone-desktop-integration

**Atualizado em:** 2026-12-05.
**Autoridade:** `.specify/memory/constitution.md` → `../../STACK_TECNOLOGICA_MDMV.md` → `specs/001-rclone-desktop-integration/{spec,plan,tasks}.md` → ADRs 0001–0004 → `AGENTS.md`. `OBJETIVO.md` é documento derivado de produto, não autoridade acima da constituição.
**Escopo:** este repositório (satélite). Não é o roadmap consolidado do HQ.

## 1. Estado verificado (2026-12-05)

| Item | Estado | Evidência |
|---|---|---|
| Checkout | checkout principal em `dev` (`ea86a34`, sujo: `M AGENTS.md` alterado localmente nesta sessão); worktrees ativos sob `.specify/queue/worktrees/` (gitignored): `connect-disconnect` (`feature/042-remote-connect-disconnect` @ `ea86a34`, sujo, WIP connect/disconnect) e `reconcile-post230` (`chore/reconcile-main-dev-post230` @ `9062916`, limpo) | `git worktree list`, `git status --short`, `git -C .specify/queue/worktrees/* status --short` |
| `dev` | `ea86a34` = `origin/dev` (PR #229 mesclado; contém ciclo 041) | `git rev-parse --short HEAD`, `git branch -vv` |
| `main` | `594458f` = `origin/main` (PR #230 `dev -> main` mesclado) | `git ls-remote --heads origin dev main` |
| Topologia | `origin/dev` é ancestral de `origin/main`; `origin/main` está **1 commit à frente** de `origin/dev` (`main...dev = 1 0`). `main` **não** é ancestral de `dev` (`exit 1`) — reconciliação `main -> dev` pendente; worktree/branch `chore/reconcile-main-dev-post230` existe para isso | `git rev-list --left-right --count origin/main...origin/dev`, `git merge-base --is-ancestor ...` |
| Suíte Rust (último `[EV]` registrado) | **167/167** (workspace `libs/domain` + `libs/infra` + contratos raiz) | STATE ciclo 038 (`.specify/memory/STATE.md`, 2026-12-04) |
| Crate Tauri (último `[EV]` registrado) | **33/33** em 11 suítes | STATE ciclo 038 |
| Frontend estático (último `[EV]` registrado) | **246 arquivos, 0 erros, 0 warnings** | STATE ciclo 038 |
| Vitest (último `[EV]` registrado) | **74/74** em 13 arquivos | STATE ciclo 038 |
| Playwright (último `[EV]` registrado) | **33/33** | STATE ciclo 038 |
| Gates determinísticos (último `[EV]` registrado) | SDD completeness, DAG (40 tarefas/62 arestas), task-ID, converge append-only e secrets (523 escaneados/0) PASS | STATE ciclo 038 |
| Código de produto desde último `[EV]` de suíte | Sem commits de código de produto em `dev` após `8fd5816`/`ea86a34`; commits posteriores no histórico recente são docs/merge (`#226/#227/#228/#229`). WIP de connect/disconnect existe apenas no worktree sujo, não mesclado. | `git log --oneline -8`, status do worktree |
| Release/deploy | **não executados** | `[NV]`; `ci.yml` não tem job de deploy |
| Tag `v0.1.0` | pertence ao legado Python (`bc9995d`, 2025-09-15), **não** a este produto | `git show -s v0.1.0` |
| T001–T040 | **0 marcados `[x]`** | `specs/*/tasks.md`; marcação exige `[EV]` por tarefa ou autorização B9 |

Números podem variar por ambiente: Playwright depende de Chromium local; permissões Windows e FUSE real seguem `[NV]`.

O roadmap consolidado do HQ (`~/development/MDMV/ROADMAP.md`) não lista este satélite entre as frentes acompanhadas. **0% do caminho deste projeto está mapeado no roadmap do HQ**; o progresso abaixo deriva de `spec.md`/`tasks.md`.

## 2. Progresso por trilha

| Trilha | % | O que está pronto | Gap principal |
|---|---:|---|---|
| Fundação, workspace e gates | 100% | crates, toolchain, CI, 4 gates SDD, secrets, supply chain | — |
| Domínio canônico e portas | 95% | 10 estados, `PathStatus`, 5 portas, classificação, staleness, geração, lifecycle puro | endpoint de status upstream real |
| Adaptadores RC | 90% | HTTP loopback/Basic auth/5 s, fork+upstream 20/20, chunked, CRUD de remotes no adaptador, `/mount/listmounts` | teste permanente com `rclone rcd` real; `/vfs/file-status` upstream `[NV]` |
| Persistência de preferências | 100% | `FileStateStore`, `PathValidator`, `SecureFileCreator` 0o600, proptest | permissões Windows `[NV]` |
| P1 — Painel | ~85% | pipeline de status, shell VFS Observatory, espectro/filtros, auto-refresh 2 s, `PathManager` em `?paths=`, timestamp por arquivo, foco acessível no erro, aviso de overlay indisponível, tema claro/escuro e guia `/design-system`; mocks, e2e | consulta real ao `rclone rcd` ponta a ponta, descoberta automática das entradas visíveis, p95 medido, janela Tauri real |
| Design system | implementado; R4/a11y pendente | tokens MDMV, temas, 10 estados, componentes, guia vivo, `PRODUCT.md`/`DESIGN.md`, capturas | contraste medido, axe/leitor de tela, janela Tauri real `[NV]` |
| P2 — Overlays | ~10% | `OverlayDecisionService` puro + agregação de capabilities + aviso FR-007 no painel | zero adaptadores (Explorer/Finder/Nemo/Nautilus/Dolphin), zero contratos por SO, zero detecção real de capacidade |
| P3 — Remotes | ~75% | `RemoteService`, CRUD no adaptador RC, listagem read-only, lifecycle por remote via `/mount/listmounts`, badge no painel, criação/remoção/edição de parâmetros pela GUI (`create_remote`/`remove_remote`/`update_remote`) | conectar e desconectar; fluxo de reconexão (FR-018). WIP local não mesclado existe em `.specify/queue/worktrees/connect-disconnect` (`[NV]`) |
| P4 — Android | 0% | — | `DocumentsProvider`/SAF, projeto Kotlin, ponte de status, testes de dispositivo |
| Validação e release | ~15% | gates locais/CI, ledgers de evidência, R1/R3/R6, matriz bind/auth, `.deb` debug provado na CI (ciclo 046) | R4 com capturas SC-001–SC-008, SC-005/SC-008, R7, anexar bundle à release, deploy |

## 3. Progresso por tarefa

| Fase | Tarefas | Completas | Parciais | Intocadas |
|---|---|---:|---:|---:|
| 1 — Setup | T001–T004 | 4 | 0 | 0 |
| 2 — Foundational | T005–T013 | 5 | 4 | 0 |
| 3 — US1 Painel | T014–T019 | 2 | 4 | 0 |
| 4 — US2 Overlays | T020–T026 | 0 | 2 | 5 |
| 5 — US3 Remotes | T027–T032 | 1 | 4 | 1 |
| 6 — US4 Android | T033–T036 | 0 | 0 | 4 |
| 7 — Polish | T037–T040 | 1 | 2 | 1 |
| **Total** | **40** | **13** | **16** | **11** |

- **Completas (13):** T001–T005, T007, T009, T011, T012, T017, T019, T029, T040.
- **Parciais (16):** T006, T008, T010, T013, T014, T015, T016, T018, T022, T026, T027, T028, T030, T032, T037, T039.
- **Intocadas (11):** T020, T021, T023, T024, T025, T031, T033, T034, T035, T036, T038.

**Estimativa:** ~52% ponderado por tarefa (13 completas + metade das 16 parciais). Por superfície de produto — 4 plataformas, 5 integrações de gerenciador, SAF — o avanço real é **~35%**, porque as tarefas ausentes são as de maior esforço (overlays por SO e Android). Nenhuma tarefa recebe `[x]` enquanto faltar `[EV]` por tarefa.

Desvios de implementação que não contam como pendência: o código vive em `libs/domain/src/model.rs` e `service/*.rs` (não em `model/`), e o painel egui de T018 (`apps/status-bar/`) não foi construído — a GUI Tauri cobre o caso de uso.

## 4. Fases

### M0 — Fundação (concluída)
Workspace Aroeira adaptado, toolchain 1.100.0, `verify.sh`, CI, gates SDD, fixtures de contrato, crates `rclone-domain`/`rclone-infra`.

### M1 — P1 Painel (MVP parcial, ~85%)
Concluído: modelo canônico, `StatusService` (classificação, lote, retry limitado, present-current), command assíncrono, shell VFS Observatory com auto-refresh de 2 s, espectro/filtros, estados degradados, `PathManager` em `?paths=`, timestamp da última observação por arquivo, foco acessível no erro (retry na falha, heading na recuperação, sem roubo de foco), aviso FR-007 quando não há overlay, PBT e contratos.
Falta: consulta real ao `rclone rcd` ponta a ponta no app; descoberta automática das entradas visíveis; teste de integração permanente com `rclone rcd` (a verificação local de `list_remotes` não é versionada); p95 medido com RC real; captura da janela Tauri real.

### M1.5 — Design system VFS Observatory (implementado; R4/a11y pendente)
Tokens MDMV (dark/light), tipografia Noto, double-bezel, componentes, dez estados canônicos, guia vivo `/design-system`, `PRODUCT.md`/`DESIGN.md` e capturas em `docs/design-system/`. Contraste medido, leitor de tela e janela Tauri real seguem `[NV]`.

### M2 — P2 Overlays (não iniciado, ~10%)
Concluído parcialmente: `OverlayDecisionService` puro e `OverlaySupport`; aviso FR-007 no painel quando nenhum adaptador está disponível.
Falta: adaptadores Windows/macOS/Linux, contratos de overlay por gerenciador, detecção real de capacidade, atualização incremental por geração (FR-006), medição p95.

### M3 — P3 Remotes (parcial, ~75%)
Concluído: validação de nome/provider, CRUD no `HttpRcClient` (`/config/create|update|delete`), listagem read-only via Tauri, projeção local `Invalid → Connected → Disconnected`, lifecycle por remote via `/mount/listmounts` com badge no painel, criação pelo formulário (`create_remote`), remoção (`remove_remote`, confirmação) e edição de parâmetros por remote (`update_remote`, editor `chave=valor`, erros fixos e sem segredo).
Falta: conectar e desconectar pela GUI; fluxo de reconexão por comando (FR-018). Existe WIP local não mesclado em `.specify/queue/worktrees/connect-disconnect` (`feature/042-remote-connect-disconnect`, sujo), sem `[EV]` de gates/merge.

### M4 — P4 Android (não iniciado)
Falta: `apps/android/provider`, `DocumentsProvider` mínimo sobre `StatusSource`, mapeamento de estado, aviso sem provedor, testes Kotlin.

### M5 — Hardening e validação (parcial)
Concluído: segurança de path/symlink, 0o600, bind/auth, secrets, supply chain, 10k em 4 lotes.
Falta: R4 com capturas SC-001–SC-008, matriz FUSE/rclone real, regressão tripla (SC-008), instalação limpa 4/4+3/3, matriz Windows/macOS, performance medida em produto.

### M6 — Release (não iniciado)
Falta: `README` de produto (T039), `regression_runs` (T038), SemVer/changelog vinculando FR/T/bug, rollback, comunicação, anexar o bundle (hoje `bundle.active = true`, targets `["deb"]`, artefato debug na CI desde o ciclo 046) à release publicada, decisão humana de `dev → main` e deploy. O tag `v0.1.0` existente é do legado Python.

## 5. Próximos passos 80/20

1. **Reconciliar topologia `main -> dev`** (PR #230 deixou `main` 1 commit à frente; `main` não é ancestral de `dev`). Usar/fechar o fluxo do worktree `reconcile-post230` com evidência.
2. **Fechar connect/disconnect de remotes (P3/FR-010)**: o worktree `connect-disconnect` tem WIP sujo local; validar, testar, revisar e só então promover. Manter credenciais fora do IPC.
3. **Fechar o P1 de verdade:** integração permanente com `rclone rcd` real em loopback, descoberta de entradas visíveis, p95 com 100 arquivos e captura da janela Tauri.
4. **Um overlay Linux primeiro** (Nemo ou Nautilus) como prova de arquitetura, com contrato e medição; replicar depois.
5. **Android SAF mínimo** somente após P1 estável, com emulador e `DocumentsProvider`.
6. **R4/R7:** montar a matriz de SCs com capturas reais; release e deploy são decisão humana.

## 6. Riscos e dependências

- Contrato upstream do rclone (issue #8779) segue `[NV]`; o desenho de dois adaptadores é a mitigação, não uma garantia.
- Topologia atual quebrada para promoção: `origin/main` (`594458f`, PR #230) está 1 commit à frente de `origin/dev` (`ea86a34`); é preciso reconciliação `main -> dev` antes de novo ciclo `dev -> main`.
- Sem dispositivo/emulador Android e sem `gradle`/`kotlinc` (`adb` está presente): P4 não é executável agora.
- Sem FUSE/overlays reais instalados, P2 permanece arquitetural até haver ambiente.
- `verify.sh` não cobre o crate Tauri; o CI cobre. Gate raiz verde não significa app instalável.
- Branch local `pr181` (1 commit à frente de `dev`, 84 atrás) e `origin/revert-156-feature/015-rc-client` (`f9060b3`) permanecem preservadas como não mescladas; não apagar sem decisão.
- Worktree `connect-disconnect` tem mudanças locais não commitadas (`[NV]`, risco de perda/confusão se não for tratado).

## 7. Definição de pronto

O projeto estará completo quando: P1–P4 funcionarem nas quatro plataformas e três gerenciadores Linux; SC-001–SC-008 tiverem evidência datada; R4 aprovado; R7 com SemVer/changelog/rollback; instalação limpa e regressão tripla verdes; release/deploy aprovados por humano. Até lá, nenhuma marcação de T### ou declaração de "completo" é válida.
