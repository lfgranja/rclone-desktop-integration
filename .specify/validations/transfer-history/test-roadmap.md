# Test roadmap: 016 transfer-history

**Escopo**: histórico de transferências, reset de contadores e desmontar tudo com confirmação (spec 016).
**Pré-condições**: toolchain do repositório; fork pinado em `/var/tmp/fork/...` para a sonda ao vivo.

## Passos

1. **Domínio**: `cargo nextest run -p rclone-domain --locked` (`TransferredItem`/`TransferHistory`, contagens de falha).
2. **Infra**: `cargo nextest run -p rclone-infra --locked` (contratos de `core/transferred`, `core/stats-reset` e `mount/unmountall`; paths fixados; item sem nome descartado).
3. **Ao vivo**: com o fork pinado, uma cópia concluída aparece em `core/transferred` (`[EV]` capturado: `name,size,bytes,error,what,group,srcFs,dstFs`).
4. **Ponte Tauri**: `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked`.
5. **Frontend**: `check`, `test:unit` (store), `test:e2e -- tests/e2e/transfers.spec.ts` (histórico aparece, reset em dois passos, erro visível).
6. **Gate completo**: `bash verify.sh` no head exato.

## Superfícies

Porta `RcClient`, adapter HTTP, comandos Tauri, cliente TS, store de transferências e painel.

## Automação

Passos 1–2 e 5 em testes; 3 é sonda registrada; 6 é o gate autoritativo.

## Rollback

Reverter os commits da branch; nenhum estado persiste.
