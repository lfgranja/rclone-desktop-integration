# Evidence — overlay-capability (ciclo 057)

- **Data**: 2026-12-07 (execuções locais da sessão)
- **Âncora**: branch `feature/057-overlay-capability` @ `origin/dev` (`5370233`)
- **Capturas**: dispensadas — sem UI nova; o e2e existente `overlay_notice.spec.ts` já cobre aviso sumindo com suporte disponível.

| Passo | Comando | Saída observada | Resultado |
|---|---|---|---|
| 1 | `cargo nextest run -p rclone-infra --locked` | `87 tests run: 87 passed, 3 skipped` (inclui Detector: presente/ausente/nome estranho/diretório/lista vazia; percentage sempre falso) | PASS |
| 2 | `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked` | ver CI do ALVO (crate coberto pelo workflow) | CI |
| 3 | `cargo clippy -p rclone-infra --all-targets --locked -- -D warnings` + `cargo fmt --all -- --check` | `cargo clippy: No issues found` (após 1 correção: `cloned_ref_to_slice_refs`); fmt limpo | PASS |
| 4 | CI remota `verify.sh` + ACR independente | observadas no PR | ver PR |

## Notas

- O detector é puro: recebe diretórios de plugin e faz apenas `is_file()`; a leitura de env fica em `qt_plugin_dirs_from_env` e não é testada sob mutação de env (testes Rust correm em paralelo).
- `percentage` permanece falso por desenho: emblema de ícone não carrega percentual.
