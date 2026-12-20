# Decision: formulário dinâmico de remoto

- **Slug**: remote-form
- **Decided**: 2026-12-20
- **Verdict**: go
- **Go scope**: conditional
- **Conditions**:
  1. Sonda do fork confirma `config/providers` (falhou ⇒ fallback rotulado e escalar).
  2. Só no criar; editar continua bruto com "em branco = manter"; nada de `config/get` pré-preenchendo campo.
  3. `Sensitive` **e** `IsPassword` mascarados, nunca preenchidos; provider normalizado a partir da lista.
  4. OAuth segue pelo wizard atual (create comum não é usado para OAuth); `token` só como avançado/fallback mascarado.
  5. Editor bruto permanece como fallback visível e rotulado.
- **Artifacts reviewed**: intake.md · research.md · problem.md · concept.md

## Scorecard

| Criterion | Rating | Justification |
|-----------|--------|---------------|
| Problem validity | strong | Setup por texto livre é a maior fonte de erro de uso. |
| Evidence strength | strong | Schema sondado ao vivo; app e limitações de segredo confirmados no código. |
| Value vs. inaction | strong | Melhora a primeira conta e reduz erro de parâmetro. |
| Feasibility / appetite | adequate | Formulário + validação + testes; sem persistência nova. |
| Strategic fit | strong | Configuração honesta e guiada pelo que o rclone anuncia. |
| Risk posture | adequate | Riscos de segredo mitigados pelas condições 2/3/4. |

## Verdict & Rationale

`go` condicional para C: o que dá para fazer com segurança hoje. O stepper completo (E) e o wizard generalizado (D) ficam em fatias próprias; o editor bruto nunca é removido.

## Handoff to /speckit.specify

- **Concept**: Option C — formulário no criar a partir de `config/providers`.
- **Problem**: setup de remote por texto livre.
- **In scope / out of scope**: criar guiado, máscara de segredo, fallback · fora: edição com read-back, wizard generalizado, cache persistente.
- **Success metrics**: parâmetros equivalentes ao texto livre; segredo nunca exibido; OAuth intacto.
- **Carried-forward open questions**: cache do schema; stepper E; sonda do fork.
