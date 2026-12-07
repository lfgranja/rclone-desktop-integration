# Test Roadmap — regression-harness (ciclo 060)

- **Slug**: regression-harness
- **Tipo**: IMPLEMENTAÇÃO (T038/SC-008; validação)
- **Âncora**: branch `feature/060-regression-harness` @ `origin/dev` (`5ecb0ff`)
- **Superfície**: CLI + testes Rust (sem UI; captura dispensada por não haver efeito visual).

## Passos

1. **Suíte de regressão in-process** — `cargo nextest run -p rclone-infra` inclui `regression_suite`: o pipeline canônico e a projeção de overlay produzem saídas idênticas em 3 execuções.
2. **Harness de runs** — `REGRESSION_COMMAND='cargo nextest run -p rclone-infra --locked' sh scripts/ci/regression_runs.sh` → `PASS (3 identical runs: 92 tests run: 92 passed, 3 skipped)`.
3. **Modos de falha** — `RUNS=1` → exit 2; comando que falha → exit 1; sumário que muda entre runs → exit 1 com a divergência nomeada.
4. **Clippy/fmt** no workspace.
5. **CI remota** + ACR antes do merge.

## Rollback

Reverter o PR remove o harness e o teste; nenhum estado persistido é afetado.

## Automatizável?

Sim (CLI). O harness fica opt-in (como os lab probes): ligá-lo ao `verify.sh` triplicaria o tempo da CI, decisão registrada no README do script.
