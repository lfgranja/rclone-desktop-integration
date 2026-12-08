# Evidence — regression-dispatch (ciclo 064)

- **Data**: 2026-12-07
- **Âncora**: run 47962721076 em `dev` (`d60d9d4`)

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `gh workflow run regression.yml --ref dev` | run 47962721076 disparado | PASS |
| 2 | `gh run watch 47962721076` | job `verify.sh x3 (SC-008)` SUCCESS, 2m48s | PASS |
| 3 | `gh run download 47962721076 -n regression-logs` | run-1/2/3.log com `verify: PASS` e `188 tests run: 188 passed, 3 skipped` idênticos; cópias `.clean.log` parseáveis | PASS |

## Nota

- O primeiro dispatch (47959128002) falhou por parsing ANSI (corrigido no PR #308); este é o primeiro run triplo bem-sucedido.
