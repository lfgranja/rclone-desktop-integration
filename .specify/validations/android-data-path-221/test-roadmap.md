# Test roadmap — assess do data path Android (221)

**Escopo**: documentos de assess; sem código. **Autoridade**: prompt de assess v1.3 (truncado, desvio declarado no intake), constituição R1.

| ID | Passo | Esperado | Automatizável? |
|---|---|---|---|
| S1 | `ls .specify/assessments/android-open-document-data-path` | intake, problem, research, concept, decision | sim |
| S2 | `grep Verdict: decision.md` | `Verdict: go` (sem `needs-clarification`) | sim |
| S3 | Conferir que `[NV]` não virou `[EV]` | nenhuma alegação de runtime como provada | manual |
| S4 | `sh scripts/ci/docs_gates.sh` | exit 0 | sim |
| S5 | CI remoto no PR | verde | sim |

**Evidência**: `.specify/validations/android-data-path-221/evidence.md`. **Rollback**: reverter o merge.
