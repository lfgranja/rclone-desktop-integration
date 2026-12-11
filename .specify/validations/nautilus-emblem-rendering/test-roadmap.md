# Roteiro — emblemas PNG no Nautilus (ciclo 094)

| # | Passo | Esperado | Automatizável |
|---|---|---|---|
| 1 | `cargo test -p rclone-infra --lib overlay` | PASS incl. PNG install/remove/rollback e rejeições | sim |
| 2 | `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked` | PASS incl. embutido instala 57, override sem PNG falha | sim |
| 3 | `python3 -m unittest discover -s shell_integration/nautilus -p 'test_*.py'` | `Ran 20 tests OK` com Nautilus pintando | sim |
| 4 | `bash scripts/ci/nautilus_overlay_validate.sh` | PASS positivo + captura com emblemas **vistos** | sim (lab) |
| 5 | `bash scripts/ci/nemo_overlay_validate.sh` + `caja_overlay_validate.sh` | PASS sem regressão | sim (lab) |
| 6 | `bash verify.sh` + fmt/clippy do crate | PASS | sim |
