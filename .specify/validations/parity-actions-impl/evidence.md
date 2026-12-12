# Evidence — parity-actions-impl (ciclo 125, substrate T002–T005)

Base: `origin/dev@280f545`. Execução local na worktree da branch em
2026-12-12T18:22–18:35Z (antes do push; CI reobservado ao vivo no head exato do PR).

| Passo | Comando/ação | Saída observada | Resultado | Captura |
|---|---|---|---|---|
| 1 | `cargo fmt --all -- --check` + `cargo clippy --workspace --all-targets --locked -- -D warnings` | fmt exit 0; clippy "No issues found" (após corrigir `map_unwrap_or` ×2 e closure redundante em teste) | PASS | terminal (sem UI) |
| 2 | `cargo nextest run -p rclone-domain -p rclone-infra --locked` | **229 passed, 3 skipped** (ignorados = integração real vs `rcd`, só na CI-heavy) | PASS | terminal |
| 3 | `sh scripts/ci/docs_gates.sh` | 4 gates PASS (`spec_dirs=6 gaps=0`), exit 0 | PASS | terminal |
| 4 | grep de honestidade nos arquivos novos | apenas negações documentais ("nothing here pauses or resumes", "never implies a paused…"); nenhum rótulo de pausa/pin como ação | PASS | terminal |
| 5 | tasks do spec 006 | T002–T005 `[x]`; T001 e T006–T012 `[ ]` | PASS | terminal |
| 6 | `git status --short` pré-commit | só paths declarados (domain×3, infra×2 + teste novo, tasks/analyze, esta pasta) | PASS | terminal |
| 7 | ACR independente | registrada no corpo do PR (par autor→revisor no ledger) | pendente no commit inicial | n/a |

Notas: `cargo check --workspace --all-targets --locked` PASS (após corrigir accessors `const fn(self)` de `TransferView`). Nenhuma dependência nova (`Cargo.toml` intocado); crate Tauri não tocado (a trait `ErasedRcClient` é blanket sobre `RcClient` e não quebra com métodos novos). Comportamento dos endpoints contra daemon real: `[NV]` até os labs da CI-heavy sobre este head.

Superfície de usuário: nenhuma observável nova nesta fatia (sem broker verb/UI) — `N/A — sem superfície de usuário`, sem capturas (Anexo B). CI remoto no head exato: `[NV]` até observação ao vivo pós-push.
