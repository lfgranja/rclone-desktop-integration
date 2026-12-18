# Evidence — promoção 0.0.13-alpha (ciclo 232)

Base: `origin/dev = a6ccbce` (worktree `bump-0-0-13-alpha`, branch `chore/232-bump-0-0-13-alpha`).

| ID | Comando | Saída observada | Resultado |
|---|---|---|---|
| S1 | `grep -rn 0.0.13-alpha` nos 3 sítios | `tauri.conf.json:4`, `Cargo.toml:5`, `Cargo.lock:2570` — 3/3 | PASS [EV] 2026-12-18 |
| S2 | `sed -n '1,8p' CHANGELOG.md` | `## [0.0.13-alpha] — 2026-12-18` no topo | PASS [EV] 2026-12-18 |
| S3 | `cargo check --manifest-path apps/desktop/src-tauri/Cargo.toml --locked` | `Finished dev profile` (303 crates, 3m53s) | PASS [EV] 2026-12-18 |
| S4 | `sh scripts/ci/docs_gates.sh` | exit 0; `work-order-dag: PASS`, `task-id-uniqueness: PASS`, `converge-append-only: PASS` | PASS [EV] 2026-12-18 |
| S5 | CI remoto no head do PR para `dev` | pendente | PENDING |
| S6 | PR `dev → main` | pendente (nunca mesclado pelo agente) | PENDING |

## Escopo do release

Desde `v0.0.12-alpha`: ciclos Android 213–230 (provider SAF read-only, AAR multi-ABI, ponte Go, openDocument por proxy FD, decisão C3) mais docs de evidência. Nenhuma mudança no desktop Linux neste intervalo.
