# Test Roadmap: zero-terminal-setup (spec 010, tranche 1)

**Head alvo**: branch `feature/196-zero-terminal-setup` (reexecutar no head exato do PR; head mudou ⇒ reavaliar).
**Escopo/IDs**: FR-001…FR-006 + FR-008, SC-001…SC-004 da tranche 1 (specs/010-zero-terminal-setup/spec.md); FR-007/SC-005 (wizard OAuth) são tranche 2 (T009–T011). Issues R6 #610–#620.

## Pré-condições

- Worktree própria `.specify/queue/worktrees/zero-terminal-196`, base `origin/dev` (753a3d3).
- Porta 4173 livre antes do Playwright (armadilha `reuseExistingServer`).
- Fila cargo (`cargo-queue-status`) checada; nunca matar o holder de outra sessão.

## Passos

| # | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | Spike-gate T001: `bash .specify/validations/zero-terminal-setup/spike.sh` | 8/8 PASS (sobe autenticado via envfile, 401 sem auth, bind ocupado recusado, stop limpo sem órfão, restart via unit) | sim |
| 2 | `cargo test -p rclone-domain --locked --lib` | 43 testes verdes (inclui portas/erros novos sem segredo) | sim |
| 3 | `cargo test -p rclone-infra --locked --lib` + `cargo clippy -p rclone-domain -p rclone-infra --all-targets --locked -- -D warnings` | 99 testes verdes (preflight 11: geração no-clobber/0600/0700; provision: checksum/extração; daemon: unit/envfile exatos, sem `--rc-pass`) | sim |
| 4 | Checks do crate Tauri (--locked): `check`, `fmt --check`, `clippy --all-targets -D warnings`, `test` | tudo verde; testes `setup` novos (codes fechados, geração no-clobber, precondições do daemon, fakes de provisão/supervisão) e `contract_selection` verdes | sim |
| 5 | Frontend: `npm run check` (svelte-check) + `npm run test:unit` | 0 erros/avisos; suíte completa verde (incl. api setup, setup_store, componente FirstRunSetup) | sim |
| 6 | Playwright focal: `tests/e2e/first_run_setup.spec.ts` | 3/3 verdes: faltantes→comandos→recheck→pronto; fluxo GUI-only (prover→gerar→subir daemon) só por botões; axe 0 violações | sim |
| 7 | `bash verify.sh` na raiz da worktree | fmt/clippy/nextest/deny/audit/Python(34)/docs_gates/npm ci/svelte-check/vitest/playwright/secrets verdes | sim |
| 8 | Greps SC-003 nos caminhos novos | zero `--rc-pass` em argv e zero env de processo com segredo (`Command::env`); `RCLONE_RC_PASS` só dentro do envfile `0600` referenciado pela unit; registro triplo dos 4 comandos nos handlers dos dois modos + `build.rs` + capabilities | sim |
| 9 | Capturas antes/depois do painel (Anexo B) | par real headless mesma venue/parâmetros: antes = `origin/dev` sem botões de ação; depois = head com botões; depois-pronto = fluxo GUI-only concluído | sim |
| 10 | ACR independente (agente de contexto limpo) sobre o diff do PR | sem blocker determinístico crítico/high pendente | via subagente |

## Rollback

Reverter o PR em `dev` restaura o painel somente-leitura da spec 009. Efeitos persistentes possíveis em máquina de usuário: binário per-user em `~/.local/bin`, arquivo de credencial gerado e unit `systemd --user` — todos removíveis manualmente (`systemctl --user disable --now rclone-desktop-integration-rcd`, apagar os arquivos); nenhum formato de dado do produto muda.

## Notas de venue

- UI verificada via Chromium headless em modo mock determinístico (`?mock=1&setup=1`); a superfície real em WebKitGTK segue `[NV]` de longa data do repo.
- Download real do binário pinado e daemon real supervisionado: provados no spike (passo 1, binário de distro) e por testes puros de checksum/extração/unit; o download+instalação ponta-a-ponta contra `downloads.rclone.org` não roda em CI local (rede) — `[NV]` declarado no PR.
- Adoção de daemon manual é por porta aceitando (credencial válida já é pré-condição); divergência de credencial no daemon manual emerge como falha de autenticação honesta no caminho pronto, nunca retry silencioso.
