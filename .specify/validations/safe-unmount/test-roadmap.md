# Test roadmap: 015 safe-unmount

**Escopo**: aviso e dreno observado antes de desmontar, com escape nativo (spec 015, US1–US3).
**Pré-condições**: toolchain do repositório; fork pinado em `/var/tmp/fork/...` para a sonda ao vivo; daemon com um mount em `vfs-cache-mode=writes` para exercitar a fila.

## Passos

1. **Domínio**: `cargo nextest run -p rclone-domain --locked` (decisão de aviso, máquina de dreno com relógio injetado, proptest das invariantes).
2. **Infra**: `cargo nextest run -p rclone-infra --locked` (contratos de `vfs/queue` e `vfs/queue-set-expiry` no servidor fake; item sem `id`/`name` descartado).
3. **Ao vivo**: com o fork pinado, montar um remote local em cache writes, escrever um arquivo e confirmar `vfs/queue` com item real; `vfs/queue-set-expiry` por id responde.
4. **Ponte Tauri**: `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked`.
5. **Frontend**: `check`, `test:unit` (store + diálogo), `test:e2e -- tests/e2e/remotes.spec.ts` (aviso aparece, dreno esvazia e desmonta, escape desmonta).
6. **Gate completo**: `bash verify.sh` no head exato.

## Superfícies

Porta `RcClient`, adapter HTTP, comandos Tauri, cliente TS, store e diálogo no `RemoteManager`.

## Automação

Passos 1–2 e 5 em testes; 3 é sonda manual com o fork; 6 é o gate autoritativo.

## Rollback

Reverter os commits da branch; nenhum estado persiste (sem perfil salvo, nenhuma configuração é escrita).
