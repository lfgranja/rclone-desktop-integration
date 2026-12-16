# Analyze: zero-terminal-setup (read-only)

**Data**: 2026-12-15 · **Escopo**: consistência spec ↔ plan ↔ tasks ↔ assess (sem implementar)

## Traceability

| FR | Coberta por | Verificação |
|---|---|---|
| FR-001 ações de conserto no painel | T005 (comandos) + T006 (UI) | SC-001/SC-004 (e2e mock fluxo completo + axe) |
| FR-002 credencial gerada no-clobber, raiz efetiva | T003 + T005 (startup) | SC-002/SC-003 (unitários de escrita/classificação) |
| FR-003 provisão pinada per-user verificada | T004 | SC-002 (checksum divergente não instala) |
| FR-004 supervisão sem segredo em argv/env, adoção de manual | T001 (gate) + T004/T005 | SC-002 (spike: órfão/porta/parada) |
| FR-005 handler mínimo auditável nos dois modos | T005 | SC-003 (diff de handler/capabilities na ACR) |
| FR-006 contrato derivado da versão pinada, env manda | T005 | spike de contrato no T001 + testes de seleção |
| FR-007 wizard OAuth *(tranche 2)* | T009/T010 | SC-005 *(tranche 2)* |
| FR-008 diagnóstico de falhas nomeadas | T004/T005/T006 | SC-002 (tabela de erros) |

- **Cobertura**: 8/8 FRs a ≥1 task; T001 é gate do núcleo (sem ele T003/T005 não começam); T007/T008 são validação/entrega; tranche 2 explicitamente adiada com tarefas próprias (T009–T011), não implícita.
- **NCs do assess**: NC-1 (binário no escopo) → respondida pela imposição do operador no intake + opções/provas em T001/T004; NC-2 (ownership) → T001 spike-gate com critérios executáveis, decisão final no spike (não neste artefato); NC-3 (autofill) → fronteira names/presence já shipped, FR-001 só adiciona ações sobre códigos existentes. Nenhuma NC sumiu entre estágios.
- **Assess → spec**: Option A preservada com as 5 condições do go virando FR-002/FR-003/FR-004/FR-005; itens REJECT/AVOID da matriz viram proibições testáveis (FR-004 argv/env, FR-005 handler, Non-Goals); DEFERs (elevação, sidecar) fora de escopo explícito nas Assumptions.
- **Ambiguidade residual**: modelo de ownership vencedor só é conhecido após o T001 — registrado como gate, não como lacuna de spec; versão pinada inicial = última estável verificada na implementação (constante + checksum juntos).
- **Gate SDD**: spec 010 (< 088): `spec/plan/tasks/checklists/analyze` presentes; `validations/zero-terminal-setup/` nasce em T001/T007; assess copiado para a worktree e commitado na mesma leva. Nenhuma baseline tocada (nenhum `converge.md` novo nesta spec até o T007).

**Veredito do analyze**: consistente — pode seguir para taskstoissues (R6) e implementação (T001, gate).
