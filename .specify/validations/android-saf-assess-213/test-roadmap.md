# Test roadmap — assess SAF (ciclo 213)

**Escopo**: documento de assess (`.specify/assessments/android-saf-status-mapping/`), sem código.
**Autoridade**: `constitution.md` (R1: specify só com `Veredito: go`), `AGENTS.md`, spec 001 US4.
**Pré-condições**: `origin/dev = 19097bc`; decisão D9 = A (assess SAF).

| ID | Passo (ação) | Resultado esperado | Automatizável? |
|---|---|---|---|
| S1 | `ls .specify/assessments/android-saf-status-mapping` | intake, problem, research, concept, decision presentes | sim |
| S2 | `grep -n 'Veredito: go' .specify/assessments/android-saf-status-mapping/decision.md` | 1 ocorrência | sim |
| S3 | Conferir que o contrato não promove `[NV]` a `[EV]` sem evidência | nenhuma afirmação de runtime Android como provada | manual |
| S4 | `sh scripts/ci/docs_gates.sh` | exit 0 | sim |
| S5 | CI remoto no head exato do PR | contexto obrigatório verde | sim |

**Evidência**: `.specify/validations/android-saf-assess-213/evidence.md`.
**Rollback**: reverter o merge; nenhum código muda.
