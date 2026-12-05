# Evidência — remote-connect-disconnect (ciclo 042)

## Origem
- Trabalho herdado: stash `WIP(cycle-042,unit-1): mount-unmount remotes herdado do checkout compartilhado` (12 arquivos, 444+/11-) encontrado sujo no checkout compartilhado na abertura 0.b. Promovido para worktree `.specify/queue/worktrees/connect-disconnect` / branch `feature/042-remote-connect-disconnect` a partir de `origin/dev` (`ea86a34`).

## Implementação
- Port `RcClient`: `mount_remote(name, mount_point)` e `unmount_remote(mount_point)`.
- Infra: `HttpRcClient` envia `/mount/mount` (`fs=name:`, `mountPoint`) e `/mount/unmount` (`mountPoint`); `InMemoryRcClient` atualiza lista de mounts (com lock).
- Tauri: `mount_remote`/`unmount_remote` comandos + impls; validação de nome (vazio, `.`, `..`, `/`, `\`); mount point derivado por `AppState::mount_point` (`RCLONE_DESKTOP_MOUNT_ROOT`, default `/mnt/rclone`); `create_dir_all` antes do mount; erros fixos.
- Frontend: API `connectRemote`/`disconnectRemote`; store `connect`/`disconnect`/`mounting`/`mountError`; `RemoteManager` botão ícone connect/disconnect por remote; e2e mock estendido.

## Correções aplicadas durante consolidação
- [EV] Segurança: rejeição de `.` e `..` adicionada (evita escape do mount root). Teste `mount_rejects_path_escape_names_before_any_rc_call` / `unmount_rejects_path_escape_names_before_any_rc_call`.
- [EV] Compilação: todos os implementores de `RcClient`/`ErasedRcClient` atualizados (domain fake, 6 fakes Tauri de testes).
- [EV] Frontend: tipos dos mocks de teste atualizados para incluir `connect`/`disconnect`.

## Gates [EV] (worktree `connect-disconnect`, 2026-12-05)
- `cargo fmt --all -- --check`: PASS.
- `cargo clippy --all-targets --locked -- -D warnings`: PASS.
- `cargo nextest run --workspace --locked`: PASS (167/167).
- `cargo fmt --manifest-path apps/desktop/src-tauri/Cargo.toml -- --check`: PASS.
- `cargo clippy --manifest-path apps/desktop/src-tauri/Cargo.toml --all-targets --locked -- -D warnings`: PASS.
- `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked`: PASS (44 passed, 12 suites; inclui 11 novos testes mount/unmount).
- `npm --prefix apps/desktop run check`: PASS (246 files, 0 errors, 0 warnings).
- `npm --prefix apps/desktop run test:unit`: PASS (13 files, 80 tests).
- `npm --prefix apps/desktop run test:e2e -- tests/e2e/remotes.spec.ts`: PASS (13 passed).
- `bash verify.sh`: PASS (tail: `37 passed (37.0s)`, `secrets-hygiene: PASS (scanned 528, 0 findings)`, `verify: PASS`).

## Capturas [EV]
- Antes (dev ea86a34, sem botões conectar/desconectar): `docs/screenshots/remotes-042-before.png`
- Depois (esta branch, com botões conectar/desconectar por remote): `docs/screenshots/remotes-042-after.png`
- Captura feita com Playwright + Vite mock (`?mock=1`, painel de remotes com alpha=Conectado, s3=Desconectado, backup=Inválido) em 2026-12-05.

## Não verificado [NV]
- Mount FUSE real com `rclone mount`/`rclone rcd` em ambiente com FUSE (ambiente não exercitado).
- Janela Tauri/WebKitGTK real.
- RC autenticado de produção.
- Deploy/`main`.

## Risco / rollback
- Adiciona superfície de comando Tauri (`mount_remote`/`unmount_remote`) com mount point derivado (não arbitrário do frontend) e validação de nome. Rollback = reverter commit.
- `create_dir_all` no mount point cria diretório local sob o mount root configurado (comportamento esperado para mount).
