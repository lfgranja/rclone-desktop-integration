# Decision: file-tools

- **Slug**: file-tools
- **Decided**: 2026-12-22
- **Verdict**: go
- **Go scope**: conditional
- **Conditions**:
  1. Só ferramentas read-only (check, hashsum, size) mais a revogação do link público; copyurl e cleanup ficam separados com gatilho.
  2. Habilitação por `fsinfo` (hashes anunciados; `PublicLink` para o link), com degradação honesta quando indisponível.
  3. Nenhum relatório inventa números: o que o daemon não devolveu é ausente.
  4. A revogação usa `unlink: true` no endpoint existente e reporta erro fixo sem segredo.
- **Artifacts reviewed**: intake.md · research.md · problem.md · concept.md

## Scorecard

| Criterion | Rating | Justification |
|-----------|--------|---------------|
| Problem validity | strong | Dor #5 e link irrevogável; concorrente #14. |
| Evidence strength | strong | Endpoints e formas provados ao vivo; superfície mapeada no repo. |
| Value vs. inaction | strong | Read-only + revogar fecha a dor sem risco destrutivo. |
| Feasibility / appetite | strong | Plumbing de jobs/relatórios já existe; sem dependência nova. |
| Strategic fit | strong | GUI do rclone: aciona via RC e mostra o resultado. |
| Risk posture | strong | Sem escrita destrutiva nesta fatia. |

## Verdict & Rationale

`go` condicional para A: as três read-only são baratas e úteis, e a revogação fecha um ciclo que o app abriu (cria link mas não revoga). copyurl/cleanup são adiados por risco próprio, não por falta de valor.

## Handoff to /speckit.specify

- **Concept**: A - relatórios read-only (check/hashsum/size) + revogar link público.
- **Problem**: sem prova de integridade nem revogação no app.
- **In scope / out of scope**: os quatro itens · fora: copyurl, cleanup, expiração sem prova.
- **Success metrics**: relatórios fiéis, gate por fsinfo, revogação reportada.
- **Carried-forward open questions**: nenhuma.
