# Analyze: readme-rewrite (read-only)

**Data**: 2026-12-14 · **Escopo**: consistência spec ↔ plan ↔ tasks ↔ assess (sem implementar)

## Traceability

| FR | Coberta por | Verificação |
|---|---|---|
| FR-001 identidade shipped | T001 | SC-001 (D1) |
| FR-002 instalação real | T001 | SC-001/SC-002 (D6), links (SC-005) |
| FR-003 credencial obrigatória | T001 | SC-002 (`main.rs:38-47`) |
| FR-004 RC loopback autenticado | T001 | SC-002/SC-003 (D8, R1) |
| FR-005 sem capacidades inexistentes | T001 | SC-003/SC-004 (D4/D5) |
| FR-006 sem caminho legado | T001 | SC-003 (D7) |
| FR-007 escopo Linux/limites `[NV]` | T001 | SC-004 (NC-3) |
| FR-008 delegação/enxuto | T001 | tamanho + ponteiros (prior-art C1-pattern) |
| FR-009 EN-primary sem superlativo | T001 | clarify Q1; SC-003 (C6) |
| FR-010 links íntegros | T001/T002 | SC-005 |

- **Cobertura**: 10/10 FRs mapeados a ≥1 task; T002–T005 são validação/entrega do mesmo escopo, sem FR órfão.
- **NCs**: NC-1 → clarify Q1 (default) + assumption A1; NC-2 → clarify Q2 (`[NV]` não-carregante, nenhuma métrica depende); NC-3 → fronteira consumida por FR-005/FR-007. Nenhuma NC sumiu entre estágios.
- **Assess → spec**: Option B preservada (delegação, enxuto); itens REJECT da matriz de disposições (5–8, 12) viram proibições testáveis (SC-003/SC-004); DEFERs (wiki, bilíngue-twin, mídia) fora de escopo explícito no plan.
- **Gate SDD** (`check_sdd_completeness.py`, spec < 88): requer `spec.md`/`plan.md`/`tasks.md` + `checklists/*.md` + dirs `.specify/{assessments,validations,releases}/readme-rewrite` — assessments ✓ (copiado do assess); validations/releases criados em T003. Nenhuma baseline editada.
- **Ambiguidade residual**: nenhuma bloqueante; Q1 só reabre se o operador mandar PT-BR-primary (registrado no clarify).

**Veredito do analyze**: consistente — pode seguir para taskstoissues (R6) e implementação (T001).
