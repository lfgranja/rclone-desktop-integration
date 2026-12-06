# Evidence — overlay-projection (ciclo 054)

- **Data**: 2026-12-06 (execuções locais da sessão)
- **Âncora**: branch `feature/054-overlay-projection` @ `origin/dev` (`5b5c445`)
- **Capturas**: dispensadas — fatia sem UI nova nem efeito visual (roadmap passo 7); a prova é unitária + arquivo de snapshot + probe CLI.

| Passo | Comando | Saída observada | Resultado |
|---|---|---|---|
| 1–3 | `cargo nextest run -p rclone-infra --locked` @ head `8188a3c` | `80 tests run: 80 passed, 3 skipped` — inclui mapeamento total dos 9 badges, proptest de agregação (comutativa/dominante), agregação de pasta com precedência, evicção de ausentes, `Unmanaged`/`stale` fora, arquivo `0600` sem segredo e oráculo fresco/expirado/ausente | PASS |
| 1–3 (rerun) | `cargo nextest run -p rclone-infra --locked` após fixes da ACR (dedup antes de `Unmanaged`, geração monotônica, oráculo `schemaVersion`/`roots` + 3 testes de regressão: `unmanaged_duplicate_never_shadows_current_managed_observation`, `snapshot_generation_never_regresses_when_max_entry_is_evicted`, `oracle_rejects_foreign_schema_and_paths_outside_roots`) | `83 tests run: 83 passed, 3 skipped`; clippy: `No issues found` | PASS |
| 1–3 (rerun) | `cargo nextest run -p rclone-infra --locked` após fixes da ACR rodada 2 (lock único no publish, seed da geração a partir do snapshot em disco, doc do campo, teste de roots reforçado + `restarted_publisher_resumes_generation_from_disk`) @ `db54ebc` | `84 tests run: 84 passed, 3 skipped` | PASS |
| 4 | `cargo clippy -p rclone-infra --all-targets --locked -- -D warnings` + `cargo fmt --all -- --check` | `cargo clippy: No issues found`; fmt limpo (após 2 correções de lint: `from_name` não-const, `assert_is_empty`) | PASS |
| 5 | `cargo nextest run --workspace --locked` | `176 tests run: 176 passed, 3 skipped` @ `8188a3c`; após os fixes da ACR: `179 tests run: 179 passed, 3 skipped` + `cargo fmt --all -- --check` limpo | PASS |
| 4 (Tauri) | `cargo fmt/clippy --manifest-path apps/desktop/src-tauri/Cargo.toml --locked` | `cargo clippy: No issues found` (compilação longa em target frio, concluída em background) | PASS |
| 4 (Tauri) | `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked` | `57 passed (12 suites, 0.28s)` | PASS |
| 6 | `sh scripts/ci/dolphin_overlay_probe.sh` | `dolphin 26.08.3`; plugin-dir `/usr/lib64/qt6/plugins`; baseline `mountedisooverlay.so`; `QT_PLUGIN_PATH` unset; dirs de usuário ausentes; `DOLPHIN_PROBE: packaging=[NV] dev-headers=absent coexistence-baseline=see-above` (exit 0) | PASS (diagnóstico honesto) |
| 7 | inspeção `state.rs`/`main.rs` | publisher anexado só com `XDG_RUNTIME_DIR`; publicação após `into_statuses`, resultado não propagado ao IPC; sem publisher ⇒ comportamento atual intacto | PASS (inspeção) |
| 8 | CI remota `verify.sh` | `[NV]` até o run no head exato do PR | PENDENTE no remoto |

## Notas

- A suíte `rclone-infra` (80 passed) já inclui os contratos raiz (20/20 fork+upstream) e o probe wire-level dos ciclos anteriores — nenhuma regressão observada na fatia.
- O merge em `dev` exige CI verde no head exato + ACR, sem exceções. O crate Tauri é workspace separado e **não** é coberto pelo `verify.sh` da raiz — por isso check/clippy/test dedicados acima (AGENTS.md do satélite).
