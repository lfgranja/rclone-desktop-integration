# Tasks: VFS Observatory — design system e app shell

**Input**: `specs/002-design-system/{spec.md,clarify.md,plan.md}`, `checklists/requirements.md` e assessments `.specify/assessments/design-system/{decision.md,concept.md,research.md}`.

**Prerequisites**: `plan.md` e `spec.md` (escritos antes deste arquivo). Não são pré-requisitos desta wave `research.md`, `data-model.md` ou `contracts/` no diretório da feature.

**Tests obrigatórios**: a constituição II/stack §10 e a direção da feature tornam testes obrigatórios. Cada história começa com tarefa `EXPECT RED` com ID próprio; o green só pode ser reivindicado na implementação seguinte, com execução real. Nenhum resultado de teste é afirmado nesta wave documental.

**Formato**: `[ID] [P?] [Story] Descrição com caminho exato (FR/SC). Bloqueado por: T###`. Dependências ficam na mesma linha para `check_work_order_dag.py` reconhecer `Bloqueado por:`. IDs T001–T020 são únicos; cada aresta aponta para ID anterior; DAG acíclico.

---

## Phase 1: Setup (Testes de contrato e aceitação)

**Purpose**: fixar o contrato visual e a aceitação antes de implementar.

- [ ] T001 [P] EXPECT RED — criar `apps/desktop/src/lib/styles/tests/design_tokens.spec.ts` verificando os tokens obrigatórios (`--ds-color-brand`, `--ds-font-mono`, `--ds-space-4`, `--ds-radius-xl`, `--ds-shadow-panel`, `--ds-ease-spring`, `--ds-touch-target`), a presença de `[data-theme="light"]` e a ausência de hex de estado fora de `tokens.css`; falha esperada enquanto o contrato não estiver fechado (FR-001, FR-002, FR-015; SC-001).
- [ ] T002 [P] [US1] EXPECT RED — criar `apps/desktop/src/lib/design/tests/shell.spec.ts` com SSR de `apps/desktop/src/App.svelte` via `svelte/server`, exigindo `h1` único, landmarks `main`/`aside`/`nav`, skip link, link para `/design-system` e controle de tema com nome acessível; falha esperada se o shell ainda não expõe a estrutura (FR-005, FR-011; SC-008).
- [ ] T003 [P] [US1] EXPECT RED — criar `apps/desktop/tests/e2e/shell.spec.ts` cobrindo tema escuro padrão, alternância persistente, Tab/skip link, larguras 1440/1180/820/320 px e `prefers-reduced-motion`; falha esperada onde o comportamento ainda não existe (FR-006, FR-011..FR-013; SC-002, SC-004, SC-007).

**Checkpoint**: contrato e aceitação declarados; nenhuma camada visual começa antes de T001–T003.

---

## Phase 2: Foundational (Tokens, base e componentes)

**Purpose**: fechar a linguagem compartilhada que todas as histórias consomem.

- [ ] T004 Implementar `apps/desktop/src/lib/styles/tokens.css` com dark em `:root`, light em `[data-theme="light"]`, tokens de cor/tipografia/espaço/raio/profundidade/movimento/layout e tons `--ds-state-*`, preservando azul `#0077B6`/`#38BDF8`, laranja `#F77F00` e Noto Sans/Mono (FR-001, FR-002, FR-015; SC-001). Bloqueado por: T001.
- [ ] T005 Implementar `apps/desktop/src/lib/styles/base.css` com reset, superfícies, seleção, scrollbar, `:focus-visible` via `--ds-focus-ring`, tipografia base e `@media (prefers-reduced-motion: reduce)` (FR-003, FR-011, FR-013; SC-004, SC-007). Bloqueado por: T001.
- [ ] T006 Implementar `apps/desktop/src/lib/styles/components.css` com `.ds-shell`/`.ds-core` (double-bezel), `.ds-panel`, `.ds-button`/`--primary`/`--ghost`, `.ds-button__capsule`, `.ds-icon-button`, `.ds-chip`, `.ds-badge`, `.ds-progress`, `.ds-metric`, `.ds-toolbar`, `.ds-empty`, `.ds-skip-link`, `.ds-visually-hidden` e alvos `min-height: var(--ds-touch-target)` (FR-004, FR-011, FR-012; SC-001, SC-004). Bloqueado por: T001.
- [ ] T007 Implementar `apps/desktop/src/lib/design/states.ts` com `STATE_ORDER` e `STATE_META` dos dez estados canônicos, cada um com label, título PT-BR, descrição, tom, ícone e ordem; sem novos estados (FR-007, FR-008; SC-003). Bloqueado por: T001.
- [ ] T008 Implementar `apps/desktop/src/lib/design/{BrandMark,Icon,ThemeToggle}.svelte` com marca local, inventário de ícones inline e alternância de tema com `data-theme`, `localStorage` tolerante a falha, `aria-label` e ícones decorativos ocultos (FR-002, FR-006, FR-011; SC-004). Bloqueado por: T004, T005, T006.

**Checkpoint**: tokens, base, componentes e primitivas prontos; US1 pode começar.

---

## Phase 3: User Story 1 — Shell e tema (P1) 🎯 MVP

**Goal**: entregar a superfície de operação com três regiões, tema e navegação acessível.

**Independent Test**: abrir o app sem estados, alternar tema, navegar por teclado e redimensionar 1440/1180/820/320 px.

### Implementation

- [ ] T009 [US1] Implementar o shell em `apps/desktop/src/App.svelte` e `apps/desktop/src/routes/+layout.svelte` (import das três camadas CSS, aplicação do tema salvo, rail/workspace/aside, telemetria, skip link, link `/design-system`, breakpoints 1180/820) e ajustar `apps/desktop/src/app.html` para `lang="pt-BR"`, `data-theme="dark"` e `color-scheme: dark light` (FR-001, FR-005, FR-006, FR-011..FR-013, FR-015; SC-002, SC-004). Bloqueado por: T004, T005, T006, T008.

**Checkpoint**: T002/T003 devem passar; o shell é demonstrável isoladamente.

---

## Phase 4: User Story 2 — Estado canônico (P2)

**Goal**: apresentar os dez estados, percentual, stale, espectro, filtros e remotes.

**Independent Test**: renderizar uma lista controlada cobrindo os dez estados e aplicar cada filtro; verificar linhas, chips, espectro, percentual, stale e vazios.

### Tests

- [ ] T010 [P] [US2] EXPECT RED — criar `apps/desktop/src/lib/components/tests/state_visuals.spec.ts` com SSR de `StatusBar.svelte`, `StatusTile.svelte`, `StateSpectrum.svelte` e `RemoteManager.svelte`, cobrindo 10/10 estados, percentual válido/ inválido, stale textual, filtros `aria-pressed`, espectro vazio e remotes em loading/erro/vazio/lista (FR-007..FR-010; SC-003). Bloqueado por: T009.
- [ ] T011 [P] [US2] EXPECT RED — criar `apps/desktop/tests/e2e/status_visuals.spec.ts` com mock de painel, aplicando estados e filtros, verificando badges, percentual, stale, contagens, vazio filtrado e ausência de overflow horizontal em 320 px (FR-007..FR-010; SC-002, SC-003). Bloqueado por: T009.

### Implementation

- [ ] T012 [US2] Implementar `apps/desktop/src/lib/components/StatusTile.svelte` com ícone, path mono truncado, descrição, badge textual, percentual apenas para `Uploading` finito em 0–100, marcador `Stale` textual, progresso acessível e geração (FR-007, FR-011, FR-012; SC-003). Bloqueado por: T010, T011.
- [ ] T013 [US2] Implementar `apps/desktop/src/lib/components/StateSpectrum.svelte` com barra proporcional, `role="img"` e resumo acessível, legenda textual com contagem por estado e mensagem quando não há observação (FR-008, FR-011; SC-003). Bloqueado por: T010, T011.
- [ ] T014 [US2] Implementar `apps/desktop/src/lib/components/StatusBar.svelte` com cabeçalho, ação de atualização, espectro, filtros `all/active/errors/stale` com `aria-pressed`, contagens, lista, estado vazio e estado "nada neste filtro" (FR-007..FR-009, FR-011; SC-003). Bloqueado por: T010, T011, T012, T013.
- [ ] T015 [US2] Implementar `apps/desktop/src/lib/components/RemoteManager.svelte` com loading (`role="status"`), erro (`role="alert"`), vazio e lista somente leitura, sem escrita ou credenciais (FR-010, FR-011, FR-015; SC-003). Bloqueado por: T010, T011.

**Checkpoint**: T010/T011 devem passar; US2 funciona isoladamente com fonte controlada.

---

## Phase 5: User Story 3 — Guia vivo (P3)

**Goal**: tornar `/design-system` a SSOT demonstrável do vocabulário visual.

**Independent Test**: abrir `/design-system` sem dados de produção e conferir swatches, tipos, dez estados, demos e princípios em ambos os temas.

### Tests

- [ ] T016 [P] [US3] EXPECT RED — criar `apps/desktop/src/lib/design/tests/guide.spec.ts` com SSR de `apps/desktop/src/routes/design-system/+page.svelte`, exigindo `h1`, seções `h2`, 7 swatches, 10 estados, 3 demos, 5 princípios, link de retorno e controle de tema; verificar que o guia referencia tokens/componentes reais (FR-014; SC-006). Bloqueado por: T009.
- [ ] T017 [P] [US3] EXPECT RED — criar `apps/desktop/tests/e2e/design_system.spec.ts` cobrindo carregamento do guia, alternância de tema e ausência de overflow nas larguras 1440/768/320 px (FR-014; SC-002, SC-006). Bloqueado por: T009.

### Implementation

- [ ] T018 [US3] Implementar `apps/desktop/src/routes/design-system/+page.svelte` com swatches nomeados, escala tipográfica, os dez estados, demos de botão/chip/progresso/vazio, princípios, link de retorno e `ThemeToggle`, reutilizando `apps/desktop/src/lib/styles/components.css` sem paleta paralela (FR-014, FR-002; SC-006). Bloqueado por: T006, T012, T013, T014, T016, T017.

**Checkpoint**: T016/T017 devem passar; o guia demonstra o produto com os mesmos componentes.

---

## Phase 6: Polish e evidência

- [ ] T019 [P] EXPECT RED — criar `apps/desktop/tests/e2e/a11y_visual.spec.ts` com asserções de nomes acessíveis, alvos ≥ 44 px, foco visível, `aria-pressed`, contraste calculado dos tokens e capturas por tema/largura; falha esperada nos critérios ainda não atendidos e registra evidência visual complementar (FR-011..FR-013, FR-016; SC-002, SC-004, SC-005, SC-007). Bloqueado por: T009, T014, T018.
- [ ] T020 Corrigir as falhas observadas por T019 em `apps/desktop/src/lib/styles/base.css`, `apps/desktop/src/lib/styles/components.css`, `apps/desktop/src/App.svelte` e `apps/desktop/src/routes/design-system/+page.svelte` (foco, alvos, densidade em 320 px, contraste, movimento reduzido), e registrar as capturas reais como evidência sem promovê-las a `[EV]` antes da execução; alinhar `PRODUCT.md`/`DESIGN.md` ao resultado observado (FR-011..FR-013, FR-016; SC-002, SC-004, SC-005, SC-007). Bloqueado por: T019.

---

## Dependencies & Execution Order

- **Setup**: T001–T003 sem bloqueio e em paralelo.
- **Foundational**: T004–T007 após T001, em paralelo; T008 após T004–T006.
- **US1**: T009 após T004, T005, T006 e T008; T002/T003 devem passar aqui.
- **US2**: T010/T011 após T009; T012/T013 após T010/T011; T014 após T012/T013; T015 após T010/T011.
- **US3**: T016/T017 após T009; T018 após T006, T012, T013, T014, T016 e T017.
- **Polish**: T019 após T009, T014 e T018; T020 após T019.

Sequência crítica: `T001 → T004 → T005 → T006 → T008 → T009 → T010 → T012 → T014 → T018 → T019 → T020`. As demais tarefas são paralelizáveis quando os arquivos não colidem.

## Parallel Opportunities

- T001, T002 e T003 (arquivos distintos).
- T004, T005, T006 e T007 (arquivos distintos; todos dependem apenas de T001).
- T010 e T011; T016 e T017.
- T012, T013 e T015 após T010/T011 (arquivos distintos).

## Coverage: FR / SC → Tasks

| FR | Tasks | SC | Tasks |
|---|---|---|---|
| FR-001 | T001, T004, T009 | SC-001 | T001, T004, T006 |
| FR-002 | T004, T008, T018 | SC-002 | T003, T019, T020 |
| FR-003 | T005 | SC-003 | T010, T012, T013 |
| FR-004 | T006 | SC-004 | T003, T019, T020 |
| FR-005 | T002, T009 | SC-005 | T019, T020 |
| FR-006 | T003, T008, T009 | SC-006 | T016, T018 |
| FR-007 | T007, T010, T012 | SC-007 | T003, T019, T020 |
| FR-008 | T007, T010, T013 | SC-008 | T002, T010, T016, T019 |
| FR-009 | T010, T011, T014 | | |
| FR-010 | T010, T015 | | |
| FR-011 | T002, T003, T019, T020 | | |
| FR-012 | T003, T019, T020 | | |
| FR-013 | T003, T019, T020 | | |
| FR-014 | T016, T018 | | |
| FR-015 | T001, T004, T015 | | |
| FR-016 | T019, T020 | | |

## Notes

- `[P]` = arquivos distintos, sem dependência mútua entre as tarefas marcadas.
- Nenhum resultado red/green, captura ou contraste é afirmado nesta wave; `T019`/`T020` são as tarefas de evidência.
- Nenhuma tarefa cria issue, altera backend/RC, adiciona dependência, Tailwind ou novo estado canônico.
- R6 (`tasks-toissues`) ocorre após `analyze` e antes de `implement`; nenhum ID externo é fabricado aqui.
