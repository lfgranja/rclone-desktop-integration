# Test Roadmap — overlay-setup-core (ciclo 058)

- **Slug**: overlay-setup-core
- **Tipo**: IMPLEMENTAÇÃO (primeira fatia do assess `overlay-setup-ux`; T026/FR-007 estendido)
- **Âncora**: branch `feature/058-overlay-setup-core` @ `origin/dev` (`4dcf17c`)
- **Superfície**: Rust (infra + Tauri). Sem UI nova ⇒ captura dispensada (nenhum efeito visual; a prova é unitária).

## Passos

1. **Instalação** (Vitest não; `cargo nextest run -p rclone-infra`): plugin + 6 ícones copiados para os dirs per-user, modos `0755`/`0644`, idempotente.
2. **Remoção**: remove exatamente os 7 arquivos nossos, preserva arquivo estranho no mesmo dir, idempotente (2ª remoção = 0).
3. **Fail-closed**: payload incompleto ou ícone de nome desconhecido é rejeitado sem criar o home.
4. **Comando Tauri** (`cargo test --test overlay_setup_command`): round-trip install→remove com payload/home injetados; rejeição sem payload completo.
5. **Registrações**: `install_dolphin_overlay`/`remove_dolphin_overlay` em `generate_handler!`, `build.rs` e `capabilities/default.json`.
6. **CI remota** + ACR antes do merge em `dev`.

## Rollback

Reverter o PR; os arquivos instalados em `$HOME` são removíveis pelo próprio comando (`remove_dolphin_overlay`) ou por `rm` dos nomes conhecidos.

## Automatizável?

Sim.
