# Análise de Consistência: Integração desktop multiplataforma para rclone com overlays e painel de status

**Branch**: `001-rclone-desktop-integration` | **Data**: 2026-11-28 | **Spec**: [spec.md](spec.md)

**Input**: Artefatos do ciclo SDD (`spec.md`, `plan.md`, `tasks.md`, checklists e artefatos relacionados)

**Objetivo**: Registrar a verificação de consistência pré-implementação entre especificação, plano e tarefas antes de iniciar a implementação.

## Escopo da Análise

- **Spec revisada**: `specs/001-rclone-desktop-integration/spec.md` (22 FRs, 8 SCs, 4 user stories, 9 edge cases; 0 marcadores `NEEDS CLARIFICATION`)
- **Plan revisado**: `specs/001-rclone-desktop-integration/plan.md` (ADAPT de contrato, 5 portas, 5 entidades, 4 plataformas, 39 tarefas)
- **Tasks revisadas**: `specs/001-rclone-desktop-integration/tasks.md` (T001–T039, 7 phases, matriz FR/SC)
- **Checklists revisados**: `specs/001-rclone-desktop-integration/checklists/requirements.md` (26 itens `[x]`, 0 `[ ]`)
- **Artefatos adicionais**: `clarify.md` (CL001–CL003); `.specify/assessments/rclone-desktop-integration/{decision.md,concept.md,research.md}`; `docs/adr/0001-stack-tecnologica.md`, `0002-persistencia-e-identidade.md`, `0003-status-bar-egui.md`; templates `.specify/templates/{analyze-template.md,converge-template.md}`.

## Verificações de Consistência

### Spec → Plan

- [x] ANL001 Requisitos funcionais da spec estão refletidos no plano técnico — FR-001 a FR-022 aparecem nas seções Components, Data Model, Contracts, Security e Performance do plano; a seção Scale/Scope registra explicitamente 22 FRs.
- [x] ANL002 Critérios de sucesso e restrições da spec têm estratégia de verificação no plano — SC-001 a SC-008 têm medição definida em Performance Goals, Test Strategy e scripts `scripts/ci/` (latência p95, matriz 4/4 e 3/3, 95/100 emblemas, 20/20 casos, mediana ≤ 10 min, zero segredos, quatro consultas agrupadas, três execuções de regressão).
- [x] ANL003 Premissas, dependências e riscos da spec estão tratados ou explicitamente aceitos — premissas de stack/persistência/acesso RC remetem às ADRs 0001–0003; a tabela Risks do plano registra o contrato pendente como ADAPT, FUSE/VFS, SAF Android, APIs de overlay, supply-chain, amplificação de consultas e duplicação de estado, com mitigação ou aceite explícito.
- [x] ANL004 Entidades/contratos citados na spec aparecem no desenho do plano — estado de arquivo → `PathStatus`, remote → `RemoteConfig`, ponto de montagem → `mount_id`/`mount_path` com disponibilidade tratada pela degradação, apresentação de overlay → `OverlayDecision`, preferência local → `Preference`; as cinco portas e o contrato de erro comum estão em Contracts.

### Plan → Tasks

- [x] ANL005 Cada entrega relevante do plano possui tarefas correspondentes — Setup T001–T004; Foundational T005–T013; US1 T014–T019; US2 T020–T026; US3 T027–T032; US4 T033–T036; Polish T037–T039. Modelo, portas, adaptadores, segurança, suíte ADAPT, evidência e README têm tarefas dedicadas.
- [x] ANL006 Dependências e ordem de execução das tarefas são coerentes com o plano — fases e `Bloqueado por:` das tarefas seguem a ordem canônica T001→T039; testes `EXPECT RED` precedem a implementação em cada story; nenhuma story depende de overlay, remote ou Android alheios.
- [x] ANL007 Tarefas de teste/verificação cobrem os critérios exigidos pelo plano/spec — matriz "Coverage: FR / SC → Tasks" mapeia todos os 22 FRs e 8 SCs; ownership de testes por story (T014/T015/T016, T020/T021, T027/T028/T031, T033/T034) e Foundational T005/T006/T008/T010/T013 cobrem proptest, contrato, integração, segurança e desempenho.
- [x] ANL008 Caminhos de arquivos/componentes nas tarefas correspondem à estrutura planejada — os caminhos exatos de `libs/domain/`, `libs/infra/`, `apps/desktop/`, `apps/status-bar/`, `apps/android/provider/`, `tests/` e `scripts/ci/` nas tarefas coincidem com a árvore "Project Structure" e com os arquivos citados em Data Model e Contracts (ressalva documental F004).

### Spec → Tasks (cobertura ponta a ponta)

- [x] ANL009 Cada requisito funcional prioritário possui cobertura rastreável em tarefas — a matriz de cobertura lista T### para FR-001..FR-022 e declara que nenhum ID referenciado está fora de T001–T039; as quatro stories priorizadas (P1–P4) têm tarefas de teste e implementação próprias.
- [x] ANL010 Cenários de aceitação críticos possuem verificação explícita — T014 cobre 40% em upload, pendente sem percentual e "indisponível" com nova tentativa; T020/T026 cobrem convergência de emblema e ausência de gerenciador; T027/T031/T032 cobrem CRUD, credencial inválida sem vazamento e desconexão/reconexão; T033/T035/T036 cobrem SAF, cache offline e ausência de provedor; T005/T012/T013 cobrem os dois contratos (SC-004).
- [x] ANL011 Casos de borda relevantes não ficaram sem dono/tarefa — mount ausente (T016/T019), RC não autorizado (T012/T027/T037), path fora do mount (T010/T016/T021), symlink (T010/T016/T021), reset de cache (T016/T019), conta desconectada (T031/T032), Android sem provedor (T033/T036), diretório ≥ 10.000 entradas (T015) e mudança de contrato (T005/T013) têm tarefas nomeadas.
- [x] ANL012 Itens fora de escopo não foram introduzidos silenciosamente nas tarefas — egui permanece confinado a `apps/status-bar/` (T018), RC Loopback/autenticado com recusa de bind inseguro (T012/T037), nenhuma reimplementação de rclone/cache/RC, nenhum Postgres/SQLite/Zitadel, nenhum merge do PR #26, nenhum event streaming #9036, nenhum mount nativo/root no Android (T035/T036) e nenhum segredo em claro.

## Achados

| ID | Severidade | Artefato(s) | Descrição | Ação/Recomendação | Status |
|----|------------|-------------|-----------|-------------------|--------|
| F001 | MEDIUM | spec, plan, tasks | Contrato do endpoint `vfs/file-status` (`vfs/dir-status`, `status`, `percentage`) ainda pendente da resposta do @ncw na issue #8779 (`[NV]`); o formato do fork `paths`/`statuses` não é contrato final. | Manter os dois adaptadores trocáveis por configuração externa à apresentação (FR-008/FR-009) e a suíte de 20/20 casos nos dois formatos (SC-004); registrar a resposta upstream quando chegar e absorvê-la apenas na camada de acesso, sem alterar domínio, painel, overlays ou SAF. | aceito (risco carregado, ADAPT) |
| F002 | MEDIUM | plan, tasks | Confiabilidade de FUSE/mount e dos eventos do VFS varia por kernel/SO; estados podem ficar ausentes ou `stale` em mount indisponível. | Manter `PathClassifier` + `degradation.rs` com `Unavailable`, marcação de observação antiga e backoff exponencial limitado; definir a matriz de versões do rclone e distribuições Linux na implementação e validá-la pela suíte de contrato (T016/T019). | aceito (risco carregado, mitigado) |
| F003 | MEDIUM | spec, plan, tasks | Capacidade do provedor de documentos do Android (SAF) de representar estado de cache/upload sem mount visível é `[NV]`; risco de a story P4 ficar sem estado confiável. | Executar os spikes RED T033/T034 antes de T035, manter a ponte `StatusBridge` sobre `StatusSource` e a degradação explícita sem provedor compatível (FR-021). | aceito (risco carregado, mitigado) |
| F004 | LOW | plan, tasks | Alguns arquivos de teste enumerados em `tasks.md` (por exemplo `libs/domain/tests/overlay_decision_proptest.rs`, `remote_preference_proptest.rs`, `android_status_mapping_proptest.rs` e testes de segurança por story) não aparecem literalmente na árvore "Project Structure" do plano, embora a estratégia de testes por story os descreva e estejam nos diretórios planejados. | Opcional: listar esses arquivos na árvore do plano em wave futura; não bloqueia a implementação porque diretórios, técnicas e donos já estão definidos em Test Strategy e na ownership de testes. | aceito (documental, não bloqueante) |

## Decisão de Prontidão

- **Resultado**: APROVADO COM RESSALVAS
- **Justificativa**: Consistência verificada nas três direções (spec → plan, plan → tasks, spec → tasks): os 22 FRs e 8 SCs têm estratégia no plano e cobertura na matriz de tarefas; as 39 tarefas formam um DAG acíclico com 61 arestas e nenhuma duplicata de ID; nenhuma inconsistência real foi encontrada. Os riscos carregados — contrato do endpoint pendente (`[NV]`), FUSE/VFS e SAF Android — estão explicitamente aceitos e mitigados por adaptadores trocáveis, degradação segura e testes, sem introduzir pré-condição de início.
- **Ressalvas/Aceites**: F001, F002, F003, F004.
- **Ações antes de implementar**:
  1. Executar a portaria R6 (`tasks-toissues`), convertendo T001–T039 em issues rastreáveis sem fabricar IDs externos, conforme a "Nota R6" de `tasks.md` e a constituição v1.2.0.
  2. Acompanhar a resposta do @ncw na issue #8779; ao chegar, absorver a mudança na camada de acesso (adaptadores), sem tocar em domínio, painel, overlays ou SAF.
  3. Na implementação, definir a matriz de versões do rclone/distribuições e executar os spikes SAF RED (T033/T034) antes de T035, registrando evidência observada em `.specify/validations/rclone-desktop-integration/evidence.md`.
  4. Nenhuma alteração em `spec.md`, `plan.md`, `tasks.md` ou `checklists/requirements.md` é necessária para esta wave.

## Evidência e Notas

- `[EV]` `check_task_id_uniqueness.py --root <alvo> --baseline <baseline vazio>` → `PASS (tasks_files=1 duplicates=0 baselined=0)`, rc=0.
- `[EV]` `check_work_order_dag.py --root <alvo> <tasks.md abs>` → `PASS (files=1 tasks=39 edges=61 cycles=0)`, rc=0.
- `[EV]` `spec.md`: 22 FRs (FR-001–FR-022), 8 SCs (SC-001–SC-008), 4 user stories, 9 edge cases e 0 marcadores `NEEDS CLARIFICATION`.
- `[EV]` `clarify.md`: 3 clarificações resolvidas (CL001 contrato/ADAPT, CL002 persistência, CL003 Android/SAF), 0 perguntas em aberto — portaria R3 atendida.
- `[EV]` `checklists/requirements.md`: 26 itens `[x]`, 0 itens `[ ]`.
- `[EV]` `.specify/assessments/rclone-desktop-integration/decision.md`: `Veredito: go` (gate R1).
- `[NV]` Contrato final de `vfs/file-status` pendente da resposta do @ncw em https://github.com/rclone/rclone/issues/8779; tratado como ADAPT em `plan.md` e `tasks.md`, não como contrato final.
- `[EV]` Leitura local integral de `spec.md`, `plan.md`, `tasks.md`, `clarify.md`, `checklists/requirements.md`, assessments `decision.md`/`concept.md`/`research.md`, ADRs `0001`–`0003` e dos templates `analyze-template.md`/`converge-template.md`.
- Nota: nenhum gate, build, lint, teste, formatação, `git add/commit/push`, ADR, issue ou código-fonte foi executado ou alterado nesta wave; `analyze.md` e `converge.md` são os únicos arquivos escritos.
