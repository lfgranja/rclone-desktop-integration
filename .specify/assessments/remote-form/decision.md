# Decision: remote-form

- **Slug**: remote-form
- **Decided**: 2026-12-21
- **Verdict**: go
- **Go scope**: conditional
- **Conditions**:
  1. Só campos anunciados pelo daemon; tipo desconhecido vira texto identificado, nunca input inventado.
  2. Segredo nunca é ecoado em claro (mascarado no formulário e nunca em log/DTO).
  3. Schema indisponível degrada para o texto livre atual, sem erro cru.
  4. O payload final é o mapa de parâmetros que `config/create` já recebe; a API de criação não muda.
- **Artifacts reviewed**: intake.md · research.md · problem.md · concept.md

## Scorecard

| Criterion | Rating | Justification |
|-----------|--------|---------------|
| Problem validity | strong | Setup de remotes é a dor mais visível da UI (#10). |
| Evidence strength | strong | Sonda ao vivo do fork devolve o schema completo `[EV]`. |
| Value vs. inaction | strong | Maior ganho de usabilidade do backlog sem mexer na API. |
| Feasibility / appetite | adequate | Muitas opções por provedor exigem avançadas/busca; sem dependência nova. |
| Strategic fit | strong | É a GUI do rclone com estado honesto. |
| Risk posture | adequate | Degradação honesta e nenhuma escrita nova no rclone além do create existente. |

## Verdict & Rationale

`go` condicional para o recorte A: o schema existe e é provado ao vivo; o risco é de UI (muitas opções) e é mitigado por avançadas + degradação.

## Handoff to /speckit.specify

- **Concept**: A - formulário tipado por provedor no create.
- **Problem**: parâmetros em texto livre sem tipo, obrigatoriedade ou máscara.
- **In scope / out of scope**: criar remote tipado, avançadas, exemplos, segredo mascarado, degradação · fora: editar remote, validação além do tipo, condicionais.
- **Success metrics**: uma vez por opção, obrigatórios visíveis, segredo mascarado, fallback honesto.
- **Carried-forward open questions**: nenhuma.
