# Tasks: 016 transfer-history

- [ ] T001 Modelo do domínio: `TransferredItem`, `TransferHistory` (+ proptest das invariantes).
- [ ] T002 Porta `RcClient`: `transferred`, `reset_stats`, `unmount_all` com defaults honestos.
- [ ] T003 Adapter HTTP `core/transferred`, `core/stats-reset`, `mount/unmountall` (+ contratos com servidor fake, paths fixados).
- [ ] T004 DTOs e comandos Tauri `query_transfer_history`, `reset_transfer_stats`, `unmount_all_remotes` com registros triplos.
- [ ] T005 Validador do payload no frontend + spec.
- [ ] T006 Store: histórico, confirmação de reset/unmountall, refresh após ação + testes.
- [ ] T007 Painel de histórico e diálogo de confirmação + testes de componente.
- [ ] T008 Mock e e2e do fluxo.
- [ ] T009 Mídia didática do PR com captura real.
- [ ] T010 Roteiro de validação, evidência, `validate.md` e `release.md`.
- [ ] T011 `analyze.md`, `converge.md` e checklist.
- [ ] T012 Gate completo, PR com mídia, ACR, CI verde e merge em `dev`.
