# Decision: saúde do cache VFS e disco por mount

- **Slug**: vfs-health
- **Decided**: 2026-12-20
- **Verdict**: go
- **Go scope**: conditional
- **Conditions**:
  1. Sonda ao vivo no daemon do fork pinado confirma `vfs/stats` e `core/du` (senão, parar e escalar).
  2. Cache off e 2+ VFS do mesmo fs têm rótulo honesto ("sem cache em disco", "ambíguo") - nunca número adivinhado.
  3. Payload validado no cliente (deriva de versão) e `bytesUsed` rotulado como estimativa do cleaner.
- **Artifacts reviewed**: intake.md · research.md · problem.md · concept.md

## Scorecard

| Criterion | Rating | Justification |
|-----------|--------|---------------|
| Problem validity | strong | Dor #1/#3 alta e repetida; nenhum concorrente resolve. |
| Evidence strength | strong | JSON exato, código v1.76.0 e execução local v1.76.1; a superfície do binário fork pinado é `[NV]` e é a condição 1 (o binário é o runtime real, não um detalhe periférico). |
| Value vs. inaction | strong | Diagnóstico de incidentes caros (disco cheio, mount preso). |
| Feasibility / appetite | strong | Read-only sobre endpoints existentes; sem novo estado. |
| Strategic fit | strong | É o diferencial "estado do VFS visível" do produto. |
| Risk posture | adequate | Risco de alarme falso mitigado pelas condições 2/3. |

## Verdict & Rationale

`go` condicional: a evidência sustenta um painel read-only com números honestos; o que não está provado (fork, ambiguidade, tempo real) vira condição explícita.

## Handoff to /speckit.specify

- **Concept**: Option A — painel read-only por mount.
- **Problem**: cache VFS e disco invisíveis por mount.
- **In scope / out of scope**: exibir estatísticas honestas e disco · fora: ações, tempo real, atribuição ambígua.
- **Success metrics**: valores batem com o daemon; rótulos honestos; zero alarme falso.
- **Carried-forward open questions**: onde exibir; polling; sonda do fork.
