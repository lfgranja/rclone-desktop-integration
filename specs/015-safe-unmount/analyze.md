# Analyze: 015 safe-unmount

**Data**: 2026-12-21 · **Spec**: `specs/015-safe-unmount/spec.md` · **Plan**: `plan.md` · **Tasks**: `tasks.md`

## Cobertura requisito → tarefa

| Requisito | Tarefas |
|---|---|
| FR-001, FR-002, FR-003 (aviso com números reais e três escolhas) | T001, T003, T004, T005, T007, T008 |
| FR-004, FR-005 (dreno observado, timeout, renovação) | T002, T007 |
| FR-006 (fila não observável degrada honesta) | T003, T004, T006 |
| FR-007 (gate na parada do daemon) | **Adiado** — registrado no `converge.md` |
| FR-008 (escape preserva o nativo) | T007, T008 |
| FR-009 (cancelável, sem alterar estado do mount) | T002, T007 |
| FR-010 (sem segredo; erros fixos) | T004, T005 |

## Constituição

- I: decisão e dreno puros com relógio injetado (T002).
- II: proptest das invariantes do aviso e do dreno (T001/T002).
- VI: porta nova + adapter, sem chamada RC no frontend (T003/T004).
- VII: nenhum estado local persistido; a fila é do rclone.

## Riscos

- A corrida final (arquivo fechado após o último poll) é advisory por desenho; documentada no spec.
- O polling do frontend usa `Date.now()`: em relógio que salta para trás, o deadline renova mais cedo, nunca trava.
