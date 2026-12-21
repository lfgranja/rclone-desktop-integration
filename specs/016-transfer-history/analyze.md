# Analyze: 016 transfer-history

**Data**: 2026-12-21 · **Spec**: `specs/016-transfer-history/spec.md` · **Plan**: `plan.md` · **Tasks**: `tasks.md`

## Cobertura requisito → tarefa

| Requisito | Tarefas |
|---|---|
| FR-001, FR-002 (histórico real, sem inventar) | T001, T003, T005, T006, T007 |
| FR-003 (reset confirmado, 1 chamada) | T002, T003, T006, T007 |
| FR-004 (unmountall confirmado, 1 chamada) | T002, T003, T006, T007 |
| FR-005 (refresh após ação) | T006 |
| FR-006 (degradação honesta) | T005, T006, T007 |
| FR-007 (sem /job/list) | T002, T003 (nenhum método de jobs) |
| FR-008, FR-009 (sem segredo, sem persistência) | T003, T004 |

## Constituição

- I: decisões puras no domínio; IO nos adapters (T001–T003).
- II: proptest das invariantes do histórico (T001).
- VI: porta nova + adapter (T002/T003).
- VII: nenhum estado local; só leitura e as duas ações RC (T003).

## Riscos

- `unmountall` afeta todos os mounts do daemon: confirmação explícita na UI e mensagem fixa de erro.
- Histórico é lido na abertura do painel e após ações, não a cada poll (registrado no converge).
