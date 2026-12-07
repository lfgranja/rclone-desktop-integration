# Evidence — regression-harness (ciclo 060)

- **Data**: 2026-12-07
- **Âncora**: branch `feature/060-regression-harness` @ `origin/dev` (`5ecb0ff`)
- **Capturas**: dispensadas — sem UI; a prova é a saída de terminal abaixo.

| Passo | Comando | Saída observada | Resultado |
|---|---|---|---|
| 1 | `cargo nextest run -p rclone-infra --locked` | `Summary [1.097s] 92 tests run: 92 passed, 3 skipped` (inclui `regression_suite`: pipeline e projeção idênticos em 3 runs) | PASS |
| 2 | `REGRESSION_COMMAND='cargo nextest run -p rclone-infra --locked' sh scripts/ci/regression_runs.sh` | `run 1-3 ok (92 tests run: 92 passed, 3 skipped)` · `regression: PASS (3 identical runs: …)` · exit 0 | PASS |
| 3a | `RUNS=1 sh scripts/ci/regression_runs.sh` | `regression: FAIL (RUNS must be at least 2 to detect divergence)` · exit 2 | PASS (rejeita) |
| 3b | `REGRESSION_COMMAND='false' sh scripts/ci/regression_runs.sh` | `regression: FAIL (run 1 exited non-zero)` · exit 1 | PASS (detecta) |
| 3c | comando com sumário alternado entre runs | `regression: FAIL (run 2 diverged: '2 tests run: 2 passed' != '1 tests run: 1 passed')` · exit 1 | PASS (detecta) |
| 4 | `cargo clippy -p rclone-infra --all-targets --locked -- -D warnings` + `cargo fmt --all -- --check` | `cargo clippy: No issues found`; fmt limpo | PASS |
| 5 | CI remota `verify.sh` + ACR | observadas no PR | ver PR |

## Nota de correção

A primeira versão do parsing mantinha o tempo do sumário do nextest (linha com espaços à esquerda), gerando falso FAIL entre runs idênticos; corrigido para remover `[[:space:]]*Summary [...]` antes de comparar.
