# Evidence — overlay-setup-core (ciclo 058)

- **Data**: 2026-12-07 (execuções locais da sessão)
- **Âncora**: branch `feature/058-overlay-setup-core` @ `origin/dev` (`4dcf17c`)
- **Capturas**: dispensadas — sem UI nova; prova é unitária.

| Passo | Comando | Saída observada | Resultado |
|---|---|---|---|
| 1–3 | `cargo nextest run -p rclone-infra --locked` | `90 tests run: 90 passed, 3 skipped` (inclui instalação com modos, idempotência, remoção preservando arquivo estranho, rejeição de payload incompleto/ícone desconhecido) | PASS |
| 1–3 | `cargo clippy -p rclone-infra --all-targets --locked -- -D warnings` | `Finished` sem achados | PASS |
| 4 | `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked --test overlay_setup_command` | `2 passed; 0 failed` (round-trip install/remove; fail-closed) | PASS |
| 5 | inspeção das três registrações | `main.rs` (`generate_handler!`), `build.rs` (`AppManifest`), `capabilities/default.json` (`allow-install-dolphin-overlay`, `allow-remove-dolphin-overlay`) | PASS |
| 6 | `cargo deny check` + `cargo audit` após `cargo update -p serde_json` (1.0.154 → 1.0.157) nos dois workspaces | `advisories ok, bans ok, licenses ok, sources ok`; audit sem vulnerabilidades. Motivo: RUSTSEC-2026-0649/-0650 (patch ≥1.0.157) passaram a bloquear todo PR; correção de lockfile, não de baseline | PASS |
| 7 | CI remota `verify.sh` + ACR independente | ACR rodada 1 `correct-with-findings` sem blockers: 2 médios (rollback de instalação parcial; conjunto de ícones incompleto aceito) + lows/nits corrigidos no commit seguinte; CI verde no head final | PASS |

## Notas

- O payload real do app virá embarcado (assess `overlay-setup-ux`); neste ciclo o diretório é injetado por `RCLONE_OVERLAY_PAYLOAD_DIR` e o home por `HOME` (comando) ou parâmetros (testes).
- Nenhum arquivo é escrito fora de `~/.local/share/...`; nada roda com elevação.
