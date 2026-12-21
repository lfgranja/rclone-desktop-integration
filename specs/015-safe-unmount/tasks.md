# Tasks: 015 safe-unmount

- [ ] T001 Modelo do domínio: `VfsQueueItem`, `VfsQueueSnapshot`, `UnmountPrompt`, `DrainOutcome` (+ proptest de invariantes).
- [ ] T002 Serviço puro do dreno: quando avisar, máquina de timeout/renovação/cancelamento com relógio injetado (+ testes).
- [ ] T003 Porta `RcClient` + erros para `vfs_queue` e `vfs_queue_set_expiry`.
- [ ] T004 Adapter HTTP `vfs/queue` e `vfs/queue-set-expiry` (+ contratos com servidor fake).
- [ ] T005 DTOs e comandos Tauri `vfs_queue_snapshot`/`vfs_queue_set_expiry` com registros triplos e testes da ponte.
- [ ] T006 Validador do payload no frontend (`lib/api/remotes.ts`).
- [ ] T007 Store: gate do disconnect com a sessão de dreno (single-flight, cancelável) + testes.
- [ ] T008 Diálogo `UnmountQueueDialog` no `RemoteManager` (itens/bytes, aguardar, mesmo assim, cancelar) + testes de componente.
- [ ] T009 Gate do `DaemonClosePrompt` com o mesmo aviso + testes.
- [ ] T010 Mock e e2e do fluxo completo.
- [ ] T011 Mídia didática do PR (`docs/media/015-safe-unmount/`).
- [ ] T012 Roteiro de validação (`.specify/validations/safe-unmount/test-roadmap.md`).
- [ ] T013 `analyze.md`, `converge.md`, checklist e `validate.md`/`release.md`.
- [ ] T014 Gate completo local (workspace + Tauri + frontend).
- [ ] T015 PR com mídia, ACR independente, CI verde e merge em `dev`.
