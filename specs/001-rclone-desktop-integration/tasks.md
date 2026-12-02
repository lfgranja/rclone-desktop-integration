# Tasks: Integração desktop multiplataforma para rclone com overlays e painel de status

**Input**: documentos de `/specs/001-rclone-desktop-integration/` — `spec.md`, `clarify.md`, `plan.md` (seções Data Model, Contracts, Test Strategy), `checklists/requirements.md` e ADRs 0001–0003. `spec.md` permanece inalterado e tecnologicamente neutro.

**Prerequisites**: `plan.md` (escrito imediatamente antes deste arquivo) e `spec.md`. Não são pré-requisitos deste artefato `research.md`, `data-model.md`, `contracts/` ou `analyze.md`.

**Tests obrigatórios**: a afirmação de que testes são opcionais em `.specify/templates/tasks-template.md:12` está **revogada neste projeto** pelo princípio II da constituição (PBT) e pela stack §10 (TDD obrigatório). Cada user story tem tarefas de teste com ID `T###` próprio, incluindo `proptest` para invariantes, `tempfile` para I/O e casos de segurança symlink/path traversal. Tarefas **EXPECT RED** devem falhar antes da implementação correspondente; o green só é reivindicado na tarefa seguinte, com execução real na fase de implementação. Nenhum resultado é afirmado como observado nesta wave.

**Formato**: `[ID] [P?] [Story] Descrição com caminho exato de arquivo (FR/SC atendidos). Bloqueado por: T###`. Dependências ficam na **mesma linha** da tarefa para serem reconhecidas por `check_work_order_dag.py` (`Bloqueado por:` / `blocked_by:`). IDs T001–T039 são únicos, sem self-edge, aresta órfã ou ciclo; cada aresta aponta para ID definido e anterior. `[P]` = arquivos distintos e nenhuma dependência mútua entre as tarefas marcadas.

**ADAPT (contrato de status)**: o formato do fork `paths→statuses` (`local`, `upload`, `bytes`) **não é congelado como final**; é um dos dois adaptadores, ao lado da proposta upstream (`status`, `percentage`, `vfs/dir-status`), com risco carregado da resposta pendente em https://github.com/rclone/rclone/issues/8779 (`[NV]`). A escolha é por configuração externa à apresentação; nenhuma tarefa depende do desfecho upstream.

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: workspace Aroeira, governança Rust e scaffolding das superfícies, sem código de produto de negócio.

- [ ] T001 Criar workspace Aroeira e gates locais em `Cargo.toml`, `rust-toolchain.toml`, `rustfmt.toml` (`max_width = 100`), `clippy.toml` (`pedantic = deny`), `verify.sh` (fmt → clippy pedantic → `cargo nextest run` → Vitest → Playwright → varredura de segredos) e `scripts/ci/check_secrets.sh` (gate declarado, não executado nesta wave de planejamento; FR-012; SC-006).
- [ ] T002 [P] Inicializar crate de domínio puro em `libs/domain/Cargo.toml`, `libs/domain/src/lib.rs` e `libs/domain/src/error.rs` (`thiserror`, sem IO, sem framework; FR-001).
- [ ] T003 [P] Inicializar crate de adaptadores em `libs/infra/Cargo.toml`, `libs/infra/src/lib.rs` e `libs/infra/src/error.rs` (depende somente de `libs/domain`; FR-001).
- [ ] T004 [P] Inicializar GUI principal em `apps/desktop/package.json`, `apps/desktop/vite.config.ts`, `apps/desktop/svelte.config.js`, `apps/desktop/tsconfig.json`, `apps/desktop/vitest.config.ts`, `apps/desktop/playwright.config.ts`, `apps/desktop/src-tauri/Cargo.toml` e `apps/desktop/src-tauri/tauri.conf.json` (Svelte 5 Runes e Tauri v2; FR-003).

**Checkpoint**: estrutura e ferramentas declaradas; nenhuma história começa antes do checkpoint de Foundational.

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: modelo canônico, portas, classificação de path, persistência segura e adaptador RC com os dois contratos (ADAPT). **Nenhuma user story começa antes deste phase completar.**

### Tests (escritos primeiro)

- [ ] T005 [P] EXPECT RED — criar os 20 casos de conformidade e os dois payloads em `tests/contract/status_fork.json` (`paths`/`statuses`, `local`, `upload`, `bytes` — **ADAPT, não final**), `tests/contract/status_upstream.json` (`status`, `percentage`, `vfs/dir-status`) e `tests/contract/cases.json`; falha esperada porque nenhum adaptador existe ainda (FR-008, FR-009; SC-004). Bloqueado por: T001.
- [ ] T006 [P] EXPECT RED — criar `libs/domain/tests/path_status_proptest.rs` com propriedades de totalidade dos dez estados canônicos, `percentage` em `0..=100`, `stale` explícito e monotonicidade de `generation`; falha esperada por ausência do modelo (FR-002). Bloqueado por: T002.
- [ ] T008 [P] EXPECT RED — criar `libs/domain/tests/status_source_contract.rs` (toda apresentação passa pela porta, nenhum formato de contrato congelado) e `libs/domain/tests/batch_coalescer_proptest.rs` (uma consulta por 50 entradas visíveis, sem varredura por arquivo); falha esperada por ausência de portas/serviços (FR-001, FR-006, FR-008, FR-022; SC-007). Bloqueado por: T002.
- [ ] T010 [P] EXPECT RED — criar `tests/security/path_validator_proptest.rs` (traversal e symlink para fora do mount, com `tempfile` para montes simulados) e `tests/security/secure_file_permissions.rs` (`0o600`, criação atômica, sem `std::fs::write()` direto); falha esperada por ausência dos utilitários (FR-012..FR-015). Bloqueado por: T003.

### Implementation

- [ ] T007 Implementar as cinco entidades em `libs/domain/src/model/mod.rs`, `path_status.rs`, `remote_config.rs`, `overlay_decision.rs`, `preference.rs`, `auth_session.rs`, com invariantes do plano e nenhum segredo em `Debug`/`Display` de `AuthSession` (FR-002, FR-013, FR-015). Bloqueado por: T006.
- [ ] T009 Implementar portas em `libs/domain/src/ports/mod.rs`, `status_source.rs`, `overlay_adapter.rs`, `rc_client.rs`, `state_store.rs`, `auth_provider.rs` e serviços em `libs/domain/src/service/mod.rs`, `status_service.rs`, `path_classifier.rs`, `batch_coalescer.rs` (FR-001, FR-006, FR-014, FR-015, FR-022). Bloqueado por: T007, T008.
- [ ] T011 Implementar `PathValidator`, `SecureFileCreator` e `FileStateStore` em `libs/infra/src/storage/mod.rs`, `path_validator.rs`, `secure_file.rs`, `file_state_store.rs`, resolvendo symlinks, limitando I/O a mounts e gravando somente `Preference` de forma atômica com `0o600`, sem duplicar remotes/cache/uploads (FR-012..FR-015). Bloqueado por: T007, T010.
- [ ] T012 Implementar `HttpRcClient`, autenticação e os dois adaptadores de contrato em `libs/infra/src/rc/mod.rs`, `client.rs`, `auth.rs`, `config.rs`, `contract/mod.rs`, `contract/fork.rs`, `contract/upstream.rs`, com bind loopback obrigatório, recusa de bind não loopback sem auth e seleção ADAPT por configuração externa à apresentação (FR-001, FR-008, FR-009, FR-011, FR-012; SC-004, SC-006). Bloqueado por: T005, T009, T011.
- [ ] T013 [P] Implementar `tests/contract/run_conformance.rs` (20/20 casos nos dois contratos, sem diferença observável, nenhum congelado), `libs/infra/src/logging/redaction.rs` e `tests/security/secret_redaction.rs` (zero segredos em log/erro) (FR-009, FR-012; SC-004, SC-006). Bloqueado por: T005, T012.

**Checkpoint**: Foundation pronto — as quatro stories podem começar; nenhuma depende de overlay, remote, Android ou issue externa para ser testada isoladamente.

---

## Phase 3: User Story 1 — Estado por arquivo no painel (Priority: P1) 🎯 MVP

**Goal**: painel (e painel de diagnóstico) mostrando o estado canônico por arquivo em até 5 s (p95), sem bloquear a interação e com degradação segura.

**Independent Test**: fonte `StatusSource` controlada muda o estado de um arquivo; o painel reflete o novo estado em ≤ 5 s com a interface responsiva, sem overlay, remote adicional ou dispositivo móvel.

### Tests (escritos primeiro)

- [ ] T014 [P] [US1] EXPECT RED — criar `apps/desktop/src/lib/components/tests/status_panel.spec.ts` (40% em upload, pendente sem percentual, "indisponível" com nova tentativa), `tests/integration/status_panel_flow.rs` e `tests/performance/latency_p95.rs` (100 arquivos, ≥ 3 repetições); falha esperada antes dos commands/UI (FR-003, FR-004, FR-019; SC-001). Bloqueado por: T009.
- [ ] T015 [P] [US1] EXPECT RED — criar `tests/performance/batch_10k_proptest.rs` com `proptest!` gerando 10.000 entradas e 200 visíveis, exigindo no máximo quatro consultas agrupadas, nenhuma por arquivo e p95 ≤ 5 s; falha esperada antes da integração do coalescer (FR-006, FR-022; SC-007). Bloqueado por: T009.
- [ ] T016 [P] [US1] EXPECT RED — criar `tests/integration/degradation_flow.rs` e `tests/performance/retry_backoff.rs` para mount ausente, reset de cache, falha/não resposta e backoff exponencial limitado, usando `tempfile` para montes simulados e cobrindo symlink/path traversal (fora do mount ⇒ `Unmanaged`, sem consulta); falha esperada antes do serviço de degradação (FR-014..FR-019). Bloqueado por: T009.

### Implementation

- [ ] T017 [US1] Implementar commands assíncronos de status em `apps/desktop/src-tauri/src/commands/status.rs` e `apps/desktop/src-tauri/src/commands/mod.rs`, sem chamada síncrona à origem no caminho de interação (FR-004, FR-019). Bloqueado por: T014.
- [ ] T018 [US1] Implementar painel Svelte 5 Runes em `apps/desktop/src/lib/components/StatusBar.svelte`, `StatusTile.svelte`, `apps/desktop/src/lib/stores/status.svelte.ts`, `apps/desktop/src/lib/api/tauri.ts`, `apps/desktop/src/App.svelte` e o painel de diagnóstico egui em `apps/status-bar/Cargo.toml`, `apps/status-bar/src/main.rs`, `apps/status-bar/src/ui.rs`, ambos consumindo `StatusSource` por porta (ADR 0003; FR-001, FR-003, FR-004). Bloqueado por: T017.
- [ ] T019 [US1] Implementar `libs/domain/src/service/degradation.rs`, integrar coalescência e estados transitórios em `apps/desktop/src-tauri/src/commands/status.rs` e validar responsividade em `apps/desktop/tests/e2e/status_panel.spec.ts` (FR-004, FR-006, FR-014, FR-016..FR-019, FR-022; SC-001, SC-007). Bloqueado por: T015, T016, T018.

**Checkpoint**: US1 funcional e testável isoladamente; MVP entregável sem US2/US3/US4.

---

## Phase 4: User Story 2 — Overlays no gerenciador de arquivos (Priority: P2)

**Goal**: mesmo estado canônico do painel nos ícones do Windows Explorer, Finder, Nemo, Nautilus e Dolphin, com atualização incremental e degradação explícita quando não há mecanismo disponível.

**Independent Test**: instalar apenas a integração de um gerenciador, colocar arquivo em upload e conferir emblema/percentual em ≤ 5 s sem abrir o painel e sem consulta por arquivo da pasta.

### Tests (escritos primeiro)

- [ ] T020 [P] [US2] EXPECT RED — criar `tests/contract/overlay_windows_explorer.rs`, `overlay_finder.rs`, `overlay_nemo.rs`, `overlay_nautilus.rs`, `overlay_dolphin.rs` com 100 cenários por plataforma, convergência ≤ 5 s e zero emblema para path fora do mount; falha esperada antes do serviço/adaptadores (FR-005, FR-006, FR-014, FR-015; SC-002, SC-003). Bloqueado por: T009.
- [ ] T021 [P] [US2] EXPECT RED — criar `libs/domain/tests/overlay_decision_proptest.rs` (invariantes de `source_generation`: decisões idempotentes por geração igual, nenhuma decisão para `Unmanaged`, emblema sempre derivado de `PathStatus`) e `tests/security/overlay_symlink_traversal.rs` (symlink para fora do mount e path traversal com `tempfile`, sem emblema e sem consulta); falha esperada antes do serviço de decisão (FR-005, FR-006, FR-014, FR-015). Bloqueado por: T009, T011.

### Implementation

- [ ] T022 [US2] Implementar `libs/domain/src/service/overlay_decision.rs`, derivando `OverlayDecision` somente de `PathStatus` e usando `source_generation` para atualizar apenas entradas mudadas (FR-001, FR-005, FR-006, FR-014, FR-015). Bloqueado por: T020, T021.
- [ ] T023 [P] [US2] Implementar adaptador do Windows shell em `libs/infra/src/overlays/mod.rs` e `libs/infra/src/overlays/windows_shell.rs` (FR-005, FR-006). Bloqueado por: T022.
- [ ] T024 [P] [US2] Implementar adaptador do Finder Sync em `libs/infra/src/overlays/macos_finder.rs` (FR-005, FR-006). Bloqueado por: T022.
- [ ] T025 [P] [US2] Implementar adaptadores Linux em `libs/infra/src/overlays/linux/mod.rs`, `nemo.rs`, `nautilus.rs`, `dolphin.rs` (FR-005, FR-006). Bloqueado por: T022.
- [ ] T026 [US2] Implementar detecção de capacidade e aviso em `libs/infra/src/overlays/capability.rs`, `apps/desktop/src/lib/components/OverlayNotice.svelte` e `apps/desktop/tests/e2e/overlay_unavailable.spec.ts`; sem gerenciador instalado, nenhuma integração é instalada e painel/gestão continuam (FR-007; SC-002, SC-003). Bloqueado por: T023, T024, T025.

**Checkpoint**: US1 e US2 funcionam independentemente; overlays não consultam a origem por conta própria.

---

## Phase 5: User Story 3 — Gestão de remotes e conexão (Priority: P3)

**Goal**: listar, adicionar, editar, remover, conectar e desconectar remotes pela GUI, sem expor credenciais e refletindo o resultado no painel em ≤ 5 s.

**Independent Test**: instalação limpa, cadastro apenas pela interface, desconexão e reconexão; painel passa a "desconectado" e volta a exibir estados atualizados, sem overlays ou Android.

### Tests (escritos primeiro)

- [ ] T027 [P] [US3] EXPECT RED — criar `tests/integration/remote_management_flow.rs` e `apps/desktop/src/lib/components/tests/remote_manager.spec.ts` cobrindo CRUD/conexão, credencial inválida sem vazamento e recusa de bind inseguro; falha esperada antes do serviço/UI (FR-010..FR-012, FR-018). Bloqueado por: T011, T012.
- [ ] T028 [P] [US3] EXPECT RED — criar `libs/domain/tests/remote_preference_proptest.rs` (`proptest!` com `tempfile`: preferências arbitrárias são gravadas e relidas de forma estável, nunca contêm remotes/cache/uploads) e `tests/security/remote_secret_permissions.rs` (`0o600`, symlink/path traversal no caminho do arquivo de preferências e nenhum segredo em erro); falha esperada antes da integração com `StateStore` (FR-012, FR-013, FR-015). Bloqueado por: T011.
- [ ] T031 [US3] EXPECT RED — criar `tests/integration/reconnect_flow.rs` e `apps/desktop/tests/e2e/remote_lifecycle.spec.ts` para desconexão → "desconectado" sem reaproveitar estado antigo → reconexão em ≤ 5 s; falha esperada antes da integração do ciclo de vida (FR-010, FR-018). Bloqueado por: T019, T029.

### Implementation

- [ ] T029 [US3] Implementar `libs/domain/src/service/remote_service.rs` usando `RcClient` como única origem, sem persistir estado operacional (FR-010, FR-018). Bloqueado por: T009, T027, T028.
- [ ] T030 [US3] Implementar commands em `apps/desktop/src-tauri/src/commands/remotes.rs`, `apps/desktop/src-tauri/src/commands/mod.rs` e UI em `apps/desktop/src/lib/components/RemoteManager.svelte`, `apps/desktop/src/lib/stores/remotes.svelte.ts`, com erros sanitizados e nenhum segredo exibido (FR-010, FR-012, FR-018). Bloqueado por: T029.
- [ ] T032 [US3] Integrar ciclo de vida em `libs/domain/src/service/status_service.rs` e `apps/desktop/src-tauri/src/commands/remotes.rs`, invalidando estados anteriores na desconexão e atualizando o painel após reconexão (FR-010, FR-018). Bloqueado por: T031.

**Checkpoint**: US1–US3 funcionalmente independentes; gestão de remotes não depende de overlays nem Android.

---

## Phase 6: User Story 4 — Documentos e estado no Android (Priority: P4)

**Goal**: navegar e abrir arquivos em cache pelo seletor de documentos do sistema, mostrando o mesmo estado do painel, sem mount nativo, root ou permissões elevadas.

**Independent Test**: em emulador/dispositivo, abrir o seletor, navegar até remote configurado, ver estado/percentual de arquivo em upload e abrir arquivo em cache sem rede; sem depender das stories anteriores além da fonte de estado.

### Tests (escritos primeiro)

- [ ] T033 [P] [US4] EXPECT RED — criar `apps/android/provider/src/test/kotlin/io/mmdv/rclone/RcloneDocumentsProviderTest.kt`, `apps/android/provider/src/test/kotlin/io/mmdv/rclone/NoProviderFallbackTest.kt` e `tests/contract/android_documents_provider.json` para validar o spike de representação do estado VFS no SAF e a degradação sem provedor compatível (CL003); falha esperada sem provedor (FR-020, FR-021; SC-002). Bloqueado por: T009.
- [ ] T034 [P] [US4] EXPECT RED — criar `libs/domain/tests/android_status_mapping_proptest.rs` (`proptest!` dos dez estados canônicos e `percentage` em `0..=100` mapeados para colunas SAF, sem perda observável) e `tests/security/android_document_uri_traversal.rs` (URI/documentId traversals e symlinks com `tempfile` simulando raízes do provedor, sem acesso fora do mount); falha esperada antes da ponte/provedor (FR-002, FR-014, FR-015, FR-020). Bloqueado por: T009, T011.

### Implementation

- [ ] T035 [US4] Implementar provedor e ponte em `apps/android/provider/src/main/kotlin/io/mmdv/rclone/RcloneDocumentsProvider.kt`, `StatusBridge.kt`, `apps/android/provider/src/main/AndroidManifest.xml`, `apps/android/provider/src/main/res/xml/document_provider.xml`, `libs/infra/src/android/status_bridge.rs` e `apps/desktop/src-tauri/src/android/status_bridge.rs`, consumindo `StatusSource` via porta (FR-001, FR-020). Bloqueado por: T012, T033, T034.
- [ ] T036 [US4] Implementar detecção e aviso em `apps/android/provider/src/main/kotlin/io/mmdv/rclone/ProviderAvailability.kt`, `apps/android/provider/src/main/res/values/strings.xml` e `apps/android/provider/src/androidTest/kotlin/io/mmdv/rclone/NoProviderFallbackInstrumentedTest.kt`, sem elevação de privilégio nem montagem nativa (FR-020, FR-021). Bloqueado por: T035.

**Checkpoint**: quatro plataformas com testes independentes; cobertura alvo 4/4 plataformas e 3/3 gerenciadores Linux (SC-002).

---

## Phase 7: Polish & Cross-Cutting Concerns

**Purpose**: matriz de segurança, tempo de instalação, regressão repetida e fechamento de gates/evidência.

- [ ] T037 [P] Implementar `tests/security/rc_bind_auth_matrix.rs` (100% loopback, auth quando necessário, recusa de bind inseguro) e `scripts/ci/clean_install_benchmark.sh` (mediana ≤ 10 min, ≥ 90% sem intervenção), integrados à varredura de segredos em `scripts/ci/check_secrets.sh` (FR-011, FR-012; SC-005, SC-006). Bloqueado por: T012, T013, T030, T036.
- [ ] T038 [P] Implementar `scripts/ci/regression_runs.sh` e `tests/integration/regression_suite.rs` executando os fluxos P1–P4 em três execuções consecutivas após cada entrega, sem regressão funcional (SC-008). Bloqueado por: T019, T026, T032, T036.
- [ ] T039 Completar `README.md` (instalação, limitações de overlay/Android e seleção ADAPT de contrato), atualizar `verify.sh` com a ordem fmt → clippy pedantic → `nextest` → Vitest → Playwright → segredos e registrar evidência observada em `.specify/validations/rclone-desktop-integration/evidence.md` pelo orquestrador, sem afirmar green remoto (todos os FRs/SCs). Bloqueado por: T013, T037, T038.
- [ ] T040 [US1] Adicionar gerenciador de paths monitorados em `apps/desktop/src/lib/components/PathManager.svelte`, `apps/desktop/src/lib/paths.ts`, `apps/desktop/src/lib/stores/status.svelte.ts` e `apps/desktop/src/App.svelte`: lista editável persistida em `?paths=`, consulta apenas os paths atuais, sem descoberta automática, sem escrita no rclone e sem quebrar 320 px (FR-003, FR-013, FR-014). Bloqueado por: T018.

**Checkpoint**: feature pronta para `analyze` (read-only) e, depois da portaria R6, para `implement`.

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: T001 sem bloqueio; T002, T003 e T004 podem começar em paralelo após T001.
- **Foundational (Phase 2)**: T005/T006/T008/T010 (RED) dependem apenas do Setup; T007, T009, T011, T012 e T013 fecham a base, incluindo a suíte ADAPT de 20 casos nos dois contratos. Nenhuma story começa antes deste checkpoint.
- **User Stories (Phases 3–6)**: cada story consome a base e pode ser executada em paralelo se houver equipe; a ordem P1 → P2 → P3 → P4 é a entrega incremental, não dependência entre stories. US3 depende apenas do painel (T019) para o teste de desconexão; não depende de overlays ou Android. US4 depende da base e da ponte RC, não das stories de desktop.
- **Polish (Phase 7)**: T037 e T039 dependem do fechamento das histórias que instrumentam; T039 depende de toda a evidência.

### User Story Dependencies

- **US1 (P1)**: começa após Foundational; sem dependência de outras stories.
- **US2 (P2)**: começa após Foundational; usa o mesmo `PathStatus`, sem consulta própria.
- **US3 (P3)**: começa após Foundational; usa `RcClient`/`StateStore`, sem overlay nem Android.
- **US4 (P4)**: começa após Foundational; spike RED precede o provedor e o fallback precede o aviso.
- Dentro de cada story: testes `EXPECT RED` antes da implementação; modelo/serviço antes de commands/UI; integração por último.

### Parallel Opportunities

- Após T001: T002, T003 e T004 em paralelo.
- Na base: T005, T006, T008 e T010 em paralelo; depois de T009 e T011, T012 e T013 avançam.
- Após o checkpoint de Foundational: T014/T015/T016/T020/T021/T027/T028/T033/T034 podem correr em paralelo (arquivos distintos).
- Após T022: T023, T024 e T025 em paralelo.
- No Polish: T037 e T038 em paralelo; T039 por último.

### Expected Topological Order

Ordem canônica do gate (bloqueador antes do dependente; desempate por sufixo numérico) — nenhuma aresta aponta para frente:

`T001 → T002 → T003 → T004 → T005 → T006 → T007 → T008 → T009 → T010 → T011 → T012 → T013 → T014 → T015 → T016 → T017 → T018 → T019 → T020 → T021 → T022 → T023 → T024 → T025 → T026 → T027 → T028 → T029 → T030 → T031 → T032 → T033 → T034 → T035 → T036 → T037 → T038 → T039`

A ordem serial acima é uma linearização válida; tarefas marcadas `[P]` podem ser executadas em paralelo assim que seus bloqueadores terminam.

### Implementation Strategy

1. Setup + Foundational → base pronta, incluindo suíte ADAPT nos dois contratos.
2. US1 → validar painel isolado (MVP) → parar e conferir SC-001/SC-007.
3. US2 → validar overlays por plataforma → SC-002/SC-003.
4. US3 → validar ciclo de vida de remotes e segurança → FR-010/FR-018/SC-006.
5. US4 → validar SAF e fallback → SC-002.
6. Polish → SC-005/SC-008 e gates → `analyze` → R6 → `implement`.

---

## Coverage: FR / SC → Tasks

| Requisito | Tarefas |
|---|---|
| FR-001 | T008, T009, T012, T018, T022, T035 |
| FR-002 | T006, T007, T014, T034 |
| FR-003 | T014, T017, T018, T019 |
| FR-004 | T014, T017, T018, T019 |
| FR-005 | T020, T021, T022, T023, T024, T025, T026 |
| FR-006 | T008, T009, T015, T019, T020, T021, T022, T023, T024, T025 |
| FR-007 | T026 |
| FR-008 | T005, T008, T012, T013 |
| FR-009 | T005, T012, T013 |
| FR-010 | T027, T029, T030, T031, T032 |
| FR-011 | T012, T013, T027, T037 |
| FR-012 | T010, T011, T012, T013, T027, T028, T030, T037, T039 |
| FR-013 | T010, T011, T028 |
| FR-014 | T009, T010, T011, T014, T016, T019, T020, T021, T022, T034 |
| FR-015 | T009, T010, T011, T016, T020, T021, T022, T028, T034 |
| FR-016 | T016, T019 |
| FR-017 | T016, T019 |
| FR-018 | T016, T019, T027, T029, T030, T031, T032 |
| FR-019 | T014, T016, T017, T019 |
| FR-020 | T033, T034, T035, T036 |
| FR-021 | T033, T035, T036 |
| FR-022 | T008, T009, T015, T019 |
| SC-001 | T014, T019 |
| SC-002 | T020, T026, T033, T036 |
| SC-003 | T020, T023, T024, T025, T026 |
| SC-004 | T005, T012, T013 |
| SC-005 | T037, T039 |
| SC-006 | T012, T013, T037, T039 |
| SC-007 | T008, T015, T019 |
| SC-008 | T038, T039 |

Todos os 22 FRs e 8 SCs de `spec.md` aparecem na matriz; nenhum ID referenciado na matriz ou nas dependências está fora de T001–T039.

### Ownership explícita de testes por user story

| Story | Tarefas de teste (ID próprio) | Técnicas |
|---|---|---|
| US1 (P1) | T014, T015, T016 | Vitest/integração/p95 (T014); `proptest` de lotes (T015); `tempfile` + symlink/path traversal (T016) |
| US2 (P2) | T020, T021 | contratos dos cinco gerenciadores (T020); `proptest` de geração/emblema + symlink/path traversal com `tempfile` (T021) |
| US3 (P3) | T027, T028, T031 | CRUD/credenciais (T027); `proptest` de preferências + `tempfile` + permissões/traversal (T028); reconexão (T031) |
| US4 (P4) | T033, T034 | spike SAF/fallback (T033); `proptest` de mapeamento SAF + URI/symlink/traversal com `tempfile` (T034) |

Foundational: T005 (ADAPT, 20 casos nos dois contratos), T006/T008 (proptest), T010 (symlink/traversal/permissões com `tempfile`) e T013 (redação de segredos).

---

## Nota R6 (tasks-toissues)

Conforme a constituição v1.2.0 (portaria R6), cada `T001`–`T040` deve ser convertido em issue rastreável **após** `11 analyze` (read-only) e **antes** de `12 implement`, via `/speckit.github.taskstoissues` ou `sync_tasks_to_forgejo_issues.py` com mapping registrado no PR. Essa conversão **não acontece neste artefato**: nenhuma issue é criada, rotulada, vinculada ou fechada, nenhum `Closes #N` é fabricado e nenhuma tarefa depende de issue externa.

## Notes

- Marcadores `[X]` são aplicados somente pelo orquestrador após evidência observada; nenhuma tarefa é marcada como concluída nesta wave.
- `[P]` implica arquivos distintos e ausência de dependência mútua; dependências são explícitas na própria linha da tarefa.
- Use `plan.md` como fonte de modelos, portas, segurança, ADAPT e alvos de desempenho; `spec.md` continua inalterado, tecnologicamente neutro e é a autoridade dos comportamentos observáveis.
- Nenhum gate, build, teste, lint, formatação, `git add/commit/push`, ADR ou issue foi executado ou alterado ao escrever `plan.md` e `tasks.md`.
