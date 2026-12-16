# Analyze: first-run-setup-ui (read-only)

**Data**: 2026-12-15 · **Escopo**: consistência spec ↔ plan ↔ tasks ↔ assess (sem implementar; escrita só neste artefato)

## Traceability

| FR | Coberta por | Verificação |
|---|---|---|
| FR-001 pré-flight em vez de exit | T003 (startup) + T002 (sonda) | SC-001 (smoke sem env + e2e mock-setup) |
| FR-002 classificação por item | T001 (credencial) + T002 (binário/porta/família) | SC-002 (tabela de unidades) |
| FR-003 zero segredo fora do Rust | T001/T002 (DTO só códigos) | SC-002/SC-005 (grep + assert de payload) |
| FR-004 sem spawn/elevação/escrita/parse | T002/T003 (desenho) | SC-005 (grep anti-spawn) |
| FR-005 handler mínimo no pré-flight | T003 | SC-005 (handler único; leitura ACR F6) |
| FR-006 painel inteiro + comandos por família + reverificar | T004 | SC-001/SC-004 (e2e + axe) |
| FR-007 caminho pronto inalterado | T003 | SC-003 (suítes existentes verdes) |
| FR-008 cliente valida payload | T004 | unidade de cliente (payload bom/ruim) |
| FR-009 mock `setup=1` | T004 | e2e/axe (SC-004) |
| FR-010 docs dos dois modos | T005 | docs_gates + leitura cruzada README/AGENTS |

- **Cobertura**: 10/10 FRs a ≥1 task; T006–T008 são roteiro/entrega do mesmo escopo, sem FR órfão nem task órfã de FR (T008 = fechamento do ciclo, padrão do repo).
- **NCs do assess**: NC-1 (volume `[NV]`) → não-portante para a fatia (decision rodada 2), portante só nos gatilhos DEFER itens 4/7/11 — nenhuma métrica SC depende dela; NC-2 → respondida no research + clarify Q3 (família); NC-3 → FR-008 da fatia exclui catálogo (item 8 REJECT como enunciado). Nenhuma NC sumiu entre estágios.
- **Assess → spec**: Option A preservada; proibições REJECT viram FR-004/FR-005/SC-005 testáveis; DEFERs fora de escopo explícito (spec Assumptions + plan Constitution Check); condições (1)–(4) do handoff viram FR-003/FR-004/FR-005 + item de roteiro em T006.
- **Ambiguidade residual**: nenhuma bloqueante. Q2 (sem restart em v1) e Q1 (sem skip) são defaults registrados no clarify — reabrem só com evidência humana nova (leg do SC-005 humano segue `[NV]`, fora das métricas desta fatia).
- **Gate SDD**: spec 009 (< 088 na régua da factory; neste ALVO vale o precedente 008): `spec/plan/tasks/checklists` presentes; `validations/first-run-setup-ui` nasce em T006; assess copiado para a worktree ✓. Nenhuma baseline tocada.

**Veredito do analyze**: consistente — pode seguir para taskstoissues (R6) e implementação (T001).
