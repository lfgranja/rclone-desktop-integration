# Evidence: zero-terminal-setup (spec 010, tranche 1)

**Head**: branch `feature/196-zero-terminal-setup` · **Roteiro**: `test-roadmap.md` (passos 1–10)
**Data**: 2026-12-15

| Passo | Comando/ação | Saída observada | Resultado | Captura |
|---|---|---|---|---|
| 1 | `bash .specify/validations/zero-terminal-setup/spike.sh` | 8/8 PASS no host Fedora 44 (rclone 1.75.2): unit active, `/core/version` 200 autenticado via envfile, 401 sem auth, segunda instância recusada (bind), stop limpo sem órfão, restart via `systemctl start`; `/vfs/file-status` 404 no stock registrado | PASS | `spike-log.md` |
| 2 | `cargo test -p rclone-domain --locked --lib` | 43 testes verdes (portas `BinaryProvisioner`/`DaemonSupervisor`, erros sem payload) | PASS | log da sessão |
| 3 | `cargo test -p rclone-infra --locked --lib` + clippy raiz `-D warnings` | 99 testes verdes (preflight 11 incl. no-clobber/`0600`/`0700`; provision: vetor SHA-256, extração, rejeição sem binário, gate de arch; daemon: unit/envfile exatos, sem `--rc-pass`); clippy limpo | PASS | log da sessão |
| 4 | Crate Tauri (--locked): `check` + `fmt --check` + `clippy --all-targets -D warnings` + `test` | tudo verde (116 testes somados nas suítes; `setup` novos: codes fechados, geração no-clobber, precondições do daemon, fakes) | PASS | logs `/tmp/opencode/clippy-tauri-final.log`, `test-tauri-final.log` |
| 5 | `npm run check` + `npm run test:unit` | svelte-check 0 erros/0 avisos; 209 testes em 28 arquivos verdes (api setup incl. `validateSetupAction`, novo `setup_store.spec.ts`, componente atualizado) | PASS | log da sessão |
| 6 | Playwright focal `tests/e2e/first_run_setup.spec.ts` | 3/3 verdes: fluxo faltantes→comandos→recheck→pronto; **fluxo GUI-only** (Obter o rclone → Gerar credencial → Subir daemon) sem terminal; axe 0 violações | PASS | `screenshots/` (abaixo) |
| 7 | `bash verify.sh` (raiz da worktree) | 1ª rodada: FAIL no `cargo deny/audit` (licenças ISC/CDLA fora da política via rustls; `zip 2.6.1` sob 6 advisories; `serde 1.0.229` yanked) — corrigido sem tocar `deny.toml` (native-tls; zip 9.9.0 `deflate-flate2`+`flate2/rust_backend`; resolução de serde atualizada). Rodadas seguintes: FAIL em `docs_gates` (ponteiro de assessment + registro do converge no baseline, fluxo desenhado dos scripts). Rodada final: **VERIFY_EXIT=0** — fmt/clippy/nextest/deny/audit (lock raiz)/Python(34)/docs_gates/npm ci/svelte-check/vitest/playwright(59)/secrets(1060) verdes. Nota ACR: o lock do crate Tauri tem resíduos pré-existentes de `origin/dev` (MPL-2.0/Zlib/LLVM + yanked warnings) fora do gate raiz — ver adendo 2 do `converge.md` | PASS | log `/tmp/opencode/verify-196d.log` |
| 8 | Greps SC-003 nos caminhos novos | zero `--rc-pass` em argv de produção; zero `.env(`/`env_clear` com segredo; `RCLONE_RC_PASS` só dentro do envfile `0600`; registro triplo conferido (import+2 handlers em `main.rs`, `build.rs`, 4× `allow-setup-*` em capabilities) | PASS | saída na sessão do ciclo 196 |
| 9 | Capturas antes/depois (mesma venue) | par real headless: antes = `origin/dev` (753a3d3) sem botões; depois = head com botões de ação; depois-pronto = fim do fluxo GUI-only | PASS | `screenshots/` (abaixo) |
| 10 | ACR independente sobre o diff do PR | rodada 1 (head `379a399`): **blocked** — B1 (daemon sobrevive ao fechamento × FR-004 literal) + 11 advisories, zero blocker de segredo. Correções aplicadas em commits seguintes (start-sem-enable + hook de fechamento por sessão + `not_running` + poll pós-start + tetos de leitura/temp `create_new` + limpeza do envfile + guards de unit; docs alinhados). Rodada 2 reavalia o head corrigido | CORRIGIDO (aguarda r2) | comentários de review no PR |

## Capturas (Anexo B — par antes/depois, mesmos parâmetros)

Venue única nos frames: Chromium headless via Playwright, viewport 1280×900 (fullPage), backend Vite dev do próprio código, tema dark padrão, modo mock determinístico (`?mock=1&setup=1`) — a superfície real em WebKitGTK segue `[NV]` (registro do repo).

- `screenshots/antes-preflight.png` — **antes**: baseline `origin/dev` (753a3d3) no checkout principal, painel somente-leitura ("o app não instala nada nem escreve credenciais por você"), sem botões de ação.
- `screenshots/depois-preflight.png` — **depois**: head do PR, mesmos parâmetros — botões "Obter o rclone" e "Gerar credencial" por item faltante, comandos manuais mantidos como saída equivalente.
- `screenshots/depois-acoes.png` — **depois**: após Obter+Gerar no fluxo da captura — ramo pronto oferecendo "Subir daemon" com a porta ainda recusando.
- `screenshots/depois-pronto.png` — **depois**: fim do fluxo GUI-only (daemon aceitando no mock), sem botão de subir pendente e sem erro de ação.

## Notas

- A correção de supply-chain do passo 7 é commit próprio (`fix(deps)`) e está registrada como adendo no `converge.md` (append-only; prefixo baselined preservado, diff do baseline = +4 linhas da entrada nova da 010).
- Download ponta-a-ponta contra `downloads.rclone.org` e janela WebKitGTK real seguem `[NV]` declarados; o mecanismo está provado por spike (daemon real) + testes puros (checksum/extração/unit) + e2e mock determinístico.
