# Test Roadmap — overlay-capability (ciclo 057)

- **Slug**: overlay-capability
- **Tipo**: IMPLEMENTAÇÃO (T026; FR-007)
- **Âncora**: branch `feature/057-overlay-capability` @ `origin/dev` (`5370233`)
- **Superfície**: CLI/Rust (sem UI nova; o e2e existente `overlay_notice.spec.ts` já cobre o aviso sumindo com suporte disponível).

## Passos

1. **Detector** — `cargo nextest run -p rclone-infra` inclui: plugin presente ⇒ `badge=true`; ausente/nome estranho/diretório/lista vazia ⇒ `badge=false`; `percentage` sempre falso.
2. **Agregação no comando** — testes do crate Tauri: sem adaptadores ⇒ `available=false`; adaptador com badge ⇒ `available=true`; a detecção retorna exatamente 1 adaptador honesto.
3. **Clippy/fmt** nos dois crates.
4. **CI remota** + ACR antes do merge em `dev`.

## Rollback

Reverter o PR volta o comando ao registro vazio; nenhum estado persistido é afetado.

## Automatizável?

Sim.
