# Analyze: 021 file-tools

**Data**: 2026-12-22 · **Spec**: `spec.md` · **Plan**: `plan.md` · **Tasks**: `tasks.md`

## Cobertura requisito → tarefa

| Requisito | Tarefas |
|---|---|
| FR-001 (check) | T001, T002, T003, T005, T006, T007 |
| FR-002 (hashsum) | T001, T002, T003, T006, T007 |
| FR-003 (size) | T001, T002, T003, T006, T007 |
| FR-004 (revogar link) | T002, T003, T006, T007 |
| FR-005 (gate por fsinfo) | T004, T007 |
| FR-006 (guard) | T004 |
| FR-007 (sem números inventados) | T001, T005 |
| FR-008 (erros fixos) | T003, T004 |
| FR-009 (sem copyurl/cleanup) | T002 (nenhum método deles) |

## Constituição

- I: modelo e guard puros (T001).
- II: proptest do relatório (T001).
- VI: porta + adapter (T002/T003).
- VII: leitura apenas + unlink (T003).

## Riscos

- Relatórios grandes: exibição com contagem total.
- Revogação irreversível? O link volta a ser privado - a ação é desejada, mas exige confirmação simples.
