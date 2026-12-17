# Test roadmap — registro das assinaturas R4 do SWE (ciclo 210)

**Escopo**: registrar nos `validate.md` a decisão explícita do SWE de 2026-12-17 (entrevista de
clarify, opção A do item D8): R4 emitido para 002/004/005/006/007 e formalização da 010, com
ressalvas nomeadas; a 001 permanece no R4-1. Nenhum código muda.
**Autoridade**: `.specify/memory/constitution.md` (gate R4) + `AGENTS.md` (R4 não é inferido de teste).
**Pré-condições**: `origin/dev = c9e237a`; decisão do SWE registrada nesta sessão; nenhum `[NV]`
promovido por inferência.
**Superfícies**: Markdown + gates de documento. Sem UI.
**Rollback**: reverter o merge; os `validate.md` voltam ao estado anterior.

| ID | Passo (ação) | Resultado esperado | Automatizável? |
|---|---|---|---|
| S1 | Conferir que cada um dos 6 arquivos tem a seção de aprovação datada e as ressalvas nomeadas | 6/6 com seção | sim |
| S2 | Conferir que a 001 **não** foi alterada (R4-1 preservado) | diff sem 001 | sim |
| S3 | Conferir que nenhum `[NV]` foi declarado resolvido sem evidência nova | só a nota de decisão | sim |
| S4 | `sh scripts/ci/docs_gates.sh` | exit 0 | sim |
| S5 | CI remoto no head exato do PR | contexto obrigatório verde | sim |

**Evidência**: `.specify/validations/r4-signatures-210/evidence.md`.
**ACR**: revisor independente em contexto limpo, sem a autoavaliação do autor.
