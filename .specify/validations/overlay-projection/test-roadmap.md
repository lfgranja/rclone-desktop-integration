# Test Roadmap — overlay-projection (ciclo 054)

- **Slug**: overlay-projection
- **Tipo**: IMPLEMENTAÇÃO (substrato do spike de overlay; ADR 0005)
- **Âncora**: branch `feature/054-overlay-projection` @ `origin/dev` (`5b5c445`)
- **IDs**: FR-001, FR-004, FR-005, FR-006, FR-007, FR-014, FR-015 (parcial); SC-001/SC-003 (só a metade projeção; p95 formal segue `[NV]`)
- **Superfície**: Rust (domínio/infra/Tauri) + CLI probe. Sem UI nova ⇒ captura de tela dispensada (nenhum efeito visual; a prova é unitária + snapshot em disco). O painel permanece a superfície visual e **não muda**.

## Passos

1. **Mapeamento total + agregação (RED primeiro, já verde)**
   `cargo nextest run -p rclone-infra --locked` → suíte incluindo `badge_mapping_is_total_over_every_domain_badge`, `aggregation_is_commutative_and_dominant` (proptest), `folder_aggregation_injects_parent_with_highest_precedence`.
2. **Publicação/evicção/TTL**
   Mesma suíte: `publish_writes_fresh_snapshot_and_evicts_absent_paths`, `unmanaged_stale_and_future_observations_never_enter` → snapshot completo renovado por ciclo, evicção de ausentes, `Unmanaged`/`stale` fora.
3. **Atomicidade/permissão/segredo**
   `snapshot_file_is_atomic_secure_and_secret_free` → arquivo `0600`, sem `credential`/`password` no conteúdo, oráculo `read_badge_at` fresco/expirado/ausente.
4. **Clippy pedantic + fmt (raiz e Tauri)**
   `cargo clippy -p rclone-infra --all-targets --locked -- -D warnings`; `cargo fmt --check` (raiz) e, no crate Tauri separado: `cargo check/clippy/test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked`.
5. **Workspace completo**
   `cargo nextest run --workspace --locked` → tudo verde (sem regressão no domínio/contratos).
6. **Probe Dolphin nesta máquina**
   `sh scripts/ci/dolphin_overlay_probe.sh` → relata versão do Dolphin, plugins `kf6/overlayicon` do sistema (baseline de coexistência), dirs de usuário e presença/ausência de headers dev; veredito honesto `[NV]` quando faltarem (neste host: sem dev, sem sudo sem senha).
7. **Wiring Tauri best-effort**
   Inspeção de código + `cargo test` do crate Tauri: `AppState::query` publica **depois** de obter os status do ciclo e **antes** de montar o DTO, sem caminho de erro novo no payload; sem `XDG_RUNTIME_DIR` ⇒ nenhum publisher (FR-007 intacto).
8. **CI remota**
   `verify.sh` SUCCESS no head exato do PR (contexto `verify.sh (MDMV satellite gate)`) + ACR independente antes do merge em `dev`.

## Rollback

Reverter o PR remove publisher/ADR/probe/wiring; o painel volta ao estado anterior (nenhum dado persistido novo existe para desfazer — a projeção é efêmera por desenho).

## Automatizável?

Sim (1–6, 8 determinísticos). O passo 7 é inspeção + suíte do crate; nenhum passo exige display. A compilação do plugin C++ do Dolphin **não** faz parte desta fatia (headers `[NV]` neste host) e não é afirmada em nenhum passo.
