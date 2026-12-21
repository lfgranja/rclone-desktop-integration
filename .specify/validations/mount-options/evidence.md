# Evidence: 014 mount-options

**Head**: `dbc8ac5` (branch `feature/014-mount-options`) · **Data**: 2026-12-21 · **Venue**: máquina local (Xvfb para a captura) · **PR**: #735.

## Roteiro executado

### 1–2. Domínio e infra

```bash
cargo nextest run -p rclone-domain --locked   # Summary [0.747s] 122 tests run: 122 passed, 0 skipped
cargo nextest run -p rclone-infra --locked    # Summary [5.787s] 211 tests run: 211 passed, 8 skipped
```

### 3. Ao vivo nos três binários

```bash
RCLONE_BIN=<bin> cargo test -p rclone-infra --locked --test real_rcd_integration -- --ignored real_rcd_vfs_health
```

- fork pinado (`v1.76.0-beta.10544.45a804510`): `real_rcd_vfs_health_reads_stats_and_disk_for_a_mount ... ok` (1 passed).
- stock `v1.76.1`: `... ok` (1 passed).
- stock `v1.60.1`: `... ok` (1 passed; capacidade ausente é declarada e pulada dentro do teste, nunca um falso verde).

### 4. Ponte Tauri

No mesmo head `dbc8ac5`: `cargo check`, `cargo fmt -- --check`, `cargo clippy --all-targets -- -D warnings` e `cargo test` no workspace `apps/desktop/src-tauri` - todos exit 0 (log `/tmp/opencode/014-tauri-gate.log`).

### 5. Frontend

Coberto pelo `verify.sh` verde (abaixo): `check`, `test:unit` (56 vitest), `test:e2e` (suíte de remotes 15/15).

### 6. Gate completo

`bash verify.sh` → `verify: PASS` no head `63e83a9` (log `/tmp/opencode/014-gate.log`, linha 666). O único delta de `63e83a9` para o head `dbc8ac5` é rustfmt no crate Tauri (`style(mount-options)`), que o `verify.sh` não cobre; os gates Tauri foram reexecutados no head. O CI remoto do PR #735 é o gate autoritativo do head final.

### Captura real da janela (mídia)

App Tauri real em desenvolvimento sob Xvfb `:99`, fork pinado autenticado em loopback, remote `smoke` desconectado, clique no botão "Opções" e painel expandido com campos tipados anunciados pelo daemon (`no_modtime`, `no_checksum`, `no_seek`, `dir_cache_time`, `vfs_refresh`, `poll_interval`, `read_only`, `vfs_links`, `vfs_cache_mode` enum…). Recorte em `docs/media/014-mount-options/assets/01-options.png`.
