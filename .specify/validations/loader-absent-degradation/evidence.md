# Evidence — degradação sem loader e payload vazio (ciclo 095)

- **Date**: 2026-12-11
- **Branch/worktree**: `feature/095-degradation-robustness` / `.specify/queue/worktrees/degradation-robustness`
- **Base**: `dev @ 2179741`
- **Head de implementação**: `91d92b1` (gate completo nesse commit; este pin é delta documental)
- **Nota de ambiente**: o gate local rodou com `cargo` do rustup (1.100.0 pinado) porque o lock compartilhado `rtk` estava ocupado por outra sessão; a primeira corrida com o servidor errado na porta 4173 (vite de outra sessão, armadilha do `reuseExistingServer`) falhou 54 e2e espúrios e foi descartada — a corrida válida esperou a porta liberar

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `cargo test -p rclone-infra --lib overlay` | 32 passed (inclui `path_python_payload_rejects_empty_files` e `failed_png_write_rolls_back_created_files`) | PASS |
| 2 | crate Tauri `cargo test --locked --lib overlay` | 19 passed (incl. caso PNG vazio no resolver) | PASS |
| 3 | `bash scripts/ci/loader_absent_validate.sh` | PASS 2026-12-11T02:48:13Z: loaders ausentes confirmados no container; Nautilus/Nemo/Caja abrem a pasta (captura inspecionada: documentos limpos), sem traceback, 0 px nas 3 cores nos três managers | PASS |
| 4 | crate fmt/clippy/test + `bash verify.sh` no head `91d92b1` | `fmt=0 clippy=0 test=0`; `verify: PASS EXIT=0` (54 e2e; secrets 757/0) | PASS |
