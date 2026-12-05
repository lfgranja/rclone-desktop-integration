# Evidence — real-rcd-integration (ciclo 043, 2026-12-05)

Venue: testes focados locais (0.8); gate agregado `verify.sh` roda no CI do PR. Binário: `rclone v1.75.2` (`/usr/bin/rclone`) `[EV]`.

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `RCLONE_BIN=/nonexistent-rclone cargo test -p rclone-infra --locked --test real_rcd_integration real_rcd_wrong_password_is_unauthorized -- --ignored` | `panicked ... failed to spawn real rclone rcd via /nonexistent-rclone: No such file or directory` | PASS (falha explícita, sem skip silencioso) |
| 2 | `cargo test -p rclone-infra --locked --test real_rcd_integration -- --ignored` | `3 passed` (CRUD roundtrip create→list→update→list_mounts vazio→remove; auth errada→`Unauthorized` sem segredo no Debug; disconnect→erro sem segredo→restart→remote persiste) | PASS |
| 5 | `cargo nextest run --workspace --locked` | `167 tests run: 167 passed, 3 skipped` (os 3 reais fora do gate rápido) | PASS |
| 6 | `cargo clippy -p rclone-infra --all-targets --locked -- -D warnings` | `No issues found`; `cargo fmt` aplicado | PASS |
| SDD | 4 gates python (completeness/DAG/task-id/converge) no baseline | todos PASS antes; revalidados no fechamento | PASS |
| 7 | CI no head do PR (step novo: apt rclone + `--ignored`) | run 47571377652 PASS no head `a645473`; run 47571849830 PASS no head `2cb1470`; run 47572412855 PASS 4m26s no head final `ba9e89a` (merge `aab8ec1` em dev) | PASS |
| ACR | Revisão independente (sessão/provider distinto, contexto limpo) | `correct-with-findings`, zero blockers; medium (corrida de porta efêmera) corrigido com retry de porta + fail-fast por `try_wait`; testes reexecutados 3/3 + clippy limpo | PASS |

O que isto **não** prova: mount FUSE real, janela Tauri, consulta de status fork contra daemon real (o upstream real responde 404 ao shape do fork — degradação é comportamento esperado e coberto pelos testes de contrato existentes), p95 com RC real.
