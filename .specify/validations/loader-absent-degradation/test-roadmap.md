# Roteiro — degradação sem loader e payload vazio (ciclo 095)

| # | Passo | Esperado | Automatizável |
|---|---|---|---|
| 1 | `cargo test -p rclone-infra --lib overlay` | PASS incl. payload vazio rejeitado (ext/svg/png) e rollback no loop PNG | sim |
| 2 | `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked` | PASS incl. resolver rejeita PNG vazio | sim |
| 3 | `bash scripts/ci/loader_absent_validate.sh` | PASS: 3 gerenciadores abrem sem loader, sem traceback, 0 px coloridos (inspeção visual) | sim (lab) |
| 4 | `bash verify.sh` + crate fmt/clippy/test | PASS | sim |
