# Evidence — preference-proptest

| Passo | Comando/ação | Saída observada | PASS/FAIL | Referência |
|---|---|---|---|---|
| 1 | `cargo test -p rclone-infra --test preference_proptest` | `2 passed (1 suite, 1.57s)`; reexecutado após ajuste do ACR: `2 passed (1 suite, 0.16s)` | PASS [EV] | bg_16 / bg_7 |
| 2 | `rustfmt --edition 2021 --check libs/infra/tests/preference_proptest.rs` | exit 0 (pré e pós ajuste) | PASS [EV] | bg_19 / bg_7 |
| 3 | `cargo clippy -p rclone-infra --test preference_proptest --locked -- -D warnings` | Não concluiu localmente: máquina compartilhada com load ~30–40; timeouts 900s/1200s. CI executa o clippy autoritativo. | [NV] | bg_18/bg_20 |
| 4 | `cargo fmt --all -- --check` | Bloqueado pela mesma carga; rustfmt do arquivo novo PASS (passo 2). | [NV] | bg_17 |
| 5 | CI remoto PR #182 head `e25f417` | SUCCESS (run 46731120516) | PASS [EV] | https://github.com/lfgranja/rclone-desktop-integration/actions/runs/46731120516/job/142942422704 |
| 6 | ACR `AcrPreferenceProptest182` | APPROVE_ADVISORY, correto, sem blockers; finding low: loops de chaves tautológicos. Ajustado para asserção exata de conjunto de chaves (passo 1 pós-ajuste). | PASS [EV] | https://github.com/lfgranja/rclone-desktop-integration/pull/182#issuecomment-7323740968 |
