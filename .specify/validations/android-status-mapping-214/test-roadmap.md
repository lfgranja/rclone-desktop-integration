# Test roadmap — mapeamento SAF no domínio (ciclo 214)

**Escopo**: T034 (parte Rust): contrato lossless `CanonicalState` + percentual ↔ colunas SAF,
sem Android SDK. Consumidor: o `DocumentsProvider` (T035) e o proptest de contrato.
**Autoridade**: assess `.specify/assessments/android-saf-status-mapping/decision.md` (`go`),
constituição II (proptest), spec 001 US4.
**Pré-condições**: `origin/dev = c3fa18c`.

| ID | Passo (ação) | Resultado esperado | Automatizável? |
|---|---|---|---|
| S1 | `cargo test -p rclone-domain --locked` | todos PASS, incl. proptest dos 212 pares válidos | sim |
| S2 | proptest de par inválido | percentual descartado fora de upload ou >100 | sim |
| S3 | `decode` de chave desconhecida | `Err(UnknownSafState)`; chave conhecida + percentual inválido = `(state, None)` | sim |
| S4 | `cargo clippy -p rclone-domain --all-targets --locked -- -D warnings` | exit 0 | sim |
| S5 | CI remoto no head exato do PR | contexto obrigatório verde | sim |

**Evidência**: `.specify/validations/android-status-mapping-214/evidence.md`.
**Rollback**: reverter o merge; nenhum contrato existente muda.
