# Release: rclone-desktop-integration

- **Slug**: `rclone-desktop-integration`
- **Versão**: `0.1.0` (SemVer; documental, sem runtime)
- **Data**: 2026-11-28 (data planejada — nenhum lançamento executado)
- **Status**: planned
- **Natureza**: projeto de **especificação**. Este é um plano de release, não um atestado de entrega: nenhuma implementação, build, teste, lint, formatação, gate, deploy, issue, PR, check remoto ou publicação foi executado para produzi-lo. Todo estado remoto é **[NV]** e toda captura futura depende de observação real em `evidence.md`.

## Validação Pré-Release

| Gate / item | Situação observada | Referência |
|---|---|---|
| R1 — assessment | `[EV]` `Veredito: go`; contrato do endpoint carregado como risco, não como bloqueio | `.specify/assessments/rclone-desktop-integration/decision.md` |
| R3 — clarificações | `[EV]` três clarificações resolvidas (CL001 contrato/ADAPT, CL002 persistência `0o600`, CL003 Android/SAF), zero perguntas em aberto | `specs/001-rclone-desktop-integration/clarify.md` |
| Qualidade de requisitos | `[EV]` checklist com 26 itens `[x]`, 0 `[ ]` | `specs/001-rclone-desktop-integration/checklists/requirements.md` |
| Consistência spec → plan → tasks | `[EV]` ANL001–ANL012 verificados; resultado documental de consistência **com ressalvas**; quatro achados aceitos (F001–F004); `check_task_id_uniqueness.py` e `check_work_order_dag.py` com saída `PASS`, rc=0 | `analyze.md` linhas 62–69; `converge.md` C001 |
| R4 — validação de entrega | **Pendente**. `validate.md` está `planejado / pendente de execução`; nenhuma decisão R4 é inferida de R1, R3 ou das contagens documentais | `.specify/validations/rclone-desktop-integration/validate.md` linhas 6–9, 115 |
| Evidência | `[EV]` **1** item documental (pré-voo) e **16** itens `[NV]` (um por passo do roteiro); nenhuma captura preenchida por inferência | `.specify/validations/rclone-desktop-integration/evidence.md` linha 28 |
| R6 — `tasks-toissues` | **[NV]** não executado; T001–T039 ainda sem issues vinculadas, nenhum ID externo fabricado | `tasks.md` Nota R6; `analyze.md` Decisão de Prontidão |
| Regressão, gates e ambiente | **[NV]** não executados: RED inicial, `nextest`, `proptest`, Vitest, Playwright, `verify.sh`, supply-chain, instalação limpa, matriz SO/FUSE, instrumentação SAF e três execuções P1–P4 | `test-roadmap.md` passos 2–16 |

Nenhum resultado de execução, nenhum "green" remoto e nenhuma decisão R4 são reivindicados neste documento. Os `[EV]` acima são estritamente documentais; todo o restante permanece `[NV]` até captura observada.

## Mudanças (proposta)

Inventário dos artefatos escritos no ciclo de especificação — todos documentais, nenhum com código de produto executado:

- `.specify/assessments/rclone-desktop-integration/{intake,research,problem,concept,decision}.md` — cadeia de assess com `Veredito: go` (R1).
- `specs/001-rclone-desktop-integration/spec.md` — 4 histórias priorizadas (P1–P4), **22 requisitos funcionais FR-001–FR-022**, **8 critérios de sucesso SC-001–SC-008** e 9 casos de borda; 0 marcadores `NEEDS CLARIFICATION`.
- `specs/001-rclone-desktop-integration/clarify.md` — CL001 (contrato/ADAPT), CL002 (persistência `0o600`), CL003 (Android/SAF).
- `specs/001-rclone-desktop-integration/checklists/requirements.md` — 26 itens `[x]`.
- `specs/001-rclone-desktop-integration/plan.md` — Aroeira adaptada, 5 portas (`StatusSource`, `OverlayAdapter`, `RcClient`, `StateStore`, `AuthProvider`), 5 entidades de domínio e ADAPT de contrato.
- `specs/001-rclone-desktop-integration/tasks.md` — **39 tarefas T001–T039** em 7 fases, DAG acíclico (61 arestas, 0 ciclos, 0 duplicatas).
- `specs/001-rclone-desktop-integration/analyze.md` — ANL001–ANL012, F001–F004, consistência com ressalvas.
- `specs/001-rclone-desktop-integration/converge.md` — registro C001 de fechamento do ciclo; **append-only, nunca reescrito**.
- `docs/adr/{0001-stack-tecnologica,0002-persistencia-e-identidade,0003-status-bar-egui}.md` — stack MDMV, persistência/identidade e exceção egui confinada a `apps/status-bar/`.
- `.specify/validations/rclone-desktop-integration/{validate,test-roadmap,evidence}.md` — plano de validação, roteiro de 16 passos e tabela de capturas (1 `[EV]` + 16 `[NV]`).

### Rastreabilidade FR / SC → T001–T039

| Requisito | Tarefas | Requisito | Tarefas |
|---|---|---|---|
| FR-001 | T008, T009, T012, T018, T022, T035 | FR-012 | T010, T011, T012, T013, T027, T028, T030, T037, T039 |
| FR-002 | T006, T007, T014, T034 | FR-013 | T010, T011, T028 |
| FR-003 | T014, T017, T018, T019 | FR-014 | T009, T010, T011, T014, T016, T019, T020, T021, T022, T034 |
| FR-004 | T014, T017, T018, T019 | FR-015 | T009, T010, T011, T016, T020, T021, T022, T028, T034 |
| FR-005 | T020, T021, T022, T023, T024, T025, T026 | FR-016 | T016, T019 |
| FR-006 | T008, T009, T015, T019, T020, T021, T022, T023, T024, T025 | FR-017 | T016, T019 |
| FR-007 | T026 | FR-018 | T016, T019, T027, T029, T030, T031, T032 |
| FR-008 | T005, T008, T012, T013 | FR-019 | T014, T016, T017, T019 |
| FR-009 | T005, T012, T013 | FR-020 | T033, T034, T035, T036 |
| FR-010 | T027, T029, T030, T031, T032 | FR-021 | T033, T035, T036 |
| FR-011 | T012, T013, T027, T037 | FR-022 | T008, T009, T015, T019 |
| SC-001 | T014, T019 | SC-005 | T037, T039 |
| SC-002 | T020, T026, T033, T036 | SC-006 | T012, T013, T037, T039 |
| SC-003 | T020, T023, T024, T025, T026 | SC-007 | T008, T015, T019 |
| SC-004 | T005, T012, T013 | SC-008 | T038, T039 |

Inventário das tarefas por fase: Setup T001–T004; Foundational T005–T013; US1 (painel) T014–T019; US2 (overlays) T020–T026; US3 (remotes) T027–T032; US4 (Android/SAF) T033–T036; Polish T037–T039. Todos os 22 FRs e 8 SCs possuem cobertura em T001–T039; nenhum ID referenciado está fora dessa faixa.

## Riscos

| Risco | Impacto | Mitigação / estado |
|---|---|---|
| Contrato do endpoint `vfs/file-status` — issue #8779, resposta do @ncw pendente (`[NV]`) | Mudança de vocabulário quebraria apresentações acopladas a `paths`/`statuses` | ADAPT: dois adaptadores trocáveis por configuração externa à apresentação + modelo canônico estável + 20/20 casos nos dois formatos (SC-004); captura ainda `[NV]`. Risco carregado, não contrato final nem pré-condição. |
| FUSE/mount e confiabilidade dos eventos do VFS por kernel/distribuição | Estados ausentes ou `stale` em mount indisponível | `PathClassifier` + `degradation.rs` com `Unavailable`, observação antiga marcada e backoff limitado; matriz exata de versões do rclone/distribuições fica `[NV]` até execução (T016/T019). |
| Android SAF não representar estado VFS sem mount visível (`[NV]`) | Story P4 sem estado confiável | Spikes RED T033/T034 antes de T035; ponte `StatusBridge` sobre `StatusSource`; degradação explícita sem provedor (FR-021); instrumentação em emulador/dispositivo `[NV]`. |
| Licenças e supply-chain (egui/Tauri/Svelte, breaking changes) | Dependência fora da norma FOSS ou incompatibilidade | Versões fixadas, `cargo deny check`/`cargo audit`, egui confinado a `apps/status-bar/` (ADR 0003); execução do gate `[NV]`. |
| Segurança do RC (acesso equivale a shell) | Exposição de credenciais ou bind inseguro | Loopback obrigatório, autenticação quando exigida, recusa de bind não loopback sem auth antes de conectar, zero segredos em log/erro/repo (FR-011/FR-012, SC-006); matriz e varredura `[NV]`. |
| APIs de overlay fragmentadas (Finder Sync, shell Windows, Nemo/Nautilus/Dolphin) | Atraso ou falha de emblema em uma plataforma | Adaptador por SO atrás de `OverlayAdapter`, `capability.rs` com aviso ao usuário e contratos por gerenciador; 95/100 emblemas ainda `[NV]`. |
| Amplificação de consultas em diretório grande (≥ 10.000 entradas) e duplicação de estado operacional | p95 acima de 5 s ou divergência com o rclone | `BatchCoalescer` com limites; `Preference` exclui remotes/cache/uploads (ADR 0002); medições `[NV]`. |

Nenhum risco é tratado como resolvido por inferência documental; os quatro achados F001–F004 seguem aceitos no planejamento, com verificação futura `[NV]`.

## Rollback

1. Reverter **somente os artefatos documentais** desta entrega — `release.md` e, se a reversion for decidida pelo orquestrador, os artefatos de validação escritos na wave anterior (`validate.md`, `test-roadmap.md`, `evidence.md`) enquanto não mesclados.
2. **Nunca reescrever `converge.md`**: o registro é append-only; qualquer correção histórica é uma nova entrada que referencia a anterior, nunca apagamento, reordenação ou renumeruação.
3. **Nenhuma operação remota**: não criar/editar/rotular/vincular issues, PRs, checks, merge ou publicação; todo estado remoto é `[NV]` e depende de autorização e observação ao vivo.
4. Não alterar `spec.md`, `plan.md`, `tasks.md`, `analyze.md`, checklists, assessments, ADRs, gate scripts, CI ou segredos para desfazer este artefato.
5. Depois de mesclado, eventual revert é um novo commit decidido pelo orquestrador — nunca reescrita de histórico alheio (`[NV]`).

## Comunicação

- **Agora**: nenhum anúncio externo. Este `release.md` descreve um release planejado e não deve ser apresentado como entrega, deploy ou "green" remoto.
- **Quando executado**: somente após capturas reais em `evidence.md`, decisão R4 registrada em `validate.md` e atualização deste artefato de `planned` para `released` pelo orquestrador; comunicar no canal/PR da feature o que foi **observado**, com comandos, saídas e referências de evidência — nunca por inferência a partir de contagens documentais, do `Veredito: go` (R1) ou das três clarificações (R3).
- A comunicação deve declarar explicitamente o que permanece `[NV]` (contrato #8779, matriz FUSE, SAF instrumentado, overlays por SO, gates e registro R6), sem afirmar remote green e sem usar `released` antes da decisão R4.
- Toda operação de publicação, issue, PR ou check remoto depende de autorização e observação ao vivo; nenhuma é realizada ou dada como concluída por este documento.

## Antes de R7 virar `released`

Lista explícita do que ainda precisa acontecer — nenhum item abaixo foi executado nesta wave:

1. **Implementar T001–T039** nos paths ratificados (`libs/domain/`, `libs/infra/`, `apps/desktop/`, `apps/status-bar/`, `apps/android/provider/`, `tests/`, `scripts/ci/`), com marcadores `[x]` aplicados somente pelo orquestrador após evidência observada.
2. **Executar R6 (`tasks-toissues`)**: converter T001–T039 em issues rastreáveis após `analyze`, sem fabricar IDs externos nem `Closes #N`.
3. **Capturar EXPECT RED** (T005/T006/T008/T010/T014/T015/T016/T020/T021/T027/T028/T031/T033/T034) antes de qualquer GREEN; sem saída RED não há base para reivindicar execução.
4. **Concluir o ADAPT**: 20/20 casos nos dois formatos de contrato (SC-004) e acompanhar a resposta do @ncw na issue #8779 (`[NV]`), absorvendo mudanças apenas na camada de acesso.
5. **Rodar gates e segurança**: `./verify.sh` (fmt → clippy pedantic → `nextest` → Vitest → Playwright → varredura de segredos), `cargo deny`/`cargo audit`, matriz RC loopback/auth e zero segredos (SC-006).
6. **Validar plataformas e degradação**: matriz 4/4 plataformas e 3/3 gerenciadores Linux (SC-002), 95/100 emblemas (SC-003), FUSE/mount e backoff, spikes e instrumentação SAF com/sem provedor.
7. **Medir desempenho e instalação**: p95 ≤ 5 s, lote 10.000/200 visíveis com ≤ 4 consultas (SC-001/SC-007) e mediana ≤ 10 min em cinco instalações limpas por plataforma (SC-005).
8. **Regressão tripla**: três execuções consecutivas das stories P1–P4 sem regressão (SC-008), com as três saídas registradas.
9. **Preencher `evidence.md` e `validate.md`**: substituir os 16 itens `[NV]` por capturas observadas (comando, saída e referência) e emitir a decisão R4; nenhum item é marcado por inferência.
10. **Decisão do orquestrador**: somente com R4 resolvido por execução real e capturas observadas, atualizar o Status deste artefato de `planned` para `released`, registrar a data efetiva e então comunicar conforme a seção Comunicação.
11. **Autorização remota**: issues, PR, checks, merge e publicação acontecem apenas com autorização e observação ao vivo; nenhum deles é pré-condição assumida ou resultado dado como concluído.

## Notas

- Nenhum `git add`/`commit`/`push`, build, lint, teste, formatador, gate, deploy, issue, PR, check remoto ou publicação foi executado para produzir este documento; o único path escrito é este `release.md`.
- Nenhuma captura de tela, log de terminal, hash, contagem de teste, ID de issue/PR ou status de check remoto foi inventado; todo estado remoto permanece `[NV]`.

- **Status (2026-12-19, SWE)**: superseded pelo release train do produto (`v0.0.x-alpha`, R7 único). Documento preservado como registro histórico; a spec 003 mantém o único R7 por spec.
