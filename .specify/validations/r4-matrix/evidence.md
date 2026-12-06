# Evidence — r4-matrix (ciclo 048, 2026-12-06)

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `cargo nextest run --workspace --locked` @ `44625fd` | `167 tests run: 167 passed, 3 skipped` | PASS |
| 2 | `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked` | `51 passed (12 suites)` | PASS |
| 3 | Conferência linha-a-linha SC × fontes (`spec.md` SC-001–008; validações dos ciclos 023/027/038/043/044/045/046/047; `evidence.md` A10/A19 desta feature) | matriz anexada ao `validate.md`; SC-004/SC-006 `ATENDIDO` no escopo literal, SC-001/005/007/008 `PARCIAL`, SC-002/SC-003 `[NV]`; nenhum `[NV]` promovido por inferência | PASS |
| 4 | Gates SDD (completeness/DAG/task-id/converge) no baseline | todos PASS antes da edição | PASS |
| 5 | CI no head do PR + ACR independente | runs 47597783244 (head `7d9338f`) e 47599295350 PASS 8m35s no head final `404b0bb` (merge `744bdc5` em dev); ACR rodada 1 `correct-with-findings` com 5 correções de citação aplicadas (contagem secrets SC-006=631, sem "/proptest" no SC-007, faixa SC-005 atribuída por execução, fonte status-error-degradation no SC-001, conversores + supersessão declarados); rodada 2 veredito final `correct`, zero blockers, com reexecuções independentes (20/20 contratos, bind/auth 3/3, lotes 3/3, suítes 167+51) | PASS |

Delimitação: este ciclo **não** aprova o R4. O `validate.md` mantém o status *em execução; R4 pendente* e a seção nova declara isso expressamente; a aprovação é decisão do SWE sobre a matriz apresentada.
