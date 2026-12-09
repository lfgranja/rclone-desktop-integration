# Evidência — endurecimento da resolução do payload de overlay (ciclo 075)

- **Issue**: [#335](https://github.com/lfgranja/rclone-desktop-integration/issues/335)
- **Roteiro**: [test-roadmap.md](test-roadmap.md)
- **Head local**: `feature/075-overlay-payload-hardening`

| Passo | Comando/ação | Saída observada | PASS/FAIL | Captura |
|-------|--------------|-----------------|-----------|---------|
| 1 | `cargo test ... --locked overlay` | 13 testes de overlay passam (suíte completa: 71 passed, 13 suítes) | PASS | terminal |
| 2 | Candidato incompleto antes do completo | `payload_resolution_skips_incomplete_candidates` passa: retorna o completo | PASS | terminal |
| 3 | Candidato único incompleto | mesma suíte: retorna `None` | PASS | terminal |
| 4 | XDG relativo/vazio | `payload_search_dirs(Some("relative"), Some("/a::relative:/b"), Some("/home/u"))` = `["/home/u/.local/share","/a","/b"]`; `XDG_DATA_DIRS` inválido → `/usr/local/share:/usr/share` | PASS | terminal |
| 5 | Override verbatim | `payload_resolution_prefers_the_env_override_then_the_data_home` continua passando | PASS | terminal |
| 6 | `cargo clippy ... -D warnings` / `cargo fmt --check` | `No issues found` / `fmt OK` | PASS | terminal |
| 7 | Gate completo do PR | pendente | pendente | `gh pr checks` |

## Suíte completa do crate Tauri

`cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked`:
**71 passed** (13 suítes) após a correção.

## ACR (independente, contexto limpo)

- Rodada 1: `correct-with-findings`, sem blocker/high/medium.
- Low #1 corrigido: `payload_is_complete` foi movido para `libs/infra/src/overlays/setup.rs`
  e reexportado, para que resolvedor e instalador compartilhem uma única definição.
- Low #2 corrigido: a asserção de path relativo que não exercitava o filtro foi removida;
  o filtro é pinado pelos casos de `payload_search_dirs`.
- Infos aceitos: payload completo porém ilegível ainda pode falhar no copy (mesma confiança
  do usuário); a mensagem para payload incompleto passa de erro do instalador para
  `overlay payload is not available`; nome de tmp teórico pode colidir (padrão pré-existente).
