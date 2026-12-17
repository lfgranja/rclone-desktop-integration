# Evidence — mapeamento SAF no domínio (ciclo 214)

**Ambiente**: worktree `.specify/queue/worktrees/android-map-214`, Rust 1.100.0. Sem Android SDK (a parte Kotlin é de T033/T035).

| ID | Comando | Saída observada | Resultado |
|---|---|---|---|
| S1 | `cargo test -p rclone-domain --locked` | suites ok: 8/14/6/8 e demais alvos, 0 failed (inclui `android_status_mapping_proptest`) | PASS |
| S2 | idem | `non_upload_states_drop_the_percentage` e `out_of_range_percentage_is_discarded` PASS | PASS |
| S3 | idem | `unknown_key_is_rejected` e `known_key_with_invalid_percentage_fails_closed` PASS | PASS |
| S4 | `cargo clippy -p rclone-domain --all-targets --locked -- -D warnings` | `No issues found` | PASS |
| S5 | CI remoto | verificado no PR | no PR |

**Contrato**: 10 chaves exaustivas; pares válidos = 212 (10 sem percentual + 2 estados de upload × 101); encode normaliza par inválido; decode falha fechado.
