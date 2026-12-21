# Test roadmap: 014 mount-options

**Escopo**: opções tipadas de mount no diálogo (spec 014).
**Pré-condições**: toolchain do repositório; fork pinado em `/var/tmp/fork/...`; rclone stock para o caminho CI.

## Passos

1. **Domínio**: `cargo nextest run -p rclone-domain --locked` (validação por tipo, allowlist, guardas, enum).
2. **Infra**: `cargo nextest run -p rclone-infra --locked` (contratos de `options/info` e `mount/mount` com `vfsOpt`/`mountOpt`).
3. **Ao vivo**: `RCLONE_BIN=<bin> cargo test -p rclone-infra --locked --test real_rcd_integration -- --ignored real_rcd_vfs_health` com fork, 1.76.1 e 1.60.1 (skip declarado).
4. **Ponte Tauri**: `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked`.
5. **Frontend**: `check`, `test:unit` (api + store + componente), `build`, `test:e2e -- tests/e2e/remotes.spec.ts`.
6. **Gate completo**: `bash verify.sh` no head exato.

## Superfícies

Porta `RcClient`, adapter HTTP, comando Tauri, client TS, store e painel do `RemoteManager`.

## Automação

Passos 1–5 em testes; passo 6 é o gate autoritativo.

## Rollback

Reverter os commits da branch; nenhum estado persiste (sem perfil salvo).
