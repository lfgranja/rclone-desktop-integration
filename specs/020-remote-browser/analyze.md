# Analyze: 020 remote-browser

**Data**: 2026-12-21 · **Spec**: `spec.md` · **Plan**: `plan.md` · **Tasks**: `tasks.md`

## Cobertura requisito → tarefa

| Requisito | Tarefas |
|---|---|
| FR-001, FR-002 (listar, stat) | T001, T003, T004, T006, T007, T008 |
| FR-003, FR-004, FR-005 (mkdir, mover, apagar confirmados) | T002, T003, T004, T007, T008 |
| FR-006 (cópia async no painel) | T003, T004, T007 |
| FR-007 (gate por capacidades + fsinfo) | T002, T005, T008 |
| FR-008 (guard de nome/caminho) | T001, T002, T005 |
| FR-009, FR-010 (sem segredo; sem motor de sync) | T003, T004 |

## Constituição

- I: validação de caminho pura (T002).
- II: proptest do caminho (T001).
- VI: porta + adapter (T003/T004).
- VII: só operações RC (T004).

## Riscos

- Delete irreversível: confirmação em dois passos e teste de zero chamadas sem ela.
- UI nova grande: recorte no navegador de um remote com as operações essenciais.
