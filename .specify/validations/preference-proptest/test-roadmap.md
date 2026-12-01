# Roteiro de testes — preference-proptest

## Escopo
- Fechar a metade proptest de T028 (FR-012, FR-013, FR-015): invariantes de persistência de `Preference` no `FileStateStore` — roundtrip estável e payload restrito às seis chaves de preferência (sem remotes/cache/uploads).

## Passos
| # | Ação | Resultado esperado | Automatizável |
|---|---|---|---|
| 1 | `cargo test -p rclone-infra --test preference_proptest` | 2 proptests PASS | sim |
| 2 | `cargo fmt --all -- --check` | sem diff | sim |
| 3 | `cargo clippy --all-targets --locked -- -D warnings` | sem warnings | sim |
| 4 | `bash verify.sh` | `verify: PASS` | sim (CI autoritativo) |
| 5 | CI remoto PR head exato | GREEN | sim |
