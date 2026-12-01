# Evidence — preference-proptest

| Passo | Comando/ação | Saída observada | PASS/FAIL | Referência |
|---|---|---|---|---|
| 1 | `cargo test -p rclone-infra --test preference_proptest` | `cargo test: 2 passed (1 suite, 1.57s)` | PASS [EV] | bg_16 |
| 2 | `rustfmt --edition 2021 --check libs/infra/tests/preference_proptest.rs` | exit 0, sem diff | PASS [EV] | bg_19 |
| 3 | `cargo clippy -p rclone-infra --test preference_proptest --locked -- -D warnings` | Não concluiu localmente: máquina compartilhada com load ~30–40; timeouts de 900s e 1200s sem saída. CI executa o clippy autoritativo em runner limpo. | [NV] | bg_18/bg_20 |
| 4 | `cargo fmt --all -- --check` | Mesma indisponibilidade de carga; rustfmt do arquivo novo PASS (passo 2). | [NV] | bg_17 |
| 5 | CI remoto | Pendente | [NV] | - |
