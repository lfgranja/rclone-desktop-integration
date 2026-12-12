# Test roadmap — parity-actions-impl (ciclo 125, fatia substrate T002–T005)

Escopo: portas de domínio + primitivas RC do spec 006 — tipos `CopyOutcome`/`TransferView`/`TransferSnapshot`/`RemoteQuota`, métodos `copy_file`/`transfer_snapshot`/`stop_job`/`remote_quota` no `RcClient` (HTTP real + fake em memória), helper dormente de expiração gated. Sem broker verb novo, sem comando Tauri, sem UI/shells nesta fatia (T006+ nos ciclos seguintes). Superfície de usuário: nenhuma observável nova — `N/A — sem superfície de usuário`. Automatizável = sim.

Pré-condições: worktree própria a partir de `origin/dev`; nenhum `rclone rcd` real é exigido (fakes loopback, padrão da suíte).

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | `cargo fmt --all` + `cargo clippy --workspace --all-targets --locked -- -D warnings` | limpo (pedantic deny + `-D warnings`) | sim |
| 2 | `cargo nextest run -p rclone-domain -p rclone-infra --locked` | todos verdes (incl. 7 testes novos de `http_parity_actions`) | sim |
| 3 | `sh scripts/ci/docs_gates.sh` | 4 gates PASS (`spec_dirs=6`), exit 0 | sim |
| 4 | Honestidade: `grep` por pausa/pin como oferta nos arquivos novos | só negações documentais; nenhum rótulo de pausa/pin como ação | sim |
| 5 | Tasks do spec 006 | T002–T005 marcadas `[x]`; T001 e T006+ seguem `[ ]` | sim |
| 6 | Escopo: `git diff --stat origin/dev` | só paths declarados (domain/infra/testes/spec tasks/analyze + esta pasta) | sim |
| 7 | ACR independente (§6, contexto limpo) | veredito registrado no PR | sim |

Rollback: reverter o merge do PR (nenhum comportamento de usuário exposto; helpers dormentes somem junto).
