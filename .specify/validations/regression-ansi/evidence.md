# Evidence — regression-ansi (ciclo 063)

- **Data**: 2026-12-07
- **Âncora**: branch `feature/063-regression-ansi` @ `origin/dev` (`c0a9271`)

| Passo | Comando | Saída observada | Resultado |
|---|---|---|---|
| 1 | bug revelado pelo dispatch do workflow (run 47959128002): `verify.sh` do run 1 terminou `verify: PASS`, mas o harness reportou `FAIL (run 1 produced no nextest Summary line)` | causa: `CARGO_TERM_COLOR=always` na CI insere ANSI no `Summary`; parsing falhava | CONFIRMADO
| 2 | `REGRESSION_COMMAND='printf "\033[32mSummary\033[0m [ 0.1s] 2 tests run: 2 passed, 0 skipped\n"' sh scripts/ci/regression_runs.sh` | `PASS (3 identical runs: 2 tests run: 2 passed, 0 skipped)` | PASS
| 3 | mesmo harness com log sem ANSI | `PASS (3 identical runs: ...)` | PASS (sem regressão)
| 4 | `REGRESSION_COMMAND='false' ...` | exit 1 | PASS (detecta vermelho)

## Nota

- O log do run 1 do dispatch está preservado no artefato `regression-logs` do run 47959128002; o `verify.sh` verde nele prova que a falha era de parsing, não do gate.

## Rodada 2 da ACR (portabilidade e cobertura)

- Strip ANSI agora usa ESC literal (`printf '\033'`) e CSI genérico `[0-9;?]*[A-Za-z]` — funciona também com sed BSD e cobre cursor/erase, não só SGR/`K`.
- Provas novas: artefato real `run-1.log` → `PASS (3 identical runs: 188 tests run: 188 passed, 3 skipped)`; linhas ANSI por teste sintéticas → PASS; conjunto de testes alternado entre runs → `FAIL (run 2 ran a different test set)`; `\x1b[?25l` removido; sem sumário → exit 1; comando vermelho → exit 1.
- A atribuição do ANSI a `CARGO_TERM_COLOR=always` é `[INF]` (ambiente do runner), não um comando reproduzido.
