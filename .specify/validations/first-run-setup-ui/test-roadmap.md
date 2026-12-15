# Test Roadmap: first-run-setup-ui (spec 009)

**Head alvo**: branch `feature/188-first-run-setup-ui` (reexecutar no head exato do PR; head mudou ⇒ reavaliar).
**Escopo/IDs**: FR-001…FR-010, SC-001…SC-005 (specs/009-first-run-setup-ui/spec.md); issues R6 #588–#595.

## Pré-condições

- Worktree própria `.specify/queue/worktrees/first-run-188`, base `origin/dev`.
- Porta 4173 livre ou ocupante identificado/morto antes do Playwright (armadilha `reuseExistingServer`).
- Fila cargo (`cargo-queue-status`) checada; nunca matar o holder de outra sessão.

## Passos

| # | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | `cargo test -p rclone-infra --locked --lib preflight` | 8 testes do classificador verdes (tabela FR-002) | sim |
| 2 | Checks do crate Tauri: `check`, `fmt --check`, `clippy --all-targets -D warnings`, `test --locked` (manifest `apps/desktop/src-tauri/Cargo.toml`) | tudo verde; testes `setup` verdes | sim |
| 3 | `bash verify.sh` na raiz da worktree | fmt/clippy/nextest/deny/audit/Python(34)/docs_gates/npm ci/svelte-check/vitest/playwright/secrets verdes | sim |
| 4 | Playwright focal: `tests/e2e/first_run_setup.spec.ts` (fluxo mock-setup + axe) | 2/2 verdes; captura headless do painel arquivada em /tmp (não commitada) | sim |
| 5 | Smoke do binário sem credencial: build debug do crate Tauri + `xvfb-run -a timeout 20 env -u RCLONE_CREDENTIAL_ROOT -u RCLONE_RC_ENDPOINT <bin>` | processo **não** sai com erro (timeout mata = janela aberta ficou); stderr sem mensagem de startup | sim (processo; render real `[NV]`) |
| 6 | Smoke com credencial fixture válida (tempdir `0600`, `usuario:senha` sem newline) sob xvfb | processo permanece vivo (caminho pronto intacto, FR-007) | sim (processo) |
| 7 | Greps SC-005: `Command::new`/`process::Command`/`pkexec` nos arquivos novos; contagem de comandos no handler pré-flight (`generate_handler![setup_diagnostics]` único) | zero spawn; exatamente 1 comando no pré-flight | sim |
| 8 | ACR independente (agente de contexto limpo, sem autoavaliação do autor) sobre o diff do PR | sem blocker determinístico crítico/high pendente | via subagente |

## Rollback

Reverter o PR em `dev` (commit de revert dos paths da feature) restaura o exit-sem-janela anterior; nenhum dado/estado migrado existe (diagnóstico é stateless, sem persistência nova).

## Notas de venue

- UI verificada via Chromium headless em modo mock determinístico (`?mock=1&setup=1`) — a superfície real em WebKitGTK segue `[NV]` de longa data do repo (smoke CI apenas); o passo 5 prova só o comportamento de processo sob display virtual.
