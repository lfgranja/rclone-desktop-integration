# Roteiro de testes — tauri-acl-commands

## Escopo
- Registrar `remote_lifecycle` e `list_remotes` no `AppManifest` do `build.rs` Tauri e conceder permissões `allow-*` correspondentes na capability `default`.

## Passos
| # | Ação | Resultado esperado | Automatizável |
|---|---|---|---|
| 1 | `cargo fmt --manifest-path apps/desktop/src-tauri/Cargo.toml -- --check` | sem diff | sim |
| 2 | `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked` | 10 passed, 0 failed | sim |
| 3 | `bash verify.sh` | `verify: PASS` | sim |
| 4 | CI remoto PR head exato | `verify.sh (MDMV satellite gate)` GREEN | sim |
