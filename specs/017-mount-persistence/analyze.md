# Analyze: 017 mount-persistence

**Data**: 2026-12-21 · **Spec**: `specs/017-mount-persistence/spec.md` · **Plan**: `plan.md` · **Tasks**: `tasks.md`

## Cobertura requisito → tarefa

| Requisito | Tarefas |
|---|---|
| FR-001 (intenção gravada ao montar) | T002, T004, T005, T007 |
| FR-002 (desmontar desliga a intenção) | T005, T007 |
| FR-003 (reconcilia uma vez, nunca desmonta) | T003, T005 |
| FR-004 (não remonta na sessão) | T005 (`claim_reconciliation`) |
| FR-005 (intenção × realidade) | T007, T008 - parcial: o painel mostra intenção e desfechos da abertura; a matriz completa (não gerenciado por mount real) fica no `converge.md` |
| FR-006 (órfão exibido, nunca montado; limpeza) | T003, T008 - exibição ok; a limpeza pelo usuário fica no `converge.md` |
| FR-007 (falha por remote não derruba) | T005 |
| FR-008 (sem autostart/enable) | fora por decisão (`converge.md`) |
| FR-009, FR-010 | T004, T005 |

## Constituição

- I: plano puro, IO nos adapters (T003/T004).
- II: proptest das invariantes do plano (`libs/domain/tests/mount_profile_proptest.rs`).
- VI: porta + adapter de arquivo (T004).
- VII: perfil é intenção; mounts vêm do RC (T005).

## Riscos

- A reconciliação usa o nome persistido; a validação de nome do IPC é reaplicada antes de derivar o mount point.
- Opções de mount não são persistidas nesta fatia (registrado no `converge.md`).
