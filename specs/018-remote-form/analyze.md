# Analyze: 018 remote-form

**Data**: 2026-12-21 · **Spec**: `specs/018-remote-form/spec.md` · **Plan**: `plan.md` · **Tasks**: `tasks.md`

## Cobertura requisito → tarefa

| Requisito | Tarefas |
|---|---|
| FR-001, FR-002 (campos anunciados, tipados, obrigatórios) | T001, T004, T007, T008 |
| FR-003 (avançadas recolhidas + busca) | T008 |
| FR-004 (payload mapa, trim, só preenchidos) | T002, T007 |
| FR-005 (tipo desconhecido → texto avisado) | T001, T008 |
| FR-006 (schema indisponível → livre) | T003, T006, T008 |
| FR-007 (segredo mascarado, nunca em DTO/log) | T005, T006, T008 |
| FR-008 (trocar provedor reinicia) | T007 |
| FR-009 (nenhuma escrita nova) | T003, T004 |

## Constituição

- I: montagem do payload pura (T002).
- II: proptest de `parameter_map` (T001/T002).
- VI: porta + adapter (T003/T004).
- VII: leitura de schema apenas (T004).

## Riscos

- Provedores com muitas opções: avançadas + busca.
- Schema estático sem condicionais: documentado, o daemon valida ao criar.
