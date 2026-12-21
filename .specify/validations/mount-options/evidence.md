# Evidence: 014 mount-options

**Head de código**: `bc68201` (branch `feature/014-mount-options`; commits posteriores só tocam este arquivo ou docs). **Data**: 2026-12-21 · **Venue**: máquina local (Xvfb para a captura) · **PR**: #735.

## Roteiro executado

### 1–2. Domínio e infra

```bash
cargo nextest run -p rclone-domain --locked   # 127 tests run: 127 passed, 0 skipped (head b079bd9)
cargo nextest run -p rclone-infra --locked    # 211 tests run: 211 passed, 8 skipped (head 63e83a9)
```

### 3. Ao vivo nos três binários (head dbc8ac5; delta posterior é allowlist/guardas no domínio)

```bash
RCLONE_BIN=<bin> cargo test -p rclone-infra --locked --test real_rcd_integration -- --ignored real_rcd_vfs_health
```

- fork pinado (`v1.76.0-beta.10544.45a804510`): `real_rcd_vfs_health_reads_stats_and_disk_for_a_mount ... ok` (1 passed).
- stock `v1.76.1`: `... ok` (1 passed).
- stock `v1.60.1`: `... ok` (1 passed; capacidade ausente é declarada e pulada dentro do teste, nunca um falso verde).

### 4. Ponte Tauri

`cargo check`, `cargo fmt -- --check`, `cargo clippy --all-targets -- -D warnings` e `cargo test` no workspace `apps/desktop/src-tauri` exit 0 no head (suíte completa em 4dee62a; `mount_remote_command` 13/13 em bc68201).

### 5. Frontend

`check` 0 erros · `test:unit` 242 passed · `test:e2e -- tests/e2e/remotes.spec.ts` 15 passed (árvore de 4dee62a; os commits posteriores não tocam o frontend).

### 6. Gate completo

`bash verify.sh` → `verify: PASS` no head `63e83a9` (log `/tmp/opencode/014-gate.log`). Depois disso: gate2 em `4dee62a` parou no proptest novo (corrigido em `b079bd9`), e os deltas seguintes foram verificados por estágio (fmt nos dois workspaces, domínio, ponte). O CI remoto do PR #735 no head final é o gate autoritativo.

### Captura real da janela (mídia)

App Tauri real em desenvolvimento sob Xvfb `:99`, fork pinado autenticado em loopback, remote `smoke` desconectado, clique no botão "Opções" e painel expandido com campos tipados anunciados pelo daemon (`no_modtime`, `no_checksum`, `no_seek`, `dir_cache_time`, `vfs_refresh`, `poll_interval`, `read_only`, `vfs_links`, `vfs_cache_mode` enum…). Recorte em `docs/media/014-mount-options/assets/01-options.png`.
