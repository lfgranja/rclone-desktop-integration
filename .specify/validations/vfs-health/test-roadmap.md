# Test roadmap: 013 vfs-health

**Escopo**: painel read-only de saúde do VFS por mount (spec 013).
**Pré-condições**: toolchain do repositório; fork pinado em `/var/tmp/fork/...` para a prova ao vivo; FUSE disponível para o mount.

## Passos

1. **Domínio**: `cargo nextest run -p rclone-domain --locked` (inclui o proptest de honestidade).
2. **Infra**: `cargo nextest run -p rclone-infra --locked` (inclui os contratos HTTP de `vfs/list`, `vfs/stats`, `core/du`).
3. **Ao vivo (fork pinado)**: `RCLONE_BIN=<fork>/rclone cargo test -p rclone-infra --locked --test real_rcd_integration -- --ignored real_rcd_vfs_health`.
4. **Ponte Tauri**: `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked`.
5. **Frontend**: `npm --prefix apps/desktop run check`, `test:unit` (validador + store), `build`, `test:e2e -- tests/e2e/vfs_health.spec.ts`.
6. **Gate completo**: `bash verify.sh` no head exato.

## Superfícies

Domain service, adapter HTTP, comando Tauri, client validador, store e painel Svelte.

## Automação

Passos 1–5 automatizados em testes; passo 6 é o gate autoritativo do repositório.

## Rollback

Reverter os commits da branch; nada persiste fora do processo (read-only).
