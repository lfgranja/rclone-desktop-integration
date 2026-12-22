# Analyze: 022 bwlimit

**Data**: 2026-12-22 · **Spec**: `spec.md` · **Plan**: `plan.md` · **Tasks**: `tasks.md`

## Cobertura requisito → tarefa

| Requisito | Tarefas |
|---|---|
| FR-001 (consulta ao abrir) | T002, T003, T006 |
| FR-002 (aplicar + retorno canônico) | T001, T002, T003, T006 |
| FR-003 (validação local) | T001, T005 |
| FR-004 (rótulo global) | T007 |
| FR-005 (runtime-only, aviso) | T006, T007 |
| FR-006 (sem polling) | T006 |
| FR-007 (gate por capacidades) | T004, T007 |
| FR-009 (erros fixos) | T003, T004 |

## Constituição

- I: parsing puro (T001).
- II: proptest do rate (T001).
- VI: porta + adapter (T002/T003).
- VII: só RC, sem persistência (T003).

## Riscos

- Confundir o limite global com a cota: rótulo explícito no controle.
- Retorno lossy (`1M`→`1Mi`): exibir Tx/Rx numéricos.
