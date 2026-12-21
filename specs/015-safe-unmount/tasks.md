# Tasks: 015 safe-unmount

- [x] T001 Modelo do domínio: `VfsQueueItem`, `VfsQueueSnapshot` (+ proptest de invariantes em `libs/domain/tests/safe_unmount_proptest.rs`).
- [x] T002 Serviço puro do dreno: quando avisar, máquina de timeout/renovação/cancelamento com relógio injetado (+ testes). [EV: 137 testes de domínio]
- [x] T003 Porta `RcClient` para `vfs_queue`/`vfs_queue_set_expiry` com defaults honestos (`Unavailable`).
- [x] T004 Adapter HTTP `vfs/queue` e `vfs/queue-set-expiry` (+ 5 contratos com servidor fake, paths fixados).
- [x] T005 DTOs e comandos Tauri `query_unmount_queue`/`bring_upload_expiry_forward`, registros triplos, helper de prefixo testado. [EV: `belongs_to` unit test; integração do comando coberta indiretamente pelo e2e do mock — teste de integração dedicado ainda [NV]]
- [x] T006 Validador do payload no frontend (+ spec em `lib/api/tests/unmount_queue.spec.ts`).
- [x] T007 Store: gate do disconnect + dreno observado (single-flight, cancelável, timeout, erro de poll não drena) + 6 testes.
- [x] T008 Diálogo `UnmountQueueDialog` (itens/bytes, aguardar, mesmo assim, cancelar, foco/Escape/backdrop) + 4 testes SSR. [NV: handlers de DOM sem teste no harness SSR]
- [ ] T009 Gate do `DaemonClosePrompt` — adiado com gatilho nomeado (`converge.md`, FR-007).
- [x] T010 Mock e e2e do fluxo completo. [EV: suíte e2e 70 passed]
- [x] T011 Mídia didática do PR (`docs/media/015-safe-unmount/`, captura real sob Xvfb).
- [x] T012 Roteiro de validação (`.specify/validations/safe-unmount/test-roadmap.md`).
- [x] T013 `analyze.md`, `converge.md`, checklist, `validate.md` e `release.md`.
- [x] T014 Gate completo: `verify.sh` local + CI remoto verde no head `e8b870a`.
- [x] T015 PR #739 com mídia e ACR independente (2 rodadas; achados determinísticos corrigidos).
- [ ] T016 Merge em `dev` e preparação da promoção.
