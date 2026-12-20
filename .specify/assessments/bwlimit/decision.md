# Decision: limitador de banda

- **Slug**: bwlimit
- **Decided**: 2026-12-20
- **Verdict**: go
- **Go scope**: conditional
- **Conditions**:
  1. Sonda do fork confirma `core/bwlimit` (consulta e aplicação) - falhou ⇒ parar e escalar.
  2. Escopo global rotulado no próprio controle ("afeta todos os mounts e transferências deste daemon"), separado da cota.
  3. Validação local estrita (bytes/s binário, `UP:DOWN`, `off`), sem exibir erro Go cru; exibir o retorno canônico.
  4. Runtime-only com aviso "vale até o daemon reiniciar"; sem nova chave persistida.
  5. Sem polling no ciclo de 2 s (consulta ao abrir o painel e após aplicar).
- **Artifacts reviewed**: intake.md · research.md · problem.md · concept.md

## Scorecard

| Criterion | Rating | Justification |
|-----------|--------|---------------|
| Problem validity | adequate | Dor de saturação de rede real, mas de impacto médio. |
| Evidence strength | strong | Sonda local completa, código upstream e o app lido; fork `[NV]`. |
| Value vs. inaction | adequate | Ganho real, porém pequeno. |
| Feasibility / appetite | strong | Um método de porta + adapter + controle. |
| Strategic fit | adequate | Operação de runtime via RC, dentro do modelo. |
| Risk posture | adequate | Efeito global e confusão com cota mitigados pelo rótulo e pela validação. |

## Verdict & Rationale

`go` condicional para C+A runtime-only: baixo esforço, alto valor de controle; sem persistência para não abrir a ADR 0008.

## Handoff to /speckit.specify

- **Concept**: Option C primeiro, depois A.
- **Problem**: sem visão/ajuste do limite global de banda.
- **In scope / out of scope**: consultar e aplicar com rótulo global e validação · fora: persistência, timetable, por mount.
- **Success metrics**: aplicar/exibir canônico; off desliga; sem confusão com cota.
- **Carried-forward open questions**: presets; sonda do fork.
