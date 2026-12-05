# Test Roadmap — real-rcd-integration (ciclo 043)

Escopo: FR-001/FR-003/FR-010/FR-011/FR-018 (fatia de transporte), T006/T027/T028 — integração permanente do `HttpRcClient` de produto contra binário `rclone rcd` real em loopback autenticado. Fora de escopo: mount FUSE real (permissão `fusermount3` `[NV]`), janela Tauri, overlay, Android.

Pré-condições: `rclone` no PATH (local v1.75.2 `[EV]`; CI instala via apt), porta loopback livre efêmera, config efêmera em `tempfile`. Nenhum segredo real: credenciais de teste locais, nunca exibidas.

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | `cargo test -p rclone-infra --test real_rcd_integration --locked -- --ignored --nocapture` (binário ausente) | falha explícita nomeando o binário — nunca skip silencioso | sim |
| 2 | Mesmo comando com `rclone` presente: `real_rcd_config_crud_roundtrip` | create→list→update→list_mounts(vazio)→remove→list vazio contra rcd real, só via produto | sim |
| 3 | `real_rcd_wrong_password_is_unauthorized` | `StatusError::Unauthorized`; `Debug` do erro não contém a senha | sim |
| 4 | `real_rcd_disconnect_degrades_then_reconnect_recovers` | com rcd morto: `Err` sem segredo; após restart no mesmo config/porta: `Ok` de novo (fatia FR-018) | sim |
| 5 | `cargo nextest run --workspace --locked` (sem `--ignored`) | suíte padrão continua verde; testes reais ficam fora do gate rápido | sim |
| 6 | `cargo fmt/clippy -p rclone-infra --locked -- -D warnings` | limpo sob pedantic deny | sim |
| 7 | CI no head do PR: job com rclone instalado roda o comando do passo 2–4 | GREEN remoto observado no head exato | sim |

Superfície: CLI/HTTP loopback (sem UI — captura de tela não se aplica; evidência = saídas coladas).
Rollback: remover `libs/infra/tests/real_rcd_integration.rs`, o step da CI e esta pasta; nenhum código de produto muda.
