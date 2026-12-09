# Evidence — payload-resolution (ciclo 073)

- **Data**: 2026-12-08
- **Âncora**: branch `feature/073-payload-resolution` @ `origin/dev` (`964c5f0`)

| Passo | Comando | Saída observada | Resultado |
|---|---|---|---|
| 1 | `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked --lib` | `test result: ok. 10 passed; 0 failed` (inclui a resolução: override vence, vazio ignorado, data home quando existe, ausente não é inventado, sem data home) | PASS |
| 2 | `cargo fmt --manifest-path apps/desktop/src-tauri/Cargo.toml -- --check` | limpo | PASS |
| 3 | clippy do crate Tauri | coberto pelo CI do ALVO | ver PR |
| 4 | CI remota + ACR | observadas no PR | ver PR |

## Notas

- Cadeia de resolução: `RCLONE_OVERLAY_PAYLOAD_DIR` (explícito, verbatim) → `$XDG_DATA_HOME/rclone-desktop-integration/overlay-payload` (só se existir) → `$HOME/.local/share/...` (só se existir) → erro fixo `overlay payload is not available`.
- Permite que um subpacote da distro entregue o payload sem variável de ambiente; o build do `.so` em si segue `[NV]` (decisão de release).
