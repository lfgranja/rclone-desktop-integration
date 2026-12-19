# Validação de Entrega: rclone-desktop-integration

- **Slug**: `rclone-desktop-integration`
- **Data**: 2026-11-28
- **Diretório da funcionalidade**: `specs/001-rclone-desktop-integration/`
- **Status**: **R4-1 aprovado com ressalva pelo SWE (2026-12-09); R4 completo aprovado em 2026-12-19 (ver seção final)**
- **Resultado da validação de entrega (R4)**: R4 completo não emitido até 2026-12-19; o estágio **R4-1** (P1 painel + P3 remotes, desktop Linux) foi **aprovado pelo SWE** em 2026-12-09 com ressalva explícita registrada abaixo. *(Superado: R4 completo aprovado com ressalvas em 2026-12-19, seção final.)*

Este artefato descreve o que será validado e o que já foi observado no ciclo de especificação. Os passos de produção ainda não executados — 1, 2, 5, 7 e 9–16 (Rust/`nextest` de EXPECT RED, `proptest`, Vitest, Playwright, overlays por SO, FUSE, Android SAF e gates de implementação) — estão `[NV]`; os passos 0, 3, 4, 6 e 8 e as portarias R1/R3/R6 têm captura `[EV]` em `evidence.md` (R6 em A8 e em `.specify/validations/rclone-desktop-integration/r6-mapping.md`). **Exceção:** o passo 7 do auto-refresh tem evidência dedicada em `.specify/validations/panel-auto-refresh/evidence.md` (Vitest 15/15 e Playwright 6/6 no ciclo 027); o ledger principal permanece histórico `[NV]` para o ciclo anterior. O `[EV]` do passo 4 cobre apenas os testes inline std-only creditados a T011 (#107); T010 (#104) e T028 (#124) são parciais `[NV]` por faltar `proptest`/`tempfile` e RED capturado. A tabela completa de capturas está em `evidence.md`; o roteiro em `test-roadmap.md`.

## Contexto / Pré-requisitos (R1 e R3)

| Item | Situação observada | Referência |
|---|---|---|
| Gate R1 — assessment | `[EV]` `Veredito: go` em `decision.md`; risco do contrato upstream carregado, não bloqueante | `.specify/assessments/rclone-desktop-integration/decision.md` |
| Gate R3 — clarificações | `[EV]` três clarificações resolvidas (CL001 contrato/ADAPT, CL002 persistência `0o600`, CL003 Android/SAF), zero perguntas em aberto | `specs/001-rclone-desktop-integration/clarify.md` |
| Qualidade de requisitos | `[EV]` checklist com 26 itens `[x]`, 0 `[ ]` | `checklists/requirements.md` |
| Consistência spec → plan → tasks | `[EV]` ANL001–ANL012, `APROVADO COM RESSALVAS`; 4 achados aceitos (F001–F004); `check_task_id_uniqueness.py` e `check_work_order_dag.py` PASS | `analyze.md` linhas 62–69; `converge.md` C001 |
| Escopo | 22 FRs, 8 SCs, 4 stories, 39 tarefas T001–T039; implementação parcial (P1 painel, P3 leitura); nenhuma tarefa marcada | `spec.md`, `tasks.md` |
| R6 (`tasks-toissues`) | **PASS `[EV]`** — 39 issues `#97`–`#135` criadas em 2026-11-29 por loop POSIX em shell com `gh issue create --repo lfgranja/rclone-desktop-integration`; mapeamento `T001..T039` em `.specify/validations/rclone-desktop-integration/r6-mapping.md` | `evidence.md` A8; `r6-mapping.md` |
| R4 (aprovação) | **[NV]** — pendente de execução e captura; não aprovado por inferência | `evidence.md` linha 16 |

## Cobertura da solicitação — FRs e SCs

Cada linha abaixo descreve uma verificação **planejada**; as marcadas `[NV]` não foram executadas (passos 1, 2, 5, 7 e 9–16 do roteiro), enquanto os passos 0, 3, 4, 6 e 8 têm captura `[EV]` em `evidence.md` (o passo 4, apenas para os testes inline de T011). A exceção é o passo 7 do ciclo 027, coberto por `.specify/validations/panel-auto-refresh/evidence.md`.

| Requisito | Tarefas (`tasks.md`) | Passo do roteiro | Verificação planejada | Status |
|---|---|---|---|---|
| FR-001 | T008, T009, T012, T018, T022, T035 | 2, 3, 6, 7, 9, 12 | Toda apresentação pela porta `StatusSource`; nenhum acesso direto à origem | `[NV]` não executado |
| FR-002 | T006, T007, T014, T034 | 2, 6, 7, 12 | Dez estados canônicos, percentual `0..=100`, timestamp e `stale` | `[NV]` não executado |
| FR-003 | T014, T017, T018, T019 | 7, 13 | Painel exibe estado por arquivo com p95 ≤ 5 s | PARTIAL `[EV]` — auto-refresh de 2 s com single-flight; e2e atualiza sem clique em ≤ 6 s de timeout; evidência dedicada em `.specify/validations/panel-auto-refresh/evidence.md`; o ledger principal permanece histórico (`[NV]` do ciclo anterior); p95 real com RC `[NV]` |
| FR-004 | T014, T017, T018, T019 | 7 | Nenhuma chamada síncrona à origem no caminho de interação | PARTIAL `[EV]` — consulta assíncrona e teste e2e mantém o botão Ping clicável durante refresh pendente; evidência dedicada em `.specify/validations/panel-auto-refresh/evidence.md`; UI Tauri real `[NV]` |
| FR-005 | T020–T026 | 9, 14 | Mesmo estado canônico em Explorer, Finder, Nemo, Nautilus e Dolphin | `[NV]` não executado |
| FR-006 | T008, T009, T015, T019–T025 | 2, 6, 9, 13 | Somente entradas mudadas; ≤ 1 consulta por 50 visíveis; sem varredura por arquivo | PASS `[EV]` — `evidence.md` A16: 4 chamadas `source.query` em 10.000 entradas; overlays reais `[NV]` |
| FR-007 | T026 | 9, 14 | Sem mecanismo de overlay: painel/remotes operacionais e aviso ao usuário | `[NV]` não executado |
| FR-008 | T005, T008, T012, T013 | 2, 3 | Dois contratos convertidos ao modelo canônico (ADAPT, #8779 `[NV]`) | PASS `[EV]` — `evidence.md` passo 3/A10; contrato upstream pendente `[NV]` |
| FR-009 | T005, T012, T013 | 3 | Escolha por configuração externa; troca sem diferença observável | PASS `[EV]` — `evidence.md` passo 3/A10 (`RcContractConfig::from_env`) |
| FR-010 | T027, T029–T032 | 10 | CRUD/conexão de remotes pela GUI com reflexo no painel em ≤ 5 s | `[NV]` não executado |
| FR-011 | T012, T013, T027, T037 | 5, 10 | RC em loopback; bind não loopback sem auth recusado | `[NV]` não executado |
| FR-012 | T010–T013, T027, T028, T030, T037, T039 | 1, 4, 5, 10, 16 | Zero segredos em log/erro/relatório/repositório | PARCIAL `[EV]`/`[NV]` — varredura `secrets-hygiene: PASS` e mensagens `InvalidPath` sem segredo em `evidence.md` A19; matriz RC/auth de produto `[NV]` |
| FR-013 | T010, T011, T028 | 4 | Preferências atômicas `0o600`, sem estado operacional duplicado | PASS `[EV]` — `evidence.md` passo 4/A19: temp+rename, modos assertados, apenas seis campos de `Preference`; permissões Windows `[NV]` |
| FR-014 | T009, T010, T011, T014, T016, T019–T022, T034 | 2, 4, 6, 8, 9, 12 | Fora do mount: `Unmanaged`, sem consulta e sem emblema | PASS `[EV]` — `evidence.md` A15 (classificação `Unmanaged` e nenhuma consulta agendada, via `query_suppresses_stale_and_future_observations`); A19 cobre apenas a fronteira de caminho/arquivo, não emblema; emblema real em overlay/SAF `[NV]` |
| FR-015 | T009, T010, T011, T016, T020–T022, T028, T034 | 2, 4, 8, 9, 12 | Symlink resolvido; destino fora do mount nunca seguido | PASS `[EV]` **apenas na camada de caminho resolvido/adaptador de storage** — `evidence.md` passo 6/A15 (`symlink_escaping`/`absolute_symlink`) e A19 (`PathValidator`); adaptador de produção de overlay/SAF, link textual não resolvido e mount FUSE real permanecem `[NV]` |
| FR-016 | T016, T019 | 8 | Mount ausente: `Unavailable`, marcação de antigo e backoff limitado | PASS `[EV]` simulado — `evidence.md` passo 8/A15; mount FUSE real `[NV]` |
| FR-017 | T016, T019 | 8 | Reset de cache: `CacheRestarting`, invalidação e estado real em ≤ 5 s | `[NV]` não executado |
| FR-018 | T016, T019, T027, T029–T032 | 8, 10 | Desconectado sem reaproveitar estados; atualização em ≤ 5 s | `[NV]` não executado |
| FR-019 | T014, T016, T017, T019 | 7, 8 | Erro/time-out: "indisponível" com nova tentativa, sem bloquear UI | PASS `[EV]` simulado — `evidence.md` passo 8/A15; UI `[NV]` |
| FR-020 | T033–T036 | 12, 14 | Documentos SAF, sem mount nativo/root, estado de cache/upload | `[NV]` não executado |
| FR-021 | T033, T035, T036 | 12, 14 | Sem provedor: aviso, demais funções operacionais, sem montagem nativa | `[NV]` não executado |
| FR-022 | T008, T009, T015, T019 | 6, 13 | 10.000 entradas com lotes e p95 ≤ 5 s; sem consulta por arquivo | `[NV]` não executado |
| SC-001 | T014, T019 | 7, 13 | p95 ≤ 5 s em 100 arquivos e ≥ 3 repetições | `[NV]` não executado |
| SC-002 | T020, T026, T033, T036 | 9, 12, 14 | 4/4 plataformas e 3/3 gerenciadores Linux | `[NV]` não executado |
| SC-003 | T020, T023–T026 | 9, 14 | ≥ 95/100 emblemas corretos por plataforma, zero falso positivo | `[NV]` não executado |
| SC-004 | T005, T012, T013 | 3 | 20/20 casos nos dois formatos de contrato | PASS `[EV]` — `evidence.md` passo 3/A10 |
| SC-005 | T037, T039 | 11, 16 | Mediana ≤ 10 min em 5 instalações limpas, ≥ 90% sem intervenção | `[NV]` não executado |
| SC-006 | T012, T013, T037, T039 | 5, 10, 16 | 100% loopback/auth e zero segredos na varredura | `[NV]` não executado |
| SC-007 | T008, T015, T019 | 6, 13 | 10.000 entradas/200 visíveis: p95 ≤ 5 s e ≤ 4 consultas agrupadas | PARCIAL `[EV]`/`[NV]` — 4 consultas agrupadas PASS em `evidence.md` A16; p95 `[NV]` |
| SC-008 | T038, T039 | 15, 16 | Três execuções consecutivas das stories P1–P4 sem regressão | `[NV]` não executado |

## Cobertura da solicitação — T001–T039

Todas as 39 tarefas do `tasks.md` estão assignadas a passos do `test-roadmap.md`. Nenhum marcador `[x]` foi aplicado nesta wave.

| Tarefa | Passo(s) | Tarefa | Passo(s) | Tarefa | Passo(s) |
|---|---|---|---|---|---|
| T001 | 1, 16 | T014 | 7, 13 | T027 | 5, 10 |
| T002 | 1, 2 | T015 | 6, 13 | T028 | 4 |
| T003 | 1, 2 | T016 | 8 | T029 | 10 |
| T004 | 1 | T017 | 7 | T030 | 10 |
| T005 | 2, 3 | T018 | 7 | T031 | 10 |
| T006 | 2, 6 | T019 | 7, 8, 13 | T032 | 10 |
| T007 | 2 | T020 | 9, 14 | T033 | 12, 14 |
| T008 | 2, 6 | T021 | 9 | T034 | 12 |
| T009 | 6 | T022 | 9 | T035 | 12 |
| T010 | 2 | T023 | 9 | T036 | 12, 14 |
| T011 | 4 | T024 | 9 | T037 | 5, 11, 16 |
| T012 | 3, 5 | T025 | 9 | T038 | 15, 16 |
| T013 | 3, 5, 16 | T026 | 9, 14 | T039 | 11, 15, 16 |

Superfícies cobertas pelo roteiro: CLI/Rust (`nextest`, `proptest`, `tempfile`, `verify.sh`), HTTP/RC loopback (contratos fork/upstream, bind/auth), UI (Svelte 5 Runes, Playwright, painel egui confinado) e SO (Windows shell, Finder Sync, Nemo/Nautilus/Dolphin, FUSE/mount, Android SAF).

## Regressão planejada

- `scripts/ci/regression_runs.sh` + `tests/integration/regression_suite.rs`: fluxos P1–P4 em **três execuções consecutivas** após cada entrega (SC-008, T038/T039), com as três saídas registradas em `evidence.md` (passo 15). **[NV]** — não executado.
- `./verify.sh` na ordem fmt → `clippy pedantic` → `cargo nextest run` → Vitest → Playwright → varredura de segredos, mais `cargo deny`/`cargo audit` (T001/T013/T037/T039). **[NV]** — não executado.
- A colaboração das suítes é necessária: falha em qualquer repetição, em qualquer gate ou na varredura de segredos bloqueia R4; nenhum gate é relaxado para obter verde.
- Nenhum resultado de regressão pode ser herdado de `analyze.md`: os PASS documentais ali registrados cobrem consistência de artefatos e DAG, não execução de código.

## Conformidade com a constituição e ADRs

| Âncora | Verificação | Status |
|---|---|---|
| Constituição I (determinístico primeiro) | Contratos, fixtures e DAG definidos antes de código; gate `check_work_order_dag.py` | `[EV]` artefatos/documentação; execução futura `[NV]` |
| Constituição II (PBT) | `proptest` de `PathStatus`, classificação/symlink, simetria ADAPT e lotes (T006/T008/T015/T021/T028/T034) | PARCIAL — testes determinísticos exaustivos PASS `[EV]` (A15); biblioteca `proptest` permanece `[NV]` |
| Constituição III (lint estrito) | `clippy::pedantic = deny`, `-D warnings`, `fmt max_width 100`, `verify.sh` | PASS `[EV]` — `evidence.md` A3 (fmt/clippy no gate local); Playwright/`deny`/`audit` `[NV]` |
| Constituição IV/V (roteamento e portarias) | Ordem SDD respeitada; R1 `[EV]`, R3 `[EV]`, R6 `[EV]` | `[EV]` R1/R3/R6 (A8); R4 `[NV]` |
| Constituição VI (adaptadores) | Domínio sem rclone/RC/SO/persistência/log/auth; cinco portas em `libs/domain`, adaptadores em `libs/infra` | `[NV]` não executado |
| ADR 0001 — stack | Rust puro no domínio; Tauri v2 + Svelte 5 Runes na GUI; governança Rust; Vitest/Playwright; egui apenas como exceção | `[NV]` não executado |
| ADR 0002 — persistência/identidade | Estado operacional no rclone; `StateStore` só preferências `0o600`; RC loopback/autenticado; sem Postgres/SQLite/Zitadel no cliente | `[NV]` não executado |
| ADR 0003 — egui | Painel de diagnóstico confinado a `apps/status-bar/`, atrás das mesmas portas; nunca GUI principal nem configuração de remotes | `[NV]` não executado |
| Riscos carregados | Contrato #8779 (`[NV]`), FUSE/VFS, SAF Android, APIs de overlay e supply-chain — mitigados por adaptadores, degradação e testes | aceitos no planejamento; verificação `[NV]` |

Nenhuma violação nova de princípio MUST ou ADR foi introduzida no planejamento. Nenhum gate foi relaxado. A conformidade acima é **planejada** onde marcada `[NV]`; não é atestado de execução.

## Bloqueios para R4

> **Superado em 2026-12-19:** o R4 completo foi aprovado com ressalvas (seção final); a lista abaixo é registro histórico de 2026-11/12.

1. **Execução parcial**: na wave de especificação nada foi executado; nos ciclos 002, 003 e 004, `verify.sh`, conformidade ADAPT, invariantes, degradação simulada e persistência segura passaram (`evidence.md` A3/A10/A15/A19), mas `EXPECT RED`, `proptest`, Playwright, supply-chain, FUSE real, instalação limpa, matriz de SO/FUSE e instrumentação SAF seguem `[NV]` nos passos 1, 2, 5, 7 e 9–16.
2. **EXPECT RED não capturado**: sem as saídas RED anteriores à implementação (T005/T006/T008/T010/T014/T015/T016/T020/T021/T027/T028/T031/T033/T034), não há Base para reivindicar GREEN.
3. **ADAPT executado, upstream pendente**: 20/20 nos dois formatos PASS `[EV]` (`evidence.md` A10); a resposta do @ncw na issue #8779 permanece `[NV]`. A troca de contrato é suportada por configuração externa, sem diferença observável no relatório de conformidade.
4. **R6 concluído (deixou de ser bloqueio)**: **PASS `[EV]`** — 39 issues `#97`–`#135` e mapeamento `T001..T039` em `.specify/validations/rclone-desktop-integration/r6-mapping.md` (`evidence.md` A8). R4 continua pendente e depende de execução real.
5. **Ambiente multiplataforma não validado**: overlays reais, FUSE/kernel, capacidade SAF e instalações limpas dependem de observação em cada alvo; nenhuma plataforma é dada como aprovada por inferência.
6. **Segurança e regressão não observadas**: a matriz RC loopback/auth (`rc_bind_auth_matrix.rs`/`secret_redaction.rs`) e as três execuções consecutivas P1–P4 seguem `[NV]` e são pré-condições de R4 (SC-006/SC-008); a varredura de higiene do repositório foi executada por `verify.sh` e é `[EV]` em `evidence.md` A19 (`secrets-hygiene: PASS (scanned 340, 0 findings)`), mas não substitui a matriz.
7. **Evidência parcial**: `evidence.md` registra 5 itens `[EV]` (passos 0, 3, 4, 6 e 8) e 12 `[NV]` (passos 1, 2, 5, 7 e 9–16); A8–A19 documentam portarias, promoção, merge, invariantes, degradação e persistência, sem promover critérios de produto por inferência.

**Encerramento**: R4 permanece **pendente**. Este `validate.md` é um plano de validação, não um atestado de aprovação; a mudança de status depende de execução real, capturas observadas e decisão do orquestrador.

## Notas

- Nenhum `git add`/`commit`/`push`, issue, PR, check remoto, publicação externa, build, lint, teste ou formatador foi executado **para produzir este documento**; os paths escritos nesta edição são `evidence.md`, `validate.md`, `test-roadmap.md` e `STATE.md`. As execuções `[EV]` citadas (A3, A10, A15, A19 e passos 0/3/4/6/8) são de waves anteriores, não desta edição; os passos de produção 1, 2, 5, 7 e 9–16 seguem `[NV]`. O `[EV]` do passo 4 é creditado apenas a T011 (#107); T010 (#104) e T028 (#124) permanecem parciais `[NV]` por falta de `proptest`/`tempfile` e RED capturado.
- Nenhum `screenshot`, log de terminal, hash, contagem de teste ou número de issue/PR foi inventado; toda captura futura deve ser referenciada em `evidence.md` com comando e saída observada.

## Matriz SC-001–SC-008 consolidada (ciclo 048, 2026-12-06)

Adendo append-only de consolidação: reúne, por critério de sucesso, a melhor evidência observada até este ciclo. **Não emite nem substitui o R4** — o status no cabeçalho permanece *em execução; R4 pendente*, e a aprovação é decisão do SWE (orchestrator). Status por SC: `ATENDIDO` = critério demonstrado por evidência `[EV]` no escopo literal; `PARCIAL` = evidência forte de parte do critério; `[NV]` = não verificado.

| SC | Critério (resumo) | Melhor evidência `[EV]` | Status |
|---|---|---|---|
| SC-001 | Mudança→painel/overlay ≤5s p95 (100 arquivos, ≥3 repetições) | Polling 2s single-flight (ciclo 027) + degradação sem stale como current (`validations/status-error-degradation/`, 2026-12-03); janela real com timestamps/gerações avançando contra `rcd` real (ciclos 045/047, screenshots nos artefatos de CI); painel sob mock atualiza sem clique (Playwright) | `PARCIAL` — p95 medido com mudança real no VFS: `[NV]`; parte overlay: `[NV]` (P2) |
| SC-002 | 4/4 plataformas + 3/3 gerenciadores Linux por contrato | Linux desktop: janela real + `.deb` instalado em container Ubuntu 24.04 (ciclos 045–047); demais plataformas não executadas | `[NV]` (1/4 plataformas; 0/3 gerenciadores) |
| SC-003 | ≥95/100 cenários de overlay corretos por plataforma desktop | Apenas decisão pura de overlay + aviso de indisponibilidade (FR-007) | `[NV]` (P2 ~10%) |
| SC-004 | 20/20 casos nos dois contratos, sem mudança observável | Suíte de conformidade fork+upstream 20/20 `[EV]` (A10 histórico; reexecutada nas suítes workspace verdes até o ciclo 047); troca por configuração externa (`RCLONE_RC_CONTRACT`) | `ATENDIDO` no escopo de contrato — daemon fork real contra o app segue `[NV]` |
| SC-005 | Mediana de 5 instalações limpas/plataforma ≤10 min, ≥90% sem intervenção | **Perna Ubuntu 24.04**: 8 instalações limpas em container descartável com `.deb` do próprio head, extraídas dos logs `verify.sh` (runs 47590670867…47600955095, ciclo 049): totais 136/47/56/51/95/57/68/47s → **mediana 56,5s**, máximo 136s, 8/8 sem intervenção (probe autônomo). Corroboração local fora da mediana: 173–393s | `PARCIAL` — perna Ubuntu `ATENDIDA` (n=8 ≥5, mediana ≪600s, 100% sem intervenção); demais plataformas: `[NV]` |
| SC-006 | 100% loopback/auth; zero segredos em logs/erros/repo | Matriz bind/auth + testes de integração com `rcd` real (401 mapeado, segredo ausente de `Debug`/erros — ciclos 043/045); `check_secrets` 0 findings em todas as execuções (631 arquivos no ciclo 047); validação de endpoint antes do socket | `ATENDIDO` no escopo de matriz+varredura |
| SC-007 | 10k entradas/200 visíveis, p95 ≤5s, ≤4 consultas/ciclo | `BatchCoalescer` (≤50/lote, ≤4 ciclos) coberto por testes determinísticos (os proptest de lote seguem `[NV]`, `evidence.md` A15/A16); fixture 10000/200 do lab probe (ciclo 023, A76) | `PARCIAL` — a regra de lotes é `[EV]`; p95 com RC real: `[NV]` |
| SC-008 | P1–P4 sem regressão em 3 execuções consecutivas após cada entrega | `verify.sh` verde em dezenas de merges consecutivos (P1/P3 escopo: workspace 167, Tauri 51, Vitest 82, Playwright 37 — reexecutados no ciclo 048: 167/167+3 skipped, 51/51) | `PARCIAL` — P2/P4 fora da suíte (não implementados); contagem formal de 3× por entrega: `[NV]` |

**Leitura para a decisão R4**: 2 SCs atendidos no escopo literal (SC-004 contrato, SC-006 segurança/varredura), 4 parciais com evidência real acumulada (SC-001, SC-005, SC-007, SC-008), 2 `[NV]` por superfície inteira ausente (SC-002 plataformas/gerenciadores, SC-003 overlays). Esta matriz substitui, para fins de decisão atual, as linhas históricas de status por SC acima onde divergirem. O que converteria cada `[NV]` em `[EV]`: SC-001 — harness p95 com mudança real no VFS (≥3 repetições) + overlay P2; SC-002 — matriz de execução em macOS/Windows/Android + contratos Nemo/Nautilus/Dolphin; SC-003 — 100 cenários de contrato de overlay por plataforma desktop; SC-005 — acumular ≥5 instalações limpas nas demais plataformas e computar a mediana por plataforma (Ubuntu 24.04 já atendida: mediana CI 56,5s, n=8); SC-007 — medição de p95 com RC real no fixture 10k/200; SC-008 — três execuções formais da suíte P1–P4 por entrega. Nenhum exige retrabalho de código exceto P2/P4 (implementação) e daemon fork (ambiente). **O R4 continua pendente de aprovação do SWE** até 2026-12-19 *(superado: R4 aprovado com ressalvas em 2026-12-19, seção final)*; este adendo não o emite.

## Consolidação R4-1 — painel + remotes no desktop Linux (2026-12-09)

Adendo append-only. Origem: decisão **D1 do SWE** nesta data — R4 por estágio; R4-1 cobre
somente **P1 painel + P3 remotes no desktop Linux**. SC-002/003 e P4 Android ficam
explicitamente fora deste estágio e não são promovidos a `[EV]` por inferência.

**Status deste adendo: VEREDITO PROPOSTO AO SWE — não aprovado.** Nenhum agente aprova a
própria saída; a mudança do cabeçalho para "aprovado" depende de decisão humana.

| Critério no escopo do R4-1 | Evidência `[EV]` observada | Resultado |
|---|---|---|
| SC-004 — contrato duplo | `cargo nextest run --workspace --locked`: 194 passed/3 skipped; `run_conformance both_contracts_converge_on_twenty_canonical_statuses` PASS | **ATENDIDO** |
| SC-006 — loopback/auth, zero segredos | suíte `cargo test -p rclone-infra --test real_rcd_integration` (3/3, contém `real_rcd_wrong_password_is_unauthorized`) + varredura `check_secrets.sh` (número exato não capturado nesta consolidação: `[NV]`) | **ATENDIDO (matriz); contagem de arquivos `[NV]`** |
| SC-008 — três execuções sem regressão | run [48318582175](https://github.com/lfgranja/rclone-desktop-integration/actions/runs/48318582175): `verify.sh`×3 em 3m20s no head `ad58592` (anterior ao head R4-1 `a59fe0f`) | **ATENDIDO em `ad58592`; por entrega no head R4-1 `[NV]`** |
| SC-001 — painel ≤5 s | `.specify/validations/latency-probe/evidence.md:6,10`: reexecução local head `6951e3f` 2,21/1,97/2,01 s; CI head `faae46f` 2,61/2,00/1,98 s (máx 2,61 < 5 s, n=3) | **`PARCIAL` (taxonomia de :124): amostra n=3, p95 estatístico `[NV]`** |
| SC-007 — lotes e consultas | `cargo nextest run --workspace --locked`: `wire_batching_ten_thousand_paths_is_four_requests` PASS (parte dos 194 passed) | **`PARCIAL` (taxonomia de :124): consultas cobertas; p95 real `[NV]`** |
| SC-005 — instalação limpa | `.specify/validations/rclone-desktop-integration/validate.md` matriz ciclo 048: Ubuntu 24.04 mediana 56,5 s em n=8, 8/8 sem intervenção | **`PARCIAL` (taxonomia de :124): perna Ubuntu atendida; demais plataformas `[NV]`** |
| Painel e remotes (P1/P3) | gates dos ciclos 078–079: Tauri 73/73 (ciclo 077), Vitest 110/110 (ciclo 078), Playwright 52 passed + 1 flake conhecido `.specify/validations/contrast-audit/evidence.md:14` | **PASS (P1/P3); flake `overlay_setup` isolado 3/3** |
| Contraste WCAG 2.2 AA (tokens) | `.specify/validations/contrast-audit/evidence.md`: matriz `contrast.spec.ts` 10/10 nos dois temas | **PASS (tokens); axe/leitor `[NV]`** |

**Fronteira explícita — fora do R4-1:** SC-002 (4 plataformas/3 gerenciadores), SC-003 (p95
de overlay), P4 Android (0%; SDK/Gradle/Kotlin ausentes), contrato upstream real
(rclone#8779 aberta), axe/leitor de tela, FUSE real em produção, release/deploy. O overlay
Dolphin foi validado como spike no ciclo 079 (`.specify/validations/dolphin-real-validation/`),
mas isso **não** converte SC-002/003 em `[EV]`.

**Precedência e taxonomia:** esta tabela prevalece sobre a matriz do ciclo 048 e sobre os
bloqueios de `:112-113` **apenas para P1/P3 no desktop Linux**. Os rótulos qualificados
(`PARCIAL`, `ATENDIDO em ...; ... [NV]`) seguem a taxonomia de `:124`: uma parte demonstrada
não é critério inteiro atendido. Nenhuma linha desta seção converte SC-002/003 ou P4 em `[EV]`.

**Proposta ao SWE:** aprovar o R4-1 no escopo acima, registrando a decisão neste arquivo com
data. Isso destrava R7 para o núcleo verificado sem declarar o que não existe. O texto acima
é proposta, não atestado: o cabeçalho permanece "R4 pendente" até sua decisão.


## Aprovação R4-1 (SWE, 2026-12-09) — append-only

- **Decisão**: `[TRANS]` SWE confirmou no chat: “confirmo R4-1”.
- **Escopo aprovado**: estágio R4-1 — P1 painel + P3 remotes no desktop Linux.
- **Ressalva explícita (registrada conforme confirmação do SWE)**:
  > Aprovação R4-1 (SWE, 2026-12-09): aprovado o estágio R4-1 (painel + remotes no desktop Linux). Ressalva explícita: SC-001 tem p95 2.15 s em amostra estável de 10 (2.10 s em 12) via projeção; uma transição de 5.89 s foi observada em corrida anterior, acima do limite pontual de 5 s. A medição longa deixou de estar `blocked` com a estabilização do instrumento. SC-002/SC-003, P4, upstream real, axe/FUSE e release/deploy permanecem fora do R4-1. R4 completo segue pendente.
- **Limites**: esta aprovação não cobre SC-002/SC-003, P4 Android, upstream real (#8779), axe/FUSE real, release/deploy, nem o R4 completo. O cabeçalho foi atualizado apenas para refletir esta decisão do SWE; nenhum agente aprovou a própria saída.

## Aprovação R4 (SWE, 2026-12-19) — append-only

- **Decisão**: `[TRANS]` SWE decidiu na sessão de 2026-12-19: "Emitir o R4 completo agora, com ressalvas" (entrevista de decisão; opção recomendada). Este adendo registra a decisão; nenhum agente aprova a própria saída.
- **Escopo aprovado**: R4 completo da spec 001, com as ressalvas nomeadas abaixo. Não declara `[NV]` como `[EV]`.

| Critério | Evidência observada | Resultado |
|---|---|---|
| SC-001 — painel ≤5 s | R4-1 (2026-12-09): p95 2,15 s n=10 (2,10 s n=12); uma transição de 5,89 s observada em corrida anterior | **ATENDIDO com ressalva** (herdada do R4-1) |
| SC-002 — 4/4 plataformas, 3/3 gerenciadores Linux | Linux: Nautilus/Nemo/Caja/Dolphin entregues; Windows/macOS 0% | **NÃO ATENDIDO** — ressalva 1 |
| SC-003 — p95 overlay ≤5 s | Contrato de decisão de overlay testado; medição real de convergência `[NV]` | **PARCIAL** — ressalva 1 |
| SC-004 — contrato duplo 20/20 | `run_conformance both_contracts_converge_on_twenty_canonical_statuses` PASS; fork real + daemon real provados no cliente em 2026-12-19 (`.specify/validations/fork-contract-real-daemon/evidence.md`) | **ATENDIDO** |
| SC-005 — instalação limpa | Ubuntu 24.04: mediana 56,5 s, n=8, 8/8 sem intervenção; demais plataformas `[NV]` | **PARCIAL** |
| SC-006 — loopback/auth, zero segredos | Matriz de bind/auth + `real_rcd_wrong_password_is_unauthorized`; `check_secrets.sh` PASS (2026-12-19) | **ATENDIDO** |
| SC-007 — lotes e consultas | `wire_batching_ten_thousand_paths_is_four_requests` PASS; p95 real `[NV]` | **PARCIAL** |
| SC-008 — regressão tripla | Workflow de regressão existe; três execuções consecutivas no head atual `[NV]` | **ATENDIDO em head anterior; por entrega `[NV]`** |

**Ressalvas nomeadas (condições da aprovação):**

1. **SC-002/SC-003**: superfícies Windows/macOS 0% (defer formal decidido em 2026-12-19 com gatilho de venue) e p95 real de overlay não medido.
2. **P4 Android**: provider SAF read-only provado no device; **escrita e UI de status por arquivo pendentes** (defer com gatilho).
3. **Runtime `[NV]`**: janela Tauri/WebKitGTK real além do smoke; Dolphin em outros temas/list view/Qt variado; status de remote de nuvem pelo produto com binário stock; leitor de tela manual.
4. **SC-005/SC-007**: amostras não estatísticas (p95 `[NV]`).

**Limites**: esta aprovação fecha o R4 formal no escopo acima; não promove nenhum `[NV]` a `[EV]`, não substitui a validação de runtime e não autoriza release sem R7 do train. O cabeçalho do documento permanece com o histórico do R4-1; esta seção é o registro do R4 completo.
