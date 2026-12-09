# Roteiro de testes — endurecimento da resolução do payload de overlay (ciclo 075)

- **Slug**: `overlay-payload-hardening`
- **Issue**: [#335](https://github.com/lfgranja/rclone-desktop-integration/issues/335)
- **Escopo**: `apps/desktop/src-tauri/src/commands/overlay.rs` (`resolve_payload_dir`,
  `payload_search_dirs`, `payload_is_complete` e testes).
- **Origem**: ACR da promoção #334, achado low #5 e info #6.
- **Pré-condições**: nenhuma; testes herméticos com diretórios temporários.
- **Superfícies**: crate Tauri (unit tests). A UI consumidora (`OverlaySetup`, botão
  Ativar) não é observável sem um payload Dolphin real instalado → `[NV]`.
- **Rollback**: `git revert` do merge; nenhum estado persistido muda.

| # | Ação | Resultado esperado | Automatizável? |
|---|------|--------------------|----------------|
| 1 | `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked overlay` | 13 testes de overlay passam, incluindo os novos | sim (local) |
| 2 | Candidato 1 incompleto (só plugin) + candidato 2 completo | resolve para o candidato 2, nunca para o 1 | sim (local) |
| 3 | Candidato único incompleto | resolve para `None` (erro fixo "payload not available"), nunca instala parcial | sim (local) |
| 4 | `XDG_DATA_HOME` relativo e `XDG_DATA_DIRS` com componentes vazios/relativos | entradas inválidas ignoradas; fallback para `~/.local/share` e defaults `/usr/local/share:/usr/share` | sim (local) |
| 5 | `RCLONE_OVERLAY_PAYLOAD_DIR` preenchido | retornado verbatim (sem validação no resolvedor; o instalador valida) | sim (local) |
| 6 | `cargo clippy --manifest-path ... --all-targets -- -D warnings` e `cargo fmt --check` | limpos | sim (local) |
| 7 | Gate completo do PR (CI path-aware) | `verify_heavy` verde | sim (remoto) |
