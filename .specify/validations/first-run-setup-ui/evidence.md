# Evidence: first-run-setup-ui (spec 009)

**Head**: branch `feature/188-first-run-setup-ui` · **Roteiro**: `test-roadmap.md` (passos 1–8)
**Data**: 2026-12-15

| Passo | Comando/ação | Saída observada | Resultado | Captura |
|---|---|---|---|---|
| 1 | `cargo test -p rclone-infra --locked --lib preflight` | 8 testes do classificador verdes (env ausente, arquivo ausente, 0600 ok, 0644 permissão, trailing newline, formato ×3, não-UTF8, códigos estáveis) | PASS | — |
| 2 | Crate Tauri: `check` + `fmt --check` + `clippy --all-targets -D warnings` + `test --locked` | `TAURI_EXIT=0`; testes `setup` 4/4 (família, endpoint loopback/porta 0, binário executável, vocabulário fechado) | PASS | log `/tmp/opencode/gates-188.log` |
| 3 | `bash verify.sh` (raiz da worktree) | Rodada 1: FAIL no stage 1 (`fmt --check`, 4 diffs nos arquivos novos de infra) — corrigido com `cargo fmt --all` (commit 49d8017). Rodada 2: FAIL em `docs_gates` (`sdd-completeness`: faltava `release` da 009) — artefatos desta leva fecham o gap. Rodada final no head `4eb556a` (com baseline do converge registrada): **VERIFY_EXIT=0** — fmt/clippy/nextest/deny/audit/Python(34)/docs_gates/npm ci/svelte-check/vitest(193)/playwright(58)/secrets(1093) verdes; uma rodada intermediária morreu no timeout de compile frio do webServer do Playwright (60 s) e a reexecução serializada no mesmo head passou sem tocar em config/timeout | PASS | log `/tmp/opencode/verify-188d.log` |
| 4 | E2E focal `tests/e2e/first_run_setup.spec.ts` (headless Chromium, `?mock=1&setup=1`) | 2/2 verdes: fluxo faltantes→comandos→recheck→pronto; axe 0 violações (após corrigir h1/heading-order e `<pre>` com wrap em vez de scroll) | PASS | `screenshots/` (abaixo) |
| 5 | Smoke sem credencial: `env -u RCLONE_CREDENTIAL_ROOT -u RCLONE_RC_ENDPOINT timeout 20 xvfb-run -a target/debug/rclone-desktop` | `exit=124` (processo vivo ao fim dos 20 s), stderr vazio — antes da mudança o processo saía na hora com erro de startup | PASS (processo; render WebKitGTK real `[NV]`, registro do repo) | log `/tmp/opencode/smoke-noenv.log` |
| 6 | Smoke com fixture válida (`0600`, sem newline) sob xvfb | `exit=124` (processo vivo), stderr vazio — caminho pronto intacto | PASS (processo) | log `/tmp/opencode/smoke-valid.log` |
| 7 | Greps SC-005 nos arquivos novos | zero `Command::new`/`pkexec`/leitura de `rclone.conf` (`sudo` só como texto de comando exibido); handler pré-flight = `generate_handler![setup_diagnostics]` único (`main.rs:83`); registro triplo presente | PASS | saída na sessão do ciclo 188 |
| 8 | ACR independente (3 rounds, mesmo revisor de contexto limpo; teto de risco alto) | r1 blocked (1 BLOCKER gate startup×diagnóstico + 5 advisory) → corrigido; r2 blocked (resíduo env vazia `""` + TOCTOU leitura dupla) → leitura única classificada; r3 **correct, 0 blockers**. Delta pós-r3 (init `typeof window` + capturas/docs) declarado no PR #596 | PASS | comentários de review no PR #596 |

## Capturas (Anexo B — par antes/depois, mesmos parâmetros)

Venue única nos três frames: Chromium headless via Playwright, viewport 1280×900 (fullPage), backend Vite dev do próprio código, tema dark padrão, modo mock determinístico (`?mock=1`) — a superfície real em WebKitGTK segue `[NV]` (registro do repo).

- `screenshots/antes-main.png` — **antes**: baseline `origin/dev` (e8f6083) em worktree descartável, rota `/?mock=1`, painel principal completo (sem diagnóstico; na ausência de credencial o binário nem chegava a esta tela — passo 5).
- `screenshots/depois-preflight.png` — **depois**: head do PR, rota `/?mock=1&setup=1`, checklist com faltantes (binário/env/credencial/daemon), comandos externos por família (dnf) e célula de credencial completa.
- `screenshots/depois-pronto.png` — **depois**: mesma rota após o mock virar pronto + clique em "Verificar de novo" — estado de sucesso com orientação de reabrir.

## Notas

- `svelte-check`: 0 erros / 0 avisos. Unitários novos: api setup 3/3, componente FirstRunSetup 4/4.
- A captura de tela do passo 4 é do app em dev (Vite) com cliente mock determinístico — nunca de mock de imagem/template; modo e viewport declarados na legenda acima.
- Verde local não substitui o check remoto do PR: a tríade do merge (T008) exige CI verde observado ao vivo no head exato.
