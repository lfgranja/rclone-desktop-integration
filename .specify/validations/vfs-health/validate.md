# Validate: 013 vfs-health

**Data**: 2026-12-20 · **Roteiro**: `test-roadmap.md` (executado no head da branch).
**Status**: aprovado para o escopo implementado, com o limite nomeado abaixo.

## Evidência executada `[EV]`

- Domínio + infra: `cargo nextest run -p rclone-domain -p rclone-infra --locked` → 320 passaram, 8 pulados (inclui o proptest de honestidade e 8 contratos HTTP de `vfs/list`, `vfs/stats`, `core/du`).
- Ao vivo: `real_rcd_vfs_health` passa com o fork pinado e com o rclone stock 1.76.1; com o rclone 1.60.1 (o do CI via apt) o teste passa e pula `core/du`, provado ausente nessa versão ("couldn't find method core/du").
- Ponte Tauri: `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked` verde (13 suítes); clippy `-D warnings` limpo nos dois workspaces.
- Frontend: `svelte-check` 0 erros; vitest do validador + store 12/12; Playwright `vfs_health.spec.ts` 2/2.
- Gate completo: `bash verify.sh` → `verify: PASS` no head da branch.
- Janela real sob Xvfb contra o fork com mount: painel exibindo cache ativo, contadores, metadados e disco (`docs/media/013-vfs-health/assets/01-real-window.png`).

## Limite nomeado

- O ramo de cache em disco ativo não é montável pela porta atual (`vfsOpt` não exposto): coberto por fixtures HTTP, pela sonda do fork e pela janela real (mount com `vfsOpt` via RC). Registrado como GAP-1 no `analyze.md`.

## Aprovação

Aprovado pelo executor do ciclo com base na evidência acima, após o ACR do PR #731; merge em `dev` segue a tríade (CI verde no head exato + roteiro executado + ACR independente).
