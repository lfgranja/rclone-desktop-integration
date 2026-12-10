# Roteiro — payload Python embutido (ciclo 089)

- **Escopo**: embutir o script + seis ícones no binário (`include_bytes!`) e instalar da memória; precedência env > embutido > XDG legado; override inválido falha.
- **Consumidor**: usuário que ativa a família Python em um app instalado (sem payload externo); dev com override.
- **Fora**: download em runtime, subpacote de distro, loader do host, Caja runtime.

| # | Passo | Esperado | Automatizável |
|---|---|---|---|
| 1 | `cargo test -p rclone-infra --lib overlay` | PASS, incluindo install/remove dos bytes e rejeição de payload vazio/incompleto | sim |
| 2 | `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked --lib` | PASS, incluindo instalação embutida sem payload dir, override vencendo e override inválido falhando | sim |
| 3 | `cargo fmt --manifest-path apps/desktop/src-tauri/Cargo.toml -- --check` + clippy | PASS | sim |
| 4 | `python3 -m unittest discover -s shell_integration/nautilus -p 'test_*.py'` | 18 PASS (extensão inalterada) | sim |
| 5 | `bash scripts/ci/nemo_overlay_validate.sh` | PASS (payload externo do repo; a instalação embutida é coberta pelo teste Rust) | sim (lab) |
| 6 | `bash verify.sh` | PASS | sim |
| 7 | Build sem `shell_integration/nautilus/` | falha em compile time | sim (mutação manual) |
