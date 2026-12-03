# ROADMAP — rclone-desktop-integration

**Atualizado em:** 2026-12-02.
**Autoridade:** `.specify/memory/constitution.md` → `../../STACK_TECNOLOGICA_MDMV.md` → `specs/001-rclone-desktop-integration/{spec,plan,tasks}.md` → ADRs 0001–0004 → `AGENTS.md`. `OBJETIVO.md` é documento derivado de produto, não autoridade acima da constituição.
**Escopo:** este repositório (satélite). Não é o roadmap consolidado do HQ.

## 1. Estado verificado

| Item | Estado | Evidência |
|---|---|---|
| Branch de trabalho | `dev @ 5d950ec` (PRs #193–#196; #196 só documentação) | `git log`/`git rev-parse` em 2026-12-02 |
| `main` | `7cb3399` (PR #192 merge de `dev`); ancestral de `dev` (10 à frente, 0 atrás) | `git merge-base --is-ancestor origin/main HEAD` = 0; `git rev-list --left-right --count` = `0 10` em 2026-12-02; promoção humana |
| Gate autoritativo | **CI PASS em #190–#195; paths #194 mesclado; main reconciliado em #195; #196 docs-only** | #190 run 46807136302; #191 46807864855; #192 46808401672/46808423569; #193 46864118353; #194 46871437502; #195 46872211326. Reexecutado em 2026-12-02: nextest 144/144, Vitest 25/25, Playwright 16/16 (Vite iniciado manualmente: o `webServer` do Playwright estourou 60 s neste host), crate Tauri 10/10, 5 gates determinísticos PASS; svelte-check 237/0/0 registrado no ciclo 029 |
| Crate Tauri | 10 testes de integração implementados | 2 status + 5 lifecycle + 3 list remotes; `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked` → `10 passed (6 suites)` reexecutado em 2026-12-02; o gate raiz não compila esse crate |
| Release/deploy | não executados | `[NV]` |
| T001–T040 | 0 marcados `[x]` | marcação exige `[EV]` por tarefa ou autorização B9 |

O roadmap consolidado do HQ (`~/development/MDMV/ROADMAP.md`) não lista este satélite entre as frentes acompanhadas. Portanto, **0% do caminho deste projeto está mapeado no roadmap do HQ**; o progresso abaixo é derivado do `spec.md`/`tasks.md` deste repositório.

## 2. Progresso por trilha

| Trilha | % estimado | O que está pronto | Gap principal |
|---|---:|---|---|
| Fundação, workspace e gates | 100% | crates, toolchain, CI, SDD gates, secrets | — |
| Domínio canônico e portas | 95% | 10 estados, `PathStatus`, 5 portas, classificação, staleness, geração | — |
| Adaptadores RC | 85% | HTTP loopback/Basic auth/5 s, fork+upstream 20/20, CRUD de remotes | RC real de produto nunca exercitado ponta a ponta |
| Persistência de preferências | 100% | `FileStateStore`, `PathValidator`, `SecureFileCreator` 0o600, proptest | permissões Windows `[NV]` |
| P1 — Painel | ~80% | pipeline de status, shell VFS Observatory, espectro/filtros, auto-refresh 2 s single-flight, gerenciador de paths, mocks, e2e | descoberta automática de entrada visível, p95 com RC real e teste de integração com `rclone rcd` |
| Design system | implementado; R4/a11y pendente | tokens MDMV, temas, estados, componentes, guia vivo `/design-system`, `PRODUCT.md`/`DESIGN.md`, capturas | contraste medido de pares, axe/leitor de tela e Tauri real `[NV]` |
| P2 — Overlays | ~10% | `OverlayDecisionService` puro | zero adaptadores (Explorer/Finder/Nemo/Nautilus/Dolphin) e zero testes de contrato por SO |
| P3 — Remotes | ~35% | `RemoteService`, endpoints `/config/*`, listagem read-only, lifecycle projetado | UI de adicionar/editar/remover/conectar/desconectar; lifecycle por remote |
| P4 — Android | 0% | — | `DocumentsProvider`, projeto Kotlin, testes unitários/instrumentados |
| Validação e release | ~10% | gates locais/CI, ledgers de evidência, R1/R3/R6 | R4, SC-001–SC-008 completos, R7, release, deploy |

**Contagem de tarefas:** 21/40 completas (20 de T001–T039 + T040, gerenciador de paths) + 5 parciais ≈ **23,5/40 (59%)**. Contagem estimada, não marcação de `T###`: nenhuma tarefa tem `[x]` porque falta `[EV]` por tarefa. Por superfície de produto (4 plataformas, 5 overlays, SAF), o avanço real é **~30–35%**, porque as tarefas ausentes são as de maior esforço.

## 3. Fases

### M0 — Fundação (concluída)
Workspace Aroeira adaptado, toolchain 1.100.0, `verify.sh`, CI, gates SDD, fixtures de contrato, crates `rclone-domain`/`rclone-infra`.

### M1 — P1 Painel (MVP parcial)
Concluído: modelo canônico, `StatusService` (classificação, lote, retry limitado, present-current), command assíncrono, shell VFS Observatory com auto-refresh de 2 s, espectro/filtros, estados degradados, gerenciador de paths monitorados persistido em `?paths=`, testes de propriedade e de contrato.
Falta: p95 medido com RC real; descoberta automática das entradas visíveis; integração real com `rclone rcd`; fluxo de erro/retry na UI; teste de 10k com contagem de consultas como task própria.

### M1.5 — Design system VFS Observatory (implementado; R4/a11y pendente)
Tokens MDMV (dark/light), tipografia Noto, double-bezel, componentes, dez estados canônicos, guia vivo `/design-system`, `PRODUCT.md`/`DESIGN.md` e capturas em `docs/design-system/`. Contraste medido, leitor de tela e janela Tauri real seguem `[NV]`.

### M2 — P2 Overlays (não iniciado)
Falta: adaptadores Windows/macOS/Linux, detecção de capacidade e aviso (FR-007), contratos de overlay por gerenciador, atualização incremental por geração (FR-006), testes de contrato e medição p95.

### M3 — P3 Remotes (parcial)
Concluído: validação de nome/provider, CRUD no `HttpRcClient` (`/config/create|update|delete`), listagem read-only via Tauri, projeção local `Invalid → Connected → Disconnected`.
Falta: commands Tauri de mutação, telas de CRUD/conexão, reflexo no painel em ≤ 5 s, fluxo de reconexão (FR-018), lifecycle por remote (hoje há um único mount `"rclone"`; PR #181 foi fechado por badge enganoso).

### M4 — P4 Android (não iniciado)
Falta: `apps/android/provider`, `DocumentsProvider` mínimo sobre `StatusSource`, mapeamento de estado, aviso sem provedor, testes Kotlin.

### M5 — Hardening e validação (parcial)
Concluído: segurança de path/symlink, 0o600, bind/auth, secrets, supply chain, 10k em 4 lotes.
Falta: R4 com capturas SC-001–SC-008, matriz FUSE/rclone real, regressão tripla (SC-008), instalação limpa 4/4+3/3, matriz Windows/macOS, performance medida em produto.

### M6 — Release (não iniciado)
Falta: `README` de produto (T039), `regression_runs` (T038), SemVer/changelog vinculando FR/T/bug, rollback, comunicação, bundle/instalador (hoje `bundle.active = false`), decisão humana de `dev → main` e deploy.

## 4. Próximos passos 80/20

1. **Fechar o P1 de verdade:** descoberta de arquivos visíveis e teste de integração com `rclone rcd` real em loopback; medir p95 e capturar evidência visual da janela Tauri.
2. **Tornar remotes utilizáveis:** commands Tauri de add/update/remove/connect/disconnect + UI; manter credenciais fora do IPC.
3. **Um overlay Linux primeiro** (Nemo ou Nautilus) como prova de arquitetura, com contrato e medição; replicar depois.
4. **Android SAF mínimo** somente após P1 estável, com emulador e `DocumentsProvider`.
5. **R4/R7:** montar a matriz de SCs com capturas reais; release e deploy são decisão humana.

## 5. Riscos e dependências

- Contrato upstream do rclone (issue #8779) segue `[NV]`; o desenho de dois adaptadores é a mitigação, não uma garantia.
- Sem dispositivo Android/emulador, `adb`/`gradle`/`kotlinc` ausentes na máquina: P4 não é executável agora.
- Sem FUSE/overlays reais instalados, P2 permanece arquitetural até haver ambiente.
- `verify.sh` não cobre o crate Tauri; o CI cobre. Não confundir gate raiz verde com app instalável.
- No estado verificado (`2026-12-02`), `origin/main` é ancestral de `dev` (10 commits à frente, 0 atrás); qualquer divergência futura exige `git merge-base --is-ancestor origin/main HEAD` antes da promoção e cumprir R4/R7.

## 6. Definição de pronto

O projeto estará completo quando: P1–P4 funcionarem nas quatro plataformas e três gerenciadores Linux; SC-001–SC-008 tiverem evidência datada; R4 aprovado; R7 com SemVer/changelog/rollback; instalação limpa e regressão tripla verdes; release/deploy aprovados por humano. Até lá, nenhuma marcação de T### ou declaração de "completo" é válida.
