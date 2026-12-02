# Análise de Consistência: VFS Observatory — design system e app shell

**Branch**: `002-design-system` | **Data**: 2026-12-01 | **Spec**: [spec.md](spec.md)

**Input**: `spec.md`, `plan.md`, `tasks.md`, `checklists/requirements.md`, `clarify.md` e assessments `.specify/assessments/design-system/*`. Código local lido como evidência de contexto, não como prova de teste.

**Objetivo**: verificar consistência spec → plan → tasks antes da implementação, sem executar gates, testes, capturas ou operações de git.

## Escopo da Análise

- **Spec revisada**: `specs/002-design-system/spec.md` — 3 histórias (P1 shell/tema, P2 estado canônico, P3 guia), 16 FRs, 8 SCs, 11 edge cases agrupados, 0 `NEEDS CLARIFICATION`.
- **Plan revisado**: `specs/002-design-system/plan.md` — 3 camadas CSS, shell, estados, guia, test strategy, segurança, riscos R-01..R-06, 20 tarefas.
- **Tasks revisadas**: `specs/002-design-system/tasks.md` — T001–T020, 6 fases, test-first por história, DAG com arestas anteriores.
- **Checklists revisados**: `specs/002-design-system/checklists/requirements.md` — 28 itens `[x]`, 0 `[ ]`.
- **Artefatos adicionais**: `clarify.md` (CL001–CL003); `.specify/assessments/design-system/{intake,research,problem,concept,decision}.md`; `~/development/MDMV/DESIGN/*`; `apps/desktop/src/lib/styles/*`, `lib/design/*`, `lib/components/*`, `routes/*`; `AGENTS.md:159`.

## Verificações de Consistência

### Spec → Plan

- [x] ANL001 Os FR-001..FR-016 estão refletidos no plano — tokens/base/componentes (FR-001..FR-004), shell (FR-005), tema (FR-006), estados/percentual (FR-007), espectro (FR-008), filtros (FR-009), remotes (FR-010), semântica/foco/alvos/redução (FR-011..FR-013), guia (FR-014), escopo/ausência de dependências (FR-015), contraste (FR-016).
- [x] ANL002 Os SC-001..SC-008 têm estratégia de verificação — teste de token (SC-001), e2e de larguras (SC-002), SSR de 10 estados (SC-003), asserções de DOM/alvos (SC-004), contraste calculado (SC-005), paridade do guia (SC-006), `prefers-reduced-motion` (SC-007), regressão/`package.json` (SC-008).
- [x] ANL003 Premissas e riscos estão tratados — tema local (CL001), a11y determinística (CL002), CSS puro/Tailwind (CL003/R-01), evidência visual (R-02), 320 px (R-03), fontes (R-04), paridade do guia (R-05), regressão (R-06).
- [x] ANL004 Entidades/contratos da spec aparecem no plano — tokens `--ds-*`, `StateMeta`/`STATE_ORDER`, `PanelStatus` somente leitura, `ThemePreference` e amostras do guia estão na seção Data Model/Contracts.

### Plan → Tasks

- [x] ANL005 Cada entrega do plano tem tarefa — tokens (T004), base (T005), componentes (T006), estados (T007), primitivas (T008), shell (T009), linhas/espectro/filtros/remotes (T012–T015), guia (T018), a11y/captura (T019/T020).
- [x] ANL006 Dependências e ordem são coerentes — todas as arestas `Bloqueado por:` apontam para IDs anteriores; T001–T003 sem bloqueio; T004–T007 após T001; T008 após T004–T006; T009 após fundação; testes de US2/US3 após T009; implementações após seus testes; T019 após T009/T014/T018; T020 após T019. Sem ciclo ou self-edge.
- [x] ANL007 Tarefas de teste cobrem os critérios — T001 (contrato de tokens/SC-001), T002/T003 (shell/US1), T010/T011 (estados/filtros/US2), T016/T017 (guia/US3), T019 (a11y/visual/contraste/redução), T020 (correção e evidência).
- [x] ANL008 Caminhos correspondem à estrutura planejada — `apps/desktop/src/lib/styles/`, `lib/design/`, `lib/components/`, `routes/design-system/` e `apps/desktop/tests/e2e/`; nenhum caminho fora da árvore Aroeira existente.

### Spec → Tasks (cobertura ponta a ponta)

- [x] ANL009 Cada FR prioritário tem cobertura rastreável — a matriz "Coverage: FR / SC → Tasks" cobre FR-001..FR-016 e SC-001..SC-008; nenhum ID citado fora de T001–T020.
- [x] ANL010 Cenários críticos têm verificação — T003 cobre tema/persistência/teclado/320 px; T010/T011 cobrem 10 estados, percentual válido/inválido, stale, filtros e espectro; T016/T017 cobrem guia e tema; T019 cobre contraste/alvos/foco.
- [x] ANL011 Casos de borda têm dono — lista vazia, filtro vazio, stale, percentual inválido, path longo, storage indisponível, RC indisponível, 320 px e fontes ausentes aparecem em FRs, edge cases e tarefas (T010/T011/T014/T019/T020).
- [x] ANL012 Itens fora de escopo não foram introduzidos — nenhuma tarefa adiciona dependência, Tailwind, backend/RC, novo estado canônico, persistência operacional ou alteração de contrato.

## Achados

| ID | Severidade | Artefato(s) | Descrição | Ação/Recomendação | Status |
|----|------------|-------------|-----------|-------------------|--------|
| F001 | LOW | spec, plan, tasks | Fallback tipográfico: Noto Sans/Mono podem não existir no ambiente; `tokens.css` cai para DejaVu, alterando métricas e possível legibilidade. | Manter o fallback do sistema, sem baixar fonte remota; validar visualmente nas capturas de T019/T020 e registrar no `DESIGN.md` que a hierarquia não depende de download. | aceito (risco carregado) |
| F002 | MEDIUM | spec, plan, tasks | Não há capturas nem contraste medido em navegador/webview; SC-005 e SC-002 são requisitos, não resultados. | Executar T019/T020 com Playwright (1440/768/320, dark/light) e contraste calculado dos tokens; manter `[NV]` até a execução real; nenhuma conformidade é declarada agora. | aceito (pendência de evidência) |
| F003 | MEDIUM | spec, plan, tasks | Densidade e legibilidade em 320 px não foram observadas; linhas com path, badge e percentual podem ficar apertadas mesmo com o shell empilhado em 820 px. | Teste e2e em 320 px (T003/T019), truncamento de path e ajuste de padding/telemetria em T020; se necessário, reduzir densidade sem remover sinal textual. | aceito (risco carregado) |
| F004 | LOW | plan, tasks, decision | Divergência pré-existente entre Tailwind v4 (stack/ADR 0001) e CSS puro (`AGENTS.md:159`); a feature formaliza o CSS existente. | Registrar como dívida de conformidade (R-01), não introduzir dependência nem alterar ADR nesta wave; reavaliar em ciclo próprio. | aceito (documental, não bloqueante) |

## Decisão de Prontidão

- **Resultado**: APROVADO COM RESSALVAS
- **Justificativa**: A cadeia spec → plan → tasks é consistente: os 16 FRs e 8 SCs têm estratégia e cobertura; as 20 tarefas formam um DAG acíclico com arestas anteriores e test-first por história; os caminhos coincidem com a estrutura real. Nenhuma inconsistência bloqueante foi encontrada. As ressalvas são de evidência (captura/contraste), fallback de fonte, densidade em 320 px e uma divergência de stack pré-existente — todas aceitas e com tarefa de verificação.
- **Ressalvas/Aceites**: F001, F002, F003, F004.
- **Ações antes de implementar**:
  1. Executar a portaria R6 (`tasks-toissues`) para T001–T020, sem fabricar IDs externos.
  2. Na implementação, iniciar por T001–T003 (testes `EXPECT RED`) e não reivindicar green sem execução observada.
  3. Executar T019/T020 para capturas e contraste reais; manter `[NV]` até lá.
  4. Não introduzir Tailwind/dependências nesta feature; registrar a dívida de stack separadamente.

## Evidência e Notas

- `[EV]` Leitura local de `tokens.css` (162 linhas), `base.css` (143), `components.css` (370), `App.svelte` (497), `states.ts`, `ThemeToggle.svelte`, `design-system/+page.svelte`, `StatusBar/StatusTile/StateSpectrum/RemoteManager.svelte`, `package.json`, `vite.config.ts` e `AGENTS.md:159`.
- `[EV]` Não há capturas, relatório de contraste, `PRODUCT.md`/`DESIGN.md` prévios nem testes dedicados ao guia no worktree no momento da análise.
- `[NV]` Contraste em webview/Tauri, fontes reais, densidade em 320 px e comportamento em leitor de tela não foram observados.
- Nenhum teste, build, lint, gate, captura ou comando git foi executado nesta wave. Nenhum resultado é afirmado como observado.
