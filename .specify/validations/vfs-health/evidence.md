# Evidence: 013 vfs-health

**Data**: 2026-12-20 · **Head**: captura feita a partir da worktree `feature/013-vfs-health` (commits `3dde510`, `3f347ea`, `5747242`).
**Venue**: máquina local; fork pinado `v1.76.0-beta.10544.45a804510.001-vfs-file-status` (SHA-256 `7248173a…`).

## Executado `[EV]`

- **Domínio**: `cargo nextest run -p rclone-domain --locked` verde, incluindo o proptest de honestidade (`libs/domain/tests/vfs_health_proptest.rs`): ambiguidade sem números, stats ausente sem números, cache off sem disco, disco medido só com cache ativo.
- **Infra**: `cargo nextest run -p rclone-infra --locked` → 206 passaram, 8 pulados; 9 contratos HTTP novos (`libs/infra/tests/http_vfs_health.rs`) cobrem payload válido, campos ausentes e payload malformado de `vfs/list`, `vfs/stats` e `core/du`.
- **Ao vivo contra o fork**: `RCLONE_BIN=<fork> cargo test -p rclone-infra --locked --test real_rcd_integration -- --ignored real_rcd_vfs_health` → 1 passed com o fork pinado E com o rclone stock 1.76.1. O `HttpRcClient` de produção listou o fs montado, cruzou com `mount/listmounts` (o upstream não devolve `mountPoints` no `vfs/list`), leu `vfs/stats` (honesto para o modo reportado) e mediu `core/du` num caminho real.
- **Ponte Tauri**: `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked` verde; `cargo clippy ... -D warnings` limpo nos dois workspaces.
- **Frontend**: `svelte-check` 0 erros; vitest 11/11 (validador + store); Playwright `tests/e2e/vfs_health.spec.ts` 2/2.
- **Janela real** (`scripts/ci/tauri_real_smoke.sh` com `RCLONE_BIN=<fork>` e um mount local `CacheMode=writes`): captura 1600×1200 sob Xvfb com o painel "Saúde do VFS" exibindo, para `smoke:/var/tmp/vfs-smoke/mount` em `/var/tmp/vfs-smoke/fuse`:
  - `Cache: ativo · 0 B (estimativa do cleaner)`
  - `0 arquivos · 0 com erro · 0 na fila · 0 enviando · metadados: 1 dirs · 0 arquivos`
  - `Disco: 47.4 GiB livres · 41.8 GiB disponíveis · 235.9 GiB no total`
  - Mídia final: `docs/media/013-vfs-health/01-vfs-health.png` (explainer) com `assets/01-real-window.png` (recorte da janela).

## Limites `[NV]`

- O ramo de cache em disco ativo no teste Rust ao vivo: a porta atual não expõe `vfsOpt` (assessment `mount-options`); coberto por fixtures + sonda do fork (raw RC) e pela janela real acima (mount com `vfsOpt` via curl).
- Uso de cache não-zero (arquivos dentro do cache) não foi forçado na captura: os contadores aparecem em 0, o que é o valor real do daemon naquele instante - nenhum número foi fabricado.
