# Evidence — tauri-acl-commands

| Passo | Comando/ação | Saída observada | PASS/FAIL | Referência |
|---|---|---|---|---|
| 1 | `cargo fmt --manifest-path apps/desktop/src-tauri/Cargo.toml -- --check` | exit 0, sem saída | PASS [EV] | terminal local |
| 2 | `CARGO_TARGET_DIR=.../target cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked` | `10 passed (6 suites, 0.00s)` | PASS [EV] | terminal local |
| 2b | `cargo clippy --manifest-path apps/desktop/src-tauri/Cargo.toml --all-targets --locked -- -D warnings` | `No issues found` | PASS [EV] | bg_42 |
| 3 | `bash verify.sh` | Pendente | [NV] | - |
| 4 | CI remoto | Pendente | [NV] | - |
