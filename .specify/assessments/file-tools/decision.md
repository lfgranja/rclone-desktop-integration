# Decision: ferramentas de arquivo

- **Slug**: file-tools
- **Decided**: 2026-12-20
- **Verdict**: go
- **Go scope**: conditional
- **Conditions**:
  1. Sonda do fork confirma `operations/size|hashsum|hashsumfile|check` (falhou ⇒ parar e escalar).
  2. `_async: true` obrigatório e `job/status.output` capturado antes da expiração (60 s), com teto de relatório e mensagem "mostrando N de M".
  3. Rótulos honestos: `sizeless > 0` ⇒ bytes mínimo; hashsum = "linhas de hash"; check avisa que sem hash comum conta como igual; `success=false` é resultado, não falha.
  4. Erro do daemon nunca cru; payload validado.
  5. `copyurl` fica `defer` até política de URL (https, bloqueio de loopback/privado, destino explícito, `noClobber`, `max_transfer`) ou `kill`; `cleanup` fora.
- **Artifacts reviewed**: intake.md · research.md · problem.md · concept.md

## Scorecard

| Criterion | Rating | Justification |
|-----------|--------|---------------|
| Problem validity | adequate | Auditoria de cópias é real, mas não é a dor top. |
| Evidence strength | strong | Código, docs e o app lidos; fork `[NV]`. |
| Value vs. inaction | adequate | Confiança em backups e medida de pastas. |
| Feasibility / appetite | adequate | Pipeline async já existe para copyfile; falta UI de relatório. |
| Strategic fit | strong | Operações via RC e resultado exibido, dentro das anti-metas. |
| Risk posture | adequate | copyurl separado; relatório com teto e rótulos. |

## Verdict & Rationale

`go` condicional para o trio read-only. copyurl só com política própria; cleanup não é uma "ferramenta com relatório".

## Handoff to /speckit.specify

- **Concept**: Option 1 - painel mínimo read-only.
- **Problem**: sem auditoria/medida no app.
- **In scope / out of scope**: size/hash/check com relatório honesto · fora: copyurl sem política, cleanup, filtros arbitrários.
- **Success metrics**: roda sem travar 5 s; rótulos honestos; teto respeitado.
- **Carried-forward open questions**: teto do relatório; sonda do fork.
