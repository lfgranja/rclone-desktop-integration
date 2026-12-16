# Tasks: Setup zero-terminal pela GUI (Option A)

**Feature**: `specs/010-zero-terminal-setup` · **Branch**: `feature/196-zero-terminal-setup`
**Input**: `spec.md` (FR-001…FR-008), `plan.md`, `clarify.md` (Q1–Q3), assess `zero-terminal-setup-ui` (`Verdict: go` condicional, Option A)
**Fases**: tranche 1 (núcleo, ciclos deste PR) = T001–T008 · tranche 2 (wizard OAuth) = T009–T011, ciclo seguinte sob esta mesma spec.

## Tranche 1 — núcleo zero-terminal

- [x] T001 [EV: spike.sh 8/8 PASS no host (systemd --user + envfile; restart via systemctl start); ver spike-log.md] Spike-gate de ownership: roteiro executável (`validations/zero-terminal-setup/spike-log.md`) provando com `systemd --user` + envfile — sobe autenticado, para limpo, adota daemon manual coexistente, recusa segunda posse com erro nomeado. **Gate: sem aprovação aqui, T003/T005 não começam.**
- [x] T002 [EV: commit e29a710; rclone-domain 43 testes verdes] Domínio: portas `BinaryProvisioner`/`DaemonSupervisor` + erros fechados secret-free em `libs/domain/src/ports.rs`/`error.rs`, no estilo RPITIT existente.
- [x] T003 [EV: commit e478dc2; preflight 11 testes verdes incl. no-clobber/0600/0700] Infra credencial: `write_credential_no_clobber` + `effective_credential_root` em `libs/infra/src/rc/preflight.rs` (temp `create_new` 0600 → hard-link; dir 0700 só se ausente; classificação final pela função shipped) + testes (existente intocado, permissão do gerado, formato round-trip pela classificação).
- [x] T004 [EV: commit 360f203; rclone-infra 99 testes + clippy -D warnings verdes] Infra provisão+supervisão: `rc/provision.rs` (download pinado v1.76.1 + SHA-256 commitado → extração → instalação per-user atômica; deps novas só no adapter infra) e `rc/daemon.rs` (geração pura de unit/envfile + spawns `systemctl --user` de argv fixo) + testes puros (checksum divergente rejeita, unidade/envfile exatos, coexistência adota sem subir outro).
- [x] T005 [EV: comandos setup_* com registro triplo nos dois modos; crate Tauri check/clippy/test --locked verdes; grep SC-003 sem --rc-pass/env de processo nos caminhos novos] Bridge+startup: comandos `setup_generate_credential|setup_provision_binary|setup_start_daemon|setup_stop_daemon` com registro triplo nos dois modos; raiz efetiva e contrato derivado da versão pinada no `main.rs`; grep de regressão sem segredo em argv/env nos caminhos novos.
- [x] T006 [EV: vitest setup 17/17 + suite completa 209/209; svelte-check 0 erros; playwright first_run_setup 3/3 incl. fluxo GUI-only e axe] Frontend: ações no painel (botões por item faltante, ocupado/erro, recheck), cliente validado das ações, mock stateful do fluxo completo (`?mock=1&setup=1` reconcilia checks a cada ação) + testes unit/componente/e2e do first-run GUI-only em fixture (binário e daemon reais só no spike/local; CI usa mock + unitários).
- [x] T007 [EV: verify.sh VERIFY_EXIT=0 no head (deny/audit verdes apos troca rustls->native-tls e zip 9.9.0 flate2); screenshots antes/depois em validations/zero-terminal-setup/screenshots/; converge+validate da tranche 1 registrados] Roteiro+evidência: `test-roadmap.md`/`evidence.md` executados no head exato (spike, suítes Rust workspace+crate Tauri, svelte-check, vitest, e2e, axe, greps SC-003) + `converge.md` append-only registrando a fronteira tranche1/tranche2 + `validate.md`.
- [ ] T008 PR do núcleo para `dev` (corpo Anexo D, capturas antes/depois do painel com ações) + ACR independente; tríade no head exato ⇒ merge em `dev`.

## Tranche 2 — wizard OAuth guiado (ciclo seguinte)

- [x] T009 [EV: spike real contra rcd 1.75.2 (maquina de estados medida: perguntas pre-OAuth JSON-map, *oauth-islocal result cru "true", oauthstatus running/authUrl, oauthstop cancela e libera 53682); infra 102 testes lib + clippy; integracao http_oauth_wizard 4/4 contra fake local] Plumbing assíncrono do wizard no cliente RC (opt `nonInteractive`/`continue`, timeout dedicado, polling `oauthstatus`, cancelamento `oauthstop`) com testes contra servidor fake local.
- [ ] T010 UI do wizard na RemoteManager (abertura de browser com permissão mínima escopada a loopback, estados ocupado/erro/abandono, fallback manual só quando 53682 bloqueado) + testes/e2e mock do fluxo por classe de provedor.
- [ ] T011 Converge final da spec (append-only), validação FR-007/SC-005 e fechamento da tranche 2.
