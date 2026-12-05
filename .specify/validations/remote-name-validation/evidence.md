# Evidência — remote-name-validation

## Mudança [EV]
- `validate_remote_name` centraliza trim + rejeição de vazio/`.`/`..`/separador.
- Aplicado em `create_remote_impl`, `update_remote_impl`, `remove_remote_impl`, `mount_remote_impl`, `unmount_remote_impl`.

## Testes [EV] (2026-12-05, worktree `remote-name-validation`)
- `cargo fmt --manifest-path apps/desktop/src-tauri/Cargo.toml -- --check`: PASS.
- `cargo clippy --manifest-path apps/desktop/src-tauri/Cargo.toml --all-targets --locked -- -D warnings`: PASS (No issues found).
- `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked --test create_remote_command --test remove_remote_command --test update_remote_command --test mount_remote_command`: PASS (29 passed, 4 suites, 0.00s).

## [NV]
- CI remoto (será confirmado no PR).
- Smoke manual UI (sem mudança visual).
