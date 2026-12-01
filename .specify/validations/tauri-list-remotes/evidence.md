# Evidence — tauri-list-remotes

| Passo | Comando/ação | Saída observada | PASS/FAIL | Referência |
|---|---|---|---|---|
| 1 | `CARGO_TARGET_DIR=.../target cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked --test list_remotes_command` (worktree, 2026-12-01) | 3 passed; 0 failed (lista nomes, rejeita endpoint inválido antes de listar, erro fixo sem leak). RED anterior: erro de compilação no helper (`StatusError` não implementa `Clone`) corrigido. | PASS [EV] | terminal local |
| 2 | `cd apps/desktop && npx vitest run src/lib/api/tests/remotes.spec.ts src/lib/api/tests/tauri_client.spec.ts` (worktree feat/tauri-list-remotes, 2026-12-01) | 2 files passed, 6 tests passed (3 tauri_client + 3 remotes, inclui `listRemotes` e rejeição de payload malformado) | PASS [EV] | terminal local |
| 3 | `CARGO_TARGET_DIR=.../target bash verify.sh` (worktree feat/tauri-list-remotes, 2026-12-01) | `verify: PASS` — svelte-check 215 files/0 errors; Vitest 3 files/7 tests PASS; Playwright 5/5 PASS; secrets-hygiene PASS (scanned 403, 0 findings). Primeira execução falhou por browser Playwright ausente no cache; após `npx playwright install chromium`, rerun PASS. | PASS [EV] | terminal local (bg_24 fail e2e env, bg_26 PASS) |
| 4 | Check remoto no PR | Pendente (PR a abrir) | [NV] | - |
