# Tasks: 016 transfer-history

- [x] T001 Modelo do domínio: `TransferredItem`, `TransferHistory` (+ proptest das invariantes em `libs/domain/tests/transfer_history_proptest.rs`).
- [x] T002 Porta `RcClient`: `transferred`, `reset_stats`, `unmount_all` com defaults honestos (`Unavailable`).
- [x] T003 Adapter HTTP `core/transferred`, `core/stats-reset`, `mount/unmountall` (+ contratos com servidor fake, paths fixados).
- [x] T004 DTOs e comandos Tauri `query_transfer_history`, `reset_transfer_stats`, `unmount_all_remotes` com registros triplos. [EV: `cargo check` e gate do crate Tauri]
- [x] T005 Validador do payload no frontend + spec (`lib/api/tests/transfer_history.spec.ts`).
- [x] T006 Store: histórico no poll, confirmação de reset/unmountall, refresh após ação + testes (11 no arquivo).
- [x] T007 Painel de histórico e confirmação em dois passos + e2e. [NV: handlers de clique sem teste de DOM (harness SSR)]
- [x] T008 Mock e e2e do fluxo. [EV: `tests/e2e/transfers.spec.ts` 2 passed]
- [x] T009 Mídia didática do PR com captura real sob Xvfb (`docs/media/016-transfer-history/`).
- [x] T010 Roteiro de validação, evidência, `validate.md` e `release.md`.
- [x] T011 `analyze.md`, `converge.md` e checklist.
- [ ] T012 Gate completo, PR com mídia, ACR, CI verde e merge em `dev`.
