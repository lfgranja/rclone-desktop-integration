# Converge — 005 (append-only)

- 2026-12-11: specify landed (ciclo 103, PR #426) — spec/clarify/plan/checklist/tasks/analyze mergeados em `dev`; nenhum código.
- 2026-12-11: substrato do broker landed (ciclo 104) — porta `OverlayActionBroker` + `MenuVerb`/`MenuActionItem`/`OverlayActionError` no domínio; métodos RC síncronos `vfs_refresh`/`operations_fsinfo_public_link`/`operations_public_link` no cliente validado; `CapabilityCache` (TTL 300 s, cold = desabilitado); `RcOverlayActionService` (resolução path→(fs,remote) via mounts + `PathValidator`, gating só de cache, refresh idempotente, publiclink gated sem expiry) e servidor Unix `BrokerServer` (dir `0700`, allow-list de verbos, respostas fixas) em `libs/infra/src/overlays/broker.rs`. Evidência: 6 unitários do broker (cold-cache, contenção, socket ponta a ponta com modo `0700` asserido) + 5 testes HTTP contra servidor fake loopback; domínio 96 testes; infra 118 passed/3 ignored; clippy `-D warnings` limpo; `cargo check` do crate Tauri OK.
- Pendente deliberado: T001 (spike nos shells), T007 (ciclo de vida no Tauri + republicação pós-refresh), T008/T009 (plugins Dolphin/Nautilus), T010 (contadores de menu nos shells), T011 (labs de menu), T012 (gate final com shells). O substrato não liga nada no app ainda — mesmo padrão do C017 (substrato antes das superfícies).
- 2026-12-11 (fix pós-ACR #428):
  - T006 desmarcada e estreitada à primitiva (republicação fica em T007); single-flight rebaixado a serialização pela thread única (coalescing em T007);
  - cache primado na partida do broker e após `REFRESH`; URL com controle/espaço rejeitada como `Unavailable` (anti-forja de protocolo);
  - mounts canonicalizados como no `PathValidator`; leitura do socket com timeout 2 s e teto de 64 KiB; guarda de socket vivo + remoção só do inode próprio;
  - testes novos de caminho feliz (refresh/publiclink/prime/TTL/multi-mount): broker 11, HTTP 6; infra 124 passed/3 ignored; clippy limpo.
