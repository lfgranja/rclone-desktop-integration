# Test Roadmap — r4-matrix (ciclo 048)

Escopo: portões R4 — consolidação da matriz SC-001–SC-008 no `validate.md` da feature 001 sobre evidências já observadas (ciclos 023–047), sem auto-aprovação (aprovação é ato do SWE). Mudança apenas documental.

Pré-condições: suítes frescas no head atual para citar contagens correntes; gates SDD baratos verdes.

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | `cargo nextest run --workspace --locked` | 167 passed, 3 skipped (integração real opt-in) | sim |
| 2 | `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked` | 51 passed (12 suites) | sim |
| 3 | Conferir cada linha SC contra `evidence.md` das validações citadas (nunca por memória) | toda afirmação `[EV]` aponta para artefato/run existente; `[NV]` preservados onde falta execução | manual (agente) |
| 4 | Gates SDD baratos + secrets | PASS | sim |
| 5 | CI no head do PR | GREEN observado no head exato; ACR independente confere a matriz contra as fontes | sim |

Superfície: documental (sem UI nova). Rollback: revert do PR.
