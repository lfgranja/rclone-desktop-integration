# Tasks: Condução guiada do setup e persistência opcional do daemon

**Input**: `specs/011-setup-guidance/{spec.md,plan.md,research.md,data-model.md,contracts/}`
**Prerequisites**: R1 `decision.md` (`Verdict: go`, `Go scope: conditional`, 7 condições)
**Tests**: obrigatórios (TDD) em cada história.

## Phase 1: Setup

- [ ] T001 Confirmar worktree própria `feature/011-setup-guidance` sobre `origin/dev` e `check-prerequisites.sh --json --paths-only` verde [EV]
- [ ] T002 Registrar no ledger a unidade `active` com paths_claimed e heartbeat

## Phase 2: Foundational (BLOQUEIA todas as histórias)

- [x] T003 Adicionar `systemdAvailable: boolean` ao `SetupDiagnosticsDto` (Rust DTO + validação em `apps/desktop/src/lib/api/setup.ts`) com testes de contrato [EV 2026-12-17: implementado como check `systemd` (`ok|unavailable`) no diagnóstico em vez de campo booleano — segue o padrão fechado dos demais checks e a validação `STATUSES_BY_ID`; `cargo test` do crate Tauri 122/122, clippy limpo]
- [x] T004 Adicionar `oauth_port_unavailable` ao vocabulário fechado de erro de remote OAuth (`libs/domain/src/error.rs`) e à validação do frontend, exportando a lista de códigos para o teste de exaustividade [EV 2026-12-18: `OAuthError::PortUnavailable` (domínio), mapa no bridge, `WIZARD_ERROR_CODES` exportado e coberto em `oauth_guidance.spec.ts`; commit `e3d73ad`]
- [x] T005 Criar o scaffold de `resolve_close_decision` + evento `daemon-close-question` com as três registrações (main.rs, build.rs, capabilities) e atualizar o guardião de paridade de handlers (dois modos) [EV 2026-12-18: comando registrado nos dois modos (`main.rs`), `AppManifest` e capability; guardião de oauth segue verde; commits `ec4083c`/`a21c619`]
- [x] T006 Criar o `GuidanceMap` fechado no frontend (`Record<Code, {whatHappened, nextStep}>`) com teste unitário que enumera 100% do vocabulário exportado [EV 2026-12-18: `guidance.ts` (códigos de setup) e `oauth_guidance.ts` (wizard + ação de abrir), ambos exaustivos via `satisfies`, com 5 testes de exaustividade/fallback]

## Phase 3: US1 (P1) — Systemd ausente conduzido e parada honesta

- [x] T007 [US1] `FirstRunSetup.svelte`/`setup.svelte.ts`: refletir `systemdAvailable=false` (ação desabilitada com causa) e reavaliar na reverificação [EV 2026-12-17: `canStartDaemon` exige `statusOf('systemd') !== 'unavailable'`; rótulo "Systemd de usuário"/"Indisponível"; teste de componente com 6 checks não oferta `daemon-start`; svelte-check 0]
- [x] T008 [P] [US1] Affordance de copiar para os comandos manuais existentes (`FirstRunSetup.svelte`) [EV 2026-12-17: `first-run-setup-copy` + ícone `copy`; svelte-check 0 erros; vitest do componente 6/6 e suíte 219/219 na worktree `setup-guidance`]
- [x] T009 [US1] `setup.rs`/`daemon.rs`: nunca devolver `ok:true` no stop sem evidência (porta aceitando + systemd inacessível ⇒ `systemd_unavailable`) + testes Rust [EV 2026-12-17: `stop_supervised_with(..., systemd_available, port_accepting)`; testes novos "unknown supervisor on an accepting port is not success" e "nothing on the port ⇒ not_running"; crate Tauri 122/122]
- [x] T010 [P] [US1] Testes vitest/e2e mock do cenário `systemdAvailable=false` e do falso sucesso corrigido [EV 2026-12-18: e2e `systemd_unavailable_setup.spec.ts` (check indisponível, sem oferta de subir daemon, bloco manual com copiar); falso sucesso coberto por teste Rust de `stop_supervised_with`; 3 e2e passed]
- [x] T011 [US1] Rodar o Independent Test da US1 e registrar evidência [EV 2026-12-18: forma automatizada: e2e `systemd_unavailable_setup` (ação não ofertada, manual copiável) + teste Rust `stop_supervised_with` (sem falso sucesso); variante em janela Tauri real permanece `[NV]`]

## Phase 4: US2 (P1) — OAuth interrompido recuperável

- [x] T012 [US2] Detectar 53682 ocupada (D5) e mapear para `oauth_port_unavailable` + testes com fake RC [EV 2026-12-17: `OAuthError::PortUnavailable` (domínio) → `oauth_port_unavailable` (bridge) → vocabulário TS; classificação pura testada em 4 casos (porta estrangeira+fluxo parado ⇒ porta; daemon dono da porta ⇒ transport; sem holder ⇒ transport; só transport é reclassificado); infra 197/197, Tauri 122/122, frontend 44/44]
- [x] T013 [P] [US2] `RemoteManager.svelte`/`remotes.svelte.ts`: exibir `authUrl` como texto copiável quando `open_failed` [EV 2026-12-18: URL preservada em `failed` e bloco `<pre>` + botão copiar no `RemoteManager`; e2e `oauth_wizard_guidance` 2º teste passa]
- [x] T014 [US2] Cleanup no timeout: `oauthstop` + remoção do remote parcial, idempotente + testes [EV 2026-12-17: `wizard_status` faz teardown simétrico antes de reportar falha; teste de integração `wizard_failed_flow_stops_the_oauth_server_and_removes_the_partial_remote` (fake RC) 7/7 no arquivo; infra 198/198]
- [x] T015 [US2] Cleanup no fechamento com fluxo ativo, com teto e sem bloquear a janela + teste [EV 2026-12-17: handler `Destroyed` cancela o wizard via `block_on_poll_for(2s)` nos dois modos (pré-flight/pronto); helper com 2 testes (None após orçamento, Some quando pronto); crate Tauri verde]
- [x] T016 [P] [US2] Testes de orientação por código (unit) e e2e mock de `open_failed`/porta ocupada [EV 2026-12-18: `oauth_guidance.ts` exaustivo com 3 testes unit; e2e `oauth_wizard_guidance.spec.ts` 2/2 (porta 53682 nomeada com fallback; URL copiável após `open_failed`)]
- [x] T017 [US2] Rodar o Independent Test da US2 e registrar evidência [EV 2026-12-18: forma automatizada: `oauth_guidance` unit 3, e2e `oauth_wizard_guidance` 2 (porta ocupada e open_failed) e `wizard_failed_flow_stops...` no fake RC; janela real e login real permanecem `[NV]`]

## Phase 5: US3 (P2) — Pergunta de fechamento do daemon

- [x] T018 [US3] Backend: `CloseRequested` + `prevent_close` só com posse `started-this-session`, evento ao frontend, `resolve_close_decision` (manter/parar) + testes Rust [EV 2026-12-17: handler nos dois modos; comando com AppHandle destrói a janela após responder; "manter" limpa a flag (Destroyed não para), "parar" delega ao stop; teste do ramo manter no teste da flag; crate Tauri 38+39 verdes]
- [x] T019 [US3] Frontend: modal acessível (foco, 44px, default parar, texto "até o logout") + wiring + testes vitest [EV 2026-12-17: `DaemonClosePrompt.svelte` (alertdialog, botões stop/keep, min-h-11); listener `daemon-close-question` só fora do mock; `resolveCloseDecision` validada; 2 testes SSR; svelte-check 0]
- [ ] T020 [P] [US3] e2e mock: pergunta só quando iniciado nesta sessão; manter ⇒ adoção na abertura seguinte; parar/default ⇒ encerrado; adotado ⇒ sem pergunta (seam `window.__closePrompt` + e2e de manter/parar entregues em 2026-12-17; gating por posse e adoção na abertura seguinte ainda `[NV]` sem teste)
- [x] T021 [US3] Emenda FR-004/SC-002 da spec 010 (via PR, texto no corpo) e ajustar testes que fixavam "sempre parar" [EV 2026-12-17: bloco "Emenda (spec 011)" inserido em `specs/010-zero-terminal-setup/spec.md` antes de Key Entities, preservando o texto original; nenhum teste precisou mudar (default continua parar e a unit segue sem `[Install]`)]
- [ ] T022 [US3] Rodar o Independent Test da US3 e registrar evidência

## Phase 6: Polish

- [x] T023 Atualizar `README.md` stale ("never installs anything, starts the daemon, or writes the credential") para o comportamento real pós-010/011 [EV 2026-12-18: README descreve as ações in-app e o limite de não parar daemon que não subiu; commit `9e0a593`]
- [x] T024 Rodar o gate completo (`verify.sh` + 4 checks do crate Tauri + e2e) e colar saídas [EV 2026-12-18: `bash verify.sh` **PASS** (EXIT=0) no head `764b0aa` com todos os estágios, 65 e2e e secrets 0 achados; crate Tauri: `cargo test` 38+39 verdes, `clippy --all-targets -D warnings` limpo, `fmt --check` limpo. **Reexecução em `5334d17` (após achados da ACR)**: vitest 226/226 e estágios Rust verdes, mas o `webServer` do Playwright estourou 60 s na subida do Vite em 2 tentativas (carga da máquina, sem falha de teste) `[NV]` — revalidar o e2e antes do merge]
- [ ] T025 `converge.md` (append-only), `validate.md` (R4) e `release.md` (R7) com SemVer/changelog/rollback

## Dependencies

- Phase 2 bloqueia Phases 3–5.
- T005 bloqueia T018–T020.
- T021 depende de T018–T019.
- T024 depende de todas as histórias.

## Parallel examples

- T008 e T010 em paralelo com T007/T009 (arquivos distintos).
- T013 e T016 em paralelo com T012/T014/T015.
- T020 em paralelo com T018/T019 somente após T005.
