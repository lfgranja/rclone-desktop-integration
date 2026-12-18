# Analyze: consistência spec ↔ plan ↔ tasks

**Feature**: setup-guidance-and-daemon-lifecycle · **Date**: 2026-12-17 · **Modo**: read-only sobre o código-fonte (só este artefato em `.specify/`/specs)

## Cobertura requisito → tarefa

| Requisito | Tarefas | Status |
|---|---|---|
| FR-001 (sonda systemd antes da ação) | T003, T007 | Coberto |
| FR-002 (caminho manual copiável, sem spawn) | T008 | Coberto |
| FR-003 (parada honesta) | T009 | Coberto |
| FR-004 (orientação OAuth, URL copiável, código 53682) | T004, T012, T013, T016 | Coberto |
| FR-005 (cleanup timeout/fechamento idempotente) | T014, T015 | Coberto |
| FR-006 (pergunta de fechamento com default parar) | T018, T019, T020 | Coberto |
| FR-007 (nenhuma preferência persistida) | T005, T019 (assertiva explícita a incluir no store test), T021 | Coberto com nota |
| FR-008 (emenda da spec 010) | T021 | Coberto |
| FR-009 (segredo nunca ecoado) | T012–T015, T024 | Coberto |
| FR-010 (testes + crate Tauri no roteiro) | T010, T016, T020, T024 | Coberto |
| SC-001..SC-006 | mapeadas em T010/T011, T016/T017, T020/T022, T024 | Coberto |

## Achados

| ID | Severidade | Tipo | Achado | Ação |
|---|---|---|---|---|
| A-1 | LOW | Ambiguidade | T005 diz "scaffold de resolve_close_decision" — pode virar código morto antes de T018 | T005 deve entregar só as registrações + guardião, com o comando retornando erro fixo até T018; ou fundir T005 em T018 |
| A-2 | LOW | Duplicação | T021 menciona ajustar testes que fixavam "sempre parar"; esses testes são os de `persistencia-daemon` (T009/T018) | T021 limita-se à documentação do PR e ao texto da spec 010; ajustes de teste ficam nas tarefas donas |
| A-3 | LOW | Terminologia | "manter até o logout" x "persistir ao fechar" | padronizar: "manter após fechar, até o logout" em UI, spec e PR |
| A-4 | INFO | Risco | verify.sh não cobre o crate Tauri | T024 roda os 4 checks manuais; já explícito |

## Constituição

- I–III: PASS (fakes determinísticos, property/unit tests, lint estrito).
- V: R1 presente; R4/R7 em T025.
- VI–VIII: sem nova dependência, sem novo estado persistido; contrato de status intocado.
- Nenhuma violação crítica; nenhum requisito órfão; nenhuma tarefa contradiz a spec.

## Conclusão

Sem achados CRITICAL/HIGH. A-1..A-3 são ajustes de redação/dono a resolver na implementação, sem reabrir o plano. Prossegue para `taskstoissues`/`implement`.
