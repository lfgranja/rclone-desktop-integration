# Evidence — degradação sem loader e payload vazio (ciclo 095)

- **Date**: 2026-12-11
- **Branch/worktree**: `feature/095-degradation-robustness` / `.specify/queue/worktrees/degradation-robustness`
- **Base**: `dev @ 2179741`

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `cargo test -p rclone-infra --lib overlay` | 32 passed (inclui `path_python_payload_rejects_empty_files` e `failed_png_write_rolls_back_created_files`) | PASS |
| 2 | crate Tauri `cargo test --locked --lib overlay` | 19 passed (incl. caso PNG vazio no resolver) | PASS |
| 3 | `bash scripts/ci/loader_absent_validate.sh` | PASS 2026-12-11T02:48:13Z: loaders ausentes confirmados no container; Nautilus/Nemo/Caja abrem a pasta (captura inspecionada: documentos limpos), sem traceback, 0 px nas 3 cores nos três managers | PASS |
| 4 | `bash verify.sh` + crate fmt/clippy/test | a preencher | a preencher |
