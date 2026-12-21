# Decision: capability-discovery

- **Slug**: capability-discovery
- **Decided**: 2026-12-21
- **Verdict**: go
- **Go scope**: conditional
- **Conditions**:
  1. Descoberta indisponível = mapa vazio = comportamento atual (nunca esconder por ignorância).
  2. Nenhuma capacidade é afirmada sem anúncio do daemon.
  3. Sem persistência: o mapa vale a sessão.
  4. O recorte do #7 (navegador/operações) fica fora; este é o habilitante.
- **Artifacts reviewed**: intake.md · research.md · problem.md · concept.md

## Scorecard

| Criterion | Rating | Justification |
|-----------|--------|---------------|
| Problem validity | strong | Botões que falham em daemon antigo; cada feature inventa a degradação. |
| Evidence strength | strong | `rc/list` e `fsinfo` observados ao vivo `[EV]`. |
| Value vs. inaction | adequate | Habilitante: o valor aparece nas features que consomem. |
| Feasibility / appetite | strong | Duas consultas de leitura + helpers puros. |
| Strategic fit | adequate | Infra de honestidade do produto. |
| Risk posture | strong | Fail-open para o comportamento atual. |

## Verdict & Rationale

`go` condicional para A: barato, provado ao vivo, e o fail-open remove o risco de esconder ação por engano.

## Handoff to /speckit.specify

- **Concept**: A - mapa de capacidades da sessão.
- **Problem**: ações fixas para daemons que não as suportam.
- **In scope / out of scope**: métodos RC + fsinfo por remote + helpers puros; fora: operações do #7, persistência.
- **Success metrics**: ação sem método desabilitada com motivo; descoberta indisponível = hoje.
- **Carried-forward open questions**: nenhuma.
