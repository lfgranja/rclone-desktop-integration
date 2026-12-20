# Validate: 013 vfs-health

**Data**: 2026-12-20 · **Roteiro**: `test-roadmap.md` (executado no head da branch).
**Status**: aprovado para o escopo implementado, com o limite nomeado abaixo.

## Evidência executada `[EV]`

- Domínio: `cargo nextest run -p rclone-domain --locked` verde (inclui o proptest de honestidade do painel).
- Infra: `cargo nextest run -p rclone-infra --locked` → 206 passaram, 8 pulados (inclui 9 contratos HTTP novos de `vfs/list`, `vfs/stats`, `core/du`).
- Ao vivo contra o fork pinado: `RCLONE_BIN=<fork> cargo test -p rclone-infra --test real_rcd_integration -- --ignored real_rcd_vfs_health` → 1 passed (`vfs/list`, `vfs/stats` com cache off honesto e `core/du` reais pelo `HttpRcClient`).
- Ponte Tauri: `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked` verde; clippy `-D warnings` sem issues nos dois workspaces.
- Frontend: `svelte-check` 0 erros; vitest dos arquivos novos 11/11; Playwright `vfs_health.spec.ts` 2/2.

## Limite nomeado

- O ramo de cache em disco ativo não é montável pela porta atual (`vfsOpt` não exposto): coberto por fixtures HTTP e pela sonda do fork (raw RC), registrado como GAP-1 no `analyze.md`.

## Aprovação

Aprovado pelo executor do ciclo com base na evidência acima; merge em `dev` segue a tríade (CI verde no head exato + roteiro executado + ACR independente).
