# Decision: histórico de transferências + jobs

- **Slug**: transfer-history
- **Decided**: 2026-12-20
- **Verdict**: go
- **Go scope**: conditional
- **Conditions**:
  1. Sonda do fork confirma `core/transferred` com o payload do upstream (falhou ⇒ escalar).
  2. Parse tolerante (campos extras/divergentes da doc) e dedupe por `(group,name,completed_at,what)`.
  3. Rótulo "desta sessão do rclone"; erro só como "falhou"; reset escopado a `group`.
  4. Nenhum `/job/list` no loop contínuo (o teste de zero poll permanece verde).
  5. Persistência entre reinícios fica fora (ADR 0008/constituição VII).
- **Artifacts reviewed**: intake.md · research.md · problem.md · concept.md

## Scorecard

| Criterion | Rating | Justification |
|-----------|--------|---------------|
| Problem validity | strong | Dor #7 alta; o painel perde o passado. |
| Evidence strength | strong | Código + docs + issue #10087 + teste que pina zero poll. |
| Value vs. inaction | adequate | Ganho real de visibilidade, mas limitado pela volatilidade do buffer. |
| Feasibility / appetite | adequate | Leitura + dedupe + UI; sem persistência. |
| Strategic fit | strong | Estado honesto e visível, com o rclone como fonte. |
| Risk posture | adequate | Vazamento de caminho mitigado por nunca mostrar erro; contrato instável mitigado por parse tolerante. |

## Verdict & Rationale

`go` condicional para B+D: o máximo honesto sem tocar em persistência. O que o rclone não garante (durabilidade) não será prometido.

## Handoff to /speckit.specify

- **Concept**: Option B + D — histórico da sessão e jobs one-shot.
- **Problem**: o passado das transferências desaparece do painel.
- **In scope / out of scope**: exibir concluídas/falhas da sessão com detalhe e reset escopado · fora: persistência, finishedIds, reset global.
- **Success metrics**: item real aparece com detalhe; zero poll de job/list; erro nunca exibido.
- **Carried-forward open questions**: exportação (C); sonda do fork.
