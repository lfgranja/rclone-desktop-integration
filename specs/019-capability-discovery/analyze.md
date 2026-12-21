# Analyze: 019 capability-discovery

**Data**: 2026-12-21 · **Spec**: `spec.md` · **Plan**: `plan.md` · **Tasks**: `tasks.md`

## Cobertura requisito → tarefa

| Requisito | Tarefas |
|---|---|
| FR-001 (rc/list na sessão) | T002, T003, T006 |
| FR-002 (fsinfo por remote) | T002, T003, T006 |
| FR-003 (fail-open) | T001, T006 |
| FR-004 (indisponível não esconde) | T001, T005, T006 |
| FR-005 (nada afirmado sem anúncio) | T001, T003 |
| FR-006 (consumidores) | T007 |
| FR-007 (sem persistência) | T006 |
| FR-008 (sem segredo) | T003, T004 |

## Constituição

- I: helpers puros (T001).
- II: proptest fail-open (T001).
- VI: porta + adapter (T002/T003).
- VII: leitura apenas (T003).

## Riscos

- Esconder ação por engano: mitigado pelo fail-open (mapa vazio = tudo visível) e por teste.
- Consumidores demais num PR: recorte nos quatro painéis nomeados.
